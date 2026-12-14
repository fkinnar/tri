//! Notes de tri (étoiles, couleurs, accepté / rejeté) dans les sidecars XMP.
//!
//! Principe : ne toucher qu'à nos champs. Le XMP est relu événement par événement et
//! réécrit à l'identique (espaces, commentaires, historique darktable, mots-clés…), sauf
//! les champs de notation. Les champs sont reconnus par leur espace de noms, pas par leur
//! préfixe (Bridge écrit `xap:` au lieu de `xmp:`), sous forme d'attribut
//! (`xmp:Rating="3"`) comme d'élément (`<xmp:Rating>3</xmp:Rating>`). Un sidecar mal formé
//! n'est jamais réécrit. Voir `doc/en/xmp.md`.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::reader::Reader;
use quick_xml::{Writer, XmlVersion};

/// Espaces de noms utilisés.
pub mod ns {
    /// RDF.
    pub const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
    /// XMP de base : `Rating`, `Label`.
    pub const XMP: &str = "http://ns.adobe.com/xap/1.0/";
    /// Adobe Dynamic Media : `pick`, `good` (drapeau de Lightroom Classic ≥ 13.2).
    pub const XMP_DM: &str = "http://ns.adobe.com/xmp/1.0/DynamicMedia/";
    /// digiKam : `PickLabel`, `ColorLabel`.
    pub const DIGIKAM: &str = "http://www.digikam.org/ns/1.0/";
    /// darktable : `colorlabels`.
    pub const DARKTABLE: &str = "http://darktable.sf.net/";
    /// tri : étoiles d'une photo rejetée (`RatingBeforeReject`).
    pub const TRI: &str = "urn:tri:xmp:1.0";
    /// greycard : `Flag` (`pick` / `reject` ; #624, lu dans son code le 05/12/2026).
    pub const GREYCARD: &str = "https://greycard.org/ns/1.0/";
}

/// Drapeau d'une photo.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Flag {
    /// Ni accepté ni rejeté.
    #[default]
    None,
    /// Accepté (gardé).
    Accepted,
    /// Rejeté.
    Rejected,
}

/// Couleur d'une photo (les cinq couleurs communes à Lightroom, darktable et Capture One).
/// En TOML et en JSON : `"red"`, `"yellow"`… (l'ancienne graphie `"Red"` reste lue :
/// vues par dossier enregistrées avant le 31/10/2026).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Color {
    /// Rouge.
    #[serde(rename = "red", alias = "Red")]
    Red,
    /// Jaune.
    #[serde(rename = "yellow", alias = "Yellow")]
    Yellow,
    /// Vert.
    #[serde(rename = "green", alias = "Green")]
    Green,
    /// Bleu.
    #[serde(rename = "blue", alias = "Blue")]
    Blue,
    /// Violet.
    #[serde(rename = "purple", alias = "Purple")]
    Purple,
}

impl Color {
    /// Toutes les couleurs, dans l'ordre de darktable (0 = rouge … 4 = violet).
    pub const ALL: [Color; 5] = [
        Color::Red,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Purple,
    ];

    /// Nom dans `xmp:Label` (Lightroom, Capture One, darktable en lecture).
    pub fn label(self) -> &'static str {
        match self {
            Color::Red => "Red",
            Color::Yellow => "Yellow",
            Color::Green => "Green",
            Color::Blue => "Blue",
            Color::Purple => "Purple",
        }
    }

    /// Identifiant en TOML et en JSON (`"red"`…), celui de `serde`.
    pub fn id(self) -> &'static str {
        match self {
            Color::Red => "red",
            Color::Yellow => "yellow",
            Color::Green => "green",
            Color::Blue => "blue",
            Color::Purple => "purple",
        }
    }

    /// Couleur d'un identifiant (`"red"`, ou l'ancienne graphie `"Red"`).
    pub fn from_id(id: &str) -> Option<Color> {
        Color::ALL
            .into_iter()
            .find(|c| c.id().eq_ignore_ascii_case(id.trim()))
    }

    /// Numéro dans `darktable:colorlabels`.
    pub fn darktable(self) -> u8 {
        self as u8
    }

    /// Numéro dans `digiKam:ColorLabel` (1 rouge, 3 jaune, 4 vert, 5 bleu, 6 magenta).
    pub fn digikam(self) -> u8 {
        match self {
            Color::Red => 1,
            Color::Yellow => 3,
            Color::Green => 4,
            Color::Blue => 5,
            Color::Purple => 6,
        }
    }

    fn from_label(s: &str) -> Option<Color> {
        Color::ALL
            .into_iter()
            .find(|c| c.label().eq_ignore_ascii_case(s.trim()))
    }

    fn from_darktable(n: i64) -> Option<Color> {
        Color::ALL
            .into_iter()
            .find(|c| i64::from(c.darktable()) == n)
    }

    fn from_digikam(n: i64) -> Option<Color> {
        Color::ALL.into_iter().find(|c| i64::from(c.digikam()) == n)
    }
}

/// Notes d'une photo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Étoiles, 0 à 5. Conservées quand la photo est rejetée.
    pub stars: u8,
    /// Accepté, rejeté ou rien.
    pub flag: Flag,
    /// Couleurs, triées, sans doublon (une seule par défaut ; plusieurs si l'interface le
    /// permet).
    pub colors: Vec<Color>,
}

impl Notes {
    /// Notes vides (constante, pour les prêter sans allocation).
    pub const EMPTY: Notes = Notes {
        stars: 0,
        flag: Flag::None,
        colors: Vec::new(),
    };

    /// Change les étoiles (0 à 5, au-delà ramené à 5). Le drapeau ne change pas : une photo
    /// rejetée garde ses étoiles pour le jour où le rejet est annulé.
    pub fn set_stars(&mut self, stars: u8) {
        self.stars = stars.min(5);
    }

    /// Ajoute ou retire `color`. Avec `multiple` faux, une photo n'a qu'une couleur : une
    /// autre couleur remplace la précédente, la même la retire (comme Lightroom).
    pub fn toggle_color(&mut self, color: Color, multiple: bool) {
        if let Some(i) = self.colors.iter().position(|&c| c == color) {
            self.colors.remove(i);
        } else if multiple {
            self.colors.push(color);
            self.colors.sort();
        } else {
            self.colors = vec![color];
        }
    }

    /// Une étoile de plus (`up`) ou de moins, entre 0 et 5 (25/11/2026 : en cours de tri,
    /// la même touche d'une passe à l'autre).
    pub fn step_stars(&mut self, up: bool) {
        self.stars = if up {
            (self.stars + 1).min(5)
        } else {
            self.stars.saturating_sub(1)
        };
    }

    /// Rang dans `order` de la plus haute couleur de la photo (la plus loin dans la
    /// liste) ; `None` sans couleur de la liste.
    pub fn color_rank(&self, order: &[Color]) -> Option<usize> {
        self.colors
            .iter()
            .filter_map(|c| order.iter().position(|k| k == c))
            .max()
    }

    /// Couleur suivante (`up`) ou précédente dans `order` (`[sort] color_order`) : sans
    /// couleur, la première de la liste, la suivante… ; en descendant, la première
    /// redevient « sans couleur ». Au bout de la liste, rien ne change. La nouvelle couleur
    /// remplace celles de la liste ; les couleurs hors de la liste restent avec `multiple`
    /// (plusieurs couleurs par photo), sinon la photo n'en a qu'une.
    pub fn step_color(&mut self, order: &[Color], up: bool, multiple: bool) {
        if order.is_empty() {
            return;
        }
        let new = match (self.color_rank(order), up) {
            (None, false) => return,
            (None, true) => Some(order[0]),
            (Some(i), true) => Some(order[(i + 1).min(order.len() - 1)]),
            (Some(0), false) => None,
            (Some(i), false) => Some(order[i - 1]),
        };
        if multiple {
            self.colors.retain(|c| !order.contains(c));
        } else {
            self.colors.clear();
        }
        if let Some(color) = new {
            self.colors.push(color);
            self.colors.sort();
        }
    }

    /// Retire toutes les couleurs.
    pub fn clear_colors(&mut self) {
        self.colors.clear();
    }

    /// Vrai si la photo porte la couleur `color`.
    pub fn has_color(&self, color: Color) -> bool {
        self.colors.contains(&color)
    }
}

/// Erreurs du module xmp.
#[derive(Debug)]
pub enum XmpError {
    /// Lecture ou écriture du fichier.
    Io(io::Error),
    /// XML mal formé : le sidecar n'est pas modifié.
    Malformed(String),
    /// Aucun `rdf:Description` : pas un paquet XMP utilisable, le sidecar n'est pas modifié.
    NoDescription,
    /// Erreur déjà décrite, rapportée pour une image précise (notes d'un dossier).
    Image {
        /// Image concernée.
        image: PathBuf,
        /// Description de l'erreur.
        message: String,
    },
}

impl fmt::Display for XmpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{}", crate::t!("xmp-io", error = e.to_string())),
            Self::Malformed(e) => {
                write!(f, "{}", crate::t!("xmp-malformed", error = e.to_string()))
            }
            Self::NoDescription => write!(f, "{}", crate::t!("xmp-no-description")),
            Self::Image { image, message } => write!(f, "{} : {message}", image.display()),
        }
    }
}

impl std::error::Error for XmpError {}

impl From<io::Error> for XmpError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<quick_xml::Error> for XmpError {
    fn from(e: quick_xml::Error) -> Self {
        Self::Malformed(e.to_string())
    }
}

/// `Result` spécialisé pour le module xmp.
pub type Result<T> = std::result::Result<T, XmpError>;

/// Champ qui porte une couleur, pour l'ordre de lecture en mode une couleur
/// (`[xmp] color_sources`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorSource {
    /// `darktable:colorlabels` quand il porte une seule couleur.
    Darktable,
    /// `xmp:Label` (Lightroom, Capture One, XnView…).
    Label,
    /// `digiKam:ColorLabel`.
    Digikam,
}

impl ColorSource {
    /// Toutes, dans l'ordre par défaut.
    pub const ALL: [ColorSource; 3] = [
        ColorSource::Darktable,
        ColorSource::Label,
        ColorSource::Digikam,
    ];

    /// Identifiant dans la configuration.
    pub fn id(self) -> &'static str {
        match self {
            ColorSource::Darktable => "darktable",
            ColorSource::Label => "label",
            ColorSource::Digikam => "digikam",
        }
    }

    /// Depuis l'identifiant de la configuration.
    pub fn from_id(id: &str) -> Option<ColorSource> {
        ColorSource::ALL.into_iter().find(|s| s.id() == id)
    }
}

/// Ordre de lecture des couleurs en mode une couleur (`[xmp] color_sources`) : la première
/// source qui porte une couleur l'emporte. darktable réécrit sa liste à chaque changement
/// mais ne touche jamais `xmp:Label` (« géré par une application extérieure ») : un `Label`
/// posé avant par un autre logiciel peut rester en arrière, d'où darktable en tête par
/// défaut. Une source oubliée dans la configuration est ajoutée à la fin, un doublon
/// ignoré.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "Vec<ColorSource>")]
pub struct ColorSources(pub [ColorSource; 3]);

impl ColorSources {
    /// darktable, `xmp:Label`, digiKam.
    pub const DEFAULT: ColorSources = ColorSources(ColorSource::ALL);
}

impl Default for ColorSources {
    fn default() -> ColorSources {
        ColorSources::DEFAULT
    }
}

impl From<Vec<ColorSource>> for ColorSources {
    fn from(list: Vec<ColorSource>) -> ColorSources {
        let mut order: Vec<ColorSource> = Vec::with_capacity(3);
        for s in list.into_iter().chain(ColorSource::ALL) {
            if !order.contains(&s) {
                order.push(s);
            }
        }
        ColorSources([order[0], order[1], order[2]])
    }
}

/// Champs que `tri` gère, par logiciel (`[xmp.fields]`, tous par défaut) : lus et écrits.
/// Un champ décoché est ignoré : ni lu, ni écrit, ni retiré (il reste tel quel), et il
/// sort de l'ordre de lecture des couleurs. `xmp:Rating` (le standard) est toujours géré.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fields {
    /// `xmp:Label` (Lightroom, Capture One, XnView, l'Explorateur Windows…), en mode une
    /// couleur.
    pub label: bool,
    /// `darktable:colorlabels`.
    pub darktable: bool,
    /// `digiKam:ColorLabel` (en mode une couleur) et `digiKam:PickLabel`.
    pub digikam: bool,
    /// `xmpDM:pick` et `xmpDM:good` (Lightroom Classic).
    pub lightroom: bool,
    /// `greycard:Flag` (`pick` / `reject`) : le seul accepté / rejeté que greycard lit
    /// dans un XMP (#624).
    pub greycard: bool,
}

impl Fields {
    /// Tous les champs (défaut).
    pub const ALL: Fields = Fields {
        label: true,
        darktable: true,
        digikam: true,
        lightroom: true,
        greycard: true,
    };
}

impl Default for Fields {
    fn default() -> Fields {
        Fields::ALL
    }
}

/// Règles de lecture et d'écriture des notes (`[xmp] multiple_colors`,
/// `[xmp] color_sources`, `[xmp.fields]`), voir `doc/en/xmp.md`.
///
/// - **Une couleur** : lue dans la première de `sources` qui en porte une ; écrite dans `xmp:Label`, `darktable:colorlabels`
///   et `digiKam:ColorLabel`. Plusieurs couleurs posées dans darktable sont lues toutes
///   (rien n'est perdu à la réécriture).
/// - **Plusieurs** : comme darktable, seul `darktable:colorlabels` est lu (à défaut,
///   `xmp:Label`, puis digiKam) ; écrit, avec `xmp:Label` et `digiKam:ColorLabel` quand
///   l'image n'a qu'une couleur (retirés sans couleur, tels quels avec plusieurs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// Plusieurs couleurs par image (`[xmp] multiple_colors`).
    pub multiple: bool,
    /// Une seule couleur : ordre de lecture (`[xmp] color_sources`).
    pub sources: ColorSources,
    /// Champs écrits (`[xmp.fields]`).
    pub fields: Fields,
}

impl Rules {
    /// Plusieurs couleurs en vigueur : demandées, et darktable géré (sa liste est le seul
    /// champ qui en porte plusieurs) ; sinon une seule.
    pub fn several(&self) -> bool {
        self.multiple && self.fields.darktable
    }
}

/// Règles en vigueur pour tout le processus ([`set_rules`]).
static RULES: std::sync::RwLock<Rules> = std::sync::RwLock::new(Rules {
    multiple: false,
    sources: ColorSources::DEFAULT,
    fields: Fields::ALL,
});

/// Règles utilisées par [`parse`], [`apply`] et tout ce qui lit ou écrit les notes
/// (sidecars, images), réglées au démarrage d'après la configuration.
pub fn set_rules(rules: Rules) {
    *RULES.write().unwrap_or_else(|e| e.into_inner()) = rules;
}

/// Règles en vigueur ([`set_rules`]).
pub fn rules() -> Rules {
    *RULES.read().unwrap_or_else(|e| e.into_inner())
}

/// Convention de nommage des sidecars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Convention {
    /// `IMAGE.RAF.xmp` : darktable, digiKam. Un sidecar par fichier.
    #[default]
    Darktable,
    /// `IMAGE.xmp` : Lightroom, Capture One, Bridge. Partagé par les fichiers de même nom
    /// (le RAF et le JPG d'une paire).
    Adobe,
    /// Les deux (08/11/2026, demandé par l'utilisateur : des sidecars darktable et passer
    /// dans Lightroom ou Capture One) : chaque photo a ses deux sidecars, lus et écrits
    /// ensemble, fusionnés comme toutes les sources ([`crate::reconcile`]).
    Both,
}

