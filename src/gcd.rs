//! Sidecars de greycard (`IMAGE.RAF.gcd`, #624, 05/12/2026) : où ils sont, leurs notes, et
//! s'ils décrivent un vrai développement. Lu dans le code de greycard 0.13.1 (schéma 10)
//! le 05/12/2026. Voir `doc/en/gcd.md`.
//!
//! - **Emplacement** : à côté de la photo, ou dans le dossier caché `.greycard/` du même
//!   dossier ; greycard lit les deux et garde le plus récent ([`find`]).
//! - **Notes** : le bloc `meta` (`rating` 0 à 5, `flag` `"none"` / `"pick"` /
//!   `"reject"`, `label` `"none"` / `"red"` / …, une seule couleur).
//! - **Développement** : `current` (l'état en cours de l'original), `snapshots`, ou une
//!   version (`versions[].line.current`) qui ne se réduit pas aux valeurs par défaut. Un
//!   `.gcd` sans tout cela n'est qu'un sidecar de notes : greycard en écrit un dès qu'on
//!   note une photo, et un export depuis son interface peut enregistrer l'état par défaut
//!   (`{"process":1,"version":10}`), qui ne développe rien.

use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::xmp::{Color, Flag, Notes};

/// Dossier caché où greycard peut ranger ses sidecars.
pub const FOLDER: &str = ".greycard";

/// Extension des sidecars de greycard.
pub const EXTENSION: &str = "gcd";

fn invalid(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

fn object(json: &str) -> io::Result<Map<String, Value>> {
    match serde_json::from_str(json).map_err(invalid)? {
        Value::Object(map) => Ok(map),
        _ => Err(invalid("gcd : objet JSON attendu")),
    }
}

/// Les deux places possibles du sidecar de `image` : à côté (`IMAGE.RAF.gcd`), puis dans
/// `.greycard/`.
pub fn paths(image: &Path) -> [PathBuf; 2] {
    let name = image
        .file_name()
        .map(|n| format!("{}.{EXTENSION}", n.to_string_lossy()))
        .unwrap_or_default();
    let dir = image.parent().unwrap_or(Path::new(""));
    [dir.join(&name), dir.join(FOLDER).join(&name)]
}

/// Le sidecar de greycard de `image`, s'il en a un : celui des deux places qui existe, le
/// plus récent s'il y en a deux (à égalité, celui d'à côté, comme greycard).
pub fn find(image: &Path) -> Option<PathBuf> {
    let modified = |p: &Path| std::fs::metadata(p).ok().and_then(|m| m.modified().ok());
    let [beside, hidden] = paths(image);
    match (modified(&beside), modified(&hidden)) {
        (Some(a), Some(b)) if b > a => Some(hidden),
        (Some(_), _) => Some(beside),
        (None, Some(_)) => Some(hidden),
        (None, None) => None,
    }
}

/// Notes du contenu `json` d'un `.gcd` (bloc `meta` ; absent : aucune note).
pub fn parse(json: &str) -> io::Result<Notes> {
    let map = object(json)?;
    let mut notes = Notes::default();
    let Some(Value::Object(meta)) = map.get("meta") else {
        return Ok(notes);
    };
    notes.set_stars(
        meta.get("rating")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(5) as u8,
    );
    notes.flag = match meta.get("flag").and_then(Value::as_str) {
        Some("pick") => Flag::Accepted,
        Some("reject") => Flag::Rejected,
        _ => Flag::None,
    };
    notes.colors = meta
        .get("label")
        .and_then(Value::as_str)
        .and_then(|l| Color::ALL.into_iter().find(|c| color_name(*c) == l))
        .into_iter()
        .collect();
    Ok(notes)
}

/// Vrai si le contenu `json` d'un `.gcd` porte des notes (un bloc `meta`) : greycard n'en
/// écrit un que si l'on a noté la photo chez lui.
pub fn has_meta(json: &str) -> bool {
    object(json).is_ok_and(|m| matches!(m.get("meta"), Some(Value::Object(_))))
}

/// Ce qui décrit le développement dans le contenu `json` d'un `.gcd`, pour la clé de
/// cache du rendu : l'état en cours de l'original et de chaque version (`current`), sans
/// les notes (`meta`, `meta_at`), les exports, les révisions ni les compteurs (retour du
/// 05/12/2026 : une note posée dans Greycard rendait le développement « à refaire »).
/// `None` si le JSON est illisible.
pub fn development_content(json: &str) -> Option<String> {
    let map = object(json).ok()?;
    let versions: Vec<Value> = map
        .get("versions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|v| {
            serde_json::json!({
                "id": v.get("id"),
                "current": v.get("line").and_then(|l| l.get("current")),
            })
        })
        .collect();
    Some(
        serde_json::json!({
            "current": map.get("current"),
            "versions": versions,
        })
        .to_string(),
    )
}

