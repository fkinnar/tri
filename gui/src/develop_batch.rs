//! Rendus développés d'un dossier entier, en fond (issue n° 69) : chaque image qui a un
//! sidecar du logiciel de développement (darktable aujourd'hui) est rendue l'une après
//! l'autre et rangée dans le cache, comme `Maj+B` le fait pour une seule. Un rendu prend
//! plusieurs secondes et occupe toute la machine : un seul à la fois, interruptible.
//!
//! Le travail passe par le producteur du moteur ([`CachedPreviews`], niveau
//! [`Level::Developed`]) : un autre logiciel de rendu branché là (RawTherapee, ART…)
//! servira ici sans rien changer.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use tri::cache::Level;
use tri::media::MediaFile;
use tri::scheduler::{CachedPreviews, Failure, Producer};

/// Bilan d'un lot : rendus faits, déjà en cache, échecs (et la raison du premier),
/// interrompu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub rendered: usize,
    /// Rendus faits, par logiciel (dans l'ordre où ils sont venus).
    pub rendered_by: Vec<(tri::develop::Engine, usize)>,
    pub cached: usize,
    pub failed: usize,
    pub error: Option<String>,
    pub cancelled: bool,
}

/// Compte un de plus pour `engine` dans `counts`.
fn add(counts: &mut Vec<(tri::develop::Engine, usize)>, engine: tri::develop::Engine) {
    match counts.iter_mut().find(|(e, _)| *e == engine) {
        Some((_, n)) => *n += 1,
        None => counts.push((engine, 1)),
    }
}

/// Comptes par logiciel, lisibles : « Darktable 2 · Greycard 1 ».
pub fn by_engine(counts: &[(tri::develop::Engine, usize)]) -> String {
    counts
        .iter()
        .map(|(e, n)| format!("{} {n}", e.name()))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Où en est un lot ([`DevelopBatch::phase`]) : la barre d'état ne dit « développement »
/// que pour de vrais rendus (retour du 20/11/2026 : sur iCloud, la vérification du cache,
/// lente, s'affichait « développement de … n/total », comme si tout était refait).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Cache consulté pour (faites, toutes) les images.
    Checking(usize, usize),
    /// Rendus vraiment refaits : (faits, à faire) ; (0, 0) si tout était en cache.
    Rendering(usize, usize),
}

/// Lot de rendus en cours.
pub struct DevelopBatch {
    /// Dossier dont les images sont rendues.
    pub folder: PathBuf,
    #[cfg_attr(not(test), allow(dead_code))]
    done: Arc<AtomicUsize>,
    /// Images à rendre (celles qui ont un sidecar), connues une fois les sidecars cherchés.
    total: Arc<AtomicUsize>,
    /// Rendus à refaire (pas encore en cache : développement changé ailleurs), et ceux
    /// faits (réussis ou non), connus une fois le cache consulté.
    stale: Arc<AtomicUsize>,
    redone: Arc<AtomicUsize>,
    /// Rendus à refaire par logiciel, et le logiciel du rendu en cours (retour du
    /// 05/12/2026 : avec plusieurs logiciels, « n développements à refaire » ne disait
    /// pas lesquels).
    stale_by: Arc<std::sync::Mutex<Vec<(tri::develop::Engine, usize)>>>,
    current: Arc<std::sync::Mutex<Option<tri::develop::Engine>>>,
    /// Images dont le cache a été consulté, et vrai une fois toutes consultées.
    checked: Arc<AtomicUsize>,
    checked_all: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<Summary>>,
}

impl DevelopBatch {
    /// Lance le rendu de `files` (dossier `folder`) dans un fil à part ; `repaint` est
    /// appelé après chaque image (progression à l'écran).
    pub fn start(
        folder: PathBuf,
        files: Vec<MediaFile>,
        producer: CachedPreviews,
        force: Option<tri::develop::Engine>,
        repaint: impl Fn() + Send + 'static,
    ) -> DevelopBatch {
        DevelopBatch::start_with(folder, files, producer, force, false, repaint)
    }

