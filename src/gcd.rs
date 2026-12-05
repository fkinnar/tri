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

// --- Écriture des notes (#624, retour du 05/12/2026) -----------------------------------
//
// Greycard garde en mémoire les photos qu'il a lues et ne relit pas un XMP dont il a déjà
// pris l'empreinte : `tri` écrit donc aussi la note dans le `.gcd`. Recette lue dans son
// code (`greycard-edit/src/meta.rs`, `sync.rs`, `sidecar.rs`, `sidecar/checked.rs`) :
// une **nouvelle révision** ajoutée à la fin de `revisions`, `meta_at` de chaque champ
// changé daté et lié à elle, `saved` + 1, et **tout le reste du fichier intact octet pour
// octet** (Greycard compare les octets de ses lignes de retouche : un fichier réécrit en
// entier serait mis de côté en `.gcd.other` par sa fenêtre ouverte). Avec la révision,
// une fenêtre de Greycard ouverte sur la photo fusionne note par note à son prochain
// enregistrement, la plus récente gagnant.

/// Révisions gardées au plus (Greycard retire les plus anciennes au-delà).
const MAX_REVISIONS: usize = 200;

/// Plage d'octets de la valeur de chaque clé du premier niveau de l'objet `text`.
fn top_level(text: &str) -> Option<Vec<(String, std::ops::Range<usize>)>> {
    let b = text.as_bytes();
    let mut i = text.find('{')? + 1;
    let mut out = Vec::new();
    let skip_ws = |i: &mut usize| {
        while *i < b.len() && (b[*i] as char).is_ascii_whitespace() {
            *i += 1;
        }
    };
    let string_end = |mut i: usize| -> Option<usize> {
        // `i` sur le guillemet ouvrant ; renvoie l'indice après le guillemet fermant.
        i += 1;
        while i < b.len() {
            match b[i] {
                b'\\' => i += 2,
                b'"' => return Some(i + 1),
                _ => i += 1,
            }
        }
        None
    };
    loop {
        skip_ws(&mut i);
        match b.get(i)? {
            b'}' => return Some(out),
            b',' => {
                i += 1;
                continue;
            }
            b'"' => {}
            _ => return None,
        }
        let key_end = string_end(i)?;
        let key: String = serde_json::from_str(&text[i..key_end]).ok()?;
        i = key_end;
        skip_ws(&mut i);
        (b.get(i)? == &b':').then_some(())?;
        i += 1;
        skip_ws(&mut i);
        let start = i;
        let mut depth = 0usize;
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i = string_end(i)?;
                    continue;
                }
                b'{' | b'[' => depth += 1,
                b'}' | b']' if depth > 0 => depth -= 1,
                b',' | b'}' if depth == 0 => break,
                _ => {}
            }
            i += 1;
        }
        let mut end = i;
        while end > start && (b[end - 1] as char).is_ascii_whitespace() {
            end -= 1;
        }
        out.push((key, start..end));
    }
}

/// Le texte `text` avec les valeurs des clés `values` du premier niveau remplacées (les
/// clés absentes ajoutées à la fin), le reste intact.
fn splice(text: &str, values: &[(&str, String)]) -> Option<String> {
    let spans = top_level(text)?;
    let mut out = text.to_string();
    let mut missing = Vec::new();
    // De la fin vers le début : les plages restent justes.
    let mut found: Vec<(std::ops::Range<usize>, &String)> = Vec::new();
    for (key, value) in values {
        match spans.iter().find(|(k, _)| k == key) {
            Some((_, range)) => found.push((range.clone(), value)),
            None => missing.push((*key, value)),
        }
    }
    found.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    for (range, value) in found {
        out.replace_range(range, value);
    }
    if !missing.is_empty() {
        let close = out.rfind('}')?;
        let mut tail = out[..close].trim_end().to_string();
        for (key, value) in missing {
            tail.push_str(&format!(
                ",\n  {}: {value}",
                serde_json::to_string(key).ok()?
            ));
        }
        tail.push_str("\n}");
        tail.push_str(&out[close + 1..]);
        out = tail;
    }
    Some(out)
}

