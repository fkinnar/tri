//! Surveillance du dossier ouvert : images ajoutées, retirées ou modifiées, sidecars XMP
//! modifiés par un autre logiciel (darktable…).
//!
//! Par scrutation (liste du dossier, taille et date de chaque fichier, à intervalle
//! réglable) plutôt que par les notifications du système : pas de dépendance, et le même
//! comportement sur un disque local, une carte SD ou un NAS (où les notifications manquent
//! souvent). Même principe que la surveillance des volumes ([`crate::places::Monitor`]).
//! Voir `doc/en/watch.md`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

/// Réglages de la surveillance (section `[watch]` du fichier de configuration).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WatchSettings {
    /// Intervalle de scrutation du dossier ouvert (ms) ; 0 : pas de surveillance.
    pub interval_ms: u64,
    /// Part du temps (en %) que la surveillance peut passer à relever le dossier : un
    /// relevé lent (NAS, partage GVFS) espace les suivants d'autant.
    pub max_share: u64,
}

impl Default for WatchSettings {
    fn default() -> Self {
        Self {
            interval_ms: 1000,
            max_share: 10,
        }
    }
}

impl WatchSettings {
    /// Rythme de la surveillance.
    pub fn pace(&self) -> Pace {
        Pace {
            interval: Duration::from_millis(self.interval_ms),
            max_share: self.max_share,
        }
    }
}

/// Rythme de la surveillance : un relevé toutes les `interval` au moins, et jamais plus
/// de `max_share` % du temps à relever (retour du 29/10/2026 : sur un partage GVFS, un
/// relevé prenait des minutes et le suivant repartait aussitôt, le réseau saturé).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// Intervalle minimal entre deux relevés.
    pub interval: Duration,
    /// Part du temps (en %) passée à relever, au plus (100 : pas d'espacement).
    pub max_share: u64,
}

impl From<Duration> for Pace {
    fn from(interval: Duration) -> Pace {
        Pace {
            interval,
            max_share: 100,
        }
    }
}

impl Pace {
    /// Attente avant le relevé suivant, après un relevé qui a duré `took`.
    pub fn wait_after(&self, took: Duration) -> Duration {
        let share = self.max_share.clamp(1, 100) as u32;
        let spaced = (took * 100 / share).saturating_sub(took);
        self.interval.max(spaced)
    }
}

/// Taille et date de modification d'un fichier.
type Stamp = (u64, Option<SystemTime>);

/// État d'un dossier : ses images et ses sidecars, avec taille et date. Les autres
/// fichiers (`.DS_Store`…) sont ignorés.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    images: HashMap<PathBuf, Stamp>,
    sidecars: HashMap<PathBuf, Stamp>,
}

/// Photo dont `sidecar`, créé (`created`) ou supprimé, ajoute ou retire un développement
/// ([`crate::developments`]), si elle est dans `images`.
fn development_photo(
    sidecar: &Path,
    images: &HashMap<PathBuf, Stamp>,
    created: bool,
) -> Option<PathBuf> {
    let name = sidecar.file_name()?.to_string_lossy().to_lowercase();
    let dir = photo_dir(sidecar);
    let in_folder = |image: &str| {
        images
            .keys()
            .find(|p| {
                p.parent() == dir
                    && p.file_name()
                        .is_some_and(|n| n.to_string_lossy().to_lowercase() == image)
            })
            .cloned()
    };
    if let Some(image) = name.strip_suffix(".rrdata") {
        // Le `.rrdata` principal n'ajoute un développement que s'il a des réglages : celui
        // qu'une note crée (`[sidecars.rapidraw] create`) ne doit pas relire le dossier ni
        // relancer les rendus (retour du 31/10/2026 : vingt notes, vingt relances). Une
        // copie virtuelle (`IMG.RAF.<id>.rrdata`) en est toujours un.
        if let Some(photo) = in_folder(image) {
            return (!created || crate::rrdata::file_is_development(sidecar)).then_some(photo);
        }
        return in_folder(image.rsplit_once('.')?.0);
    }
    // Profils de RawTherapee / ART (31/10/2026) : la photo, si le profil développe.
    for extension in [".pp3", ".arp"] {
        if let Some(image) = name.strip_suffix(extension) {
            let photo = in_folder(image)?;
            return (!created || crate::pp3::file_is_development(sidecar)).then_some(photo);
        }
    }
    // greycard (#624) : la photo, si le `.gcd` développe (il en écrit un dès qu'on note).
    if let Some(image) = name.strip_suffix(".gcd") {
        let photo = in_folder(image)?;
        return (!created || crate::gcd::file_is_development(sidecar)).then_some(photo);
    }
    let image = name.strip_suffix(".xmp")?;
    if let Some(photo) = in_folder(image) {
        // Le XMP de la photo : un développement darktable s'il en vient (supprimé : on ne
        // peut plus le lire, la liste est relue).
        return (!created || crate::developments::file_is_darktable(sidecar)).then_some(photo);
    }
    // Un clone (`IMG_01.RAF.xmp`) : de darktable aussi, un sidecar orphelin d'un autre
    // logiciel n'ajoute pas d'image.
    let (original, _) = crate::media::clone_name(image)?;
    let photo = in_folder(&original)?;
    (!created || crate::developments::file_is_darktable(sidecar)).then_some(photo)
}

