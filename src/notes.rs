//! Notes de tri d'un ensemble d'images : chargement depuis leurs sidecars XMP, modification,
//! et filtres (étoiles, drapeau, couleurs).
//!
//! [`NoteBook`] garde en mémoire les notes de toutes les images affichées : filtrer reste
//! instantané, seule une modification touche le disque. Le format des sidecars est l'affaire
//! du module [`crate::xmp`]. Voir `doc/en/notes.md`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::filter::{Filter, Groups, retain};
use crate::media::MediaFile;
use crate::sidecars::{self, Format};
use crate::xmp::{Color, Convention, Flag, Notes, SidecarIndex, XmpError};

/// Notes d'une image inconnue (une `const` contenant un `Vec` ne se prête pas en `&'static`).
static EMPTY: Notes = Notes::EMPTY;

/// Images dont relire les sidecars ([`NoteBook::plan_reload`]), et leurs notes d'alors.
#[derive(Debug)]
pub struct SidecarReload {
    dirs: Vec<(PathBuf, Vec<PathBuf>)>,
    before: HashMap<PathBuf, Option<Entry>>,
}

impl SidecarReload {
    /// Rien à relire.
    pub fn is_empty(&self) -> bool {
        self.dirs.is_empty()
    }

    /// Lit les sidecars (accès au disque : dans un fil à part pour l'interface).
    pub fn read(self) -> SidecarReads {
        let mut read = Vec::new();
        for (dir, images) in self.dirs {
            let index = SidecarIndex::new(&dir);
            let mut memory = crate::reconcile::Memory::open(&dir);
            let mut cache = ReadCache::open(&dir);
            for image in images {
                let (entry, merged) = read_notes(&image, &index, &mut memory, &mut cache);
                read.push((image, entry, merged));
            }
            let _ = memory.save();
            cache.save(false);
        }
        SidecarReads {
            read,
            before: self.before,
        }
    }
}

/// Sidecars relus ([`SidecarReload::read`]), à appliquer par [`NoteBook::apply_reload`].
#[derive(Debug)]
pub struct SidecarReads {
    read: Vec<(PathBuf, Entry, Option<Vec<String>>)>,
    before: HashMap<PathBuf, Option<Entry>>,
}

/// Notes d'une image et sidecars d'où elles viennent.
#[derive(Clone, Debug)]
struct Entry {
    notes: Notes,
    /// Sidecars existants, tous formats ([`crate::sidecars`]), le plus récent en tête :
    /// lu, et tous écrits. Vide : aucun, le XMP de la convention sera créé.
    sidecars: Vec<PathBuf>,
    /// Sidecar illisible ou mal formé : notes vides, et jamais réécrit.
    error: Option<String>,
    /// Sources en désaccord (issue n° 368) : notes d'avant montrées, pas de note possible
    /// avant d'avoir tranché ([`NoteBook::resolve`]).
    conflict: Option<crate::reconcile::Conflict>,
}

impl Entry {
    /// Le sidecar lu (le plus récent), ou celui qui sera créé.
    fn primary(&self, image: &Path, convention: Convention) -> PathBuf {
        self.sidecars
            .first()
            .cloned()
            .unwrap_or_else(|| convention.sidecar(image))
    }
}

/// Notes des images d'un ou plusieurs dossiers.
#[derive(Debug, Default)]
pub struct NoteBook {
    convention: Convention,
    /// Formats créés quand on note une photo qui n'en a pas (identifiants,
    /// [`crate::sidecars::SidecarSettings::creates`]) ; vide : le XMP seul.
    creates: Vec<&'static str>,
    entries: HashMap<PathBuf, Entry>,
    /// Images de chaque dossier, pour retrouver celles qui partagent un sidecar (convention
    /// Adobe : `IMG.xmp` pour `IMG.RAF` et `IMG.JPG`).
    by_dir: HashMap<PathBuf, Vec<PathBuf>>,
    /// Pendant une lecture en fond ([`NoteBook::pending`]) : les images lues ou écrites
    /// depuis, plus fraîches que ce que rapportera la lecture ([`NoteBook::adopt`]).
    touched: Option<HashSet<PathBuf>>,
    /// Images dont les notes viennent d'être fusionnées depuis d'autres sources, et
    /// lesquelles (à dire à l'utilisateur, [`NoteBook::take_merged`]).
    merged: Vec<(PathBuf, Vec<String>)>,
    /// Écriture automatique (`[xmp] embed`) et racines exclues au niveau « internes »
    /// (disques amovibles, partages réseau) ; réglages propres aux dossiers, lus une fois.
    auto: crate::embedded::Auto,
    outside: Vec<PathBuf>,
    folder_embed: std::cell::RefCell<HashMap<PathBuf, Option<bool>>>,
    /// Notes connues d'ailleurs (l'index) des photos injoignables (« Toutes les photos »,
    /// dossier renommé, disque débranché) : montrées à la place des notes vides.
    known: HashMap<PathBuf, Notes>,
}

/// Notes de `images` (toutes dans `dir`), lues avec une seule liste du dossier ; un
/// sidecar n'est ouvert que s'il existe. `done` compte les images lues.
fn read_entries(
    dir: &Path,
    images: &[PathBuf],
    done: Option<&AtomicUsize>,
    stop: Option<&AtomicBool>,
) -> Vec<(PathBuf, Entry, Option<Vec<String>>)> {
    let stopped = || stop.is_some_and(|s| s.load(Ordering::Relaxed));
    if stopped() {
        return Vec::new();
    }
    let start = std::time::Instant::now();
    let index = SidecarIndex::new(dir);
    let mut memory = crate::reconcile::Memory::open(dir);
    let mut cache = ReadCache::open(dir);
    // Tout le dossier, à son ouverture (qui oublie les relevés retenus de ses fichiers) :
    // les relevés des images partagés avec les vignettes.
    cache.shared_stamps = done.is_some();
    cache.stats.listing = start.elapsed();
    let entries: Vec<_> = images
        .iter()
        .take_while(|_| !stopped())
        .map(|image| {
            let (entry, merged) = read_notes(image, &index, &mut memory, &mut cache);
            if let Some(done) = done {
                done.fetch_add(1, Ordering::Relaxed);
            }
            (image.clone(), entry, merged)
        })
        .collect();
    // Lecture seule partout (ni dossier, ni données) : rien n'est retenu, on relira.
    let _ = memory.save();
    // Tout le dossier lu : les images qui n'y sont plus quittent le cache.
    let written = cache.save(!stopped() && entries.len() == images.len() && done.is_some());
    // Lecture de tout le dossier (pas une image notée) : le bilan au journal.
    if done.is_some() {
        cache.report(entries.len(), &written);
    }
    entries
}

/// Notes lues la dernière fois dans le dossier ([`crate::store::NOTES_READ`], 26/11/2026 :
/// sur un NAS, chaque ouverture relisait tous les sidecars et ouvrait toutes les images,
/// 2 820 fichiers). Une image dont aucune source n'a changé (même liste, même date, même
/// taille) et dont la mémoire des notes est la même a les notes d'alors, sans rien
/// ouvrir : il ne reste que les relevés de date et de taille. Sans dossier de données :
/// rien n'est gardé.
#[derive(Default)]
struct ReadCache {
    path: Option<(PathBuf, PathBuf)>,
    images: HashMap<String, Cached>,
    seen: HashSet<String>,
    changed: bool,
    /// Bilan de la lecture, pour le journal ([`ReadCache::report`]).
    stats: ReadStats,
    /// Relevé d'une image pris dans ceux que garde tout `tri` ([`shared_stamp`]).
    shared_stamps: bool,
}

/// Date et taille de l'image `path`, relevées une fois pour tout `tri`
/// ([`crate::cache::stamp`], les mêmes que pour ses vignettes). Bilan du 26/11/2026 : sur
/// un partage SMB (GVFS), 2 820 notes reprises du cache, mais 792 s de relevés, chacun en
/// plus de celui des vignettes. Seulement à l'ouverture du dossier, qui oublie les relevés
/// de ses fichiers : une image que `tri` vient de réécrire (notes inscrites dedans) n'a
/// pas d'autre relevé à jour.
fn shared_stamp(path: &Path) -> Option<crate::reconcile::Stamp> {
    let (size, modified) = crate::cache::stamp(path)?;
    Some(crate::reconcile::Stamp {
        modified: u64::try_from(modified).unwrap_or(u64::MAX),
        size,
    })
}

/// Ce que le cache a donné pendant une lecture (diagnostic du 26/11/2026 : sur le NAS de
/// l'utilisateur, tout était encore relu à la deuxième ouverture).
#[derive(Default)]
struct ReadStats {
    /// Images dans le cache à l'ouverture.
    loaded: usize,
    hits: usize,
    /// Pas dans le cache.
    absent: usize,
    /// Sources différentes (liste, date ou taille).
    sources: usize,
    /// Mémoire des notes différente.
    memory: usize,
    /// Date ou taille d'une source illisible, ou sidecar ailleurs que dans le dossier.
    unstamped: usize,
    /// Un exemple de sources différentes : nom, avant, maintenant.
    example: Option<String>,
    /// Temps passé à lister le dossier, à relever dates et tailles, à relire et fusionner.
    listing: std::time::Duration,
    stamping: std::time::Duration,
    reading: std::time::Duration,
}

/// Ce qu'une lecture a donné pour une image.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Cached {
    /// Sources (noms de fichiers, dans l'ordre de lecture) et leur date et taille.
    sources: Vec<(String, crate::reconcile::Stamp)>,
    /// Sidecars lus, le plus récent en tête (noms dans le dossier).
    sidecars: Vec<String>,
    /// Empreinte de la mémoire des notes de l'image après la lecture.
    memory: String,
    stars: u8,
    flag: Flag,
    colors: Vec<Color>,
}

impl ReadCache {
    fn open(dir: &Path) -> ReadCache {
        ReadCache::open_in(crate::store::data_dir(), dir)
    }

    /// Cache de `dir` gardé dans le dossier de données `data`.
    fn open_in(data: Option<PathBuf>, dir: &Path) -> ReadCache {
        let Some(data) = data else {
            return ReadCache::default();
        };
        let images = crate::store::read_local(&data, dir, crate::store::NOTES_READ)
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut cache = ReadCache {
            path: Some((data, dir.to_path_buf())),
            images,
            ..ReadCache::default()
        };
        cache.stats.loaded = cache.images.len();
        cache
    }

    /// Une ligne à la trace du journal (`[log] trace`) sur ce que le cache a donné pour
    /// `count` images.
    fn report(&self, count: usize, written: &Option<String>) {
        let Some((data, dir)) = &self.path else {
            return;
        };
        // Bilan de diagnostic (lenteurs sur un partage, 26/11/2026) : à la trace
        // détaillée seulement (`[log] trace`), une entrée par dossier lu encombrerait le
        // journal (« Toutes les photos » en lit beaucoup).
        if !crate::log::tracing() {
            return;
        }
        let s = &self.stats;
        crate::log::write(
            crate::log::Level::Trace,
            "notes",
            &format!(
                "{}: {count} images, {} from the read cache, {} read again",
                dir.display(),
                s.hits,
                count - s.hits
            ),
            &format!(
                "cache entries at opening: {}\nnot cached: {}\nsources changed: {}\n\
                 ratings memory changed: {}\nsources without date or size: {}\n\
                 example: {}\ncache: {} ({})\n\
                 time: listing {:.1} s, dates and sizes {:.1} s, reading again {:.1} s",
                s.loaded,
                s.absent,
                s.sources,
                s.memory,
                s.unstamped,
                s.example.as_deref().unwrap_or("-"),
                crate::store::local_path(data, dir, crate::store::NOTES_READ).display(),
                written.as_deref().unwrap_or("unchanged"),
                s.listing.as_secs_f32(),
                s.stamping.as_secs_f32(),
                s.reading.as_secs_f32(),
            ),
        );
    }

    fn get(&mut self, name: &str) -> Option<&Cached> {
        self.seen.insert(name.to_string());
        self.images.get(name)
    }

    fn put(&mut self, name: &str, cached: Option<Cached>) {
        self.seen.insert(name.to_string());
        let old = match cached {
            Some(c) => self.images.insert(name.to_string(), c.clone()) != Some(c),
            None => self.images.remove(name).is_some(),
        };
        self.changed |= old;
    }

    /// Écrit le cache s'il a changé ; `prune` : oublie les images pas lues cette fois.
    /// Renvoie ce qui s'est passé, pour le journal (`None` : rien à écrire).
    fn save(&mut self, prune: bool) -> Option<String> {
        if prune {
            let before = self.images.len();
            let seen = std::mem::take(&mut self.seen);
            self.images.retain(|name, _| seen.contains(name));
            self.changed |= self.images.len() != before;
        }
        let (true, Some((data, dir))) = (self.changed, &self.path) else {
            return None;
        };
        let bytes = serde_json::to_vec(&self.images).map_err(|e| e.to_string());
        Some(
            match bytes.and_then(|b| {
                crate::store::write_local(data, dir, crate::store::NOTES_READ, &b)
                    .map_err(|e| e.to_string())
            }) {
                Ok(()) => format!("written, {} images", self.images.len()),
                Err(e) => format!("not written: {e}"),
            },
        )
    }
}

/// Empreinte de ce que la mémoire des notes retient de `name`.
fn memory_print(memory: &crate::reconcile::Memory, name: &str) -> String {
    let json = serde_json::to_vec(&memory.get(name)).unwrap_or_default();
    blake3::hash(&json).to_hex()[..16].to_string()
}

/// Notes de `image` et les sources qui les portent. Un développement
/// ([`crate::developments`]) a les siennes dans son sidecar : XMP de darktable, `.rrdata`
/// de RapidRAW ([`crate::rrdata`]) ; une photo, dans tous ses sidecars
/// ([`crate::sidecars`]) et dans l'image elle-même ([`crate::embedded`]). Plusieurs
/// sources : fusionnées d'après ce que `memory` en retenait ([`crate::reconcile`]) ;
/// renvoie aussi les sources d'où vient une fusion.
fn read_notes(
    image: &Path,
    index: &SidecarIndex,
    memory: &mut crate::reconcile::Memory,
    cache: &mut ReadCache,
) -> (Entry, Option<Vec<String>>) {
    read_notes_with(image, index, memory, cache, &sidecars::inactive())
}

/// Sidecars qui portent les notes de `image` : celui d'un développement, sinon ceux de la
/// photo, sans les formats des logiciels `inactive` ([`sidecars::set_inactive`]).
fn notes_sidecars(
    image: &Path,
    index: &SidecarIndex,
    inactive: &[crate::develop::Engine],
) -> Vec<PathBuf> {
    match crate::developments::get(image) {
        Some(development) => development.notes_sidecars(index),
        None => sidecars::note_formats(inactive)
            .flat_map(|f| f.existing_all(image, index))
            .collect(),
    }
}

