//! Un dossier ouvert : ses images, leurs notes, et la liste à afficher selon les filtres.
//!
//! C'est ce qu'une interface (graphique, TUI) ou la ligne de commande manipule quand on
//! « ouvre un dossier » : parcours ([`crate::media::scan`]), notes
//! ([`crate::notes::NoteBook`]), puis filtres par type et par notes, combinés ici une fois
//! pour toutes. Voir `doc/en/folder.md`.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};

use crate::develop::Engine;
use crate::filter::{Filter, Groups, KindFilter, ungrouped};
use crate::media::{self, MediaFile};
use crate::notes::{NoteBook, NotesRule};
use crate::xmp::Convention;

/// Dossier ouvert.
#[derive(Debug, Default)]
pub struct Folder {
    /// Dossier, en chemin absolu (vide si aucun dossier n'est ouvert).
    pub dir: PathBuf,
    /// Images du dossier, dans l'ordre de [`media::scan`].
    pub files: Vec<MediaFile>,
    /// Notes de ces images.
    pub notes: NoteBook,
}

impl Folder {
    /// Ouvre `dir` : parcourt ses images sur `depth` niveaux (1 : le dossier seul) et lit
    /// leurs notes ; `convention` : nom d'un sidecar créé par une note. Le chemin est
    /// rendu absolu (sans résoudre les liens). Erreur si `dir` n'est pas un dossier
    /// lisible.
    pub fn open(dir: &Path, depth: usize, convention: Convention) -> io::Result<Folder> {
        let dir = std::path::absolute(dir)?;
        let files = media::scan(&dir, depth)?;
        settle(&dir, &files);
        let notes = NoteBook::load_files(&files, convention);
        Ok(Folder { dir, files, notes })
    }

    /// Comme [`Folder::open`], abandonné dès que `stop` passe à vrai (erreur
    /// `Interrupted`) : sur un NAS, lire les notes de tout un dossier prend du temps, et
    /// une lecture dont personne n'attend plus le résultat gêne les suivantes.
    pub fn open_until(
        dir: &Path,
        depth: usize,
        convention: Convention,
        stop: &std::sync::atomic::AtomicBool,
    ) -> io::Result<Folder> {
        use std::sync::atomic::Ordering;
        let stopped = || io::Error::from(io::ErrorKind::Interrupted);
        let dir = std::path::absolute(dir)?;
        let files = media::scan(&dir, depth)?;
        if stop.load(Ordering::Relaxed) {
            return Err(stopped());
        }
        settle(&dir, &files);
        let done = std::sync::atomic::AtomicUsize::new(0);
        let notes = NoteBook::load_until(&files, convention, &done, stop);
        if stop.load(Ordering::Relaxed) {
            return Err(stopped());
        }
        Ok(Folder { dir, files, notes })
    }

    /// Un dossier hors ligne (#640, [`crate::offline`]) : ses photos sur `depth` niveaux et
    /// leurs notes tirées de l'index `db`, sans toucher au disque. Leurs tailles et dates
    /// connues servent aux clés du cache (vignettes et aperçus déjà calculés).
    pub fn offline(
        db: &Path,
        dir: &Path,
        depth: usize,
        convention: Convention,
    ) -> io::Result<Folder> {
        Folder::from_index(db, dir, depth, convention, true)
    }

    /// La liste de `dir` telle que l'index l'a vue la dernière fois, son disque monté
    /// (#640 : un NAS lent montre tout de suite la grille, le parcours du disque confirme
    /// ou corrige ensuite). Comme [`Folder::offline`], sans le journal hors ligne : rien ne
    /// s'écrit sur la foi de cette liste. Vide si l'index ne connaît pas le dossier.
    pub fn known(
        db: &Path,
        dir: &Path,
        depth: usize,
        convention: Convention,
    ) -> io::Result<Folder> {
        Folder::from_index(db, dir, depth, convention, false)
    }