/// Un sidecar modifié qui décrit maintenant le développement principal d'une photo de
/// `images`, pas encore enregistré : la photo. XMP de darktable (historique non vide),
/// `.rrdata` principal avec réglages, profil `.pp3` / `.arp` avec une section de réglages.
fn became_development(sidecar: &Path, images: &HashMap<PathBuf, Stamp>) -> Option<PathBuf> {
    use crate::develop::Engine;
    let name = sidecar.file_name()?.to_string_lossy().to_lowercase();
    let (engine, developed): (Engine, fn(&Path) -> bool) = if name.ends_with(".xmp") {
        (Engine::Darktable, crate::developments::file_is_darktable)
    } else if name.ends_with(".rrdata") {
        (Engine::RapidRaw, crate::rrdata::file_is_development)
    } else if name.ends_with(".pp3") {
        (Engine::RawTherapee, crate::pp3::file_is_development)
    } else if name.ends_with(".arp") {
        (Engine::Art, crate::pp3::file_is_development)
    } else if name.ends_with(".gcd") {
        (Engine::Greycard, crate::gcd::file_is_development)
    } else {
        return None;
    };
    // Le sidecar principal : `IMG.RAF.<ext>` d'une image du dossier (pas un clone
    // `IMG_01.RAF.xmp` ni une copie virtuelle `IMG.RAF.<id>.rrdata`) ; celui de greycard
    // peut être dans `.greycard/`.
    let photo = photo_dir(sidecar)?.join(sidecar.file_stem()?);
    if !images.contains_key(&photo) {
        return None;
    }
    // Greycard (05/12/2026) : l'original et ses versions dans un seul `.gcd` ; une version
    // ajoutée, retirée ou renommée dans Greycard change la liste.
    if engine == Engine::Greycard {
        use crate::developments::Copy;
        let now: Vec<(Copy, Option<String>)> = crate::gcd::file_lines(sidecar)
            .into_iter()
            .map(|line| match line {
                None => (Copy::Main, None),
                Some((id, name)) => {
                    let name = name.trim().to_string();
                    (Copy::Virtual(id), (!name.is_empty()).then_some(name))
                }
            })
            .collect();
        let known: Vec<(Copy, Option<String>)> = crate::developments::of(&photo)
            .into_iter()
            .filter(|d| d.engine == Engine::Greycard)
            .map(|d| {
                let name = d.version_name();
                (d.copy, name)
            })
            .collect();
        return (now != known).then_some(photo);
    }
    let known = crate::developments::Development {
        engine,
        copy: crate::developments::Copy::Main,
        photo: photo.clone(),
        sidecar: sidecar.to_path_buf(),
    };
    (crate::developments::get(&known.path()).is_none() && developed(sidecar)).then_some(photo)
}

/// Dossier des photos de `sidecar` : le sien, ou celui au-dessus pour le dossier caché de
/// greycard (`.greycard/IMG.RAF.gcd`).
fn photo_dir(sidecar: &Path) -> Option<&Path> {
    let parent = sidecar.parent()?;
    if parent.file_name().is_some_and(|n| n == crate::gcd::FOLDER) {
        parent.parent()
    } else {
        Some(parent)
    }
}