impl Convention {
    /// Chemin du sidecar de `image` selon cette convention (les deux : celui de
    /// darktable, voir [`Convention::sidecars`]).
    pub fn sidecar(self, image: &Path) -> PathBuf {
        match self {
            Convention::Darktable | Convention::Both => {
                let mut name = image.as_os_str().to_owned();
                name.push(".xmp");
                PathBuf::from(name)
            }
            Convention::Adobe => image.with_extension("xmp"),
        }
    }

    /// Identifiant dans la configuration (`[xmp] sidecar`).
    pub fn id(self) -> &'static str {
        match self {
            Convention::Darktable => "darktable",
            Convention::Adobe => "adobe",
            Convention::Both => "both",
        }
    }

    /// Chemins des sidecars de `image` selon cette convention : un, ou deux pour
    /// [`Convention::Both`].
    pub fn sidecars(self, image: &Path) -> Vec<PathBuf> {
        match self {
            Convention::Both => vec![
                Convention::Darktable.sidecar(image),
                Convention::Adobe.sidecar(image),
            ],
            single => vec![single.sidecar(image)],
        }
    }

    /// Convention à laquelle correspond le sidecar `sidecar` de `image`.
    pub fn of(image: &Path, sidecar: &Path) -> Convention {
        let darktable = Convention::Darktable.sidecar(image);
        let same = |a: &Path, b: &Path| {
            a.as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
        };
        if same(sidecar, &darktable) {
            Convention::Darktable
        } else {
            Convention::Adobe
        }
    }
}

/// Fichiers `.xmp` d'un dossier, indexés par nom en minuscules : une seule lecture du
/// dossier pour tout un dossier d'images, et les vrais noms du disque, quelle que soit la
/// casse (sur macOS, `IMG.XMP` et `IMG.xmp` désignent le même fichier ; sur Linux, deux).
/// Aussi les réglages des autres logiciels de développement, qui suivent l'image
/// ([`SidecarIndex::companions`]).
#[derive(Clone, Debug, Default)]
pub struct SidecarIndex {
    by_lowercase: std::collections::HashMap<String, Vec<PathBuf>>,
    /// Réglages des autres logiciels (`.pp3`, `.arp`, `.cos` de Capture One), par nom en
    /// minuscules.
    others: std::collections::HashMap<String, Vec<PathBuf>>,
}

/// Extensions des réglages d'autres logiciels, ajoutées au nom complet de l'image
/// (`IMG.RAF.pp3`) : RawTherapee, ART, et Capture One (dans `CaptureOne/Settings…/`).
const OTHER_SETTINGS: &[&str] = &[".pp3", ".arp", ".cos", ".rrdata", ".gcd"];

/// Dossier des réglages de Capture One (session) à côté des images.
const CAPTURE_ONE_DIR: &str = "CaptureOne";

impl SidecarIndex {
    /// Index des sidecars du dossier `dir` (vide si illisible).
    pub fn new(dir: &Path) -> SidecarIndex {
        let mut by_lowercase: std::collections::HashMap<String, Vec<PathBuf>> =
            std::collections::HashMap::new();
        let mut others: std::collections::HashMap<String, Vec<PathBuf>> =
            std::collections::HashMap::new();
        let mut capture_one = Vec::new();
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".xmp") {
                by_lowercase.entry(name).or_default().push(entry.path());
            } else if OTHER_SETTINGS.iter().any(|e| name.ends_with(e)) {
                others.entry(name).or_default().push(entry.path());
            } else if name == CAPTURE_ONE_DIR.to_lowercase() {
                capture_one.push(entry.path());
            } else if name == crate::gcd::FOLDER {
                // greycard (#624) : `.greycard/IMG.RAF.gcd`, rangé comme s'il était à côté.
                for e in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                    let n = e.file_name().to_string_lossy().to_lowercase();
                    if n.ends_with(".gcd") {
                        others.entry(n).or_default().push(e.path());
                    }
                }
            }
        }
        // Capture One : `CaptureOne/Settings153/IMG.RAF.cos` (un dossier par version).
        for settings in capture_one
            .iter()
            .flat_map(fs::read_dir)
            .flatten()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .to_lowercase()
                    .starts_with("settings")
            })
        {
            for entry in fs::read_dir(settings.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".cos") {
                    others.entry(name).or_default().push(entry.path());
                }
            }
        }
        SidecarIndex {
            by_lowercase,
            others,
        }
    }

    /// Fichiers qui accompagnent `image` et doivent la suivre (déplacement, copie,
    /// renommage, corbeille ; demandé le 29/10/2026 : « si on a créé un clone, c'est pour
    /// une bonne raison ») : ses sidecars XMP ([`SidecarIndex::sidecars`]), ses clones
    /// darktable ([`SidecarIndex::clones`]), et les réglages de RawTherapee
    /// (`IMG.RAF.pp3`), d'ART (`IMG.RAF.arp`), de greycard (`IMG.RAF.gcd`, à côté ou dans
    /// `.greycard/`) et de Capture One (`CaptureOne/Settings…/IMG.RAF.cos`).
    pub fn companions(&self, image: &Path) -> Vec<PathBuf> {
        let mut found = self.sidecars(image);
        found.extend(self.clones(image).into_iter().map(|(_, path)| path));
        found.extend(
            self.rapidraw_copies(image)
                .into_iter()
                .map(|(_, path)| path),
        );
        if let Some(name) = image.file_name() {
            let name = name.to_string_lossy().to_lowercase();
            for extension in OTHER_SETTINGS {
                let key = format!("{name}{extension}");
                for path in self.others.get(&key).into_iter().flatten() {
                    if !found.contains(path) {
                        found.push(path.clone());
                    }
                }
            }
        }
        found
    }

    /// Copies virtuelles RapidRAW de `image`, par identifiant : `IMG.RAF.c33b94.rrdata`
    /// (`IMG.RAF.rrdata` est le développement principal). Retour du 30/10/2026 : elles
    /// restaient derrière l'image déplacée.
    pub fn rapidraw_copies(&self, image: &Path) -> Vec<(String, PathBuf)> {
        let Some(name) = image.file_name() else {
            return Vec::new();
        };
        let prefix = format!("{}.", name.to_string_lossy().to_lowercase());
        let mut copies: Vec<(String, PathBuf)> = self
            .others
            .iter()
            .filter_map(|(key, paths)| {
                let id = key.strip_prefix(&prefix)?.strip_suffix(".rrdata")?;
                // Un identifiant seul (pas `IMG.RAF.pp3.rrdata`, ni vide).
                let ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric());
                ok.then(|| paths.iter().map(move |p| (id.to_string(), p.clone())))
            })
            .flatten()
            .collect();
        copies.sort();
        copies
    }

    /// Clones (« duplicates ») darktable de `image`, par numéro : `IMG_01.RAF.xmp`,
    /// `IMG_02.RAF.xmp`… (`IMG.RAF.xmp` est l'original, numéro 0). Un sidecar d'une
    /// vraie image nommée ainsi (`IMG_01.RAF` existe) n'est pas un clone.
    pub fn clones(&self, image: &Path) -> Vec<(u32, PathBuf)> {
        let (Some(stem), Some(extension)) = (image.file_stem(), image.extension()) else {
            return Vec::new();
        };
        let prefix = format!("{}_", stem.to_string_lossy().to_lowercase());
        let suffix = format!(".{}.xmp", extension.to_string_lossy().to_lowercase());
        let mut clones: Vec<(u32, PathBuf)> = Vec::new();
        for (key, paths) in &self.by_lowercase {
            let Some(number) = key
                .strip_prefix(&prefix)
                .and_then(|rest| rest.strip_suffix(&suffix))
                .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|n| n.parse::<u32>().ok())
            else {
                continue;
            };
            for path in paths {
                // Le nom du sidecar sans `.xmp` : une image qui existe ? Alors pas un clone.
                let own_image = path.with_extension("");
                if !own_image.exists() {
                    clones.push((number, path.clone()));
                }
            }
        }
        clones.sort();
        clones
    }

    /// Le fichier de réglages d'un autre logiciel pour `image`, s'il existe : `IMG.RAF` +
    /// `extension` (`".rrdata"`, `".pp3"`), quelle que soit la casse du nom.
    pub fn setting_file(&self, image: &Path, extension: &str) -> Option<PathBuf> {
        let name = image.file_name()?.to_string_lossy().to_lowercase();
        self.others
            .get(&format!("{name}{extension}"))
            .and_then(|found| found.first().cloned())
    }

    /// Sidecars existants de `image` (dans ce dossier), des deux conventions.
    pub fn sidecars(&self, image: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for convention in [Convention::Darktable, Convention::Adobe] {
            let wanted = convention.sidecar(image);
            let Some(name) = wanted.file_name() else {
                continue;
            };
            let key = name.to_string_lossy().to_lowercase();
            for path in self.by_lowercase.get(&key).into_iter().flatten() {
                if !found.contains(path) {
                    found.push(path.clone());
                }
            }
        }
        found
    }

    /// Le sidecar à lire et à écrire pour `image` : le plus récent des existants, sinon
    /// celui de la convention `default`.
    pub fn sidecar_path(&self, image: &Path, default: Convention) -> PathBuf {
        self.existing_sidecar(image)
            .unwrap_or_else(|| default.sidecar(image))
    }

    /// Le sidecar existant à lire pour `image` (le plus récent s'il y en a deux), sans
    /// toucher au disque s'il n'y en a qu'un ou aucun : sur un disque lent ou un NAS,
    /// chaque accès compte (issue n° 15).
    pub fn existing_sidecar(&self, image: &Path) -> Option<PathBuf> {
        let mut found = self.sidecars(image);
        if found.len() > 1 {
            found.sort_by_key(|p| {
                fs::metadata(p)
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH)
            });
        }
        found.pop()
    }
}

fn index_for(image: &Path) -> SidecarIndex {
    SidecarIndex::new(image.parent().unwrap_or(Path::new(".")))
}

/// Sidecars de `image` sous leur nom exact (`IMG.RAF.xmp`, `IMG.xmp`), s'il y en a :
/// deux accès au disque, au lieu de relire tout le dossier (retour du 29/10/2026 : sur un
/// NAS, des milliers d'entrées relues à chaque image en plein écran). Sans eux, la casse
/// peut différer (`IMG.XMP` sous Linux) : voir [`SidecarIndex`].
fn exact_sidecars(image: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for convention in [Convention::Darktable, Convention::Adobe] {
        let path = convention.sidecar(image);
        crate::io_watch::access("recherche de sidecar", &path);
        if path.is_file() && !found.contains(&path) {
            found.push(path);
        }
    }
    found
}

/// Sidecars existants de `image`, des deux conventions, quelle que soit la casse de leur
/// nom. Cherchés d'abord sous leur nom exact ; sinon relit le dossier : pour tout un
/// dossier, préférer [`SidecarIndex`].
pub fn existing_sidecars(image: &Path) -> Vec<PathBuf> {
    let exact = exact_sidecars(image);
    if exact.is_empty() {
        index_for(image).sidecars(image)
    } else {
        exact
    }
}

/// Le sidecar à lire et à écrire : le plus récent des sidecars existants, sinon celui de la
/// convention `default`. Cherché d'abord sous son nom exact ; sinon relit le dossier :
/// pour tout un dossier, préférer [`SidecarIndex`].
pub fn sidecar_path(image: &Path, default: Convention) -> PathBuf {
    let mut exact = exact_sidecars(image);
    if exact.is_empty() {
        return index_for(image).sidecar_path(image, default);
    }
    if exact.len() > 1 {
        exact.sort_by_key(|p| {
            fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        });
    }
    exact.pop().unwrap_or_else(|| default.sidecar(image))
}

/// Notes de `image`, lues dans son sidecar le plus récent ; notes vides sans sidecar.
pub fn read(image: &Path) -> Result<Notes> {
    read_sidecar(&sidecar_path(image, Convention::default()))
}

/// Notes lues dans le sidecar `path` ; notes vides s'il n'existe pas.
pub fn read_sidecar(path: &Path) -> Result<Notes> {
    crate::io_watch::access("lecture d'un sidecar", path);
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Notes::default()),
        Err(e) => Err(e.into()),
    }
}

/// Écrit les notes de `image` dans son sidecar le plus récent (créé selon `default` s'il
/// n'existe pas). Le fichier est relu juste avant, seuls nos champs changent, et il n'est
/// réécrit que si son contenu change (écriture atomique). Renvoie le sidecar utilisé.
pub fn write(image: &Path, notes: &Notes, default: Convention) -> Result<PathBuf> {
    let path = sidecar_path(image, default);
    write_sidecar(&path, notes)?;
    Ok(path)
}

/// Écrit `notes` dans le sidecar `path` (créé s'il n'existe pas), comme [`write()`]. Renvoie
/// vrai si le fichier a été modifié.
pub fn write_sidecar(path: &Path, notes: &Notes) -> Result<bool> {
    crate::io_watch::access("écriture d'un sidecar", path);
    let original = match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let base = original.as_deref().unwrap_or(NEW_PACKET);
    let updated = apply(base, notes)?;
    if original.as_deref() == Some(updated.as_str()) {
        return Ok(false);
    }
    let tmp = path.with_extension(format!("xmp.{}.tmp", std::process::id()));
    fs::write(&tmp, &updated)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(true)
}

/// Bilan d'une conversion de convention ([`convert`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conversion {
    /// Sidecars écrits (ou à écrire, en simulation).
    pub written: Vec<PathBuf>,
    /// Images déjà à jour dans la convention voulue, ou sans notes ni sidecar.
    pub unchanged: usize,
    /// Images dont les notes diffèrent de celles déjà écrites dans le même sidecar cible
    /// (convention Adobe : `IMG.RAF` et `IMG.JPG` notés différemment) : la première image
    /// (le RAW, dans l'ordre de `media::scan`) l'emporte, celle-ci est ignorée.
    pub conflicts: Vec<PathBuf>,
    /// Images dont le sidecar n'a pas pu être lu ou écrit.
    pub errors: Vec<(PathBuf, String)>,
}

/// Recopie les notes de chaque image, lues dans son sidecar le plus récent, dans le sidecar
/// de la convention `target` (créé s'il le faut ; s'il existe, seuls nos champs changent).
/// **Aucun sidecar n'est supprimé** : celui de darktable garde l'historique de
/// développement. Après conversion, le sidecar cible est le plus récent, donc celui que
/// `tri` lit et écrit. `dry_run` : rien n'est écrit, le bilan dit ce qui le serait.
pub fn convert<'a>(
    images: impl IntoIterator<Item = &'a Path>,
    target: Convention,
    dry_run: bool,
) -> Conversion {
    let mut report = Conversion::default();
    let mut indexes: std::collections::HashMap<PathBuf, SidecarIndex> =
        std::collections::HashMap::new();
    let mut done: std::collections::HashMap<PathBuf, Notes> = std::collections::HashMap::new();
    for image in images {
        let dir = image.parent().unwrap_or(Path::new(".")).to_path_buf();
        let index = indexes
            .entry(dir.clone())
            .or_insert_with(|| SidecarIndex::new(&dir));
        let existing = index.sidecars(image);
        if existing.is_empty() {
            report.unchanged += 1;
            continue;
        }
        let source = index.sidecar_path(image, target);
        let destination = existing
            .iter()
            .find(|p| Convention::of(image, p) == target)
            .cloned()
            .unwrap_or_else(|| target.sidecar(image));
        let notes = match read_sidecar(&source) {
            Ok(notes) => notes,
            Err(e) => {
                report.errors.push((image.to_path_buf(), e.to_string()));
                continue;
            }
        };
        if let Some(previous) = done.get(&destination) {
            if *previous != notes {
                report.conflicts.push(image.to_path_buf());
            } else {
                report.unchanged += 1;
            }
            continue;
        }
        done.insert(destination.clone(), notes.clone());
        let current = if destination.exists() {
            read_sidecar(&destination)
        } else {
            Ok(Notes::default())
        };
        match current {
            Ok(current) if current == notes && (destination.exists() || notes == Notes::EMPTY) => {
                // Déjà à jour, mais il doit devenir le plus récent pour être celui qu'on
                // écrit ensuite : seule sa date change.
                if destination != source && destination.exists() && !dry_run {
                    let touched = fs::File::options()
                        .write(true)
                        .open(&destination)
                        .and_then(|f| f.set_modified(SystemTime::now()));
                    if let Err(e) = touched {
                        report.errors.push((image.to_path_buf(), e.to_string()));
                        continue;
                    }
                }
                report.unchanged += 1;
            }
            Ok(_) if dry_run => report.written.push(destination),
            Ok(_) => match write_sidecar(&destination, &notes) {
                Ok(_) => report.written.push(destination),
                Err(e) => report.errors.push((image.to_path_buf(), e.to_string())),
            },
            Err(e) => report.errors.push((image.to_path_buf(), e.to_string())),
        }
    }
    report
}