/// [`read_notes`], les logiciels inactifs donnés (`inactive`).
fn read_notes_with(
    image: &Path,
    index: &SidecarIndex,
    memory: &mut crate::reconcile::Memory,
    cache: &mut ReadCache,
    inactive: &[crate::develop::Engine],
) -> (Entry, Option<Vec<String>>) {
    let mut sidecars = notes_sidecars(image, index, inactive);
    if sidecars.len() > 1 {
        // Le plus récent en tête (celui qu'on montre comme « lu »).
        sidecars.sort_by_key(|p| {
            std::cmp::Reverse(
                std::fs::metadata(p)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
            )
        });
    }
    let name = file_name(image);
    // Les sources telles qu'elles sont (date, taille), sans les ouvrir.
    let dir = dir_of(image);
    let start = std::time::Instant::now();
    let stamped: Option<Vec<(String, crate::reconcile::Stamp)>> = sidecars
        .iter()
        .map(|p| (p.parent() == Some(dir.as_path())).then_some(p.as_path()))
        .chain(crate::embedded::supports(image).then_some(Some(image)))
        .map(|p| {
            let p = p?;
            let stamp = if cache.shared_stamps && p == image {
                shared_stamp(p)
            } else {
                crate::reconcile::Stamp::of(p).ok()
            };
            Some((file_name(p), stamp?))
        })
        .collect();
    cache.stats.stamping += start.elapsed();
    let print = memory_print(memory, &name);
    let hit = match (&stamped, cache.get(&name)) {
        (None, _) => {
            cache.stats.unstamped += 1;
            None
        }
        (Some(_), None) => {
            cache.stats.absent += 1;
            None
        }
        (Some(now), Some(c)) if c.sources != *now => {
            let example = format!("{name}: {:?} -> {now:?}", c.sources);
            let stats = &mut cache.stats;
            stats.sources += 1;
            stats.example.get_or_insert(example);
            None
        }
        (Some(_), Some(c)) if c.memory != print => {
            cache.stats.memory += 1;
            None
        }
        (Some(_), Some(c)) => Some(c.clone()),
    };
    if let Some(c) = hit {
        cache.stats.hits += 1;
        let notes = Notes {
            stars: c.stars,
            flag: c.flag,
            colors: c.colors.clone(),
        };
        let entry = Entry {
            notes,
            sidecars,
            error: None,
            conflict: None,
        };
        return (entry, None);
    }
    let start = std::time::Instant::now();
    let (entry, merged) = reconcile_notes(image, &name, sidecars, memory);
    cache.stats.reading += start.elapsed();
    // Sans source (RAW sans sidecar), rien n'est ouvert : rien à garder.
    let cached = stamped
        .filter(|s| !s.is_empty() && entry.error.is_none() && entry.conflict.is_none())
        .map(|sources| Cached {
            sources,
            sidecars: entry.sidecars.iter().map(|p| file_name(p)).collect(),
            memory: memory_print(memory, &name),
            stars: entry.notes.stars,
            flag: entry.notes.flag,
            colors: entry.notes.colors.clone(),
        });
    cache.put(&name, cached);
    (entry, merged)
}

/// Lecture des sources de `image` (nom `name`, sidecars `sidecars`) et fusion
/// ([`read_notes`], sans le cache).
fn reconcile_notes(
    image: &Path,
    name: &str,
    sidecars: Vec<PathBuf>,
    memory: &mut crate::reconcile::Memory,
) -> (Entry, Option<Vec<String>>) {
    use crate::reconcile::{Outcome, reconcile};
    let sources = match sources_of(image, &sidecars) {
        Ok(sources) => sources,
        Err(error) => {
            let entry = Entry {
                notes: Notes::default(),
                sidecars,
                error: Some(error),
                conflict: None,
            };
            return (entry, None);
        }
    };
    if sources.iter().all(|s| s.silent) {
        memory.set(name, None);
        let entry = Entry {
            notes: Notes::default(),
            sidecars,
            error: None,
            conflict: None,
        };
        return (entry, None);
    }
    let (notes, outcome, keep) = reconcile(memory.get(name), &sources);
    if keep.is_some() {
        memory.set(name, keep);
    }
    let (conflict, merged) = match outcome {
        Outcome::Same => (None, None),
        Outcome::Merged { from } => (None, Some(from)),
        Outcome::Conflict(c) => (Some(c), None),
    };
    let entry = Entry {
        notes,
        sidecars,
        error: None,
        conflict,
    };
    (entry, merged)
}

/// Nom de fichier de `path`, clé de la mémoire des notes.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Sources des notes de `image` telles qu'elles sont : ses sidecars, et l'image elle-même
/// si elle en porte. Un sidecar illisible : erreur (rien n'est fusionné).
fn sources_of(image: &Path, sidecars: &[PathBuf]) -> Result<Vec<crate::reconcile::Source>, String> {
    use crate::reconcile::{Source, Stamp};
    let mut sources = Vec::new();
    for sidecar in sidecars {
        let notes = read_sidecar(sidecar)?;
        // Le `.gcd` de Greycard (#624) : muet sans bloc `meta` (un export seul) ; écrit en
        // connaissance du XMP actuel, une décision ([`crate::reconcile::Source::informed`]).
        let (silent, informed) = if sidecars::Gcd.owns(sidecar) {
            let text = std::fs::read_to_string(sidecar).unwrap_or_default();
            (
                !crate::gcd::has_meta(&text),
                crate::gcd::saw_current_xmp(&text, &dir_of(&gcd_dir_photo(sidecar))),
            )
        } else {
            (false, false)
        };
        sources.push(Source {
            name: file_name(sidecar),
            stamp: Stamp::of(sidecar).unwrap_or_default(),
            notes,
            silent,
            informed,
        });
    }
    // L'image elle-même (issue n° 276), si elle peut porter des notes : muette sans notes
    // (une note qui y apparaît ensuite est alors un changement connu). Illisible : ignorée
    // (une image abîmée ne bloque pas ses sidecars).
    if crate::embedded::supports(image)
        && let Ok(inside) = crate::embedded::read(image)
    {
        sources.push(Source {
            name: file_name(image),
            stamp: Stamp::of(image).unwrap_or_default(),
            silent: inside.is_none(),
            informed: false,
            notes: inside.unwrap_or_default(),
        });
    }
    Ok(sources)
}

/// Un fichier du dossier des photos de `gcd` (`IMG.RAF.gcd` à côté, ou dans `.greycard/`) :
/// sert à trouver le XMP que Greycard nomme.
fn gcd_dir_photo(gcd: &Path) -> PathBuf {
    let dir = dir_of(gcd);
    match dir.file_name() {
        Some(n) if n == crate::gcd::FOLDER => dir_of(&dir).join("x"),
        _ => dir.join("x"),
    }
}

/// Après une écriture par `tri` : les sources de `image` retenues telles qu'elles sont
/// maintenant, avec `notes` (ce que `tri` vient d'écrire fait foi ; une source restée en
/// retard, l'image non réécrite, n'est pas un changement).
fn remember(image: &Path, notes: &Notes) {
    let dir = dir_of(image);
    let index = SidecarIndex::new(&dir);
    let sidecars = notes_sidecars(image, &index, &sidecars::inactive());
    let Ok(sources) = sources_of(image, &sidecars) else {
        return;
    };
    let mut memory = crate::reconcile::Memory::open(&dir);
    let name = file_name(image);
    let remembered = (!sources.iter().all(|s| s.silent))
        .then(|| crate::reconcile::Remembered::agreed(notes, &sources));
    memory.set(&name, remembered);
    let _ = memory.save();
}

/// Notes du sidecar `sidecar`, de son format.
fn read_sidecar(sidecar: &Path) -> Result<Notes, String> {
    sidecars::of(sidecar).read(sidecar)
}

/// Écrit `notes` dans `sidecar`, de son format (le reste du fichier gardé).
fn write_sidecar(sidecar: &Path, notes: &Notes) -> Result<(), String> {
    sidecars::of(sidecar).write(sidecar, notes).map(|_| ())
}

/// Vrai si `a` et `b` désignent le même chemin, sans tenir compte de la casse (`IMG.XMP`
/// et `IMG.xmp`, voir [`SidecarIndex`]).
fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str()
        .to_string_lossy()
        .eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
}

fn dir_of(image: &Path) -> PathBuf {
    image.parent().unwrap_or(Path::new(".")).to_path_buf()
}