/// Vrai si `path` est un sidecar : XMP, RapidRAW (`.rrdata`), RawTherapee (`.pp3`), ART
/// (`.arp`) ou greycard (`.gcd`), casse ignorée.
fn is_sidecar(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        ["xmp", "rrdata", "pp3", "arp", "gcd"]
            .iter()
            .any(|s| e.eq_ignore_ascii_case(s))
    })
}

impl Snapshot {
    /// État actuel de `dir` (le dossier seul, sans sous-dossiers).
    pub fn of(dir: &Path) -> std::io::Result<Snapshot> {
        Snapshot::of_depth(dir, 1)
    }

    /// État actuel de `dir` sur `depth` niveaux (1 : le dossier seul), comme
    /// `media::scan` : dossiers cachés écartés.
    pub fn of_depth(dir: &Path, depth: usize) -> std::io::Result<Snapshot> {
        let mut snapshot = Snapshot::default();
        std::fs::read_dir(dir)?;
        let entries = walkdir::WalkDir::new(dir)
            .min_depth(1)
            .max_depth(depth.max(1))
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !crate::media::is_hidden_dir(e))
            .flatten();
        // greycard (#624) : ses sidecars du dossier caché `.greycard/`, comme à côté.
        let hidden = |d: &Path, snapshot: &mut Snapshot| {
            for e in std::fs::read_dir(d.join(crate::gcd::FOLDER))
                .into_iter()
                .flatten()
                .flatten()
            {
                let p = e.path();
                if is_sidecar(&p)
                    && let Ok(meta) = e.metadata()
                    && meta.is_file()
                {
                    snapshot
                        .sidecars
                        .insert(p, (meta.len(), meta.modified().ok()));
                }
            }
        };
        hidden(dir, &mut snapshot);
        for entry in entries {
            let path = entry.path().to_path_buf();
            if entry.file_type().is_dir() {
                hidden(&path, &mut snapshot);
                continue;
            }
            let sidecar = is_sidecar(&path);
            if !sidecar && crate::media::kind_of(&path).is_none() {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let stamp = (meta.len(), meta.modified().ok());
            if sidecar {
                snapshot.sidecars.insert(path, stamp);
            } else {
                snapshot.images.insert(path, stamp);
            }
        }
        Ok(snapshot)
    }

    /// Ce qui a changé de `self` à `newer`.
    pub fn changes(&self, newer: &Snapshot) -> Changes {
        fn diff(old: &HashMap<PathBuf, Stamp>, new: &HashMap<PathBuf, Stamp>) -> Vec<PathBuf> {
            let mut changed: Vec<PathBuf> = new
                .iter()
                .filter(|(p, s)| old.get(*p) != Some(s))
                .map(|(p, _)| p.clone())
                .chain(old.keys().filter(|p| !new.contains_key(*p)).cloned())
                .collect();
            changed.sort();
            changed
        }
        let mut images = diff(&self.images, &newer.images);
        // Développement créé ou supprimé ailleurs (clone darktable `IMG_01.RAF.xmp`,
        // `IMG.RAF.xmp` écrit par darktable, `IMG.RAF.rrdata` ou une copie virtuelle) : une
        // vignette de plus ou de moins, la liste est à relire (la photo est signalée).
        let appeared = newer
            .sidecars
            .keys()
            .filter(|p| !self.sidecars.contains_key(*p))
            .map(|p| (p, true));
        let gone = self
            .sidecars
            .keys()
            .filter(|p| !newer.sidecars.contains_key(*p))
            .map(|p| (p, false));
        for (sidecar, created) in appeared.chain(gone) {
            if let Some(photo) = development_photo(sidecar, &newer.images, created) {
                images.push(photo);
            }
        }
        // Le sidecar de notes d'une photo réécrit par son logiciel (importée après le
        // tri) : son développement apparaît. XMP de darktable d'abord ; puis (retour du
        // 31/10/2026 : un profil RawTherapee créé par la note, rempli ensuite dans
        // RawTherapee, n'entrait pas dans la pile tant que le dossier n'était pas
        // rouvert) le `.rrdata` principal et les profils `.pp3` / `.arp`.
        for (sidecar, stamp) in &newer.sidecars {
            let changed = self.sidecars.get(sidecar).is_some_and(|old| old != stamp);
            if changed && let Some(photo) = became_development(sidecar, &newer.images) {
                images.push(photo);
            }
        }
        images.sort();
        images.dedup();
        Changes {
            images,
            sidecars: diff(&self.sidecars, &newer.sidecars),
            redeveloped: Vec::new(),
        }
    }
}