/// Paquet XMP minimal d'un nouveau sidecar.
pub(crate) const NEW_PACKET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="tri">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/">
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

/// Corps d'un paquet neuf, sans la déclaration XML (un paquet embarqué dans une image a
/// son enveloppe `xpacket` à la place, voir [`crate::embedded`]).
pub(crate) fn new_packet_body() -> &'static str {
    NEW_PACKET
        .split_once("?>\n")
        .map_or(NEW_PACKET, |(_, body)| body)
}

/// Nos champs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Rating,
    Label,
    Pick,
    Good,
    PickLabel,
    DigikamColor,
    DarktableColors,
    StarsBeforeReject,
    GreycardFlag,
}

impl Field {
    const ALL: [Field; 9] = [
        Field::Rating,
        Field::Label,
        Field::Pick,
        Field::Good,
        Field::PickLabel,
        Field::DigikamColor,
        Field::DarktableColors,
        Field::StarsBeforeReject,
        Field::GreycardFlag,
    ];

    /// Espace de noms, nom local, préfixe usuel.
    fn name(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Field::Rating => (ns::XMP, "Rating", "xmp"),
            Field::Label => (ns::XMP, "Label", "xmp"),
            Field::Pick => (ns::XMP_DM, "pick", "xmpDM"),
            Field::Good => (ns::XMP_DM, "good", "xmpDM"),
            Field::PickLabel => (ns::DIGIKAM, "PickLabel", "digiKam"),
            Field::DigikamColor => (ns::DIGIKAM, "ColorLabel", "digiKam"),
            Field::DarktableColors => (ns::DARKTABLE, "colorlabels", "darktable"),
            Field::StarsBeforeReject => (ns::TRI, "RatingBeforeReject", "tri"),
            Field::GreycardFlag => (ns::GREYCARD, "Flag", "greycard"),
        }
    }

    fn find(uri: &str, local: &str) -> Option<Field> {
        Field::ALL.into_iter().find(|f| {
            let (u, l, _) = f.name();
            u == uri && l == local
        })
    }
}

/// Valeurs brutes de nos champs trouvées dans un paquet.
#[derive(Default, Debug)]
struct Raw {
    values: Vec<(Field, String)>,
    darktable_colors: Option<Vec<String>>,
}

impl Raw {
    fn get(&self, field: Field) -> Option<&str> {
        self.values
            .iter()
            .find(|(f, _)| *f == field)
            .map(|(_, v)| v.as_str())
    }

    fn has(&self, field: Field) -> bool {
        match field {
            Field::DarktableColors => self.darktable_colors.is_some(),
            f => self.get(f).is_some(),
        }
    }

    fn int(&self, field: Field) -> Option<i64> {
        // Certains logiciels écrivent « 3.0 ».
        self.get(field)
            .and_then(|v| v.trim().parse::<f64>().ok())
            .map(|v| v.round() as i64)
    }

    /// Couleurs lues selon `rules` (voir [`Rules`]).
    fn colors(&self, rules: Rules) -> Vec<Color> {
        let fields = rules.fields;
        let label = fields
            .label
            .then(|| self.get(Field::Label).and_then(Color::from_label))
            .flatten();
        let list = self.darktable_colors.as_ref().filter(|_| fields.darktable);
        let darktable: Option<Vec<Color>> = list.map(|list| {
            list.iter()
                .filter_map(|v| v.trim().parse().ok())
                .filter_map(Color::from_darktable)
                .collect()
        });
        let digikam = || {
            fields
                .digikam
                .then(|| self.int(Field::DigikamColor))
                .flatten()
                .and_then(Color::from_digikam)
                .into_iter()
                .collect()
        };
        if rules.several() {
            // Comme darktable une fois chez lui : ses couleurs ; les autres champs, dans
            // l'ordre choisi, seulement pour un fichier qui n'en a pas (Lightroom, XnView…).
            if let Some(list) = darktable {
                return list;
            }
        } else if let Some(list) = darktable.as_ref().filter(|l| l.len() > 1) {
            // Plusieurs couleurs posées dans darktable : toutes montrées, sinon la
            // prochaine écriture les effacerait.
            return list.clone();
        }
        for source in rules.sources.0 {
            let found = match source {
                ColorSource::Darktable => darktable.clone().filter(|l| !l.is_empty()),
                ColorSource::Label => label.map(|l| vec![l]),
                ColorSource::Digikam => Some(digikam()).filter(|l: &Vec<Color>| !l.is_empty()),
            };
            if let Some(colors) = found {
                return colors;
            }
        }
        Vec::new()
    }

    fn notes(&self, rules: Rules) -> Notes {
        let rating = self.int(Field::Rating).unwrap_or(0);
        let fields = rules.fields;
        let pick = self
            .int(Field::Pick)
            .filter(|_| fields.lightroom)
            .unwrap_or(0);
        let pick_label = self
            .int(Field::PickLabel)
            .filter(|_| fields.digikam)
            .unwrap_or(0);
        let greycard = self
            .get(Field::GreycardFlag)
            .filter(|_| fields.greycard)
            .map(str::trim);
        let flag = if rating == -1 || pick == -1 || pick_label == 1 || greycard == Some("reject") {
            Flag::Rejected
        } else if pick == 1 || pick_label == 3 || greycard == Some("pick") {
            Flag::Accepted
        } else {
            Flag::None
        };
        let stars = if rating == -1 {
            self.int(Field::StarsBeforeReject).unwrap_or(0)
        } else {
            rating
        }
        .clamp(0, 5) as u8;
        let mut colors = self.colors(rules);
        colors.sort();
        colors.dedup();
        Notes {
            stars,
            flag,
            colors,
        }
    }
}

/// Préfixes d'espaces de noms déclarés (pile de portées).
#[derive(Default)]
struct Scopes(Vec<Vec<(String, String)>>);

impl Scopes {
    fn push(&mut self, start: &BytesStart<'_>) -> Result<()> {
        let mut scope = Vec::new();
        for attr in start.attributes() {
            let attr = attr.map_err(|e| XmpError::Malformed(e.to_string()))?;
            let key = attr.key.as_ref().to_string();
            if let Some(prefix) = key.strip_prefix("xmlns:") {
                let value = attr
                    .normalized_value(XmlVersion::Implicit1_0)
                    .map_err(|e| XmpError::Malformed(e.to_string()))?;
                scope.push((prefix.to_string(), value.into_owned()));
            }
        }
        self.0.push(scope);
        Ok(())
    }

    fn pop(&mut self) {
        self.0.pop();
    }

    fn uri(&self, prefix: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .flat_map(|s| s.iter().rev())
            .find(|(p, _)| p == prefix)
            .map(|(_, u)| u.as_str())
    }

    fn prefix(&self, uri: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .flat_map(|s| s.iter().rev())
            .find(|(p, u)| u == uri && self.uri(p) == Some(uri))
            .map(|(p, _)| p.as_str())
    }

    /// (espace de noms, nom local) d'un nom qualifié `préfixe:local`.
    fn resolve<'a>(&self, qname: &'a str) -> Option<(String, &'a str)> {
        let (prefix, local) = qname.split_once(':')?;
        Some((self.uri(prefix)?.to_string(), local))
    }
}

fn name_of(start: &BytesStart<'_>) -> String {
    start.name().as_ref().to_string()
}

fn is_rdf(scopes: &Scopes, qname: &str, local: &str) -> bool {
    scopes
        .resolve(qname)
        .is_some_and(|(u, l)| u == ns::RDF && l == local)
}

fn new_reader(xml: &str) -> Reader<&[u8]> {
    let mut reader = Reader::from_str(xml);
    let config = reader.config_mut();
    config.trim_text(false);
    config.check_end_names = true;
    reader
}

/// Notes contenues dans un paquet XMP.
pub fn parse(xml: &str) -> Result<Notes> {
    parse_with(xml, rules())
}

/// [`parse`] avec des règles de couleurs données.
pub fn parse_with(xml: &str, rules: Rules) -> Result<Notes> {
    Ok(scan(xml)?.notes(rules))
}

/// Relève nos champs (attributs ou éléments) dans tous les `rdf:Description`.
fn scan(xml: &str) -> Result<Raw> {
    let mut reader = new_reader(xml);
    let mut scopes = Scopes::default();
    let mut raw = Raw::default();
    let mut depth = 0usize;
    // Profondeur des rdf:Description ouverts, champ élément en cours, texte, rdf:li.
    let mut description: Option<usize> = None;
    let mut field: Option<(Field, usize)> = None;
    let mut text = String::new();
    let mut items: Vec<String> = Vec::new();
    let mut found = false;
    loop {
        let event = reader.read_event()?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                scopes.push(e)?;
                depth += 1;
                let qname = name_of(e);
                // Seulement un rdf:Description de premier niveau : un autre peut être niché
                // dans une propriété (Iptc4xmpCore:CreatorContactInfo de Lightroom), et le
                // prendre pour le principal perdait les champs qui le suivent.
                if is_rdf(&scopes, &qname, "Description") && description.is_none() {
                    found = true;
                    collect_attributes(e, &scopes, &mut raw)?;
                    if matches!(event, Event::Start(_)) {
                        description = Some(depth);
                    }
                } else if description == Some(depth - 1)
                    && let Some((uri, local)) = scopes.resolve(&qname)
                    && let Some(f) = Field::find(&uri, local)
                {
                    text.clear();
                    items.clear();
                    if matches!(event, Event::Start(_)) {
                        field = Some((f, depth));
                    } else {
                        store(&mut raw, f, String::new(), Vec::new());
                    }
                }
                if matches!(event, Event::Empty(_)) {
                    scopes.pop();
                    depth -= 1;
                }
            }
            Event::Text(t) => {
                if field.is_some() {
                    text.push_str(t);
                }
            }
            Event::GeneralRef(r) => {
                if field.is_some() {
                    if let Some(c) = r.resolve_char_ref().ok().flatten() {
                        text.push(c);
                    } else if let Some(c) = predefined_entity(r) {
                        text.push(c);
                    }
                }
            }
            Event::End(e) => {
                let qname = e.name().as_ref().to_string();
                if let Some((f, d)) = field {
                    if is_rdf(&scopes, &qname, "li") {
                        items.push(std::mem::take(&mut text).trim().to_string());
                    } else if d == depth {
                        store(
                            &mut raw,
                            f,
                            text.trim().to_string(),
                            std::mem::take(&mut items),
                        );
                        field = None;
                    }
                }
                if description == Some(depth) {
                    description = None;
                }
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !found {
        return Err(XmpError::NoDescription);
    }
    Ok(raw)
}

/// Les cinq entités prédéfinies de XML (`&amp;` etc.), reçues comme événements séparés.
fn predefined_entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => None,
    }
}

fn store(raw: &mut Raw, field: Field, value: String, items: Vec<String>) {
    match field {
        Field::DarktableColors => raw.darktable_colors = Some(items),
        f => raw.values.push((f, value)),
    }
}

fn collect_attributes(start: &BytesStart<'_>, scopes: &Scopes, raw: &mut Raw) -> Result<()> {
    for attr in start.attributes() {
        let attr = attr.map_err(|e| XmpError::Malformed(e.to_string()))?;
        let key = attr.key.as_ref().to_string();
        if let Some((uri, local)) = scopes.resolve(&key)
            && let Some(f) = Field::find(&uri, local)
        {
            let value = attr
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|e| XmpError::Malformed(e.to_string()))?
                .into_owned();
            store(raw, f, value, Vec::new());
        }
    }
    Ok(())
}

/// Ce que nos champs doivent valoir après écriture (`None` : retirer).
fn targets(notes: &Notes, existing: &Raw, rules: Rules) -> Vec<(Field, Option<String>)> {
    let rejected = notes.flag == Flag::Rejected;
    // On n'ajoute pas de champ « vide » qui n'existait pas : pas de bruit dans le fichier.
    let keep_zero = |field: Field, value: i64| -> Option<String> {
        (value != 0 || existing.has(field)).then(|| value.to_string())
    };
    let rating = if rejected { -1 } else { i64::from(notes.stars) };
    let (pick, pick_label, good, greycard) = match notes.flag {
        Flag::None => (0, 0, None, None),
        Flag::Accepted => (1, 3, Some("True"), Some("pick")),
        Flag::Rejected => (-1, 1, Some("False"), Some("reject")),
    };
    // Champ non géré (`[xmp.fields]`) : laissé tel quel.
    let kept = |field: Field| existing.get(field).map(str::to_string);
    let managed = |field: Field| match field {
        Field::Label => rules.fields.label,
        Field::DigikamColor | Field::PickLabel => rules.fields.digikam,
        Field::Pick | Field::Good => rules.fields.lightroom,
        Field::GreycardFlag => rules.fields.greycard,
        _ => true,
    };
    // Champs d'une seule couleur (Label, digiKam), dans les deux modes : la couleur s'il n'y
    // en a qu'une, retirés sans couleur, laissés tels quels avec plusieurs. En mode
    // plusieurs couleurs aussi (retour du 06/12/2026) : Greycard, Lightroom, XnView ne lisent
    // que `xmp:Label` et ne voyaient aucune couleur ; darktable, qui lit `Label` avant sa
    // liste à l'import, y trouve la même.
    let single = |field: Field, value: fn(Color) -> String| -> Option<String> {
        match notes.colors.as_slice() {
            [] => None,
            [c] => Some(value(*c)),
            _ => kept(field),
        }
    };
    // Un libellé que `tri` ne reconnaît pas (« Rouge » d'un Lightroom en français,
    // « Select » de Bridge, libellé personnel) n'est pas une de nos couleurs : sans couleur
    // posée, il reste tel quel (revue du 14/12/2026 : la première note écrite le
    // supprimait). Une couleur choisie dans `tri` le remplace.
    let foreign = existing
        .get(Field::Label)
        .filter(|l| !l.trim().is_empty() && Color::from_label(l).is_none());
    let label = match foreign {
        Some(theirs) if notes.colors.is_empty() => Some(theirs.to_string()),
        _ => single(Field::Label, |c| c.label().to_string()),
    };
    let digikam = single(Field::DigikamColor, |c| c.digikam().to_string());
    let fields = vec![
        (Field::Rating, keep_zero(Field::Rating, rating)),
        (
            Field::StarsBeforeReject,
            (rejected && notes.stars > 0).then(|| notes.stars.to_string()),
        ),
        (Field::Pick, keep_zero(Field::Pick, pick)),
        (Field::Good, good.map(str::to_string)),
        (Field::PickLabel, keep_zero(Field::PickLabel, pick_label)),
        (Field::Label, label),
        (Field::DigikamColor, digikam),
        (Field::GreycardFlag, greycard.map(str::to_string)),
    ];
    fields
        .into_iter()
        .map(|(f, v)| if managed(f) { (f, v) } else { (f, kept(f)) })
        .collect()
}

