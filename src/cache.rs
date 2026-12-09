//! Cache persistant des images calculées (vignettes, aperçus standard, 1:1).
//!
//! Un fichier JPEG par entrée, rangé par niveau ; aucune base de données. La clé dépend du
//! fichier source (chemin, taille, date de modification) et des paramètres de calcul : si
//! l'un change, l'ancienne entrée n'est simplement plus trouvée. Voir `doc/en/cache.md`.
//!
//! Entrées rangées par dossier d'origine (23/10/2026) : `<niveau>/<dossier>/<clé>`, où
//! `<dossier>` est un hash du dossier de la photo. Vider le cache d'un dossier
//! ([`Cache::clear_folder`]) n'a donc besoin ni des réglages ni de la taille de l'écran
//! qui entrent dans les clés.
//!
//! Cache sur le disque des photos (24/10/2026, issue n° 55 ; dans `.tri/cache` depuis
//! le 11/11/2026, issue n° 378) : la racine de l'interrupteur « garder les données de tri
//! ici » ([`crate::store`], [`disk_dir`]), un disque ou n'importe quel dossier, y garde le
//! cache de toutes les photos en dessous, rangé par chemin *relatif* à cette racine ; la clé ne contient que le nom du
//! fichier (le dossier est dans le rangement). Branché sur un autre ordinateur, monté
//! ailleurs, le disque garde son cache.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::bitmap::Bitmap;
use crate::jpeg::{self, Chroma};

/// Version du format du cache. L'incrémenter rend toutes les anciennes entrées invisibles.
/// v2 (23/10/2026) : entrées rangées par dossier d'origine. v3 (24/10/2026) : clé sans le
/// chemin du dossier (cache sur le disque des photos), source de chaque dossier notée.
/// v4 (25/10/2026) : date de modification prise au quart d'heure près ([`ZONE_STEP_NS`]).
/// v5 (19/11/2026) : date de modification à 2 s près ([`FAT_STEP_NS`]).
const FORMAT_VERSION: &str = "v5";

/// Formats précédents, supprimés en fond à l'ouverture (invisibles, ils ne feraient
/// qu'occuper le disque).
const OLD_FORMATS: [&str; 4] = ["v1", "v2", "v3", "v4"];

/// Pas des fuseaux horaires (15 min, en nanosecondes). La clé ne garde de la date de
/// modification que le reste de sa division par ce pas : un disque FAT32 note ses dates en
/// heure locale, et un changement d'heure ou de fuseau les décale toutes d'un multiple de
/// ce pas (issue n° 74 : tout le cache d'une clé USB recalculé au passage à l'heure
/// d'hiver). Une vraie modification change la taille, ou la date d'autre chose qu'un
/// multiple exact de ce pas. Constante du calendrier, pas un réglage.
const ZONE_STEP_NS: u128 = 15 * 60 * 1_000_000_000;

/// Précision des dates de modification de FAT32 (2 s, en nanosecondes). La clé ne garde la
/// date qu'à ce pas près : une photo copiée sur une clé FAT32 (ou exFAT, au centième) y perd
/// ses fractions de seconde, et tout le cache emporté avec le dossier était recalculé. Linux
/// et macOS tronquent à la tranche de 2 s, Windows arrondit à la suivante : une entrée
/// absente est aussi cherchée dans la tranche précédente ([`Key::earlier`]). Constante du
/// système de fichiers, pas un réglage.
const FAT_STEP_NS: u128 = 2 * 1_000_000_000;

/// Dossier qui garde, à la racine de l'interrupteur « garder les données de tri ici »
/// ([`crate::store`]), le cache des photos qui sont dessous ([`Cache::use_disk`]) :
/// `<racine>/.tri/cache`.
pub fn disk_dir(root: &Path) -> PathBuf {
    crate::store::cache_dir(root)
}

/// Fichier de chaque dossier d'entrées : le dossier de photos d'origine (chemin absolu
/// dans le cache central, relatif à la racine sur un disque), pour déplacer les entrées
/// entre les deux.
const SOURCE: &str = ".source";

/// Longueur (caractères hexadécimaux) du nom du dossier d'une entrée.
const FOLDER_ID_LEN: usize = 16;

/// Qualité JPEG des entrées par défaut (voir [`Cache::with_quality`]).
pub const DEFAULT_JPEG_QUALITY: u8 = 90;

/// Niveau de détail d'une entrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// Vignette de la grille.
    Thumbnail,
    /// Aperçu plein écran tiré du JPEG embarqué par le boîtier (RAW seulement) : immédiat,
    /// mais reflète les réglages du boîtier, pas les données RAW.
    Embedded,
    /// Aperçu plein écran, à la taille configurée (rendu RAW, ou image plate décodée).
    Standard,
    /// JPEG embarqué du RAW à sa taille d'origine (1:1 du JPEG boîtier), à la demande.
    EmbeddedFull,
    /// Rendu complet (zoom 100 %).
    Full,
    /// Analyse de l'exposition ([`crate::exposure::Exposure`]) : histogrammes, saturés /
    /// bouchés, masque. Entrée binaire, pas une image (voir [`Cache::get_bytes`]).
    Exposure,
    /// Score de netteté ([`crate::sharpness::Score`]). Entrée binaire.
    Sharpness,
    /// Empreinte de regroupement ([`crate::similarity::Signature`]). Entrée binaire.
    Similarity,
    /// Image développée par un logiciel externe ([`crate::develop`]), à la taille de
    /// l'aperçu standard : le JPEG du logiciel, rangé tel quel. Un niveau par logiciel :
    /// une image développée dans deux logiciels a deux rendus.
    Developed(crate::develop::Engine),
    /// Palette de couleurs ([`crate::palette::Palette`]) tirée d'une source (#492) : un
    /// niveau par source. Entrée binaire.
    Palette(crate::palette::Source),
}

impl Level {
    /// Tous les niveaux.
    pub const ALL: [Level; 18] = [
        Level::Thumbnail,
        Level::Embedded,
        Level::Standard,
        Level::EmbeddedFull,
        Level::Full,
        Level::Exposure,
        Level::Sharpness,
        Level::Similarity,
        Level::Developed(crate::develop::Engine::Darktable),
        Level::Developed(crate::develop::Engine::RapidRaw),
        Level::Developed(crate::develop::Engine::RawTherapee),
        Level::Developed(crate::develop::Engine::Art),
        Level::Palette(crate::palette::Source::Camera),
        Level::Palette(crate::palette::Source::Raw),
        Level::Palette(crate::palette::Source::Developed(
            crate::develop::Engine::Darktable,
        )),
        Level::Palette(crate::palette::Source::Developed(
            crate::develop::Engine::RapidRaw,
        )),
        Level::Palette(crate::palette::Source::Developed(
            crate::develop::Engine::RawTherapee,
        )),
        Level::Palette(crate::palette::Source::Developed(
            crate::develop::Engine::Art,
        )),
    ];

    /// Vrai pour les niveaux qui sont des images (JPEG) ; faux pour les analyses
    /// (binaire).
    pub fn is_image(self) -> bool {
        !matches!(
            self,
            Level::Exposure | Level::Sharpness | Level::Similarity | Level::Palette(_)
        )
    }

    fn dir_name(self) -> &'static str {
        match self {
            Self::Thumbnail => "thumbnail",
            Self::Embedded => "embedded",
            Self::EmbeddedFull => "embedded-full",
            Self::Standard => "standard",
            Self::Full => "full",
            Self::Exposure => "exposure",
            Self::Sharpness => "sharpness",
            Self::Similarity => "similarity",
            // darktable garde le nom d'avant les autres logiciels : son cache reste valable.
            Self::Developed(crate::develop::Engine::Darktable) => "developed",
            Self::Developed(crate::develop::Engine::RapidRaw) => "developed-rapidraw",
            Self::Developed(crate::develop::Engine::RawTherapee) => "developed-rawtherapee",
            Self::Developed(crate::develop::Engine::Art) => "developed-art",
            Self::Developed(crate::develop::Engine::Greycard) => "developed-greycard",
            Self::Palette(source) => {
                use crate::develop::Engine;
                use crate::palette::Source;
                match source {
                    Source::Camera => "palette-camera",
                    Source::Raw => "palette-raw",
                    Source::Developed(Engine::Darktable) => "palette-darktable",
                    Source::Developed(Engine::RapidRaw) => "palette-rapidraw",
                    Source::Developed(Engine::RawTherapee) => "palette-rawtherapee",
                    Source::Developed(Engine::Art) => "palette-art",
                    Source::Developed(Engine::Greycard) => "palette-greycard",
                }
            }
        }
    }
}

/// Identifie une entrée du cache. S'obtient avec [`Key::new`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    level: Level,
    /// Dossier d'origine (absolu) : il choisit le rangement, pas la clé.
    folder: PathBuf,
    hash: String,
    /// Même clé, date dans la tranche de 2 s précédente ([`FAT_STEP_NS`]) : l'entrée d'une
    /// photo dont la date a été arrondie à la tranche suivante (copie FAT32 sous Windows).
    earlier: String,
}

/// Taille et date de modification (ns) des fichiers sources, relevées une fois puis
/// retenues ; `None` : fichier absent.
type Stamps = HashMap<PathBuf, Option<(u64, u128)>>;

