//! Notes et versions posées hors ligne (#640, étape 3) : un journal, rejoué au retour du
//! disque.
//!
//! Sur une photo hors ligne ([`crate::offline`]), les notes (étoiles, drapeau, couleurs)
//! et les versions (`tri:Versions`, [`crate::versions`]) ne peuvent pas s'écrire dans son
//! sidecar, absent. Elles vont dans un journal du dossier
//! de données (`offline-notes.json`), qui retient pour chaque photo ses notes **d'avant**
//! (celles connues au moment de la première note hors ligne) et ses notes **d'après** (la
//! dernière posée). Elles s'affichent aussitôt, et survivent à un redémarrage.
//!
//! Au retour du disque, chaque photo est fusionnée **champ par champ** ([`merge`], même
//! principe que [`crate::reconcile`]) entre ses notes d'avant, celles posées hors ligne,
//! et celles trouvées sur le disque (changées ailleurs entre-temps, dans darktable…) :
//! un champ changé d'un seul côté est adopté ; changé des deux côtés différemment, c'est
//! un **conflit**, à trancher par l'utilisateur : jamais écraser un travail fait ailleurs.
//!
//! Les versions se jugent en bloc (la liste de la photo) : changées seulement hors ligne,
//! elles sont écrites ; changées aussi ailleurs, c'est un conflit. La liste connue d'une
//! photo hors ligne vient de l'index ([`seed_versions`]) ; lire ou écrire ses versions passe
//! par ici ([`offline_versions`], [`record_offline_versions`]), sans toucher au disque.
//!
//! Voir `doc/en/offline.md`.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Serialize};

use crate::reconcile::Field;
use crate::xmp::{Color, Flag, Notes};

/// Fichier du journal, dans le dossier de données.
const FILE: &str = "offline-notes.json";

/// Notes, sous la forme gardée dans le journal.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    #[serde(default)]
    stars: u8,
    #[serde(default)]
    flag: Flag,
    #[serde(default)]
    colors: Vec<Color>,
}

impl From<&Notes> for Stored {
    fn from(n: &Notes) -> Self {
        Stored {
            stars: n.stars,
            flag: n.flag,
            colors: n.colors.clone(),
        }
    }
}

impl From<&Stored> for Notes {
    fn from(s: &Stored) -> Self {
        let mut n = Notes::default();
        n.set_stars(s.stars);
        n.flag = s.flag;
        n.colors = s.colors.clone();
        n
    }
}

/// Une liste changée hors ligne : avant, après.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct ListChange {
    before: Vec<String>,
    after: Vec<String>,
}

/// Une photo notée hors ligne, ou dont les versions ont changé.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    #[serde(default)]
    before: Stored,
    #[serde(default)]
    after: Stored,
    /// Date de la dernière modification (secondes depuis 1970).
    #[serde(default)]
    at: u64,
    /// Versions changées (`tri:Versions`, liste brute du sidecar).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    versions: Option<ListChange>,
}

impl Entry {
    /// Rien à écrire.
    fn is_empty(&self) -> bool {
        self.before == self.after && self.versions.is_none()
    }
}

/// Une photo modifiée hors ligne : ses notes d'avant, celles posées, ses versions, et
/// quand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    /// La photo.
    pub path: PathBuf,
    /// Ses notes connues avant la première note hors ligne.
    pub before: Notes,
    /// Les notes posées hors ligne (la dernière fois) ; égales à `before` si seules les
    /// versions ont changé.
    pub after: Notes,
    /// Date de la dernière modification (secondes depuis 1970).
    pub at: u64,
    /// Versions changées : la liste d'avant, celle d'après.
    pub versions: Option<(Vec<String>, Vec<String>)>,
}

impl Pending {
    /// Ses notes ont changé hors ligne.
    pub fn notes_changed(&self) -> bool {
        self.before != self.after
    }
}

