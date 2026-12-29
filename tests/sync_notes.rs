//! Tests d'intégration du module `sync_notes` : deux copies d'un dossier temporaire, leurs
//! notes fusionnées ou remplacées, sans toucher au reste des sidecars.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use tri::sync_notes::{Mode, Plan, Report, Sync, SyncSettings, What};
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
        let plan = sync.plan(mode, What::default());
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
    let again = c.open().plan(Mode::Merge, What::default());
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
    let plan = c.open().plan(Mode::Merge, What::default());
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
    let plan = sync.plan(Mode::Here, What::default());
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
    let plan = c.open().plan(Mode::Merge, What::default());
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
    let plan = sync.plan(Mode::Here, What::default());
    let report = sync.apply(
        &plan,
        &SyncSettings::default(),
        &AtomicBool::new(true),
        &|_, _| {},
    );
    assert!(report.stopped);
    assert_eq!(report.there, 0);
}

/// Un sidecar darktable : un développement (`exposure` vaut `params`), noté `stars`.
fn darktable(stars: u8, params: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:darktable="http://darktable.sf.net/"
   xmp:Rating="{stars}"
   darktable:xmp_version="5"
   darktable:history_end="1">
   <darktable:history>
    <rdf:Seq>
     <rdf:li darktable:operation="exposure" darktable:params="{params}"/>
    </rdf:Seq>
   </darktable:history>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#
    )
}

const DEVELOPMENTS: What = What {
    notes: false,
    developments: true,
};

impl Copies {
    /// Synchronise `what` en mode `mode`, développements comparés.
    fn sync_what(&self, mode: Mode, what: What) -> (Plan, Report) {
        let mut sync = self.open();
        sync.scan_developments(&AtomicBool::new(false));
        let plan = sync.plan(mode, what);
        let report = sync.apply(
            &plan,
            &SyncSettings::default(),
            &AtomicBool::new(false),
            &|_, _| {},
        );
        (plan, report)
    }
}

