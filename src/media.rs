//! Parcours de dossier et classification des fichiers image (RAW ou « plats »).
//!
//! Voir `doc/en/media.md` pour le détail.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
use std::time::{Duration, Instant};

use std::fs;

/// Extensions RAW reconnues (formats photo gérés par LibRaw), en minuscules.
pub const RAW_EXTENSIONS: &[&str] = &[
    "3fr", "ari", "arw", "bay", "cr2", "cr3", "crw", "dcr", "dcs", "dng", "drf", "erf", "fff",
    "gpr", "iiq", "k25", "kdc", "mdc", "mef", "mos", "mrw", "nef", "nrw", "orf", "pef", "ptx",
    "pxn", "raf", "raw", "rw2", "rwl", "rwz", "sr2", "srf", "srw", "x3f",
];

/// Extensions d'images « plates » reconnues (affichées sans développement), en minuscules.
pub const FLAT_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jpe", "png", "tif", "tiff", "webp", "heic", "heif", "hif",
];

/// Nature d'un fichier image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaKind {
    /// Données capteur brutes, à développer (LibRaw).
    Raw,
    /// Image déjà développée (JPEG, TIFF, PNG...), simplement décodée.
    Flat,
}

/// Fichier image trouvé lors d'un parcours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFile {
    /// Chemin complet (racine du parcours incluse).
    pub path: PathBuf,
    /// Nature déduite de l'extension.
    pub kind: MediaKind,
}

/// Nature d'un fichier d'après son extension (insensible à la casse), `None` si non géré.
/// Les fichiers cachés (nom commençant par `.`) sont ignorés : sur les cartes SD lues par
/// macOS, `._DSCF0001.RAF` est un fichier AppleDouble, pas une image.
pub fn kind_of(path: &Path) -> Option<MediaKind> {
    let name = path.file_name()?.to_str()?;
    if name.starts_with('.') {
        return None;
    }
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if RAW_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Raw)
    } else if FLAT_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Flat)
    } else {
        None
    }
}

/// Dossiers système des NAS et des disques, jamais des dossiers de photos : miniatures
/// et métadonnées de Synology (`@eaDir`), corbeilles et instantanés (Synology, QNAP,
/// Windows). Retour du 08/12/2026 : sur un Synology, chaque dossier a son `@eaDir`, un
/// sous-dossier par photo rempli de JPEG ; parcourus, ils multipliaient le travail.
const SYSTEM_DIRS: [&str; 9] = [
    "@eaDir",
    "#recycle",
    "#snapshot",
    "@Recycle",
    "@Recently-Snapshot",
    "@__thumb",
    "$RECYCLE.BIN",
    "System Volume Information",
    "lost+found",
];

/// Vrai pour un nom de dossier à ne jamais parcourir ni montrer comme un dossier de
/// photos : caché (`.thumbnails`, `.dtrash`…) ou dossier système d'un NAS ou d'un disque
/// ([`SYSTEM_DIRS`], casse ignorée).
pub fn is_hidden_name(name: &str) -> bool {
    name.starts_with('.') || SYSTEM_DIRS.iter().any(|d| d.eq_ignore_ascii_case(name))
}

/// Vrai si un des dossiers de `path` est un dossier système d'un NAS ou d'un disque
/// ([`SYSTEM_DIRS`]) : une photo dans un `@eaDir` n'est pas une photo de l'utilisateur.
/// Pas les dossiers en point : un chemin choisi peut passer par l'un d'eux.
pub fn in_hidden_dir(path: &Path) -> bool {
    path.parent().is_some_and(|dir| {
        dir.components().any(|c| {
            let name = c.as_os_str().to_string_lossy();
            SYSTEM_DIRS.iter().any(|d| d.eq_ignore_ascii_case(&name))
        })
    })
}

/// Liste les images de `root`, jusqu'à `depth` niveaux (1 = le dossier seul, sans
/// sous-dossiers ; 0 = rien ; `usize::MAX` = sans limite). Le résultat est trié par chemin ; à chemin sans extension égal
/// (`DSCF0001.RAF` / `DSCF0001.JPG`), le RAW vient en premier.
///
/// Erreur si `root` n'est pas un dossier lisible ; les entrées illisibles à l'intérieur sont
/// ignorées.
pub fn scan(root: impl AsRef<Path>, depth: usize) -> io::Result<Vec<MediaFile>> {
    scan_counting(
        root,
        depth,
        Duration::MAX,
        &AtomicBool::new(false),
        &AtomicUsize::new(0),
    )
}