/// Couleurs de `darktable:colorlabels` après écriture : celles des notes, ou la liste
/// existante telle quelle si darktable n'est pas géré (`[xmp.fields]`).
fn darktable_targets(notes: &Notes, existing: &Raw, rules: Rules) -> Vec<String> {
    if rules.fields.darktable {
        notes
            .colors
            .iter()
            .map(|c| c.darktable().to_string())
            .collect()
    } else {
        existing.darktable_colors.clone().unwrap_or_default()
    }
}

/// Applique `notes` à un paquet XMP : seuls nos champs changent, tout le reste est recopié
/// tel quel. Nos champs sont écrits en attributs du premier `rdf:Description` (les couleurs
/// darktable, une séquence, en élément) et retirés des autres endroits.
pub fn apply(xml: &str, notes: &Notes) -> Result<String> {
    apply_with(xml, notes, rules())
}

/// [`apply`] avec des règles de couleurs données.
pub fn apply_with(xml: &str, notes: &Notes, rules: Rules) -> Result<String> {
    let existing = scan(xml)?;
    if existing.notes(rules) == *notes && consistent(&existing, notes, rules) {
        return Ok(xml.to_string());
    }
    let targets = targets(notes, &existing, rules);
    let dt_colors = darktable_targets(notes, &existing, rules);

    let mut reader = new_reader(xml);
    let mut writer = Writer::new(Vec::new());
    let mut scopes = Scopes::default();
    let mut depth = 0usize;
    let mut first_description: Option<usize> = None;
    let mut done_first = false;
    let mut inside_description: Option<usize> = None;
    let mut skip: Option<usize> = None;
    // Espaces en attente : supprimés avec un élément retiré, recopiés sinon.
    let mut pending: Option<Event<'static>> = None;
    let mut child_indent = String::from("\n   ");
    // darktable ne relit pas ses couleurs placées après `darktable:history` (constaté
    // par l'utilisateur) : la liste va juste avant, à sa place dans les fichiers de
    // darktable, sinon à la fin de la description.
    let mut colors_written = false;

    let write = |writer: &mut Writer<Vec<u8>>, event: Event<'_>| -> Result<()> {
        writer
            .write_event(event)
            .map_err(|e| XmpError::Malformed(e.to_string()))
    };

    loop {
        let event = reader.read_event()?;
        if skip.is_some() {
            match &event {
                Event::Start(_) => depth += 1,
                Event::End(_) => {
                    if skip == Some(depth) {
                        skip = None;
                    }
                    depth -= 1;
                }
                Event::Eof => break,
                _ => {}
            }
            continue;
        }
        match event {
            Event::Text(ref t) if t.chars().all(char::is_whitespace) => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                pending = Some(event.into_owned());
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                let is_empty = matches!(event, Event::Empty(_));
                scopes.push(e)?;
                depth += 1;
                let qname = name_of(e);
                let our_child = inside_description == Some(depth - 1)
                    && scopes
                        .resolve(&qname)
                        .and_then(|(u, l)| Field::find(&u, l))
                        .is_some();
                if our_child {
                    // Champ en élément : retiré (avec les espaces qui le précèdent).
                    pending = None;
                    if is_empty {
                        scopes.pop();
                        depth -= 1;
                    } else {
                        skip = Some(depth);
                        scopes.pop();
                    }
                    continue;
                }
                if let Some(Event::Text(t)) = &pending
                    && inside_description == Some(depth - 1)
                {
                    child_indent = t.to_string();
                }
                if !colors_written
                    && !dt_colors.is_empty()
                    && first_description.is_some()
                    && first_description == inside_description
                    && inside_description == Some(depth - 1)
                    && scopes
                        .resolve(&qname)
                        .is_some_and(|(u, l)| u == ns::DARKTABLE && l == "history")
                {
                    write_colors(&mut writer, &scopes, &dt_colors, &child_indent)?;
                    colors_written = true;
                }
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                // Premier niveau seulement (un rdf:Description niché dans une propriété
                // reste tel quel, voir `scan`).
                if is_rdf(&scopes, &qname, "Description") && inside_description.is_none() {
                    let first = !done_first;
                    done_first = true;
                    let rebuilt = rebuild_description(e, &scopes, first.then_some(&targets[..]))?;
                    if first {
                        first_description = Some(depth);
                    }
                    if is_empty {
                        if first && !dt_colors.is_empty() {
                            // Il faut un élément enfant : <x/> devient <x>…</x>.
                            write(&mut writer, Event::Start(rebuilt.borrow()))?;
                            write_colors(&mut writer, &scopes, &dt_colors, &child_indent)?;
                            write(&mut writer, Event::End(rebuilt.to_end()))?;
                        } else {
                            write(&mut writer, Event::Empty(rebuilt))?;
                        }
                        scopes.pop();
                        depth -= 1;
                        continue;
                    }
                    write(&mut writer, Event::Start(rebuilt))?;
                    inside_description = Some(depth);
                    continue;
                }
                write(&mut writer, event.clone())?;
                if is_empty {
                    scopes.pop();
                    depth -= 1;
                }
            }
            Event::End(ref e) => {
                if inside_description == Some(depth) {
                    if first_description == Some(depth) && !dt_colors.is_empty() && !colors_written
                    {
                        write_colors(&mut writer, &scopes, &dt_colors, &child_indent)?;
                    }
                    inside_description = None;
                }
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, Event::End(e.borrow()))?;
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            other => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, other)?;
            }
        }
    }
    if let Some(p) = pending.take() {
        write(&mut writer, p)?;
    }
    String::from_utf8(writer.into_inner()).map_err(|e| XmpError::Malformed(e.to_string()))
}

/// Vrai si `qname` (préfixe:nom, dans `scopes`) est une donnée de développement de
/// darktable : son espace de noms, sauf `colorlabels`, qui est une note.
fn is_darktable_development(scopes: &Scopes, qname: &str) -> bool {
    scopes
        .resolve(qname)
        .is_some_and(|(uri, local)| uri == ns::DARKTABLE && local != "colorlabels")
}

/// Balise ouvrante sans ses attributs de développement darktable
/// ([`is_darktable_development`]), chacun retiré avec l'espace qui le précède ; le reste du
/// texte de la balise est conservé tel quel.
fn without_darktable_attributes<'a>(
    start: &BytesStart<'_>,
    scopes: &Scopes,
) -> Result<BytesStart<'a>> {
    let name = name_of(start);
    let raw: &str = start;
    let attrs = raw_attributes(raw, name.len())?;
    let mut out = String::with_capacity(raw.len());
    let mut cursor = 0;
    for a in &attrs {
        if is_darktable_development(scopes, &a.key) {
            out.push_str(&raw[cursor..a.space]);
            cursor = a.end;
        }
    }
    out.push_str(&raw[cursor..]);
    Ok(BytesStart::from_content(out, name.len()).into_owned())
}

/// `xml` sans le développement darktable (30/10/2026, « supprimer le développement
/// principal ») : tout ce que darktable écrit dans son espace de noms disparaît —
/// `xmp_version`, `history_end`, `<darktable:history>`, masques, ordre des modules,
/// empreintes… — sauf `darktable:colorlabels`, une note. Tout le reste (notes, mots-clés,
/// auteur, mise en page) est conservé octet pour octet. Le fichier n'est plus « de
/// darktable » ([`crate::developments::is_darktable`]) : la photo redevient une image
/// sans développement, avec ses notes. Un XMP sans rien de darktable ressort inchangé.
pub fn strip_darktable(xml: &str) -> Result<String> {
    let mut reader = new_reader(xml);
    let mut writer = Writer::new(Vec::new());
    let mut scopes = Scopes::default();
    let mut depth = 0usize;
    let mut skip: Option<usize> = None;
    // Espaces en attente : supprimés avec un élément retiré, recopiés sinon.
    let mut pending: Option<Event<'static>> = None;
    let write = |writer: &mut Writer<Vec<u8>>, event: Event<'_>| -> Result<()> {
        writer
            .write_event(event)
            .map_err(|e| XmpError::Malformed(e.to_string()))
    };
    loop {
        let event = reader.read_event()?;
        if skip.is_some() {
            match &event {
                Event::Start(_) => depth += 1,
                Event::End(_) => {
                    if skip == Some(depth) {
                        skip = None;
                    }
                    depth -= 1;
                }
                Event::Eof => break,
                _ => {}
            }
            continue;
        }
        match event {
            Event::Text(ref t) if t.chars().all(char::is_whitespace) => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                pending = Some(event.into_owned());
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                let is_empty = matches!(event, Event::Empty(_));
                scopes.push(e)?;
                depth += 1;
                if is_darktable_development(&scopes, &name_of(e)) {
                    // Élément de darktable : retiré avec les espaces qui le précèdent.
                    pending = None;
                    scopes.pop();
                    if is_empty {
                        depth -= 1;
                    } else {
                        skip = Some(depth);
                    }
                    continue;
                }
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                let rebuilt = without_darktable_attributes(e, &scopes)?;
                if is_empty {
                    write(&mut writer, Event::Empty(rebuilt))?;
                    scopes.pop();
                    depth -= 1;
                } else {
                    write(&mut writer, Event::Start(rebuilt))?;
                }
            }
            Event::End(ref e) => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, Event::End(e.borrow()))?;
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            other => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, other)?;
            }
        }
    }
    if let Some(p) = pending.take() {
        write(&mut writer, p)?;
    }
    String::from_utf8(writer.into_inner()).map_err(|e| XmpError::Malformed(e.to_string()))
}

/// Vrai si les champs présents sont déjà exactement ceux qu'on écrirait (rien à faire).
fn consistent(existing: &Raw, notes: &Notes, rules: Rules) -> bool {
    let targets = targets(notes, existing, rules);
    let scalars_ok = targets
        .iter()
        .all(|(f, v)| existing.get(*f).map(str::trim) == v.as_deref());
    let dt = darktable_targets(notes, existing, rules);
    let dt_ok = match &existing.darktable_colors {
        None => dt.is_empty(),
        Some(list) => *list == dt,
    };
    scalars_ok && dt_ok
}

/// Un attribut dans le texte brut d'une balise ouvrante, avec ses positions.
struct RawAttr {
    /// Début des espaces qui le précèdent.
    space: usize,
    /// Début du nom.
    start: usize,
    /// Fin (après le guillemet fermant).
    end: usize,
    key: String,
    /// Position de la valeur (entre les guillemets).
    value: std::ops::Range<usize>,
}

/// Découpe le texte brut d'une balise ouvrante (`nom a="1"  b='2'`) en attributs, avec
/// leurs positions, pour pouvoir la modifier sans toucher à sa mise en page.
fn raw_attributes(raw: &str, name_len: usize) -> Result<Vec<RawAttr>> {
    let bytes = raw.as_bytes();
    let malformed = || XmpError::Malformed(format!("balise illisible : <{raw}>"));
    let mut attrs = Vec::new();
    let mut i = name_len;
    loop {
        let space = i;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        while i < bytes.len() && bytes[i] != b'=' && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let key = raw[start..i].to_string();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&b'=') {
            return Err(malformed());
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let quote = *bytes.get(i).ok_or_else(malformed)?;
        if quote != b'"' && quote != b'\'' {
            return Err(malformed());
        }
        let value_start = i + 1;
        let value_end = value_start
            + raw[value_start..]
                .find(quote as char)
                .ok_or_else(malformed)?;
        i = value_end + 1;
        attrs.push(RawAttr {
            space,
            start,
            end: i,
            key,
            value: value_start..value_end,
        });
    }
    Ok(attrs)
}

/// Balise ouvrante d'un `rdf:Description` modifiée **dans son texte** : nos attributs
/// changent de valeur sur place ou disparaissent (avec l'espace qui les précède), les
/// nouveaux s'ajoutent en fin de balise avec l'espacement du dernier attribut. Tout le
/// reste (ordre, mise en page, guillemets) est conservé. Pour le premier `rdf:Description`
/// (`targets`), y écrit nos champs et déclare les espaces de noms nécessaires ; pour les
/// autres, retire seulement nos champs.
fn rebuild_description<'a>(
    start: &BytesStart<'_>,
    scopes: &Scopes,
    targets: Option<&[(Field, Option<String>)]>,
) -> Result<BytesStart<'a>> {
    let name = name_of(start);
    let raw: &str = start;
    let attrs = raw_attributes(raw, name.len())?;
    let field_of = |key: &str| scopes.resolve(key).and_then(|(u, l)| Field::find(&u, l));
    let target = |field: Field| -> Option<Option<String>> {
        targets?
            .iter()
            .find(|(f, _)| *f == field)
            .map(|(_, v)| v.clone())
    };

    let mut out = String::with_capacity(raw.len() + 64);
    let mut cursor = 0;
    let mut written: Vec<Field> = Vec::new();
    for a in &attrs {
        let Some(field) = field_of(&a.key) else {
            continue;
        };
        match target(field).flatten() {
            // Valeur modifiée sur place (première occurrence seulement).
            // Valeur inchangée (champ gardé tel quel) : ses octets ne sont pas touchés.
            Some(value)
                if !written.contains(&field)
                    && quick_xml::escape::unescape(&raw[a.value.clone()])
                        .is_ok_and(|now| now == value) =>
            {
                written.push(field);
            }
            Some(value) if !written.contains(&field) => {
                out.push_str(&raw[cursor..a.value.start]);
                out.push_str(&attribute_escaped(&value));
                cursor = a.value.end;
                written.push(field);
            }
            // Retiré, avec les espaces qui le précèdent.
            _ => {
                out.push_str(&raw[cursor..a.space]);
                cursor = a.end;
            }
        }
    }
    // Fin de balise : on insère avant les espaces finaux éventuels.
    let tail_start = attrs.last().map_or(name.len(), |a| a.end);
    out.push_str(&raw[cursor..tail_start.max(cursor)]);
    let separator = attrs
        .last()
        .map(|a| raw[a.space..a.start].to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| " ".to_string());
    let mut declared: Vec<(String, String)> = Vec::new();
    let mut additions = String::new();
    for (field, value) in targets.unwrap_or(&[]) {
        let Some(value) = value else { continue };
        if written.contains(field) {
            continue;
        }
        let (uri, local, preferred) = field.name();
        let prefix = match scopes.prefix(uri) {
            Some(p) => p.to_string(),
            None => match declared.iter().find(|(_, u)| u == uri) {
                Some((p, _)) => p.clone(),
                None => {
                    let p = free_prefix(scopes, &declared, preferred);
                    declared.push((p.clone(), uri.to_string()));
                    p
                }
            },
        };
        let value = attribute_escaped(value);
        additions.push_str(&format!("{separator}{prefix}:{local}=\"{value}\""));
    }
    for (p, uri) in &declared {
        out.push_str(&format!("{separator}xmlns:{p}=\"{uri}\""));
    }
    out.push_str(&additions);
    out.push_str(&raw[tail_start.max(cursor)..]);
    Ok(BytesStart::from_content(out, name.len()).into_owned())
}

/// `value` pour une valeur d'attribut entre guillemets : `&`, `<`, `>` et `"` échappés
/// (une valeur gardée, lue avec ses entités résolues, était réécrite telle quelle : un
/// `&` donnait un XML invalide ; revue du 14/12/2026).
fn attribute_escaped(value: &str) -> String {
    quick_xml::escape::partial_escape(value).replace('"', "&quot;")
}