/// Le journal des notes posées hors ligne.
#[derive(Debug, Default)]
pub struct Journal {
    file: Option<PathBuf>,
    entries: BTreeMap<PathBuf, Entry>,
    /// Le fichier existe mais ne s'est pas lu : rien n'y est écrit (son erreur).
    unreadable: Option<String>,
}

impl Journal {
    /// Le journal du dossier de données `data` (vide s'il n'existe pas ou est illisible).
    pub fn open(data: &Path) -> Journal {
        let file = data.join(FILE);
        // Illisible n'est pas vide (revue du 14/12/2026 : le journal repartait de zéro et
        // son premier enregistrement effaçait les notes hors ligne en attente). Abîmé : mis
        // de côté (`….bad`) ; illisible : plus rien n'y est écrit ([`Journal::save`]).
        let (entries, unreadable) = match std::fs::read_to_string(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (BTreeMap::new(), None),
            Err(e) => (BTreeMap::new(), Some(e.to_string())),
            Ok(text) => match serde_json::from_str(&text) {
                Ok(entries) => (entries, None),
                Err(e) => {
                    let aside = file.with_extension("json.bad");
                    crate::log::warning(
                        "offline",
                        &format!("journal unreadable ({e}), kept aside"),
                        &aside.to_string_lossy(),
                    );
                    let _ = std::fs::rename(&file, &aside);
                    (BTreeMap::new(), None)
                }
            },
        };
        Journal {
            file: Some(file),
            entries,
            unreadable,
        }
    }

    /// Retient que `path`, dont les notes étaient `before`, porte désormais `after`. Les
    /// notes d'avant d'une photo déjà notée hors ligne restent les premières ; revenue à
    /// elles, la photo sort du journal (rien à écrire). `at` : maintenant, en secondes.
    pub fn record(&mut self, path: &Path, before: &Notes, after: &Notes, at: u64) {
        let entry = self
            .entries
            .entry(path.to_path_buf())
            .or_insert_with(|| Entry {
                before: Stored::from(before),
                after: Stored::from(before),
                ..Entry::default()
            });
        // Seules les versions avaient changé : les notes d'avant sont celles-ci.
        if entry.before == entry.after {
            entry.before = Stored::from(before);
        }
        entry.after = Stored::from(after);
        entry.at = at;
        if entry.is_empty() {
            self.entries.remove(path);
        }
    }

    /// Retient que les versions de `path` (liste brute `tri:Versions`), qui étaient
    /// `before`, sont désormais `after`. Comme les notes : la liste d'avant reste la
    /// première, et revenue à elle, rien à écrire.
    pub fn record_versions(&mut self, path: &Path, before: &[String], after: &[String], at: u64) {
        let entry = self.entries.entry(path.to_path_buf()).or_default();
        let first = entry
            .versions
            .take()
            .map_or_else(|| before.to_vec(), |v| v.before);
        entry.versions = (first != after).then(|| ListChange {
            before: first,
            after: after.to_vec(),
        });
        entry.at = at;
        if entry.is_empty() {
            self.entries.remove(path);
        }
    }

    /// Les notes posées hors ligne de `path`, s'il y en a.
    pub fn after(&self, path: &Path) -> Option<Notes> {
        self.entries
            .get(path)
            .filter(|e| e.before != e.after)
            .map(|e| Notes::from(&e.after))
    }

    /// Les versions posées hors ligne de `path` (liste brute), s'il y en a.
    pub fn versions_after(&self, path: &Path) -> Option<Vec<String>> {
        self.entries
            .get(path)
            .and_then(|e| e.versions.as_ref())
            .map(|v| v.after.clone())
    }

    /// Les photos notées hors ligne sous `dir` (tous niveaux), dans l'ordre des chemins.
    pub fn under(&self, dir: &Path) -> Vec<Pending> {
        self.entries
            .iter()
            .filter(|(p, _)| p.starts_with(dir))
            .map(|(path, e)| Pending {
                path: path.clone(),
                before: Notes::from(&e.before),
                after: Notes::from(&e.after),
                at: e.at,
                versions: e
                    .versions
                    .as_ref()
                    .map(|v| (v.before.clone(), v.after.clone())),
            })
            .collect()
    }

