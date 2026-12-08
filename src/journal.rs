//! Notes posées hors ligne (#640, étape 3) : un journal, rejoué au retour du disque.
//!
//! Sur une photo hors ligne ([`crate::offline`]), les notes (étoiles, drapeau, couleurs)
//! ne peuvent pas s'écrire dans son sidecar, absent. Elles vont dans un journal du dossier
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
//! Voir `doc/en/offline.md`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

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

/// Une photo notée hors ligne.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    before: Stored,
    after: Stored,
    /// Date de la dernière note posée (secondes depuis 1970).
    #[serde(default)]
    at: u64,
}

/// Une photo notée hors ligne : ses notes d'avant, celles posées, et quand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    /// La photo.
    pub path: PathBuf,
    /// Ses notes connues avant la première note hors ligne.
    pub before: Notes,
    /// Les notes posées hors ligne (la dernière fois).
    pub after: Notes,
    /// Date de la dernière note posée (secondes depuis 1970).
    pub at: u64,
}

/// Le journal des notes posées hors ligne.
#[derive(Debug, Default)]
pub struct Journal {
    file: Option<PathBuf>,
    entries: BTreeMap<PathBuf, Entry>,
}

impl Journal {
    /// Le journal du dossier de données `data` (vide s'il n'existe pas ou est illisible).
    pub fn open(data: &Path) -> Journal {
        let file = data.join(FILE);
        let entries = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Journal {
            file: Some(file),
            entries,
        }
    }

    /// Retient que `path`, dont les notes étaient `before`, porte désormais `after`. Les
    /// notes d'avant d'une photo déjà notée hors ligne restent les premières ; revenue à
    /// elles, la photo sort du journal (rien à écrire). `at` : maintenant, en secondes.
    pub fn record(&mut self, path: &Path, before: &Notes, after: &Notes, at: u64) {
        let before = match self.entries.get(path) {
            Some(known) => Notes::from(&known.before),
            None => before.clone(),
        };
        if &before == after {
            self.entries.remove(path);
            return;
        }
        self.entries.insert(
            path.to_path_buf(),
            Entry {
                before: Stored::from(&before),
                after: Stored::from(after),
                at,
            },
        );
    }

    /// Les notes posées hors ligne de `path`, s'il y en a.
    pub fn after(&self, path: &Path) -> Option<Notes> {
        self.entries.get(path).map(|e| Notes::from(&e.after))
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
            })
            .collect()
    }

    /// Nombre de photos notées hors ligne.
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
        let partial = file.with_extension("json.part");
        std::fs::write(&partial, text)?;
        std::fs::rename(&partial, file)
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
            Return {
                pending,
                disk,
                merged,
                conflicts,
                error,
            }
        })
        .collect()
}

/// Bilan d'une écriture ([`write`]) : les photos écrites, et les échecs avec leur raison.
pub type Written = (Vec<PathBuf>, Vec<(PathBuf, String)>);

/// Écrit les notes `notes` de chaque photo dans ses sidecars, comme une note posée dans
/// `tri` (la paire RAW+JPEG suit). Rend les photos écrites et les échecs.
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