    fn from_index(
        db: &Path,
        dir: &Path,
        depth: usize,
        convention: Convention,
        offline: bool,
    ) -> io::Result<Folder> {
        let dir = std::path::absolute(dir)?;
        let index = crate::index::Index::open(db).map_err(io::Error::other)?;
        let mut photos = index.photos(Some(&dir)).map_err(io::Error::other)?;
        photos.retain(|(path, _, _)| {
            path.strip_prefix(&dir)
                .is_ok_and(|rest| (1..=depth).contains(&rest.components().count()))
        });
        crate::cache::seed_stamps(
            photos
                .iter()
                .map(|(p, size, modified)| (p.as_path(), *size, *modified)),
        );
        let mut files: Vec<MediaFile> = photos
            .into_iter()
            .filter_map(|(path, _, _)| {
                let kind = media::kind_of(&path)?;
                Some(MediaFile { path, kind })
            })
            .collect();
        let mut dirs: Vec<PathBuf> = files
            .iter()
            .filter_map(|f| f.path.parent().map(Path::to_path_buf))
            .collect();
        dirs.sort();
        dirs.dedup();
        // Leurs développements (clones, copies), tels que l'index les a gardés : retenus
        // comme au parcours, avec l'empreinte de leur rendu (leur aperçu en cache).
        let kinds: std::collections::HashMap<PathBuf, media::MediaKind> =
            files.iter().map(|f| (f.path.clone(), f.kind)).collect();
        let mut by_photo: std::collections::BTreeMap<
            PathBuf,
            Vec<crate::developments::Development>,
        > = Default::default();
        let mut renders = Vec::new();
        for known in dirs
            .iter()
            .flat_map(|d| index.developments_in(d).unwrap_or_default())
        {
            let d = known.development;
            let Some(&kind) = kinds.get(&d.photo) else {
                continue;
            };
            if let Some(name) = &known.name {
                crate::developments::set_version_name(&d, name);
            }
            if let Some(render) = known.render {
                renders.push((d.sidecar.clone(), render));
            }
            files.push(MediaFile {
                path: d.path(),
                kind,
            });
            by_photo.entry(d.photo.clone()).or_default().push(d);
        }
        for (photo, developments) in &by_photo {
            crate::developments::set_for(photo, developments);
        }
        crate::develop::seed_render_stamps(renders);
        files.sort_by(media::compare);
        let known: Vec<_> = dirs
            .iter()
            .flat_map(|d| index.notes_in(d).unwrap_or_default())
            .collect();
        let mut notes = NoteBook::load_files(&[], convention);
        notes.set_known(known);
        // Leurs versions : la liste gardée par l'index, toutes les images (une image sans
        // version peut en recevoir hors ligne).
        let mut versions: std::collections::HashMap<PathBuf, Vec<String>> = dirs
            .iter()
            .flat_map(|d| index.versions_in(d).unwrap_or_default())
            .collect();
        if !offline {
            return Ok(Folder { dir, files, notes });
        }
        // Modifiées hors ligne depuis (#640, étape 3) : notes et versions du journal,
        // par-dessus.
        if let Some(data) = db.parent() {
            let journal = crate::journal::Journal::open(data);
            notes.set_known(
                files
                    .iter()
                    .filter_map(|f| Some((f.path.clone(), journal.after(&f.path)?))),
            );
            for f in &files {
                if let Some(after) = journal.versions_after(&f.path) {
                    versions.insert(f.path.clone(), after);
                }
            }
        }
        if let Some(data) = db.parent() {
            crate::journal::seed_versions(
                data,
                files.iter().map(|f| {
                    let key = crate::journal::versions_key(&f.path);
                    let list = versions.get(&key).cloned().unwrap_or_default();
                    (key, list)
                }),
            );
        }
        Ok(Folder { dir, files, notes })
    }

    /// Comme [`Folder::open`], sans lire les notes : la liste des images seulement, rapide
    /// même sur un disque lent ou un NAS ; les notes se lisent ensuite en fond
    /// ([`Loading`]) et restent vides en attendant ([`NoteBook::pending`]). Issue n° 15 :
    /// 2 820 images sur un disque dur externe, 15 s sans rien à l'écran.
    pub fn scan(dir: &Path, depth: usize, convention: Convention) -> io::Result<Folder> {
        Folder::scan_counting(
            dir,
            depth,
            convention,
            std::time::Duration::MAX,
            &AtomicBool::new(false),
            &AtomicUsize::new(0),
        )
    }

    /// Comme [`Folder::scan`], interruptible (`stop`) et avec le nombre d'images trouvées
    /// (`found`) : à lancer dans un fil à part pour un dossier lent
    /// ([`media::scan_counting`]).
    pub fn scan_counting(
        dir: &Path,
        depth: usize,
        convention: Convention,
        slow: std::time::Duration,
        stop: &AtomicBool,
        found: &AtomicUsize,
    ) -> io::Result<Folder> {
        let dir = std::path::absolute(dir)?;
        // Le dossier lui-même tout de suite (ses filtres et curseurs se lisent à
        // l'ouverture) ; ses sous-dossiers avec les notes ([`Loading`]).
        crate::store::settle(crate::store::data_dir().as_deref(), &dir);
        let files = media::scan_counting(&dir, depth, slow, stop, found)?;
        let notes = NoteBook::pending(files.iter().map(|f| f.path.as_path()), convention);
        Ok(Folder { dir, files, notes })
    }
}

/// « Toutes les photos » (#561) : un dossier virtuel au-dessus de tous les emplacements,
/// fait des photos que l'index a vues ([`crate::index`]). Son chemin est ce marqueur, qui
/// ne peut pas être un vrai chemin (un octet nul).
pub fn all_photos_dir() -> PathBuf {
    PathBuf::from("\0tri-all-photos")
}

/// Ce que « Toutes les photos » laisse de côté : les dossiers sortis, sous-dossiers
/// compris (idée de l'utilisateur, 26/11/2026 : un NAS, des archives…).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllPhotosFilter {
    /// Dossiers sortis (absolus).
    pub except: Vec<PathBuf>,
}

impl AllPhotosFilter {
    /// Le filtre des réglages `[index]`.
    pub fn of(settings: &crate::index::IndexSettings) -> AllPhotosFilter {
        AllPhotosFilter {
            except: settings
                .all_photos_except
                .iter()
                .map(|f| crate::settings::expand_home(f))
                .collect(),
        }
    }

    /// Vrai si la photo `path` est montrée.
    pub fn keeps(&self, path: &Path) -> bool {
        !self.except.iter().any(|root| path.starts_with(root))
    }