fn stamps() -> &'static Mutex<Stamps> {
    static STAMPS: std::sync::OnceLock<Mutex<Stamps>> = std::sync::OnceLock::new();
    STAMPS.get_or_init(Default::default)
}

/// Taille et date de modification (ns) de `path`, ou `None` s'il n'existe pas : relevées
/// une fois, puis retenues (retour du 29/10/2026 : sur un NAS, chaque relevé attendait
/// derrière les RAW lus par le moteur, et l'interface en faisait des milliers ; 37 s
/// figée). Un fichier changé ailleurs est à oublier ([`forget_stamps`]) : la surveillance
/// du dossier le fait, et l'ouverture d'un dossier oublie les siens.
pub fn stamp(path: &Path) -> Option<(u64, u128)> {
    lookup_stamp(path).unwrap_or(None)
}

/// Comme [`stamp`], sans jamais attendre le disque dans un fil où les relevés sont
/// différés ([`defer_stamps`]) : `None` tant que le relevé n'est pas connu (il est
/// demandé en fond, puis [`on_stamps_read`] est prévenu) ; sinon `Some` du relevé.
pub fn lookup_stamp(path: &Path) -> Option<Option<(u64, u128)>> {
    if let Some(known) = stamps().lock().unwrap_or_else(|e| e.into_inner()).get(path) {
        return Some(*known);
    }
    if deferring() {
        read_in_background(path);
        return None;
    }
    Some(read_stamp(path))
}

thread_local! {
    /// Relevés différés dans ce fil ([`defer_stamps`]).
    static DEFERRED: Cell<bool> = const { Cell::new(false) };
}

/// Diffère (`on`) les relevés manquants dans ce fil : le fil de l'interface ne doit
/// jamais attendre un NAS (retour du 29/10/2026 : encore 0,4 à 3 s par image, pour les
/// premiers relevés de chaque vignette).
pub fn defer_stamps(on: bool) {
    DEFERRED.with(|d| d.set(on));
}

/// Fonction appelée quand des relevés différés sont arrivés (redessiner l'interface).
pub fn on_stamps_read(notify: impl Fn() + Send + Sync + 'static) {
    let _ = NOTIFY.set(Box::new(notify));
}

static NOTIFY: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

/// Relevé demandé au fil des relevés différés (une fois par fichier en attente).
fn read_in_background(path: &Path) {
    if held_dir()
        .as_deref()
        .is_some_and(|dir| path.starts_with(dir))
    {
        return;
    }
    let path = path.to_path_buf();
    defer_job(
        format!("stamp:{}", path.display()),
        &path.clone(),
        move || {
            read_stamp(&path);
        },
    );
}

/// Vrai si les accès au disque sont différés dans ce fil ([`defer_stamps`]).
pub fn deferring() -> bool {
    DEFERRED.with(Cell::get)
}

/// Nombre d'accès différés dans ce fil depuis son début : une réponse calculée pendant
/// qu'il a augmenté est provisoire (à ne pas retenir).
pub fn deferred_misses() -> u64 {
    MISSES.with(Cell::get)
}

thread_local! {
    static MISSES: Cell<u64> = const { Cell::new(0) };
}

/// Fait `job` (une lecture du disque, celle de `path`) dans le fil des accès différés de
/// son disque ([`disk_of`]), une seule fois tant que la même (`id`) est en attente ;
/// [`on_stamps_read`] est prévenu à la fin. Compte comme un accès différé
/// ([`deferred_misses`]).
///
/// Un fil par disque (retour du 09/12/2026) : avec un seul, un NAS qui ne répondait plus
/// (montage NFS figé) bloquait les relevés de tous les dossiers ; plus aucune vignette ne
/// s'affichait, même d'un dossier local, jusqu'à ce que le NAS se réveille.
pub fn defer_job(id: String, path: &Path, job: impl FnOnce() + Send + 'static) {
    MISSES.with(|m| m.set(m.get() + 1));
    let queue = deferred_queue(&disk_of(path));
    let (lock, wake) = &*queue;
    let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
    if q.pending.contains(&id) {
        // Redemandée (de nouveau visible) : remontée en tête si elle attend encore.
        if let Some(at) = q.stack.iter().position(|(i, _)| *i == id) {
            let again = q.stack.remove(at);
            q.stack.push(again);
        }
        return;
    }
    q.pending.insert(id.clone());
    q.stack.push((id, Box::new(job)));
    drop(q);
    wake.notify_one();
}

static HELD: Mutex<Option<PathBuf>> = Mutex::new(None);

fn held_dir() -> Option<PathBuf> {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Met en attente les relevés différés des fichiers sous `dir` (`None` : plus rien en
/// attente) : ceux déjà demandés sont abandonnés, les nouveaux refusés, le temps qu'un
/// autre dossier s'ouvre (25/11/2026 : sur un NAS, la grille du dossier quitté les
/// redemandait et ralentissait l'ouverture du suivant). Renvoie le nombre abandonné.
pub fn hold_stamps_under(dir: Option<&Path>) -> usize {
    *HELD.lock().unwrap_or_else(|e| e.into_inner()) = dir.map(Path::to_path_buf);
    dir.map_or(0, drop_deferred_stamps_under)
}

/// Abandonne les relevés différés pas encore faits des fichiers sous `dir` ; ils seront
/// redemandés au besoin. Renvoie leur nombre.
fn drop_deferred_stamps_under(dir: &Path) -> usize {
    let prefix = format!("stamp:{}", dir.display());
    let mut total = 0;
    for queue in all_queues() {
        let mut q = queue.0.lock().unwrap_or_else(|e| e.into_inner());
        let before = q.stack.len();
        let mut dropped = Vec::new();
        q.stack.retain(|(id, _)| {
            let keep = !id.starts_with(&prefix);
            if !keep {
                dropped.push(id.clone());
            }
            keep
        });
        for id in dropped {
            q.pending.remove(&id);
        }
        total += before - q.stack.len();
    }
    total
}

/// Lectures différées en attente, la plus récente au bout (servie d'abord : en défilant
/// vite, les vignettes visibles passent avant celles déjà dépassées, retour du
/// 29/10/2026), et celles en attente ou en cours, pour ne rien lire deux fois.
#[derive(Default)]
struct DeferredQueue {
    stack: Vec<(String, Box<dyn FnOnce() + Send>)>,
    pending: std::collections::HashSet<String>,
}

type Deferred = std::sync::Arc<(Mutex<DeferredQueue>, std::sync::Condvar)>;

/// Les files des accès différés, une par disque.
fn queues() -> &'static Mutex<std::collections::HashMap<PathBuf, Deferred>> {
    static QUEUES: std::sync::OnceLock<Mutex<std::collections::HashMap<PathBuf, Deferred>>> =
        std::sync::OnceLock::new();
    QUEUES.get_or_init(Default::default)
}

fn all_queues() -> Vec<Deferred> {
    queues()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect()
}

/// File des accès différés du disque `disk`, et son fil, lancé à la première demande.
fn deferred_queue(disk: &Path) -> Deferred {
    let mut queues = queues().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(queue) = queues.get(disk) {
        return queue.clone();
    }
    let queue: Deferred = Default::default();
    let worker = queue.clone();
    let _ = std::thread::Builder::new()
        .name("tri-stamps".into())
        .spawn(move || {
            let (lock, wake) = &*worker;
            loop {
                let (id, job) = {
                    let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if let Some(job) = q.stack.pop() {
                            break job;
                        }
                        q = wake.wait(q).unwrap_or_else(|e| e.into_inner());
                    }
                };
                job();
                lock.lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .pending
                    .remove(&id);
                if let Some(notify) = NOTIFY.get() {
                    notify();
                }
            }
        });
    queues.insert(disk.to_path_buf(), queue.clone());
    queue
}

/// Le disque de `path`, pour [`defer_job`] : son point de montage (Linux : le plus long de
/// `/proc/mounts` qui le contient, relu toutes les 5 s, sans toucher aux disques ; chaque
/// partage GVFS à part), `/Volumes/<nom>` sur macOS, la lettre de lecteur sous Windows.
fn disk_of(path: &Path) -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        static MOUNTS: Mutex<Option<(std::time::Instant, Vec<PathBuf>)>> = Mutex::new(None);
        let mut mounts = MOUNTS.lock().unwrap_or_else(|e| e.into_inner());
        if mounts
            .as_ref()
            .is_none_or(|(at, _)| at.elapsed() > std::time::Duration::from_secs(5))
        {
            let table = fs::read_to_string("/proc/mounts").unwrap_or_default();
            *mounts = Some((std::time::Instant::now(), mount_points(&table)));
        }
        let points: &[PathBuf] = mounts.as_ref().map(|(_, p)| p.as_slice()).unwrap_or(&[]);
        disk_in(path, points)
    }
    #[cfg(not(target_os = "linux"))]
    {
        disk_in(path, &[])
    }
}

/// Points de montage de la table `table` (`/proc/mounts` : l'espace y est écrit `\040`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn mount_points(table: &str) -> Vec<PathBuf> {
    table
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(|p| PathBuf::from(p.replace("\\040", " ")))
        .collect()
}

