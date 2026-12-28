//! Tests d'intégration du module `sync_notes` : deux copies d'un dossier temporaire, leurs
//! notes fusionnées ou remplacées, sans toucher au reste des sidecars.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use tri::sync_notes::{Mode, Plan, Report, Sync, SyncSettings};
use tri::xmp::{self, Color, Convention, Flag};

/// Deux copies du même dossier (`here`, `there`), avec les photos `names`, et un dossier
/// de données.
struct Copies {
    _root: tempfile::TempDir,
    here: PathBuf,
    there: PathBuf,
    data: PathBuf,
}

fn copies(names: &[&str]) -> Copies {
    let root = tempfile::tempdir().unwrap();
    let (here, there, data) = (
        root.path().join("here"),
        root.path().join("there"),
        root.path().join("data"),
    );
    for dir in [&here, &there, &data] {
        fs::create_dir(dir).unwrap();
    }
    for name in names {
        for dir in [&here, &there] {
            fs::write(dir.join(name), b"same photo").unwrap();
        }
    }
    Copies {
        _root: root,
        here,
        there,
        data,
    }
}

impl Copies {
    fn open(&self) -> Sync {
        Sync::open(
            &self.here,
            &self.there,
            1,
            Convention::Darktable,
            Some(&self.data),
        )
        .unwrap()
    }

    /// Synchronise en mode `mode` : le plan annoncé et le bilan.
    fn sync(&self, mode: Mode) -> (Plan, Report) {
        let mut sync = self.open();
        let plan = sync.plan(mode);
        let report = sync.apply(
            &plan,
            &SyncSettings::default(),
            &AtomicBool::new(false),
            &|_, _| {},
        );
        (plan, report)
    }
}

/// Pose des notes sur `dir/name`, comme `tri` le ferait.
fn rate(dir: &Path, name: &str, edit: impl FnOnce(&mut xmp::Notes)) {
    let image = dir.join(name);
    let mut book = tri::notes::NoteBook::load([image.as_path()], Convention::Darktable);
    book.edit(&image, edit).unwrap();
}

fn notes(dir: &Path, name: &str) -> xmp::Notes {
    xmp::read(&dir.join(name)).unwrap()
}

#[test]
fn a_copy_never_rated_receives_the_ratings_by_merging() {
    let c = copies(&["A.RAF", "B.RAF", "C.RAF"]);
    rate(&c.here, "A.RAF", |n| n.set_stars(4));
    rate(&c.here, "B.RAF", |n| {
        n.flag = Flag::Rejected;
        n.colors = vec![Color::Purple];
    });
    let (plan, report) = c.sync(Mode::Merge);
    assert_eq!((plan.matched, plan.here(), plan.there()), (3, 0, 2));
    assert!(plan.clashes.is_empty());
    assert_eq!((report.here, report.there), (0, 2));
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(notes(&c.there, "A.RAF"), notes(&c.here, "A.RAF"));
    assert_eq!(notes(&c.there, "B.RAF").flag, Flag::Rejected);
    assert_eq!(notes(&c.there, "B.RAF").colors, [Color::Purple]);
    assert!(
        !c.there.join("C.RAF.xmp").exists(),
        "nothing written for a photo without ratings"
    );
    // Rien à refaire.
    let again = c.open().plan(Mode::Merge);
    assert!(again.changes.is_empty() && again.clashes.is_empty());
}