    /// Vrai si le dossier `dir` (ou un dossier au-dessus) est sorti de « Toutes les
    /// photos » ; renvoie lequel.
    pub fn excluding(&self, dir: &Path) -> Option<&Path> {
        self.except
            .iter()
            .find(|e| dir.starts_with(e))
            .map(PathBuf::as_path)
    }
}

/// `except` après avoir sorti `dir` de « Toutes les photos » (`out`) ou l'y avoir remis :
/// remis, le dossier sorti qui le contient (lui ou un parent) est retiré ; sorti, ses
/// sous-dossiers déjà sortis aussi (il les couvre).
pub fn all_photos_except_toggled(except: &[String], dir: &Path, out: bool) -> Vec<String> {
    let path = |s: &String| crate::settings::expand_home(s);
    let mut list: Vec<String> = except
        .iter()
        .filter(|e| {
            let e = path(e);
            if out {
                !e.starts_with(dir)
            } else {
                !dir.starts_with(&e)
            }
        })
        .cloned()
        .collect();
    if out {
        list.push(dir.to_string_lossy().into_owned());
    }
    list
}

/// Vrai si `dir` est « Toutes les photos » ([`all_photos_dir`]).
pub fn is_all_photos(dir: &Path) -> bool {
    dir == all_photos_dir()
}

/// Les dossiers choisis ensemble dans le panneau (Cmd/Ctrl+clic, Maj+clic) : un dossier
/// virtuel, l'union de leurs photos ([`Folder::union`], retour du 28/11/2026). Son chemin
/// est ce marqueur, qui ne peut pas être un vrai chemin (un octet nul).
pub fn chosen_dir() -> PathBuf {
    PathBuf::from("\0tri-chosen-folders")
}

/// Vrai si `dir` est l'union des dossiers choisis ([`chosen_dir`]).
pub fn is_chosen(dir: &Path) -> bool {
    dir == chosen_dir()
}

/// Vrai si `dir` est un dossier virtuel (« Toutes les photos », dossiers choisis) : des
/// photos de plusieurs dossiers, sans dossier à surveiller ni à mémoriser.
pub fn is_virtual(dir: &Path) -> bool {
    is_all_photos(dir) || is_chosen(dir)
}

impl Folder {
    /// « Toutes les photos » : les photos que l'index `db` connaît, tout de suite, sans
    /// parcourir de dossier ; notes à lire en fond ([`Loading`]). Leurs tailles et dates
    /// connues servent aux clés du cache sans relevé (vignettes d'un disque lent ou
    /// débranché) ; [`complete_from_disk`] complète ensuite ce qui est joignable.
    pub fn all_photos(
        db: &Path,
        convention: Convention,
        filter: &AllPhotosFilter,
    ) -> io::Result<Folder> {
        let index = crate::index::Index::open(db).map_err(io::Error::other)?;
        let mut photos = index.photos(None).map_err(io::Error::other)?;
        // Dossiers sortis laissés de côté (26/11/2026).
        photos.retain(|(path, _, _)| filter.keeps(path));
        crate::cache::seed_stamps(
            photos
                .iter()
                .map(|(p, size, modified)| (p.as_path(), *size, *modified)),
        );
        let mut files: Vec<MediaFile> = photos
            .into_iter()
            .filter_map(|(path, _, _)| {
                let kind = media::kind_of(&path)?;
                Some(MediaFile { path, kind })
            })
            .collect();
        files.sort_by(media::compare);
        let notes = NoteBook::pending(files.iter().map(|f| f.path.as_path()), convention);
        Ok(Folder {
            dir: all_photos_dir(),
            files,
            notes,
        })
    }
}

impl Folder {
    /// L'union des dossiers `dirs` choisis ensemble (retour du 28/11/2026) : chacun parcouru
    /// sur `depth` niveaux comme [`Folder::scan_counting`], une photo vue deux fois (un
    /// dossier et son sous-dossier) gardée une fois, dans l'ordre des photos ; notes à
    /// lire en fond. Un dossier illisible est laissé de côté ; erreur si aucun ne l'est.
    pub fn union(
        dirs: &[PathBuf],
        depth: usize,
        convention: Convention,
        slow: std::time::Duration,
        stop: &AtomicBool,
        found: &AtomicUsize,
    ) -> io::Result<Folder> {
        let mut files: Vec<MediaFile> = Vec::new();
        let mut seen: std::collections::HashSet<PathBuf> = Default::default();
        let mut last_error = None;
        let mut read = 0;
        for dir in dirs {
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            match Folder::scan_counting(dir, depth, convention, slow, stop, found) {
                Ok(folder) => {
                    read += 1;
                    for f in folder.files {
                        if seen.insert(f.path.clone()) {
                            files.push(f);
                        }
                    }
                }
                Err(e) => last_error = Some(e),
            }
        }
        if read == 0 {
            return Err(last_error.unwrap_or_else(|| io::ErrorKind::NotFound.into()));
        }
        files.sort_by(media::compare);
        let notes = NoteBook::pending(files.iter().map(|f| f.path.as_path()), convention);
        Ok(Folder {
            dir: chosen_dir(),
            files,
            notes,
        })
    }
}