/// Préfixe libre pour déclarer un espace de noms (le préfixe usuel s'il n'est pas déjà pris).
fn free_prefix(scopes: &Scopes, declared: &[(String, String)], preferred: &str) -> String {
    let taken = |p: &str| scopes.uri(p).is_some() || declared.iter().any(|(d, _)| d == p);
    if !taken(preferred) {
        return preferred.to_string();
    }
    (1..)
        .map(|n| format!("{preferred}{n}"))
        .find(|p| !taken(p))
        .expect("préfixe libre")
}

/// Écrit `<darktable:colorlabels><rdf:Seq><rdf:li>n</rdf:li>…` dans le premier
/// `rdf:Description`, avec l'indentation de ses autres enfants.
fn write_colors(
    writer: &mut Writer<Vec<u8>>,
    scopes: &Scopes,
    items: &[String],
    indent: &str,
) -> Result<()> {
    write_property(
        writer,
        scopes,
        (ns::DARKTABLE, "colorlabels", "darktable"),
        Shape::Seq,
        items,
        indent,
    )
}

/// Écrit `<préfixe:local><rdf:Seq><rdf:li>…</rdf:li>…` (`rdf:Alt` en `x-default`, ou le
/// texte seul selon `shape` ; textes échappés), avec l'indentation `indent` ; l'espace de
/// noms est déclaré sur l'élément s'il ne l'est pas.
fn write_property(
    writer: &mut Writer<Vec<u8>>,
    scopes: &Scopes,
    (uri, local, preferred): (&str, &str, &str),
    shape: Shape,
    items: &[String],
    indent: &str,
) -> Result<()> {
    let rdf = scopes.prefix(ns::RDF).unwrap_or("rdf").to_string();
    let (prefix, declare) = match scopes.prefix(uri) {
        Some(p) => (p.to_string(), false),
        None => (free_prefix(scopes, &[], preferred), true),
    };
    let w = |writer: &mut Writer<Vec<u8>>, e: Event<'_>| {
        writer
            .write_event(e)
            .map_err(|e| XmpError::Malformed(e.to_string()))
    };
    let tag = format!("{prefix}:{local}");
    let mut start = BytesStart::new(tag.clone());
    if declare {
        start.push_attribute((format!("xmlns:{prefix}").as_str(), uri));
    }
    let seq = match shape {
        Shape::Alt => format!("{rdf}:Alt"),
        _ => format!("{rdf}:Seq"),
    };
    let li = format!("{rdf}:li");
    w(
        writer,
        Event::Text(BytesText::from_escaped(indent.to_string())),
    )?;
    w(writer, Event::Start(start))?;
    if shape == Shape::Text {
        let text = quick_xml::escape::partial_escape(items[0].as_str());
        w(writer, Event::Text(BytesText::from_escaped(text)))?;
        return w(writer, Event::End(BytesEnd::new(tag)));
    }
    w(
        writer,
        Event::Text(BytesText::from_escaped(format!("{indent} "))),
    )?;
    w(writer, Event::Start(BytesStart::new(seq.clone())))?;
    for item in items {
        w(
            writer,
            Event::Text(BytesText::from_escaped(format!("{indent}  "))),
        )?;
        let mut start_li = BytesStart::new(li.clone());
        if shape == Shape::Alt {
            start_li.push_attribute(("xml:lang", "x-default"));
        }
        w(writer, Event::Start(start_li))?;
        // Seuls &, < et > échappés : un JSON reste lisible (pas de &quot;).
        let text = quick_xml::escape::partial_escape(item.as_str());
        w(writer, Event::Text(BytesText::from_escaped(text)))?;
        w(writer, Event::End(BytesEnd::new(li.clone())))?;
    }
    w(
        writer,
        Event::Text(BytesText::from_escaped(format!("{indent} "))),
    )?;
    w(writer, Event::End(BytesEnd::new(seq)))?;
    w(
        writer,
        Event::Text(BytesText::from_escaped(indent.to_string())),
    )?;
    w(writer, Event::End(BytesEnd::new(tag)))?;
    Ok(())
}

// --- Listes propres à une application (versions de tri) --------------------------------

/// Champ « liste de textes » (`rdf:Seq`) d'une application, à part des notes : le
/// réécrivain des notes ne le connaît pas, donc le recopie tel quel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListField {
    /// Espace de noms.
    pub uri: &'static str,
    /// Nom local.
    pub local: &'static str,
    /// Préfixe usuel.
    pub prefix: &'static str,
}

/// Versions d'une photo (recadrages de `tri`, voir `tri::versions`) : `tri:Versions`.
pub const VERSIONS: ListField = ListField {
    uri: ns::TRI,
    local: "Versions",
    prefix: "tri",
};

/// Réglages de visualisation d'une photo (`tri::adjust`) : `tri:Adjust`, un élément JSON.
pub const ADJUST: ListField = ListField {
    uri: ns::TRI,
    local: "Adjust",
    prefix: "tri",
};

/// Réglages du JPEG d'une paire RAW+JPEG quand il partage le sidecar de son RAW
/// (convention Adobe, `IMG.xmp`) : `tri:AdjustJpeg`, pour que chacun garde les siens
/// (#481, décidé le 14/11/2026).
pub const ADJUST_JPEG: ListField = ListField {
    uri: ns::TRI,
    local: "AdjustJpeg",
    prefix: "tri",
};

/// Éléments de la liste `field` dans un paquet XMP (vide si absente).
pub fn read_list(xml: &str, field: ListField) -> Result<Vec<String>> {
    let mut reader = new_reader(xml);
    let mut scopes = Scopes::default();
    let mut depth = 0usize;
    let mut description: Option<usize> = None;
    let mut inside: Option<usize> = None;
    let mut text = String::new();
    let mut in_li = false;
    let mut items = Vec::new();
    loop {
        let event = reader.read_event()?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                scopes.push(e)?;
                depth += 1;
                let qname = name_of(e);
                let empty = matches!(event, Event::Empty(_));
                if is_rdf(&scopes, &qname, "Description") && !empty && description.is_none() {
                    description = Some(depth);
                } else if description == Some(depth - 1)
                    && scopes
                        .resolve(&qname)
                        .is_some_and(|(u, l)| u == field.uri && l == field.local)
                    && !empty
                {
                    inside = Some(depth);
                } else if inside.is_some() && is_rdf(&scopes, &qname, "li") {
                    if empty {
                        items.push(String::new());
                    } else {
                        in_li = true;
                        text.clear();
                    }
                }
                if empty {
                    scopes.pop();
                    depth -= 1;
                }
            }
            Event::Text(t) if in_li => text.push_str(t),
            Event::GeneralRef(r) if in_li => {
                if let Some(c) = r.resolve_char_ref().ok().flatten() {
                    text.push(c);
                } else if let Some(c) = predefined_entity(r) {
                    text.push(c);
                }
            }
            Event::End(e) => {
                let qname = e.name().as_ref().to_string();
                if in_li && is_rdf(&scopes, &qname, "li") {
                    items.push(std::mem::take(&mut text));
                    in_li = false;
                }
                if inside == Some(depth) {
                    inside = None;
                }
                if description == Some(depth) {
                    description = None;
                }
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(items)
}

/// Remplace la liste `field` d'un paquet XMP par `items` (vide : retirée) ; tout le reste
/// est recopié tel quel. La liste est écrite en élément du premier `rdf:Description`.
/// Paquet inchangé si la liste l'est déjà (octet pour octet).
pub fn apply_list(xml: &str, field: ListField, items: &[String]) -> Result<String> {
    if read_list(xml, field)? == items {
        return Ok(xml.to_string());
    }
    let property = Property {
        uri: field.uri,
        local: field.local,
        prefix: field.prefix,
        shape: Shape::Seq,
    };
    rewrite_property(xml, property, items)
}

/// Forme d'une propriété XMP (#277).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Un texte (`photoshop:City`).
    Text,
    /// Une liste ordonnée, `rdf:Seq` (`dc:creator`).
    Seq,
    /// Un texte par langue, `rdf:Alt` (`dc:rights`) : écrit en `x-default`.
    Alt,
}

/// Une propriété XMP quelconque (métadonnées de création, #277).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
    /// Espace de noms.
    pub uri: &'static str,
    /// Nom local.
    pub local: &'static str,
    /// Préfixe usuel.
    pub prefix: &'static str,
    /// Forme.
    pub shape: Shape,
}

/// Valeurs de la propriété `p` dans un paquet XMP, d'un `rdf:Description` de premier
/// niveau, en attribut ou en élément : le texte, ou les éléments de sa liste (pour `Alt`,
/// les langues dans l'ordre, `x-default` d'abord écrit par les logiciels). `None` si
/// elle est absente.
pub fn read_property(xml: &str, p: Property) -> Result<Option<Vec<String>>> {
    let mut reader = new_reader(xml);
    let mut scopes = Scopes::default();
    let mut depth = 0usize;
    let mut description: Option<usize> = None;
    let mut inside: Option<usize> = None;
    let mut text = String::new();
    let mut in_li = false;
    let mut items: Vec<String> = Vec::new();
    let mut found = false;
    let ours = |scopes: &Scopes, qname: &str| {
        scopes
            .resolve(qname)
            .is_some_and(|(u, l)| u == p.uri && l == p.local)
    };
    loop {
        let event = reader.read_event()?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                scopes.push(e)?;
                depth += 1;
                let qname = name_of(e);
                let empty = matches!(event, Event::Empty(_));
                if is_rdf(&scopes, &qname, "Description") && description.is_none() {
                    for attr in e.attributes().flatten() {
                        let key = attr.key.as_ref().to_string();
                        if !key.starts_with("xmlns") && ours(&scopes, &key) {
                            let value = attr
                                .normalized_value(XmlVersion::Implicit1_0)
                                .map_err(|e| XmpError::Malformed(e.to_string()))?;
                            return Ok(Some(vec![value.into_owned()]));
                        }
                    }
                    if !empty {
                        description = Some(depth);
                    }
                } else if description == Some(depth - 1) && ours(&scopes, &qname) {
                    found = true;
                    if !empty {
                        inside = Some(depth);
                        text.clear();
                    }
                } else if inside.is_some() && is_rdf(&scopes, &qname, "li") {
                    if empty {
                        items.push(String::new());
                    } else {
                        in_li = true;
                        text.clear();
                    }
                }
                if empty {
                    scopes.pop();
                    depth -= 1;
                }
            }
            Event::Text(t) if inside.is_some() => text.push_str(t),
            Event::GeneralRef(r) if inside.is_some() => {
                if let Some(c) = r.resolve_char_ref().ok().flatten() {
                    text.push(c);
                } else if let Some(c) = predefined_entity(r) {
                    text.push(c);
                }
            }
            Event::End(e) => {
                let qname = e.name().as_ref().to_string();
                if in_li && is_rdf(&scopes, &qname, "li") {
                    items.push(std::mem::take(&mut text));
                    in_li = false;
                }
                if inside == Some(depth) {
                    // Un texte simple : pas de liste dedans.
                    if items.is_empty() && !text.trim().is_empty() {
                        items.push(text.trim().to_string());
                    }
                    return Ok(Some(items));
                }
                if description == Some(depth) {
                    description = None;
                }
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(found.then_some(items))
}

/// Écrit la propriété `p` avec `values` (vide : retirée) dans le premier
/// `rdf:Description`, en élément ; une forme attribut ou un élément ailleurs est retiré.
/// Tout le reste est recopié tel quel ; paquet inchangé si la valeur l'est déjà.
pub fn apply_property(xml: &str, p: Property, values: &[String]) -> Result<String> {
    let current = read_property(xml, p)?;
    if current.as_deref().unwrap_or_default() == values {
        return Ok(xml.to_string());
    }
    rewrite_property(xml, p, values)
}

fn rewrite_property(xml: &str, field: Property, items: &[String]) -> Result<String> {
    let mut reader = new_reader(xml);
    let mut writer = Writer::new(Vec::new());
    let mut scopes = Scopes::default();
    let mut depth = 0usize;
    let mut done_first = false;
    let mut first: Option<usize> = None;
    let mut inside_description: Option<usize> = None;
    let mut skip: Option<usize> = None;
    let mut pending: Option<Event<'static>> = None;
    let mut child_indent = String::from("\n   ");
    let name = (field.uri, field.local, field.prefix);
    let shape = field.shape;
    let write = |writer: &mut Writer<Vec<u8>>, event: Event<'_>| -> Result<()> {
        writer
            .write_event(event)
            .map_err(|e| XmpError::Malformed(e.to_string()))
    };
    loop {
        let event = reader.read_event()?;
        if skip.is_some() {
            match &event {
                Event::Start(_) => depth += 1,
                Event::End(_) => {
                    if skip == Some(depth) {
                        skip = None;
                    }
                    depth -= 1;
                }
                Event::Eof => break,
                _ => {}
            }
            continue;
        }
        match event {
            Event::Text(ref t) if t.chars().all(char::is_whitespace) => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                pending = Some(event.into_owned());
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                let is_empty = matches!(event, Event::Empty(_));
                scopes.push(e)?;
                depth += 1;
                let qname = name_of(e);
                let ours = inside_description == Some(depth - 1)
                    && scopes
                        .resolve(&qname)
                        .is_some_and(|(u, l)| u == field.uri && l == field.local);
                if ours {
                    // Ancienne liste : retirée (avec les espaces qui la précèdent).
                    pending = None;
                    scopes.pop();
                    if is_empty {
                        depth -= 1;
                    } else {
                        skip = Some(depth);
                    }
                    continue;
                }
                if let Some(Event::Text(t)) = &pending
                    && inside_description == Some(depth - 1)
                {
                    child_indent = t.to_string();
                }
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                // Premier niveau seulement : un rdf:Description niché dans une propriété
                // prenait la place du principal, et la liste n'était jamais écrite.
                if is_rdf(&scopes, &qname, "Description") && inside_description.is_none() {
                    // Forme attribut (`photoshop:City="…"`) : retirée, l'élément la remplace.
                    let attr_of = |key: &str| {
                        !key.starts_with("xmlns")
                            && scopes
                                .resolve(key)
                                .is_some_and(|(u, l)| u == field.uri && l == field.local)
                    };
                    let stale = e.attributes().flatten().any(|a| attr_of(a.key.as_ref()));
                    let trimmed;
                    let e = if stale {
                        let mut start = BytesStart::new(qname.clone());
                        for a in e.attributes().flatten() {
                            if !attr_of(a.key.as_ref()) {
                                start.push_attribute(a);
                            }
                        }
                        trimmed = start;
                        &trimmed
                    } else {
                        e
                    };
                    let event = if is_empty {
                        Event::Empty(e.borrow())
                    } else {
                        Event::Start(e.borrow())
                    };
                    let is_first = !done_first;
                    done_first = true;
                    if is_first {
                        first = Some(depth);
                    }
                    if is_empty {
                        if is_first && !items.is_empty() {
                            write(&mut writer, Event::Start(e.borrow()))?;
                            write_property(
                                &mut writer,
                                &scopes,
                                name,
                                shape,
                                items,
                                &child_indent,
                            )?;
                            write(&mut writer, Event::End(e.to_end()))?;
                        } else {
                            write(&mut writer, event.clone())?;
                        }
                        scopes.pop();
                        depth -= 1;
                        continue;
                    }
                    write(&mut writer, event.clone())?;
                    inside_description = Some(depth);
                    continue;
                }
                write(&mut writer, event.clone())?;
                if is_empty {
                    scopes.pop();
                    depth -= 1;
                }
            }
            Event::End(ref e) => {
                if inside_description == Some(depth) {
                    if first == Some(depth) && !items.is_empty() {
                        write_property(&mut writer, &scopes, name, shape, items, &child_indent)?;
                    }
                    inside_description = None;
                }
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, Event::End(e.borrow()))?;
                scopes.pop();
                depth -= 1;
            }
            Event::Eof => break,
            other => {
                if let Some(p) = pending.take() {
                    write(&mut writer, p)?;
                }
                write(&mut writer, other)?;
            }
        }
    }
    if let Some(p) = pending.take() {
        write(&mut writer, p)?;
    }
    String::from_utf8(writer.into_inner()).map_err(|e| XmpError::Malformed(e.to_string()))
}