#[test]
fn merging_takes_each_side_s_changes_since_the_last_time_and_reports_clashes() {
    let c = copies(&["A.RAF", "B.RAF", "C.RAF"]);
    for name in ["A.RAF", "B.RAF", "C.RAF"] {
        rate(&c.here, name, |n| n.set_stars(3));
    }
    c.sync(Mode::Merge);
    // Depuis : A changée ici, B changée en face, C changée des deux côtés (deux champs
    // différents sur C : pas un désaccord ; le même champ sur A plus bas).
    rate(&c.here, "A.RAF", |n| n.set_stars(5));
    rate(&c.there, "B.RAF", |n| n.colors = vec![Color::Green]);
    rate(&c.here, "C.RAF", |n| n.set_stars(1));
    rate(&c.there, "C.RAF", |n| n.flag = Flag::Accepted);
    let (plan, report) = c.sync(Mode::Merge);
    assert!(plan.clashes.is_empty(), "{:?}", plan.clashes);
    assert_eq!(
        (report.here, report.there),
        (2, 2),
        "B and C here, A and C there"
    );
    for dir in [&c.here, &c.there] {
        assert_eq!(notes(dir, "A.RAF").stars, 5);
        assert_eq!(notes(dir, "B.RAF").colors, [Color::Green]);
        assert_eq!(notes(dir, "B.RAF").stars, 3, "the other fields stay");
        assert_eq!(notes(dir, "C.RAF").stars, 1);
        assert_eq!(notes(dir, "C.RAF").flag, Flag::Accepted);
    }
    // Le même champ changé des deux côtés : un désaccord, rien d'écrit pour cette photo.
    rate(&c.here, "A.RAF", |n| n.set_stars(2));
    rate(&c.there, "A.RAF", |n| n.set_stars(4));
    let (plan, report) = c.sync(Mode::Merge);
    assert_eq!(plan.clashes.len(), 1);
    assert_eq!(plan.clashes[0].name, "A.RAF");
    assert_eq!(
        (plan.clashes[0].here.stars, plan.clashes[0].there.stars),
        (2, 4)
    );
    assert_eq!((report.here, report.there), (0, 0));
    assert_eq!(notes(&c.here, "A.RAF").stars, 2);
    assert_eq!(notes(&c.there, "A.RAF").stars, 4);
}

#[test]
fn two_copies_rated_apart_clash_until_one_is_the_reference() {
    let c = copies(&["A.RAF", "B.RAF"]);
    rate(&c.here, "A.RAF", |n| n.set_stars(4));
    rate(&c.there, "A.RAF", |n| n.set_stars(1));
    rate(&c.there, "B.RAF", |n| n.colors = vec![Color::Red]);
    // Jamais synchronisées : A est un désaccord ; B, notée d'un seul côté, passe.
    let plan = c.open().plan(Mode::Merge);
    assert_eq!(plan.clashes.len(), 1);
    assert_eq!((plan.here(), plan.there()), (1, 0));
    // Ce dossier fait foi : ses notes partout, même vides (B perd sa couleur en face).
    let (plan, report) = c.sync(Mode::Here);
    assert_eq!((plan.here(), plan.there()), (0, 2));
    assert_eq!((report.here, report.there), (0, 2));
    assert_eq!(notes(&c.there, "A.RAF").stars, 4);
    assert!(notes(&c.there, "B.RAF").colors.is_empty());
    assert_eq!(
        notes(&c.here, "A.RAF").stars,
        4,
        "the reference is not written"
    );
    // Les deux copies ont maintenant une base commune : un changement d'un côté fusionne.
    rate(&c.there, "A.RAF", |n| n.set_stars(5));
    let (plan, _) = c.sync(Mode::Merge);
    assert!(plan.clashes.is_empty());
    assert_eq!(notes(&c.here, "A.RAF").stars, 5);
}

#[test]
fn the_other_folder_can_be_the_reference() {
    let c = copies(&["A.RAF"]);
    rate(&c.here, "A.RAF", |n| n.set_stars(2));
    rate(&c.there, "A.RAF", |n| {
        n.set_stars(5);
        n.flag = Flag::Accepted;
    });
    let (plan, report) = c.sync(Mode::There);
    assert_eq!((plan.here(), plan.there()), (1, 0));
    assert_eq!((report.here, report.there), (1, 0));
    assert_eq!(notes(&c.here, "A.RAF"), notes(&c.there, "A.RAF"));
    assert_eq!(notes(&c.here, "A.RAF").stars, 5);
}