impl NoteBook {
    /// Lit les notes de `images`. Chaque dossier n'est listé qu'une fois ; un sidecar
    /// illisible donne des notes vides et une erreur ([`NoteBook::error`]), sans arrêter le
    /// chargement. `convention` : nom d'un sidecar créé par une écriture.
    pub fn load<'a>(
        images: impl IntoIterator<Item = &'a Path>,
        convention: Convention,
    ) -> NoteBook {
        let mut book = NoteBook::pending(images, convention);
        book.touched = None;
        book.reload();
        book
    }

    /// Lit les notes des images de `files` (sortie de [`crate::media::scan`]).
    pub fn load_files(files: &[MediaFile], convention: Convention) -> NoteBook {
        NoteBook::load(files.iter().map(|f| f.path.as_path()), convention)
    }

    /// [`NoteBook::load`], en comptant les images lues dans `done` (lecture en fond avec
    /// progression, voir [`crate::folder::Loading`]).
    pub fn load_counting(
        files: &[MediaFile],
        convention: Convention,
        done: &AtomicUsize,
    ) -> NoteBook {
        NoteBook::load_until(files, convention, done, &AtomicBool::new(false))
    }

    /// Notes de `files` telles que les a gardées la dernière lecture
    /// ([`crate::store::NOTES_READ`]), sans rien vérifier ni ouvrir : à montrer en
    /// attendant la lecture ([`NoteBook::load_until`], qui vérifie), par [`NoteBook::seed`].
    /// Sur un disque lent, la vérification seule prend des minutes (26/11/2026). Une image
    /// absente du cache n'y est pas.
    pub fn from_read_cache(files: &[MediaFile], convention: Convention) -> NoteBook {
        NoteBook::from_read_cache_in(files, convention, crate::store::data_dir())
    }

    fn from_read_cache_in(
        files: &[MediaFile],
        convention: Convention,
        data: Option<PathBuf>,
    ) -> NoteBook {
        let mut book = NoteBook::pending(files.iter().map(|f| f.path.as_path()), convention);
        book.touched = None;
        for (dir, images) in &book.by_dir {
            let cache = ReadCache::open_in(data.clone(), dir);
            for image in images {
                let Some(c) = cache.images.get(&file_name(image)) else {
                    continue;
                };
                let entry = Entry {
                    notes: Notes {
                        stars: c.stars,
                        flag: c.flag,
                        colors: c.colors.clone(),
                    },
                    sidecars: c.sidecars.iter().map(|n| dir.join(n)).collect(),
                    error: None,
                    conflict: None,
                };
                book.entries.insert(image.clone(), entry);
            }
        }
        book
    }

    /// Comme [`NoteBook::load_counting`], arrêtée dès que `stop` passe à vrai (dossier
    /// quitté : sur un NAS, finir de lire ses sidecars ralentissait le dossier suivant) ;
    /// le carnet est alors incomplet, à jeter.
    pub fn load_until(
        files: &[MediaFile],
        convention: Convention,
        done: &AtomicUsize,
        stop: &AtomicBool,
    ) -> NoteBook {
        let mut book = NoteBook::pending(files.iter().map(|f| f.path.as_path()), convention);
        book.touched = None;
        for (dir, images) in &book.by_dir {
            for (image, entry, merged) in read_entries(dir, images, Some(done), Some(stop)) {
                if let Some(from) = merged {
                    book.merged.push((image.clone(), from));
                }
                book.entries.insert(image, entry);
            }
        }
        book
    }

    /// Carnet de `images` dont les notes ne sont pas encore lues (elles le sont en fond,
    /// puis reprises par [`NoteBook::adopt`]) : notes vides en attendant ; une image notée
    /// entre-temps est lue seule, à la demande.
    pub fn pending<'a>(
        images: impl IntoIterator<Item = &'a Path>,
        convention: Convention,
    ) -> NoteBook {
        let mut book = NoteBook {
            convention,
            touched: Some(HashSet::new()),
            ..NoteBook::default()
        };
        for image in images {
            book.by_dir
                .entry(dir_of(image))
                .or_default()
                .push(image.to_path_buf());
        }
        book
    }

    /// Écriture automatique (`[xmp] embed`, issue n° 368) : `auto`, et `outside` les
    /// racines des disques amovibles et partages réseau, exclues au niveau
    /// [`crate::embedded::Auto::Internal`].
    pub fn set_embed(&mut self, auto: crate::embedded::Auto, outside: Vec<PathBuf>) {
        self.auto = auto;
        self.outside = outside;
    }

    /// Réglage propre au dossier `dir` : `Some(true)` toujours écrire, `Some(false)`
    /// jamais, `None` selon `[xmp] embed` ([`crate::reconcile::Memory::embed`]).
    pub fn folder_embed(&self, dir: &Path) -> Option<bool> {
        if let Some(&known) = self.folder_embed.borrow().get(dir) {
            return known;
        }
        let value = crate::reconcile::Memory::open(dir).embed();
        self.folder_embed
            .borrow_mut()
            .insert(dir.to_path_buf(), value);
        value
    }

    /// Change le réglage propre au dossier `dir` (gardé dans son `.tri/notes.json`).
    pub fn set_folder_embed(&mut self, dir: &Path, embed: Option<bool>) -> std::io::Result<()> {
        let mut memory = crate::reconcile::Memory::open(dir);
        memory.set_embed(embed);
        memory.save()?;
        self.folder_embed
            .borrow_mut()
            .insert(dir.to_path_buf(), embed);
        Ok(())
    }

    /// Vrai si `tri` écrit de lui-même les notes de `image` partout (son image, la
    /// propagation d'une fusion) : réglage du dossier, sinon `[xmp] embed` d'après le
    /// disque.
    pub fn writes_automatically(&self, image: &Path) -> bool {
        use crate::embedded::Auto;
        match self.folder_embed(&dir_of(image)) {
            Some(on) => on,
            None => match self.auto {
                Auto::Never => false,
                Auto::Everywhere => true,
                Auto::Internal => !self.outside.iter().any(|r| image.starts_with(r)),
            },
        }
    }

    /// [`NoteBook::writes_automatically`] sans lire le disque : `None` si le réglage du
    /// dossier n'est pas encore connu (il le sera à la prochaine écriture de notes).
    pub fn writes_automatically_known(&self, image: &Path) -> Option<bool> {
        let known = self.folder_embed.borrow().get(&dir_of(image)).copied()?;
        Some(known.is_some_and(|on| on) || (known.is_none() && self.writes_automatically(image)))
    }

    /// Vrai si les notes de `image` vont aussi dans l'image à chaque écriture.
    fn embeds(&self, image: &Path) -> bool {
        crate::embedded::supports(image)
            && crate::developments::get(image).is_none()
            && self.writes_automatically(image)
    }

    /// Propage à toutes leurs sources les notes fusionnées de `images` (issue n° 368 :
    /// une couleur posée dans XnView va aussitôt dans le XMP de darktable) : leurs
    /// sidecars existants, et l'image si elle les reçoit d'office. Seulement là où `tri`
    /// écrit de lui-même ([`NoteBook::writes_automatically`]) ; jamais une image en conflit
    /// ou au sidecar illisible. Renvoie les images écrites, et la première erreur.
    pub fn propagate(&mut self, images: &[PathBuf]) -> (Vec<PathBuf>, Option<String>) {
        let mut written = Vec::new();
        let mut error = None;
        for image in images {
            let Some(entry) = self.entries.get(image) else {
                continue;
            };
            if entry.conflict.is_some()
                || entry.error.is_some()
                || !self.writes_automatically(image)
            {
                continue;
            }
            let notes = entry.notes.clone();
            let mut failed = false;
            for sidecar in entry.sidecars.clone() {
                if let Err(e) = write_sidecar(&sidecar, &notes) {
                    error.get_or_insert(format!("{} : {e}", sidecar.display()));
                    failed = true;
                }
            }
            if self.embeds(image)
                && let Err(e) = crate::embedded::write(image, &notes)
            {
                error.get_or_insert(format!("{} : {e}", image.display()));
                failed = true;
            }
            remember(image, &notes);
            if !failed {
                written.push(image.clone());
            }
        }
        (written, error)
    }

    /// Inscrit les notes actuelles de `images` dans les images elles-mêmes (sur demande,
    /// `tri --embed-notes`, action de l'interface). Pour chaque image : vrai si le fichier
    /// a changé, ou l'erreur (format sans notes, image mal formée…). Les sidecars ne
    /// changent pas.
    /// `dry_run` : rien n'est écrit, le bilan dit ce qui changerait. Une image sans note
    /// ni notes déjà inscrites reste telle quelle.
    pub fn embed(&self, images: &[PathBuf], dry_run: bool) -> Vec<(PathBuf, Result<bool, String>)> {
        images
            .iter()
            .map(|image| {
                let notes = self.notes(image);
                let result = match self.error(image) {
                    // Un développement n'est pas un fichier : ses notes sont dans son
                    // sidecar (bug du 07/11/2026 : « No such file » sur `IMG@dt.jpg`).
                    _ if crate::developments::get(image).is_some() => Ok(false),
                    Some(error) => Err(error.to_string()),
                    // En conflit : l'image est l'une des sources en désaccord, on ne
                    // l'écrase pas.
                    None if self.conflict(image).is_some() => Err(crate::t!("notes-conflict")),
                    None if dry_run => crate::embedded::would_change(image, notes),
                    None => crate::embedded::write(image, notes),
                };
                (image.clone(), result)
            })
            .collect()
    }

    /// Relit les notes inscrites dans `images` et les recopie dans leurs sidecars (sur
    /// demande : notes changées dans un autre logiciel qui les écrit dans l'image,
    /// XnView MP…), comme une note posée dans `tri` : la paire RAW+JPEG suit. Pour chaque
    /// image : vrai si ses notes ont changé, ou l'erreur. Une image sans notes inscrites, ou
    /// aux mêmes notes, reste telle quelle ; une image en conflit aussi (erreur : à
    /// trancher d'abord, jamais en silence). `dry_run` : rien n'est écrit.
    pub fn import(
        &mut self,
        images: &[PathBuf],
        dry_run: bool,
    ) -> Vec<(PathBuf, Result<bool, String>)> {
        images
            .iter()
            .map(|image| {
                // À jour : mêmes notes montrées, et chaque sidecar les porte déjà (une
                // fusion depuis l'image laisse les sidecars en retard).
                let current = |inside: &Notes| {
                    *self.notes(image) == *inside
                        && self.conflict(image).is_none()
                        && self
                            .sidecars(image)
                            .iter()
                            .all(|s| read_sidecar(s).is_ok_and(|n| n == *inside))
                };
                // Un développement n'est pas un fichier : rien d'inscrit dedans.
                if crate::developments::get(image).is_some() {
                    return (image.clone(), Ok(false));
                }
                // En conflit : jamais tranché en silence (retour du 07/11/2026), on
                // demande d'abord ([`NoteBook::resolve`], boîte de l'interface).
                if self.conflict(image).is_some() {
                    return (image.clone(), Err(crate::t!("notes-conflict")));
                }
                let result = match crate::embedded::read(image) {
                    Err(e) => Err(crate::t!("embed-io", error = e.to_string())),
                    Ok(None) => Ok(false),
                    Ok(Some(inside)) if current(&inside) => Ok(false),
                    Ok(Some(_)) if dry_run => Ok(true),
                    Ok(Some(inside)) => self
                        .resolve(image, &inside)
                        .map(|_| true)
                        .map_err(|e| e.to_string()),
                };
                (image.clone(), result)
            })
            .collect()
    }

    /// Convention des sidecars créés par une écriture.
    pub fn convention(&self) -> Convention {
        self.convention
    }

    /// Formats créés quand on note une photo qui n'en a pas (identifiants,
    /// [`crate::sidecars::SidecarSettings::creates`]).
    pub fn set_creates(&mut self, creates: Vec<&'static str>) {
        self.creates = creates;
    }

    /// Vrai si une image suivie a déjà un sidecar du format `format` (le dossier en
    /// contient : le logiciel y est utilisé).
    pub fn has_format(&self, format: &dyn Format) -> bool {
        self.entries
            .values()
            .any(|e| e.sidecars.iter().any(|s| format.owns(s)))
    }

    /// Sidecars à créer pour `image` quand on la note : ceux des formats de
    /// [`NoteBook::set_creates`] qu'elle n'a pas (jamais pour un développement, qui n'a
    /// que le sien ; le XMP toujours).
    fn missing(&self, image: &Path) -> Vec<(&'static dyn Format, PathBuf)> {
        let Some(entry) = self.entries.get(image) else {
            return Vec::new();
        };
        if crate::developments::get(image).is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for f in sidecars::formats().iter().copied() {
            if f.id() != "xmp" && !self.creates.contains(&f.id()) {
                continue;
            }
            if self.convention == Convention::Both && f.id() == "xmp" {
                // Les deux : chacun des deux noms qui manque (comparés sans la casse).
                for path in f.wanted(image, self.convention) {
                    if !entry.sidecars.iter().any(|s| same_path(s, &path)) {
                        out.push((f, path));
                    }
                }
            } else if !entry.sidecars.iter().any(|s| f.owns(s)) {
                // Un sidecar existant du format est réutilisé, quel que soit son nom.
                out.push((f, f.new_path(image, self.convention)));
            }
        }
        out
    }

    /// Vrai si des notes sont attendues d'une lecture en fond ([`NoteBook::pending`]).
    pub fn is_pending(&self) -> bool {
        self.touched.is_some()
    }

    /// Reprend les notes lues en fond : celles des images lues ou écrites depuis le
    /// début de la lecture sont gardées, plus fraîches.
    pub fn adopt(&mut self, loaded: NoteBook) {
        let touched = self.touched.take().unwrap_or_default();
        self.merged.extend(loaded.merged);
        for (image, entry) in loaded.entries {
            if !touched.contains(&image) {
                self.entries.insert(image, entry);
            }
        }
    }

    /// Notes en attente d'une lecture en fond : celles d'un carnet `known` (le même dossier
    /// lu avant, ou [`NoteBook::from_read_cache`]) en attendant, sans les marquer comme plus
    /// fraîches ; celles des images notées depuis le début de la lecture restent.
    pub fn seed(&mut self, known: &NoteBook) {
        let touched = self.touched.clone().unwrap_or_default();
        for images in self.by_dir.values() {
            for image in images {
                if let Some(entry) = known.entries.get(image)
                    && !touched.contains(image)
                {
                    self.entries.insert(image.clone(), entry.clone());
                }
            }
        }
    }

    /// Relit les notes de `images` seules (une liste du dossier par dossier).
    fn reload_images(&mut self, images: &[PathBuf]) {
        let mut by_dir: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
        for image in images {
            by_dir.entry(dir_of(image)).or_default().push(image.clone());
        }
        for (dir, images) in by_dir {
            for (image, entry, merged) in read_entries(&dir, &images, None, None) {
                if let Some(from) = merged {
                    self.merged.push((image.clone(), from));
                }
                if let Some(touched) = &mut self.touched {
                    touched.insert(image.clone());
                }
                self.entries.insert(image, entry);
            }
        }
    }

    /// Relit le dossier `dir` (sidecars créés, supprimés, ou modifiés par un autre
    /// logiciel).
    fn reload_dir(&mut self, dir: &Path) {
        let images = self.by_dir.get(dir).cloned().unwrap_or_default();
        self.reload_images(&images);
    }

    /// Ajoute `image` (inconnue) et lit ses notes, avec celles de sa paire.
    fn add(&mut self, image: &Path) {
        let dir = dir_of(image);
        let images = self.by_dir.entry(dir).or_default();
        if !images.iter().any(|p| p == image) {
            images.push(image.to_path_buf());
        }
        let mut targets = vec![image.to_path_buf()];
        targets.extend(self.siblings(image));
        self.reload_images(&targets);
    }

    /// Relit tout depuis le disque.
    pub fn reload(&mut self) {
        let dirs: Vec<PathBuf> = self.by_dir.keys().cloned().collect();
        for dir in dirs {
            self.reload_dir(&dir);
        }
    }

    /// Relit les notes des images concernées par les sidecars `sidecars` (créés, modifiés
    /// ou supprimés par un autre logiciel, voir [`crate::watch`]) : `IMG.RAF.xmp` pour
    /// `IMG.RAF`, `IMG.xmp` pour `IMG.RAF` et `IMG.JPG`. Renvoie les images dont les notes
    /// (ou l'erreur de lecture) ont changé : rien quand c'est `tri` qui vient d'écrire.
    /// En une fois ; l'interface passe par [`NoteBook::plan_reload`], la lecture en fond
    /// ([`SidecarReload::read`]) et [`NoteBook::apply_reload`].
    pub fn reload_sidecars(&mut self, sidecars: &[PathBuf]) -> Vec<PathBuf> {
        let reads = self.plan_reload(sidecars).read();
        self.apply_reload(reads)
    }

    /// Ce qu'il faudra relire pour les sidecars `sidecars` ([`NoteBook::reload_sidecars`]) :
    /// sans accès au disque, pour le fil de l'interface.
    pub fn plan_reload(&self, sidecars: &[PathBuf]) -> SidecarReload {
        let mut by_dir: HashMap<PathBuf, Vec<String>> = HashMap::new();
        for sidecar in sidecars {
            if let Some(stem) = sidecar.file_stem() {
                // Le dossier caché de Greycard (`.greycard/IMG.RAF.gcd`) : ses photos sont
                // au-dessus (#624).
                let dir = dir_of(sidecar);
                let dir = match dir.file_name() {
                    Some(n) if n == crate::gcd::FOLDER => dir_of(&dir),
                    _ => dir,
                };
                by_dir
                    .entry(dir)
                    .or_default()
                    .push(stem.to_string_lossy().to_lowercase());
            }
        }
        let lower = |s: Option<&std::ffi::OsStr>| s.map(|s| s.to_string_lossy().to_lowercase());
        let mut dirs = Vec::new();
        let mut before = HashMap::new();
        for (dir, stems) in by_dir {
            let Some(images) = self.by_dir.get(&dir) else {
                continue;
            };
            let targets: Vec<PathBuf> = images
                .iter()
                .filter(|image| {
                    let (name, stem) = (lower(image.file_name()), lower(image.file_stem()));
                    // Ses sidecars, ou (développements) celui qu'il a lu.
                    let own = self
                        .entries
                        .get(*image)
                        .is_some_and(|e| e.sidecars.iter().any(|s| sidecars.contains(s)));
                    // Un développement (`IMG@gc.RAF`) : d'après le nom de sa photo
                    // (retour du 05/12/2026 : une note posée dans Greycard ne se voyait
                    // sur la vignette du développement qu'en rouvrant le dossier).
                    let photo = crate::developments::get(image).map(|d| d.photo);
                    let (photo_name, photo_stem) = match &photo {
                        Some(p) => (lower(p.file_name()), lower(p.file_stem())),
                        None => (None, None),
                    };
                    own || stems.iter().any(|s| {
                        [&name, &stem, &photo_name, &photo_stem]
                            .into_iter()
                            .any(|n| n.as_ref() == Some(s))
                    })
                })
                .cloned()
                .collect();
            for image in &targets {
                before.insert(image.clone(), self.entries.get(image).cloned());
            }
            if !targets.is_empty() {
                dirs.push((dir, targets));
            }
        }
        SidecarReload { dirs, before }
    }

    /// Applique une relecture faite en fond ([`SidecarReload::read`]) ; renvoie les images
    /// dont les notes (ou l'erreur) ont changé. Une image notée dans `tri` entre-temps est
    /// laissée telle quelle : sa note, plus récente, sera écrite par-dessus.
    pub fn apply_reload(&mut self, reads: SidecarReads) -> Vec<PathBuf> {
        let mut changed = Vec::new();
        for (image, entry, merged) in reads.read {
            // Un autre dossier ouvert entre-temps : pas ses images.
            let known = self
                .by_dir
                .get(&dir_of(&image))
                .is_some_and(|images| images.contains(&image));
            if !known {
                continue;
            }
            let old = self.entries.get(&image);
            let then = reads.before.get(&image).and_then(Option::as_ref);
            let same = |a: Option<&Entry>, b: Option<&Entry>| match (a, b) {
                (Some(a), Some(b)) => a.notes == b.notes && a.error == b.error,
                (None, None) => true,
                _ => false,
            };
            if !same(old, then) {
                continue;
            }
            if let Some(from) = merged {
                self.merged.push((image.clone(), from));
            }
            if old.is_none_or(|e| {
                e.notes != entry.notes || e.error != entry.error || e.conflict != entry.conflict
            }) {
                changed.push(image.clone());
            }
            if let Some(touched) = &mut self.touched {
                touched.insert(image.clone());
            }
            self.entries.insert(image, entry);
        }
        changed.sort();
        changed
    }

    /// Notes de `image` (vides si elle est inconnue ou sans sidecar).
    pub fn notes(&self, image: &Path) -> &Notes {
        if let Some(known) = self.known.get(image) {
            return known;
        }
        self.entries.get(image).map(|e| &e.notes).unwrap_or(&EMPTY)
    }

    /// Notes de photos injoignables, connues d'ailleurs (l'index) : montrées à la place de
    /// leurs notes vides ([`NoteBook::notes`]).
    pub fn set_known(&mut self, known: impl IntoIterator<Item = (PathBuf, Notes)>) {
        self.known.extend(known);
    }

    /// Conflit entre les sources des notes de `image` (issue n° 368), à trancher.
    pub fn conflict(&self, image: &Path) -> Option<&crate::reconcile::Conflict> {
        self.entries.get(image).and_then(|e| e.conflict.as_ref())
    }

    /// Images en conflit, triées.
    pub fn conflicts(&self) -> Vec<&Path> {
        let mut out: Vec<&Path> = self
            .entries
            .iter()
            .filter(|(_, e)| e.conflict.is_some())
            .map(|(p, _)| p.as_path())
            .collect();
        out.sort();
        out
    }

    /// Fusions faites depuis le dernier appel : chaque image et les sources d'où viennent
    /// ses nouvelles notes (pour un message discret).
    pub fn take_merged(&mut self) -> Vec<(PathBuf, Vec<String>)> {
        std::mem::take(&mut self.merged)
    }

    /// Erreur de lecture du sidecar de `image`, s'il est illisible ou mal formé.
    pub fn error(&self, image: &Path) -> Option<&str> {
        self.entries.get(image).and_then(|e| e.error.as_deref())
    }

    /// Sidecar de `image` : celui qui a été lu (le plus récent), ou celui qui sera créé.
    pub fn sidecar(&self, image: &Path) -> Option<PathBuf> {
        self.entries
            .get(image)
            .map(|e| e.primary(image, self.convention))
    }

    /// Tous les sidecars existants de `image` (le plus récent en tête).
    pub fn sidecars(&self, image: &Path) -> &[PathBuf] {
        self.entries
            .get(image)
            .map_or(&[], |e| e.sidecars.as_slice())
    }

    /// Nombre d'images suivies.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Vrai si aucune image n'est suivie.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `image` et les images qui reçoivent les mêmes notes : sa paire
    /// ([`NoteBook::siblings`]) ; pour un développement **principal** (darktable,
    /// RapidRAW), la photo et sa paire ; pour la photo, ses développements principaux,
    /// chacun dans son sidecar (le XMP de darktable, partagé avec la photo ; le `.rrdata`
    /// de RapidRAW). Un développement principal est la photo dans son logiciel : la noter
    /// dans `tri` doit se voir dans darktable **et** dans RapidRAW (issue n° 234, 31/10/2026 ;
    /// le `.rrdata` principal avait ses notes à part, RapidRAW ne voyait pas celles de la
    /// photo). Un clone et une copie virtuelle gardent les leurs.
    pub fn shared(&self, image: &Path) -> Vec<PathBuf> {
        let base = match crate::developments::get(image) {
            Some(d) if d.copy == crate::developments::Copy::Main => d.photo,
            _ => image.to_path_buf(),
        };
        let mut targets = vec![image.to_path_buf()];
        if base != image {
            targets.push(base.clone());
        }
        targets.extend(self.siblings(&base));
        // Développements principaux de la photo (chaque sidecar écrit une fois).
        for development in crate::developments::of(&base) {
            let path = development.path();
            if development.copy == crate::developments::Copy::Main && !targets.contains(&path) {
                targets.push(path);
            }
        }
        targets
    }

    /// [`NoteBook::shared`], les images encore inconnues ajoutées au carnet.
    fn shared_with(&mut self, image: &Path) -> Vec<PathBuf> {
        let targets = self.shared(image);
        for target in &targets {
            if !self.entries.contains_key(target) {
                self.add(target);
            }
        }
        targets
    }

    /// Images du même nom que `image` dans son dossier, à l'extension près, sans tenir compte
    /// de la casse : `IMG.JPG` pour `IMG.RAF` (paire RAW+JPEG d'une carte SD).
    pub fn siblings(&self, image: &Path) -> Vec<PathBuf> {
        let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().to_lowercase());
        let wanted = stem(image);
        self.by_dir
            .get(&dir_of(image))
            .into_iter()
            .flatten()
            .filter(|p| p.as_path() != image && stem(p) == wanted)
            .cloned()
            .collect()
    }

    /// Crée, pour les photos `images` qui ont des notes, les sidecars des formats `formats`
    /// qu'elles n'ont pas encore, avec leurs notes (à la demande : `tri --sidecars`, pour
    /// garder les notes dans un logiciel qu'on n'utilise qu'à l'occasion). Les
    /// développements, les images sans notes et celles qui ont déjà le sidecar sont
    /// passés. `dry_run` : rien n'est écrit, le bilan dit ce qui le serait.
    pub fn generate(
        &mut self,
        images: &[PathBuf],
        formats: &[&'static dyn Format],
        dry_run: bool,
        rewrite: bool,
    ) -> Generated {
        let mut report = Generated::default();
        for image in images {
            if !self.entries.contains_key(image) {
                self.add(image);
            }
            if crate::developments::get(image).is_some() {
                report.skipped += 1;
                continue;
            }
            let Some(entry) = self.entries.get(image) else {
                continue;
            };
            // En conflit : on n'écrit rien tant que ce n'est pas tranché.
            if entry.conflict.is_some() {
                report
                    .errors
                    .push((image.clone(), crate::t!("notes-conflict")));
                continue;
            }
            if entry.notes == Notes::default() {
                report.skipped += 1;
                continue;
            }
            let notes = entry.notes.clone();
            // Par format : le sidecar manquant à créer, ou l'existant à réécrire (`rewrite`,
            // 31/10/2026 : « on a fait une bêtise, on veut régénérer »).
            let mut todo: Vec<(&'static dyn Format, PathBuf, bool)> = Vec::new();
            // Chaque sidecar attendu par la convention (08/11/2026 : réglé sur Adobe, un
            // dossier en sidecars darktable reçoit ses `IMG.xmp` ; « les deux » : les deux).
            for &format in formats {
                for path in format.wanted(image, self.convention) {
                    let found = entry.sidecars.iter().find(|s| {
                        if format.id() == "xmp" {
                            same_path(s, &path)
                        } else {
                            format.owns(s)
                        }
                    });
                    match found {
                        Some(existing) if rewrite => todo.push((format, existing.clone(), true)),
                        Some(_) => {}
                        None => todo.push((format, path, false)),
                    }
                }
            }
            if todo.is_empty() {
                report.unchanged += 1;
                continue;
            }
            for (format, sidecar, existing) in todo {
                let done = if existing {
                    &mut report.rewritten
                } else {
                    &mut report.created
                };
                if dry_run {
                    done.push(sidecar);
                    continue;
                }
                let result = if existing {
                    // Les notes réécrites, le reste conservé (développement, mots-clés…) ;
                    // un fichier illisible est recréé.
                    format
                        .write(&sidecar, &notes)
                        .map(|_| ())
                        .or_else(|_| format.create(&sidecar, &notes))
                } else {
                    format.create(&sidecar, &notes)
                };
                match result {
                    Ok(()) => done.push(sidecar),
                    Err(e) => report.errors.push((image.clone(), e)),
                }
            }
            if !dry_run {
                self.reload_images(std::slice::from_ref(image));
            }
        }
        report
    }

    /// Écrit `notes` pour `image` seule, sans toucher à sa paire (annulation : chaque
    /// image de la paire retrouve ses propres notes d'avant). Relit ensuite le dossier.
    pub fn write_only(&mut self, image: &Path, notes: &Notes) -> Result<(), XmpError> {
        self.write_only_with(image, notes, true)
    }

    /// Remet à zéro les notes de `image` seule (étoiles, couleurs, drapeau) dans ses
    /// sources existantes : ses sidecars (seuls nos champs changent, le reste est réécrit
    /// à l'identique), et l'image si elle reçoit les notes d'office ; aucun sidecar n'est
    /// créé. Refusé sur une image en conflit, comme une note (issue n° 411).
    pub fn clear(&mut self, image: &Path) -> Result<(), XmpError> {
        self.write_only_with(image, &Notes::EMPTY, false)
    }

    /// [`NoteBook::write_only`] ; `create` faux : sans sidecar, rien n'est créé.
    fn write_only_with(
        &mut self,
        image: &Path,
        notes: &Notes,
        create: bool,
    ) -> Result<(), XmpError> {
        if !self.entries.contains_key(image) {
            self.add(image);
        }
        let entry = &self.entries[image];
        if let Some(error) = &entry.error {
            return Err(XmpError::Image {
                image: image.to_path_buf(),
                message: error.clone(),
            });
        }
        // En conflit (changée ailleurs depuis) : annuler écraserait une source.
        if entry.conflict.is_some() {
            return Err(XmpError::Image {
                image: image.to_path_buf(),
                message: crate::t!("notes-conflict"),
            });
        }
        if entry.notes != *notes {
            // Les sidecars existants seulement : rien n'est créé en annulant.
            let targets = if !entry.sidecars.is_empty() {
                entry.sidecars.clone()
            } else if create {
                vec![entry.primary(image, self.convention)]
            } else {
                Vec::new()
            };
            for sidecar in &targets {
                write_sidecar(sidecar, notes).map_err(|message| XmpError::Image {
                    image: image.to_path_buf(),
                    message,
                })?;
            }
            if self.embeds(image) {
                crate::embedded::write(image, notes).map_err(|message| XmpError::Image {
                    image: image.to_path_buf(),
                    message,
                })?;
            }
            remember(image, notes);
        }
        // L'image et sa paire seulement (un sidecar n'est partagé qu'entre elles) : relire
        // tout le dossier coûtait cher sur un disque lent ou un NAS (issue n° 15).
        let targets = self.shared_with(image);
        self.reload_images(&targets);
        Ok(())
    }

    /// Modifie les notes de `image` avec `edit`, puis les écrit dans son sidecar. Les
    /// images de même nom (paire RAW+JPEG, voir [`NoteBook::siblings`]) reçoivent les mêmes
    /// notes : noter le RAF note aussi le JPG, quelle que soit la convention (choix du
    /// 17/10/2026). Renvoie les images dont les notes ont changé, à rafraîchir à l'écran.
    /// Une image inconnue est ajoutée.
    ///
    /// En cas d'erreur (sidecar mal formé, disque en lecture seule…), rien n'est écrit pour
    /// `image` ; pour une image de la paire, les autres sont écrites et l'erreur est
    /// renvoyée. La mémoire est toujours relue du disque : ce qui est affiché reste ce qui
    /// y est.
    pub fn edit(
        &mut self,
        image: &Path,
        edit: impl FnOnce(&mut Notes),
    ) -> Result<Vec<PathBuf>, XmpError> {
        self.edit_with(image, edit, false)
    }

    /// Tranche le conflit de `image` (issue n° 368) : `notes` écrites dans tous ses
    /// sidecars, comme une note posée dans `tri` (la paire suit), et retenues ; les sources
    /// qui n'en sont pas réécrites (l'image elle-même) ne sont plus un désaccord.
    pub fn resolve(&mut self, image: &Path, notes: &Notes) -> Result<Vec<PathBuf>, XmpError> {
        let notes = notes.clone();
        self.edit_with(image, |n| *n = notes, true)
    }

    /// [`NoteBook::edit`] ; `force` : aussi sur une image en conflit ([`NoteBook::resolve`]).
    /// Les trois temps de [`NoteBook::prepare_edit`], faits à la suite.
    fn edit_with(
        &mut self,
        image: &Path,
        edit: impl FnOnce(&mut Notes),
        force: bool,
    ) -> Result<Vec<PathBuf>, XmpError> {
        match self.prepare_edit(image, edit, force)? {
            None => Ok(Vec::new()),
            Some(pending) => self.finish_edit(pending.run(), |_| false),
        }
    }

    /// Prépare la modification des notes de `image` par `edit`, sans toucher au disque
    /// (19/11/2026 : sur un montage lent, noter figeait l'interface le temps d'une dizaine
    /// d'accès) : les nouvelles notes sont aussitôt en mémoire (affichées tout de suite),
    /// et l'écriture à faire est renvoyée, à lancer dans un autre fil
    /// ([`PendingEdit::run`]), puis à rendre à [`NoteBook::finish_edit`], qui reprend ce
    /// qui est vraiment sur le disque. `None` : rien à écrire. Mêmes règles que
    /// [`NoteBook::edit`] (paire, conflits, erreurs).
    pub fn prepare_edit(
        &mut self,
        image: &Path,
        edit: impl FnOnce(&mut Notes),
        force: bool,
    ) -> Result<Option<PendingEdit>, XmpError> {
        if !self.entries.contains_key(image) {
            self.add(image);
        }
        let entry = &self.entries[image];
        if let Some(error) = &entry.error {
            return Err(XmpError::Image {
                image: image.to_path_buf(),
                message: error.clone(),
            });
        }
        // Sources en désaccord : noter maintenant écraserait l'une d'elles sans le savoir.
        if entry.conflict.is_some() && !force {
            return Err(XmpError::Image {
                image: image.to_path_buf(),
                message: crate::t!("notes-conflict"),
            });
        }
        let mut notes = entry.notes.clone();
        edit(&mut notes);
        let targets = self.shared_with(image);
        let mut failure = None;
        let mut remembered: Vec<PathBuf> = Vec::new();
        let mut planned: Vec<Planned> = Vec::new();
        for target in &targets {
            let entry = &self.entries[target];
            if entry.conflict.is_some() && !force {
                failure.get_or_insert(XmpError::Image {
                    image: target.clone(),
                    message: crate::t!("notes-conflict"),
                });
                continue;
            }
            // Trancher (`force`) écrit toujours : des sidecars peuvent être en retard sur
            // des notes fusionnées.
            if !force && entry.notes == notes && !entry.sidecars.is_empty() {
                continue;
            }
            remembered.push(target.clone());
            if let Some(error) = &entry.error {
                failure.get_or_insert(XmpError::Image {
                    image: target.clone(),
                    message: error.clone(),
                });
                continue;
            }
            // Tous ses sidecars existants (un sidecar partagé, convention Adobe ou
            // `.rrdata` du développement principal : écrit une fois), puis ceux à créer.
            let mut all: Vec<(&'static dyn Format, PathBuf, bool)> = entry
                .sidecars
                .iter()
                .map(|s| (sidecars::of(s), s.clone(), false))
                .collect();
            all.extend(
                self.missing(target)
                    .into_iter()
                    .map(|(f, path)| (f, path, true)),
            );
            for (format, sidecar, create) in all {
                if planned.iter().any(|p| p.sidecar == sidecar) {
                    continue;
                }
                planned.push(Planned {
                    image: target.clone(),
                    format,
                    sidecar,
                    create,
                });
            }
        }
        if planned.is_empty() && failure.is_none() {
            return Ok(None);
        }
        // Aussi dans l'image, là où `tri` écrit de lui-même (`[xmp] embed`, réglage du
        // dossier) : décidé à l'écriture, le réglage du dossier lu là s'il n'est pas
        // encore connu (un accès disque).
        let embed = EmbedRule {
            images: remembered
                .iter()
                .filter(|t| crate::embedded::supports(t) && crate::developments::get(t).is_none())
                .cloned()
                .collect(),
            auto: self.auto,
            outside: self.outside.clone(),
            known: self.folder_embed.borrow().clone(),
        };
        let before: Vec<(PathBuf, Notes)> = targets
            .iter()
            .map(|p| (p.clone(), self.notes(p).clone()))
            .collect();
        // Affichées tout de suite : ce que l'écriture rendra fera foi.
        for target in &remembered {
            if let Some(entry) = self.entries.get_mut(target)
                && entry.error.is_none()
            {
                entry.notes = notes.clone();
            }
        }
        Ok(Some(PendingEdit {
            notes,
            targets,
            remembered,
            planned,
            embed,
            failure,
            before,
        }))
    }

    /// Reprend une écriture faite ([`PendingEdit::run`]) : les notes relues du disque
    /// remplacent celles affichées, sauf pour les images que `newer` dit attendre une
    /// écriture plus récente (leurs notes en mémoire sont plus fraîches). Renvoie les
    /// images dont les notes ont changé, ou la première erreur.
    pub fn finish_edit(
        &mut self,
        done: EditDone,
        newer: impl Fn(&Path) -> bool,
    ) -> Result<Vec<PathBuf>, XmpError> {
        for (dir, value) in done.learned {
            self.folder_embed.borrow_mut().insert(dir, value);
        }
        for (image, entry, merged) in done.entries {
            if newer(&image) {
                continue;
            }
            if let Some(from) = merged {
                self.merged.push((image.clone(), from));
            }
            if let Some(touched) = &mut self.touched {
                touched.insert(image.clone());
            }
            self.entries.insert(image, entry);
        }
        if let Some(e) = done.failure {
            return Err(e);
        }
        Ok(done
            .before
            .into_iter()
            .filter(|(p, old)| self.notes(p) != old)
            .map(|(p, _)| p)
            .collect())
    }
}

/// Un sidecar à écrire (ou à créer) pour une image ([`PendingEdit`]).
struct Planned {
    image: PathBuf,
    format: &'static dyn Format,
    sidecar: PathBuf,
    create: bool,
}

/// Écriture de notes préparée par [`NoteBook::prepare_edit`], à faire dans un autre fil
/// ([`PendingEdit::run`]) : tout ce qui touche le disque.
pub struct PendingEdit {
    notes: Notes,
    targets: Vec<PathBuf>,
    remembered: Vec<PathBuf>,
    planned: Vec<Planned>,
    embed: EmbedRule,
    failure: Option<XmpError>,
    before: Vec<(PathBuf, Notes)>,
}

/// Images dont les notes vont aussi dans le fichier ([`NoteBook::writes_automatically`]),
/// décidé à l'écriture : les réglages, et ceux des dossiers déjà lus.
struct EmbedRule {
    images: Vec<PathBuf>,
    auto: crate::embedded::Auto,
    outside: Vec<PathBuf>,
    known: HashMap<PathBuf, Option<bool>>,
}

impl EmbedRule {
    /// Les images à écrire, et les réglages de dossier lus pour cela (à retenir).
    fn decide(self) -> (Vec<PathBuf>, Vec<(PathBuf, Option<bool>)>) {
        use crate::embedded::Auto;
        let EmbedRule {
            images,
            auto,
            outside,
            mut known,
        } = self;
        let mut learned = Vec::new();
        let mut chosen = Vec::new();
        for image in images {
            let dir = dir_of(&image);
            let folder = match known.get(&dir) {
                Some(&value) => value,
                None => {
                    let value = crate::reconcile::Memory::open(&dir).embed();
                    known.insert(dir.clone(), value);
                    learned.push((dir, value));
                    value
                }
            };
            let on = match folder {
                Some(on) => on,
                None => match auto {
                    Auto::Never => false,
                    Auto::Everywhere => true,
                    Auto::Internal => !outside.iter().any(|r| image.starts_with(r)),
                },
            };
            if on {
                chosen.push(image);
            }
        }
        (chosen, learned)
    }
}

/// Écriture faite ([`PendingEdit::run`]), à rendre à [`NoteBook::finish_edit`].
pub struct EditDone {
    entries: Vec<(PathBuf, Entry, Option<Vec<String>>)>,
    failure: Option<XmpError>,
    before: Vec<(PathBuf, Notes)>,
    /// Réglages de dossier lus pour l'écriture dans l'image ([`EmbedRule`]).
    learned: Vec<(PathBuf, Option<bool>)>,
}

impl EditDone {
    /// Les images écrites (l'image notée et sa paire).
    pub fn images(&self) -> impl Iterator<Item = &Path> {
        self.before.iter().map(|(p, _)| p.as_path())
    }
}

impl PendingEdit {
    /// Les images concernées (l'image notée et sa paire).
    pub fn images(&self) -> &[PathBuf] {
        &self.targets
    }

    /// Écrit les sidecars, l'image au besoin et ce que `tri` retient des sources, puis
    /// relit les notes des images concernées : ce qui est vraiment sur le disque.
    pub fn run(self) -> EditDone {
        let PendingEdit {
            notes,
            targets,
            remembered,
            planned,
            embed,
            mut failure,
            before,
        } = self;
        let mut written = false;
        // Images dont une écriture a échoué : rien n'en est retenu (sinon la note pas
        // écrite passait pour celle de `tri`, et l'emportait sur le disque à la relecture).
        let mut failed: Vec<PathBuf> = Vec::new();
        for p in planned {
            let result = if p.create {
                p.format.create(&p.sidecar, &notes)
            } else {
                p.format.write(&p.sidecar, &notes).map(|_| ())
            };
            match result {
                Ok(()) => written = true,
                Err(message) => {
                    failed.push(p.image.clone());
                    failure.get_or_insert(XmpError::Image {
                        image: p.image,
                        message,
                    });
                }
            }
        }
        if !written && failure.is_none() {
            return EditDone {
                entries: Vec::new(),
                failure,
                before,
                learned: Vec::new(),
            };
        }
        let (embed, learned) = embed.decide();
        for target in &embed {
            if let Err(message) = crate::embedded::write(target, &notes) {
                failed.push(target.clone());
                failure.get_or_insert(XmpError::Image {
                    image: target.clone(),
                    message,
                });
            }
        }
        // Ce que `tri` vient d'écrire fait foi (une source restée en retard n'est pas un
        // changement, ni, sans mémoire, un désaccord).
        for target in remembered.iter().filter(|t| !failed.contains(t)) {
            remember(target, &notes);
        }
        // Des sidecars ont pu être créés, et les images de la paire les partager : on les
        // relit, elles seules (tout le dossier coûtait cher sur un disque lent ou un NAS,
        // issue n° 15 ; un sidecar n'est partagé qu'entre images de même nom).
        let mut by_dir: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
        for image in &targets {
            by_dir.entry(dir_of(image)).or_default().push(image.clone());
        }
        let entries = by_dir
            .into_iter()
            .flat_map(|(dir, images)| read_entries(&dir, &images, None, None))
            .collect();
        EditDone {
            entries,
            failure,
            before,
            learned,
        }
    }
}

/// Bilan de [`NoteBook::generate`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Generated {
    /// Sidecars créés (ou à créer, en simulation).
    pub created: Vec<PathBuf>,
    /// Sidecars existants réécrits (ou à réécrire), mode `rewrite`.
    pub rewritten: Vec<PathBuf>,
    /// Photos qui avaient déjà tous les sidecars demandés.
    pub unchanged: usize,
    /// Développements et photos sans notes : rien à créer.
    pub skipped: usize,
    /// Photos dont un sidecar n'a pas pu être créé.
    pub errors: Vec<(PathBuf, String)>,
}

/// Règle sur les étoiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StarsRule {
    /// Au moins n étoiles.
    AtLeast(u8),
    /// Exactement n étoiles (0 : non notées).
    Exactly(u8),
    /// Au plus n étoiles.
    AtMost(u8),
}