    /// Nombre de photos modifiées hors ligne.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Vrai si le journal est vide.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Retire `paths` du journal (écrites, ou abandonnées).
    pub fn remove<'a>(&mut self, paths: impl IntoIterator<Item = &'a Path>) {
        for path in paths {
            self.entries.remove(path);
        }
    }

    /// Écrit le journal (supprimé s'il est vide), d'un coup.
    pub fn save(&self) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if let Some(error) = &self.unreadable {
            return Err(io::Error::other(error.clone()));
        }
        if self.entries.is_empty() {
            return match std::fs::remove_file(file) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(&self.entries).map_err(io::Error::other)?;
        crate::store::write_atomic(file, text.as_bytes())
    }
}

/// Fusion d'une photo notée hors ligne, champ par champ : `before` (avant le départ),
/// `offline` (posées hors ligne), `disk` (trouvées sur le disque au retour). Rend les
/// notes fusionnées, et les champs en conflit (changés des deux côtés, différemment), qui
/// gardent là la valeur du disque.
pub fn merge(before: &Notes, offline: &Notes, disk: &Notes) -> (Notes, Vec<Field>) {
    let mut merged = disk.clone();
    let mut conflicts = Vec::new();
    for field in Field::ALL {
        let here = !field.same(before, offline);
        let there = !field.same(before, disk);
        match (here, there) {
            (true, false) => field.copy(offline, &mut merged),
            (true, true) if !field.same(offline, disk) => conflicts.push(field),
            _ => {}
        }
    }
    (merged, conflicts)
}

/// Une photo notée hors ligne, à son retour : ce qui est sur le disque, et la fusion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Return {
    /// La photo et ses notes posées hors ligne.
    pub pending: Pending,
    /// Ses notes sur le disque maintenant ; `None` : illisibles (raison dans `error`).
    pub disk: Option<Notes>,
    /// Les notes fusionnées ([`merge`]) : à écrire.
    pub merged: Notes,
    /// Les champs en conflit : à trancher (sinon, la valeur du disque reste).
    pub conflicts: Vec<Field>,
    /// Photo illisible, ou en conflit entre ses propres sources (#368) : rien à écrire
    /// tant que ce n'est pas réglé.
    pub error: Option<String>,
    /// Ses versions sur le disque maintenant, si elles ont changé hors ligne.
    pub versions_disk: Option<Vec<String>>,
    /// Les versions à écrire : celles d'après, si le disque n'a pas changé depuis le
    /// départ ; `None` s'il n'y a rien à écrire (ou un conflit).
    pub versions_merged: Option<Vec<String>>,
    /// Versions changées hors ligne et ailleurs, différemment : à trancher (sinon, celles
    /// du disque restent).
    pub versions_conflict: bool,
}

/// Lit sur le disque les notes actuelles des photos `pending` (revenues), et fusionne
/// chacune ([`merge`]). À faire hors du fil de l'interface (un accès par sidecar).
pub fn prepare(pending: Vec<Pending>, convention: crate::xmp::Convention) -> Vec<Return> {
    let book = crate::notes::NoteBook::load(pending.iter().map(|p| p.path.as_path()), convention);
    pending
        .into_iter()
        .map(|pending| {
            let error = book.error(&pending.path).map(str::to_string).or_else(|| {
                book.conflict(&pending.path)
                    .map(|_| crate::t!("notes-conflict"))
            });
            let disk = error.is_none().then(|| book.notes(&pending.path).clone());
            let (merged, conflicts) = match &disk {
                Some(disk) => merge(&pending.before, &pending.after, disk),
                None => (pending.after.clone(), Vec::new()),
            };
            let (mut versions_disk, mut versions_merged, mut versions_conflict) =
                (None, None, false);
            let mut error = error;
            if let Some((before, after)) = &pending.versions {
                match crate::xmp::read_list_of(&pending.path, crate::xmp::VERSIONS) {
                    Ok(now) => {
                        if &now == before {
                            versions_merged = Some(after.clone());
                        } else if &now != after {
                            versions_conflict = true;
                        }
                        versions_disk = Some(now);
                    }
                    Err(e) => {
                        error.get_or_insert(e.to_string());
                    }
                }
            }
            Return {
                pending,
                disk,
                merged,
                conflicts,
                error,
                versions_disk,
                versions_merged,
                versions_conflict,
            }
        })
        .collect()
}