/// Comme [`scan`], pour un dossier lent (NAS, disque lent, beaucoup de sous-dossiers) :
/// `found` compte les images trouvées au fil du parcours, et `stop` l'interrompt (erreur
/// `Interrupted`).
///
/// `slow` : une demande du type d'une entrée plus lente que ce délai (partage monté par
/// GVFS : un aller-retour réseau par fichier) fait se fier aux noms pour la suite du
/// dossier (une image se reconnaît à son extension) ; `Duration::MAX` : toujours demander.
pub fn scan_counting(
    root: impl AsRef<Path>,
    depth: usize,
    slow: Duration,
    stop: &AtomicBool,
    found: &AtomicUsize,
) -> io::Result<Vec<MediaFile>> {
    let root = root.as_ref();
    if !root.metadata()?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("{} n'est pas un dossier", root.display()),
        ));
    }
    let mut files: Vec<MediaFile> = Vec::new();
    walk(root, depth, slow, stop, found, &mut files)?;
    files.sort_by(compare);
    Ok(files)
}

/// Sidecars XMP ouverts en même temps pour savoir s'ils sont de darktable
/// ([`set_check_threads`]).
static CHECK_THREADS: AtomicUsize = AtomicUsize::new(16);

/// Nombre de sidecars XMP ouverts en même temps à la lecture d'un dossier, pour savoir
/// s'ils décrivent un développement darktable (`[gui.folders] sidecar_check_threads`).
/// Un par un, un dossier de 1 811 photos sur iCloud monté sous Linux mettait plusieurs
/// minutes (retour du 19/11/2026) : chaque ouverture y est un aller-retour réseau.
pub fn set_check_threads(threads: usize) {
    CHECK_THREADS.store(threads.max(1), AtomicOrdering::Relaxed);
}

/// `check` sur chacun de `paths`, par [`CHECK_THREADS`] fils à la fois ; s'arrête avec
/// `stop` (les chemins pas vus restent absents).
fn check_parallel(
    paths: &[PathBuf],
    stop: &AtomicBool,
    check: impl Fn(&Path) -> bool + Sync,
) -> HashMap<PathBuf, bool> {
    let threads = CHECK_THREADS.load(AtomicOrdering::Relaxed).min(paths.len());
    if threads <= 1 {
        return paths.iter().map(|p| (p.clone(), check(p))).collect();
    }
    let next = AtomicUsize::new(0);
    let results = std::sync::Mutex::new(HashMap::with_capacity(paths.len()));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    if stop.load(AtomicOrdering::Relaxed) {
                        return;
                    }
                    let i = next.fetch_add(1, AtomicOrdering::Relaxed);
                    let Some(path) = paths.get(i) else {
                        return;
                    };
                    let value = check(path);
                    results
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(path.clone(), value);
                }
            });
        }
    });
    results.into_inner().unwrap_or_else(|e| e.into_inner())
}

/// Extensions de fichiers qui accompagnent les images (sidecars, réglages) : jamais des
/// dossiers, inutile de le demander au système.
const COMPANIONS: &[&str] = &[
    "xmp", "pp3", "arp", "cos", "rrdata", "gcd", "dop", "json", "txt",
];

