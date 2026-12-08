//! Tests d'intégration du journal hors ligne (#640, étape 3) : versions et clones d'un
//! dossier hors ligne, tirés de l'index, versions modifiées hors ligne puis écrites au
//! retour du disque.

use std::path::Path;

use tri::developments::{Copy, Development};
use tri::index::{Index, KnownDevelopment};
use tri::versions::{Ratio, Rect, Source, Tiles, Version, Versions};
use tri::xmp::{Convention, Notes, VERSIONS};

fn items(names: &[&str]) -> Vec<String> {
    Versions {
        list: names
            .iter()
            .map(|name| Version {
                name: (*name).into(),
                crop: Rect::FULL,
                ratio: Ratio::Free,
                source: Source::default(),
                profile: None,
                tiles: Tiles::ONE,
                default: false,
            })
            .collect(),
        ..Versions::default()
    }
    .items()
}

fn names(image: &Path) -> Vec<String> {
    tri::versions::read(image)
        .unwrap()
        .list
        .into_iter()
        .map(|v| v.name)
        .collect()
}

/// Un dossier vu (une photo, son clone darktable, une version), puis absent : tout vient
/// de l'index ; une version ajoutée hors ligne va dans le journal, puis au retour du
/// disque, est écrite si le sidecar n'a pas changé, en conflit s'il a changé ailleurs.
#[test]
fn versions_and_clones_of_an_offline_folder_come_from_the_index_and_return_to_the_disk() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let db = data.join("index.sqlite");
    // Jamais créé tant que le disque est « absent ».
    let nas = dir.path().join("nas-absent").join("2026");
    let photo = nas.join("a.RAF");
    let clone = Development {
        engine: tri::develop::Engine::Darktable,
        copy: Copy::Clone(1),
        photo: photo.clone(),
        sidecar: nas.join("a_01.RAF.xmp"),
    };
    let mut index = Index::open(&db).unwrap();
    index.seen(&nas, 1, &[(photo.clone(), 10, 1)]).unwrap();
    index
        .set_developments(&[(
            photo.clone(),
            vec![KnownDevelopment {
                development: clone.clone(),
                name: None,
                render: Some("empreinte".into()),
                notes: None,
            }],
        )])
        .unwrap();
    let two = Notes {
        stars: 2,
        ..Default::default()
    };
    index.record_notes(&[(clone.path(), two)]).unwrap();
    index
        .set_versions(&[(photo.clone(), items(&["Story"]))])
        .unwrap();
    drop(index);

    // Hors ligne : la photo et son clone, ses notes, son rendu, ses versions.
    let folder = tri::folder::Folder::offline(&db, &nas, 1, Convention::Darktable).unwrap();
    let paths: Vec<_> = folder.files.iter().map(|f| f.path.clone()).collect();
    assert_eq!(
        paths,
        [photo.clone(), clone.path()],
        "le clone suit sa photo"
    );
    assert_eq!(folder.notes.notes(&clone.path()).stars, 2);
    assert_eq!(tri::developments::get(&clone.path()), Some(clone.clone()));
    assert_eq!(tri::develop::render_stamp(&clone.sidecar), "empreinte");
    assert_eq!(names(&photo), ["Story"]);

    // Une version ajoutée hors ligne : rien sur le disque, le journal la garde.
    let mut versions = tri::versions::read(&photo).unwrap();
    let mut post = versions.list[0].clone();
    post.name = "Post".into();
    versions.list.push(post);
    tri::versions::write(&photo, &versions, Convention::Darktable).unwrap();
    assert!(!nas.exists(), "rien d'écrit sur le disque absent");
    assert_eq!(names(&photo), ["Story", "Post"]);
    let journal = tri::journal::Journal::open(&data);
    assert_eq!(
        journal.versions_after(&photo),
        Some(items(&["Story", "Post"]))
    );
    assert_eq!(journal.after(&photo), None, "notes pas changées");
    // Relu après un redémarrage : depuis le journal.
    let again = tri::folder::Folder::offline(&db, &nas, 1, Convention::Darktable).unwrap();
    assert_eq!(again.files.len(), 2);
    assert_eq!(names(&photo), ["Story", "Post"]);

    // Le disque revient, la liste du sidecar changée ailleurs entre-temps : conflit.
    std::fs::create_dir_all(&nas).unwrap();
    std::fs::write(&photo, b"raw").unwrap();
    tri::xmp::write_list(
        &photo,
        VERSIONS,
        &items(&["Story", "Web"]),
        Convention::Darktable,
    )
    .unwrap();
    let pending = tri::journal::Journal::open(&data).under(&nas);
    assert_eq!(pending.len(), 1);
    assert!(!pending[0].notes_changed());
    let back = tri::journal::prepare(pending.clone(), Convention::Darktable);
    assert!(back[0].versions_conflict);
    assert_eq!(back[0].versions_merged, None, "rien d'écrasé");
    // Pas changée ailleurs : écrite.
    tri::xmp::write_list(&photo, VERSIONS, &items(&["Story"]), Convention::Darktable).unwrap();
    let back = tri::journal::prepare(pending, Convention::Darktable);
    assert!(!back[0].versions_conflict);
    let merged = back[0].versions_merged.clone().unwrap();
    let (written, failed) =
        tri::journal::write_all(&[], &[(photo.clone(), merged)], Convention::Darktable);
    assert_eq!((written, failed), (vec![photo.clone()], vec![]));
    assert_eq!(names(&photo), ["Story", "Post"], "relues sur le disque");
}