/// FNV-1a sur 64 bits, en 16 chiffres hexadécimaux : l'empreinte que Greycard garde du
/// XMP qu'il a lu (`greycard-edit/src/xmp.rs`).
fn fnv1a(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Vrai si le `.gcd` (contenu `json`) a été enregistré après lecture du XMP **actuel**
/// de sa photo (dans le dossier `dir`) : son empreinte `xmp` (`file`, `len`, `hash`)
/// correspond au fichier (#624, retour du 05/12/2026). Sa note est alors une décision
/// prise dans Greycard en voyant celle de `tri`.
pub fn saw_current_xmp(json: &str, dir: &Path) -> bool {
    let Ok(map) = object(json) else {
        return false;
    };
    let Some(Value::Object(seen)) = map.get("xmp") else {
        return false;
    };
    let (Some(file), Some(len), Some(hash)) = (
        seen.get("file").and_then(Value::as_str),
        seen.get("len").and_then(Value::as_u64),
        seen.get("hash").and_then(Value::as_str),
    ) else {
        return false;
    };
    // Un nom seul, dans le dossier de la photo.
    if file.contains(['/', '\\']) {
        return false;
    }
    std::fs::read(dir.join(file))
        .is_ok_and(|bytes| bytes.len() as u64 == len && fnv1a(&bytes) == hash)
}

/// Notes du sidecar `path`.
pub fn read(path: &Path) -> io::Result<Notes> {
    parse(&std::fs::read_to_string(path)?)
}

/// Nom d'une couleur dans greycard.
fn color_name(color: Color) -> &'static str {
    match color {
        Color::Red => "red",
        Color::Yellow => "yellow",
        Color::Green => "green",
        Color::Blue => "blue",
        Color::Purple => "purple",
    }
}

/// Champs d'un état qui ne développent rien à eux seuls (version du schéma, marqueurs,
/// réglages que greycard ignore lui-même pour dire « retouché » :
/// `greycard-library/src/lib.rs`, `is_default_edit`).
const NEUTRAL: &[&str] = &[
    "version",
    "process",
    "placed_under",
    "lift",
    "id",
    "parent",
    "step",
    "exported",
];

/// Vrai si l'état `edit` (écrit « clairsemé » : seulement ce qui diffère des valeurs par
/// défaut) change quelque chose à l'image.
fn edit_develops(edit: &Value) -> bool {
    let Value::Object(fields) = edit else {
        return false;
    };
    fields.iter().any(|(key, value)| match key.as_str() {
        k if NEUTRAL.contains(&k) => false,
        // La force du débruitage appris et l'objectif désactivé seuls : par défaut.
        "noise" => object_has_other(value, &["learned_strength"]),
        "lens" => !matches!(value, Value::Object(m) if m.iter().all(|(k, v)| k == "enabled" && v == &Value::Bool(false))),
        _ => true,
    })
}