/// [`disk_of`] d'après les points de montage `points` (vide hors Linux).
fn disk_in(path: &Path, points: &[PathBuf]) -> PathBuf {
    use std::path::Component;
    if let Some(point) = points
        .iter()
        .filter(|p| path.starts_with(p))
        .max_by_key(|p| p.components().count())
    {
        // GVFS : un seul montage pour tous les partages ; chacun à part.
        if point.ends_with("gvfs")
            && let Some(share) = path
                .strip_prefix(point)
                .ok()
                .and_then(|r| r.components().next())
        {
            return point.join(share);
        }
        return point.clone();
    }
    let mut parts = path.components();
    match parts.next() {
        // Windows : la lettre de lecteur, ou le partage réseau.
        Some(Component::Prefix(prefix)) => PathBuf::from(prefix.as_os_str()),
        Some(Component::RootDir) => match (parts.next(), parts.next()) {
            (Some(Component::Normal(first)), Some(Component::Normal(name)))
                if first == "Volumes" =>
            {
                Path::new("/Volumes").join(name)
            }
            _ => PathBuf::from("/"),
        },
        _ => PathBuf::from("."),
    }
}

/// Relève `path` sur le disque et le retient.
pub(crate) fn read_stamp(path: &Path) -> Option<(u64, u128)> {
    // Clone darktable : le fichier de l'image d'origine.
    crate::io_watch::access("relevé d'un fichier", path);
    let read = fs::metadata(crate::media::source(path)).ok().map(|meta| {
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        (meta.len(), modified)
    });
    stamps()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(path.to_path_buf(), read);
    read
}

/// Retient des relevés (taille, date en ns) déjà connus ailleurs (l'index, #561), pour
/// les fichiers pas encore relevés : leurs clés se calculent sans accès au disque (un
/// disque débranché garde ses vignettes en cache). Un relevé déjà fait l'emporte.
pub fn seed_stamps<'a>(known: impl IntoIterator<Item = (&'a Path, u64, u128)>) {
    let mut stamps = stamps().lock().unwrap_or_else(|e| e.into_inner());
    for (path, size, modified) in known {
        stamps
            .entry(path.to_path_buf())
            .or_insert(Some((size, modified)));
    }
}

/// Relevé retenu de `path` ([`stamp`]) sans jamais toucher au disque : `None` s'il n'est
/// pas (ou plus) retenu.
pub fn known_stamp(path: &Path) -> Option<Option<(u64, u128)>> {
    stamps()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(path)
        .copied()
}

/// Entrées retirées du cache depuis le lancement (vidage, entrée abîmée, éviction,
/// déplacement) : ce qu'on croyait dans le cache ne l'est peut-être plus.
static REMOVALS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn note_removal() {
    REMOVALS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Nombre de retraits du cache depuis le lancement : une réponse « dans le cache » retenue
/// avant un retrait est à revérifier (le moteur, entre deux listes, #621).
pub fn removals() -> u64 {
    REMOVALS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Oublie les relevés de `paths` ([`stamp`]) : fichiers changés, ajoutés ou retirés.
pub fn forget_stamps<'a>(paths: impl IntoIterator<Item = &'a Path>) {
    let mut known = stamps().lock().unwrap_or_else(|e| e.into_inner());
    for path in paths {
        known.remove(path);
    }
}

/// Oublie les relevés des fichiers sous `dir` (dossier ouvert ou rouvert).
pub fn forget_stamps_under(dir: &Path) {
    stamps()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|path, _| !path.starts_with(dir));
}

impl Key {
    /// Clé pour l'image `source` au niveau `level`, calculée avec les paramètres `params`
    /// (description libre et stable, ex. `"half=1;side=2560"`).
    ///
    /// D'après la taille et la date de modification du fichier ([`stamp`], relevées une
    /// fois) : erreur si `source` n'existe pas. Le chemin est rendu absolu, pour qu'un même
    /// fichier ait la même clé quel que soit le répertoire courant.
    pub fn new(source: &Path, level: Level, params: &str) -> io::Result<Key> {
        let path = std::path::absolute(source)?;
        let (len, modified) = match lookup_stamp(&path) {
            Some(Some(stamp)) => stamp,
            Some(None) => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{} introuvable", path.display()),
                ));
            }
            // Fil de l'interface : relevé demandé en fond, clé à redemander.
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!("{} pas encore relevé", path.display()),
                ));
            }
        };
        Ok(Key::from_parts(
            path.as_os_str(),
            len,
            modified,
            level,
            params,
        ))
    }

    fn from_parts(
        path: &std::ffi::OsStr,
        size: u64,
        modified_ns: u128,
        level: Level,
        params: &str,
    ) -> Key {
        let path = Path::new(path);
        let name = path.file_name().unwrap_or_default();
        let slots = ZONE_STEP_NS / FAT_STEP_NS;
        let slot = (modified_ns % ZONE_STEP_NS) / FAT_STEP_NS;
        let hash = |slot: u128| {
            let mut h = blake3::Hasher::new();
            // Chaque champ est préfixé par sa longueur : pas d'ambiguïté entre (« ab », « c »)
            // et (« a », « bc »).
            let mut field = |bytes: &[u8]| {
                h.update(&(bytes.len() as u64).to_le_bytes());
                h.update(bytes);
            };
            field(FORMAT_VERSION.as_bytes());
            // Le nom seul : le dossier est dans le rangement (cache déplaçable sur un disque).
            field(name.as_encoded_bytes());
            field(&size.to_le_bytes());
            field(&slot.to_le_bytes());
            field(level.dir_name().as_bytes());
            field(params.as_bytes());
            h.finalize().to_hex().to_string()
        };
        Key {
            level,
            folder: path.parent().unwrap_or(Path::new("")).to_path_buf(),
            hash: hash(slot),
            earlier: hash((slot + slots - 1) % slots),
        }
    }

    /// Niveau de l'entrée.
    pub fn level(&self) -> Level {
        self.level
    }
}

/// Où garder le cache d'un dossier ouvert dont le cache est encore chez l'utilisateur
/// (`[cache] location`, issue n° 55).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Location {
    /// Cache de l'utilisateur ([`default_dir`]) : photos qui ne bougent pas.
    #[default]
    User,
    /// À la racine du disque amovible du dossier (disque de transfert) ; ailleurs, chez
    /// l'utilisateur.
    Disk,
    /// Dans le dossier lui-même (dossier qu'on déplace).
    Folder,
}

/// Racine où ranger le cache de `folder` (absolu) selon `location` ; `removable` : racines
/// des disques amovibles. `None` : chez l'utilisateur.
pub fn wanted_root(location: Location, folder: &Path, removable: &[PathBuf]) -> Option<PathBuf> {
    match location {
        Location::User => None,
        Location::Folder => Some(folder.to_path_buf()),
        Location::Disk => removable
            .iter()
            .filter(|root| folder.starts_with(root))
            .max_by_key(|root| root.components().count())
            .cloned(),
    }
}

/// Cache sur disque, enraciné dans un dossier. Ne garde aucun état en mémoire : plusieurs
/// threads (ou processus) peuvent utiliser le même dossier en même temps.
#[derive(Clone, Debug)]
pub struct Cache {
    root: PathBuf,
    quality: u8,
}