/// Comparaison d'un filtre d'étoiles (#165 : pas seulement « au moins »).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StarsOp {
    /// Au moins.
    #[default]
    AtLeast,
    /// Exactement.
    Exactly,
    /// Au plus.
    AtMost,
}

impl StarsOp {
    /// La règle « `self` n étoiles ».
    pub fn rule(self, n: u8) -> StarsRule {
        match self {
            StarsOp::AtLeast => StarsRule::AtLeast(n),
            StarsOp::Exactly => StarsRule::Exactly(n),
            StarsOp::AtMost => StarsRule::AtMost(n),
        }
    }

    /// Comparaison suivante : au moins → exactement → au plus → au moins.
    pub fn next(self) -> StarsOp {
        match self {
            StarsOp::AtLeast => StarsOp::Exactly,
            StarsOp::Exactly => StarsOp::AtMost,
            StarsOp::AtMost => StarsOp::AtLeast,
        }
    }

    /// Symbole (« ≥ », « = », « ≤ »).
    pub fn symbol(self) -> &'static str {
        match self {
            StarsOp::AtLeast => "≥",
            StarsOp::Exactly => "=",
            StarsOp::AtMost => "≤",
        }
    }
}

impl StarsRule {
    /// Comparaison et nombre d'étoiles de la règle.
    pub fn parts(self) -> (StarsOp, u8) {
        match self {
            StarsRule::AtLeast(n) => (StarsOp::AtLeast, n),
            StarsRule::Exactly(n) => (StarsOp::Exactly, n),
            StarsRule::AtMost(n) => (StarsOp::AtMost, n),
        }
    }