/// Complète la liste de « Toutes les photos » (`files`) dossier par dossier, sans
/// descendre : chaque dossier joignable est relu ([`media::scan`], un niveau) — ses
/// développements, ses photos ajoutées, sans celles qui n'y sont plus — et noté dans
/// l'index ; un dossier injoignable (disque débranché) garde ce que l'index en savait.
/// `stop` interrompt (la liste d'avant est rendue telle quelle). Rend aussi les dossiers
/// injoignables (« Retrouver… », #561).
pub fn complete_from_disk(files: &[MediaFile], stop: &AtomicBool) -> Completed {
    let mut dirs: std::collections::BTreeMap<PathBuf, Vec<MediaFile>> = Default::default();
    for f in files {
        let dir = f.path.parent().map(Path::to_path_buf).unwrap_or_default();
        dirs.entry(dir).or_default().push(f.clone());
    }
    let mut out = Vec::with_capacity(files.len());
    let mut missing = Vec::new();
    for (dir, known) in dirs {
        if stop.load(Ordering::Relaxed) {
            return Completed {
                files: files.to_vec(),
                missing: Vec::new(),
            };
        }
        if !dir.is_dir() {
            out.extend(known);
            missing.push(dir);
            continue;
        }
        // Les relevés tirés de l'index sont oubliés : relus sur le disque.
        crate::cache::forget_stamps(known.iter().map(|f| f.path.as_path()));
        match media::scan(&dir, 1) {
            Ok(found) => {
                crate::index::seen(&dir, 1, &found);
                out.extend(found);
            }
            Err(_) => out.extend(known),
        }
    }
    out.sort_by(media::compare);
    Completed {
        files: out,
        missing,
    }
}

/// Ce que rend [`complete_from_disk`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Completed {
    /// La liste complétée.
    pub files: Vec<MediaFile>,
    /// Les dossiers injoignables (disque débranché, dossier déplacé) : leurs photos sont
    /// gardées telles que l'index les connaissait.
    pub missing: Vec<PathBuf>,
}

/// Met en ordre les données de tri ([`crate::store::settle`]) de `dir` et des dossiers de
/// `files` (sous-dossiers parcourus), avant d'en lire les notes.
fn settle(dir: &Path, files: &[MediaFile]) {
    let data = crate::store::data_dir();
    let mut dirs: std::collections::BTreeSet<&Path> =
        files.iter().filter_map(|f| f.path.parent()).collect();
    dirs.insert(dir);
    for d in dirs {
        crate::store::settle(data.as_deref(), d);
    }
}

/// Ce que lit [`Loading`] en fond.
pub struct Loaded {
    /// Les notes des images.
    pub notes: NoteBook,
    /// État du dossier pour sa surveillance ([`crate::watch::FolderWatch::start_from`]),
    /// relevé dans la foulée plutôt qu'au démarrage de la surveillance (un accès disque
    /// par fichier).
    pub snapshot: Option<crate::watch::Snapshot>,
}

/// Lecture en fond de ce qu'un dossier ouvert par [`Folder::scan`] attend : ses notes
/// et l'état de sa surveillance, avec la progression.
pub struct Loading {
    done: Arc<AtomicUsize>,
    total: usize,
    result: Receiver<Loaded>,
    /// Notes gardées par la dernière lecture, avant leur vérification
    /// ([`NoteBook::from_read_cache`]).
    early: Receiver<NoteBook>,
    /// Mis à vrai quand la lecture est abandonnée ([`Drop`]) : le fil s'arrête.
    stop: Arc<AtomicBool>,
}

/// Abandonnée (dossier quitté) : la lecture s'arrête au lieu d'aller au bout (sur un NAS,
/// elle ralentissait le dossier suivant, retour du 25/11/2026).
impl Drop for Loading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Loading {
    /// Lance la lecture des notes de `folder` (convention de ses notes), et l'état de sa
    /// surveillance sur `depth` niveaux si `watch`.
    pub fn start(folder: &Folder, depth: usize, watch: bool) -> Loading {
        let done = Arc::new(AtomicUsize::new(0));
        let (tx, result) = mpsc::channel();
        let total = folder.files.len();
        let files = folder.files.clone();
        let dir = folder.dir.clone();
        let convention = folder.notes.convention();
        let counter = done.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let (early_tx, early) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("tri-folder".into())
            .spawn(move || {
                settle(&dir, &files);
                let _ = early_tx.send(NoteBook::from_read_cache(&files, convention));
                let notes = NoteBook::load_until(&files, convention, &counter, &stopping);
                if stopping.load(Ordering::Relaxed) {
                    return;
                }
                let snapshot = watch
                    .then(|| crate::watch::Snapshot::of_depth(&dir, depth).ok())
                    .flatten();
                let _ = tx.send(Loaded { notes, snapshot });
            });
        if spawned.is_err() {
            // Pas de fil : lecture sur place, plutôt que rien.
            let (tx, rx) = mpsc::channel();
            let notes = NoteBook::load_counting(&folder.files, convention, &done);
            let _ = tx.send(Loaded {
                notes,
                snapshot: None,
            });
            return Loading {
                done,
                total,
                result: rx,
                early: mpsc::channel().1,
                stop,
            };
        }
        Loading {
            done,
            total,
            result,
            early,
            stop,
        }
    }

    /// Images lues, sur le total.
    pub fn progress(&self) -> (usize, usize) {
        (
            self.done.load(Ordering::Relaxed).min(self.total),
            self.total,
        )
    }