/// Les 8 premiers chiffres hexadécimaux de BLAKE3 du JSON compact de `value` : l'ancienne
/// valeur d'un champ, dans `meta_at` (`"4"` → `e67a9c45`).
fn was(value: &Value) -> String {
    let json = serde_json::to_string(value).unwrap_or_default();
    blake3::hash(json.as_bytes()).to_hex()[..8].to_string()
}

/// Nom de la machine, comme Greycard le note dans ses révisions.
fn host() -> String {
    #[cfg(unix)]
    {
        let mut buf = [0u8; 256];
        // SAFETY : tampon local de la taille donnée.
        if unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len()) } == 0 {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            return String::from_utf8_lossy(&buf[..end]).trim().to_string();
        }
    }
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "tri".into())
}

/// Une révision nouvelle : 32 chiffres hexadécimaux, uniques (Greycard ne les vérifie pas
/// dans ses versions publiées).
fn new_revision(path: &Path, now: u64) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let seed = format!(
        "tri;{};{now};{nanos};{};{}",
        path.display(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    blake3::hash(seed.as_bytes()).to_hex()[..32].to_string()
}

/// Les valeurs des notes `notes` dans le `meta` de Greycard.
fn meta_values(notes: &Notes) -> [(&'static str, Value); 3] {
    let flag = match notes.flag {
        Flag::None => "none",
        Flag::Accepted => "pick",
        Flag::Rejected => "reject",
    };
    let label = notes.colors.first().map_or("none", |c| color_name(*c));
    [
        ("rating", Value::from(notes.stars.min(5))),
        ("flag", Value::from(flag)),
        ("label", Value::from(label)),
    ]
}

/// Le contenu `json` d'un `.gcd` avec `notes` (étoiles, drapeau, première couleur) dans
/// son `meta`, selon la recette de Greycard ; `None` s'il n'y a rien à changer. `path`
/// sert à rendre la révision unique.
pub fn apply(json: &str, notes: &Notes, path: &Path) -> io::Result<Option<String>> {
    let map = object(json)?;
    // Un fichier d'une version de Greycard plus récente : pas touché.
    let floor = |k: &str| {
        map.get("floors")
            .and_then(|f| f.get(k))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    };
    if floor("read") > 10 || floor("write") > 10 {
        return Err(invalid("gcd : version de Greycard plus récente"));
    }
    let mut meta = match map.get("meta") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let defaults = [
        ("rating", Value::from(0)),
        ("flag", Value::from("none")),
        ("label", Value::from("none")),
        ("keywords", Value::Array(Vec::new())),
        ("title", Value::from("")),
        ("caption", Value::from("")),
    ];
    let old = |k: &str| {
        meta.get(k).cloned().unwrap_or_else(|| {
            defaults
                .iter()
                .find(|(d, _)| *d == k)
                .map(|(_, v)| v.clone())
                .unwrap_or(Value::Null)
        })
    };
    let changed: Vec<(&str, Value, Value)> = meta_values(notes)
        .into_iter()
        .map(|(k, v)| (k, old(k), v))
        .filter(|(_, was, now)| was != now)
        .collect();
    if changed.is_empty() {
        return Ok(None);
    }
    // L'heure : après toutes celles du fichier.
    let mut meta_at = match map.get("meta_at") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let first_number = |s: &str| {
        s.split_whitespace()
            .next()
            .and_then(|n| n.parse::<u64>().ok())
    };
    let mut revisions: Vec<Value> = map
        .get("revisions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let latest = meta_at
        .values()
        .filter_map(Value::as_str)
        .filter_map(first_number)
        .chain(
            revisions
                .last()
                .and_then(Value::as_str)
                .and_then(|r| r.split_whitespace().nth(1))
                .and_then(|n| n.parse::<u64>().ok()),
        )
        .max()
        .unwrap_or(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
        .max(latest + 1);
    let revision = new_revision(path, now);
    // Les six champs de base, toujours ensemble.
    for (k, v) in defaults {
        meta.entry(k).or_insert(v);
    }
    for (k, was_value, now_value) in &changed {
        meta.insert(k.to_string(), now_value.clone());
        meta_at.insert(
            k.to_string(),
            Value::from(format!("{now} {revision} {}", was(was_value))),
        );
    }
    revisions.push(Value::from(format!("{revision} {now} {}", host())));
    if revisions.len() > MAX_REVISIONS {
        revisions.drain(..revisions.len() - MAX_REVISIONS);
    }
    let saved = map.get("saved").and_then(Value::as_u64).unwrap_or(0) + 1;
    let pretty = |v: &Value| serde_json::to_string(v).map_err(invalid);
    let values = [
        ("meta", pretty(&Value::Object(meta))?),
        ("meta_at", pretty(&Value::Object(meta_at))?),
        ("saved", saved.to_string()),
        ("revisions", pretty(&Value::Array(revisions))?),
    ];
    splice(json, &values)
        .map(Some)
        .ok_or_else(|| invalid("gcd : JSON illisible"))
}

/// Écrit `notes` dans le `.gcd` existant `path` ([`apply`]) : remplacé d'un coup (fichier
/// temporaire dans le même dossier, renommé). Vrai si le fichier a changé.
pub fn write(path: &Path, notes: &Notes) -> io::Result<bool> {
    let json = std::fs::read_to_string(path)?;
    let Some(new) = apply(&json, notes, path)? else {
        return Ok(false);
    };
    crate::store::write_atomic(path, new.as_bytes())?;
    crate::cache::forget_stamps([path]);
    Ok(true)
}

/// Crée le `.gcd` `path` avec `notes` seules, comme Greycard pour une photo notée sans
/// être retouchée.
pub fn create(path: &Path, notes: &Notes) -> io::Result<()> {
    let empty = r#"{
  "floors": {
    "read": 10,
    "write": 10
  },
  "saved": 0
}
"#;
    let json = apply(empty, notes, path)?.unwrap_or_else(|| empty.to_string());
    crate::store::write_atomic(path, json.as_bytes())?;
    crate::cache::forget_stamps([path]);
    Ok(())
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

/// Une ligne de développement d'un `.gcd` : `None` pour l'original, sinon l'identifiant et
/// le nom d'une version.
pub type Line = Option<(String, String)>;

/// Les lignes de développement de `json` montrées comme développements (05/12/2026) :
/// `None` pour l'original s'il est retouché ([`is_development`] de sa ligne), puis
/// l'identifiant et le nom de chaque version (toutes : l'utilisateur les a faites exprès),
/// dans l'ordre du fichier. Vide pour des notes seules.
pub fn lines(json: &str) -> Vec<Line> {
    let Ok(map) = object(json) else {
        return Vec::new();
    };
    let main = line_develops(&map).then_some(None);
    let versions = map
        .get("versions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| {
            let id = v.get("id").and_then(Value::as_str)?;
            let name = v.get("name").and_then(Value::as_str).unwrap_or_default();
            (!id.trim().is_empty()).then(|| Some((id.to_string(), name.to_string())))
        });
    main.into_iter().chain(versions).collect()
}

/// [`lines`] du fichier `path` (aucune s'il est illisible).
pub fn file_lines(path: &Path) -> Vec<Line> {
    std::fs::read_to_string(path)
        .map(|json| lines(&json))
        .unwrap_or_default()
}

/// Pour rendre la version `id` : la commande de Greycard la choisit par son nom
/// (`--version-name`, la première si deux ont le même). Sur une **copie de travail**
/// seulement, la version reçoit un nom propre à elle ; renvoie le contenu modifié et ce
/// nom (ordre des clés gardé : `floors` reste en tête).
pub fn select_version(json: &str, id: &str) -> Option<(String, String)> {
    let mut map = object(json).ok()?;
    let name = format!("tri-version-{id}");
    let version = map
        .get_mut("versions")?
        .as_array_mut()?
        .iter_mut()
        .find(|v| v.get("id").and_then(Value::as_str) == Some(id))?
        .as_object_mut()?;
    version.insert("name".into(), Value::String(name.clone()));
    let text = serde_json::to_string_pretty(&Value::Object(map)).ok()?;
    Some((text, name))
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

    /// Un `.gcd` tel que Greycard l'écrit (forme d'un vrai fichier, schéma 10).
    const WRITTEN: &str = r#"{
  "floors": {
    "read": 10,
    "write": 10
  },
  "current": {
    "bw": {
      "enabled": true,
      "weights": [0.0,0.0,0.0,-0.51915437,0.0,0.0,0.0,0.0]
    },
    "process": 4,
    "version": 10
  },
  "id": "94e0184823df7f7e",
  "history": [
    {
      "process": 4,
      "version": 10,
      "id": "46222939f68f7e0f"
    }
  ],
  "snapshots": [],
  "meta": {
    "rating": 4,
    "flag": "none",
    "label": "none",
    "keywords": [
      "raf"
    ],
    "title": "",
    "caption": ""
  },
  "meta_at": {
    "rating": "1796484307 bd6849d0f8b979fd7c6b266bd8a13ecc 4d067153"
  },
  "xmp": {
    "file": "A.RAF.xmp",
    "len": 17573,
    "hash": "afb51e43ed10f8ac"
  },
  "saved": 10,
  "revisions": [
    "bd6849d0f8b979fd7c6b266bd8a13ecc 1796484307 machine"
  ]
}
"#;

    #[test]
    fn a_rating_is_written_the_way_greycard_merges_it() {
        // Retour du 05/12/2026 : Greycard ne relit pas un XMP dont il a l'empreinte ; la
        // note va dans le `.gcd`, avec une révision, `meta_at` daté, `saved` + 1, le reste
        // intact octet pour octet.
        let five = Notes {
            stars: 5,
            flag: Flag::Accepted,
            colors: vec![Color::Red],
        };
        let out = apply(WRITTEN, &five, Path::new("/p/A.RAF.gcd"))
            .unwrap()
            .expect("changé");
        let read = parse(&out).unwrap();
        assert_eq!(
            (read.stars, read.flag, read.colors),
            (5, Flag::Accepted, vec![Color::Red])
        );
        let map = object(&out).unwrap();
        let old = object(WRITTEN).unwrap();
        // Le reste, octet pour octet : les lignes de retouche et l'empreinte du XMP.
        let spans = |text: &str| top_level(text).unwrap();
        for key in ["floors", "current", "id", "history", "snapshots", "xmp"] {
            let value = |text: &str| {
                let (_, r) = spans(text).into_iter().find(|(k, _)| k == key).unwrap();
                text[r].to_string()
            };
            assert_eq!(value(&out), value(WRITTEN), "{key}");
        }
        assert!(
            out.trim_start().starts_with("{\n  \"floors\""),
            "floors en tête"
        );
        assert_eq!(map["saved"], 11);
        let revisions = map["revisions"].as_array().unwrap();
        assert_eq!(revisions.len(), 2);
        let last = revisions[1].as_str().unwrap();
        let (rev, rest) = last.split_once(' ').unwrap();
        assert_eq!(rev.len(), 32);
        assert!(
            rev.bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
        let secs: u64 = rest.split_whitespace().next().unwrap().parse().unwrap();
        assert!(secs > 1796484307);
        // Chaque champ changé : daté, lié à la révision, l'ancienne valeur en empreinte
        // (`4` → `e67a9c45`, `"none"` → `32f48bf1`, lus dans les fichiers de Greycard).
        let at = |k: &str| map["meta_at"][k].as_str().unwrap().to_string();
        assert_eq!(at("rating"), format!("{secs} {rev} e67a9c45"));
        assert_eq!(at("flag"), format!("{secs} {rev} 32f48bf1"));
        assert_eq!(at("label"), format!("{secs} {rev} 32f48bf1"));
        // Les autres champs de `meta` gardés.
        assert_eq!(map["meta"]["keywords"], old["meta"]["keywords"]);
        // Rien de changé : rien d'écrit.
        let same = Notes {
            stars: 4,
            ..Notes::default()
        };
        assert_eq!(
            apply(WRITTEN, &same, Path::new("/p/A.RAF.gcd")).unwrap(),
            None
        );
        // Une version plus récente de Greycard : pas touché.
        let newer = WRITTEN.replace("\"read\": 10", "\"read\": 11");
        assert!(apply(&newer, &five, Path::new("/p/A.RAF.gcd")).is_err());
    }

    /// L'original retouché et deux versions (même forme que dans Greycard 0.13).
    const VERSIONS: &str = r#"{
  "floors": {"read": 10, "write": 10},
  "current": {"light": {"exposure": -1.0}, "process": 4, "version": 10},
  "versions": [
    {"id": "0123456789abcdef", "name": "Warm", "made": 1796400000,
     "line": {"current": {"light": {"exposure": 1.0}, "process": 4, "version": 10}}},
    {"id": "fedcba9876543210", "name": "Warm", "made": 1796400001,
     "line": {"current": {"process": 4, "version": 10}}}
  ],
  "saved": 3
}"#;

    #[test]
    fn versions_are_developments_of_their_own() {
        // 05/12/2026 : l'original s'il est retouché, puis chaque version, nom compris.
        assert_eq!(
            lines(VERSIONS),
            [
                None,
                Some(("0123456789abcdef".into(), "Warm".into())),
                Some(("fedcba9876543210".into(), "Warm".into())),
            ]
        );
        // Original non retouché : ses versions seules ; des notes seules : rien.
        let untouched = VERSIONS.replace(r#""light": {"exposure": -1.0}, "#, "");
        assert_eq!(lines(&untouched).len(), 2);
        assert!(lines(RATED).is_empty());
        // Rendue par son nom : unique sur la copie de travail, même si deux versions
        // portent le même ; `floors` reste en tête, le reste inchangé.
        let (text, name) = select_version(VERSIONS, "fedcba9876543210").unwrap();
        assert_eq!(name, "tri-version-fedcba9876543210");
        assert!(
            text.trim_start()[1..]
                .trim_start()
                .starts_with(r#""floors""#)
        );
        let map = object(&text).unwrap();
        let names: Vec<&str> = map["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["Warm", name.as_str()]);
        assert_eq!(map["saved"], 3);
        assert!(select_version(VERSIONS, "0000000000000000").is_none());
    }

    #[test]
    fn a_rated_only_gcd_is_created_like_greycard_s() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("A.RAF.gcd");
        let three = Notes {
            stars: 3,
            ..Notes::default()
        };
        create(&path, &three).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.trim_start().starts_with("{\n  \"floors\""));
        assert_eq!(read(&path).unwrap().stars, 3);
        assert!(!is_development(&text), "notes seules");
        let map = object(&text).unwrap();
        assert_eq!(map["saved"], 1);
        assert_eq!(map["revisions"].as_array().unwrap().len(), 1);
        assert!(
            map["meta_at"].get("flag").is_none(),
            "seulement ce qui a changé"
        );
        // Puis écrit : changé, relu.
        let four = Notes {
            stars: 4,
            ..Notes::default()
        };
        assert!(write(&path, &four).unwrap());
        assert_eq!(read(&path).unwrap().stars, 4);
        assert!(!write(&path, &four).unwrap(), "inchangé : pas réécrit");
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