/// Liste `field` de `image`, lue dans son sidecar le plus récent ; vide sans sidecar.
pub fn read_list_of(image: &Path, field: ListField) -> Result<Vec<String>> {
    // Hors ligne (#640) : la liste gardée par l'index, et le journal.
    if field == VERSIONS
        && let Some(list) = crate::journal::offline_versions(image)
    {
        return Ok(list);
    }
    let (path, former) = list_sidecar(image, Convention::default());
    let mut list = read_list_in(&path, field)?;
    // Pas encore repris : comme le fera [`take_over`], les versions de l'ancien fichier
    // s'ajoutent, ses autres listes ne servent que si le sidecar n'en a pas.
    if let Some(former) = former {
        let old = read_list_in(&former, field)?;
        if list.is_empty() {
            list = old;
        } else if field == VERSIONS {
            let missing: Vec<String> = old.into_iter().filter(|i| !list.contains(i)).collect();
            list.extend(missing);
        }
    }
    if field == VERSIONS {
        crate::index::note_versions(&crate::journal::versions_key(image), &list);
    }
    Ok(list)
}

/// Liste `field` du sidecar `path` ; vide s'il n'existe pas.
fn read_list_in(path: &Path, field: ListField) -> Result<Vec<String>> {
    crate::io_watch::access("lecture d'un sidecar", path);
    match fs::read_to_string(path) {
        Ok(text) => read_list(&text, field),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.into()),
    }
}

/// Listes propres à `tri`, reprises toutes ensemble d'un ancien fichier.
const LISTS: [ListField; 3] = [VERSIONS, ADJUST, ADJUST_JPEG];

/// Sidecar des listes de `image` : celui de son développement darktable (`IMG@dt.RAF` :
/// `IMG.RAF.xmp`, `IMG_01.RAF.xmp` pour un clone), à côté des notes, sinon le sien. Et
/// l'ancien fichier à reprendre, s'il existe : jusqu'au 16/11/2026, les listes d'un
/// développement allaient dans un fichier au nom de son chemin propre
/// (`IMG@dt.RAF.xmp`), qui ne devait jamais aller sur le disque.
fn list_sidecar(image: &Path, default: Convention) -> (PathBuf, Option<PathBuf>) {
    match crate::developments::get(image) {
        Some(d) if d.engine == crate::develop::Engine::Darktable => {
            let mut former = image.as_os_str().to_owned();
            former.push(".xmp");
            let former = PathBuf::from(former);
            (d.sidecar, former.is_file().then_some(former))
        }
        _ => (sidecar_path(image, default), None),
    }
}

/// Reprend dans `path` les listes de l'ancien fichier `former`, puis supprime `former`
/// (créé par `tri` seul : rien d'autre ne s'y trouve à garder). Rien ne se perd : les
/// versions s'ajoutent à celles de `path` ; des réglages différents des siens laissent
/// `former` en place.
fn take_over(path: &Path, former: &Path) -> Result<()> {
    let old = fs::read_to_string(former)?;
    let original = fs::read_to_string(path)?;
    let mut text = original.clone();
    let mut keep = false;
    // Ce qui reste à reprendre dans `former` (le reste en est retiré).
    let mut rest = old.clone();
    for field in LISTS {
        let items = read_list(&old, field)?;
        let current = read_list(&text, field)?;
        if items.is_empty() {
            continue;
        }
        if items == current {
            rest = apply_list(&rest, field, &[])?;
            continue;
        }
        let wanted: Vec<String> = if current.is_empty() {
            items
        } else if field == VERSIONS {
            let mut all = current;
            all.extend(
                items
                    .into_iter()
                    .filter(|i| !all.contains(i))
                    .collect::<Vec<_>>(),
            );
            all
        } else {
            keep = true;
            continue;
        };
        text = apply_list(&text, field, &wanted)?;
        if read_list(&text, field)? != wanted {
            return Err(XmpError::Malformed(format!(
                "{} : liste non reprise",
                path.display()
            )));
        }
        rest = apply_list(&rest, field, &[])?;
    }
    if text != original {
        let tmp = path.with_extension(format!("xmp.{}.tmp", std::process::id()));
        fs::write(&tmp, &text)?;
        if let Err(e) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
    }
    if keep {
        if rest != old {
            fs::write(former, rest)?;
        }
    } else {
        fs::remove_file(former)?;
    }
    Ok(())
}

/// Écrit la liste `field` de `image` dans son sidecar le plus récent (créé selon `default`
/// s'il n'existe pas ; rien n'est créé pour une liste vide), comme [`write()`] : relu juste
/// avant, seule la liste change, écriture atomique. Renvoie le sidecar utilisé.
pub fn write_list(
    image: &Path,
    field: ListField,
    items: &[String],
    default: Convention,
) -> Result<PathBuf> {
    // Hors ligne (#640) : dans le journal, écrites au retour du disque.
    if field == VERSIONS && crate::journal::offline_versions(image).is_some() {
        crate::journal::record_offline_versions(image, items)?;
        return Ok(list_sidecar(image, default).0);
    }
    let (path, former) = list_sidecar(image, default);
    if let Some(former) = &former {
        take_over(&path, former)?;
    }
    crate::io_watch::access("écriture d'un sidecar", &path);
    let original = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    if original.is_none() && items.is_empty() {
        return Ok(path);
    }
    // Un sidecar créé pour une liste (une version, des réglages) porte aussi les notes que
    // `tri` retient de l'image : vide, il contredirait les notes portées par l'image
    // elle-même ou un autre sidecar, et la synchronisation y verrait un conflit (retour
    // du 16/11/2026).
    let fresh;
    let base = match original.as_deref() {
        Some(text) => text,
        None => {
            fresh = apply(NEW_PACKET, &remembered_notes(image))?;
            &fresh
        }
    };
    let updated = apply_list(base, field, items)?;
    // Relu avant d'écrire : une liste qui ne se relit pas est une erreur, jamais un succès
    // silencieux (un sidecar inattendu laissait la liste de côté sans rien dire).
    if read_list(&updated, field)? != items {
        return Err(XmpError::Malformed(format!(
            "{} : liste non écrite",
            path.display()
        )));
    }
    if original.as_deref() == Some(updated.as_str()) {
        return Ok(path);
    }
    let tmp = path.with_extension(format!("xmp.{}.tmp", std::process::id()));
    fs::write(&tmp, &updated)?;
    if let Err(e) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    if field == VERSIONS {
        crate::index::note_versions(&crate::journal::versions_key(image), items);
    }
    Ok(path)
}