/// Changements d'un dossier : fichiers ajoutés, retirés ou modifiés, triés.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Images (la liste du dossier est à relire).
    pub images: Vec<PathBuf>,
    /// Sidecars XMP (les notes de leurs images sont à relire).
    pub sidecars: Vec<PathBuf>,
    /// Parmi `sidecars`, ceux dont le **développement** a changé (pas seulement une
    /// note) : rempli par la surveillance ([`FolderWatch`]), d'après l'empreinte de rendu
    /// connue avant ([`crate::develop::known_render_stamp`]). Un sidecar jamais rendu ni
    /// montré n'y est pas.
    pub redeveloped: Vec<PathBuf>,
}

/// Empreinte de rendu connue de chacun de `sidecars`, avant d'oublier leurs relevés.
fn known_developments(sidecars: &[PathBuf]) -> Vec<(PathBuf, String)> {
    sidecars
        .iter()
        .filter_map(|s| Some((s.clone(), crate::develop::known_render_stamp(s)?)))
        .collect()
}

/// Ceux de `known` dont le développement n'est plus celui d'avant (relus ; un sidecar
/// supprimé n'en est pas : son développement a disparu, la liste est relue).
fn redeveloped(known: Vec<(PathBuf, String)>) -> Vec<PathBuf> {
    known
        .into_iter()
        .filter(|(sidecar, before)| {
            sidecar.is_file() && crate::develop::render_stamp(sidecar) != *before
        })
        .map(|(sidecar, _)| sidecar)
        .collect()
}

impl Changes {
    /// Vrai si rien n'a changé.
    pub fn is_empty(&self) -> bool {
        self.images.is_empty() && self.sidecars.is_empty()
    }
}

/// Surveillance d'un dossier dans un fil à part. Un changement n'est signalé qu'une fois
/// le dossier **stable** pendant un intervalle : une copie en cours (fichiers qui
/// arrivent, taille qui grandit) donne un seul signal, à la fin. S'arrête quand on la
/// lâche.
pub struct FolderWatch {
    stop: Arc<AtomicBool>,
    /// Resynchronisations demandées ([`FolderWatch::sync`]), faites par le fil.
    resync: Arc<AtomicU64>,
    /// Relevé demandé tout de suite ([`FolderWatch::check_now`]).
    hurry: Arc<AtomicBool>,
    dir: PathBuf,
    depth: usize,
    thread: Option<JoinHandle<()>>,
}

impl FolderWatch {
    /// Surveille `dir` toutes les `interval` ; `on_change` reçoit les changements depuis le
    /// dernier signal. Un dossier illisible (carte retirée) ne signale rien.
    pub fn start(
        dir: &Path,
        interval: impl Into<Pace>,
        on_change: impl Fn(Changes) + Send + 'static,
    ) -> FolderWatch {
        FolderWatch::start_depth(dir, 1, interval, on_change)
    }

    /// [`FolderWatch::start`], sur `depth` niveaux de sous-dossiers (1 : le dossier seul ;
    /// dossier ouvert avec ses sous-dossiers).
    pub fn start_depth(
        dir: &Path,
        depth: usize,
        interval: impl Into<Pace>,
        on_change: impl Fn(Changes) + Send + 'static,
    ) -> FolderWatch {
        let known = Snapshot::of_depth(dir, depth).unwrap_or_default();
        FolderWatch::start_from(dir, depth, interval, known, on_change)
    }