    /// Le résultat, une fois la lecture finie.
    pub fn try_take(&self) -> Option<Loaded> {
        self.result.try_recv().ok()
    }

    /// Les notes gardées par la dernière lecture, une fois, dès qu'elles sont là : à
    /// montrer en attendant [`Loading::try_take`] ([`NoteBook::seed`]).
    pub fn try_take_early(&self) -> Option<NoteBook> {
        self.early.try_recv().ok()
    }
}

impl Folder {
    /// Vrai si aucun dossier n'est ouvert.
    pub fn is_none(&self) -> bool {
        self.dir.as_os_str().is_empty()
    }

    /// Images à afficher : filtre par type, puis filtre sur les notes.
    pub fn filtered(&self, kind: KindFilter, rule: &NotesRule) -> Groups {
        rule.filter(&self.notes)
            .apply(kind.apply(ungrouped(self.files.clone())))
    }
}

/// Résumé d'un dossier (issue n° 388) : de quoi il est fait, sur **tout** le dossier,
/// pas la vue filtrée (cliquer une ligne pour filtrer, plus tard, ne doit pas changer les
/// autres). Les développements (clones, copies, principaux montrés à part) sont comptés à
/// part des photos, par logiciel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Photos (sans les développements).
    pub photos: usize,
    /// Photos par extension (en majuscules), RAW d'abord, puis par nombre décroissant.
    pub types: Vec<TypeCount>,
    /// Paires RAW+JPEG (ou autre image plate) : même nom, même dossier.
    pub pairs: usize,
    /// Développements par logiciel, dans l'ordre de [`Engine::ALL`] (ceux qui en ont) :
    /// les photos qu'ils développent (ce que montre le filtre « développées dans ») et leur
    /// nombre (14/11/2026 : une photo et son JPEG regroupé, développés tous deux, font une
    /// photo montrée et deux développements ; les deux comptes affichés).
    pub developments: Vec<DevelopmentCount>,
    /// Photos qui ont au moins un développement d'un logiciel actif.
    pub developed: usize,
    /// Développements des logiciels actifs.
    pub developed_count: usize,
    /// Photos RAW (une paire regroupée en est une).
    pub raw_photos: usize,
    /// Photos RAW qu'aucun logiciel actif ne développe : seul LibRaw les rend, ce qui reste
    /// à développer (ligne « LibRaw » du résumé, 14/11/2026).
    pub libraw_only: usize,
    /// Images plates comptées comme photos (seules : sans le JPEG d'une paire regroupée).
    pub flat_photos: usize,
    /// Photos sans aucune note (ni étoile, ni drapeau, ni couleur).
    pub untouched: usize,
    /// Photos avec des étoiles.
    pub starred: usize,
    /// Photos acceptées.
    pub accepted: usize,
    /// Photos rejetées.
    pub rejected: usize,
    /// Photos avec au moins un libellé couleur.
    pub colored: usize,
    /// Photos par libellé couleur, dans l'ordre de [`crate::xmp::Color::ALL`] (celles qui
    /// en ont ; une photo à plusieurs couleurs compte pour chacune).
    pub colors: Vec<(crate::xmp::Color, usize)>,
    /// Images dont les notes sont en conflit (sources en désaccord).
    pub conflicts: usize,
}

/// Développements d'un logiciel ([`Summary::developments`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevelopmentCount {
    /// Logiciel.
    pub engine: Engine,
    /// Photos développées (montrées par le filtre, une vignette chacune).
    pub photos: usize,
    /// Développements (clones et copies compris).
    pub count: usize,
}

/// Nombre de photos d'une extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCount {
    /// Extension, en majuscules (« RAF », « JPG »).
    pub extension: String,
    /// RAW ou image plate.
    pub kind: media::MediaKind,
    /// Nombre de photos.
    pub count: usize,
}