impl Cache {
    /// Ouvre (et crée si besoin) un cache dans `root`, qualité JPEG par défaut.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Cache> {
        let cache = Cache {
            root: root.into(),
            quality: DEFAULT_JPEG_QUALITY,
        };
        for level in Level::ALL {
            fs::create_dir_all(cache.level_dir(level))?;
        }
        let old: Vec<PathBuf> = OLD_FORMATS
            .iter()
            .map(|v| cache.root.join(v))
            .filter(|dir| dir.is_dir())
            .collect();
        if !old.is_empty() {
            // Peut prendre quelques secondes pour un gros cache : sans bloquer.
            std::thread::spawn(move || {
                for dir in old {
                    let _ = fs::remove_dir_all(dir);
                }
            });
        }
        Ok(cache)
    }

    /// Ouvre le cache à son emplacement par défaut (voir [`default_dir`]).
    pub fn open_default() -> io::Result<Cache> {
        let dir = default_dir().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, crate::t!("cache-no-user-dir"))
        })?;
        Cache::open(dir)
    }

    /// Même cache, avec une autre qualité JPEG (1 à 100, ramenée dans ces bornes) pour les
    /// entrées écrites désormais.
    ///
    /// La qualité n'entre pas dans la clé : les entrées déjà écrites restent valides (elles
    /// représentent la même image), il suffit de vider le cache pour les réécrire.
    pub fn with_quality(mut self, quality: u8) -> Cache {
        self.quality = quality.clamp(1, 100);
        self
    }

    /// Qualité JPEG des entrées écrites.
    pub fn quality(&self) -> u8 {
        self.quality
    }

    /// Dossier racine du cache.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn level_dir(&self, level: Level) -> PathBuf {
        self.root.join(FORMAT_VERSION).join(level.dir_name())
    }

    /// Dossier des entrées des images de `folder` (absolu) au niveau `level`, et sa source
    /// (voir [`SOURCE`]). Un sous-dossier par dossier d'origine : vidage par dossier, et
    /// pas des dizaines de milliers de fichiers dans un même dossier.
    fn shard(&self, level: Level, folder: &Path) -> (PathBuf, String) {
        match self.disk_of(folder) {
            Some(disk) => {
                let relative = relative_name(folder.strip_prefix(&disk).unwrap_or(Path::new("")));
                let dir = disk_level_dir(&disk, level).join(folder_id(relative.as_ref()));
                (dir, relative)
            }
            None => (
                self.level_dir(level).join(folder_id(folder)),
                folder.to_string_lossy().into_owned(),
            ),
        }
    }

    /// Racine du cache sur disque qui garde les images de `folder` (absolu) : celle de
    /// l'interrupteur « garder les données de tri ici » ([`crate::store::holder`]) ;
    /// `None` : cache central. Jamais sur un disque cloud ([`crate::places::on_cloud`],
    /// retour du 08/12/2026 : des milliers de petits fichiers, le pire cas pour iCloud) :
    /// là, seules les données de tri vont dans `.tri/`, le cache reste central.
    pub fn disk_of(&self, folder: &Path) -> Option<PathBuf> {
        crate::store::holder(folder).filter(|root| !crate::places::on_cloud(root))
    }

    /// Un cache gardé dans `.tri/cache` d'un disque cloud (d'avant [`Cache::disk_of`] qui
    /// l'écarte), au-dessus de `folder` : ses entrées reviennent dans le cache central,
    /// le dossier est supprimé. Renvoie ce qui a été déplacé (rien d'ordinaire).
    pub fn leave_cloud(&self, folder: &Path) -> io::Result<Usage> {
        let folder = std::path::absolute(folder)?;
        let Some(root) = crate::store::holder(&folder) else {
            return Ok(Usage::default());
        };
        let marker = disk_dir(&root);
        if !crate::places::on_cloud(&root) || !marker.is_dir() {
            return Ok(Usage::default());
        }
        note_removal();
        let aside = root.join(format!(".tri-cache-{}", std::process::id()));
        fs::rename(&marker, &aside)?;
        let shards = self.shards_under(&aside, Some(&root), &root);
        let moved = self.rehome(shards, Path::to_path_buf)?;
        if aside.is_dir() {
            fs::remove_dir_all(&aside)?;
        }
        Ok(moved)
    }

    /// Garde désormais dans `root` (racine d'un disque amovible, ou un dossier qu'on veut
    /// pouvoir déplacer) le cache et les données de tri des photos qui sont dessous : pose
    /// l'interrupteur ([`crate::store::keep`]) et déplace dans [`disk_dir`]
    /// déplace les entrées déjà calculées (cache central, ou cache sur disque plus haut).
    /// Renvoie ce qui a été déplacé.
    pub fn use_disk(&self, root: &Path) -> io::Result<Usage> {
        let root = std::path::absolute(root)?;
        // Disque cloud : les données de tri seules, le cache reste central.
        if crate::places::on_cloud(&root) {
            crate::store::keep(crate::store::data_dir().as_deref(), &root)?;
            return Ok(Usage::default());
        }
        let holder = self.disk_of(&root);
        if holder.as_deref() == Some(root.as_path()) {
            return Ok(Usage::default());
        }
        let mut shards = self.shards_under(&self.root, None, &root);
        if let Some(holder) = &holder {
            shards.extend(self.shards_under(&disk_dir(holder), Some(holder), &root));
        }
        fs::create_dir_all(disk_dir(&root).join(FORMAT_VERSION))?;
        crate::store::keep(crate::store::data_dir().as_deref(), &root)?;
        self.rehome(shards, Path::to_path_buf)
    }

    /// Applique `location` à `folder` (dossier ouvert) si son cache est encore chez
    /// l'utilisateur ; un choix déjà fait (l'interrupteur au-dessus) est respecté.
    /// Renvoie la racine choisie et ce qui y a été déplacé ; `None` : rien à faire.
    pub fn apply(
        &self,
        location: Location,
        folder: &Path,
        removable: &[PathBuf],
    ) -> io::Result<Option<(PathBuf, Usage)>> {
        let folder = std::path::absolute(folder)?;
        if self.disk_of(&folder).is_some() {
            return Ok(None);
        }
        match wanted_root(location, &folder, removable) {
            Some(root) => Ok(Some((root.clone(), self.use_disk(&root)?))),
            None => Ok(None),
        }
    }

    /// Ne garde plus le cache dans `root` ([`Cache::use_disk`]) : ses entrées vont où ses
    /// photos les attendent désormais (cache sur disque plus haut, sinon cache central),
    /// puis [`disk_dir`] est supprimé ; l'interrupteur est retiré
    /// ([`crate::store::release`] : les données de tri repartent dans le dossier de
    /// données). Renvoie ce qui a été déplacé.
    pub fn release_disk(&self, root: &Path) -> io::Result<Usage> {
        note_removal();
        let root = std::path::absolute(root)?;
        if crate::store::holder(&root).as_deref() != Some(root.as_path()) {
            return Ok(Usage::default());
        }
        let marker = disk_dir(&root);
        // Mis de côté d'abord : le dossier ne compte plus comme cache pendant le
        // déplacement.
        let aside = root.join(format!(".tri-cache-{}", std::process::id()));
        if marker.is_dir() {
            fs::rename(&marker, &aside)?;
        }
        crate::store::release(crate::store::data_dir().as_deref(), &root)?;
        let shards = self.shards_under(&aside, Some(&root), &root);
        let moved = self.rehome(shards, Path::to_path_buf)?;
        if aside.is_dir() {
            fs::remove_dir_all(&aside)?;
        }
        Ok(moved)
    }

    /// Place du cache gardé dans `root` ([`Cache::use_disk`]), tous niveaux.
    pub fn disk_usage(&self, root: &Path) -> io::Result<Usage> {
        let root = std::path::absolute(root)?;
        let mut total = Usage::default();
        for level in Level::ALL {
            total.add(dir_usage(&disk_level_dir(&root, level))?);
        }
        Ok(total)
    }

    /// Vide le cache gardé dans `root` : toutes ses entrées, celles de photos disparues
    /// comprises ; le choix de l'y garder reste (l'interrupteur demeure). Renvoie l'espace
    /// libéré.
    pub fn clear_disk(&self, root: &Path) -> io::Result<Usage> {
        note_removal();
        let root = std::path::absolute(root)?;
        if crate::store::holder(&root).as_deref() != Some(root.as_path()) {
            return Ok(Usage::default());
        }
        let mut freed = Usage::default();
        for level in Level::ALL {
            let dir = disk_level_dir(&root, level);
            freed.add(dir_usage(&dir)?);
            match fs::remove_dir_all(&dir) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(freed)
    }

    /// Après le déplacement (ou le renommage) du dossier `from` en `to` : ses entrées et
    /// celles de ses sous-dossiers suivent (sinon, recalculées). Un cache gardé dans le
    /// dossier lui-même est déjà parti avec lui.
    pub fn relocate(&self, from: &Path, to: &Path) -> io::Result<Usage> {
        note_removal();
        let (from, to) = (std::path::absolute(from)?, std::path::absolute(to)?);
        let mut shards = self.shards_under(&self.root, None, &from);
        if let Some(holder) = self.disk_of(&from)
            && !holder.starts_with(&from)
        {
            shards.extend(self.shards_under(&disk_dir(&holder), Some(&holder), &from));
        }
        self.rehome(shards, |folder| {
            to.join(folder.strip_prefix(&from).unwrap_or(Path::new("")))
        })
    }

    /// Copie dans le cache central les entrées gardées sur un disque (`.tri/`, #378) des
    /// photos de `under` et de ses sous-dossiers : de quoi les voir quand ce disque n'est
    /// pas là (dossier disponible hors ligne, #640). Les 1:1 restent sur le disque (trop
    /// gros, jamais montrés hors ligne) ; une entrée déjà copiée n'est pas refaite. Sans
    /// cache sur disque, rien.
    pub fn copy_to_central(&self, under: &Path) -> io::Result<Usage> {
        let under = std::path::absolute(under)?;
        let Some(disk) = self.disk_of(&under) else {
            return Ok(Usage::default());
        };
        let mut copied = Usage::default();
        for (level, shard, folder) in self.shards_under(&disk_dir(&disk), Some(&disk), &under) {
            if matches!(level, Level::Full | Level::EmbeddedFull) {
                continue;
            }
            let to = self.level_dir(level).join(folder_id(&folder));
            copied.add(copy_entries(&shard, &to, &folder.to_string_lossy())?);
        }
        Ok(copied)
    }

    /// Dossiers d'entrées du rangement `store` (le cache central, ou le [`disk_dir`] d'un
    /// disque dont `base` est la racine) qui gardent les photos de `under` ou d'un de ses
    /// sous-dossiers : (niveau, dossier d'entrées, dossier de photos).
    fn shards_under(
        &self,
        store: &Path,
        base: Option<&Path>,
        under: &Path,
    ) -> Vec<(Level, PathBuf, PathBuf)> {
        let mut found = Vec::new();
        for level in Level::ALL {
            let dir = store.join(FORMAT_VERSION).join(level.dir_name());
            let Ok(shards) = fs::read_dir(dir) else {
                continue;
            };
            for shard in shards.flatten() {
                let Ok(source) = fs::read_to_string(shard.path().join(SOURCE)) else {
                    continue;
                };
                let source = source.trim_end();
                let folder = match base {
                    Some(base) if source.is_empty() => base.to_path_buf(),
                    // Écrit avec des « / » (`relative_name`) : recollé composant par
                    // composant, sinon un chemin Windows mélangerait « \ » et « / ».
                    Some(base) => source.split('/').fold(base.to_path_buf(), |p, c| p.join(c)),
                    None => PathBuf::from(source),
                };
                if folder.starts_with(under) {
                    found.push((level, shard.path(), folder));
                }
            }
        }
        found
    }

    /// Range à nouveau des dossiers d'entrées ([`Cache::shards_under`]) là où leurs photos,
    /// au nouveau chemin donné par `place`, les attendent.
    fn rehome(
        &self,
        shards: Vec<(Level, PathBuf, PathBuf)>,
        place: impl Fn(&Path) -> PathBuf,
    ) -> io::Result<Usage> {
        let mut moved = Usage::default();
        for (level, shard, folder) in shards {
            let (to, source) = self.shard(level, &place(&folder));
            if to != shard {
                moved.add(move_entries(&shard, &to, &source)?);
            }
        }
        Ok(moved)
    }

    /// Fichier où s'écrit l'entrée `key`.
    fn entry_path(&self, key: &Key) -> PathBuf {
        self.entry_file(key, &key.hash)
    }

    fn entry_file(&self, key: &Key, hash: &str) -> PathBuf {
        self.shard(key.level, &key.folder).0.join(format!(
            "{hash}.{}",
            if key.level.is_image() { "jpg" } else { "bin" }
        ))
    }

    /// Fichier où lire l'entrée `key` : le sien, sinon celui de la tranche de 2 s
    /// précédente s'il existe ([`Key::earlier`], date arrondie au-dessus par FAT32).
    fn found_path(&self, key: &Key) -> PathBuf {
        let path = self.entry_path(key);
        crate::io_watch::access("cache", &path);
        if path.is_file() {
            return path;
        }
        let earlier = self.entry_file(key, &key.earlier);
        if earlier.is_file() { earlier } else { path }
    }

    /// Vrai si l'entrée existe (sans la décoder).
    pub fn contains(&self, key: &Key) -> bool {
        self.found_path(key).is_file()
    }

    /// Lit une entrée. `None` si elle n'existe pas. Une entrée illisible ou corrompue est
    /// supprimée et donne `None` : elle sera recalculée.
    ///
    /// Pour un 1:1, une lecture réussie met à jour la date de modification du fichier, qui
    /// sert de date de dernier usage pour [`Cache::evict`].
    ///
    /// L'image est dans l'espace de travail de l'affichage ([`crate::colour`]) : un rendu
    /// d'un logiciel de développement, rangé tel quel avec son profil, y est converti ici.
    pub fn get(&self, key: &Key) -> Option<Bitmap> {
        self.get_fit(key, 0)
    }

    /// Comme [`Cache::get`], décodée directement réduite (IDCT) à au moins `min_side`
    /// pixels de côté long (`0` : taille d'origine), sans la réduire davantage.
    pub fn get_fit(&self, key: &Key, min_side: u32) -> Option<Bitmap> {
        let path = self.found_path(key);
        let bytes = fs::read(&path).ok()?;
        let Ok(mut bitmap) = jpeg::decode(&bytes, min_side) else {
            note_removal();
            let _ = fs::remove_file(&path);
            return None;
        };
        if matches!(key.level, Level::Developed(_)) {
            let origin = crate::colour::Origin::of_jpeg(&bytes);
            crate::colour::bitmap_to_working(&mut bitmap, &origin);
        }
        touch(key.level, &path);
        Some(bitmap)
    }

    /// Écrit une entrée (JPEG). L'écriture est atomique : fichier temporaire puis
    /// renommage, donc un lecteur ne voit jamais d'entrée à moitié écrite, même si le
    /// programme est interrompu.
    pub fn put(&self, key: &Key, bitmap: &Bitmap) -> io::Result<()> {
        // Couleur à pleine résolution pour le 1:1, 4:2:0 ailleurs (plus compact).
        let chroma = match key.level {
            Level::Full | Level::EmbeddedFull => Chroma::Full,
            _ => Chroma::Half,
        };
        let mut bytes = jpeg::encode(bitmap, self.quality, chroma).map_err(io::Error::other)?;
        // Une image écrite par `tri` est dans l'espace de travail ; parmi les rendus des
        // logiciels (leur profil à eux), elle le dit (les copies pour la grille).
        if matches!(key.level, Level::Developed(_))
            && let Some(tagged) = jpeg::with_icc(&bytes, crate::colour::working_icc())
        {
            bytes = tagged;
        }
        self.write_entry(key, &bytes)
    }

    /// Lit une entrée binaire (analyse), telle qu'écrite par [`Cache::put_bytes`]. `None`
    /// si elle n'existe pas.
    pub fn get_bytes(&self, key: &Key) -> Option<Vec<u8>> {
        let path = self.found_path(key);
        let bytes = fs::read(&path).ok()?;
        touch(key.level, &path);
        Some(bytes)
    }

    /// Écrit une entrée binaire (analyse), atomiquement comme [`Cache::put`].
    pub fn put_bytes(&self, key: &Key, bytes: &[u8]) -> io::Result<()> {
        self.write_entry(key, bytes)
    }

    /// Fichier `name` propre au dossier `folder` (absolu) au niveau `level`, pas à une
    /// image : la mémoire des piles du dossier (#416). Rangé avec les entrées du dossier,
    /// donc vidé avec elles et compté dans leur place.
    pub fn folder_bytes(&self, folder: &Path, level: Level, name: &str) -> Option<Vec<u8>> {
        let path = self.shard(level, folder).0.join(format!("{name}.bin"));
        crate::io_watch::access("cache du dossier", &path);
        fs::read(path).ok()
    }

    /// Écrit le fichier `name` propre au dossier `folder` ([`Cache::folder_bytes`]).
    pub fn put_folder_bytes(
        &self,
        folder: &Path,
        level: Level,
        name: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        let path = self.shard(level, folder).0.join(format!("{name}.bin"));
        self.write_at(&path, level, folder, bytes)
    }

    /// Reprend pour `key` (l'image à sa nouvelle place, copiée ou déplacée avec son nom, sa
    /// taille et sa date) l'entrée que la même image avait dans `from_folder` (absolu) :
    /// le nom d'une entrée ne dépend pas du dossier (#508), elle est recopiée (`keep`) ou
    /// déplacée dans le rangement du nouveau dossier. Vrai si une entrée a suivi ; rien
    /// n'est écrasé.
    pub fn carry(&self, key: &Key, from_folder: &Path, keep: bool) -> io::Result<bool> {
        note_removal();
        let source = Key {
            folder: std::path::absolute(from_folder)?,
            ..key.clone()
        };
        if source.folder == key.folder {
            return Ok(false);
        }
        for hash in [&key.hash, &key.earlier] {
            let from = self.entry_file(&source, hash);
            if !from.is_file() {
                continue;
            }
            let to = self.entry_file(key, hash);
            if to.exists() {
                return Ok(false);
            }
            if !keep {
                let dir = to
                    .parent()
                    .expect("une entrée a toujours un dossier parent");
                fs::create_dir_all(dir)?;
                let marker = dir.join(SOURCE);
                if !marker.exists() {
                    fs::write(&marker, self.shard(key.level, &key.folder).1)?;
                }
                if fs::rename(&from, &to).is_ok() {
                    return Ok(true);
                }
            }
            let bytes = fs::read(&from)?;
            self.write_at(&to, key.level, &key.folder, &bytes)?;
            if !keep {
                let _ = fs::remove_file(&from);
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Écriture atomique d'une entrée : fichier temporaire, puis renommage.
    fn write_entry(&self, key: &Key, bytes: &[u8]) -> io::Result<()> {
        let path = self.entry_path(key);
        self.write_at(&path, key.level, &key.folder, bytes)
    }

    /// Écrit `bytes` dans `path`, fichier du dossier d'entrées de `folder` au niveau
    /// `level` (créé, sa source notée).
    fn write_at(&self, path: &Path, level: Level, folder: &Path, bytes: &[u8]) -> io::Result<()> {
        crate::io_watch::access("écriture du cache", path);
        let path = path.to_path_buf();
        let dir = path
            .parent()
            .expect("une entrée a toujours un dossier parent");
        fs::create_dir_all(dir)?;
        let source = dir.join(SOURCE);
        if !source.exists() {
            fs::write(&source, self.shard(level, folder).1)?;
        }
        let tmp = temp_path(&path);
        let result = (|| {
            let mut file = File::create(&tmp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            fs::rename(&tmp, &path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    /// Note que le dossier `folder` (absolu) vient d'être ouvert (#604) : la date de son repère
    /// [`SOURCE`] dans chaque niveau, pour [`Cache::purge`] (une petite écriture par
    /// niveau qui a des entrées, pas par image lue).
    pub fn note_use(&self, folder: &Path) {
        for level in Level::ALL {
            let marker = self.shard(level, folder).0.join(SOURCE);
            if let Ok(file) = File::options().write(true).open(&marker) {
                let _ = file.set_modified(SystemTime::now());
            }
        }
    }

    /// Ménage du cache central (#604) : supprime les entrées des dossiers pour lesquels
    /// `gone` est vrai (disparus), et celles des dossiers pas ouverts depuis `unused`
    /// (date du repère, [`Cache::note_use`]). Les dossiers pour lesquels `kept` est vrai
    /// (disponibles hors ligne, #640) ne sont jamais touchés, ni les caches gardés sur un
    /// disque (`.tri/`). `dry_run` : rien n'est supprimé, le compte dit ce qui partirait.
    pub fn purge(
        &self,
        unused: Option<SystemTime>,
        gone: impl Fn(&Path) -> bool,
        kept: impl Fn(&Path) -> bool,
        dry_run: bool,
    ) -> io::Result<Usage> {
        note_removal();
        let mut freed = Usage::default();
        for level in Level::ALL {
            let Ok(shards) = fs::read_dir(self.level_dir(level)) else {
                continue;
            };
            for shard in shards.flatten() {
                let dir = shard.path();
                let marker = dir.join(SOURCE);
                let Ok(source) = fs::read_to_string(&marker) else {
                    continue;
                };
                let folder = PathBuf::from(source.trim_end());
                if kept(&folder) {
                    continue;
                }
                let stale = unused.is_some_and(|before| {
                    fs::metadata(&marker)
                        .and_then(|m| m.modified())
                        .is_ok_and(|used| used < before)
                });
                if !(stale || gone(&folder)) {
                    continue;
                }
                let mut usage = Usage::default();
                for file in fs::read_dir(&dir)?.flatten() {
                    if let Ok(meta) = file.metadata()
                        && meta.is_file()
                        && file
                            .path()
                            .extension()
                            .is_some_and(|e| e == "jpg" || e == "bin")
                    {
                        usage.bytes += meta.len();
                        usage.entries += 1;
                    }
                }
                if !dry_run {
                    fs::remove_dir_all(&dir)?;
                }
                freed.add(usage);
            }
        }
        Ok(freed)
    }

    /// Supprime une entrée (sans erreur si elle n'existe pas).
    pub fn remove(&self, key: &Key) -> io::Result<()> {
        note_removal();
        for hash in [&key.hash, &key.earlier] {
            match fs::remove_file(self.entry_file(key, hash)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }

    /// Vide un niveau, ou tout le cache si `level` vaut `None`.
    pub fn clear(&self, level: Option<Level>) -> io::Result<()> {
        note_removal();
        let levels = level.map_or(Level::ALL.to_vec(), |l| vec![l]);
        for level in levels {
            let dir = self.level_dir(level);
            match fs::remove_dir_all(&dir) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => fs::create_dir_all(&dir)?,
            }
        }
        Ok(())
    }

    /// Place des entrées des images du dossier `folder` (pas de ses sous-dossiers), tous
    /// niveaux ([`Cache::clear_folder`] la libère).
    pub fn folder_usage(&self, folder: &Path) -> io::Result<Usage> {
        let folder = std::path::absolute(folder)?;
        let mut total = Usage::default();
        for level in Level::ALL {
            let dir = self.shard(level, &folder).0;
            let entries = match fs::read_dir(&dir) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                result => result?,
            };
            for file in entries.flatten() {
                if file
                    .path()
                    .extension()
                    .is_some_and(|e| e == "jpg" || e == "bin")
                {
                    total.bytes += file.metadata()?.len();
                    total.entries += 1;
                }
            }
        }
        Ok(total)
    }

    /// Supprime les entrées des images du dossier `folder` (pas de ses sous-dossiers), à
    /// un niveau ou à tous si `level` vaut `None`, quels que soient les réglages avec
    /// lesquels elles ont été calculées. Renvoie l'espace libéré.
    pub fn clear_folder(&self, folder: &Path, level: Option<Level>) -> io::Result<Usage> {
        note_removal();
        let folder = std::path::absolute(folder)?;
        let levels = level.map_or(Level::ALL.to_vec(), |l| vec![l]);
        let mut freed = Usage::default();
        for level in levels {
            let dir = self.shard(level, &folder).0;
            let entries = match fs::read_dir(&dir) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                result => result?,
            };
            for file in entries {
                let file = file?;
                if file
                    .path()
                    .extension()
                    .is_some_and(|e| e == "jpg" || e == "bin")
                {
                    freed.bytes += file.metadata()?.len();
                    freed.entries += 1;
                }
            }
            match fs::remove_dir_all(&dir) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(freed)
    }

    /// Taille totale (octets) et nombre d'entrées d'un niveau.
    pub fn usage(&self, level: Level) -> io::Result<Usage> {
        let entries = self.entries(level)?;
        Ok(Usage {
            bytes: entries.iter().map(|e| e.bytes).sum(),
            entries: entries.len(),
        })
    }

    /// Supprime les entrées les moins récemment utilisées d'un niveau jusqu'à ce qu'il pèse
    /// au plus `max_bytes`. Renvoie l'espace libéré.
    pub fn evict(&self, level: Level, max_bytes: u64) -> io::Result<Usage> {
        note_removal();
        let mut entries = self.entries(level)?;
        let mut total: u64 = entries.iter().map(|e| e.bytes).sum();
        entries.sort_by_key(|e| e.used);
        let mut freed = Usage::default();
        for entry in entries {
            if total <= max_bytes {
                break;
            }
            match fs::remove_file(&entry.path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
            total -= entry.bytes;
            freed.bytes += entry.bytes;
            freed.entries += 1;
        }
        Ok(freed)
    }

    fn entries(&self, level: Level) -> io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for shard in fs::read_dir(self.level_dir(level))? {
            let shard = shard?;
            if !shard.file_type()?.is_dir() {
                continue;
            }
            for file in fs::read_dir(shard.path())? {
                let file = file?;
                let path = file.path();
                if path.extension().is_none_or(|e| e != "jpg" && e != "bin") {
                    continue; // fichiers temporaires en cours d'écriture
                }
                let meta = file.metadata()?;
                entries.push(Entry {
                    path,
                    bytes: meta.len(),
                    used: meta.modified().unwrap_or(UNIX_EPOCH),
                });
            }
        }
        Ok(entries)
    }
}

/// Occupation d'un niveau du cache, ou espace libéré par [`Cache::evict`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// Octets.
    pub bytes: u64,
    /// Nombre d'entrées.
    pub entries: usize,
}

impl Usage {
    /// Ajoute `other`.
    pub fn add(&mut self, other: Usage) {
        self.bytes += other.bytes;
        self.entries += other.entries;
    }
}

/// Place des entrées d'un dossier de niveau (ses dossiers d'entrées) ; rien s'il n'existe
/// pas.
fn dir_usage(level_dir: &Path) -> io::Result<Usage> {
    let mut usage = Usage::default();
    let shards = match fs::read_dir(level_dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(usage),
        result => result?,
    };
    for shard in shards.flatten() {
        if !shard.file_type()?.is_dir() {
            continue;
        }
        for file in fs::read_dir(shard.path())?.flatten() {
            if file
                .path()
                .extension()
                .is_some_and(|e| e == "jpg" || e == "bin")
            {
                usage.bytes += file.metadata()?.len();
                usage.entries += 1;
            }
        }
    }
    Ok(usage)
}

/// Dossier d'un niveau dans le cache du disque `root`.
fn disk_level_dir(root: &Path, level: Level) -> PathBuf {
    disk_dir(root).join(FORMAT_VERSION).join(level.dir_name())
}

/// Chemin relatif écrit avec des « / » quel que soit le système : le même dossier d'un
/// disque a le même rangement sous macOS, Linux et Windows.
fn relative_name(relative: &Path) -> String {
    relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Déplace les entrées du dossier `from` dans `to` (créé, sa source notée), puis supprime
/// `from`. Vers un autre disque, copie puis suppression ; une entrée déjà présente dans
/// `to` (calculée pendant le déplacement) est gardée.
/// Copie les entrées du dossier d'entrées `from` dans `to` (repère `source`), sans
/// remplacer celles déjà là ni toucher à `from`.
fn copy_entries(from: &Path, to: &Path, source: &str) -> io::Result<Usage> {
    let entries = match fs::read_dir(from) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Usage::default()),
        Err(e) => return Err(e),
    };
    fs::create_dir_all(to)?;
    if !to.join(SOURCE).is_file() {
        fs::write(to.join(SOURCE), source)?;
    }
    let mut copied = Usage::default();
    for file in entries.flatten() {
        let path = file.path();
        if path.extension().is_none_or(|e| e != "jpg" && e != "bin") {
            continue;
        }
        let target = to.join(file.file_name());
        if target.exists() {
            continue;
        }
        // Écrite à côté puis renommée : jamais une entrée à moitié copiée.
        let partial = to.join(format!("{}.part", file.file_name().to_string_lossy()));
        match fs::copy(&path, &partial) {
            Ok(bytes) => {
                fs::rename(&partial, &target)?;
                copied.bytes += bytes;
                copied.entries += 1;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(copied)
}

fn move_entries(from: &Path, to: &Path, source: &str) -> io::Result<Usage> {
    // Les calculs du dossier peuvent encore écrire ou remplacer des entrées pendant qu'on
    // les déplace (dossier renommé juste après un déchargement, 26/11/2026 : « No such
    // file or directory ») : une entrée, ou tout le dossier d'entrées, disparu entre-temps
    // est passé ; au pire, une image est recalculée.
    let gone = |e: &io::Error| e.kind() == io::ErrorKind::NotFound;
    let entries = match fs::read_dir(from) {
        Ok(entries) => entries,
        Err(e) if gone(&e) => return Ok(Usage::default()),
        Err(e) => return Err(e),
    };
    fs::create_dir_all(to)?;
    fs::write(to.join(SOURCE), source)?;
    let mut moved = Usage::default();
    for file in entries.flatten() {
        let path = file.path();
        if path.extension().is_none_or(|e| e != "jpg" && e != "bin") {
            continue;
        }
        let target = to.join(file.file_name());
        if target.exists() {
            continue;
        }
        let bytes = match file.metadata() {
            Ok(meta) => meta.len(),
            Err(e) if gone(&e) => continue,
            Err(e) => return Err(e),
        };
        if fs::rename(&path, &target).is_err() {
            match fs::copy(&path, &target) {
                Ok(_) => {}
                Err(e) if gone(&e) => continue,
                Err(e) => return Err(e),
            }
        }
        moved.bytes += bytes;
        moved.entries += 1;
    }
    match fs::remove_dir_all(from) {
        Err(e) if !gone(&e) => Err(e),
        _ => Ok(moved),
    }
}

struct Entry {
    path: PathBuf,
    bytes: u64,
    used: SystemTime,
}

/// Nom du sous-dossier des entrées des images du dossier `folder` (chemin absolu) : début
/// d'un hash de son chemin.
/// Date de dernier usage d'une entrée lue, pour l'éviction ([`Cache::evict`]) : les 1:1
/// seulement, seuls à être évincés. Ailleurs, une écriture par lecture ralentissait tout
/// sur un disque amovible (issue n° 74 : clé USB, écritures vidées aussitôt sous Linux).
fn touch(level: Level, path: &Path) {
    if matches!(level, Level::Full | Level::EmbeddedFull)
        && let Ok(file) = File::options().write(true).open(path)
    {
        let _ = file.set_modified(SystemTime::now());
    }
}

fn folder_id(folder: &Path) -> String {
    let mut h = blake3::Hasher::new();
    h.update(folder.as_os_str().as_encoded_bytes());
    h.finalize().to_hex()[..FOLDER_ID_LEN].to_string()
}

/// Nom de fichier temporaire unique (processus + compteur), dans le même dossier que `path`
/// pour que le renommage final reste atomique.
fn temp_path(path: &Path) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}-{n}.tmp", std::process::id()));
    path.with_file_name(name)
}

/// Emplacement par défaut du cache, selon le système :
/// - Linux et autres Unix : `$XDG_CACHE_HOME/tri` (si absolu), sinon `~/.cache/tri` ;
/// - macOS : `~/Library/Caches/tri` ;
/// - Windows : `%LOCALAPPDATA%\tri`.
///
/// `None` si les variables d'environnement nécessaires sont absentes.
pub fn default_dir() -> Option<PathBuf> {
    default_dir_for(std::env::consts::OS, |name| std::env::var_os(name))
}

/// Logique de [`default_dir`], avec l'OS et l'environnement injectés (pour les tests).
fn default_dir_for(os: &str, env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let absolute = |name: &str| env(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = match os {
        "windows" => absolute("LOCALAPPDATA")?,
        "macos" => absolute("HOME")?.join("Library").join("Caches"),
        _ => absolute("XDG_CACHE_HOME").or_else(|| Some(absolute("HOME")?.join(".cache")))?,
    };
    Some(base.join("tri"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_stamps_of_a_folder_left_behind_are_dropped() {
        // File remplie sans fil (aucune lecture ne part pendant le test), parmi celles des
        // disques.
        let queue: Deferred = Default::default();
        queues()
            .lock()
            .unwrap()
            .insert(PathBuf::from("test:nas"), queue.clone());
        let queue = &queue.0;
        let mut q = queue.lock().unwrap();
        for name in ["/nas/old/a.RAF", "/nas/old/b.RAF", "/nas/new/c.RAF"] {
            let id = format!("stamp:{name}");
            q.pending.insert(id.clone());
            q.stack.push((id, Box::new(|| {})));
        }
        drop(q);
        assert_eq!(drop_deferred_stamps_under(Path::new("/nas/old")), 2);
        let mut q = queue.lock().unwrap();
        assert!(q.pending.contains("stamp:/nas/new/c.RAF"));
        assert!(!q.pending.contains("stamp:/nas/old/a.RAF"));
        q.stack.retain(|(id, _)| !id.starts_with("stamp:/nas/"));
        q.pending.retain(|id| !id.starts_with("stamp:/nas/"));
    }

    // Les tests qui s'en servent comparent des chemins Unix : pas sous Windows.
    #[cfg(not(windows))]
    fn env<'a>(vars: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            vars.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn default_dir_per_os() {
        let home = [("HOME", "/home/u")];
        assert_eq!(
            default_dir_for("linux", env(&home)),
            Some("/home/u/.cache/tri".into())
        );
        let xdg = [("HOME", "/home/u"), ("XDG_CACHE_HOME", "/data/cache")];
        assert_eq!(
            default_dir_for("linux", env(&xdg)),
            Some("/data/cache/tri".into())
        );
        assert_eq!(
            default_dir_for("macos", env(&home)),
            Some("/home/u/Library/Caches/tri".into())
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn default_dir_ignores_relative_or_missing_vars() {
        // XDG relatif : ignoré (spécification XDG), on retombe sur HOME.
        let rel = [("HOME", "/home/u"), ("XDG_CACHE_HOME", "cache")];
        assert_eq!(
            default_dir_for("linux", env(&rel)),
            Some("/home/u/.cache/tri".into())
        );
        assert_eq!(default_dir_for("linux", env(&[])), None);
        assert_eq!(default_dir_for("windows", env(&[("HOME", "/h")])), None);
    }

    #[test]
    fn a_stamp_is_read_once_until_forgotten() {
        // Retour du 29/10/2026 (NAS) : un relevé par fichier, retenu, jamais un accès
        // réseau à chaque image de l'interface.
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.RAF");
        assert_eq!(stamp(&file), None, "absent, retenu aussi");
        fs::write(&file, b"raw").unwrap();
        assert_eq!(stamp(&file), None, "pas relu de lui-même");
        forget_stamps([file.as_path()]);
        assert_eq!(stamp(&file).map(|(len, _)| len), Some(3));
        let before = Key::new(&file, Level::Thumbnail, "").unwrap();
        fs::write(&file, b"raw, edited").unwrap();
        assert_eq!(Key::new(&file, Level::Thumbnail, "").unwrap(), before);
        forget_stamps_under(dir.path());
        assert_ne!(
            Key::new(&file, Level::Thumbnail, "").unwrap(),
            before,
            "fichier changé : nouvelle clé une fois oublié"
        );
    }

    #[test]
    fn a_deferred_stamp_is_read_in_the_background() {
        // Le fil de l'interface n'attend jamais le disque : relevé demandé en fond.
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("b.RAF");
        fs::write(&file, b"raw").unwrap();
        defer_stamps(true);
        let first = lookup_stamp(&file);
        defer_stamps(false);
        assert_eq!(first, None, "pas encore relevé");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        defer_stamps(true);
        while lookup_stamp(&file).is_none() {
            assert!(std::time::Instant::now() < deadline, "relevé en fond");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        defer_stamps(false);
        assert_eq!(stamp(&file).map(|(len, _)| len), Some(3));
    }

    #[test]
    fn key_depends_on_every_part() {
        let base = || Key::from_parts("a.RAF".as_ref(), 10, 20, Level::Standard, "p");
        let variants = [
            Key::from_parts("b.RAF".as_ref(), 10, 20, Level::Standard, "p"),
            Key::from_parts("a.RAF".as_ref(), 11, 20, Level::Standard, "p"),
            Key::from_parts(
                "a.RAF".as_ref(),
                10,
                20 + 4_000_000_000,
                Level::Standard,
                "p",
            ),
            Key::from_parts("a.RAF".as_ref(), 10, 20, Level::Full, "p"),
            Key::from_parts("a.RAF".as_ref(), 10, 20, Level::Standard, "q"),
        ];
        assert_eq!(base(), base(), "clé déterministe");
        for v in variants {
            assert_ne!(v.hash, base().hash);
        }
    }

    #[test]
    fn key_fields_are_unambiguous() {
        let a = Key::from_parts("ab".as_ref(), 1, 1, Level::Full, "c");
        let b = Key::from_parts("a".as_ref(), 1, 1, Level::Full, "bc");
        assert_ne!(a.hash, b.hash);
    }

    #[test]
    fn key_hash_is_stable() {
        // Valeur figée : si ce test casse, toutes les clés existantes sont invalidées.
        // Ne la changer qu'avec FORMAT_VERSION.
        let k = Key::from_parts(
            "/photos/a.RAF".as_ref(),
            1234,
            5678,
            Level::Thumbnail,
            "s=400",
        );
        assert_eq!(k.hash.len(), 64);
        assert_eq!(&k.hash[..16], STABLE_PREFIX);
    }

    const STABLE_PREFIX: &str = "320fbc33ca6a4c9c";

    #[test]
    fn a_time_zone_shift_keeps_the_key() {
        // Issue n° 74 : FAT32 en heure locale, passage à l'heure d'hiver.
        let at = |ns: u128| Key::from_parts("a.RAF".as_ref(), 10, ns, Level::Standard, "p");
        let t = 1_792_000_000 * 1_000_000_000;
        let hour = 3600 * 1_000_000_000;
        for shift in [hour, 2 * hour, ZONE_STEP_NS * 22] {
            assert_eq!(at(t + shift).hash, at(t).hash);
            assert_eq!(at(t - shift).hash, at(t).hash);
        }
        // Une modification quatre secondes plus tard se voit.
        assert_ne!(at(t + 4_000_000_000).hash, at(t).hash);
    }

    #[test]
    fn a_copy_on_fat32_keeps_the_entries() {
        // Dossier et cache emportés sur une clé FAT32 : dates à 2 s près.
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path()).unwrap();
        let at = |ns: u128| Key::from_parts("/a/x.RAF".as_ref(), 10, ns, Level::Exposure, "p");
        let t = 1_792_000_001 * 1_000_000_000 + 450_000_000; // 1,45 s dans sa tranche de 2 s
        cache.put_bytes(&at(t), b"histo").unwrap();
        // exFAT (centième), Linux / macOS FAT32 (tronqué), Windows FAT32 (arrondi au-dessus).
        for copy in [t - 5_000_000, t - 1_450_000_000, t + 550_000_000] {
            assert!(cache.contains(&at(copy)), "{copy}");
            assert_eq!(cache.get_bytes(&at(copy)).as_deref(), Some(&b"histo"[..]));
        }
        // Retiré sous l'une ou l'autre clé.
        cache.remove(&at(t + 550_000_000)).unwrap();
        assert!(!cache.contains(&at(t)));
    }

    #[test]
    fn the_purge_drops_gone_and_unused_folders_only() {
        // #604 : un dossier disparu perd son cache ; un dossier pas ouvert depuis la date
        // limite aussi ; ouvrir un dossier ([`Cache::note_use`]) le garde.
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path()).unwrap();
        let key = |p: &str| Key::from_parts(p.as_ref(), 1, 1, Level::Thumbnail, "p");
        for p in ["/a/x.RAF", "/b/x.RAF", "/c/x.RAF", "/d/x.RAF"] {
            cache.put_bytes(&key(p), b"12345").unwrap();
        }
        let marker = |p: &str| cache.entry_path(&key(p)).parent().unwrap().join(SOURCE);
        let long_ago = SystemTime::now() - std::time::Duration::from_secs(400 * 86400);
        for p in ["/b/x.RAF", "/c/x.RAF", "/d/x.RAF"] {
            File::options()
                .write(true)
                .open(marker(p))
                .unwrap()
                .set_modified(long_ago)
                .unwrap();
        }
        cache.note_use(Path::new("/c"));
        let gone = |f: &Path| f == Path::new("/a");
        let before = Some(SystemTime::now() - std::time::Duration::from_secs(365 * 86400));
        // `/d` : disponible hors ligne (#640), jamais touché.
        let kept = |f: &Path| f == Path::new("/d");
        let dry = cache.purge(before, gone, kept, true).unwrap();
        assert_eq!(
            dry,
            Usage {
                bytes: 10,
                entries: 2
            }
        );
        assert!(cache.contains(&key("/a/x.RAF")), "rien touché à l'essai");
        assert_eq!(cache.purge(before, gone, kept, false).unwrap(), dry);
        assert!(cache.contains(&key("/d/x.RAF")), "disponible hors ligne");
        assert!(!cache.contains(&key("/a/x.RAF")), "disparu");
        assert!(!cache.contains(&key("/b/x.RAF")), "pas ouvert depuis un an");
        assert!(cache.contains(&key("/c/x.RAF")), "ouvert à l'instant");
        // Sans date limite : seulement les disparus.
        assert_eq!(
            cache.purge(None, |_| false, |_| false, false).unwrap(),
            Usage::default()
        );
    }

    #[test]
    fn moving_entries_that_vanished_meanwhile_is_not_an_error() {
        // 26/11/2026 : dossier renommé juste après un déchargement, ses aperçus encore en
        // calcul ; un dossier d'entrées disparu entre-temps ne fait pas échouer le reste.
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("to");
        let moved = move_entries(&dir.path().join("absent"), &to, "/x").unwrap();
        assert_eq!(moved, Usage::default());
        assert!(!to.exists(), "rien créé pour rien");
        let from = dir.path().join("from");
        fs::create_dir(&from).unwrap();
        fs::write(from.join("a.jpg"), b"12").unwrap();
        fs::write(from.join("a.jpg.tmp-1"), b"en cours").unwrap();
        let moved = move_entries(&from, &to, "/x").unwrap();
        assert_eq!(
            moved,
            Usage {
                bytes: 2,
                entries: 1
            }
        );
        assert!(to.join("a.jpg").is_file() && !from.exists());
    }

    #[test]
    fn entries_of_one_folder_share_a_directory() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::open(dir.path()).unwrap();
        let key = |p: &str| Key::from_parts(p.as_ref(), 1, 1, Level::Full, "p");
        let shard = |p: &str| cache.entry_path(&key(p)).parent().unwrap().to_path_buf();
        assert_eq!(shard("/a/x.RAF"), shard("/a/y.JPG"));
        assert_ne!(shard("/a/x.RAF"), shard("/b/x.RAF"));
        assert_eq!(shard("/a/x.RAF").file_name().unwrap().len(), FOLDER_ID_LEN);
        // Même nom dans deux dossiers : même clé, rangée à deux endroits.
        assert_eq!(key("/a/x.RAF").hash, key("/b/x.RAF").hash);
    }

    #[test]
    fn relative_names_use_slashes() {
        let relative: PathBuf = ["2026", "séance"].iter().collect();
        assert_eq!(relative_name(&relative), "2026/séance");
        assert_eq!(relative_name(Path::new("")), "");
    }

    #[test]
    fn temp_paths_are_unique_and_beside_target() {
        let target = Path::new("/c/ab/abcd.jpg");
        let (a, b) = (temp_path(target), temp_path(target));
        assert_ne!(a, b);
        assert_eq!(a.parent(), target.parent());
        assert!(a.extension().is_some_and(|e| e == "tmp"));
    }

    #[test]
    fn the_wanted_root_follows_the_location() {
        let removable = [PathBuf::from("/Volumes/SD"), PathBuf::from("/Volumes/T7")];
        let folder = Path::new("/Volumes/T7/2026/séance");
        assert_eq!(wanted_root(Location::User, folder, &removable), None);
        assert_eq!(
            wanted_root(Location::Disk, folder, &removable),
            Some(PathBuf::from("/Volumes/T7"))
        );
        assert_eq!(
            wanted_root(Location::Disk, Path::new("/Users/u/Photos"), &removable),
            None,
            "pas sur un disque amovible : chez l'utilisateur"
        );
        assert_eq!(
            wanted_root(Location::Folder, folder, &removable),
            Some(folder.to_path_buf())
        );
    }

    #[test]
    fn each_disk_has_its_own_deferred_reads() {
        // Retour du 09/12/2026 : un NAS figé bloquait les relevés de tous les dossiers.
        let mounts = mount_points(
            "/dev/sda1 / ext4 rw 0 0\n\
             nas.local:/volume1/kphoto /mnt/kphoto nfs rw 0 0\n\
             gvfsd-fuse /run/user/1000/gvfs fuse.gvfsd-fuse rw 0 0\n\
             /dev/sdb1 /media/me/Carte\\040SD vfat rw 0 0\n",
        );
        let disk = |p: &str| disk_in(Path::new(p), &mounts);
        assert_eq!(disk("/mnt/kphoto/2026/a.RAF"), Path::new("/mnt/kphoto"));
        assert_eq!(disk("/home/me/Images/a.RAF"), Path::new("/"));
        assert_eq!(
            disk("/run/user/1000/gvfs/smb-share:server=nas,share=kphoto/a.RAF"),
            Path::new("/run/user/1000/gvfs/smb-share:server=nas,share=kphoto")
        );
        assert_eq!(
            disk("/media/me/Carte SD/DCIM/a.RAF"),
            Path::new("/media/me/Carte SD")
        );
        // Sans table (macOS) : un volume, sinon le disque système.
        let plain = |p: &str| disk_in(Path::new(p), &[]);
        assert_eq!(plain("/Volumes/NAS/2026/a.RAF"), Path::new("/Volumes/NAS"));
        assert_eq!(plain("/Users/me/Pictures/a.RAF"), Path::new("/"));
    }

    #[test]
    fn a_stuck_disk_does_not_hold_the_reads_of_another() {
        // Deux disques distincts sur ce système (sous Linux : /proc est un montage).
        let (stuck, other) = if cfg!(target_os = "linux") {
            ("/proc/tri-test-stuck", "/tri-test-other")
        } else if cfg!(windows) {
            (r"Z:\tri-test-stuck", r"C:\tri-test-other")
        } else {
            ("/Volumes/tri-test-stuck/a", "/tri-test-other")
        };
        assert_ne!(disk_of(Path::new(stuck)), disk_of(Path::new(other)));
        let (release, wait) = std::sync::mpsc::channel::<()>();
        defer_job("test:stuck".into(), Path::new(stuck), move || {
            let _ = wait.recv();
        });
        let (done, arrived) = std::sync::mpsc::channel();
        defer_job("test:other".into(), Path::new(other), move || {
            let _ = done.send(());
        });
        assert!(
            arrived
                .recv_timeout(std::time::Duration::from_secs(5))
                .is_ok(),
            "l'autre disque n'attend pas"
        );
        let _ = release.send(());
    }
}