/// Bilan d'une écriture ([`write`]) : les photos écrites, et les échecs avec leur raison.
pub type Written = (Vec<PathBuf>, Vec<(PathBuf, String)>);

/// Écrit les notes `notes` de chaque photo dans ses sidecars, comme une note posée dans
/// `tri` (la paire RAW+JPEG suit). Rend les photos écrites et les échecs. Les versions :
/// [`write_all`].
pub fn write(items: &[(PathBuf, Notes)], convention: crate::xmp::Convention) -> Written {
    let mut book = crate::notes::NoteBook::load(items.iter().map(|(p, _)| p.as_path()), convention);
    let (mut written, mut failed) = (Vec::new(), Vec::new());
    for (path, notes) in items {
        let notes = notes.clone();
        match book.edit(path, |n| *n = notes) {
            Ok(_) => written.push(path.clone()),
            Err(e) => failed.push((path.clone(), e.to_string())),
        }
    }
    (written, failed)
}

/// Écrit les notes `notes` ([`write`]) et les versions `versions` (liste brute
/// `tri:Versions`) des photos revenues. Une photo n'est écrite que si tout ce qui la
/// concerne l'est ; sinon, elle est dans les échecs (et reste dans le journal).
pub fn write_all(
    notes: &[(PathBuf, Notes)],
    versions: &[(PathBuf, Vec<String>)],
    convention: crate::xmp::Convention,
) -> Written {
    let (mut written, mut failed) = write(notes, convention);
    for (path, items) in versions {
        match crate::xmp::write_list(path, crate::xmp::VERSIONS, items, convention) {
            Ok(_) => written.push(path.clone()),
            Err(e) => failed.push((path.clone(), e.to_string())),
        }
    }
    written.sort();
    written.dedup();
    written.retain(|p| !failed.iter().any(|(f, _)| f == p));
    (written, failed)
}

/// Listes `tri:Versions` connues des images hors ligne (#640), par clé
/// ([`versions_key`]) : tirées de l'index à l'ouverture du dossier, puis changées ici ;
/// avec le dossier de données de leur journal.
static KNOWN_VERSIONS: LazyLock<Mutex<HashMap<PathBuf, KnownList>>> =
    LazyLock::new(Default::default);

/// Une liste connue hors ligne : le dossier de données de son journal, et la liste.
type KnownList = (PathBuf, Vec<String>);

/// La clé des versions de `image` : la photo pour son développement darktable principal,
/// qui partage son sidecar (et sa liste, [`crate::versions::read`] fait le tri) ; l'image
/// elle-même sinon.
pub fn versions_key(image: &Path) -> PathBuf {
    use crate::developments::Copy;
    match crate::developments::get(image) {
        Some(d) if d.engine == crate::develop::Engine::Darktable && d.copy == Copy::Main => d.photo,
        _ => image.to_path_buf(),
    }
}

/// Retient les listes `tri:Versions` des images d'un dossier hors ligne (par
/// [`versions_key`] ; vides comprises : une image connue hors ligne peut en recevoir) ;
/// leurs modifications iront dans le journal du dossier de données `data`.
pub fn seed_versions(data: &Path, known: impl IntoIterator<Item = (PathBuf, Vec<String>)>) {
    if let Ok(mut map) = KNOWN_VERSIONS.lock() {
        map.extend(known.into_iter().map(|(k, l)| (k, (data.to_path_buf(), l))));
    }
}

