//! Dossiers **disponibles hors ligne** (#640, étape 1 : parcours en lecture seule).
//!
//! L'utilisateur marque un emplacement ou un dossier (clic droit) ; ses sous-dossiers
//! suivent. Quand son disque n'est pas là (NAS pas monté, disque débranché), il reste
//! dans le panneau des dossiers, et s'ouvre quand même : la liste vient de l'index
//! ([`crate::index`], chaque photo vue avec sa taille, sa date et ses notes), les
//! vignettes et aperçus du cache (leurs clés se calculent avec les relevés connus,
//! [`crate::cache::seed_stamps`]). Rien de ce qui demande le fichier lui-même : rendu RAW,
//! 100 %, analyses nouvelles, notes, actions sur les fichiers.
//!
//! Le ménage du cache ([`crate::purge`]) ne touche jamais aux dossiers marqués.
//!
//! Les marques : un fichier `offline` du dossier de données, un chemin par ligne. Voir
//! `doc/en/offline.md`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Fichier des marques, dans le dossier de données.
const FILE: &str = "offline";

/// Dossiers marqués « disponible hors ligne », dans l'ordre où ils l'ont été, absents
/// compris.
pub fn marked(data: &Path) -> Vec<PathBuf> {
    fs::read_to_string(data.join(FILE))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(PathBuf::from)
        .collect()
}

/// Marque `dir` (`on`) ou retire sa marque. Une marque dans un dossier déjà marqué ne sert
/// à rien (il est couvert) : pas ajoutée ; une marque au-dessus d'autres les remplace.
/// Renvoie les marques.
pub fn set_marked(data: &Path, dir: &Path, on: bool) -> io::Result<Vec<PathBuf>> {
    let mut list = marked(data);
    if on {
        if covering(&list, dir).is_none() {
            list.retain(|m| !m.starts_with(dir));
            list.push(dir.to_path_buf());
        }
    } else {
        list.retain(|m| m != dir);
    }
    let text: String = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned() + "\n")
        .collect();
    fs::create_dir_all(data)?;
    fs::write(data.join(FILE), text)?;
    Ok(list)
}

/// La marque qui couvre `path` (lui-même ou un dossier au-dessus), s'il y en a une.
pub fn covering<'a>(marks: &'a [PathBuf], path: &Path) -> Option<&'a Path> {
    marks
        .iter()
        .filter(|m| path.starts_with(m))
        .max_by_key(|m| m.components().count())
        .map(PathBuf::as_path)
}

/// Vrai si le dossier `dir` est absent sans avoir disparu : il n'existe pas et son volume
/// non plus ([`crate::purge::gone`] faux : disque débranché, partage pas monté), ou c'est
/// un point de montage vide (NFS pas monté). Un dossier supprimé d'un disque présent n'est
/// pas absent : il a disparu.
pub fn is_absent(dir: &Path) -> bool {
    match dir.try_exists() {
        Ok(false) => !crate::purge::gone(dir),
        Ok(true) => fs::read_dir(dir).is_ok_and(|mut e| e.next().is_none()),
        Err(_) => true,
    }
}

/// Vrai si `dir` est marqué (lui ou au-dessus) **et** absent : à lire dans l'index.
pub fn is_offline(marks: &[PathBuf], dir: &Path) -> bool {
    let Some(mark) = covering(marks, dir) else {
        return false;
    };
    // Le dossier marqué absent suffit ; sinon le dossier lui-même (un sous-dossier vide
    // d'un disque présent n'est pas hors ligne).
    is_absent(mark) || (dir != mark && !dir.exists() && !crate::purge::gone(dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_cover_their_subfolders_and_are_kept_in_the_data_folder() {
        let data = tempfile::tempdir().unwrap();
        let data = data.path();
        assert!(marked(data).is_empty());
        let nas = Path::new("/Volumes/NAS/Photos");
        set_marked(data, &nas.join("2026"), true).unwrap();
        // Au-dessus : remplace celle de dessous.
        let list = set_marked(data, nas, true).unwrap();
        assert_eq!(list, [nas.to_path_buf()]);
        // Dessous une marque : rien de plus.
        assert_eq!(set_marked(data, &nas.join("2025"), true).unwrap().len(), 1);
        assert_eq!(marked(data), [nas.to_path_buf()]);
        assert_eq!(covering(&list, &nas.join("2026/a")), Some(nas));
        assert_eq!(covering(&list, Path::new("/Volumes/NAS/Autre")), None);
        // `/Volumes/NAS/Photos2` n'est pas sous `/Volumes/NAS/Photos`.
        assert_eq!(covering(&list, Path::new("/Volumes/NAS/Photos2")), None);
        assert!(set_marked(data, nas, false).unwrap().is_empty());
    }

    #[test]
    fn a_folder_is_absent_when_its_drive_is_away_not_when_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let here = dir.path().join("photos");
        fs::create_dir_all(here.join("a")).unwrap();
        assert!(!is_absent(&here), "là");
        assert!(
            !is_absent(&here.join("supprimé")),
            "disparu : son disque est là"
        );
        assert!(is_absent(Path::new("/Volumes/DISQUE-ABSENT/Photos")));
        // Point de montage vide (partage pas monté).
        let mount = dir.path().join("nas");
        fs::create_dir_all(&mount).unwrap();
        assert!(is_absent(&mount));
        let marks = vec![mount.clone(), PathBuf::from("/Volumes/DISQUE-ABSENT")];
        assert!(is_offline(&marks, &mount.join("2026")));
        assert!(is_offline(
            &marks,
            Path::new("/Volumes/DISQUE-ABSENT/Photos/2026")
        ));
        assert!(!is_offline(&marks, &here), "pas marqué");
        let marks = vec![here.clone()];
        assert!(!is_offline(&marks, &here.join("a")), "marqué mais là");
    }
}