    /// Comme [`DevelopBatch::start`] ; `recreate` : tout redévelopper, même ce qui est en
    /// cache (« Tout redévelopper », 05/12/2026), les rendus oubliés d'abord.
    pub fn start_with(
        folder: PathBuf,
        files: Vec<MediaFile>,
        producer: CachedPreviews,
        force: Option<tri::develop::Engine>,
        recreate: bool,
        repaint: impl Fn() + Send + 'static,
    ) -> DevelopBatch {
        let done = Arc::new(AtomicUsize::new(0));
        let total = Arc::new(AtomicUsize::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let stale = Arc::new(AtomicUsize::new(0));
        let redone = Arc::new(AtomicUsize::new(0));
        let checked = Arc::new(AtomicUsize::new(0));
        let checked_all = Arc::new(AtomicBool::new(false));
        let (d, t, c) = (done.clone(), total.clone(), cancel.clone());
        let (st, rd) = (stale.clone(), redone.clone());
        let stale_by = Arc::new(std::sync::Mutex::new(Vec::new()));
        let current = Arc::new(std::sync::Mutex::new(None));
        let (sb, cur) = (stale_by.clone(), current.clone());
        let (ck, ck_all) = (checked.clone(), checked_all.clone());
        let handle = std::thread::spawn(move || {
            // Seulement les images développées, chacune dans le logiciel de son
            // développement ; sans développement, elle garde le rendu LibRaw.
            let todo: Vec<(MediaFile, tri::develop::Engine)> = files
                .into_iter()
                .filter_map(|f| {
                    let engine = match force {
                        Some(e) => e.sidecar(&f.path).map(|_| e)?,
                        None => producer.developers.current().resolve(&f.path)?,
                    };
                    Some((f, engine))
                })
                .collect();
            t.store(todo.len(), Ordering::Relaxed);
            if recreate {
                for (file, engine) in &todo {
                    let level = Level::Developed(*engine);
                    let _ = tri::preview::forget(&producer.cache, file, level, &producer.settings);
                }
            }
            // Ce qui est déjà en cache, vu d'abord : le nombre de rendus à refaire s'annonce
            // dès le départ (retour du 29/10/2026 : refaits sans rien dire).
            let cached: Vec<bool> = todo
                .iter()
                .map(|(file, engine)| {
                    let done = producer.is_done(file, Level::Developed(*engine));
                    ck.fetch_add(1, Ordering::Relaxed);
                    repaint();
                    done
                })
                .collect();
            st.store(cached.iter().filter(|c| !**c).count(), Ordering::Relaxed);
            if let Ok(mut by) = sb.lock() {
                for ((_, engine), _) in todo.iter().zip(&cached).filter(|(_, c)| !**c) {
                    add(&mut by, *engine);
                }
            }
            ck_all.store(true, Ordering::Relaxed);
            repaint();
            let mut summary = Summary::default();
            for ((file, engine), cached) in todo.iter().zip(cached) {
                let level = Level::Developed(*engine);
                if c.load(Ordering::Relaxed) {
                    summary.cancelled = true;
                    break;
                }
                if cached {
                    summary.cached += 1;
                } else {
                    if let Ok(mut current) = cur.lock() {
                        *current = Some(*engine);
                    }
                    match producer.produce(file, level, &c) {
                        Ok(()) => {
                            summary.rendered += 1;
                            add(&mut summary.rendered_by, *engine);
                        }
                        Err(Failure::Cancelled) => {
                            summary.cancelled = true;
                            break;
                        }
                        Err(Failure::Error(e)) => {
                            summary.failed += 1;
                            summary.error.get_or_insert(e);
                        }
                    }
                    rd.fetch_add(1, Ordering::Relaxed);
                }
                d.fetch_add(1, Ordering::Relaxed);
                repaint();
            }
            summary
        });
        DevelopBatch {
            folder,
            done,
            total,
            stale,
            redone,
            stale_by,
            current,
            checked,
            checked_all,
            cancel,
            handle: Some(handle),
        }
    }

    /// Avancement : (faites, à faire), cache consulté ou non (la barre d'état montre
    /// [`DevelopBatch::phase`]).
    #[cfg(test)]
    pub fn progress(&self) -> (usize, usize) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }

    /// Vérification du cache, puis rendus vraiment refaits ([`Phase`]).
    pub fn phase(&self) -> Phase {
        if self.checked_all.load(Ordering::Relaxed) {
            let (done, stale) = self.redone();
            Phase::Rendering(done, stale)
        } else {
            Phase::Checking(
                self.checked.load(Ordering::Relaxed),
                self.total.load(Ordering::Relaxed),
            )
        }
    }