impl Summary {
    /// Résumé de `files` : `notes` donne les notes d'une image, `engine_of` le logiciel
    /// d'un développement (`None` : une photo), `in_conflict` si ses notes sont en
    /// conflit, `photo_of` la photo d'une image (elle-même ; la photo d'un développement ;
    /// le RAW du JPEG d'une paire regroupée, #392 : une partie de la photo, pas une photo
    /// de plus), `active` si un logiciel compte dans le total des développées.
    pub fn of<'a>(
        files: &[MediaFile],
        notes: impl Fn(&Path) -> &'a crate::xmp::Notes,
        engine_of: impl Fn(&Path) -> Option<Engine>,
        in_conflict: impl Fn(&Path) -> bool,
        photo_of: impl Fn(&Path) -> PathBuf,
        active: impl Fn(Engine) -> bool,
    ) -> Summary {
        use crate::xmp::Flag;
        use std::collections::{HashMap, HashSet};
        let mut summary = Summary::default();
        let mut types: HashMap<(String, media::MediaKind), usize> = HashMap::new();
        let mut developments: HashMap<Engine, (HashSet<PathBuf>, usize)> = HashMap::new();
        let mut developed: HashSet<PathBuf> = HashSet::new();
        let mut raws: Vec<PathBuf> = Vec::new();
        let mut colors: HashMap<crate::xmp::Color, usize> = HashMap::new();
        for file in files {
            if let Some(engine) = engine_of(&file.path) {
                let photo = photo_of(&file.path);
                if active(engine) {
                    developed.insert(photo.clone());
                    summary.developed_count += 1;
                }
                let entry = developments.entry(engine).or_default();
                entry.0.insert(photo);
                entry.1 += 1;
                continue;
            }
            // Le JPEG d'une paire regroupée : compté avec sa photo (le RAW).
            if photo_of(&file.path) != file.path {
                continue;
            }
            summary.photos += 1;
            match file.kind {
                media::MediaKind::Raw => raws.push(file.path.clone()),
                media::MediaKind::Flat => summary.flat_photos += 1,
            }
            let extension = file
                .path
                .extension()
                .map(|e| e.to_string_lossy().to_uppercase())
                .unwrap_or_default();
            *types.entry((extension, file.kind)).or_default() += 1;
            let n = notes(&file.path);
            match n.flag {
                Flag::Accepted => summary.accepted += 1,
                Flag::Rejected => summary.rejected += 1,
                Flag::None => {}
            }
            if n.stars > 0 {
                summary.starred += 1;
            }
            if !n.colors.is_empty() {
                summary.colored += 1;
            }
            for &c in &n.colors {
                *colors.entry(c).or_default() += 1;
            }
            if n.stars == 0 && n.flag == Flag::None && n.colors.is_empty() {
                summary.untouched += 1;
            }
            if in_conflict(&file.path) {
                summary.conflicts += 1;
            }
        }
        summary.pairs = crate::pairs::camera_jpegs(files).len();
        summary.raw_photos = raws.len();
        summary.libraw_only = raws.iter().filter(|r| !developed.contains(*r)).count();
        let mut types: Vec<TypeCount> = types
            .into_iter()
            .map(|((extension, kind), count)| TypeCount {
                extension,
                kind,
                count,
            })
            .collect();
        types.sort_by(|a, b| {
            (
                a.kind != media::MediaKind::Raw,
                std::cmp::Reverse(a.count),
                &a.extension,
            )
                .cmp(&(
                    b.kind != media::MediaKind::Raw,
                    std::cmp::Reverse(b.count),
                    &b.extension,
                ))
        });
        summary.types = types;
        summary.colors = crate::xmp::Color::ALL
            .into_iter()
            .filter_map(|c| colors.get(&c).map(|&n| (c, n)))
            .collect();
        summary.developments = Engine::ALL
            .into_iter()
            .filter_map(|e| {
                developments
                    .get(&e)
                    .map(|(photos, count)| DevelopmentCount {
                        engine: e,
                        photos: photos.len(),
                        count: *count,
                    })
            })
            .collect();
        summary.developed = developed.len();
        summary
    }
}

impl Folder {
    /// Résumé du dossier ouvert ([`Summary`]), développements d'après le registre
    /// ([`crate::developments`]).
    pub fn summary(&self) -> Summary {
        Summary::of(
            &self.files,
            |p| self.notes.notes(p),
            |p| crate::developments::get(p).map(|d| d.engine),
            |p| self.notes.conflict(p).is_some(),
            |p| media::source(p).into_owned(),
            |_| true,
        )
    }
}

/// Fichier du choix « descendre dans les sous-dossiers », dans le dossier de données.
const SUBFOLDERS: &str = "subfolders";

/// Vrai si les sous-dossiers du dossier ouvert sont parcourus aussi (case du panneau des
/// dossiers, gardée d'une session à l'autre ; voir [`remember_subfolders`]).
pub fn subfolders(data: &Path) -> bool {
    std::fs::read_to_string(data.join(SUBFOLDERS)).is_ok_and(|t| t.trim() == "on")
}

/// Retient le choix « descendre dans les sous-dossiers ».
pub fn remember_subfolders(data: &Path, on: bool) -> io::Result<()> {
    std::fs::create_dir_all(data)?;
    std::fs::write(data.join(SUBFOLDERS), if on { "on\n" } else { "off\n" })
}

/// Mémorise `dir` comme dernier dossier ouvert (fichier `last-folder` du dossier de
/// données `data`, voir `EngineSettings::data_dir`), pour le rouvrir au prochain
/// lancement.
pub fn remember(data: &Path, dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(data)?;
    std::fs::write(data.join("last-folder"), path_bytes(dir))
}