/// Vrai si l'objet `value` a un champ autre que `ignored`.
fn object_has_other(value: &Value, ignored: &[&str]) -> bool {
    match value {
        Value::Object(m) => m.keys().any(|k| !ignored.contains(&k.as_str())),
        _ => true,
    }
}

/// Vrai si une « ligne » (l'original, ou une version) développe : un état en cours qui
/// change l'image, ou des instantanés.
fn line_develops(line: &Map<String, Value>) -> bool {
    line.get("current").is_some_and(edit_develops)
        || line
            .get("snapshots")
            .and_then(Value::as_array)
            .is_some_and(|s| !s.is_empty())
}

/// Vrai si le contenu `json` d'un `.gcd` décrit un vrai développement : l'original ou une
/// de ses versions retouchés. Un sidecar de notes seules, ou d'un export sans retouche,
/// n'en est pas un.
pub fn is_development(json: &str) -> bool {
    let Ok(map) = object(json) else {
        return false;
    };
    line_develops(&map)
        || map
            .get("versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.get("line").and_then(Value::as_object))
            .any(line_develops)
}

/// [`is_development`] pour le fichier `path` (faux s'il est illisible).
pub fn file_is_development(path: &Path) -> bool {
    std::fs::read_to_string(path).is_ok_and(|json| is_development(&json))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notes seules, comme greycard les écrit pour une photo notée (schéma 10).
    const RATED: &str = r#"{ "floors": {"read": 10, "write": 10},
      "meta": {"rating": 3, "flag": "pick", "label": "red", "keywords": [], "title": "", "caption": ""},
      "meta_at": {"rating": "1760000005 822de540e37b937612979a778e7ca4f3 4d067153"},
      "saved": 1,
      "revisions": ["822de540e37b937612979a778e7ca4f3 1760000005 myhost"] }"#;

    /// Un vrai développement (extrait de `states-at-10.gcd`, fixture de greycard).
    const DEVELOPED: &str = r#"{ "floors": {"read": 10, "write": 10},
      "current": {"light": {"exposure": -0.1}, "placed_under": 1, "process": 1, "version": 10},
      "last_export": {"file": "/out/frame.jpg", "preset": "Web", "at": 1800000000},
      "history": [{"process": 1, "version": 10, "id": "6b48"},
                  {"light": {"exposure": 0.4}, "process": 1, "version": 10, "id": "62a3", "parent": "6b48"}],
      "snapshots": [], "saved": 3 }"#;

    #[test]
    fn ratings_are_read_from_the_meta_block() {
        let notes = parse(RATED).unwrap();
        assert_eq!(notes.stars, 3);
        assert_eq!(notes.flag, Flag::Accepted);
        assert_eq!(notes.colors, [Color::Red]);
        let reject =
            parse(r#"{"meta": {"rating": 0, "flag": "reject", "label": "none"}}"#).unwrap();
        assert_eq!(reject.flag, Flag::Rejected);
        assert!(reject.colors.is_empty());
        // Sans `meta` (un export seul) : aucune note.
        assert_eq!(
            parse(r#"{"saved": 1, "last_export": {}}"#).unwrap(),
            Notes::default()
        );
        assert!(parse("[]").is_err());
    }

    #[test]
    fn only_a_real_edit_is_a_development() {
        assert!(is_development(DEVELOPED));
        assert!(!is_development(RATED), "notes seules");
        // L'état par défaut enregistré par un export depuis l'interface : rien.
        assert!(!is_development(
            r#"{"current": {"process": 1, "version": 10}}"#
        ));
        assert!(!is_development(
            r#"{"current": {"process": 1, "version": 10, "noise": {"learned_strength": 0.5}, "lens": {"enabled": false}}}"#
        ));
        // Le « marqueur d'arrêt » des anciennes versions : pas un historique.
        assert!(!is_development(r#"{"history": [{"version": 10}]}"#));
        // Un instantané, ou une version retouchée : oui.
        assert!(is_development(r#"{"snapshots": [{"name": "a"}]}"#));
        assert!(is_development(
            r#"{"versions": [{"id": "ab", "name": "Warm", "line": {"current": {"white": {"temperature": 6000}, "version": 10}}}]}"#
        ));
        assert!(!is_development(
            r#"{"versions": [{"id": "ab", "name": "V", "line": {}}]}"#
        ));
        assert!(!is_development("pas du json"));
    }

    #[test]
    fn a_rating_does_not_change_what_is_developed() {
        // Retour du 05/12/2026 : noter dans Greycard rendait le rendu « à refaire ».
        let rated = r#"{"meta": {"rating": 5}, "meta_at": {"rating": "2"}, "saved": 4, "revisions": ["b"], "current": {"light": {"exposure": -0.1}, "version": 10}}"#;
        assert_eq!(
            development_content(DEVELOPED).map(|c| c.contains("exposure")),
            Some(true)
        );
        let base = r#"{"meta": {"rating": 3}, "saved": 3, "current": {"light": {"exposure": -0.1}, "version": 10}}"#;
        assert_eq!(development_content(rated), development_content(base));
        let edited = base.replace("-0.1", "0.4");
        assert_ne!(development_content(&edited), development_content(base));
        assert_eq!(development_content("pas du json"), None);
    }

    #[test]
    fn greycard_s_fingerprint_of_the_xmp_is_recomputed() {
        // Retour du 05/12/2026, valeurs réelles : le XMP de 17 573 octets du dossier de
        // l'utilisateur, `afb51e43ed10f8ac` dans son `.gcd`. Ici, un contenu connu.
        assert_eq!(fnv1a(b""), "cbf29ce484222325");
        assert_eq!(fnv1a(b"a"), "af63dc4c8601ec8c");
        let dir = tempfile::tempdir().unwrap();
        let xmp = br#"<x:xmpmeta xmlns:x="adobe:ns:meta/"/>"#;
        std::fs::write(dir.path().join("A.RAF.xmp"), xmp).unwrap();
        let gcd = |len: usize, hash: &str| {
            format!(r#"{{"xmp": {{"file": "A.RAF.xmp", "len": {len}, "hash": "{hash}"}}}}"#)
        };
        assert!(saw_current_xmp(&gcd(xmp.len(), &fnv1a(xmp)), dir.path()));
        assert!(
            !saw_current_xmp(&gcd(xmp.len(), "0000000000000000"), dir.path()),
            "autre contenu"
        );
        assert!(!saw_current_xmp(
            &gcd(xmp.len() + 1, &fnv1a(xmp)),
            dir.path()
        ));
        assert!(
            !saw_current_xmp(r#"{"meta": {}}"#, dir.path()),
            "sans empreinte"
        );
        assert!(!saw_current_xmp(
            r#"{"xmp": {"file": "../x.xmp", "len": 1, "hash": "0"}}"#,
            dir.path()
        ));
    }

    #[test]
    fn the_sidecar_is_beside_the_photo_or_in_the_hidden_folder() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("IMG.RAF");
        let [beside, hidden] = paths(&image);
        assert_eq!(beside, dir.path().join("IMG.RAF.gcd"));
        assert_eq!(hidden, dir.path().join(".greycard").join("IMG.RAF.gcd"));
        assert_eq!(find(&image), None);
        std::fs::create_dir(dir.path().join(".greycard")).unwrap();
        std::fs::write(&hidden, RATED).unwrap();
        assert_eq!(find(&image), Some(hidden.clone()));
        std::fs::write(&beside, RATED).unwrap();
        // Les deux, même date ou plus récent à côté : celui d'à côté.
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::File::options()
            .write(true)
            .open(&hidden)
            .unwrap()
            .set_modified(old)
            .unwrap();
        assert_eq!(find(&image), Some(beside));
    }
}