    /// [`FolderWatch::start_depth`] à partir de l'état `known`, déjà relevé (en fond, avec
    /// les notes du dossier : [`crate::folder::Loading`]) : rien à relire sur le disque au
    /// démarrage, un accès par fichier sur un disque lent (issue n° 15).
    pub fn start_from(
        dir: &Path,
        depth: usize,
        interval: impl Into<Pace>,
        known: Snapshot,
        on_change: impl Fn(Changes) + Send + 'static,
    ) -> FolderWatch {
        let pace = interval.into();
        let stop = Arc::new(AtomicBool::new(false));
        let resync = Arc::new(AtomicU64::new(0));
        let hurry = Arc::new(AtomicBool::new(false));
        let thread = {
            let (stop, resync, dir) = (stop.clone(), resync.clone(), dir.to_path_buf());
            let hurry = hurry.clone();
            let mut known = known;
            std::thread::Builder::new()
                .name("tri-watch".into())
                .spawn(move || {
                    // Dernier état vu, pour juger de la stabilité.
                    let mut last: Option<Snapshot> = None;
                    let mut wait = pace.interval;
                    // Dernière resynchronisation faite.
                    let mut synced = 0;
                    while !stop.load(Ordering::Relaxed) {
                        std::thread::park_timeout(wait);
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        let asked = resync.load(Ordering::Acquire);
                        let started = std::time::Instant::now();
                        let read = Snapshot::of_depth(&dir, depth);
                        wait = pace.wait_after(started.elapsed());
                        // Relevé demandé ([`FolderWatch::check_now`]) : celui qui le
                        // confirme n'attend pas l'espacement d'un disque lent.
                        if hurry.swap(false, Ordering::AcqRel) {
                            wait = wait.min(pace.interval);
                        }
                        // Resynchronisation demandée pendant ce relevé : il a pu voir la
                        // moitié d'un changement fait par tri, relevé refait tout de suite.
                        if resync.load(Ordering::Acquire) != asked {
                            last = None;
                            wait = Duration::ZERO;
                            continue;
                        }
                        let Ok(now) = read else {
                            last = None;
                            continue;
                        };
                        // Relevé commencé après les changements faits par tri : il devient
                        // la référence, sans rien signaler.
                        if asked != synced {
                            synced = asked;
                            known = now.clone();
                            last = Some(now);
                            wait = pace.interval;
                            continue;
                        }
                        let stable = last.as_ref() == Some(&now);
                        last = Some(now.clone());
                        if !stable {
                            continue;
                        }
                        let mut changes = known.changes(&now);
                        known = now;
                        if !changes.is_empty() {
                            let developments = known_developments(&changes.sidecars);
                            // Relevés retenus des fichiers changés : à refaire (les rendus
                            // d'une image développée ailleurs se recalculent).
                            crate::cache::forget_stamps(
                                changes
                                    .images
                                    .iter()
                                    .chain(&changes.sidecars)
                                    .map(PathBuf::as_path),
                            );
                            changes.redeveloped = redeveloped(developments);
                            on_change(changes);
                        }
                    }
                })
                .ok()
        };
        FolderWatch {
            stop,
            resync,
            hurry,
            dir: dir.to_path_buf(),
            depth,
            thread,
        }
    }

    /// Dossier surveillé.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Niveaux surveillés (1 : le dossier seul).
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Prend l'état actuel pour référence, sans rien signaler : après un changement fait
    /// par `tri` lui-même (note, renommage, corbeille, dossier relu), déjà pris en compte.
    /// Le relevé est fait par le fil de la surveillance, tout de suite, sans attendre
    /// (16/11/2026 : relevé sur place, chaque note posée sur un montage iCloud figeait
    /// l'interface).
    pub fn sync(&self) {
        self.resync.fetch_add(1, Ordering::AcqRel);
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }

    /// Relève le dossier tout de suite, sans attendre l'intervalle ni l'espacement d'un
    /// disque lent (idée de l'utilisateur, 30/12/2026 : la fenêtre reprend le focus, on
    /// revient d'un autre logiciel qui a peut-être changé des sidecars). Un changement
    /// reste signalé une fois le dossier stable : le relevé qui le confirme suit après un
    /// intervalle au plus.
    pub fn check_now(&self) {
        self.hurry.store(true, Ordering::Release);
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }
}

impl FolderWatch {
    /// Arrête la surveillance sans attendre la fin d'un relevé en cours (fermeture de
    /// l'application).
    pub fn detach(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
        }
    }
}