#[test]
fn the_rest_of_a_sidecar_is_kept_and_the_previous_one_is_set_aside() {
    let c = copies(&["A.RAF"]);
    // En face : un sidecar d'un autre logiciel, avec une note et autre chose.
    let other = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmp:Rating="1" dc:rights="someone"/></rdf:RDF></x:xmpmeta>"#;
    fs::write(c.there.join("A.RAF.xmp"), other).unwrap();
    rate(&c.here, "A.RAF", |n| n.set_stars(4));
    let (_, report) = c.sync(Mode::Here);
    assert_eq!(report.there, 1);
    let written = fs::read_to_string(c.there.join("A.RAF.xmp")).unwrap();
    assert!(written.contains("someone"), "the other fields are kept");
    assert_eq!(notes(&c.there, "A.RAF").stars, 4);
    // Le sidecar d'avant, dans le dossier de données, à sa place dans le dossier.
    let backup = report.backup.expect("a backup");
    assert!(backup.starts_with(c.data.join("sync-backup")));
    assert_eq!(
        fs::read_to_string(backup.join("there").join("A.RAF.xmp")).unwrap(),
        other
    );
    // Sans copie de secours demandée : aucune.
    rate(&c.here, "A.RAF", |n| n.set_stars(5));
    let mut sync = c.open();
    let plan = sync.plan(Mode::Here);
    let report = sync.apply(
        &plan,
        &SyncSettings { backups: 0 },
        &AtomicBool::new(false),
        &|_, _| {},
    );
    assert_eq!(report.there, 1);
    assert_eq!(report.backup, None);
}

#[test]
fn photos_missing_or_different_on_one_side_are_only_reported() {
    let c = copies(&["A.RAF", "B.RAF"]);
    fs::write(c.here.join("ONLY_HERE.RAF"), b"x").unwrap();
    fs::write(c.there.join("ONLY_THERE.RAF"), b"x").unwrap();
    // Même nom, autre taille : pas le même fichier.
    fs::write(c.there.join("B.RAF"), b"another photo, longer").unwrap();
    rate(&c.here, "B.RAF", |n| n.set_stars(4));
    rate(&c.here, "ONLY_HERE.RAF", |n| n.set_stars(4));
    let (plan, report) = c.sync(Mode::Here);
    assert_eq!(plan.matched, 1);
    assert_eq!(plan.only_here, ["ONLY_HERE.RAF"]);
    assert_eq!(plan.only_there, ["ONLY_THERE.RAF"]);
    assert_eq!(plan.different, ["B.RAF"]);
    assert_eq!((report.here, report.there), (0, 0));
    assert!(!c.there.join("B.RAF.xmp").exists());
}

#[test]
fn an_image_that_can_hold_its_ratings_is_matched_by_name_alone() {
    // Les notes inscrites dans un JPEG le font grossir : la taille ne dit rien.
    let c = copies(&["A.JPG"]);
    fs::write(c.there.join("A.JPG"), b"same photo, rated: longer").unwrap();
    let plan = c.open().plan(Mode::Merge);
    assert_eq!(plan.matched, 1);
    assert!(plan.different.is_empty());
}

#[test]
fn a_pair_follows_and_the_other_folder_is_remembered() {
    let c = copies(&["A.RAF", "A.JPG"]);
    rate(&c.here, "A.RAF", |n| n.set_stars(3));
    assert_eq!(tri::sync_notes::last_other(Some(&c.data), &c.here), None);
    let (_, report) = c.sync(Mode::Merge);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(notes(&c.there, "A.RAF").stars, 3);
    assert_eq!(notes(&c.there, "A.JPG").stars, 3);
    assert_eq!(
        tri::sync_notes::last_other(Some(&c.data), &c.here),
        Some(c.there.clone())
    );
}

#[test]
fn the_same_folder_twice_is_refused_and_a_stop_is_honoured() {
    let c = copies(&["A.RAF", "B.RAF"]);
    assert!(Sync::open(&c.here, &c.here, 1, Convention::Darktable, None).is_err());
    rate(&c.here, "A.RAF", |n| n.set_stars(3));
    rate(&c.here, "B.RAF", |n| n.set_stars(3));
    let mut sync = c.open();
    let plan = sync.plan(Mode::Here);
    let report = sync.apply(
        &plan,
        &SyncSettings::default(),
        &AtomicBool::new(true),
        &|_, _| {},
    );
    assert!(report.stopped);
    assert_eq!(report.there, 0);
}