    /// Rendus à refaire : (faits, à faire) ; (0, 0) tant que le cache n'est pas consulté ou
    /// si tout y est déjà.
    pub fn redone(&self) -> (usize, usize) {
        (
            self.redone.load(Ordering::Relaxed),
            self.stale.load(Ordering::Relaxed),
        )
    }

    /// Rendus à refaire par logiciel (vide tant que le cache n'est pas consulté).
    pub fn stale_by(&self) -> Vec<(tri::develop::Engine, usize)> {
        self.stale_by.lock().map(|v| v.clone()).unwrap_or_default()
    }

    /// Le logiciel du rendu en cours, s'il y en a un.
    pub fn current(&self) -> Option<tri::develop::Engine> {
        self.current.lock().ok().and_then(|c| *c)
    }

    /// Interrompt le lot (le rendu en cours est abandonné).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Drapeau d'interruption, lisible même une fois le lot fini et oublié.
    #[cfg(test)]
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }

    /// Bilan, une fois le lot fini (une seule fois) ; `None` tant qu'il tourne.
    pub fn finished(&mut self) -> Option<Summary> {
        if !self.handle.as_ref()?.is_finished() {
            return None;
        }
        self.handle.take()?.join().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Logiciel de développement dont le rendu échoue toujours.
    #[derive(Debug)]
    struct Failing;

    impl tri::develop::Developer for Failing {
        fn engine(&self) -> tri::develop::Engine {
            tri::develop::Engine::Darktable
        }

        fn render(
            &self,
            _: &std::path::Path,
            _: &std::path::Path,
            _: &std::path::Path,
            _: u32,
            _: &AtomicBool,
        ) -> Result<(), tri::develop::DevelopError> {
            Err(tri::develop::DevelopError::Failed(
                tri::develop::Engine::Darktable,
                "essai".into(),
            ))
        }
    }

    /// Logiciel de développement dont le rendu réussit (un JPEG gris).
    #[derive(Debug)]
    struct Renders;

    impl tri::develop::Developer for Renders {
        fn engine(&self) -> tri::develop::Engine {
            tri::develop::Engine::Darktable
        }

        fn render(
            &self,
            _: &std::path::Path,
            _: &std::path::Path,
            out: &std::path::Path,
            _: u32,
            _: &AtomicBool,
        ) -> Result<(), tri::develop::DevelopError> {
            image::RgbImage::from_pixel(8, 6, image::Rgb([128, 128, 128]))
                .save_with_format(out, image::ImageFormat::Jpeg)
                .map_err(|e| tri::develop::DevelopError::Other(e.to_string()))
        }
    }

    use tri::media::MediaKind;

    #[test]
    fn the_phase_tells_checking_the_cache_from_real_renders() {
        // Retour du 20/11/2026 : « développement de … n/total » s'affichait aussi quand
        // tout venait du cache. La deuxième fois, rien à refaire : Rendering(0, 0), que la
        // barre d'état ne montre pas.
        let dir = tempfile::tempdir().unwrap();
        let a = MediaFile {
            path: dir.path().join("a.RAF"),
            kind: MediaKind::Raw,
        };
        std::fs::write(&a.path, b"raw").unwrap();
        std::fs::write(
            dir.path().join("a.RAF.xmp"),
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:darktable="http://darktable.sf.net/" darktable:history_end="3"/></rdf:RDF></x:xmpmeta>"#,
        )
        .unwrap();
        let cache = tri::cache::Cache::open(dir.path().join("cache")).unwrap();
        let run = || {
            let producer = CachedPreviews {
                cache: cache.clone(),
                settings: tri::preview::Settings::default(),
                developers: tri::develop::Developers::none()
                    .with(Arc::new(Renders))
                    .into(),
            };
            let mut batch = DevelopBatch::start(
                dir.path().to_path_buf(),
                vec![a.clone()],
                producer,
                None,
                || {},
            );
            let summary = loop {
                if let Some(s) = batch.finished() {
                    break s;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            };
            (batch.phase(), summary, batch.stale_by(), batch.current())
        };
        let (phase, summary, stale_by, current) = run();
        assert_eq!(phase, Phase::Rendering(1, 1), "{summary:?}");
        assert_eq!(summary.rendered, 1);
        // Par logiciel (retour du 05/12/2026 : lesquels, avec plusieurs logiciels).
        use tri::develop::Engine;
        assert_eq!(stale_by, [(Engine::Darktable, 1)]);
        assert_eq!(summary.rendered_by, [(Engine::Darktable, 1)]);
        assert_eq!(current, Some(Engine::Darktable));
        assert_eq!(
            by_engine(&[(Engine::Darktable, 2), (Engine::Greycard, 1)]),
            "Darktable 2 · Greycard 1"
        );
        let (phase, summary, stale_by, _) = run();
        assert_eq!(phase, Phase::Rendering(0, 0), "tout en cache");
        assert!(stale_by.is_empty());
        assert_eq!(summary.cached, 1);
        // Tout redévelopper : refait même ce qui est en cache (05/12/2026).
        let producer = CachedPreviews {
            cache: cache.clone(),
            settings: tri::preview::Settings::default(),
            developers: tri::develop::Developers::none()
                .with(Arc::new(Renders))
                .into(),
        };
        let mut batch = DevelopBatch::start_with(
            dir.path().to_path_buf(),
            vec![a.clone()],
            producer,
            None,
            true,
            || {},
        );
        let summary = loop {
            if let Some(s) = batch.finished() {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(summary.rendered, 1, "refait : {summary:?}");
        assert_eq!(summary.cached, 0);
    }

    #[test]
    fn only_developed_images_are_rendered_and_failures_are_counted() {
        // Deux RAW, un seul développé (sidecar darktable à historique) ; sans darktable,
        // son rendu échoue : compté, le lot va jusqu'au bout.
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| MediaFile {
            path: dir.path().join(name),
            kind: MediaKind::Raw,
        };
        let (a, b) = (file("a.RAF"), file("b.RAF"));
        std::fs::write(&a.path, b"raw").unwrap();
        std::fs::write(&b.path, b"raw").unwrap();
        std::fs::write(
            dir.path().join("a.RAF.xmp"),
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:darktable="http://darktable.sf.net/" darktable:history_end="3"/></rdf:RDF></x:xmpmeta>"#,
        )
        .unwrap();
        // darktable « installé », mais son rendu échoue.
        let producer = CachedPreviews {
            cache: tri::cache::Cache::open(dir.path().join("cache")).unwrap(),
            settings: tri::preview::Settings::default(),
            developers: tri::develop::Developers::none()
                .with(Arc::new(Failing))
                .into(),
        };
        let mut batch =
            DevelopBatch::start(dir.path().to_path_buf(), vec![a, b], producer, None, || {});
        let summary = loop {
            if let Some(s) = batch.finished() {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(batch.progress(), (1, 1), "une seule image développée");
        assert_eq!(batch.redone(), (1, 1), "pas en cache : à refaire, annoncé");
        assert_eq!(batch.phase(), Phase::Rendering(1, 1));
        assert_eq!(
            summary,
            Summary {
                failed: 1,
                error: Some("Darktable : essai".into()),
                ..Summary::default()
            }
        );
    }

    #[test]
    #[ignore]
    fn a_real_folder_is_developed_with_darktable() {
        // `TRI_TEST_DEVELOP` : un dossier de RAW dont certains ont un sidecar darktable,
        // darktable installé. Les développés sont rendus, les autres passés.
        let dir = PathBuf::from(std::env::var("TRI_TEST_DEVELOP").unwrap());
        let files = tri::media::scan(&dir, 1).unwrap();
        let developed = files
            .iter()
            .filter(|f| tri::develop::darktable_sidecar(&f.path).is_some())
            .count();
        let cache = tempfile::tempdir().unwrap();
        let producer = CachedPreviews {
            cache: tri::cache::Cache::open(cache.path()).unwrap(),
            settings: tri::preview::Settings::default(),
            developers: tri::develop::Developers::find(
                &tri::develop::DevelopSettings::default(),
                &cache.path().join("develop"),
                false,
            )
            .into(),
        };
        let mut batch = DevelopBatch::start(dir, files, producer, None, || {});
        let summary = loop {
            if let Some(s) = batch.finished() {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        assert_eq!(batch.progress(), (developed, developed));
        assert_eq!(summary.rendered, developed, "{summary:?}");
        assert_eq!(summary.failed, 0);
    }
}