impl Drop for FolderWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_read_spaces_the_next_ones() {
        let pace = WatchSettings::default().pace();
        let ms = Duration::from_millis;
        assert_eq!(
            pace.wait_after(ms(5)),
            ms(1000),
            "dossier local : l'intervalle"
        );
        assert_eq!(
            pace.wait_after(ms(3000)),
            ms(27_000),
            "10 % du temps au plus"
        );
        let flat = Pace::from(ms(20));
        assert_eq!(
            flat.wait_after(ms(3000)),
            ms(20),
            "100 % : pas d'espacement"
        );
    }
    use std::sync::mpsc;

    #[test]
    fn a_darktable_clone_created_or_deleted_elsewhere_changes_the_images() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        std::fs::write(d.join("A.RAF.xmp"), b"<x/>").unwrap();
        let before = Snapshot::of(d).unwrap();
        // Un sidecar orphelin d'un autre logiciel (sans marque darktable) : pas une image.
        std::fs::write(d.join("A_02.RAF.xmp"), b"<x/>").unwrap();
        assert!(before.changes(&Snapshot::of(d).unwrap()).images.is_empty());
        std::fs::remove_file(d.join("A_02.RAF.xmp")).unwrap();
        let before = Snapshot::of(d).unwrap();
        std::fs::write(
            d.join("A_01.RAF.xmp"),
            r#"<x darktable:xmp_version="5" darktable:history_end="1"/>"#,
        )
        .unwrap();
        let after = Snapshot::of(d).unwrap();
        let changes = before.changes(&after);
        assert_eq!(
            changes.images,
            [d.join("A.RAF")],
            "clone créé : la photo est à relire"
        );
        assert_eq!(changes.sidecars, [d.join("A_01.RAF.xmp")]);
        assert_eq!(after.changes(&before).images, [d.join("A.RAF")], "supprimé");
        // Simple note changée : pas une image de plus.
        std::fs::write(d.join("A.RAF.xmp"), b"<x a=\"1\"/>").unwrap();
        assert!(after.changes(&Snapshot::of(d).unwrap()).images.is_empty());
    }

    #[test]
    fn a_rating_only_rrdata_is_a_sidecar_change_not_an_image_change() {
        // 31/10/2026 : le `.rrdata` qu'une note crée relisait le dossier et relançait les
        // rendus ; seul un `.rrdata` avec réglages (ou une copie virtuelle) est un
        // développement de plus.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        let before = Snapshot::of(d).unwrap();
        std::fs::write(
            d.join("A.RAF.rrdata"),
            br#"{"version": 1, "rating": 3, "adjustments": null}"#,
        )
        .unwrap();
        let after = Snapshot::of(d).unwrap();
        let changes = before.changes(&after);
        assert!(
            changes.images.is_empty(),
            "note seule : pas d'image de plus"
        );
        assert_eq!(changes.sidecars, [d.join("A.RAF.rrdata")]);
        // Avec des réglages : un développement, la photo est à relire.
        std::fs::remove_file(d.join("A.RAF.rrdata")).unwrap();
        let before = Snapshot::of(d).unwrap();
        std::fs::write(
            d.join("A.RAF.rrdata"),
            br#"{"rating": 3, "adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        assert_eq!(
            before.changes(&Snapshot::of(d).unwrap()).images,
            [d.join("A.RAF")]
        );
        // Une copie virtuelle : toujours un développement.
        let before = Snapshot::of(d).unwrap();
        std::fs::write(d.join("A.RAF.c33b94.rrdata"), b"{}").unwrap();
        assert_eq!(
            before.changes(&Snapshot::of(d).unwrap()).images,
            [d.join("A.RAF")]
        );
    }

    #[test]
    fn a_greycard_sidecar_in_its_hidden_folder_is_watched() {
        // #624 : `.greycard/A.RAF.gcd`, notes seules puis retouché dans greycard.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        let hidden = d.join(crate::gcd::FOLDER);
        std::fs::create_dir(&hidden).unwrap();
        let before = Snapshot::of(d).unwrap();
        let gcd = hidden.join("A.RAF.gcd");
        std::fs::write(&gcd, br#"{"meta": {"rating": 3}, "saved": 1}"#).unwrap();
        let changes = before.changes(&Snapshot::of(d).unwrap());
        assert!(
            changes.images.is_empty(),
            "note seule : pas d'image de plus"
        );
        assert_eq!(changes.sidecars, std::slice::from_ref(&gcd));
        let before = Snapshot::of(d).unwrap();
        std::fs::write(
            &gcd,
            br#"{"current": {"light": {"exposure": 1}, "version": 10}, "saved": 2}"#,
        )
        .unwrap();
        assert_eq!(
            before.changes(&Snapshot::of(d).unwrap()).images,
            [d.join("A.RAF")],
            "retouché : un développement de plus"
        );
    }

    #[test]
    fn a_version_made_or_renamed_in_greycard_reloads_its_photo() {
        // 05/12/2026 : versions dans le même `.gcd` ; ajoutée ou renommée, la liste des
        // développements de la photo est relue ; une note posée, non.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let photo = d.join("V.RAF");
        std::fs::write(&photo, b"x").unwrap();
        let gcd = d.join("V.RAF.gcd");
        let main = r#"{"current": {"light": {"exposure": 1}, "version": 10}, "saved": 1"#;
        std::fs::write(&gcd, format!("{main}}}")).unwrap();
        let register = || {
            let names = vec!["v.raf.gcd".to_string()];
            let found = crate::developments::find(
                &photo,
                &names,
                &|_| false,
                &|_| false,
                &|_| false,
                &|_| false,
                &|g| crate::gcd::file_lines(g),
            );
            crate::developments::set_for(&photo, &found);
        };
        register();
        let step = |content: String| {
            let before = Snapshot::of(d).unwrap();
            std::fs::write(&gcd, content).unwrap();
            before.changes(&Snapshot::of(d).unwrap()).images
        };
        assert!(
            step(format!(r#"{main}, "meta": {{"rating": 4}}}}"#)).is_empty(),
            "une note"
        );
        let version = |name: &str| {
            format!(
                r#"{main}, "versions": [{{"id": "0123456789abcdef", "name": "{name}", "line": {{}}}}]}}"#
            )
        };
        assert_eq!(
            step(version("Warm")),
            std::slice::from_ref(&photo),
            "une version de plus"
        );
        register();
        assert!(step(version("Warm") + " ").is_empty(), "rien de changé");
        assert_eq!(
            step(version("Cool")),
            std::slice::from_ref(&photo),
            "renommée"
        );
        crate::developments::set_for(&photo, &[]);
    }

    #[test]
    fn a_profile_filled_by_its_software_becomes_a_development() {
        // 31/10/2026 : le `.pp3` créé par la note (notes seules), puis rempli dans
        // RawTherapee : un développement de plus sans rouvrir le dossier. Même chose pour
        // le `.rrdata` principal ; un profil qui reste réduit aux notes ne compte pas.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        std::fs::write(d.join("B.RAF"), b"x").unwrap();
        std::fs::write(d.join("A.RAF.pp3"), b"[General]\nRank=2\n").unwrap();
        std::fs::write(
            d.join("B.RAF.rrdata"),
            br#"{"rating": 1, "adjustments": null}"#,
        )
        .unwrap();
        let before = Snapshot::of(d).unwrap();
        // Même seconde possible : une taille différente suffit à l'empreinte.
        std::fs::write(
            d.join("A.RAF.pp3"),
            b"[General]\nRank=2\n\n[Exposure]\nCompensation=1.5\n",
        )
        .unwrap();
        std::fs::write(
            d.join("B.RAF.rrdata"),
            br#"{"rating": 1, "adjustments": {"exposure": 0.5}}"#,
        )
        .unwrap();
        let changes = before.changes(&Snapshot::of(d).unwrap());
        assert_eq!(changes.images, [d.join("A.RAF"), d.join("B.RAF")]);
        // Encore des notes seules (autre note) : un simple changement de sidecar.
        let before = Snapshot::of(d).unwrap();
        std::fs::write(d.join("A.RAF.arp"), b"[General]\nRank=1\n").unwrap();
        let before2 = Snapshot::of(d).unwrap();
        assert!(
            before.changes(&before2).images.is_empty(),
            "profil de notes créé"
        );
        std::fs::write(d.join("A.RAF.arp"), b"[General]\nRank=5\nColorLabel=1\n").unwrap();
        let changes = before2.changes(&Snapshot::of(d).unwrap());
        assert!(changes.images.is_empty(), "toujours des notes seules");
        assert_eq!(changes.sidecars, [d.join("A.RAF.arp")]);
    }

    #[test]
    fn snapshots_see_images_and_sidecars_only() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"raw").unwrap();
        std::fs::write(d.join(".DS_Store"), b"x").unwrap();
        std::fs::write(d.join("notes.txt"), b"x").unwrap();
        let before = Snapshot::of(d).unwrap();
        std::fs::write(d.join("B.jpg"), b"jpeg").unwrap();
        std::fs::write(d.join("A.RAF.xmp"), b"<x/>").unwrap();
        std::fs::write(d.join("A.RAF"), b"raw, plus long").unwrap();
        std::fs::write(d.join("autre.txt"), b"x").unwrap();
        let after = Snapshot::of(d).unwrap();
        let changes = before.changes(&after);
        assert_eq!(changes.images, [d.join("A.RAF"), d.join("B.jpg")]);
        assert_eq!(changes.sidecars, [d.join("A.RAF.xmp")]);
        std::fs::remove_file(d.join("B.jpg")).unwrap();
        let removed = after.changes(&Snapshot::of(d).unwrap());
        assert_eq!(removed.images, [d.join("B.jpg")]);
        assert!(removed.sidecars.is_empty());
        assert!(after.changes(&after).is_empty());
    }

    #[test]
    fn a_development_changed_elsewhere_is_told_apart_from_a_rating() {
        // Idée de l'utilisateur, 17/12/2026 : prévenir quand le développement d'une
        // couverture change ; une note posée ailleurs dans le même sidecar n'en est pas un.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_path_buf();
        std::fs::write(d.join("A.RAF"), b"raw").unwrap();
        let sidecar = d.join("A.RAF.xmp");
        let xmp = |history: &str, rating: &str| {
            format!(
                r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:darktable="http://darktable.sf.net/" xmp:Rating="{rating}" darktable:history_end="{history}"/></rdf:RDF></x:xmpmeta>"#
            )
        };
        std::fs::write(&sidecar, xmp("3", "1")).unwrap();
        // Déjà rendu ou montré : son empreinte est connue.
        crate::develop::render_stamp(&sidecar);
        let (tx, rx) = mpsc::channel();
        let watch = FolderWatch::start(&d, Duration::from_millis(20), move |c| {
            let _ = tx.send(c);
        });
        std::fs::write(&sidecar, xmp("3", "45")).unwrap();
        let changes = rx.recv_timeout(Duration::from_secs(5)).expect("signalé");
        assert_eq!(changes.sidecars, std::slice::from_ref(&sidecar));
        assert!(changes.redeveloped.is_empty(), "une note seulement");
        std::fs::write(&sidecar, xmp("12", "45")).unwrap();
        let changes = rx.recv_timeout(Duration::from_secs(5)).expect("signalé");
        assert_eq!(
            changes.redeveloped,
            std::slice::from_ref(&sidecar),
            "redéveloppé"
        );
        drop(watch);
        // Un sidecar jamais rendu ni montré : rien à dire.
        let other = d.join("B.RAF.xmp");
        std::fs::write(&other, xmp("3", "0")).unwrap();
        assert!(redeveloped(known_developments(&[other])).is_empty());
    }

    #[test]
    fn a_change_is_reported_once_the_folder_is_stable() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_path_buf();
        let (tx, rx) = mpsc::channel();
        let watch = FolderWatch::start(&d, Duration::from_millis(20), move |c| {
            let _ = tx.send(c);
        });
        std::fs::write(d.join("A.jpg"), b"jpeg").unwrap();
        let changes = rx.recv_timeout(Duration::from_secs(5)).expect("signalé");
        assert_eq!(changes.images, [d.join("A.jpg")]);
        // Changement fait par tri lui-même, puis resynchronisé : rien n'est signalé.
        std::fs::write(d.join("B.jpg"), b"jpeg").unwrap();
        watch.sync();
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
        drop(watch);
    }

    #[test]
    fn a_check_asked_for_does_not_wait_for_the_interval() {
        // Idée du 30/12/2026 : au retour dans la fenêtre, le dossier est relevé tout de
        // suite. Ici l'intervalle est d'une minute : seuls les relevés demandés passent
        // (le premier voit le changement, le second le confirme).
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_path_buf();
        let (tx, rx) = mpsc::channel();
        let watch = FolderWatch::start(&d, Duration::from_secs(60), move |c| {
            let _ = tx.send(c);
        });
        std::fs::write(d.join("A.jpg"), b"jpeg").unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
        let started = std::time::Instant::now();
        let changes = loop {
            watch.check_now();
            if let Ok(changes) = rx.recv_timeout(Duration::from_millis(50)) {
                break changes;
            }
            assert!(started.elapsed() < Duration::from_secs(5), "jamais signalé");
        };
        assert_eq!(changes.images, [d.join("A.jpg")]);
        drop(watch);
    }
}
