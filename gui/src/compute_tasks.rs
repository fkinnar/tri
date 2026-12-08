//! Calculs choisis sur un dossier, en fond (#555) : chacun une tâche, avec sa ligne dans
//! la barre d'état, interruptible, que le dossier soit ouvert ou non. Le travail est celui
//! du moteur ([`tri::compute`]) : mêmes clés de cache que l'interface, ce qui y est déjà
//! est sauté (sauf « recréer »).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use tri::compute::{Kind, Summary};
use tri::scheduler::CachedPreviews;

/// Un calcul en cours sur un dossier.
pub struct ComputeTask {
    /// Numéro de la tâche (bouton d'arrêt de la barre d'état).
    pub id: u64,
    /// Dossier calculé (celui des images choisies).
    pub folder: PathBuf,
    /// Nom à l'écran : le dossier, ou « n images ».
    pub name: String,
    /// Ce qui est calculé.
    pub kind: Kind,
    done: Arc<AtomicUsize>,
    /// Images concernées, connues une fois le dossier parcouru (0 avant).
    total: Arc<AtomicUsize>,
    cancel: Arc<AtomicBool>,
    /// Dossiers parcourus avant le calcul (préparation hors ligne : l'arbre entier),
    /// `usize::MAX` une fois le parcours fini (ou sans parcours).
    scanned: Arc<AtomicUsize>,
    handle: Option<JoinHandle<Result<Summary, String>>>,
}