#[test]
fn a_development_and_its_clone_go_to_the_other_copy_whose_ratings_stay() {
    let c = copies(&["A.RAF", "B.RAF"]);
    // Ici : A développée (4 étoiles) et un clone (2 étoiles). En face : A seulement notée.
    fs::write(c.here.join("A.RAF.xmp"), darktable(4, "aa")).unwrap();
    fs::write(c.here.join("A_01.RAF.xmp"), darktable(2, "bb")).unwrap();
    rate(&c.there, "A.RAF", |n| n.set_stars(1));
    let before = fs::read(c.there.join("A.RAF.xmp")).unwrap();

    let (plan, report) = c.sync_what(Mode::Merge, DEVELOPMENTS);
    assert!(plan.changes.is_empty(), "ratings were not asked for");
    let names: Vec<(&str, bool, bool)> = plan
        .developments
        .iter()
        .map(|d| (d.name.as_str(), d.to_here, d.replaces))
        .collect();
    assert_eq!(
        names,
        [("A.RAF.xmp", false, true), ("A_01.RAF.xmp", false, false)]
    );
    assert_eq!((report.dev_here, report.dev_there), (0, 2));
    assert!(report.errors.is_empty(), "{:?}", report.errors);

    // Le développement est arrivé, la note d'en face est restée.
    let arrived = fs::read_to_string(c.there.join("A.RAF.xmp")).unwrap();
    assert!(arrived.contains(r#"darktable:params="aa""#), "{arrived}");
    assert_eq!(
        xmp::read_sidecar(&c.there.join("A.RAF.xmp")).unwrap().stars,
        1
    );
    // Un clone qui n'existait pas en face arrive tel quel.
    assert_eq!(
        fs::read(c.there.join("A_01.RAF.xmp")).unwrap(),
        fs::read(c.here.join("A_01.RAF.xmp")).unwrap()
    );
    // Ici, rien n'a bougé ; le sidecar remplacé est mis de côté.
    assert_eq!(
        xmp::read_sidecar(&c.here.join("A.RAF.xmp")).unwrap().stars,
        4
    );
    let kept = report
        .backup
        .expect("a backup")
        .join("there")
        .join("A.RAF.xmp");
    assert_eq!(fs::read(kept).unwrap(), before);

    // Les mêmes développements aux notes près : plus rien à faire.
    let (again, _) = c.sync_what(Mode::Merge, DEVELOPMENTS);
    assert!(again.developments.is_empty(), "{:?}", again.developments);
    assert!(again.dev_clashes.is_empty());
}

#[test]
fn different_developments_wait_for_a_reference_and_nothing_is_deleted() {
    let c = copies(&["A.RAF", "B.RAF"]);
    fs::write(c.here.join("A.RAF.xmp"), darktable(4, "aa")).unwrap();
    fs::write(c.there.join("A.RAF.xmp"), darktable(1, "zz")).unwrap();
    // Un clone d'en face seulement.
    fs::write(c.there.join("B_01.RAF.xmp"), darktable(0, "cc")).unwrap();

    // Fusion : A reste telle quelle des deux côtés, le clone vient ici.
    let (plan, report) = c.sync_what(Mode::Merge, DEVELOPMENTS);
    assert_eq!(plan.dev_clashes, ["A.RAF.xmp"]);
    assert_eq!((report.dev_here, report.dev_there), (1, 0));
    assert!(c.here.join("B_01.RAF.xmp").exists());
    assert!(
        fs::read_to_string(c.here.join("A.RAF.xmp"))
            .unwrap()
            .contains("aa")
    );
    assert!(
        fs::read_to_string(c.there.join("A.RAF.xmp"))
            .unwrap()
            .contains("zz")
    );

    // L'autre dossier fait foi : son développement remplace celui d'ici, pas ses notes.
    fs::write(c.here.join("B_02.RAF.xmp"), darktable(3, "dd")).unwrap();
    let (plan, report) = c.sync_what(Mode::There, DEVELOPMENTS);
    assert_eq!((report.dev_here, report.dev_there), (1, 0));
    let here = fs::read_to_string(c.here.join("A.RAF.xmp")).unwrap();
    assert!(here.contains("zz") && !here.contains("aa"), "{here}");
    assert_eq!(
        xmp::read_sidecar(&c.here.join("A.RAF.xmp")).unwrap().stars,
        4
    );
    // Un clone d'ici absent du dossier qui fait foi : signalé, jamais supprimé.
    assert_eq!(plan.dev_left, ["B_02.RAF.xmp"]);
    assert!(c.here.join("B_02.RAF.xmp").exists());
    assert!(!c.there.join("B_02.RAF.xmp").exists());
}

#[test]
fn a_development_and_its_ratings_changed_together_are_both_seen() {
    // Retour du 29/12/2026 : notes et développements changés du même côté, le bilan ne
    // parlait que des notes. Ici : A change de note et de développement, B de note seule.
    let c = copies(&["A.RAF", "B.RAF"]);
    for dir in [&c.here, &c.there] {
        fs::write(dir.join("A.RAF.xmp"), darktable(2, "aa")).unwrap();
        fs::write(dir.join("B.RAF.xmp"), darktable(2, "bb")).unwrap();
    }
    fs::write(c.here.join("A.RAF.xmp"), darktable(3, "crop")).unwrap();
    fs::write(c.here.join("B.RAF.xmp"), darktable(3, "bb")).unwrap();
    let both = What {
        notes: true,
        developments: true,
    };
    let mut sync = c.open();
    sync.scan_developments(&AtomicBool::new(false));
    let plan = sync.plan(Mode::Here, both);
    assert_eq!((plan.here(), plan.there()), (0, 2));
    assert_eq!((plan.dev_here(), plan.dev_there()), (0, 1));
    assert_eq!(plan.dev_same, 1, "B : même développement, aux notes près");
    let (_, report) = c.sync_what(Mode::Here, both);
    assert_eq!((report.there, report.dev_there), (2, 1));
    let there = fs::read_to_string(c.there.join("A.RAF.xmp")).unwrap();
    assert!(there.contains("crop"), "{there}");
    assert_eq!(
        xmp::read_sidecar(&c.there.join("A.RAF.xmp")).unwrap().stars,
        3
    );
    // Plus rien à faire ensuite : les deux développements sont identiques.
    let mut sync = c.open();
    sync.scan_developments(&AtomicBool::new(false));
    let plan = sync.plan(Mode::Here, both);
    assert!(plan.is_empty());
    assert_eq!(plan.dev_same, 2);
}

#[test]
fn copying_over_a_more_recent_development_is_flagged_not_refused() {
    // Garde-fou du 29/12/2026 : « ce dossier fait foi » alors que le développement d'en
    // face est le plus récent. La date n'est qu'un indice : signalé, copié quand même.
    let c = copies(&["A.RAF", "B.RAF"]);
    // A : la date que darktable écrit dans son sidecar, plus récente en face.
    let dated = |params: &str, stamp: u64| {
        darktable(0, params).replace(
            "darktable:xmp_version",
            &format!("darktable:change_timestamp=\"{stamp}\"\n   darktable:xmp_version"),
        )
    };
    fs::write(c.here.join("A.RAF.xmp"), dated("old", 100)).unwrap();
    fs::write(c.there.join("A.RAF.xmp"), dated("new", 200)).unwrap();
    // B : sans cette date, celle des fichiers ; plus récent en face d'une heure.
    fs::write(c.here.join("B.RAF.xmp"), darktable(0, "old")).unwrap();
    fs::write(c.there.join("B.RAF.xmp"), darktable(0, "new")).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(c.there.join("B.RAF.xmp"))
        .unwrap()
        .set_modified(later)
        .unwrap();
    let mut sync = c.open();
    sync.scan_developments(&AtomicBool::new(false));
    let plan = sync.plan(Mode::Here, DEVELOPMENTS);
    assert_eq!(plan.dev_there(), 2, "copiés quand même");
    assert_eq!(plan.dev_older(), ["A.RAF.xmp", "B.RAF.xmp"]);
    // Dans le bon sens, rien à signaler ; en fusion, rien n'est copié.
    assert!(sync.plan(Mode::There, DEVELOPMENTS).dev_older().is_empty());
    assert!(sync.plan(Mode::Merge, DEVELOPMENTS).dev_older().is_empty());
}

#[test]
fn the_ratings_of_a_clone_follow_like_those_of_a_photo() {
    let c = copies(&["A.RAF"]);
    for dir in [&c.here, &c.there] {
        fs::write(dir.join("A.RAF.xmp"), darktable(0, "aa")).unwrap();
        fs::write(dir.join("A_01.RAF.xmp"), darktable(0, "bb")).unwrap();
    }
    fs::write(c.here.join("A_01.RAF.xmp"), darktable(5, "bb")).unwrap();
    let (plan, report) = c.sync_what(Mode::Merge, What::default());
    assert_eq!(plan.matched, 1, "one photo, the clone is not one");
    assert_eq!(plan.changes.len(), 1, "{:?}", plan.changes);
    assert_eq!((report.here, report.there), (0, 1));
    assert_eq!(
        xmp::read_sidecar(&c.there.join("A_01.RAF.xmp"))
            .unwrap()
            .stars,
        5
    );
    assert!(plan.only_here.is_empty() && plan.only_there.is_empty());
}

#[test]
fn what_to_synchronise_is_read_from_a_list() {
    assert_eq!(What::from_list("notes"), Some(What::default()));
    assert_eq!(What::from_list("developments"), Some(DEVELOPMENTS));
    let both = What::from_list("notes, developments").unwrap();
    assert!(both.notes && both.developments);
    assert_eq!(What::from_list("photos"), None);
    assert_eq!(What::from_list(""), None);
}

#[test]
fn the_developments_of_other_programs_follow_the_same_way() {
    // RapidRAW : le `.rrdata` et une copie virtuelle ; aucun code propre au logiciel.
    let c = copies(&["A.RAF"]);
    let rrdata = |rating: u8, exposure: f32| {
        format!(r#"{{"rating":{rating},"adjustments":{{"exposure":{exposure}}}}}"#)
    };
    fs::write(c.here.join("A.RAF.rrdata"), rrdata(3, 0.5)).unwrap();
    fs::write(c.here.join("A.RAF.c33b94.rrdata"), rrdata(0, 1.5)).unwrap();
    fs::write(c.there.join("A.RAF.rrdata"), rrdata(1, -1.0)).unwrap();

    let (plan, report) = c.sync_what(Mode::Here, DEVELOPMENTS);
    assert_eq!(plan.developments.len(), 2, "{:?}", plan.developments);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let arrived = fs::read_to_string(c.there.join("A.RAF.rrdata")).unwrap();
    assert!(
        arrived.contains("0.5") && !arrived.contains("-1"),
        "{arrived}"
    );
    assert_eq!(
        tri::rrdata::read(&c.there.join("A.RAF.rrdata"))
            .unwrap()
            .stars,
        1
    );
    assert!(c.there.join("A.RAF.c33b94.rrdata").exists());
    let (again, _) = c.sync_what(Mode::Here, DEVELOPMENTS);
    assert!(again.developments.is_empty(), "{:?}", again.developments);
}

#[test]
fn a_cancelled_comparison_stops_reading() {
    // Retour du 29/12/2026 : annulée, la comparaison lisait quand même les deux dossiers
    // jusqu'au bout (de longues secondes sur un NAS, encore à la fermeture).
    let c = copies(&["A.RAF", "B.RAF"]);
    let open = |stop: bool| {
        Sync::open_until(
            &c.here,
            &c.there,
            1,
            Convention::Darktable,
            Some(&c.data),
            &AtomicBool::new(stop),
        )
    };
    let Err(error) = open(true) else {
        panic!("a stopped read gives no comparison");
    };
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted);
    // Sans arrêt : la même comparaison que `Sync::open`.
    let plan = open(false).unwrap().plan(Mode::Merge, What::default());
    assert_eq!(plan.matched, 2);
}