/// Retient (ou oublie) qu'on était dans « Toutes les photos » en quittant (retour du
/// 23/11/2026 : `tri` se rouvrait sur le dernier vrai dossier) ; le dernier vrai dossier
/// reste celui de [`remember`], pour en revenir.
pub fn remember_all_photos(data: &Path, on: bool) -> io::Result<()> {
    let path = data.join("last-all-photos");
    if on {
        std::fs::create_dir_all(data)?;
        std::fs::write(path, b"1")
    } else {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// Vrai si l'on était dans « Toutes les photos » en quittant ([`remember_all_photos`]).
pub fn remembered_all_photos(data: &Path) -> bool {
    data.join("last-all-photos").is_file()
}

/// Dernier dossier ouvert ([`remember`]) dans le dossier de données `data`, s'il existe
/// toujours.
pub fn last(data: &Path) -> Option<PathBuf> {
    remembered(data).filter(|p| p.is_dir())
}

/// Dernier dossier ouvert ([`remember`]), qu'il existe ou non (disque débranché depuis :
/// l'interface le dit, et le rouvre quand il revient, issue n° 66).
pub fn remembered(data: &Path) -> Option<PathBuf> {
    let bytes = std::fs::read(data.join("last-folder")).ok()?;
    bytes_path(bytes)
}

/// Octets d'un chemin : bruts sous Unix (les noms non UTF-8 survivent), UTF-8 ailleurs.
#[cfg(unix)]
pub(crate) fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
pub(crate) fn path_bytes(path: &Path) -> Vec<u8> {
    path.to_string_lossy().into_owned().into_bytes()
}

#[cfg(unix)]
pub(crate) fn bytes_path(bytes: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

#[cfg(not(unix))]
pub(crate) fn bytes_path(bytes: Vec<u8>) -> Option<PathBuf> {
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_counts_types_pairs_developments_and_culling() {
        use crate::media::MediaKind::{Flat, Raw};
        use crate::xmp::{Color, Flag, Notes};
        let file = |p: &str, kind| MediaFile {
            path: PathBuf::from(p),
            kind,
        };
        let files = vec![
            file("/s/A.RAF", Raw),
            file("/s/A.JPG", Flat),
            file("/s/B.RAF", Raw),
            file("/s/C.RAF", Raw),
            file("/s/D.jpg", Flat),
            file("/s/E.NEF", Raw),
            file("/s/A@dt.RAF", Raw),
            file("/s/A@dt-01.RAF", Raw),
            file("/s/B@rr.RAF", Raw),
        ];
        let accepted = Notes {
            stars: 3,
            flag: Flag::Accepted,
            colors: Vec::new(),
        };
        let rejected = Notes {
            stars: 0,
            flag: Flag::Rejected,
            colors: Vec::new(),
        };
        let red = Notes {
            stars: 0,
            flag: Flag::None,
            colors: vec![Color::Red],
        };
        let empty = Notes::EMPTY;
        let summary = Summary::of(
            &files,
            |p| match p.to_str().unwrap() {
                "/s/A.RAF" => &accepted,
                "/s/B.RAF" => &rejected,
                "/s/C.RAF" => &red,
                _ => &empty,
            },
            |p| {
                let s = p.to_str().unwrap();
                if s.contains("@dt") {
                    Some(Engine::Darktable)
                } else if s.contains("@rr") {
                    Some(Engine::RapidRaw)
                } else {
                    None
                }
            },
            |p| p.ends_with("D.jpg"),
            |p| {
                // Les développements, d'après leur nom (`A@dt.RAF` → `A.RAF`).
                let s = p.to_str().unwrap();
                match s.find('@') {
                    Some(at) => PathBuf::from(format!("{}.RAF", &s[..at])),
                    None => p.to_path_buf(),
                }
            },
            |e| e == Engine::Darktable,
        );
        assert_eq!(summary.photos, 6, "sans les développements");
        let types: Vec<(&str, usize)> = summary
            .types
            .iter()
            .map(|t| (t.extension.as_str(), t.count))
            .collect();
        assert_eq!(types, [("RAF", 3), ("NEF", 1), ("JPG", 2)], "RAW d'abord");
        assert_eq!(summary.pairs, 1, "A.RAF + A.JPG");
        // Les photos développées, pas les développements : A a deux développements
        // darktable ; seul darktable compte au total (RapidRAW inactif ici).
        let counts: Vec<(Engine, usize, usize)> = summary
            .developments
            .iter()
            .map(|d| (d.engine, d.photos, d.count))
            .collect();
        assert_eq!(
            counts,
            [(Engine::Darktable, 1, 2), (Engine::RapidRaw, 1, 1)]
        );
        assert_eq!((summary.developed, summary.developed_count), (1, 2));
        assert_eq!(
            (summary.accepted, summary.rejected, summary.starred),
            (1, 1, 1)
        );
        assert_eq!(summary.untouched, 3, "A.JPG, D.jpg, E.NEF");
        assert_eq!(summary.colored, 1);
        assert_eq!(summary.colors, [(Color::Red, 1)]);
        assert_eq!(summary.conflicts, 1);
        // Paire regroupée (#392) : A.JPG fait partie de la photo A.RAF ; plus une photo de
        // plus, ni un JPG, ni une photo sans note.
        let grouped = Summary::of(
            &files,
            |_| &empty,
            |p| {
                p.to_str()
                    .unwrap()
                    .contains('@')
                    .then_some(Engine::Darktable)
            },
            |_| false,
            |p| match p.to_str().unwrap() {
                "/s/A.JPG" => PathBuf::from("/s/A.RAF"),
                s if s.contains('@') => {
                    PathBuf::from(format!("{}.RAF", &s[..s.find('@').unwrap()]))
                }
                _ => p.to_path_buf(),
            },
            |_| true,
        );
        assert_eq!(grouped.photos, 5);
        let types: Vec<(&str, usize)> = grouped
            .types
            .iter()
            .map(|t| (t.extension.as_str(), t.count))
            .collect();
        assert_eq!(types, [("RAF", 3), ("NEF", 1), ("JPG", 1)], "D.jpg seul");
        assert_eq!(grouped.pairs, 1);
        assert_eq!(grouped.untouched, 5);
        // A et B ont des développements (B@rr compté ici comme darktable).
        assert_eq!(grouped.developed, 2);
        // Photos RAW (A, B, C, E) ; seules C et E ne sont développées que par LibRaw ;
        // D.jpg est la seule image plate.
        assert_eq!(
            (grouped.raw_photos, grouped.libraw_only, grouped.flat_photos),
            (4, 2, 1)
        );
    }

    #[test]
    fn a_folder_lists_at_once_and_reads_its_notes_in_the_background() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("A.jpg");
        image::RgbImage::new(2, 2).save(&image).unwrap();
        let notes = crate::xmp::Notes {
            stars: 4,
            ..Default::default()
        };
        crate::xmp::write(&image, &notes, Convention::Darktable).unwrap();
        let mut folder = Folder::scan(dir.path(), 1, Convention::Darktable).unwrap();
        assert_eq!(folder.files.len(), 1);
        assert!(folder.notes.is_pending());
        assert_eq!(folder.notes.notes(&image).stars, 0, "pas encore lues");
        let loading = Loading::start(&folder, 1, true);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let loaded = loop {
            if let Some(loaded) = loading.try_take() {
                break loaded;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(loading.progress(), (1, 1));
        assert!(loaded.snapshot.is_some(), "état pour la surveillance");
        folder.notes.adopt(loaded.notes);
        assert_eq!(folder.notes.notes(&image).stars, 4);
        assert!(!folder.notes.is_pending());
    }

    #[test]
    fn all_photos_leaves_out_folders_taken_out() {
        // 26/11/2026 : les dossiers sortis, sous-dossiers compris.
        let settings = crate::index::IndexSettings {
            all_photos_except: vec!["/photos/vieux".into()],
            ..Default::default()
        };
        let filter = AllPhotosFilter::of(&settings);
        assert!(filter.keeps(Path::new("/photos/2026/A.RAF")));
        assert!(
            !filter.keeps(Path::new("/photos/vieux/2001/A.JPG")),
            "sorti, sous-dossiers compris"
        );
        assert_eq!(
            filter.excluding(Path::new("/photos/vieux/2001")),
            Some(Path::new("/photos/vieux"))
        );
        // Sortir un dossier couvre ses sous-dossiers déjà sortis ; le remettre retire
        // aussi le parent qui le sortait.
        let except = vec!["/photos/vieux/2001".to_string()];
        let out = all_photos_except_toggled(&except, Path::new("/photos/vieux"), true);
        assert_eq!(out, ["/photos/vieux"]);
        let back = all_photos_except_toggled(&out, Path::new("/photos/vieux/2001"), false);
        assert!(back.is_empty());
    }

    #[test]
    fn all_photos_is_remembered_beside_the_last_folder() {
        let data = tempfile::tempdir().unwrap();
        assert!(!remembered_all_photos(data.path()));
        remember_all_photos(data.path(), true).unwrap();
        assert!(remembered_all_photos(data.path()));
        remember_all_photos(data.path(), false).unwrap();
        remember_all_photos(data.path(), false).unwrap();
        assert!(!remembered_all_photos(data.path()));
    }

    #[test]
    fn last_folder_is_remembered_if_it_still_exists() {
        let data = tempfile::tempdir().unwrap();
        let photos = tempfile::tempdir().unwrap();
        assert_eq!(last(data.path()), None);
        remember(data.path(), photos.path()).unwrap();
        assert_eq!(last(data.path()).as_deref(), Some(photos.path()));
        let gone = photos.path().to_path_buf();
        drop(photos);
        assert_eq!(last(data.path()), None, "dossier disparu : rien");
        assert_eq!(remembered(data.path()), Some(gone), "mais toujours retenu");
    }

    #[test]
    fn subfolders_are_listed_on_demand_and_the_choice_is_kept() {
        let data = tempfile::tempdir().unwrap();
        let photos = tempfile::tempdir().unwrap();
        let p = photos.path();
        for d in ["2026/jour 1", "2026/.cache", "a/b/c"] {
            std::fs::create_dir_all(p.join(d)).unwrap();
        }
        for f in [
            "x.jpg",
            "2026/jour 1/y.jpg",
            "2026/.cache/z.jpg",
            "a/b/c/w.jpg",
        ] {
            std::fs::write(p.join(f), b"").unwrap();
        }
        let names = |depth| {
            let folder = Folder::open(p, depth, Convention::Darktable).unwrap();
            folder
                .files
                .iter()
                .map(|f| f.path.strip_prefix(p).unwrap().to_path_buf())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(1), [PathBuf::from("x.jpg")]);
        assert_eq!(
            names(3),
            [PathBuf::from("2026/jour 1/y.jpg"), PathBuf::from("x.jpg")],
            "dossiers cachés écartés, 3 niveaux au plus"
        );
        assert!(!subfolders(data.path()), "pas encore choisi : non");
        remember_subfolders(data.path(), true).unwrap();
        assert!(subfolders(data.path()));
        remember_subfolders(data.path(), false).unwrap();
        assert!(!subfolders(data.path()));
    }

    #[test]
    fn default_is_no_folder() {
        let folder = Folder::default();
        assert!(folder.is_none());
        assert!(
            folder
                .filtered(KindFilter::All, &NotesRule::default())
                .is_empty()
        );
    }
}