impl ComputeTask {
    /// Lance `kind` sur `target` dans un fil à part : les images du dossier (le dossier
    /// seul, sans ses sous-dossiers), ou des images choisies ; `recreate` : efface d'abord
    /// du cache ce que le calcul remplit. `repaint` après chaque image.
    pub fn start(
        id: u64,
        target: Target,
        kind: Kind,
        recreate: bool,
        producer: CachedPreviews,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> ComputeTask {
        let done = Arc::new(AtomicUsize::new(0));
        let total = Arc::new(AtomicUsize::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let scanned = Arc::new(AtomicUsize::new(usize::MAX));
        let (folder, name) = (target.folder().to_path_buf(), target.name());
        let walked = scanned.clone();
        let (d, t, c) = (done.clone(), total.clone(), cancel.clone());
        let offline = match &target {
            Target::Offline(dir, _) => Some(dir.clone()),
            _ => None,
        };
        let handle = std::thread::spawn(move || {
            let files = match target {
                Target::Folder(dir) => {
                    if recreate {
                        tri::compute::clear(&producer.cache, &dir, kind)
                            .map_err(|e| e.to_string())?;
                    }
                    let files = tri::media::scan(&dir, 1).map_err(|e| e.to_string())?;
                    // Vues : notées dans l'index (« Toutes les photos », #561).
                    tri::index::seen(&dir, 1, &files);
                    files
                }
                // Hors ligne (#640) : tout l'arbre, noté dans l'index (c'est lui qu'on lit
                // quand le disque n'est pas là).
                Target::Offline(dir, depth) => {
                    walked.store(0, Ordering::Relaxed);
                    let files = walk_tree(&dir, depth, &c, &|n| {
                        walked.store(n, Ordering::Relaxed);
                        repaint();
                    })?;
                    walked.store(usize::MAX, Ordering::Relaxed);
                    files
                }
                Target::Images { files, .. } => {
                    if recreate {
                        tri::compute::clear_files(
                            &producer.cache,
                            &files,
                            kind,
                            &producer.settings,
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    files
                }
            };
            let step = |n: usize, of: usize| {
                d.store(n, Ordering::Relaxed);
                t.store(of, Ordering::Relaxed);
                repaint();
            };
            let summary = tri::compute::run(&files, kind, &producer, &c, &step);
            // Cache gardé sur le disque (#378) : une copie dans le cache central, sinon
            // partie avec lui.
            if let Some(dir) = offline.filter(|_| !c.load(Ordering::Relaxed)) {
                producer
                    .cache
                    .copy_to_central(&dir)
                    .map_err(|e| e.to_string())?;
            }
            Ok(summary)
        });
        ComputeTask {
            id,
            folder,
            name,
            kind,
            done,
            total,
            cancel,
            scanned,
            handle: Some(handle),
        }
    }

    /// Dossiers parcourus jusqu'ici, tant que le parcours de l'arbre n'est pas fini
    /// (préparation hors ligne) ; `None` ensuite.
    pub fn scanning(&self) -> Option<usize> {
        let n = self.scanned.load(Ordering::Relaxed);
        (n != usize::MAX).then_some(n)
    }

    /// Avancement : (faites, à faire).
    pub fn progress(&self) -> (usize, usize) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }

    /// Interrompt la tâche (le calcul en cours est abandonné s'il le permet).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Bilan, une fois la tâche finie (une seule fois) ; `None` tant qu'elle tourne.
    pub fn finished(&mut self) -> Option<Result<Summary, String>> {
        if !self.handle.as_ref()?.is_finished() {
            return None;
        }
        self.handle
            .take()?
            .join()
            .unwrap_or_else(|_| Err("panic".into()))
            .into()
    }
}

/// Parcourt `dir` et ses sous-dossiers (`depth` niveaux ; dossiers cachés et cartes
/// d'appareil écartés) **dossier par dossier**, chacun noté dans l'index dès qu'il est lu
/// (retour du 08/12/2026 : tout noté à la fin, un disque parti au milieu du parcours
/// perdait tout). `walked` reçoit le nombre de dossiers lus. Rend les images trouvées.
fn walk_tree(
    dir: &std::path::Path,
    depth: usize,
    cancel: &AtomicBool,
    walked: &dyn Fn(usize),
) -> Result<Vec<tri::media::MediaFile>, String> {
    let mut files = Vec::new();
    let mut todo = vec![(dir.to_path_buf(), 1usize)];
    let mut count = 0;
    while let Some((here, level)) = todo.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let found = match tri::media::scan(&here, 1) {
            Ok(found) => found,
            // Le dossier de départ illisible : la tâche échoue ; un sous-dossier : passé.
            Err(e) if here == dir => return Err(e.to_string()),
            Err(_) => continue,
        };
        tri::index::seen(&here, 1, &found);
        // Ses notes et ses versions aussi : complet hors ligne, même jamais ouvert.
        tri::index::note_sort_data(&found);
        files.extend(found);
        count += 1;
        walked(count);
        if level < depth {
            for sub in tri::places::subfolders(&here, false).unwrap_or_default() {
                if !tri::locate::is_camera_card(&sub) {
                    todo.push((sub, level + 1));
                }
            }
        }
    }
    files.sort_by(tri::media::compare);
    Ok(files)
}

/// Sur quoi porte un calcul.
#[derive(Clone)]
pub enum Target {
    /// Les images d'un dossier (lues au départ de la tâche).
    Folder(PathBuf),
    /// Un dossier rendu disponible hors ligne (#640) et ses sous-dossiers, sur tant de
    /// niveaux : noté dans l'index, puis son cache gardé sur le disque copié dans le
    /// cache central.
    Offline(PathBuf, usize),
    /// Des images choisies (sélection, image courante), de ce dossier.
    Images {
        /// Dossier des images.
        folder: PathBuf,
        /// Les images.
        files: Vec<tri::media::MediaFile>,
    },
}

impl Target {
    /// Dossier des images.
    pub fn folder(&self) -> &std::path::Path {
        match self {
            Target::Folder(dir) | Target::Offline(dir, _) | Target::Images { folder: dir, .. } => {
                dir
            }
        }
    }

    /// Nom à l'écran : le dossier, ou « n images ».
    pub fn name(&self) -> String {
        match self {
            Target::Folder(dir) | Target::Offline(dir, _) => crate::app::folder_name(dir),
            Target::Images { files, .. } => t!("compute-images", n = files.len()),
        }
    }
}

/// Nom d'un calcul à l'écran (barre d'état, bilans).
pub fn kind_label(kind: Kind) -> String {
    use tri::palette::SourceKind;
    match kind {
        Kind::Previews => t!("compute-previews"),
        Kind::Raw => t!("compute-raw"),
        Kind::Exposure => t!("compute-exposure"),
        Kind::Sharpness => t!("compute-sharpness"),
        Kind::Signatures => t!("compute-signatures"),
        Kind::Palette(SourceKind::Camera | SourceKind::Cover) => t!("compute-colours-camera"),
        Kind::Palette(SourceKind::Raw) => t!("compute-colours-raw"),
        Kind::Palette(SourceKind::Developed(engine)) => {
            t!("compute-palette-developed", engine = engine.name())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offline_preparation_walks_the_whole_tree() {
        // #640 : le dossier et ses sous-dossiers, lus dossier par dossier ; le compte des
        // dossiers parcourus, puis celui des images.
        let dir = tempfile::tempdir().unwrap();
        let photos = dir.path().join("photos");
        std::fs::create_dir_all(photos.join("sous/encore")).unwrap();
        std::fs::create_dir_all(photos.join(".cache")).unwrap();
        for name in ["a.jpg", "sous/b.jpg", "sous/encore/c.jpg", ".cache/d.jpg"] {
            image::RgbImage::from_pixel(32, 24, image::Rgb([40, 90, 200]))
                .save(photos.join(name))
                .unwrap();
        }
        let cache = tri::cache::Cache::open(dir.path().join("cache")).unwrap();
        let producer = || CachedPreviews {
            cache: cache.clone(),
            settings: tri::preview::Settings::default(),
            developers: tri::develop::Developers::none().into(),
        };
        let run = |depth| {
            let mut task = ComputeTask::start(
                1,
                Target::Offline(photos.clone(), depth),
                Kind::Previews,
                false,
                producer(),
                || {},
            );
            loop {
                if let Some(result) = task.finished() {
                    result.unwrap();
                    assert_eq!(task.scanning(), None, "parcours fini");
                    break task.progress();
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        assert_eq!(run(16), (3, 3), "tout l'arbre, sans le dossier caché");
        assert_eq!(run(2), (2, 2), "deux niveaux");
    }

    #[test]
    fn a_task_computes_the_folder_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let photos = dir.path().join("photos");
        std::fs::create_dir(&photos).unwrap();
        for name in ["a.jpg", "b.jpg"] {
            image::RgbImage::from_pixel(32, 24, image::Rgb([40, 90, 200]))
                .save(photos.join(name))
                .unwrap();
        }
        let cache = tri::cache::Cache::open(dir.path().join("cache")).unwrap();
        let producer = || CachedPreviews {
            cache: cache.clone(),
            settings: tri::preview::Settings::default(),
            developers: tri::develop::Developers::none().into(),
        };
        let run = |recreate| {
            let mut task = ComputeTask::start(
                1,
                Target::Folder(photos.clone()),
                Kind::Previews,
                recreate,
                producer(),
                || {},
            );
            loop {
                if let Some(result) = task.finished() {
                    assert_eq!(task.progress(), (2, 2));
                    break result.unwrap();
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        assert_eq!(run(false).computed, 2);
        assert_eq!(run(false).cached, 2, "déjà en cache : sautées");
        assert_eq!(run(true).computed, 2, "recréées");
        // Des images choisies, recréées une à une.
        let files = tri::media::scan(&photos, 1).unwrap();
        let mut task = ComputeTask::start(
            2,
            Target::Images {
                folder: photos.clone(),
                files: files[..1].to_vec(),
            },
            Kind::Previews,
            true,
            producer(),
            || {},
        );
        let summary = loop {
            if let Some(result) = task.finished() {
                break result.unwrap();
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!((summary.computed, summary.cached), (1, 0));
    }
}