    /// Vrai si `stars` vérifie la règle.
    pub fn accepts(self, stars: u8) -> bool {
        match self {
            StarsRule::AtLeast(n) => stars >= n,
            StarsRule::Exactly(n) => stars == n,
            StarsRule::AtMost(n) => stars <= n,
        }
    }
}

/// Règle sur les couleurs : une photo passe si elle porte l'une des couleurs `any_of` (ou
/// **toutes**, avec `all`), ou si elle n'en porte aucune et que `none` est vrai.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ColorRule {
    /// Couleurs acceptées.
    pub any_of: Vec<Color>,
    /// Accepter les photos sans couleur.
    pub none: bool,
    /// Exiger toutes les couleurs de `any_of` (et), plutôt que l'une d'elles (ou). N'a de
    /// sens qu'avec plusieurs couleurs par photo (`[xmp] multiple_colors` ; retour du
    /// 12/11/2026). Absent des vues retenues avant : « ou ».
    #[serde(default)]
    pub all: bool,
}

impl ColorRule {
    /// Vrai si des couleurs `colors` vérifient la règle.
    pub fn accepts(&self, colors: &[Color]) -> bool {
        if colors.is_empty() {
            self.none
        } else if self.all {
            !self.any_of.is_empty() && self.any_of.iter().all(|c| colors.contains(c))
        } else {
            colors.iter().any(|c| self.any_of.contains(c))
        }
    }
}

/// Critères de filtrage sur les notes ; `None` : critère ignoré. Les critères se
/// combinent (et).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NotesRule {
    /// Étoiles.
    pub stars: Option<StarsRule>,
    /// Drapeaux acceptés (ex. `[None, Accepted]` : masquer les rejetées).
    pub flags: Option<Vec<Flag>>,
    /// Couleurs.
    pub colors: Option<ColorRule>,
}

impl NotesRule {
    /// Vrai si aucun critère n'est actif.
    pub fn is_empty(&self) -> bool {
        *self == NotesRule::default()
    }

    /// Vrai si `notes` vérifie tous les critères.
    pub fn accepts(&self, notes: &Notes) -> bool {
        self.stars.is_none_or(|r| r.accepts(notes.stars))
            && self.flags.as_ref().is_none_or(|f| f.contains(&notes.flag))
            && self
                .colors
                .as_ref()
                .is_none_or(|c| c.accepts(&notes.colors))
    }

    /// Le filtre correspondant, qui lit les notes dans `book`.
    pub fn filter<'a>(&'a self, book: &'a NoteBook) -> NotesFilter<'a> {
        NotesFilter { rule: self, book }
    }
}

/// Filtre sur les notes : un [`NotesRule`] appliqué avec les notes d'un [`NoteBook`].
/// Implémente le même trait [`Filter`] que les autres filtres.
#[derive(Clone, Copy, Debug)]
pub struct NotesFilter<'a> {
    rule: &'a NotesRule,
    book: &'a NoteBook,
}

impl Filter for NotesFilter<'_> {
    fn apply(&self, groups: Groups) -> Groups {
        if self.rule.is_empty() {
            return groups;
        }
        retain(groups, |f| self.rule.accepts(self.book.notes(&f.path)))
    }
}

/// Filtre « en conflit » (issue n° 368) : les images dont les sources de notes se
/// contredisent, à trancher.
pub struct ConflictFilter<'a> {
    /// Les notes du dossier.
    pub book: &'a NoteBook,
}

impl Filter for ConflictFilter<'_> {
    fn apply(&self, groups: Groups) -> Groups {
        retain(groups, |f| self.book.conflict(&f.path).is_some())
    }
}

/// Ce qu'on compare pour garder les mieux notées ([`TopPerFolder`]) : les étoiles, ou la
/// couleur la plus haute dans l'ordre des couleurs (`[sort] color_order`).
#[derive(Clone, Copy, Debug)]
pub enum TopBy<'a> {
    /// Les étoiles (0 : pas notée).
    Stars,
    /// La couleur, par son rang dans cet ordre.
    Color(&'a [Color]),
}

/// Les mieux notées **de chaque dossier** (idée de l'utilisateur, 28/11/2026) : dans
/// chaque dossier (celui de la photo, quel que soit le dossier ouvert : « Toutes les
/// photos », dossiers choisis, sous-dossiers), les photos à la plus haute note de ce
/// dossier, qui peut différer d'un dossier à l'autre. Un dossier sans aucune note
/// disparaît (il n'a pas de « mieux notée »). À appliquer après les autres filtres : la
/// plus haute note est celle des photos qu'ils laissent.
pub struct TopPerFolder<'a> {
    /// Les notes des photos.
    pub notes: &'a NoteBook,
    /// Étoiles ou couleur.
    pub by: TopBy<'a>,
}

impl TopPerFolder<'_> {
    fn rank(&self, path: &Path) -> Option<usize> {
        let notes = self.notes.notes(path);
        match self.by {
            TopBy::Stars => (notes.stars > 0).then_some(notes.stars as usize),
            TopBy::Color(order) => notes.color_rank(order),
        }
    }
}