/// Images de `dir` sur `depth` niveaux, ajoutées à `files`. Le type d'une entrée n'est
/// demandé au système que s'il le faut, et tant que c'est rapide : sur un partage monté
/// par GVFS sous Linux, le système ne le donne pas, le demander coûtait un aller-retour
/// réseau par fichier (retour du 29/10/2026 : 1 à 2 images par seconde). Une demande plus
/// lente que `slow` fait alors se fier aux noms pour le reste du dossier : une image se
/// reconnaît à son extension (un dossier nommé `x.RAF` passerait pour une image), un
/// sidecar n'est jamais un dossier, et sans sous-dossiers rien d'autre ne compte.
fn walk(
    dir: &Path,
    depth: usize,
    slow: Duration,
    stop: &AtomicBool,
    found: &AtomicUsize,
    files: &mut Vec<MediaFile>,
) -> io::Result<()> {
    if depth == 0 {
        return Ok(());
    }
    let mut subdirs = Vec::new();
    // Noms des images et des sidecars (XMP, RapidRAW) du dossier, pour les développements.
    let mut images: HashMap<String, (PathBuf, MediaKind)> = HashMap::new();
    let mut sidecars: Vec<String> = Vec::new();
    // Type des entrées demandé tant que c'est rapide.
    let mut ask = true;
    let file_type = |entry: &fs::DirEntry, ask: &mut bool| {
        let started = Instant::now();
        let kind = entry.file_type().ok();
        if started.elapsed() > slow {
            *ask = false;
        }
        kind
    };
    for entry in fs::read_dir(dir)? {
        if stop.load(AtomicOrdering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if let Some(kind) = kind_of(&path) {
            // Un dossier au nom d'image (`x.RAF`) n'en est pas une.
            if ask && file_type(&entry, &mut ask).is_some_and(|t| t.is_dir()) {
                if depth > 1 && !is_hidden_name(&entry.file_name().to_string_lossy()) {
                    subdirs.push(path);
                }
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            images.insert(name, (path.clone(), kind));
            files.push(MediaFile { path, kind });
            found.fetch_add(1, AtomicOrdering::Relaxed);
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let lower = name.to_lowercase();
        if lower.ends_with(".xmp")
            || lower.ends_with(".rrdata")
            || lower.ends_with(".pp3")
            || lower.ends_with(".arp")
            || lower.ends_with(".gcd")
        {
            sidecars.push(name.to_string());
        }
        // Le dossier caché de greycard (#624) : ses sidecars, comme s'ils étaient à côté
        // (`.greycard/IMG.RAF.gcd`).
        if name == crate::gcd::FOLDER
            && let Ok(inner) = fs::read_dir(&path)
        {
            for e in inner.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.to_lowercase().ends_with(".gcd") {
                    sidecars.push(format!("{}/{n}", crate::gcd::FOLDER));
                }
            }
            continue;
        }
        if depth == 1 {
            continue;
        }
        // Sous-dossiers cachés (`.thumbnails`, `.dtrash`…) écartés, sidecars passés.
        let companion = path
            .extension()
            .is_some_and(|e| COMPANIONS.iter().any(|c| e.eq_ignore_ascii_case(c)));
        if is_hidden_name(&name) || companion {
            continue;
        }
        // Liens symboliques pas suivis (comme avant).
        if file_type(&entry, &mut ask).is_some_and(|t| t.is_dir()) {
            subdirs.push(path);
        }
    }
    // Développements de chaque image (darktable, RapidRAW, clones et copies), d'après les
    // noms ; seul le XMP principal est ouvert, pour savoir s'il est de darktable.
    let mut by_image: HashMap<String, Vec<String>> = HashMap::new();
    for name in sidecars {
        if let Some(image) = sidecar_image(&name, &|n| images.contains_key(n)) {
            by_image.entry(image).or_default().push(name);
        }
    }
    // Les XMP à ouvrir, ouverts en parallèle (lents sur un montage réseau).
    let xmps: Vec<PathBuf> = by_image
        .values()
        .flatten()
        .filter(|n| n.to_lowercase().ends_with(".xmp"))
        .map(|n| dir.join(n))
        .collect();
    let darktable = check_parallel(&xmps, stop, crate::developments::file_is_darktable);
    if stop.load(AtomicOrdering::Relaxed) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let is_darktable = |xmp: &Path| {
        darktable
            .get(xmp)
            .copied()
            .unwrap_or_else(|| crate::developments::file_is_darktable(xmp))
    };
    // Chaque image du dossier, même sans sidecar : ses développements connus sont remplacés
    // par ceux d'aujourd'hui (un clone supprimé n'est plus connu).
    for (photo, kind) in images.values() {
        let image = photo
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let names = by_image.remove(&image).unwrap_or_default();
        let is_image = |n: &str| images.contains_key(n);
        let developments = crate::developments::find(
            photo,
            &names,
            &is_image,
            &is_darktable,
            &|rrdata| crate::rrdata::file_is_development(rrdata),
            &|profile| crate::pp3::file_is_development(profile),
            &|gcd| crate::gcd::file_lines(gcd),
        );
        crate::developments::set_for(photo, &developments);
        for development in developments {
            files.push(MediaFile {
                path: development.path(),
                kind: *kind,
            });
            found.fetch_add(1, AtomicOrdering::Relaxed);
        }
    }
    for sub in subdirs {
        // Un sous-dossier illisible est ignoré, comme une entrée illisible.
        match walk(&sub, depth - 1, slow, stop, found, files) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// Original et numéro d'un nom de clone darktable : `IMG_01.RAF` → (`IMG.RAF`, 1). Le
/// nom seul : `IMG_0001.CR2` (Canon) en a l'air aussi, c'est le sidecar sans image qui
/// fait le clone ([`walk`]).
pub fn clone_name(name: &str) -> Option<(String, u32)> {
    let (stem, extension) = name.rsplit_once('.')?;
    let (base, number) = stem.rsplit_once('_')?;
    if base.is_empty() || number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((format!("{base}.{extension}"), number.parse().ok()?))
}

/// Image (nom en minuscules) dont `name` est un sidecar de développement, si elle est
/// dans le dossier (`is_image`) : `IMG.RAF.xmp`, `IMG_01.RAF.xmp` (clone : sans image à
/// lui), `IMG.RAF.rrdata`, `IMG.RAF.c33b94.rrdata` → `img.raf`.
fn sidecar_image(name: &str, is_image: &dyn Fn(&str) -> bool) -> Option<String> {
    let lower = name.to_lowercase();
    if let Some(image) = lower.strip_suffix(".xmp") {
        if is_image(image) {
            return Some(image.to_string());
        }
        let (original, _) = clone_name(image)?;
        return is_image(&original).then_some(original);
    }
    // greycard (#624) : `IMG.RAF.gcd`, ou `.greycard/IMG.RAF.gcd`.
    if let Some(image) = lower.strip_suffix(".gcd") {
        let image = image
            .strip_prefix(&format!("{}/", crate::gcd::FOLDER))
            .unwrap_or(image);
        return is_image(image).then(|| image.to_string());
    }
    // Profils de RawTherapee / ART (31/10/2026) : `IMG.RAF.pp3`, `IMG.RAF.arp`.
    for extension in [".pp3", ".arp"] {
        if let Some(image) = lower.strip_suffix(extension) {
            return is_image(image).then(|| image.to_string());
        }
    }
    let image = lower.strip_suffix(".rrdata")?;
    if is_image(image) {
        return Some(image.to_string());
    }
    let (image, _) = image.rsplit_once('.')?;
    is_image(image).then(|| image.to_string())
}

/// Fichier à lire pour les pixels de `path` : la photo pour un développement (une
/// vignette par développement, décidé le 29-30/10/2026 ; voir [`crate::developments`]),
/// `path` lui-même sinon. Un développement a ses propres notes et son propre rendu (son
/// sidecar), mais les données de la photo.
pub fn source(path: &Path) -> Cow<'_, Path> {
    match crate::developments::get(path) {
        Some(development) => Cow::Owned(development.photo),
        None => Cow::Borrowed(path),
    }
}

/// Vrai si `path` est un développement (pas un fichier, voir [`source`]).
pub fn is_development(path: &Path) -> bool {
    crate::developments::get(path).is_some()
}

/// Vrai pour un dossier caché (nom commençant par « . ») : ses images ne sont pas
/// listées quand on parcourt les sous-dossiers.
pub fn is_hidden_dir(entry: &walkdir::DirEntry) -> bool {
    entry.file_type().is_dir() && entry.file_name().to_string_lossy().starts_with('.')
}

/// Ordre des noms : chemin sans extension, puis le RAW avant l'image plate de même nom.
pub fn compare(a: &MediaFile, b: &MediaFile) -> Ordering {
    // Un développement se range avec sa photo, juste après elle (et avant l'autre fichier
    // de la paire : `IMG.RAF`, `IMG@dt.RAF`, `IMG.JPG`), quel que soit son nom propre.
    let (sa, sb) = (source(&a.path), source(&b.path));
    sa.with_extension("")
        .cmp(&sb.with_extension(""))
        .then_with(|| (a.kind == MediaKind::Flat).cmp(&(b.kind == MediaKind::Flat)))
        .then_with(|| sa.cmp(&sb))
        .then_with(|| is_development(&a.path).cmp(&is_development(&b.path)))
        // Deux développements : l'ordre du registre (principal, clones, RapidRAW, copies),
        // pas celui des noms propres (`IMG@dt-01` passerait avant `IMG@dt`).
        .then_with(|| crate::developments::order(&a.path).cmp(&crate::developments::order(&b.path)))
        .then_with(|| a.path.cmp(&b.path))
}

/// Nom sans extension de `path`, tel qu'on l'affiche : pour un développement, celui de sa
/// photo (`IMG@dt.RAF` → `IMG`, le logiciel étant dit à part).
pub fn display_stem(path: &Path) -> String {
    let source = source(path);
    source
        .file_stem()
        .or_else(|| source.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| source.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subfolders_are_walked_without_hidden_ones_or_sidecars() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for sub in ["2026", "2026/séance", ".thumbnails"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        for name in [
            "a.RAF",
            "a.RAF.xmp",
            "2026/b.jpg",
            "2026/séance/c.NEF",
            ".thumbnails/x.jpg",
        ] {
            std::fs::write(d.join(name), b"x").unwrap();
        }
        let names = |depth| -> Vec<String> {
            let mut list: Vec<String> = scan(d, depth)
                .unwrap()
                .iter()
                .map(|f| {
                    // Barres obliques partout (Windows compris).
                    let relative = f.path.strip_prefix(d).unwrap();
                    relative.to_string_lossy().replace('\\', "/")
                })
                .collect();
            list.sort();
            list
        };
        assert_eq!(names(1), ["a.RAF"]);
        assert_eq!(names(2), ["2026/b.jpg", "a.RAF"]);
        assert_eq!(names(3), ["2026/b.jpg", "2026/séance/c.NEF", "a.RAF"]);
        assert!(names(0).is_empty());
    }

    #[test]
    fn a_counting_scan_counts_images_and_stops_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.RAF", "a.JPG", "notes.txt"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        let found = AtomicUsize::new(0);
        let files = scan_counting(
            dir.path(),
            1,
            Duration::MAX,
            &AtomicBool::new(false),
            &found,
        )
        .unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(found.load(AtomicOrdering::Relaxed), 2);
        let stopped = scan_counting(dir.path(), 1, Duration::MAX, &AtomicBool::new(true), &found);
        assert_eq!(stopped.unwrap_err().kind(), io::ErrorKind::Interrupted);
    }

    #[test]
    fn developments_are_listed_and_read_from_their_photo() {
        // Une vignette par clone (demandé le 29/10/2026) : `IMG_01.RAF.xmp` sans
        // `IMG_01.RAF` est le clone n° 1 de `IMG.RAF`.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for name in [
            "IMG.RAF",
            "IMG.RAF.rrdata",
            "IMG.RAF.c33b94.rrdata",
            // Une vraie image de ce nom : pas un clone.
            "B.JPG",
            "B_01.JPG",
            "B_01.JPG.xmp",
            // Sans original : rien.
            "C_01.RAF.xmp",
            // Nom Canon : une vraie image, pas un clone de `IMG.CR2`.
            "IMG_0001.CR2",
        ] {
            std::fs::write(d.join(name), b"x").unwrap();
        }
        // Le XMP de la photo : écrit par darktable, un développement ; par tri seul
        // (notes), non.
        std::fs::write(
            d.join("IMG.RAF.xmp"),
            r#"<x darktable:xmp_version="5" darktable:history_end="1"/>"#,
        )
        .unwrap();
        // Le `.rrdata` principal : avec des réglages, un développement (sans : des notes
        // seules, 31/10/2026) ; une copie virtuelle en est toujours un.
        std::fs::write(
            d.join("IMG.RAF.rrdata"),
            r#"{"rating": 0, "adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        for clone in ["IMG_01.RAF.xmp", "IMG_02.RAF.xmp"] {
            std::fs::write(
                d.join(clone),
                r#"<x darktable:xmp_version="5" darktable:history_end="1"/>"#,
            )
            .unwrap();
        }
        // Un sidecar orphelin d'un autre logiciel : pas un clone.
        std::fs::write(d.join("IMG_04.RAF.xmp"), r#"<x xmp:Rating="3"/>"#).unwrap();
        std::fs::write(d.join("B.JPG.xmp"), r#"<x xmp:Rating="3"/>"#).unwrap();
        let files = scan(d, 1).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            [
                "B.JPG",
                "B_01.JPG",
                "IMG.RAF",
                "IMG@dt.RAF",
                "IMG@dt-01.RAF",
                "IMG@dt-02.RAF",
                "IMG@rr.RAF",
                "IMG@rr-c33b94.RAF",
                "IMG_0001.CR2"
            ]
        );
        let clone = d.join("IMG@dt-01.RAF");
        assert!(is_development(&clone));
        assert_eq!(files[4].kind, MediaKind::Raw);
        assert_eq!(source(&clone), d.join("IMG.RAF"));
        assert!(!is_development(&d.join("B_01.JPG")));
        assert_eq!(source(&d.join("B_01.JPG")), d.join("B_01.JPG"));
    }

    #[test]
    fn a_clone_is_decoded_and_stamped_from_its_original() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        image::RgbImage::new(6, 4).save(d.join("a.jpg")).unwrap();
        std::fs::write(
            d.join("a_01.jpg.xmp"),
            r#"<x darktable:xmp_version="5" darktable:history_end="1"/>"#,
        )
        .unwrap();
        scan(d, 1).unwrap();
        let clone = d.join("a@dt-01.jpg");
        let bitmap = crate::flat::decode(&clone).unwrap();
        assert_eq!((bitmap.width, bitmap.height), (6, 4));
        assert_eq!(
            crate::cache::stamp(&clone),
            crate::cache::stamp(&d.join("a.jpg"))
        );
        assert!(crate::cache::stamp(&clone).is_some());
    }

    #[test]
    fn clone_names_give_their_original_and_number() {
        assert_eq!(clone_name("IMG_01.RAF"), Some(("IMG.RAF".into(), 1)));
        assert_eq!(
            clone_name("DSCF0001_12.jpg"),
            Some(("DSCF0001.jpg".into(), 12))
        );
        for name in ["IMG.RAF", "IMG_.RAF", "_01.RAF", "IMG_a1.RAF", "IMG_01"] {
            assert_eq!(clone_name(name), None, "{name}");
        }
    }

    fn kind(name: &str) -> Option<MediaKind> {
        kind_of(Path::new(name))
    }

    #[test]
    fn raw_extensions_are_recognized_case_insensitively() {
        for name in [
            "a.RAF", "a.raf", "a.Raf", "a.CR3", "a.nef", "a.DNG", "a.ARW",
        ] {
            assert_eq!(kind(name), Some(MediaKind::Raw), "{name}");
        }
    }

    #[test]
    fn flat_extensions_are_recognized_case_insensitively() {
        for name in [
            "a.JPG", "a.jpeg", "a.Tif", "a.TIFF", "a.png", "a.webp", "a.HEIC", "a.heif", "a.HIF",
        ] {
            assert_eq!(kind(name), Some(MediaKind::Flat), "{name}");
        }
    }

    #[test]
    fn other_files_are_ignored() {
        for name in ["a.xmp", "a.txt", "a.mov", "sans_extension", "a.raf.bak", ""] {
            assert_eq!(kind(name), None, "{name}");
        }
    }

    #[test]
    fn hidden_and_appledouble_files_are_ignored() {
        assert_eq!(kind("._DSCF0001.RAF"), None);
        assert_eq!(kind(".cache.jpg"), None);
        assert_eq!(kind("/dossier/._x.JPG"), None);
    }

    #[test]
    fn extension_lists_are_lowercase_and_disjoint() {
        for ext in RAW_EXTENSIONS.iter().chain(FLAT_EXTENSIONS) {
            assert_eq!(*ext, ext.to_ascii_lowercase());
        }
        assert!(RAW_EXTENSIONS.iter().all(|e| !FLAT_EXTENSIONS.contains(e)));
    }

    #[test]
    fn raw_sorts_before_its_jpeg_twin() {
        let f = |p: &str, kind| MediaFile {
            path: p.into(),
            kind,
        };
        let mut v = [
            f("b.RAF", MediaKind::Raw),
            f("a.JPG", MediaKind::Flat),
            f("a.RAF", MediaKind::Raw),
        ];
        v.sort_by(compare);
        let names: Vec<_> = v.iter().map(|m| m.path.to_str().unwrap()).collect();
        assert_eq!(names, ["a.RAF", "a.JPG", "b.RAF"]);
    }
}