/// La liste `tri:Versions` de `image` si elle est hors ligne (connue de [`seed_versions`],
/// sa photo absente) ; `None` : à lire sur le disque.
pub fn offline_versions(image: &Path) -> Option<Vec<String>> {
    let key = versions_key(image);
    let (_, list) = KNOWN_VERSIONS.lock().ok()?.get(&key).cloned()?;
    (!crate::media::source(&key).exists()).then_some(list)
}

/// Les versions de `image`, hors ligne ([`offline_versions`]), deviennent `items` : dans
/// le journal du dossier de données, écrites au retour du disque.
pub fn record_offline_versions(image: &Path, items: &[String]) -> io::Result<()> {
    let key = versions_key(image);
    let (data, before) = KNOWN_VERSIONS
        .lock()
        .ok()
        .and_then(|m| m.get(&key).cloned())
        .ok_or_else(|| io::Error::other("not an offline photo"))?;
    let mut journal = Journal::open(&data);
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    journal.record_versions(&key, &before, items, at);
    journal.save()?;
    if let Ok(mut map) = KNOWN_VERSIONS.lock() {
        map.insert(key, (data, items.to_vec()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(stars: u8, flag: Flag, colors: &[Color]) -> Notes {
        Notes {
            stars,
            flag,
            colors: colors.to_vec(),
        }
    }

    #[test]
    fn the_journal_keeps_the_first_before_and_the_last_after() {
        let data = tempfile::tempdir().unwrap();
        let photo = Path::new("/nas/2026/a.RAF");
        let mut journal = Journal::open(data.path());
        let zero = Notes::default();
        let three = notes(3, Flag::None, &[]);
        let four = notes(4, Flag::None, &[]);
        journal.record(photo, &zero, &three, 1);
        journal.record(photo, &three, &four, 2);
        journal.save().unwrap();
        let journal = Journal::open(data.path());
        let pending = journal.under(Path::new("/nas"));
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].before, zero, "les notes d'avant le départ");
        assert_eq!(pending[0].after, four);
        assert_eq!(pending[0].at, 2);
        assert!(journal.under(Path::new("/autre")).is_empty());
        // Revenue à ses notes d'avant : plus rien à écrire.
        let mut journal = journal;
        journal.record(photo, &four, &zero, 3);
        assert!(journal.is_empty());
        journal.save().unwrap();
        assert!(!data.path().join(FILE).exists(), "fichier supprimé");
    }

    #[test]
    fn an_unreadable_journal_is_never_overwritten() {
        // Revue du 14/12/2026 : un journal illisible repartait de zéro, et son premier
        // enregistrement effaçait les notes hors ligne en attente.
        let data = tempfile::tempdir().unwrap();
        let file = data.path().join(FILE);
        let photo = Path::new("/nas/2026/a.RAF");
        let three = notes(3, Flag::None, &[]);
        // Abîmé : mis de côté, le journal repart et s'enregistre.
        std::fs::write(&file, b"{ pas du json").unwrap();
        let mut journal = Journal::open(data.path());
        assert!(journal.is_empty());
        let aside = file.with_extension("json.bad");
        assert_eq!(std::fs::read(&aside).unwrap(), b"{ pas du json");
        journal.record(photo, &Notes::default(), &three, 1);
        journal.save().unwrap();
        assert_eq!(Journal::open(data.path()).under(Path::new("/nas")).len(), 1);
        // Illisible (un dossier à sa place) : rien n'y est écrit, l'erreur est dite.
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        let mut journal = Journal::open(data.path());
        journal.record(photo, &Notes::default(), &three, 2);
        assert!(journal.save().is_err());
        assert!(file.is_dir(), "laissé tel quel");
        // Aucun fichier temporaire laissé.
        let left: Vec<_> = std::fs::read_dir(data.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp") || n.ends_with(".part"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn returned_photos_are_merged_with_their_disk_notes_and_written() {
        use crate::xmp::Convention;
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.jpg"), dir.path().join("b.jpg"));
        for p in [&a, &b] {
            image::RgbImage::new(8, 8).save(p).unwrap();
        }
        // b : notée ailleurs pendant l'absence (2 étoiles), hors ligne aussi (4) : conflit.
        let (written, failed) = write(
            &[(b.clone(), notes(2, Flag::None, &[]))],
            Convention::Darktable,
        );
        assert_eq!((written.len(), failed.len()), (1, 0));
        let pending = |path: &Path, stars| Pending {
            path: path.to_path_buf(),
            before: Notes::default(),
            after: notes(stars, Flag::None, &[]),
            at: 1,
            versions: None,
        };
        let back = prepare(vec![pending(&a, 3), pending(&b, 4)], Convention::Darktable);
        assert_eq!(back[0].merged.stars, 3);
        assert!(back[0].conflicts.is_empty());
        assert_eq!(back[1].conflicts, [Field::Stars]);
        assert_eq!(back[1].disk.as_ref().map(|n| n.stars), Some(2));
        // Écrite : relue sur le disque.
        write(
            &[(a.clone(), back[0].merged.clone())],
            Convention::Darktable,
        );
        let again = prepare(vec![pending(&a, 3)], Convention::Darktable);
        assert_eq!(again[0].disk.as_ref().map(|n| n.stars), Some(3));
    }

    #[test]
    fn versions_and_notes_share_an_entry_each_with_its_own_before() {
        let data = tempfile::tempdir().unwrap();
        let photo = Path::new("/nas/2026/a.RAF");
        let mut journal = Journal::open(data.path());
        let (v0, v1, v2) = (vec![], vec!["a".to_string()], vec!["a".into(), "b".into()]);
        journal.record_versions(photo, &v0, &v1, 1);
        journal.record_versions(photo, &v1, &v2, 2);
        assert_eq!(journal.versions_after(photo), Some(v2.clone()));
        assert_eq!(journal.after(photo), None, "notes pas changées");
        // Notée ensuite : ses notes d'avant sont celles d'alors.
        let three = notes(3, Flag::None, &[]);
        let five = notes(5, Flag::None, &[]);
        journal.record(photo, &three, &five, 3);
        let pending = journal.under(Path::new("/nas"));
        assert_eq!(pending[0].before, three);
        assert_eq!(pending[0].versions, Some((v0.clone(), v2)));
        // Versions revenues à celles d'avant : les notes restent à écrire.
        journal.record_versions(photo, &v1, &v0, 4);
        assert_eq!(journal.versions_after(photo), None);
        assert_eq!(journal.after(photo), Some(five.clone()));
        journal.record(photo, &five, &three, 5);
        assert!(journal.is_empty());
    }

    #[test]
    fn a_field_changed_on_one_side_is_taken_on_both_a_conflict() {
        let before = notes(2, Flag::None, &[]);
        // Étoiles hors ligne, drapeau ailleurs : les deux.
        let offline = notes(4, Flag::None, &[]);
        let disk = notes(2, Flag::Accepted, &[]);
        let (merged, conflicts) = merge(&before, &offline, &disk);
        assert_eq!(merged, notes(4, Flag::Accepted, &[]));
        assert!(conflicts.is_empty());
        // Étoiles changées des deux côtés, différemment : conflit, le disque gardé.
        let disk = notes(5, Flag::None, &[]);
        let (merged, conflicts) = merge(&before, &offline, &disk);
        assert_eq!(conflicts, [Field::Stars]);
        assert_eq!(merged.stars, 5);
        // Des deux côtés, de la même façon : pas un conflit.
        let (merged, conflicts) = merge(&before, &offline, &offline);
        assert_eq!(merged, offline);
        assert!(conflicts.is_empty());
    }
}