impl Filter for TopPerFolder<'_> {
    fn apply(&self, groups: Groups) -> Groups {
        let dir = |f: &MediaFile| f.path.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut best: HashMap<PathBuf, usize> = HashMap::new();
        for f in groups.iter().flatten() {
            if let Some(rank) = self.rank(&f.path) {
                let top = best.entry(dir(f)).or_insert(rank);
                *top = (*top).max(rank);
            }
        }
        retain(groups, |f| {
            self.rank(&f.path)
                .is_some_and(|rank| best.get(&dir(f)) == Some(&rank))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_rated_of_each_folder_are_kept() {
        // Idée de l'utilisateur (28/11/2026) : dans chaque dossier, ses mieux notées, pas
        // forcément avec la même note ; un dossier sans étoile disparaît.
        use crate::media::MediaKind;
        let dir = tempfile::tempdir().unwrap();
        let (a, b, c) = (
            dir.path().join("a"),
            dir.path().join("b"),
            dir.path().join("c"),
        );
        let mut files = Vec::new();
        for (d, names) in [
            (&a, ["a1", "a2", "a3"]),
            (&b, ["b1", "b2", "b3"]),
            (&c, ["c1", "c2", "c3"]),
        ] {
            std::fs::create_dir_all(d).unwrap();
            for n in names {
                let path = d.join(format!("{n}.jpg"));
                std::fs::write(&path, b"x").unwrap();
                files.push(MediaFile {
                    path,
                    kind: MediaKind::Flat,
                });
            }
        }
        let done = AtomicUsize::new(0);
        let mut book = NoteBook::load_counting(&files, Convention::Darktable, &done);
        let set = |book: &mut NoteBook, p: &Path, stars: u8, color: Option<Color>| {
            book.edit(p, |n| {
                n.stars = stars;
                n.colors = color.into_iter().collect();
            })
            .unwrap();
        };
        // a : 5 et 3 ; b : deux 3 ; c : rien.
        set(&mut book, &a.join("a1.jpg"), 5, Some(Color::Red));
        set(&mut book, &a.join("a2.jpg"), 3, Some(Color::Green));
        set(&mut book, &b.join("b1.jpg"), 3, None);
        set(&mut book, &b.join("b2.jpg"), 3, Some(Color::Yellow));
        let groups: Groups = files.iter().map(|f| vec![f.clone()]).collect();
        let names = |g: Groups| -> Vec<String> {
            g.into_iter()
                .flatten()
                .map(|f| f.path.file_stem().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        let stars = TopPerFolder {
            notes: &book,
            by: TopBy::Stars,
        };
        assert_eq!(names(stars.apply(groups.clone())), ["a1", "b1", "b2"]);
        // Couleurs (rouge, jaune, vert… : vert le plus haut dans a, jaune seul dans b).
        let order = [
            Color::Red,
            Color::Yellow,
            Color::Green,
            Color::Blue,
            Color::Purple,
        ];
        let colors = TopPerFolder {
            notes: &book,
            by: TopBy::Color(&order),
        };
        assert_eq!(names(colors.apply(groups)), ["a2", "b2"]);
    }
    use crate::xmp;

    #[test]
    fn a_stopped_notes_reading_reads_nothing_more() {
        // Dossier quitté pendant la lecture de ses notes : on s'arrête là.
        let dir = tempfile::tempdir().unwrap();
        let files: Vec<MediaFile> = (0..3)
            .map(|i| {
                let path = dir.path().join(format!("{i}.RAF"));
                std::fs::write(&path, b"raw").unwrap();
                MediaFile {
                    path,
                    kind: crate::media::MediaKind::Raw,
                }
            })
            .collect();
        let done = AtomicUsize::new(0);
        let stop = AtomicBool::new(true);
        NoteBook::load_until(&files, Convention::Darktable, &done, &stop);
        assert_eq!(done.load(Ordering::Relaxed), 0, "aucun sidecar lu");
        stop.store(false, Ordering::Relaxed);
        NoteBook::load_until(&files, Convention::Darktable, &done, &stop);
        assert_eq!(done.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn ratings_set_in_greycard_are_read_from_its_gcd_and_written_there() {
        // #624 : Greycard n'écrit de XMP que sur option ; ses notes sont dans le `meta` de
        // son `.gcd`, lu comme une source, et écrit par tri aussi (Greycard ne relit pas un
        // XMP dont il a déjà l'empreinte).
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.RAF");
        std::fs::write(&a, b"raw").unwrap();
        let hidden = dir.path().join(crate::gcd::FOLDER);
        std::fs::create_dir(&hidden).unwrap();
        let gcd = hidden.join("A.RAF.gcd");
        let rated = |stars: u8, flag: &str| {
            format!(
                r#"{{"meta": {{"rating": {stars}, "flag": "{flag}", "label": "green"}}, "saved": 1}}"#
            )
        };
        std::fs::write(&gcd, rated(4, "pick")).unwrap();
        let files = [MediaFile {
            path: a.clone(),
            kind: crate::media::MediaKind::Raw,
        }];
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        let notes = book.notes(&a).clone();
        assert_eq!(
            (notes.stars, notes.flag, notes.colors.clone()),
            (4, Flag::Accepted, vec![crate::xmp::Color::Green]),
            "lu dans le .gcd"
        );
        assert!(book.conflict(&a).is_none());
        // Noté dans tri : le XMP **et** le `.gcd` (Greycard ne relit pas un XMP dont il a
        // l'empreinte, retour du 05/12/2026) ; relu sans faux désaccord.
        book.edit(&a, |n| n.stars = 2).unwrap();
        assert_eq!(xmp::read(&a).unwrap().stars, 2);
        assert_eq!(
            crate::gcd::read(&gcd).unwrap().stars,
            2,
            "écrit dans le .gcd"
        );
        let mut again = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(again.notes(&a).stars, 2);
        assert!(again.conflict(&a).is_none(), "relu d'accord");
        // Puis noté dans Greycard : relu.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&gcd, rated(5, "pick")).unwrap();
        // Signalé par la surveillance du dossier : la photo relue.
        assert_eq!(
            again.reload_sidecars(std::slice::from_ref(&gcd)),
            std::slice::from_ref(&a)
        );
        assert_eq!(again.notes(&a).stars, 5, "la note posée dans Greycard");
    }

    #[test]
    fn the_sidecar_of_an_inactive_software_no_longer_counts() {
        // Retour du 12/12/2026 : Greycard désinstallé, son `.gcd` (1 étoile) entrait encore
        // en désaccord avec le XMP (4 étoiles). Sans lui : le XMP seul, ni lu ni écrit.
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.RAF");
        std::fs::write(&a, b"raw").unwrap();
        let mut four = Notes::default();
        four.set_stars(4);
        xmp::write(&a, &four, Convention::Darktable).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let gcd = dir.path().join("A.RAF.gcd");
        std::fs::write(&gcd, r#"{"meta": {"rating": 1}, "saved": 1}"#).unwrap();
        let index = SidecarIndex::new(dir.path());
        let read = |inactive: &[crate::develop::Engine]| {
            let mut memory = crate::reconcile::Memory::open(dir.path());
            let mut cache = ReadCache::open_in(None, dir.path());
            read_notes_with(&a, &index, &mut memory, &mut cache, inactive).0
        };
        let with = read(&[]);
        assert!(
            with.sidecars.contains(&gcd),
            "Greycard là : son .gcd compte"
        );
        let without = read(&[crate::develop::Engine::Greycard]);
        assert!(!without.sidecars.contains(&gcd), "Greycard parti : plus lu");
        assert!(without.conflict.is_none());
        assert_eq!(without.notes.stars, 4);
        assert_eq!(
            sidecars::note_formats(&[crate::develop::Engine::Greycard])
                .map(|f| f.id())
                .collect::<Vec<_>>(),
            ["xmp", "rrdata", "pp3", "arp"]
        );
    }

    #[test]
    fn a_greycard_development_shows_the_rating_set_in_greycard() {
        // Retour du 05/12/2026 : photo à 5 (le `.gcd`), son développement Greycard à 4 (le
        // XMP de darktable). Cas réel : XMP darktable, `.gcd` développé et noté.
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join("DSCF7115.RAF");
        std::fs::write(&raw, b"raw").unwrap();
        let four = Notes {
            stars: 4,
            ..Notes::default()
        };
        xmp::write(&raw, &four, Convention::Darktable).unwrap();
        let gcd = dir.path().join("DSCF7115.RAF.gcd");
        let rated = |stars: u8| {
            format!(
                r#"{{"current": {{"bw": {{"enabled": true}}, "process": 4, "version": 10}}, "meta": {{"rating": {stars}, "flag": "none", "label": "none", "keywords": [], "title": "", "caption": ""}}, "saved": 10}}"#
            )
        };
        std::fs::write(&gcd, rated(4)).unwrap();
        // Comme le dossier de l'utilisateur : le JPEG de la paire, son XMP, les `.rrdata` de
        // RapidRAW, et le XMP de la photo développé dans darktable.
        let jpg = dir.path().join("DSCF7115.JPG");
        std::fs::write(&jpg, b"jpeg").unwrap();
        xmp::write(&jpg, &four, Convention::Darktable).unwrap();
        for name in ["DSCF7115.RAF.rrdata", "DSCF7115.JPG.rrdata"] {
            std::fs::write(
                dir.path().join(name),
                r#"{"version": 1, "rating": 0, "adjustments": null}"#,
            )
            .unwrap();
        }
        let xmp_path = dir.path().join("DSCF7115.RAF.xmp");
        let text = std::fs::read_to_string(&xmp_path).unwrap().replace(
            "xmp:Rating=",
            r#"xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="32" xmp:Rating="#,
        );
        std::fs::write(&xmp_path, text).unwrap();
        let files = crate::media::scan(dir.path(), 1).unwrap();
        let dev = files
            .iter()
            .find(|f| f.path.to_string_lossy().contains("@gc"))
            .expect("développement Greycard")
            .path
            .clone();
        let book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!((book.notes(&raw).stars, book.notes(&dev).stars), (4, 4));
        // Noté 5 dans Greycard.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&gcd, rated(5)).unwrap();
        let book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(book.notes(&raw).stars, 5, "la photo");
        assert_eq!(book.notes(&dev).stars, 5, "son développement Greycard");
    }

    #[test]
    fn greycard_reconfirming_its_rating_after_reading_tri_s_wins() {
        // Retour du 05/12/2026, la séquence réelle : 5 dans Greycard, puis 4 dans tri (le
        // `.gcd` reste à 5, en retard), puis 5 remis dans Greycard après avoir relu le XMP :
        // même valeur, `meta_at` inchangé, mais l'empreinte du XMP actuel.
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join("DSCF7115.RAF");
        std::fs::write(&raw, b"raw").unwrap();
        let gcd = dir.path().join("DSCF7115.RAF.gcd");
        let rated = |stars: u8, fingerprint: &str| {
            format!(
                r#"{{"current": {{"bw": {{"enabled": true}}, "version": 10}}, "meta": {{"rating": {stars}, "flag": "none", "label": "none"}}, {fingerprint} "saved": 10}}"#
            )
        };
        std::fs::write(&gcd, rated(5, "")).unwrap();
        let files = crate::media::scan(dir.path(), 1).unwrap();
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(book.notes(&raw).stars, 5, "noté dans Greycard");
        book.edit(&raw, |n| n.stars = 4).unwrap();
        let xmp_path = dir.path().join("DSCF7115.RAF.xmp");
        // tri écrit aussi le `.gcd` ; un `.gcd` resté en retard (écrit avant par un tri
        // plus ancien, ou en lecture seule) : remis à 5 tel quel, sans l'empreinte, il ne
        // l'emporte pas.
        assert_eq!(crate::gcd::read(&gcd).unwrap().stars, 4);
        std::thread::sleep(std::time::Duration::from_millis(20));
        let book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(book.notes(&raw).stars, 4);
        // Puis après l'avoir relu : l'empreinte du XMP actuel, sa décision.
        let bytes = std::fs::read(&xmp_path).unwrap();
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in &bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        let fingerprint = format!(
            r#""xmp": {{"file": "DSCF7115.RAF.xmp", "len": {}, "hash": "{hash:016x}"}},"#,
            bytes.len()
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&gcd, rated(5, &fingerprint)).unwrap();
        let book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(
            book.notes(&raw).stars,
            5,
            "remis dans Greycard en connaissance de cause"
        );
        assert!(book.conflict(&raw).is_none());
    }

    #[test]
    fn a_sidecar_reread_in_the_background_never_undoes_a_newer_rating() {
        // Relecture des XMP modifiés ailleurs, hors du fil de l'interface : préparée, lue en
        // fond, appliquée. Une image notée dans `tri` pendant la lecture garde sa note.
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("A.RAF"), dir.path().join("B.RAF"));
        for p in [&a, &b] {
            std::fs::write(p, b"raw").unwrap();
        }
        let files: Vec<MediaFile> = [&a, &b]
            .iter()
            .map(|p| MediaFile {
                path: p.to_path_buf(),
                kind: crate::media::MediaKind::Raw,
            })
            .collect();
        let done = AtomicUsize::new(0);
        let mut book = NoteBook::load_counting(&files, Convention::Darktable, &done);
        // darktable note les deux.
        let four = Notes {
            stars: 4,
            ..Notes::default()
        };
        let sidecars: Vec<PathBuf> = [&a, &b]
            .iter()
            .map(|p| xmp::write(p, &four, Convention::Darktable).unwrap())
            .collect();
        let plan = book.plan_reload(&sidecars);
        assert!(!plan.is_empty());
        // Pendant la lecture, A est notée dans tri.
        let reads = plan.read();
        book.edit(&a, |n| n.stars = 1).unwrap();
        let changed = book.apply_reload(reads);
        assert_eq!(changed, std::slice::from_ref(&b));
        assert_eq!(book.notes(&a).stars, 1, "la note de tri, plus récente");
        assert_eq!(book.notes(&b).stars, 4, "relue");
        // Un autre dossier ouvert pendant la lecture : rien de l'ancien n'y entre.
        let other = tempfile::tempdir().unwrap();
        let c = other.path().join("C.RAF");
        std::fs::write(&c, b"raw").unwrap();
        let reads = book.plan_reload(&sidecars).read();
        let mut fresh = NoteBook::load_counting(
            &[MediaFile {
                path: c.clone(),
                kind: crate::media::MediaKind::Raw,
            }],
            Convention::Darktable,
            &done,
        );
        assert!(fresh.apply_reload(reads).is_empty());
        assert_eq!(fresh.notes(&b).stars, 0);
    }

    #[test]
    fn notes_read_in_the_background_keep_those_set_meanwhile() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("A.RAF"), dir.path().join("B.RAF"));
        for p in [&a, &b] {
            std::fs::write(p, b"raw").unwrap();
        }
        let three = Notes {
            stars: 3,
            ..Notes::default()
        };
        xmp::write(&a, &three, Convention::Darktable).unwrap();
        xmp::write(&b, &three, Convention::Darktable).unwrap();
        let images = [a.as_path(), b.as_path()];
        // En attente : notes vides, sans rien lire.
        let mut book = NoteBook::pending(images, Convention::Darktable);
        assert!(book.is_pending());
        assert_eq!(book.notes(&a).stars, 0);
        // Lecture « en fond » faite maintenant ; puis A notée avant qu'elle soit reprise.
        let done = AtomicUsize::new(0);
        let files: Vec<MediaFile> = images
            .iter()
            .map(|p| MediaFile {
                path: p.to_path_buf(),
                kind: crate::media::MediaKind::Raw,
            })
            .collect();
        let loaded = NoteBook::load_counting(&files, Convention::Darktable, &done);
        assert_eq!(done.load(Ordering::Relaxed), 2);
        book.edit(&a, |n| n.stars = 5).unwrap();
        book.adopt(loaded);
        assert!(!book.is_pending());
        assert_eq!(book.notes(&a).stars, 5, "notée entre-temps : gardée");
        assert_eq!(book.notes(&b).stars, 3, "lue en fond");
        // Issue n° 29 : noter A ne relit pas B (changée ailleurs, sans signal ici).
        xmp::write(&b, &Notes::default(), Convention::Darktable).unwrap();
        book.edit(&a, |n| n.stars = 1).unwrap();
        assert_eq!(book.notes(&b).stars, 3, "B pas relue");
    }

    #[test]
    fn a_prepared_edit_shows_at_once_and_writes_later() {
        // 19/11/2026 : noter sans attendre le disque (montage lent).
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.RAF");
        std::fs::write(&a, b"raw").unwrap();
        let files = [MediaFile {
            path: a.clone(),
            kind: crate::media::MediaKind::Raw,
        }];
        let done = AtomicUsize::new(0);
        let mut book = NoteBook::load_counting(&files, Convention::Darktable, &done);
        let first = book
            .prepare_edit(&a, |n| n.stars = 3, false)
            .unwrap()
            .unwrap();
        assert_eq!(book.notes(&a).stars, 3, "affichée tout de suite");
        assert!(
            !xmp::sidecar_path(&a, Convention::Darktable).exists(),
            "rien d'écrit"
        );
        assert_eq!(first.images(), std::slice::from_ref(&a));
        // Une deuxième note avant la fin de la première : elle part de la première.
        let second = book
            .prepare_edit(&a, |n| n.flag = Flag::Accepted, false)
            .unwrap()
            .unwrap();
        let first = first.run();
        // La première finie, la deuxième attendue : la mémoire, plus fraîche, reste.
        book.finish_edit(first, |p| p == a).unwrap();
        assert_eq!(book.notes(&a).flag, Flag::Accepted);
        let changed = book.finish_edit(second.run(), |_| false).unwrap();
        assert_eq!(changed, vec![a.clone()], "changée depuis avant la note");
        let read = xmp::read(&a).unwrap();
        assert_eq!(
            (read.stars, read.flag),
            (3, Flag::Accepted),
            "les deux sur le disque"
        );
        assert_eq!(book.notes(&a).stars, 3);
    }

    fn notes(stars: u8, flag: Flag, colors: &[Color]) -> Notes {
        Notes {
            stars,
            flag,
            colors: colors.to_vec(),
        }
    }

    #[test]
    fn stars_rules() {
        assert!(StarsRule::AtLeast(3).accepts(3));
        assert!(!StarsRule::AtLeast(3).accepts(2));
        assert!(StarsRule::Exactly(0).accepts(0));
        assert!(!StarsRule::Exactly(0).accepts(1));
        assert!(StarsRule::AtMost(1).accepts(0));
        assert!(!StarsRule::AtMost(1).accepts(2));
    }

    #[test]
    fn a_stars_operator_cycles_and_builds_its_rule() {
        let mut op = StarsOp::default();
        assert_eq!(op.rule(3), StarsRule::AtLeast(3));
        op = op.next();
        assert_eq!((op.rule(3), op.symbol()), (StarsRule::Exactly(3), "="));
        op = op.next();
        assert_eq!(op.rule(3).parts(), (StarsOp::AtMost, 3));
        assert_eq!(op.next(), StarsOp::AtLeast);
    }

    #[test]
    fn color_rule_any_of_or_none() {
        let rule = ColorRule {
            any_of: vec![Color::Red, Color::Green],
            none: false,
            all: false,
        };
        assert!(rule.accepts(&[Color::Green, Color::Blue]));
        assert!(!rule.accepts(&[Color::Blue]));
        assert!(!rule.accepts(&[]));
        let uncolored = ColorRule {
            any_of: vec![],
            none: true,
            all: false,
        };
        assert!(uncolored.accepts(&[]));
        assert!(!uncolored.accepts(&[Color::Red]));
        // Toutes (et), avec plusieurs couleurs par photo (retour du 12/11/2026).
        let both = ColorRule { all: true, ..rule };
        assert!(both.accepts(&[Color::Green, Color::Red, Color::Blue]));
        assert!(
            !both.accepts(&[Color::Green, Color::Blue]),
            "il manque le rouge"
        );
        assert!(!both.accepts(&[]));
        assert!(
            !ColorRule {
                all: true,
                ..ColorRule::default()
            }
            .accepts(&[Color::Red]),
            "aucune couleur choisie : rien"
        );
        // Les vues retenues avant n'ont pas le champ : « ou ».
        let old: ColorRule = serde_json::from_str(r#"{"any_of":["red"],"none":false}"#).unwrap();
        assert!(!old.all);
    }

    #[test]
    fn empty_rule_accepts_everything() {
        let rule = NotesRule::default();
        assert!(rule.is_empty());
        assert!(rule.accepts(&notes(0, Flag::Rejected, &[])));
    }

    #[test]
    fn criteria_combine() {
        let rule = NotesRule {
            stars: Some(StarsRule::AtLeast(2)),
            flags: Some(vec![Flag::None, Flag::Accepted]),
            colors: None,
        };
        assert!(rule.accepts(&notes(3, Flag::Accepted, &[])));
        assert!(!rule.accepts(&notes(3, Flag::Rejected, &[])), "rejetée");
        assert!(
            !rule.accepts(&notes(1, Flag::None, &[])),
            "pas assez d'étoiles"
        );
    }

    #[test]
    fn sidecars_changed_elsewhere_are_reread() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for name in ["A.RAF", "A.JPG", "B.RAF"] {
            std::fs::write(d.join(name), b"x").unwrap();
        }
        let images = [d.join("A.RAF"), d.join("A.JPG"), d.join("B.RAF")];
        let mut book = NoteBook::load(images.iter().map(|p| p.as_path()), Convention::Darktable);
        // Un autre logiciel (convention Adobe) note la paire A : les deux images relues.
        let three = notes(3, Flag::None, &[]);
        xmp::write_sidecar(&d.join("A.xmp"), &three).unwrap();
        let changed = book.reload_sidecars(&[d.join("A.xmp")]);
        assert_eq!(changed, [d.join("A.JPG"), d.join("A.RAF")]);
        assert_eq!(book.notes(&d.join("A.RAF")).stars, 3);
        assert_eq!(book.notes(&d.join("B.RAF")).stars, 0, "pas concernée");
        // Relu sans changement (tri vient d'écrire) : rien à signaler.
        assert!(book.reload_sidecars(&[d.join("A.xmp")]).is_empty());
        // B.RAF.xmp (darktable) supprimé, puis créé.
        xmp::write_sidecar(&d.join("B.RAF.xmp"), &notes(5, Flag::None, &[])).unwrap();
        assert_eq!(
            book.reload_sidecars(&[d.join("B.RAF.xmp")]),
            [d.join("B.RAF")]
        );
        std::fs::remove_file(d.join("B.RAF.xmp")).unwrap();
        assert_eq!(
            book.reload_sidecars(&[d.join("B.RAF.xmp")]),
            [d.join("B.RAF")]
        );
        assert_eq!(book.notes(&d.join("B.RAF")).stars, 0);
    }

    /// Petit JPEG valide.
    fn jpeg() -> Vec<u8> {
        let mut out = Vec::new();
        image::RgbImage::new(4, 4)
            .write_to(
                &mut std::io::Cursor::new(&mut out),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        out
    }

    #[test]
    fn a_sidecar_created_for_a_version_is_not_a_conflict() {
        // Retour du 16/11/2026 : JPEG noté dans l'image, sans sidecar ; enregistrer une
        // version créait un sidecar sans notes, vu comme une source en désaccord.
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.jpg");
        std::fs::write(&a, jpeg()).unwrap();
        let mut three = Notes::default();
        three.set_stars(3);
        crate::embedded::write(&a, &three).unwrap();
        let mut book = NoteBook::load([a.as_path()], Convention::Darktable);
        assert_eq!(book.notes(&a).stars, 3);
        let sidecar = xmp::write_list(
            &a,
            xmp::VERSIONS,
            &["story".to_string()],
            Convention::Darktable,
        )
        .unwrap();
        assert_eq!(xmp::read(&a).unwrap().stars, 3, "notes reprises");
        assert!(sidecar.exists());
        book.reload();
        assert!(book.conflict(&a).is_none(), "pas de conflit");
        assert_eq!(book.notes(&a).stars, 3);
    }

    #[test]
    fn unchanged_sources_are_not_opened_again() {
        // 26/11/2026 : sur un NAS, chaque ouverture relisait sidecars et images.
        let dir = tempfile::tempdir().unwrap();
        let (d, data) = (dir.path().join("photos"), dir.path().join("data"));
        std::fs::create_dir(&d).unwrap();
        let (a, b) = (d.join("A.jpg"), d.join("B.jpg"));
        std::fs::write(&a, jpeg()).unwrap();
        std::fs::write(&b, jpeg()).unwrap();
        let mut four = Notes::default();
        four.set_stars(4);
        crate::embedded::write(&a, &four).unwrap();
        let mut two = Notes::default();
        two.set_stars(2);
        xmp::write(&b, &two, Convention::Darktable).unwrap();
        let read = |image: &Path| {
            let index = SidecarIndex::new(&d);
            let mut memory = crate::reconcile::Memory::load(&d, Some(&data));
            let mut cache = ReadCache::open_in(Some(data.clone()), &d);
            let (entry, _) = read_notes(image, &index, &mut memory, &mut cache);
            let _ = memory.save();
            cache.save(false);
            entry
        };
        assert_eq!(read(&a).notes.stars, 4);
        assert_eq!(read(&b).notes.stars, 2);
        assert!(
            crate::store::read_local(&data, &d, crate::store::NOTES_READ).is_some(),
            "gardé dans le dossier de données"
        );
        assert!(
            !d.join(crate::store::DIR)
                .join(crate::store::NOTES_READ)
                .exists()
        );
        // Contenus changés sans que date ni taille bougent : pas rouverts.
        let same = |path: &Path, bytes: &[u8]| {
            let meta = std::fs::metadata(path).unwrap();
            assert_eq!(meta.len() as usize, bytes.len());
            std::fs::write(path, bytes).unwrap();
            let f = std::fs::File::options().write(true).open(path).unwrap();
            f.set_modified(meta.modified().unwrap()).unwrap();
        };
        let len = std::fs::metadata(&a).unwrap().len() as usize;
        same(&a, &vec![0u8; len]);
        assert_eq!(read(&a).notes.stars, 4, "reprises du cache");
        let sidecar = Convention::Darktable.sidecar(&b);
        let text = std::fs::read_to_string(&sidecar).unwrap();
        same(
            &sidecar,
            text.replace("Rating=\"2\"", "Rating=\"5\"").as_bytes(),
        );
        let entry = read(&b);
        assert_eq!(entry.notes.stars, 2, "reprises du cache");
        assert_eq!(entry.sidecars, std::slice::from_ref(&sidecar));
        // Modifié ailleurs (date changée) : relu.
        let f = std::fs::File::options().write(true).open(&sidecar).unwrap();
        f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60))
            .unwrap();
        assert_eq!(read(&b).notes.stars, 5, "relu");

        // En attendant la vérification : les notes gardées, sans rien ouvrir (A, illisible
        // maintenant, garde ses 4 étoiles), montrées dans un carnet en attente sauf pour
        // une image notée entre-temps.
        let files: Vec<MediaFile> = [&a, &b]
            .iter()
            .map(|p| MediaFile {
                path: p.to_path_buf(),
                kind: crate::media::MediaKind::Flat,
            })
            .collect();
        let early = NoteBook::from_read_cache_in(&files, Convention::Darktable, Some(data));
        assert_eq!(early.notes(&a).stars, 4);
        assert_eq!(early.notes(&b).stars, 5);
        assert_eq!(early.sidecar(&b), Some(sidecar));
        let mut pending = NoteBook::pending([a.as_path(), b.as_path()], Convention::Darktable);
        pending.touched.as_mut().unwrap().insert(b.clone());
        pending.seed(&early);
        assert_eq!(pending.notes(&a).stars, 4);
        assert_eq!(
            pending.notes(&b).stars,
            0,
            "notée entre-temps : pas écrasée"
        );
    }

    #[test]
    fn notes_inside_an_image_are_read_when_it_has_no_sidecar() {
        // Issue n° 276 : étoiles posées ailleurs (Explorateur Windows, Lightroom…).
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let (a, b) = (d.join("A.jpg"), d.join("B.jpg"));
        std::fs::write(&a, jpeg()).unwrap();
        std::fs::write(&b, jpeg()).unwrap();
        let mut four = Notes::default();
        four.set_stars(4);
        crate::embedded::write(&a, &four).unwrap();
        crate::embedded::write(&b, &four).unwrap();
        // B a aussi un sidecar, en désaccord : jamais vus, on demande (issue n° 368 ; en
        // attendant, les plus récentes : le sidecar).
        let mut two = Notes::default();
        two.set_stars(2);
        xmp::write(&b, &two, Convention::Darktable).unwrap();
        let mut book = NoteBook::load([a.as_path(), b.as_path()], Convention::Darktable);
        assert_eq!(book.notes(&a).stars, 4, "lues dans l'image");
        assert_eq!(book.notes(&b).stars, 2);
        assert!(book.conflict(&b).is_some(), "image et sidecar en désaccord");
        assert_eq!(book.conflicts(), [b.as_path()]);
        let file = |p: &Path| MediaFile {
            path: p.to_path_buf(),
            kind: crate::media::MediaKind::Flat,
        };
        let groups = vec![vec![file(&a), file(&b)]];
        let kept = ConflictFilter { book: &book }.apply(groups);
        assert_eq!(
            kept.concat().iter().map(|f| &f.path).collect::<Vec<_>>(),
            [&b]
        );
        assert!(
            book.edit(&b, |n| n.set_stars(3)).is_err(),
            "à trancher d'abord"
        );
        // Noter A crée son sidecar (avec ce qui venait de l'image) ; l'image ne change pas
        // (sur demande seulement).
        let before = std::fs::read(&a).unwrap();
        book.edit(&a, |n| n.flag = Flag::Accepted).unwrap();
        let sidecar = xmp::read(&a).unwrap();
        assert_eq!((sidecar.stars, sidecar.flag), (4, Flag::Accepted));
        assert_eq!(std::fs::read(&a).unwrap(), before, "image intacte");
        book.reload();
        assert!(
            book.conflict(&a).is_none(),
            "l'image en retard n'est pas un désaccord"
        );
        // Sur demande : inscrites dans l'image.
        let report = book.embed(std::slice::from_ref(&a), false);
        assert_eq!(report[0].1, Ok(true));
        let inside = crate::embedded::read(&a).unwrap().unwrap();
        assert_eq!((inside.stars, inside.flag), (4, Flag::Accepted));
        book.reload();
        assert!(book.take_merged().is_empty(), "rien de neuf");
        // Changées ailleurs dans l'image (XnView…) : fusionnées, et dites.
        let mut one = Notes::default();
        one.set_stars(1);
        crate::embedded::write(&a, &one).unwrap();
        book.reload();
        assert_eq!(book.notes(&a).stars, 1, "fusionnées depuis l'image");
        assert_eq!(book.notes(&a).flag, Flag::None);
        assert_eq!(book.take_merged(), [(a.clone(), vec!["A.jpg".to_string()])]);
        assert_eq!(xmp::read(&a).unwrap().stars, 4, "le sidecar, lui, attend");
        // Relire depuis les images : le sidecar suit ; B, en conflit, n'est pas tranché en
        // silence (retour du 07/11/2026).
        let dry = book.import(std::slice::from_ref(&a), true);
        assert_eq!(dry[0].1, Ok(true));
        assert_eq!(xmp::read(&a).unwrap().stars, 4, "rien écrit à blanc");
        let report = book.import(&[a.clone(), b.clone()], false);
        assert_eq!(report[0].1, Ok(true));
        assert!(report[1].1.is_err(), "B en conflit : refusé");
        assert_eq!(xmp::read(&a).unwrap().stars, 1);
        assert_eq!(xmp::read(&b).unwrap().stars, 2, "B intact");
        assert!(book.conflict(&b).is_some(), "toujours à trancher");
        // Rien d'autre ne l'écrase en silence : inscrire, annuler, régénérer.
        assert!(book.embed(std::slice::from_ref(&b), false)[0].1.is_err());
        assert!(book.write_only(&b, &Notes::default()).is_err());
        let generated = book.generate(std::slice::from_ref(&b), sidecars::formats(), false, true);
        assert_eq!(generated.errors.len(), 1);
        assert_eq!(xmp::read(&b).unwrap().stars, 2, "B toujours intact");
        assert_eq!(
            crate::embedded::read(&b).unwrap().unwrap().stars,
            4,
            "son image aussi"
        );
        assert_eq!(book.import(std::slice::from_ref(&a), false)[0].1, Ok(false));
    }

    #[test]
    fn renaming_or_moving_an_image_keeps_what_was_remembered() {
        // Issue n° 368 : une image en retard sur son sidecar (notée dans `tri` après y
        // avoir été inscrite) n'est pas un désaccord ; renommée ou déplacée, toujours pas.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let a = d.join("A.jpg");
        std::fs::write(&a, jpeg()).unwrap();
        let mut two = Notes::default();
        two.set_stars(2);
        crate::embedded::write(&a, &two).unwrap();
        let mut book = NoteBook::load([a.as_path()], Convention::Darktable);
        book.edit(&a, |n| n.set_stars(4)).unwrap();
        book.reload();
        assert!(book.conflict(&a).is_none());
        let settings = crate::files::FileSettings::default();
        let plan = crate::files::plan_rename(&a, "B", &settings).unwrap();
        crate::files::rename(&plan).unwrap();
        let b = d.join("B.jpg");
        let book = NoteBook::load([b.as_path()], Convention::Darktable);
        assert!(book.conflict(&b).is_none(), "renommée : mémoire suivie");
        assert_eq!(book.notes(&b).stars, 4);
        let other = d.join("ailleurs");
        std::fs::create_dir(&other).unwrap();
        let plan = crate::files::plan_transfer(
            std::slice::from_ref(&b),
            &other,
            crate::files::TransferMode::Move,
            &settings,
        )
        .unwrap();
        crate::files::transfer(&plan, |_, _| {}).unwrap();
        let moved = other.join("B.jpg");
        let book = NoteBook::load([moved.as_path()], Convention::Darktable);
        assert!(book.conflict(&moved).is_none(), "déplacée : mémoire suivie");
        assert_eq!(book.notes(&moved).stars, 4);
        assert!(
            !d.join(crate::reconcile::DIR).exists(),
            "plus rien à l'ancienne place"
        );
    }

    #[test]
    fn developments_are_not_files_to_read_or_write_ratings_in() {
        // Bug du 07/11/2026 : « Relire les notes depuis les images » sur un dossier avec
        // un JPEG développé dans darktable : « No such file » pour `A@dt.jpg`.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.jpg"), jpeg()).unwrap();
        let darktable = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmp:Rating="3" xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="1"/></rdf:RDF></x:xmpmeta>"#;
        std::fs::write(d.join("A.jpg.xmp"), darktable).unwrap();
        let files = crate::media::scan(d, 1).unwrap();
        let images: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
        let dev = images
            .iter()
            .find(|p| crate::developments::get(p).is_some())
            .expect("le développement darktable")
            .clone();
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        assert_eq!(
            book.import(std::slice::from_ref(&dev), false)[0].1,
            Ok(false)
        );
        assert_eq!(
            book.embed(std::slice::from_ref(&dev), false)[0].1,
            Ok(false)
        );
        assert!(book.import(&images, false).iter().all(|(_, r)| r.is_ok()));
    }

    #[test]
    fn ratings_go_into_the_images_where_tri_writes_by_itself() {
        // Issue n° 368, automatisation : `[xmp] embed`, et le réglage du dossier qui
        // l'emporte (« ce support amovible-là, oui »).
        use crate::embedded::Auto;
        let dir = tempfile::tempdir().unwrap();
        let (inside, card) = (dir.path().join("disque"), dir.path().join("carte"));
        std::fs::create_dir_all(&inside).unwrap();
        std::fs::create_dir_all(&card).unwrap();
        let (a, b) = (inside.join("A.jpg"), card.join("B.jpg"));
        std::fs::write(&a, jpeg()).unwrap();
        std::fs::write(&b, jpeg()).unwrap();
        let mut book = NoteBook::load([a.as_path(), b.as_path()], Convention::Darktable);
        let stars = |p: &Path| crate::embedded::read(p).unwrap().map(|n| n.stars);
        // Par défaut : jamais.
        book.edit(&a, |n| n.set_stars(1)).unwrap();
        assert_eq!(stars(&a), None);
        // Internes : le disque oui, la carte non.
        book.set_embed(Auto::Internal, vec![card.clone()]);
        book.edit(&a, |n| n.set_stars(3)).unwrap();
        book.edit(&b, |n| n.set_stars(3)).unwrap();
        assert_eq!(stars(&a), Some(3));
        assert_eq!(stars(&b), None, "carte : non");
        // Cette carte-là, oui (réglage du dossier, gardé à côté des photos).
        book.set_folder_embed(&card, Some(true)).unwrap();
        assert_eq!(crate::reconcile::Memory::open(&card).embed(), Some(true));
        book.edit(&b, |n| n.set_stars(4)).unwrap();
        assert_eq!(stars(&b), Some(4));
        // Et ce disque-là, non.
        book.set_folder_embed(&inside, Some(false)).unwrap();
        book.edit(&a, |n| n.set_stars(5)).unwrap();
        assert_eq!(stars(&a), Some(3), "plus d'écriture ici");
        // L'annulation suit le même réglage.
        let mut two = Notes::default();
        two.set_stars(2);
        book.write_only(&b, &two).unwrap();
        assert_eq!(stars(&b), Some(2));
        // Rien de tout cela n'est un désaccord.
        book.reload();
        assert!(book.conflicts().is_empty());
    }

    #[test]
    fn a_merge_is_propagated_to_every_source_where_tri_writes_by_itself() {
        // Une couleur posée ailleurs dans l'image (XnView) va aussitôt dans le sidecar ;
        // et inversement une note du sidecar va dans l'image.
        use crate::embedded::Auto;
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.jpg");
        std::fs::write(&a, jpeg()).unwrap();
        let mut book = NoteBook::load([a.as_path()], Convention::Darktable);
        book.set_embed(Auto::Everywhere, Vec::new());
        book.edit(&a, |n| n.set_stars(3)).unwrap();
        assert_eq!(crate::embedded::read(&a).unwrap().unwrap().stars, 3);
        let mut red = Notes::default();
        red.set_stars(3);
        red.colors = vec![Color::Red];
        crate::embedded::write(&a, &red).unwrap();
        book.reload();
        let merged: Vec<PathBuf> = book.take_merged().into_iter().map(|(p, _)| p).collect();
        assert_eq!(merged.as_slice(), std::slice::from_ref(&a));
        let (written, error) = book.propagate(&merged);
        assert_eq!((written, error), (vec![a.clone()], None));
        assert_eq!(
            xmp::read(&a).unwrap().colors,
            [Color::Red],
            "le sidecar a suivi"
        );
        book.reload();
        assert!(book.take_merged().is_empty(), "plus rien de neuf");
        // Là où `tri` n'écrit pas de lui-même : rien.
        book.set_embed(Auto::Never, Vec::new());
        crate::embedded::write(&a, &Notes::default()).unwrap();
        book.reload();
        let merged: Vec<PathBuf> = book.take_merged().into_iter().map(|(p, _)| p).collect();
        assert_eq!(book.propagate(&merged).0, Vec::<PathBuf>::new());
        assert_eq!(
            xmp::read(&a).unwrap().colors,
            [Color::Red],
            "sidecar inchangé"
        );
    }

    #[test]
    fn unknown_image_has_empty_notes() {
        let book = NoteBook::default();
        assert_eq!(book.notes(Path::new("/nulle/part.RAF")), &Notes::EMPTY);
        assert!(book.error(Path::new("/nulle/part.RAF")).is_none());
        assert!(book.is_empty());
    }

    #[test]
    fn a_photo_is_noted_in_every_sidecar_and_the_missing_ones_follow_the_policy() {
        // 31/10/2026 (`sidecars.md`) : le `.rrdata` d'une photo seulement notée n'est pas
        // un développement, mais un de ses sidecars ; noter écrit tous les existants et
        // crée les manquants des formats actifs.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        std::fs::write(d.join("B.RAF"), b"x").unwrap();
        std::fs::write(
            d.join("A.RAF.rrdata"),
            r#"{"rating": 2, "adjustments": null}"#,
        )
        .unwrap();
        let files = crate::media::scan(d, 1).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["A.RAF", "B.RAF"], "pas de développement A@rr");
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        let (a, b) = (d.join("A.RAF"), d.join("B.RAF"));
        assert_eq!(book.notes(&a).stars, 2, "lu dans le .rrdata, seul sidecar");
        assert_eq!(book.sidecars(&a), [d.join("A.RAF.rrdata")]);
        // Politique par défaut (XMP seul) : A écrit son .rrdata existant et crée son XMP ;
        // B n'a que son XMP.
        book.edit(&a, |n| n.set_stars(4)).unwrap();
        assert_eq!(
            crate::rrdata::read(&d.join("A.RAF.rrdata")).unwrap().stars,
            4
        );
        assert_eq!(xmp::read_sidecar(&d.join("A.RAF.xmp")).unwrap().stars, 4);
        assert_eq!(book.sidecars(&a).len(), 2, "les deux, désormais");
        book.edit(&b, |n| n.set_stars(1)).unwrap();
        assert!(d.join("B.RAF.xmp").is_file());
        assert!(
            !d.join("B.RAF.rrdata").exists(),
            "pas de .rrdata sans politique"
        );
        // RapidRAW actif : le .rrdata manquant est créé, notes seules, pas de développement.
        book.set_creates(vec!["xmp", "rrdata"]);
        book.edit(&b, |n| n.flag = Flag::Accepted).unwrap();
        let created = std::fs::read_to_string(d.join("B.RAF.rrdata")).unwrap();
        assert_eq!(
            crate::rrdata::parse(&created).unwrap(),
            notes(1, Flag::Accepted, &[]),
            "la note et le drapeau, dans un sidecar neuf"
        );
        assert!(!crate::rrdata::is_development(&created));
        assert_eq!(book.sidecars(&b).len(), 2);
        // Annuler n'écrit que les existants (ici les deux).
        book.write_only(&b, &notes(1, Flag::None, &[])).unwrap();
        assert_eq!(
            crate::rrdata::read(&d.join("B.RAF.rrdata")).unwrap().flag,
            Flag::None
        );
    }

    #[test]
    fn generating_sidecars_covers_the_rated_photos_only() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for name in ["A.RAF", "B.RAF", "C.RAF"] {
            std::fs::write(d.join(name), b"x").unwrap();
        }
        xmp::write_sidecar(&d.join("A.RAF.xmp"), &notes(3, Flag::None, &[Color::Red])).unwrap();
        xmp::write_sidecar(&d.join("B.RAF.xmp"), &notes(5, Flag::None, &[])).unwrap();
        std::fs::write(
            d.join("B.RAF.rrdata"),
            r#"{"rating": 5, "adjustments": null}"#,
        )
        .unwrap();
        let files = crate::media::scan(d, 1).unwrap();
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        let images: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
        let rrdata = crate::sidecars::by_id("rrdata").unwrap();
        // Simulation : A à créer ; B l'a déjà ; C sans notes, passée.
        let dry = book.generate(&images, &[rrdata], true, false);
        assert_eq!(dry.created, [d.join("A.RAF.rrdata")]);
        assert_eq!((dry.unchanged, dry.skipped), (1, 1));
        assert!(
            !d.join("A.RAF.rrdata").exists(),
            "simulation : rien d'écrit"
        );
        let done = book.generate(&images, &[rrdata], false, false);
        assert_eq!(done.created, [d.join("A.RAF.rrdata")]);
        let created = crate::rrdata::read(&d.join("A.RAF.rrdata")).unwrap();
        assert_eq!(created, notes(3, Flag::None, &[Color::Red]));
        assert_eq!(book.sidecars(&d.join("A.RAF")).len(), 2, "relu");
        // Encore : plus rien à créer.
        let again = book.generate(&images, &[rrdata], false, false);
        assert!(again.created.is_empty());
        assert_eq!(again.unchanged, 2);
        // Réécrire (31/10/2026) : la note remise dans les sidecars existants, le reste
        // conservé ; un fichier illisible est recréé.
        std::fs::write(
            d.join("A.RAF.rrdata"),
            br#"{"version": 1, "rating": 0, "adjustments": {"exposure": 0.7}, "extra": true}"#,
        )
        .unwrap();
        std::fs::write(d.join("B.RAF.rrdata"), b"pas du JSON").unwrap();
        crate::cache::forget_stamps([
            d.join("A.RAF.rrdata").as_path(),
            d.join("B.RAF.rrdata").as_path(),
        ]);
        let dry = book.generate(&images, &[rrdata], true, true);
        assert_eq!(dry.rewritten.len(), 2, "A et B existent : à réécrire");
        assert!(dry.created.is_empty());
        let redone = book.generate(&images, &[rrdata], false, true);
        assert_eq!(redone.rewritten.len(), 2);
        assert!(redone.errors.is_empty(), "{:?}", redone.errors);
        let a = std::fs::read_to_string(d.join("A.RAF.rrdata")).unwrap();
        assert!(a.contains("\"rating\": 3") && a.contains("exposure") && a.contains("extra"));
        assert_eq!(
            crate::rrdata::read(&d.join("B.RAF.rrdata")).unwrap().stars,
            5,
            "recréé"
        );
    }

    #[test]
    fn both_conventions_keep_two_sidecars_in_step() {
        // 08/11/2026, demandé par l'utilisateur : des sidecars darktable, et passer dans
        // Lightroom ou Capture One (`IMG.xmp`).
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("A.RAF"), b"x").unwrap();
        std::fs::write(d.join("B.RAF"), b"x").unwrap();
        let files = crate::media::scan(d, 1).unwrap();
        let a = d.join("A.RAF");
        // Noter une photo sans sidecar : les deux sont créés.
        let mut book = NoteBook::load_files(&files, Convention::Both);
        book.edit(&a, |n| n.set_stars(4)).unwrap();
        for sidecar in ["A.RAF.xmp", "A.xmp"] {
            assert_eq!(
                xmp::read_sidecar(&d.join(sidecar)).unwrap().stars,
                4,
                "{sidecar}"
            );
        }
        // Les deux lus et écrits ensemble, sans conflit.
        let mut book = NoteBook::load_files(&files, Convention::Both);
        assert_eq!(book.sidecars(&a).len(), 2);
        assert!(book.conflict(&a).is_none());
        book.edit(&a, |n| n.toggle_color(Color::Green, false))
            .unwrap();
        for sidecar in ["A.RAF.xmp", "A.xmp"] {
            assert_eq!(
                xmp::read_sidecar(&d.join(sidecar)).unwrap(),
                notes(4, Flag::None, &[Color::Green]),
                "{sidecar}"
            );
        }
        // Darktable seul : un sidecar existant (B.RAF.xmp) est réutilisé en notant, pas de
        // second créé.
        xmp::write_sidecar(&d.join("B.RAF.xmp"), &notes(2, Flag::None, &[])).unwrap();
        let mut book = NoteBook::load_files(&files, Convention::Adobe);
        let b = d.join("B.RAF");
        book.edit(&b, |n| n.set_stars(3)).unwrap();
        assert!(!d.join("B.xmp").exists(), "réutilisé, pas doublé");
        // Mais « générer les sidecars », réglé sur Adobe, crée le B.xmp manquant.
        let xmp_format = crate::sidecars::by_id("xmp").unwrap();
        let done = book.generate(std::slice::from_ref(&b), &[xmp_format], false, false);
        assert_eq!(done.created, [d.join("B.xmp")]);
        assert_eq!(xmp::read_sidecar(&d.join("B.xmp")).unwrap().stars, 3);
        assert_eq!(book.sidecars(&b).len(), 2, "relu : les deux");
        // Plus rien à créer ensuite.
        let again = book.generate(std::slice::from_ref(&b), &[xmp_format], false, false);
        assert!(again.created.is_empty() && again.unchanged == 1);
    }

    #[test]
    fn each_development_keeps_its_notes_where_its_software_reads_them() {
        // Décidé le 30/10/2026 : la photo et son développement darktable principal
        // partagent `IMG.RAF.xmp` ; un clone a son XMP ; RapidRAW, son `.rrdata`. Issue
        // n° 234 (31/10/2026) : le développement RapidRAW principal a les notes de la
        // photo, écrites aussi dans son `.rrdata` ; une copie virtuelle garde les siennes.
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::write(d.join("IMG.RAF"), b"x").unwrap();
        std::fs::write(d.join("IMG.JPG"), b"x").unwrap();
        let darktable = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="1"/></rdf:RDF></x:xmpmeta>"#;
        std::fs::write(d.join("IMG.RAF.xmp"), darktable).unwrap();
        std::fs::write(d.join("IMG_01.RAF.xmp"), darktable).unwrap();
        std::fs::write(
            d.join("IMG.RAF.rrdata"),
            r#"{"rating": 1, "adjustments": {"exposure": 0.5}}"#,
        )
        .unwrap();
        std::fs::write(
            d.join("IMG.RAF.ab12.rrdata"),
            r#"{"rating": 2, "adjustments": {}}"#,
        )
        .unwrap();
        let files = crate::media::scan(d, 1).unwrap();
        let mut book = NoteBook::load_files(&files, Convention::Darktable);
        let (photo, jpg, main, clone, rr, copy) = (
            d.join("IMG.RAF"),
            d.join("IMG.JPG"),
            d.join("IMG@dt.RAF"),
            d.join("IMG@dt-01.RAF"),
            d.join("IMG@rr.RAF"),
            d.join("IMG@rr-ab12.RAF"),
        );
        assert_eq!(book.notes(&rr).stars, 1, "lu dans le .rrdata");
        assert_eq!(book.notes(&copy).stars, 2, "lu dans le .rrdata de la copie");
        // La photo : XMP sans note, `.rrdata` à 1, jamais vus ensemble : on demande
        // (issue n° 368).
        assert!(book.conflict(&photo).is_some());
        let mut one = Notes::default();
        one.set_stars(1);
        book.resolve(&photo, &one).unwrap();
        assert!(book.conflict(&photo).is_none());
        // Noter le développement darktable principal : la photo, sa paire et le
        // développement RapidRAW principal suivent (XMP et .rrdata écrits).
        let changed = book.edit(&main, |n| n.set_stars(3)).unwrap();
        assert_eq!(book.notes(&photo).stars, 3, "même XMP que la photo");
        assert_eq!(xmp::read(&photo).unwrap().stars, 3);
        assert_eq!(xmp::read(&jpg).unwrap().stars, 3, "la paire");
        assert_eq!(
            crate::rrdata::read(&d.join("IMG.RAF.rrdata"))
                .unwrap()
                .stars,
            3,
            "écrit dans le .rrdata : RapidRAW voit la note (issue n° 234)"
        );
        assert_eq!(book.notes(&rr).stars, 3);
        assert!(changed.contains(&rr) && changed.contains(&photo) && changed.contains(&jpg));
        assert_eq!(book.notes(&clone).stars, 0, "le clone a les siennes");
        assert_eq!(book.notes(&copy).stars, 2, "la copie virtuelle aussi");
        book.edit(&clone, |n| n.set_stars(5)).unwrap();
        assert_eq!(
            xmp::read_sidecar(&d.join("IMG_01.RAF.xmp")).unwrap().stars,
            5
        );
        assert_eq!(
            book.notes(&photo).stars,
            3,
            "le clone ne touche pas la photo"
        );
        // Noter le développement RapidRAW principal : la photo et darktable suivent.
        book.edit(&rr, |n| n.flag = Flag::Rejected).unwrap();
        let rrdata = crate::rrdata::read(&d.join("IMG.RAF.rrdata")).unwrap();
        assert_eq!((rrdata.stars, rrdata.flag), (3, Flag::Rejected));
        assert_eq!(
            xmp::read(&photo).unwrap().flag,
            Flag::Rejected,
            "la photo aussi"
        );
        assert_eq!(book.notes(&main).flag, Flag::Rejected);
        // Noter la photo : les deux développements principaux suivent, pas la copie.
        book.edit(&photo, |n| n.colors = vec![Color::Red]).unwrap();
        assert_eq!(
            crate::rrdata::read(&d.join("IMG.RAF.rrdata"))
                .unwrap()
                .colors,
            [Color::Red]
        );
        assert_eq!(
            crate::rrdata::read(&d.join("IMG.RAF.ab12.rrdata"))
                .unwrap()
                .stars,
            2
        );
        assert!(book.notes(&copy).colors.is_empty());
    }
}
