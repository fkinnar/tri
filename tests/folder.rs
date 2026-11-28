//! Tests d'intégration du module `folder` : ouverture d'un dossier temporaire, filtres
//! combinés.

use std::fs;

use tri::filter::KindFilter;
use tri::folder::Folder;
use tri::notes::{NotesRule, StarsRule};
use tri::xmp::Convention;

#[test]
fn opening_a_folder_reads_images_and_notes_and_filters_both_ways() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["A.RAF", "A.JPG", "B.RAF", "notes.txt"] {
        fs::write(dir.path().join(name), b"").unwrap();
    }
    let mut folder = Folder::open(dir.path(), 1, Convention::Darktable).unwrap();
    assert!(!folder.is_none());
    assert!(folder.dir.is_absolute());
    assert_eq!(folder.files.len(), 3);
    folder
        .notes
        .edit(&dir.path().join("B.RAF"), |n| n.set_stars(4))
        .unwrap();
    let names = |kind, rule: &NotesRule| -> Vec<String> {
        folder
            .filtered(kind, rule)
            .into_iter()
            .flatten()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    };
    let four = NotesRule {
        stars: Some(StarsRule::AtLeast(4)),
        ..NotesRule::default()
    };
    assert_eq!(names(KindFilter::All, &NotesRule::default()).len(), 3);
    assert_eq!(names(KindFilter::All, &four), ["B.RAF"]);
    assert_eq!(names(KindFilter::FlatOnly, &four), Vec::<String>::new());
    // Relu depuis le disque : la note est bien dans le sidecar.
    let again = Folder::open(dir.path(), 1, Convention::Darktable).unwrap();
    assert_eq!(again.notes.notes(&dir.path().join("B.RAF")).stars, 4);
}

#[test]
fn a_missing_folder_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Folder::open(&dir.path().join("absent"), 1, Convention::Darktable).is_err());
}

/// « Toutes les photos » (#561) : les photos de l'index tout de suite, puis complétées
/// dossier par dossier (photo ajoutée vue) ; un dossier injoignable garde ce que l'index
/// en savait.
#[test]
fn all_photos_come_from_the_index_then_from_the_reachable_folders() {
    let dir = tempfile::tempdir().unwrap();
    let here = dir.path().join("ici");
    fs::create_dir(&here).unwrap();
    let jpeg = |path: &std::path::Path| {
        image::RgbImage::from_pixel(8, 8, image::Rgb([90, 90, 90]))
            .save(path)
            .unwrap()
    };
    jpeg(&here.join("a.jpg"));
    let gone = dir.path().join("debranche").join("b.jpg");
    let db = dir.path().join("index.sqlite");
    {
        let mut index = tri::index::Index::open(&db).unwrap();
        let stamp = |p: &std::path::Path| (p.to_path_buf(), 10, 1_700_000_000_000_000_000);
        index.seen(&here, 1, &[stamp(&here.join("a.jpg"))]).unwrap();
        index
            .seen(gone.parent().unwrap(), 1, &[stamp(&gone)])
            .unwrap();
    }
    let folder = Folder::all_photos(&db, Convention::Darktable, &Default::default()).unwrap();
    assert!(tri::folder::is_all_photos(&folder.dir));
    assert_eq!(folder.files.len(), 2);
    // Ajoutée depuis : trouvée en relisant son dossier.
    jpeg(&here.join("c.jpg"));
    let stop = std::sync::atomic::AtomicBool::new(false);
    let completed = tri::folder::complete_from_disk(&folder.files, &stop);
    assert_eq!(
        completed.missing,
        vec![gone.parent().unwrap().to_path_buf()]
    );
    let names: Vec<String> = completed
        .files
        .iter()
        .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["b.jpg", "a.jpg", "c.jpg"]);
}

#[test]
fn chosen_folders_are_shown_together() {
    // Retour du 28/11/2026 : plusieurs dossiers choisis dans le panneau, la galerie montre
    // l'union de leurs photos ; une photo vue deux fois (un dossier et son sous-dossier,
    // avec les sous-dossiers) n'y est qu'une fois ; un dossier illisible est laissé de côté.
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a"), dir.path().join("b"));
    std::fs::create_dir_all(a.join("sub")).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    for p in [a.join("A1.jpg"), a.join("sub/S1.jpg"), b.join("B1.jpg")] {
        std::fs::write(p, b"x").unwrap();
    }
    let union = |dirs: &[std::path::PathBuf], depth| {
        Folder::union(
            dirs,
            depth,
            Convention::Darktable,
            std::time::Duration::MAX,
            &AtomicBool::new(false),
            &AtomicUsize::new(0),
        )
    };
    let names = |f: &Folder| -> Vec<String> {
        f.files
            .iter()
            .map(|m| m.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    };
    let shown = union(&[a.clone(), b.clone()], 1).unwrap();
    assert!(tri::folder::is_chosen(&shown.dir));
    assert!(tri::folder::is_virtual(&shown.dir));
    let mut got = names(&shown);
    got.sort();
    assert_eq!(got, ["A1.jpg", "B1.jpg"]);
    // Avec les sous-dossiers, « a » et « a/sub » choisis : S1 une seule fois.
    let deep = union(&[a.clone(), a.join("sub"), b.clone()], 2).unwrap();
    assert_eq!(names(&deep).iter().filter(|n| *n == "S1.jpg").count(), 1);
    assert_eq!(deep.files.len(), 3);
    // Un dossier disparu : les autres quand même ; aucun : une erreur.
    let gone = dir.path().join("gone");
    assert_eq!(union(&[gone.clone(), b.clone()], 1).unwrap().files.len(), 1);
    assert!(union(&[gone], 1).is_err());
}