/// Les notes que `tri` retient de `image` (mémoire du dossier,
/// [`crate::reconcile::Memory`]) ; aucune si rien n'est retenu.
fn remembered_notes(image: &Path) -> Notes {
    let dir = image.parent().unwrap_or(Path::new("."));
    let name = image
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    crate::reconcile::Memory::open(dir)
        .get(&name)
        .map(crate::reconcile::Remembered::notes)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratings_step_up_and_down() {
        let mut n = Notes::default();
        n.step_stars(false);
        assert_eq!(n.stars, 0, "pas sous 0");
        for _ in 0..7 {
            n.step_stars(true);
        }
        assert_eq!(n.stars, 5, "pas au-delà de 5");
        n.step_stars(false);
        assert_eq!(n.stars, 4);
        // Couleurs : dans l'ordre choisi (rouge, jaune, vert), le bleu à part.
        let order = [Color::Red, Color::Yellow, Color::Green];
        let mut n = Notes::default();
        n.step_color(&order, false, false);
        assert!(n.colors.is_empty(), "sans couleur : rien en dessous");
        n.step_color(&order, true, false);
        assert_eq!(n.colors, [Color::Red]);
        n.step_color(&order, true, false);
        n.step_color(&order, true, false);
        n.step_color(&order, true, false);
        assert_eq!(n.colors, [Color::Green], "au bout de la liste");
        n.step_color(&order, false, false);
        assert_eq!(n.colors, [Color::Yellow]);
        n.step_color(&order, false, false);
        n.step_color(&order, false, false);
        assert!(n.colors.is_empty(), "sous la première : plus de couleur");
        // Hors de la liste : une seule couleur, elle est remplacée ; plusieurs, elle reste.
        let blue = || Notes {
            colors: vec![Color::Blue],
            ..Notes::default()
        };
        let mut one = blue();
        one.step_color(&order, true, false);
        assert_eq!(one.colors, [Color::Red]);
        let mut many = blue();
        many.step_color(&order, true, true);
        assert_eq!(many.colors, [Color::Red, Color::Blue]);
        assert_eq!(many.color_rank(&order), Some(0));
        many.step_color(&order, false, true);
        assert_eq!(many.colors, [Color::Blue]);
        assert_eq!(many.color_rank(&order), None);
    }

    #[test]
    fn lists_of_a_darktable_development_live_in_its_sidecar() {
        // Retour du 16/11/2026 : les versions d'un développement allaient dans
        // `IMG@dt.RAF.xmp`, au nom de son chemin propre. Reprises, puis dans `IMG.RAF.xmp`.
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("A.RAF");
        let sidecar = dir.path().join("A.RAF.xmp");
        let darktable = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="1" xmp:Rating="3"/></rdf:RDF></x:xmpmeta>"#;
        fs::write(&sidecar, darktable).unwrap();
        let development = crate::developments::Development {
            engine: crate::develop::Engine::Darktable,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::register(&development);
        let dev = development.path();
        let former = dir.path().join("A@dt.RAF.xmp");
        let story = vec!["story".to_string()];
        let adjust = vec!["{}".to_string()];
        let old = apply_list(
            &apply_list(NEW_PACKET, VERSIONS, &story).unwrap(),
            ADJUST,
            &adjust,
        )
        .unwrap();
        fs::write(&former, old).unwrap();
        // Lues dans l'ancien fichier tant qu'il n'est pas repris.
        assert_eq!(read_list_of(&dev, VERSIONS).unwrap(), story);
        // Écrites : dans le sidecar de darktable, avec ce qu'il y avait d'autre ; l'ancien
        // fichier supprimé.
        let both = vec!["story".to_string(), "post".to_string()];
        let written = write_list(&dev, VERSIONS, &both, Convention::Darktable).unwrap();
        assert_eq!(written, sidecar);
        assert!(!former.exists());
        let text = fs::read_to_string(&sidecar).unwrap();
        assert_eq!(read_list(&text, VERSIONS).unwrap(), both);
        assert_eq!(read_list(&text, ADJUST).unwrap(), adjust, "repris aussi");
        assert!(
            text.contains("darktable:history_end=\"1\""),
            "darktable intact"
        );
        assert_eq!(read(&photo).unwrap().stars, 3);
        assert_eq!(read_list_of(&dev, VERSIONS).unwrap(), both);
        // La photo elle-même (rendu LibRaw) : son sidecar, inchangé dans son principe.
        assert_eq!(
            read_list_of(&photo, VERSIONS).unwrap(),
            both,
            "même fichier"
        );
    }

    #[test]
    fn taking_over_a_former_file_loses_nothing() {
        // Le sidecar a déjà des versions (cadrées sur la photo) et d'autres réglages :
        // versions ajoutées, réglages différents gardés dans l'ancien fichier.
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("B.RAF");
        let sidecar = dir.path().join("B.RAF.xmp");
        let mine = |v: &[&str], a: &[&str]| {
            let v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
            let a: Vec<String> = a.iter().map(|s| s.to_string()).collect();
            apply_list(&apply_list(NEW_PACKET, VERSIONS, &v).unwrap(), ADJUST, &a).unwrap()
        };
        fs::write(&sidecar, mine(&["photo"], &["{\"a\":1}"])).unwrap();
        let development = crate::developments::Development {
            engine: crate::develop::Engine::Darktable,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::register(&development);
        let dev = development.path();
        let former = dir.path().join("B@dt.RAF.xmp");
        fs::write(&former, mine(&["dev"], &["{\"a\":2}"])).unwrap();
        let mut list = read_list_of(&dev, VERSIONS).unwrap();
        assert_eq!(list, ["photo", "dev"], "les deux, le sidecar d'abord");
        list.push("new".to_string());
        write_list(&dev, VERSIONS, &list, Convention::Darktable).unwrap();
        let text = fs::read_to_string(&sidecar).unwrap();
        assert_eq!(read_list(&text, VERSIONS).unwrap(), ["photo", "dev", "new"]);
        assert_eq!(read_list(&text, ADJUST).unwrap(), ["{\"a\":1}"]);
        let kept = fs::read_to_string(&former).unwrap();
        assert!(read_list(&kept, VERSIONS).unwrap().is_empty(), "reprises");
        assert_eq!(read_list(&kept, ADJUST).unwrap(), ["{\"a\":2}"], "gardé");
        // Une version supprimée ne revient pas.
        write_list(
            &dev,
            VERSIONS,
            &["photo".to_string()],
            Convention::Darktable,
        )
        .unwrap();
        assert_eq!(read_list_of(&dev, VERSIONS).unwrap(), ["photo"]);
    }

    /// Sidecar créé par darktable à l'import (structure réelle, auteur anonymisé).
    const DARKTABLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:exif="http://ns.adobe.com/exif/1.0/"
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/"
    xmlns:darktable="http://darktable.sf.net/"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
   exif:DateTimeOriginal="2026:10:16 14:24:58.000"
   xmp:Rating="0"
   xmpMM:DerivedFrom="DSCF0092.RAF"
   darktable:xmp_version="5"
   darktable:history_end="0">
   <darktable:history>
    <rdf:Seq/>
   </darktable:history>
   <dc:creator>
    <rdf:Seq>
     <rdf:li>Auteur &amp; Cie</rdf:li>
    </rdf:Seq>
   </dc:creator>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

    /// Sidecar darktable avec un historique, des masques et une couleur.
    const DEVELOPED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/"
    xmlns:darktable="http://darktable.sf.net/"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
   xmp:Rating="3"
   xmpMM:DerivedFrom="DSCF0092.RAF"
   darktable:import_timestamp="63900000000000"
   darktable:xmp_version="5"
   darktable:raw_params="0"
   darktable:auto_presets_applied="1"
   darktable:history_end="2"
   darktable:iop_order_version="2">
   <darktable:colorlabels>
    <rdf:Seq>
     <rdf:li>0</rdf:li>
    </rdf:Seq>
   </darktable:colorlabels>
   <darktable:masks_history>
    <rdf:Seq/>
   </darktable:masks_history>
   <darktable:history>
    <rdf:Seq>
     <rdf:li
      darktable:num="0"
      darktable:operation="exposure"
      darktable:enabled="1"
      darktable:params="gz01"/>
     <rdf:li
      darktable:num="1"
      darktable:operation="filmicrgb"
      darktable:enabled="1"
      darktable:params="gz02"/>
    </rdf:Seq>
   </darktable:history>
   <dc:subject>
    <rdf:Bag>
     <rdf:li>Mer</rdf:li>
    </rdf:Bag>
   </dc:subject>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

    #[test]
    fn the_darktable_list_goes_before_the_history() {
        // darktable ne relit pas une liste placée après `darktable:history` (constaté par
        // l'utilisateur, fichier écrit par une version précédente de tri).
        let list = "   <darktable:colorlabels>\n    <rdf:Seq>\n     <rdf:li>0</rdf:li>\n    </rdf:Seq>\n   </darktable:colorlabels>\n";
        let end = "   </darktable:history>\n";
        assert!(DEVELOPED.contains(list) && DEVELOPED.contains(end));
        let late = DEVELOPED
            .replace(list, "")
            .replace(end, &format!("{end}{list}"));
        for (rules, colors) in [
            (MULTIPLE, &[Color::Red, Color::Yellow, Color::Blue][..]),
            (SINGLE, &[Color::Green][..]),
        ] {
            for xml in [DEVELOPED, late.as_str()] {
                let out = apply_with(xml, &notes(3, Flag::None, colors), rules).unwrap();
                let at = |tag: &str| {
                    out.find(tag)
                        .unwrap_or_else(|| panic!("{tag} absent :\n{out}"))
                };
                assert!(at("<darktable:masks_history>") < at("<darktable:colorlabels>"));
                assert!(
                    at("</darktable:colorlabels>") < at("<darktable:history>"),
                    "{out}"
                );
                assert_eq!(out.matches("<darktable:colorlabels>").count(), 1);
                assert!(
                    out.contains("   </darktable:colorlabels>\n   <darktable:history>\n"),
                    "{out}"
                );
                assert_eq!(parse_with(&out, rules).unwrap().colors, colors);
            }
        }
        // Sans historique, la liste reste à la fin de la description.
        let bare = DARKTABLE.replace(
            "   <darktable:history>\n    <rdf:Seq/>\n   </darktable:history>\n",
            "",
        );
        assert!(!bare.contains("darktable:history>"));
        let out = apply_with(&bare, &notes(1, Flag::None, &[Color::Red]), SINGLE).unwrap();
        assert!(
            out.contains("</darktable:colorlabels>\n  </rdf:Description>"),
            "{out}"
        );
    }

    #[test]
    fn stripping_darktable_keeps_the_notes_and_everything_else() {
        let stripped = strip_darktable(DEVELOPED).unwrap();
        assert!(!crate::developments::is_darktable(&stripped));
        for gone in [
            "darktable:history",
            "darktable:masks_history",
            "import_timestamp",
            "raw_params",
            "auto_presets_applied",
            "iop_order_version",
            "filmicrgb",
        ] {
            assert!(!stripped.contains(gone), "{gone} encore là :\n{stripped}");
        }
        let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/"
    xmlns:darktable="http://darktable.sf.net/"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
   xmp:Rating="3"
   xmpMM:DerivedFrom="DSCF0092.RAF">
   <darktable:colorlabels>
    <rdf:Seq>
     <rdf:li>0</rdf:li>
    </rdf:Seq>
   </darktable:colorlabels>
   <dc:subject>
    <rdf:Bag>
     <rdf:li>Mer</rdf:li>
    </rdf:Bag>
   </dc:subject>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;
        assert_eq!(stripped, expected);
        let notes = parse(&stripped).unwrap();
        assert_eq!(
            (notes.stars, notes.colors.as_slice()),
            (3, &[Color::Red][..])
        );
        // Un XMP sans rien de darktable : inchangé, octet pour octet.
        let lightroom = DEVELOPED.replace("darktable", "crs");
        assert_eq!(strip_darktable(&lightroom).unwrap(), lightroom);
        // Un XMP déjà dépouillé ne change plus.
        assert_eq!(strip_darktable(&stripped).unwrap(), stripped);
    }

    fn notes(stars: u8, flag: Flag, colors: &[Color]) -> Notes {
        Notes {
            stars,
            flag,
            colors: colors.to_vec(),
        }
    }

    #[test]
    fn a_list_is_written_read_back_and_left_alone_by_the_notes() {
        let items = vec![
            r#"{"name":"Story & co","crop":[0.1,0,0.5,1]}"#.to_string(),
            "<deux>".to_string(),
        ];
        let with = apply_list(DARKTABLE, VERSIONS, &items).unwrap();
        assert_eq!(
            read_list(&with, VERSIONS).unwrap(),
            items,
            "relue à l'identique"
        );
        assert!(with.contains("xmlns:tri=\"urn:tri:xmp:1.0\""));
        assert!(
            with.contains("&amp; co") && with.contains("&lt;deux&gt;"),
            "échappée"
        );
        // Tout le reste intact : retirer la liste redonne le fichier d'origine.
        assert_eq!(apply_list(&with, VERSIONS, &[]).unwrap(), DARKTABLE);
        // Inchangée : octet pour octet.
        assert_eq!(apply_list(&with, VERSIONS, &items).unwrap(), with);
        // Les notes ne la touchent pas.
        let rated = apply(&with, &notes(3, Flag::Accepted, &[Color::Red])).unwrap();
        assert_eq!(read_list(&rated, VERSIONS).unwrap(), items);
        assert_eq!(parse(&rated).unwrap().stars, 3);
        // Une seule liste, même réécrite.
        let again = apply_list(&rated, VERSIONS, &items[..1]).unwrap();
        assert_eq!(
            again.matches("tri:Versions").count(),
            2,
            "ouverture et fermeture"
        );
        assert_eq!(read_list(&again, VERSIONS).unwrap(), items[..1]);
        // Paquet neuf (rdf:Description vide) : liste ajoutée aussi.
        let fresh = apply_list(NEW_PACKET, VERSIONS, &items).unwrap();
        assert_eq!(read_list(&fresh, VERSIONS).unwrap(), items);
    }

    /// Sidecar façon Lightroom : un rdf:Description niché dans une propriété (coordonnées
    /// du photographe), et un champ à nous après lui (retour du 23/10/2026 : une version
    /// « enregistrée » n'était jamais écrite dans ces sidecars).
    const NESTED: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:Iptc4xmpCore="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/">
   <xmp:Rating>1</xmp:Rating>
   <Iptc4xmpCore:CreatorContactInfo>
    <rdf:Description>
     <Iptc4xmpCore:CiAdrCity>Ville</Iptc4xmpCore:CiAdrCity>
    </rdf:Description>
   </Iptc4xmpCore:CreatorContactInfo>
   <xmp:Label>Red</xmp:Label>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

    #[test]
    fn a_description_nested_in_a_property_is_not_the_main_one() {
        // Lecture : le champ après le bloc niché est vu.
        let read = parse(NESTED).unwrap();
        assert_eq!((read.stars, read.colors.clone()), (1, vec![Color::Red]));
        // Notes : l'élément remplacé, pas doublé ; le bloc niché intact.
        let rated = apply(NESTED, &notes(4, Flag::None, &[])).unwrap();
        let back = parse(&rated).unwrap();
        assert_eq!((back.stars, back.colors), (4, vec![]), "{rated}");
        assert!(!rated.contains("xmp:Label"), "{rated}");
        assert!(rated.contains("<Iptc4xmpCore:CiAdrCity>Ville</Iptc4xmpCore:CiAdrCity>"));
        // Liste (versions) : écrite dans le bloc principal, relue.
        let items = vec![r#"{"name":"Story"}"#.to_string()];
        let with = apply_list(NESTED, VERSIONS, &items).unwrap();
        assert_eq!(read_list(&with, VERSIONS).unwrap(), items, "{with}");
        assert_eq!(apply_list(&with, VERSIONS, &[]).unwrap(), NESTED);
    }

    /// Bloc principal auto-fermant, notes en attributs (forme d'ExifTool).
    const SELF_CLOSING: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
   xmp:Rating="2"/>
 </rdf:RDF>
</x:xmpmeta>
"#;

    #[test]
    fn a_list_opens_a_self_closing_description() {
        let items = vec![r#"{"name":"Story"}"#.to_string()];
        let with = apply_list(SELF_CLOSING, VERSIONS, &items).unwrap();
        assert_eq!(read_list(&with, VERSIONS).unwrap(), items, "{with}");
        assert_eq!(parse(&with).unwrap().stars, 2, "notes gardées : {with}");
        // Rien à écrire : le bloc reste tel quel.
        assert_eq!(
            apply_list(SELF_CLOSING, VERSIONS, &[]).unwrap(),
            SELF_CLOSING
        );
    }

    #[test]
    fn reads_the_darktable_sidecar() {
        assert_eq!(parse(DARKTABLE).unwrap(), Notes::default());
    }

    /// Sidecar d'un JPEG réécrit par darktable (retour du 08/11/2026) : la couleur a changé
    /// dans darktable (rouge), le `xmp:Label` posé avant par un autre logiciel est resté.
    const DARKTABLE_STALE_LABEL: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:digiKam="http://www.digikam.org/ns/1.0/"
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:darktable="http://darktable.sf.net/"
   digiKam:ColorLabel="4"
   xmp:Label="Green"
   xmp:Rating="3"
   darktable:xmp_version="5">
   <darktable:colorlabels>
    <rdf:Seq>
     <rdf:li>0</rdf:li>
    </rdf:Seq>
   </darktable:colorlabels>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>"#;

    const SINGLE: Rules = Rules {
        multiple: false,
        sources: ColorSources::DEFAULT,
        fields: Fields::ALL,
    };
    const SINGLE_LABEL: Rules = Rules {
        multiple: false,
        sources: ColorSources([
            ColorSource::Label,
            ColorSource::Darktable,
            ColorSource::Digikam,
        ]),
        fields: Fields::ALL,
    };
    const MULTIPLE: Rules = Rules {
        multiple: true,
        sources: ColorSources::DEFAULT,
        fields: Fields::ALL,
    };

    /// `DARKTABLE_STALE_LABEL` avec la liste de darktable remplacée par `items`
    /// (`None` : sans liste).
    fn with_darktable_colors(items: Option<&[u8]>) -> String {
        let list = "<darktable:colorlabels>\n    <rdf:Seq>\n     <rdf:li>0</rdf:li>\n    </rdf:Seq>\n   </darktable:colorlabels>";
        assert!(DARKTABLE_STALE_LABEL.contains(list));
        let new = items.map_or(String::new(), |items| {
            let lis: String = items
                .iter()
                .map(|n| format!("\n     <rdf:li>{n}</rdf:li>"))
                .collect();
            format!("<darktable:colorlabels>\n    <rdf:Seq>{lis}\n    </rdf:Seq>\n   </darktable:colorlabels>")
        });
        DARKTABLE_STALE_LABEL.replace(list, &new)
    }

    #[test]
    fn one_colour_mode_reads_the_fields_in_the_chosen_order() {
        let red = notes(3, Flag::None, &[Color::Red]);
        let green = notes(3, Flag::None, &[Color::Green]);
        // Désaccord : selon le réglage.
        assert_eq!(parse_with(DARKTABLE_STALE_LABEL, SINGLE).unwrap(), red);
        assert_eq!(
            parse_with(DARKTABLE_STALE_LABEL, SINGLE_LABEL).unwrap(),
            green
        );
        // digiKam en tête : sa couleur (bleu ici), même si les deux autres en ont une.
        let blue_digikam =
            DARKTABLE_STALE_LABEL.replace(r#"digiKam:ColorLabel="4""#, r#"digiKam:ColorLabel="5""#);
        let digikam_first = Rules {
            sources: ColorSources::from(vec![ColorSource::Digikam]),
            ..SINGLE
        };
        assert_eq!(
            digikam_first.sources.0,
            [
                ColorSource::Digikam,
                ColorSource::Darktable,
                ColorSource::Label
            ],
            "les sources oubliées suivent, dans l'ordre par défaut"
        );
        assert_eq!(
            parse_with(&blue_digikam, digikam_first).unwrap(),
            notes(3, Flag::None, &[Color::Blue])
        );
        // Plus rien dans darktable ni Label : digiKam, même en dernier.
        let only_digikam = with_darktable_colors(None).replace(r#"xmp:Label="Green""#, "");
        assert_eq!(parse_with(&only_digikam, SINGLE).unwrap(), green);
        // Doublons ignorés.
        assert_eq!(
            ColorSources::from(vec![ColorSource::Label, ColorSource::Label]).0,
            [
                ColorSource::Label,
                ColorSource::Darktable,
                ColorSource::Digikam
            ]
        );
        // La couleur unique de darktable, faute de Label, est lue comme un Label (le
        // numéro traduit).
        let no_label = DARKTABLE_STALE_LABEL.replace(r#"xmp:Label="Green""#, "");
        assert_eq!(parse_with(&no_label, SINGLE_LABEL).unwrap(), red);
        // Sans liste darktable : Label.
        let no_list = with_darktable_colors(None);
        assert_eq!(parse_with(&no_list, SINGLE).unwrap(), green);
        // Plusieurs couleurs posées dans darktable : toutes lues, pour ne pas les effacer
        // à la prochaine écriture.
        let several = with_darktable_colors(Some(&[0, 3]));
        let both = notes(3, Flag::None, &[Color::Red, Color::Blue]);
        assert_eq!(parse_with(&several, SINGLE).unwrap(), both);
        assert_eq!(parse_with(&several, SINGLE_LABEL).unwrap(), both);
        let out = apply_with(
            &several,
            &notes(4, Flag::None, &[Color::Red, Color::Blue]),
            SINGLE,
        )
        .unwrap();
        assert_eq!(
            parse_with(&out, SINGLE).unwrap().colors,
            both.colors,
            "{out}"
        );
    }

    #[test]
    fn a_label_tri_does_not_know_is_kept_until_a_colour_is_set() {
        // Revue du 14/12/2026 : « Rouge » (Lightroom en français), « Select » (Bridge) ou
        // un libellé personnel disparaissait à la première note écrite.
        let theirs = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmp:Rating="2"
    xmp:Label="Retouche &amp; tirage"/>
 </rdf:RDF>
</x:xmpmeta>"#;
        let read = parse_with(theirs, SINGLE).unwrap();
        assert_eq!(read, notes(2, Flag::None, &[]), "pas une de nos couleurs");
        // Une note : le libellé reste, octet pour octet (entité comprise).
        let out = apply_with(theirs, &notes(3, Flag::None, &[]), SINGLE).unwrap();
        assert!(
            out.contains(r#"xmp:Label="Retouche &amp; tirage""#),
            "{out}"
        );
        assert!(out.contains(r#"xmp:Rating="3""#), "{out}");
        assert_eq!(parse_with(&out, SINGLE).unwrap().stars, 3);
        // La même note : rien ne change.
        assert_eq!(
            apply_with(&out, &notes(3, Flag::None, &[]), SINGLE).unwrap(),
            out
        );
        // Une couleur choisie dans tri le remplace.
        let red = apply_with(theirs, &notes(2, Flag::None, &[Color::Red]), SINGLE).unwrap();
        assert!(red.contains(r#"xmp:Label="Red""#), "{red}");
        assert!(!red.contains("Retouche"), "{red}");
        // En élément : gardé aussi, réécrit en attribut avec ses entités.
        let element = theirs.replace(
            r#"
    xmp:Label="Retouche &amp; tirage"/>"#,
            r#">
   <xmp:Label>Retouche &amp; "tirage"</xmp:Label>
  </rdf:Description>"#,
        );
        let out = apply_with(&element, &notes(3, Flag::None, &[]), SINGLE).unwrap();
        assert!(
            out.contains(r#"xmp:Label="Retouche &amp; &quot;tirage&quot;""#),
            "{out}"
        );
        assert_eq!(parse_with(&out, SINGLE).unwrap().stars, 3, "XML valide");
    }

    #[test]
    fn one_colour_mode_writes_the_label_darktable_and_digikam() {
        let blue = notes(3, Flag::None, &[Color::Blue]);
        let out = apply_with(DARKTABLE_STALE_LABEL, &blue, SINGLE).unwrap();
        assert!(out.contains(r#"xmp:Label="Blue""#), "{out}");
        assert!(out.contains("<rdf:li>3</rdf:li>"), "{out}");
        assert!(out.contains(r#"digiKam:ColorLabel="5""#), "{out}");
        assert_eq!(parse_with(&out, SINGLE_LABEL).unwrap(), blue);
        assert_eq!(parse_with(&out, MULTIPLE).unwrap(), blue);
        // Plus de couleur : les trois retirés.
        let none = apply_with(&out, &notes(3, Flag::None, &[]), SINGLE).unwrap();
        for gone in ["xmp:Label", "colorlabels", "digiKam:ColorLabel"] {
            assert!(!none.contains(gone), "{gone}\n{none}");
        }
    }

    #[test]
    fn greycard_reads_its_own_flag() {
        // #624 : greycard ne lit l'accepté / rejeté que dans `greycard:Flag`.
        let empty = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmp:Rating="2"/></rdf:RDF></x:xmpmeta>"#;
        let picked = apply(empty, &notes(2, Flag::Accepted, &[])).unwrap();
        assert!(picked.contains(r#"greycard:Flag="pick""#), "{picked}");
        assert!(picked.contains(r#"xmlns:greycard="https://greycard.org/ns/1.0/""#));
        let rejected = apply(&picked, &notes(2, Flag::Rejected, &[])).unwrap();
        assert!(rejected.contains(r#"greycard:Flag="reject""#), "{rejected}");
        let none = apply(&rejected, &notes(2, Flag::None, &[])).unwrap();
        assert!(!none.contains("greycard:Flag"), "sans drapeau : retiré");
        // Lu aussi : un accepté posé dans greycard (XMP écrit par lui).
        let from_greycard = empty.replace(
            r#"xmp:Rating="2""#,
            r#"xmp:Rating="2" xmlns:greycard="https://greycard.org/ns/1.0/" greycard:Flag="pick""#,
        );
        assert_eq!(parse(&from_greycard).unwrap().flag, Flag::Accepted);
    }

    #[test]
    fn unchecked_fields_are_left_as_they_are() {
        let rules = Rules {
            fields: Fields {
                label: false,
                darktable: false,
                digikam: false,
                lightroom: false,
                greycard: false,
            },
            ..SINGLE
        };
        let full = notes(4, Flag::Accepted, &[Color::Blue]);
        let out = apply_with(DARKTABLE_STALE_LABEL, &full, rules).unwrap();
        // Seuls les champs toujours gérés changent : les étoiles.
        assert!(out.contains(r#"xmp:Rating="4""#), "{out}");
        for kept in [
            r#"xmp:Label="Green""#,
            r#"digiKam:ColorLabel="4""#,
            "<rdf:li>0</rdf:li>",
        ] {
            assert!(out.contains(kept), "{kept}\n{out}");
        }
        for absent in ["xmpDM:pick", "digiKam:PickLabel"] {
            assert!(!out.contains(absent), "{absent}\n{out}");
        }
        // Darktable seul coché : sa liste suit, le reste non.
        let only_dt = Rules {
            fields: Fields {
                darktable: true,
                ..rules.fields
            },
            ..rules
        };
        let out = apply_with(DARKTABLE_STALE_LABEL, &full, only_dt).unwrap();
        assert!(out.contains("<rdf:li>3</rdf:li>") && out.contains(r#"xmp:Label="Green""#));
        // Un champ décoché n'est pas lu non plus : il sort de l'ordre des couleurs.
        assert_eq!(
            parse_with(DARKTABLE_STALE_LABEL, rules).unwrap(),
            notes(3, Flag::None, &[])
        );
        let label_only = Rules {
            fields: Fields {
                label: true,
                ..rules.fields
            },
            ..rules
        };
        assert_eq!(
            parse_with(DARKTABLE_STALE_LABEL, label_only).unwrap(),
            notes(3, Flag::None, &[Color::Green])
        );
        let rejected_digikam = DARKTABLE_STALE_LABEL.replace(
            r#"xmp:Rating="3""#,
            r#"xmp:Rating="3" digiKam:PickLabel="1""#,
        );
        assert_eq!(
            parse_with(&rejected_digikam, rules).unwrap().flag,
            Flag::None
        );
        assert_eq!(
            parse_with(&rejected_digikam, SINGLE).unwrap().flag,
            Flag::Rejected
        );
        // Plusieurs couleurs sans darktable géré : une seule (sa liste est le seul champ
        // qui en porte plusieurs).
        let multiple_without_dt = Rules {
            multiple: true,
            ..label_only
        };
        assert!(!multiple_without_dt.several());
        let out = apply_with(DARKTABLE_STALE_LABEL, &full, multiple_without_dt).unwrap();
        assert!(out.contains(r#"xmp:Label="Blue""#), "{out}");
    }

    #[test]
    fn several_colours_mode_handles_only_the_darktable_list() {
        // Lecture : la liste de darktable, pas le Label resté en arrière.
        let several = with_darktable_colors(Some(&[0, 3]));
        let both = notes(3, Flag::None, &[Color::Red, Color::Blue]);
        assert_eq!(parse_with(&several, MULTIPLE).unwrap(), both);
        assert_eq!(
            parse_with(DARKTABLE_STALE_LABEL, MULTIPLE).unwrap(),
            notes(3, Flag::None, &[Color::Red])
        );
        // Sans liste (Lightroom, XnView…) : Label.
        assert_eq!(
            parse_with(&with_darktable_colors(None), MULTIPLE).unwrap(),
            notes(3, Flag::None, &[Color::Green])
        );
        // Écriture de plusieurs couleurs : la liste ; Label et digiKam tels quels (ils
        // n'en portent qu'une).
        let three = notes(3, Flag::None, &[Color::Red, Color::Green, Color::Purple]);
        let out = apply_with(DARKTABLE_STALE_LABEL, &three, MULTIPLE).unwrap();
        assert_eq!(parse_with(&out, MULTIPLE).unwrap(), three, "{out}");
        assert!(out.contains(r#"xmp:Label="Green""#), "{out}");
        assert!(out.contains(r#"digiKam:ColorLabel="4""#), "{out}");
        // Une seule couleur : aussi Label et digiKam, pour les logiciels qui ne lisent
        // qu'eux (Greycard, Lightroom ; retour du 06/12/2026).
        let blue = notes(3, Flag::None, &[Color::Blue]);
        let out = apply_with(DARKTABLE_STALE_LABEL, &blue, MULTIPLE).unwrap();
        assert!(out.contains(r#"xmp:Label="Blue""#), "{out}");
        assert!(out.contains(r#"digiKam:ColorLabel="5""#), "{out}");
        assert!(out.contains("<rdf:li>3</rdf:li>"), "{out}");
        assert_eq!(parse_with(&out, MULTIPLE).unwrap(), blue);
        assert_eq!(parse_with(&out, SINGLE_LABEL).unwrap(), blue);
        // Même couleur dans la liste, Label resté en arrière : remis d'accord.
        let red = notes(3, Flag::None, &[Color::Red]);
        let out = apply_with(DARKTABLE_STALE_LABEL, &red, MULTIPLE).unwrap();
        assert!(out.contains(r#"xmp:Label="Red""#), "{out}");
        assert_eq!(parse_with(&out, SINGLE_LABEL).unwrap(), red);
        // Plus de couleur : les trois retirés.
        let none = apply_with(&out, &notes(3, Flag::None, &[]), MULTIPLE).unwrap();
        for gone in ["xmp:Label", "colorlabels", "digiKam:ColorLabel"] {
            assert!(!none.contains(gone), "{gone}\n{none}");
        }
        // Rien à changer, tout d'accord : fichier identique.
        assert_eq!(apply_with(&out, &red, MULTIPLE).unwrap(), out);
    }

    #[test]
    fn unchanged_notes_leave_the_file_byte_for_byte_identical() {
        assert_eq!(apply(DARKTABLE, &Notes::default()).unwrap(), DARKTABLE);
    }

    #[test]
    fn changing_stars_only_touches_the_rating() {
        let out = apply(DARKTABLE, &notes(3, Flag::None, &[])).unwrap();
        assert_eq!(parse(&out).unwrap(), notes(3, Flag::None, &[]));
        assert_eq!(
            out,
            DARKTABLE.replace(r#"xmp:Rating="0""#, r#"xmp:Rating="3""#)
        );
    }

    #[test]
    fn everything_else_survives_a_full_update() {
        let full = notes(4, Flag::Accepted, &[Color::Green]);
        let out = apply(DARKTABLE, &full).unwrap();
        assert_eq!(parse(&out).unwrap(), full);
        for kept in [
            "x:xmptk=\"XMP Core 4.4.0-Exiv2\"",
            "exif:DateTimeOriginal=\"2026:10:16 14:24:58.000\"",
            "xmpMM:DerivedFrom=\"DSCF0092.RAF\"",
            "darktable:history_end=\"0\"",
            "<darktable:history>\n    <rdf:Seq/>\n   </darktable:history>",
            "<rdf:li>Auteur &amp; Cie</rdf:li>",
        ] {
            assert!(out.contains(kept), "perdu : {kept}\n{out}");
        }
        // Une seule couleur : les trois champs, lisibles partout.
        assert!(out.contains(r#"xmp:Label="Green""#));
        assert!(out.contains(r#"digiKam:ColorLabel="4""#));
        assert!(out.contains("<darktable:colorlabels>"));
        assert!(out.contains(r#"xmlns:digiKam="http://www.digikam.org/ns/1.0/""#));
        assert!(out.contains(r#"xmpDM:pick="1""#) && out.contains(r#"xmpDM:good="True""#));
        // Et revenir à rien redonne exactement le fichier de départ, aux champs « 0 » près.
        let back = apply(&out, &Notes::default()).unwrap();
        assert_eq!(parse(&back).unwrap(), Notes::default());
        for gone in ["colorlabels", "xmp:Label=", "ColorLabel=", "xmpDM:good="] {
            assert!(!back.contains(gone), "{gone} aurait dû disparaître\n{back}");
        }
        // Les champs qui existaient restent, remis à zéro.
        assert!(back.contains(r#"xmp:Rating="0""#) && back.contains(r#"digiKam:PickLabel="0""#));
    }

    #[test]
    fn rejecting_keeps_the_stars_for_later() {
        let rejected = notes(3, Flag::Rejected, &[]);
        let out = apply(DARKTABLE, &rejected).unwrap();
        assert!(out.contains(r#"xmp:Rating="-1""#), "standard : -1 = rejeté");
        assert!(out.contains(r#"tri:RatingBeforeReject="3""#));
        assert!(out.contains(r#"digiKam:PickLabel="1""#) && out.contains(r#"xmpDM:pick="-1""#));
        assert_eq!(parse(&out).unwrap(), rejected);
        // Annuler le rejet : les étoiles reviennent, le champ tri disparaît.
        let back = apply(&out, &notes(3, Flag::None, &[])).unwrap();
        assert!(back.contains(r#"xmp:Rating="3""#));
        assert!(!back.contains("RatingBeforeReject"));
        assert_eq!(parse(&back).unwrap(), notes(3, Flag::None, &[]));
    }

    #[test]
    fn several_colors_go_to_darktable_only() {
        let two = notes(0, Flag::None, &[Color::Red, Color::Blue]);
        let out = apply(DARKTABLE, &two).unwrap();
        assert!(!out.contains("xmp:Label"), "darktable n'en verrait qu'une");
        assert!(out.contains("<rdf:li>0</rdf:li>") && out.contains("<rdf:li>3</rdf:li>"));
        assert_eq!(parse(&out).unwrap(), two);
    }

    #[test]
    fn element_form_and_other_prefixes_are_understood() {
        // Bridge : préfixe « xap » et valeurs en éléments.
        let bridge = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:xap="http://ns.adobe.com/xap/1.0/">
   <xap:Rating>2</xap:Rating>
   <xap:Label>Blue</xap:Label>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>"#;
        assert_eq!(parse(bridge).unwrap(), notes(2, Flag::None, &[Color::Blue]));
        let out = apply(bridge, &notes(5, Flag::None, &[Color::Blue])).unwrap();
        assert!(
            out.contains(r#"xap:Rating="5""#),
            "même préfixe que le fichier\n{out}"
        );
        assert!(
            !out.contains("<xap:Rating>"),
            "ancienne forme élément retirée"
        );
        assert!(
            !out.contains("xmlns:xmp="),
            "pas de seconde déclaration du même espace"
        );
        assert_eq!(parse(&out).unwrap(), notes(5, Flag::None, &[Color::Blue]));
    }

    #[test]
    fn values_written_by_other_software_are_read() {
        let lightroom = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:xmpDM="http://ns.adobe.com/xmp/1.0/DynamicMedia/"
    xmp:Rating="3.0" xmpDM:pick="1" xmpDM:good="True"/>
 </rdf:RDF></x:xmpmeta>"#;
        assert_eq!(parse(lightroom).unwrap(), notes(3, Flag::Accepted, &[]));
        let digikam = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:digiKam="http://www.digikam.org/ns/1.0/" digiKam:PickLabel="1" digiKam:ColorLabel="6"/>
 </rdf:RDF></x:xmpmeta>"#;
        assert_eq!(
            parse(digikam).unwrap(),
            notes(0, Flag::Rejected, &[Color::Purple])
        );
    }

    #[test]
    fn an_empty_description_can_receive_colors() {
        let empty = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about=""/></rdf:RDF></x:xmpmeta>"#;
        let two = notes(1, Flag::None, &[Color::Yellow, Color::Purple]);
        let out = apply(empty, &two).unwrap();
        assert_eq!(parse(&out).unwrap(), two, "{out}");
    }

    #[test]
    fn malformed_or_foreign_files_are_refused() {
        assert!(matches!(
            apply("<x:xmpmeta><rdf:RDF></x:xmpmeta>", &Notes::default()),
            Err(XmpError::Malformed(_))
        ));
        assert!(matches!(
            parse("<root><child/></root>"),
            Err(XmpError::NoDescription)
        ));
    }

    #[test]
    fn new_packet_is_minimal_and_valid() {
        let out = apply(NEW_PACKET, &notes(2, Flag::None, &[])).unwrap();
        assert_eq!(parse(&out).unwrap(), notes(2, Flag::None, &[]));
        assert_eq!(apply(NEW_PACKET, &Notes::default()).unwrap(), NEW_PACKET);
    }

    #[test]
    fn sidecar_names_follow_the_convention() {
        let image = Path::new("/photos/DSCF0092.RAF");
        assert_eq!(
            Convention::Darktable.sidecar(image),
            Path::new("/photos/DSCF0092.RAF.xmp")
        );
        assert_eq!(
            Convention::Adobe.sidecar(image),
            Path::new("/photos/DSCF0092.xmp")
        );
        assert_eq!(
            Convention::of(image, Path::new("/photos/DSCF0092.RAF.XMP")),
            Convention::Darktable
        );
        assert_eq!(
            Convention::of(image, Path::new("/photos/DSCF0092.xmp")),
            Convention::Adobe
        );
    }

    #[test]
    fn stars_are_capped_and_keep_the_flag() {
        let mut n = Notes {
            flag: Flag::Rejected,
            ..Notes::default()
        };
        n.set_stars(7);
        assert_eq!((n.stars, n.flag), (5, Flag::Rejected));
    }

    #[test]
    fn single_color_replaces_or_removes() {
        let mut n = Notes::default();
        n.toggle_color(Color::Red, false);
        n.toggle_color(Color::Blue, false);
        assert_eq!(n.colors, [Color::Blue]);
        n.toggle_color(Color::Blue, false);
        assert!(n.colors.is_empty());
    }

    #[test]
    fn multiple_colors_toggle_and_stay_sorted() {
        let mut n = Notes::default();
        n.toggle_color(Color::Purple, true);
        n.toggle_color(Color::Red, true);
        assert_eq!(n.colors, [Color::Red, Color::Purple]);
        assert!(n.has_color(Color::Purple));
        n.toggle_color(Color::Purple, true);
        assert_eq!(n.colors, [Color::Red]);
        n.clear_colors();
        assert_eq!(n, Notes::EMPTY);
    }
}
