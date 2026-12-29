//! Export d'images développées (19/10/2026) : JPEG, TIFF ou PNG, avec un **profil
//! d'export** par usage (« Retouche » : TIFF 16 bits en ProPhoto, vers un éditeur externe ;
//! « Web » : JPEG sRGB). Première étape de l'« après-développement » (voir `CLAUDE.md`).
//!
//! `tri` n'implémente aucun profil couleur ni format : **darktable fait tout**
//! (`darktable-cli`, déjà piloté pour les rendus développés, voir [`crate::develop`]). Un
//! profil n'est qu'une poignée d'options traduites en arguments de `darktable-cli`. Chaque
//! image est développée d'après son sidecar (`IMAGE.RAF.xmp`, historique et recadrage
//! compris) ; sans développement, avec les réglages par défaut de darktable.
//!
//! Toutes les images d'un export passent par **un seul lancement** de darktable (son
//! démarrage, ~6 s, n'est payé qu'une fois) ; darktable annonce chaque fichier écrit, ce
//! qui donne la progression. Rien n'est jamais écrasé (darktable ajoute `_01`…), aucun
//! sidecar n'est écrit. Voir `doc/en/export.md`.

use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Deserialize;

use crate::develop::{Darktable, DevelopError, Engine, ProfileTool, RapidRaw};
use crate::media::{MediaKind, kind_of};

/// Espaces couleur proposés (liste déroulante des réglages), dans l'ordre de darktable.
pub const COLORS: [&str; 7] = [
    "",
    "srgb",
    "adobergb",
    "rec709",
    "rec2020",
    "prophoto",
    "display-p3",
];

/// Espaces qui n'ont de sens qu'en 16 bits ou plus (idée de l'utilisateur, 19/10/2026 :
/// « empêcher une andouille d'exporter du JPEG en ProPhoto ») : ProPhoto, très large, et
/// les espaces linéaires de darktable. En 8 bits, leurs dégradés se cassent en marches
/// (postérisation) ; sRGB, Adobe RGB et Display P3 restent sûrs en 8 bits.
pub const DEEP_COLORS: [&str; 3] = ["rec709", "rec2020", "prophoto"];

/// Espaces proposés en 8 bits (JPEG) : [`COLORS`] sans [`DEEP_COLORS`].
pub const COLORS_8BIT: [&str; 4] = ["", "srgb", "adobergb", "display-p3"];

/// `color` est-il permis à `bits` bits par canal ? Un profil `.icc` est laissé au jugement
/// de l'utilisateur.
pub fn color_fits(color: &str, bits: u8) -> bool {
    bits >= 16 || !DEEP_COLORS.contains(&color.trim().to_lowercase().as_str())
}

/// Intentions de rendu proposées.
pub const INTENTS: [&str; 5] = ["", "perceptual", "relative", "saturation", "absolute"];

/// Format du fichier écrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// JPEG (8 bits).
    Jpeg,
    /// TIFF (8, 16 ou 32 bits).
    Tiff,
    /// PNG (8 ou 16 bits).
    Png,
    /// HEIC (8 bits), encodé par macOS (`sips`, ImageIO : l'encodeur HEVC du système, rien
    /// de breveté livré avec `tri`) à partir du JPEG fini, dont il garde les métadonnées
    /// (date de prise de vue, appareil, notes). Environ 40 % plus léger qu'un JPEG à
    /// qualité voisine : l'envoi par AirDrop ou vers Photos (10/12/2026). macOS seulement
    /// ([`Format::available`]).
    Heic,
}

impl Format {
    /// Valeur dans le fichier de configuration (`"jpeg"`, `"tiff"`, `"png"`).
    pub fn key(self) -> &'static str {
        match self {
            Format::Jpeg => "jpeg",
            Format::Tiff => "tiff",
            Format::Png => "png",
            Format::Heic => "heic",
        }
    }

    /// Vrai si ce format peut être écrit sur cette machine (HEIC : macOS, par `sips`).
    pub fn available(self) -> bool {
        match self {
            Format::Heic => cfg!(target_os = "macos") && Path::new(SIPS).is_file(),
            _ => true,
        }
    }

    /// Les formats proposés sur cette machine.
    pub fn offered() -> Vec<Format> {
        [Format::Jpeg, Format::Tiff, Format::Png, Format::Heic]
            .into_iter()
            .filter(|f| f.available())
            .collect()
    }

    /// Extension des fichiers écrits.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Jpeg => "jpg",
            Format::Tiff => "tif",
            Format::Png => "png",
            Format::Heic => "heic",
        }
    }
}

/// L'outil de conversion d'images de macOS (ImageIO), qui écrit le HEIC.
const SIPS: &str = "/usr/bin/sips";

/// Accentuation de sortie (idée de l'utilisateur, 19/10/2026, comme Lightroom) : compense
/// la douceur due à la réduction (écran) ou à l'encre (tirage). Appliquée après la
/// réduction ; paramètres dans [`Sharpening`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sharpen {
    /// Aucune.
    #[default]
    None,
    /// Pour l'écran : légère et fine.
    Screen,
    /// Pour le tirage : rayon plus large.
    Print,
}

impl Sharpen {
    /// Valeur dans le fichier de configuration.
    pub fn key(self) -> &'static str {
        match self {
            Sharpen::None => "none",
            Sharpen::Screen => "screen",
            Sharpen::Print => "print",
        }
    }
}

/// Paramètres d'un masque flou (accentuation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unsharp {
    /// Rayon (écart type du flou gaussien), en pixels de l'image écrite.
    pub radius: f32,
    /// Force : 1,0 ajoute toute la différence avec l'image floue.
    pub amount: f32,
    /// Seuil, en niveaux sur 8 bits : en dessous, rien (pas de bruit accentué).
    pub threshold: f32,
}

/// Réglages de l'accentuation (section `[export.sharpening]`).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sharpening {
    /// Écran : rayon (pixels).
    pub screen_radius: f32,
    /// Écran : force.
    pub screen_amount: f32,
    /// Écran : seuil (niveaux sur 8 bits).
    pub screen_threshold: f32,
    /// Tirage : rayon (pixels).
    pub print_radius: f32,
    /// Tirage : force.
    pub print_amount: f32,
    /// Tirage : seuil (niveaux sur 8 bits).
    pub print_threshold: f32,
}

impl Default for Sharpening {
    fn default() -> Self {
        Self {
            screen_radius: 0.6,
            screen_amount: 0.6,
            screen_threshold: 2.0,
            print_radius: 1.2,
            print_amount: 0.9,
            print_threshold: 3.0,
        }
    }
}

impl Eq for Sharpening {}

impl Sharpening {
    /// Paramètres de `sharpen` ; `None` : pas d'accentuation.
    pub fn of(&self, sharpen: Sharpen) -> Option<Unsharp> {
        match sharpen {
            Sharpen::None => None,
            Sharpen::Screen => Some(Unsharp {
                radius: self.screen_radius,
                amount: self.screen_amount,
                threshold: self.screen_threshold,
            }),
            Sharpen::Print => Some(Unsharp {
                radius: self.print_radius,
                amount: self.print_amount,
                threshold: self.print_threshold,
            }),
        }
    }
}

/// Accentue `pixels` (masque flou) : `original + force × (original − flou)`, là où la
/// différence dépasse le seuil.
pub fn unsharp(pixels: &crate::raw::Rgb16, u: Unsharp) -> crate::raw::Rgb16 {
    if u.radius <= 0.0 || u.amount <= 0.0 {
        return pixels.clone();
    }
    let blurred = image::imageops::blur(pixels, u.radius);
    let threshold = u.threshold.max(0.0) * 257.0;
    let mut out = pixels.clone();
    for (o, b) in out.iter_mut().zip(blurred.iter()) {
        let d = f32::from(*o) - f32::from(*b);
        if d.abs() > threshold {
            *o = (f32::from(*o) + u.amount * d).round().clamp(0.0, 65535.0) as u16;
        }
    }
    out
}

/// Ce à quoi un profil s'applique (idée de l'utilisateur, 19/10/2026).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppliesTo {
    /// Partout.
    #[default]
    All,
    /// Au rendu d'un RAW (darktable, LibRaw).
    Raw,
    /// À une image déjà développée : JPEG boîtier, JPEG, TIFF… (« JPEG tel quel » : un RAW
    /// n'a pas d'espace couleur, son rendu doit en recevoir un).
    Flat,
}

impl AppliesTo {
    /// Valeur dans le fichier de configuration.
    pub fn key(self) -> &'static str {
        match self {
            AppliesTo::All => "all",
            AppliesTo::Raw => "raw",
            AppliesTo::Flat => "flat",
        }
    }

    /// Le profil vaut-il pour un export de RAW rendus (`flat` faux) ou d'images déjà
    /// développées (`flat` vrai) ?
    pub fn allows(self, flat: bool) -> bool {
        match self {
            AppliesTo::All => true,
            AppliesTo::Raw => !flat,
            AppliesTo::Flat => flat,
        }
    }
}

/// Profil d'export : ce qu'on produit pour un usage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Identifiant (`[export.profiles.<id>]`).
    pub id: String,
    /// Nom affiché ; vide : nom traduit des profils fournis, sinon l'identifiant.
    pub name: String,
    /// Format.
    pub format: Format,
    /// Bits par canal : 8 (JPEG), 8 ou 16 (PNG), 8, 16 ou 32 (TIFF).
    pub bits: u8,
    /// Qualité JPEG (1 à 100).
    pub quality: u8,
    /// Espace couleur, ceux de la liste d'export de darktable (sans les variantes HDR) :
    /// `srgb`, `adobergb`, `prophoto` (linéaire, celui de darktable), `rec709` et
    /// `rec2020` (linéaires), `display-p3` ; ou le chemin d'un profil `.icc` / `.icm` ; ou
    /// `""` (« réglages de l'image » : module « profil de couleur de sortie »).
    pub color: String,
    /// Intention de rendu : `perceptual`, `relative`, `saturation`, `absolute`, ou `""`
    /// (celle du développement).
    pub intent: String,
    /// Côté long maximal en pixels ; 0 : pleine définition (jamais d'agrandissement).
    pub max_side: u32,
    /// Nom des fichiers écrits, un **gabarit** (#485, 15/11/2026) : les champs de
    /// [`crate::naming`] (`{name}` : le nom de l'image, [`export_name`] ; `{date}`,
    /// `{time}`, `{folder}`, `{camera}`, `{n}` : le rang dans l'ordre de l'export), sans
    /// extension ; `{name}` par défaut. L'ancienne clé `suffix` s'y ajoute (`suffix =
    /// "-web"` vaut `{name}-web`). Version, morceau et JPEG de paire s'ajoutent après.
    pub file_name: String,
    /// Dossier des fichiers écrits (idée de l'utilisateur, 19/10/2026 : propre au profil),
    /// un **gabarit** depuis le 14/11/2026 (#480) : `{source}` (le dossier de chaque
    /// image), `/…` absolu, `~/…` depuis le dossier personnel, et les champs de
    /// [`crate::naming`] sauf `{n}` (`~/Images/Export/{date}_{folder}`). Un ancien dossier
    /// relatif vaut `{source}/…` ([`folder_template`]). Les variables de darktable
    /// (`$(YEAR)`…) passent telles quelles.
    pub folder: String,
    /// JPEG **sans recompression** quand c'est possible (idée de l'utilisateur,
    /// 19/10/2026) : un JPEG d'origine copié tel quel, un JPEG boîtier écrit tel quel
    /// (orientation posée dans l'EXIF) ; une image à réduire est réencodée. Sans effet sur
    /// un rendu (darktable, LibRaw) ni hors JPEG.
    pub passthrough: bool,
    /// Ce à quoi il s'applique : `"all"`, `"raw"` (rendu d'un RAW), `"flat"` (image déjà
    /// développée) ; la boîte d'export ne propose que les profils qui conviennent.
    pub applies_to: AppliesTo,
    /// Accentuation de sortie : `"none"`, `"screen"`, `"print"`.
    pub sharpen: Sharpen,
    /// Métadonnées des fichiers écrits (clé `metadata`, ancienne clé `iptc`) : vide,
    /// telles que le rendu les écrit ; l'identifiant d'un jeu `[iptc.sets.<id>]`, ses
    /// métadonnées de création ajoutées (#277) ; [`STRIP`], toutes retirées
    /// ([`crate::strip`]).
    pub metadata: String,
}

/// Valeur de `metadata` d'un profil : retirer toutes les métadonnées des fichiers écrits
/// (idée de l'utilisateur, 25/11/2026 : un export pour le web, sans rien d'autre que
/// l'image).
pub const STRIP: &str = "strip";

impl Profile {
    /// Profil de base d'un identifiant inconnu des profils fournis : JPEG sRGB.
    fn base(id: &str) -> Profile {
        Profile {
            id: id.into(),
            name: String::new(),
            format: Format::Jpeg,
            bits: 8,
            quality: 90,
            color: "srgb".into(),
            intent: String::new(),
            max_side: 0,
            file_name: NAME.into(),
            folder: "{source}/export".into(),
            // Retour de l'utilisateur (19/10/2026) : par défaut, ne jamais recompresser un
            // JPEG quand on peut l'éviter.
            passthrough: true,
            applies_to: AppliesTo::All,
            sharpen: Sharpen::None,
            metadata: String::new(),
        }
    }

    /// Les profils fournis : les usages de l'utilisateur (19/10/2026), modifiables.
    pub fn defaults() -> Vec<Profile> {
        vec![
            Profile {
                format: Format::Tiff,
                bits: 16,
                color: "prophoto".into(),
                ..Profile::base("edit")
            },
            // « JPEG tel quel » (demandé le 19/10/2026) : un JPEG d'origine est copié sans
            // rien toucher (ni taille, ni espace couleur : un JPEG Adobe RGB le reste) ; un
            // RAW sort en JPEG pleine taille, dans l'espace du développement.
            Profile {
                quality: 100,
                color: String::new(),
                applies_to: AppliesTo::Flat,
                ..Profile::base("asis")
            },
            Profile {
                max_side: 2048,
                sharpen: Sharpen::Screen,
                ..Profile::base("web")
            },
            // Partage (AirDrop, retour du 30/11/2026 : un RAW partait tel quel, illisible
            // à l'arrivée) : sRGB pleine taille ; en HEIC depuis le 10/12/2026 (AirDrop et
            // Photos, macOS seulement : tout appareil Apple le lit, ~40 % plus léger qu'un
            // JPEG) ; un JPEG sRGB est converti directement, le reste passe par un TIFF sans perte.
            Profile {
                format: Format::Heic,
                quality: 80,
                ..Profile::base("share")
            },
        ]
    }

    /// Profil « tel quel » : un JPEG copié sans rien toucher (sans recompression, espace
    /// d'origine, pleine taille) ; sa qualité affichée n'a pas de sens.
    pub fn is_as_is(&self) -> bool {
        self.format == Format::Jpeg
            && self.passthrough
            && self.color.trim().is_empty()
            && self.max_side == 0
            && self.sharpen == Sharpen::None
    }

    /// Les clés du profil telles qu'écrites dans `[export.profiles.<id>]` (pour en créer
    /// un depuis l'interface, toutes ses valeurs explicites).
    pub fn entries(&self) -> Vec<(&'static str, crate::config_edit::Value)> {
        use crate::config_edit::Value;
        vec![
            ("name", Value::Str(self.name.clone())),
            ("format", Value::Str(self.format.key().into())),
            ("bits", Value::Int(i64::from(self.bits))),
            ("quality", Value::Int(i64::from(self.quality))),
            ("color", Value::Str(self.color.clone())),
            ("intent", Value::Str(self.intent.clone())),
            ("max_side", Value::Int(i64::from(self.max_side))),
            ("file_name", Value::Str(self.file_name.clone())),
            ("folder", Value::Str(self.folder.clone())),
            ("passthrough", Value::Bool(self.passthrough)),
            ("applies_to", Value::Str(self.applies_to.key().into())),
            ("sharpen", Value::Str(self.sharpen.key().into())),
            ("metadata", Value::Str(self.metadata.clone())),
        ]
    }

    /// Le profil est-il cohérent ? Sinon, la raison.
    pub fn check(&self) -> Result<(), String> {
        check_name(&self.file_name).map_err(|e| format!("file_name : {e}"))?;
        let bits_ok = match self.format {
            Format::Jpeg => self.bits == 8,
            Format::Png => matches!(self.bits, 8 | 16),
            Format::Tiff => matches!(self.bits, 8 | 16 | 32),
            Format::Heic => self.bits == 8,
        };
        if !bits_ok {
            return Err(crate::t!(
                "export-bad-bits",
                profile = self.id.as_str(),
                bits = self.bits,
                format = self.format.extension()
            ));
        }
        if !(1..=100).contains(&self.quality) {
            return Err(crate::t!(
                "export-bad-quality",
                profile = self.id.as_str(),
                quality = self.quality
            ));
        }
        color_args(&self.color).map_err(|value| {
            crate::t!(
                "export-bad-color",
                profile = self.id.as_str(),
                value = value
            )
        })?;
        if !color_fits(&self.color, self.bits) {
            return Err(crate::t!(
                "export-needs-16-bits",
                profile = self.id.as_str(),
                color = self.color.as_str()
            ));
        }
        intent_arg(&self.intent).map_err(|value| {
            crate::t!(
                "export-bad-intent",
                profile = self.id.as_str(),
                value = value
            )
        })?;
        Ok(())
    }

    /// Arguments de `darktable-cli` propres au profil (avant `--core`) et réglages de sa
    /// configuration (après, en `--conf`). `hq` : haute qualité (rendu complet puis
    /// réduction, `[develop] export_high_quality`) ; `bounds` : la taille demandée (largeur,
    /// hauteur), à la place du côté long du profil.
    fn darktable_args(
        &self,
        hq: bool,
        bounds: Option<(u32, u32)>,
    ) -> Result<(Vec<String>, Vec<String>), String> {
        self.check()?;
        let (width, height) = bounds.unwrap_or((self.max_side, self.max_side));
        let mut args = vec![
            "--out-ext".into(),
            self.format.extension().into(),
            "--width".into(),
            width.to_string(),
            "--height".into(),
            height.to_string(),
            // Haute qualité : toute la chaîne en pleine définition, réduite à la fin
            // (beaucoup de mémoire : 3 Go pour un RAF de 26 Mpx, 10/12/2026) ; sinon
            // darktable réduit tôt.
            "--hq".into(),
            hq.to_string(),
            "--upscale".into(),
            "false".into(),
        ];
        args.extend(color_args(&self.color).expect("vérifié"));
        if let Some(intent) = intent_arg(&self.intent).expect("vérifié") {
            args.extend(["--icc-intent".into(), intent.into()]);
        }
        let conf = match self.format {
            Format::Jpeg => vec![format!(
                "plugins/imageio/format/jpeg/quality={}",
                self.quality
            )],
            Format::Tiff => vec![format!("plugins/imageio/format/tiff/bpp={}", self.bits)],
            Format::Png => vec![format!("plugins/imageio/format/png/bpp={}", self.bits)],
            // Jamais demandé à darktable : un HEIC part d'un TIFF ([`run`]).
            Format::Heic => vec!["plugins/imageio/format/tiff/bpp=8".into()],
        };
        Ok((args, conf))
    }
}

/// `--icc-type` (et `--icc-file`) pour un espace couleur ; `Err(valeur)` si inconnu.
fn color_args(color: &str) -> Result<Vec<String>, String> {
    let lower = color.trim().to_lowercase();
    let builtin = match lower.as_str() {
        "" => return Ok(Vec::new()),
        "srgb" => "SRGB",
        "adobergb" => "ADOBERGB",
        "prophoto" => "PROPHOTO_RGB",
        "rec709" => "LIN_REC709",
        "rec2020" => "LIN_REC2020",
        "display-p3" => "DISPLAY_P3",
        _ if lower.ends_with(".icc") || lower.ends_with(".icm") => {
            let file = crate::settings::expand_home(color.trim());
            return Ok(vec![
                "--icc-type".into(),
                "FILE".into(),
                "--icc-file".into(),
                file.display().to_string(),
            ]);
        }
        _ => return Err(color.into()),
    };
    Ok(vec!["--icc-type".into(), builtin.into()])
}

/// `--icc-intent` pour une intention ; `Ok(None)` : celle du développement.
fn intent_arg(intent: &str) -> Result<Option<&'static str>, String> {
    Ok(Some(match intent.trim().to_lowercase().as_str() {
        "" => return Ok(None),
        "perceptual" => "PERCEPTUAL",
        "relative" => "RELATIVE_COLORIMETRIC",
        "saturation" => "SATURATION",
        "absolute" => "ABSOLUTE_COLORIMETRIC",
        _ => return Err(intent.into()),
    }))
}

/// Un profil tel qu'écrit dans le fichier : chaque clé absente vient du profil fourni de
/// même identifiant (ou du profil de base) ; la fenêtre de réglages peut ainsi n'écrire
/// qu'une valeur.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ProfileToml {
    name: Option<String>,
    format: Option<Format>,
    bits: Option<u8>,
    quality: Option<u8>,
    color: Option<String>,
    intent: Option<String>,
    max_side: Option<u32>,
    file_name: Option<String>,
    /// Ancienne clé, repliée dans `file_name` (#485).
    suffix: Option<String>,
    folder: Option<String>,
    passthrough: Option<bool>,
    applies_to: Option<AppliesTo>,
    sharpen: Option<Sharpen>,
    metadata: Option<String>,
    /// Ancienne clé de `metadata` (#277), lue si `metadata` manque ; les deux présentes
    /// (la fenêtre de réglages a écrit la nouvelle) : `metadata` l'emporte (25/11/2026 :
    /// un alias refusait le fichier, « duplicate field »).
    iptc: Option<String>,
}

/// Les profils d'export, dans l'ordre : profils fournis, puis ceux de l'utilisateur (par
/// identifiant).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profiles(pub Vec<Profile>);

impl Default for Profiles {
    fn default() -> Self {
        Profiles(Profile::defaults())
    }
}

impl<'de> Deserialize<'de> for Profiles {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let written = BTreeMap::<String, ProfileToml>::deserialize(d)?;
        let mut list = Profile::defaults();
        for (id, t) in written {
            let index = match list.iter().position(|p| p.id == id) {
                Some(i) => i,
                None => {
                    list.push(Profile::base(&id));
                    list.len() - 1
                }
            };
            let p = &mut list[index];
            if let Some(v) = t.name {
                p.name = v;
            }
            if let Some(v) = t.format {
                p.format = v;
                // Format changé sans profondeur : celle que le format accepte toujours.
                if t.bits.is_none() && v == Format::Jpeg {
                    p.bits = 8;
                }
            }
            if let Some(v) = t.bits {
                p.bits = v;
            }
            if let Some(v) = t.quality {
                p.quality = v;
            }
            if let Some(v) = t.color {
                p.color = v;
            }
            if let Some(v) = t.intent {
                p.intent = v;
            }
            if let Some(v) = t.max_side {
                p.max_side = v;
            }
            if let Some(v) = t.file_name {
                p.file_name = v;
            }
            // L'ancien suffixe, à la suite du gabarit (`-web` : `{name}-web`).
            if let Some(v) = t.suffix.filter(|v| !v.is_empty()) {
                p.file_name = format!("{}{v}", name_template(&p.file_name));
            }
            if let Some(v) = t.folder {
                p.folder = v;
            }
            if let Some(v) = t.passthrough {
                p.passthrough = v;
            }
            if let Some(v) = t.applies_to {
                p.applies_to = v;
            }
            if let Some(v) = t.sharpen {
                p.sharpen = v;
            }
            if let Some(v) = t.metadata.or(t.iptc) {
                p.metadata = v;
            }
        }
        // Profil incohérent (ProPhoto en JPEG…) : refusé dès la lecture, comme toute
        // valeur invalide (la fenêtre de réglages refuse la modification et dit pourquoi).
        for p in &list {
            p.check().map_err(serde::de::Error::custom)?;
        }
        Ok(Profiles(list))
    }
}

impl Profiles {
    /// Le profil `id`.
    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.0.iter().find(|p| p.id == id)
    }
}

/// Réglages (section `[export]`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExportSettings {
    /// Profil proposé pour un rendu de RAW (identifiant).
    pub default_raw: String,
    /// Profil proposé pour une image déjà développée (JPEG boîtier, JPEG…).
    pub default_flat: String,
    /// Ajouté au nom du JPEG d'une paire exporté avec son RAW (`DSCF0001-camera.jpg`).
    pub camera_suffix: String,
    /// Accentuation de sortie (`[export.sharpening]`).
    pub sharpening: Sharpening,
    /// Profils (`[export.profiles.<id>]`).
    pub profiles: Profiles,
    /// Exports gardés dans le rapport d'export (les plus récents ; 0 : sans limite), voir
    /// [`crate::export_log`].
    pub report_max: usize,
    /// Profil des envois (AirDrop, [`crate::send`]) : ce qui n'est pas un JPEG à envoyer
    /// tel quel est d'abord exporté avec lui (identifiant).
    pub share_profile: String,
    /// Heures pendant lesquelles les fichiers d'un envoi restent dans le cache (le
    /// système les lit après coup : AirDrop copie en fond).
    pub share_keep_hours: u32,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            default_raw: "edit".into(),
            default_flat: "asis".into(),
            camera_suffix: "-camera".into(),
            sharpening: Sharpening::default(),
            profiles: Profiles::default(),
            report_max: 500,
            share_profile: "share".into(),
            share_keep_hours: 24,
        }
    }
}

impl ExportSettings {
    /// Les profils qui s'appliquent à un export d'images déjà développées (`flat`) ou de
    /// rendus de RAW, dans l'ordre (voir [`Profile::applies_to`]).
    pub fn applicable(&self, flat: bool) -> Vec<&Profile> {
        self.profiles
            .0
            .iter()
            .filter(|p| p.applies_to.allows(flat))
            // Un format que cette machine n'écrit pas (HEIC hors macOS) : pas proposé.
            .filter(|p| p.format.available())
            .collect()
    }

    /// Le profil des envois (`share_profile`) ; inconnu : le profil fourni « Partage »
    /// (`share`), sinon un JPEG sRGB pleine taille. Un format que cette machine n'écrit
    /// pas (HEIC hors macOS) devient un JPEG de qualité 95.
    pub fn share_profile(&self) -> Profile {
        let mut profile = self
            .profiles
            .get(&self.share_profile)
            .or_else(|| self.profiles.get("share"))
            .cloned()
            .unwrap_or_else(|| Profile::base("share"));
        if !profile.format.available() {
            profile.format = Format::Jpeg;
            profile.quality = 95;
        }
        profile
    }

    /// Position, dans [`ExportSettings::applicable`], du profil proposé par défaut
    /// (`default_flat` ou `default_raw`) ; le premier s'il est inconnu ou ne s'applique pas.
    pub fn default_index(&self, flat: bool) -> usize {
        let id = if flat {
            &self.default_flat
        } else {
            &self.default_raw
        };
        self.applicable(flat)
            .iter()
            .position(|p| p.id == *id)
            .unwrap_or(0)
    }
}

/// Le gabarit de dossier `folder` (voir [`Profile::folder`]) sous sa forme explicite
/// (#480, décidé le 14/11/2026 : plus de règle implicite « relatif = à côté de chaque
/// image ») : `""` ou `"."` → `{source}`, `export` → `{source}/export` ; un dossier
/// absolu, depuis `~` ou commençant par `{source}` reste tel quel.
pub fn folder_template(folder: &str) -> String {
    let f = folder.trim();
    match f {
        "" | "." | "./" | ".\\" => SOURCE.to_string(),
        _ if f.starts_with(SOURCE) || f.starts_with('~') || Path::new(f).is_absolute() => {
            f.to_string()
        }
        _ => format!("{SOURCE}/{}", f.trim_start_matches("./")),
    }
}

/// Le champ « dossier de l'image » d'un gabarit de dossier.
pub const SOURCE: &str = "{source}";

/// Erreur de forme du gabarit de dossier `folder` (champ inconnu, `{n}`), sans image.
pub fn check_folder(folder: &str) -> Result<(), crate::naming::TemplateError> {
    let template = folder_template(folder);
    let rest = template.replace(SOURCE, "");
    crate::naming::check(&rest)?;
    if crate::naming::uses_counter(&rest) {
        return Err(crate::naming::TemplateError::NotHere("n".into()));
    }
    Ok(())
}

/// Dossier où `folder` (gabarit, voir [`Profile::folder`]) envoie l'export de `image` :
/// ses champs remplis pour elle (date et appareil lus dans le fichier s'il en cite).
pub fn folder_of(folder: &str, image: &Path) -> Result<PathBuf, crate::naming::TemplateError> {
    check_folder(folder)?;
    let template = folder_template(folder);
    let source = image.parent().unwrap_or(Path::new(""));
    let fields = if crate::naming::needs_metadata(&template) {
        crate::naming::Fields::read(image)
    } else {
        crate::naming::Fields::basic(image)
    };
    let parts = template
        .split(SOURCE)
        .map(|part| crate::naming::render(part, &fields, 0))
        .collect::<Result<Vec<_>, _>>()?;
    let path = crate::settings::expand_home(&parts.join(&source.to_string_lossy()));
    Ok(if path.is_absolute() {
        path
    } else {
        source.join(path)
    })
}

/// Comme [`folder_of`], pour montrer un dossier : un gabarit sans valeur pour `image` donne
/// le gabarit lui-même.
pub fn folder_for(folder: &str, image: &Path) -> PathBuf {
    folder_of(folder, image).unwrap_or_else(|_| PathBuf::from(folder_template(folder)))
}

/// Le gabarit de nom par défaut : le nom de l'image ([`export_name`]).
pub const NAME: &str = "{name}";

/// Le gabarit de nom `template` (voir [`Profile::file_name`]) : vide, `{name}`.
pub fn name_template(template: &str) -> &str {
    match template.trim() {
        "" => NAME,
        t => t,
    }
}

/// Erreur de forme du gabarit de nom `template`, sans image : champ inconnu ou mal
/// écrit, `{source}` (un dossier, pas un nom).
pub fn check_name(template: &str) -> Result<(), crate::naming::TemplateError> {
    let template = name_template(template);
    if template.contains(SOURCE) {
        return Err(crate::naming::TemplateError::NotHere("source".into()));
    }
    crate::naming::check(template)
}

/// Nom (sans extension) du fichier exporté de `image`, n° `n` dans l'ordre de l'export,
/// d'après le gabarit `template` : ses champs remplis pour elle (`{name}` : son nom
/// d'export, [`export_name`] ; date et appareil lus dans le fichier s'il en cite), les
/// caractères interdits par les systèmes remplacés.
pub fn name_of(
    template: &str,
    image: &Path,
    n: usize,
) -> Result<String, crate::naming::TemplateError> {
    check_name(template)?;
    let template = name_template(template);
    let mut fields = if crate::naming::needs_metadata(template) {
        crate::naming::Fields::read(image)
    } else {
        crate::naming::Fields::basic(image)
    };
    fields.name = export_name(image);
    Ok(clean_name(&crate::naming::render(template, &fields, n)?))
}

/// `name` sans les caractères interdits par les systèmes (`/ \ : * ? " < > |`).
fn clean_name(name: &str) -> String {
    name.trim()
        .chars()
        .map(|c| {
            if "/\\:*?\"<>|".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// Motif de sortie pour darktable dans le dossier `dir` déjà résolu, si le gabarit de nom
/// `template` ne cite que `{name}` : `$(FILE_NAME)` (nom de l'image sans extension) à sa
/// place ; darktable ajoute l'extension et crée les sous-dossiers (vérifié le 19/10/2026,
/// accents et espaces compris). Un autre champ : `None` (exporté sous le nom de l'image,
/// puis renommé).
fn output_pattern(dir: &Path, template: &str) -> Option<PathBuf> {
    let template = name_template(template);
    let rest = template.replace(NAME, "");
    (!rest.contains('{') && !rest.contains('}'))
        .then(|| dir.join(clean_name(&template.replace(NAME, "$(FILE_NAME)"))))
}

/// Images à exporter parmi `images` : sans doublon, et sans le JPEG d'une paire RAW+JPEG
/// dont le RAW est aussi demandé (même nom, même dossier) : le développement est celui du
/// RAW, et les deux donneraient le même fichier.
pub fn sources(images: &[PathBuf]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let unique: Vec<&PathBuf> = images.iter().filter(|p| seen.insert(*p)).collect();
    let raw_stems: HashSet<PathBuf> = unique
        .iter()
        .filter(|p| kind_of(p) == Some(MediaKind::Raw))
        .map(|p| p.with_extension(""))
        .collect();
    unique
        .into_iter()
        .filter(|p| {
            kind_of(p) != Some(MediaKind::Flat) || !raw_stems.contains(&p.with_extension(""))
        })
        .cloned()
        .collect()
}

/// Résultat d'un export.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Fichiers écrits, dans l'ordre.
    pub written: Vec<PathBuf>,
    /// Images demandées sans fichier écrit (illisibles par darktable…).
    pub failed: usize,
    /// Raisons connues des échecs (export LibRaw : image par image).
    pub errors: Vec<(PathBuf, String)>,
    /// Fichiers écrits sans recompression (voir [`Profile::passthrough`]).
    pub passthrough: usize,
}

/// Exporte `images` (voir [`sources`]) avec le profil de `req` dans son dossier (celui du
/// profil, ou un autre choisi pour cette fois ; voir [`Profile::folder`]), en un
/// lancement de darktable par dossier, sous les noms de son gabarit (un gabarit qui cite
/// d'autres champs que `{name}` : exporté sous le nom de l'image, puis renommé, sans rien
/// écraser). `progress(fait, total, fichier)` à chaque fichier écrit ; `cancel` arrête
/// darktable (les fichiers déjà écrits restent).
pub fn export(
    dt: &Darktable,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    let (profile, folder) = (req.profile, req.folder);
    let images = sources(images);
    if images.is_empty() {
        return Ok(Report::default());
    }
    let (args, mut conf) = profile
        .darktable_args(dt.high_quality, req.bounds)
        .map_err(|e| DevelopError::Failed(Engine::Darktable, e))?;
    conf.extend(dt.resource_conf());
    std::fs::create_dir_all(&dt.config_dir)
        .map_err(|e| DevelopError::Failed(Engine::Darktable, e.to_string()))?;
    // Les développements darktable (`IMG@dt-01.RAF`, sans fichier à eux) ne s'importent
    // pas : un lancement chacun, la photo avec le sidecar du développement. Ceux de
    // RapidRAW : la photo (l'export ne passe pas encore par RapidRAW).
    let mut clones = Vec::new();
    let mut originals: Vec<PathBuf> = Vec::new();
    for image in &images {
        match crate::developments::get(image) {
            Some(d) if d.engine == Engine::Darktable => clones.push(d),
            Some(d) => originals.push(d.photo),
            None => originals.push(image.clone()),
        }
    }
    originals.dedup();
    let total = images.len();
    let mut report = Report::default();
    let mut errors = Vec::new();
    let mut run = |cmd: Command, dir: &Path, report: &mut Report| -> Result<(), DevelopError> {
        let mut cmd = cmd;
        cmd.args(&args)
            .args(["--apply-custom-presets", "false"])
            .arg("--core")
            .arg("--configdir")
            .arg(&dt.config_dir)
            .args(["--library", ":memory:"])
            // Jamais de sidecar écrit, quelle que soit la configuration de darktable.
            .args(["--conf", "write_sidecar_files=never"]);
        for c in &conf {
            cmd.args(["--conf", c]);
        }
        let line = crate::develop::command_line(&cmd);
        let (status, mut message) = run_darktable(cmd, dir, total, cancel, report, &mut progress)?;
        if !status.success() {
            // Tout le détail au journal (issue n° 398) ; le bilan n'en garde qu'une ligne.
            crate::log::error(
                "export",
                &format!("darktable export failed ({status})"),
                &format!(
                    "command: {line}\noutput:\n{}",
                    if message.trim().is_empty() {
                        "(empty)"
                    } else {
                        message.trim_end()
                    }
                ),
            );
            // Arrêté par le système (mémoire) : le dire, pas la dernière ligne de darktable
            // (un avertissement sans rapport, 10/12/2026).
            if crate::develop::killed_by_system(status) {
                message = crate::develop::killed_message();
            }
            errors.push(message);
        }
        Ok(())
    };
    // Un lancement par dossier réel (#480 : le gabarit est résolu pour chaque image ;
    // d'habitude un seul dossier) ; une image sans dossier (champ sans valeur) échoue seule.
    let mut by_dir: Vec<(PathBuf, Vec<&PathBuf>)> = Vec::new();
    for image in &originals {
        match folder_of(folder, image) {
            Ok(dir) => match by_dir.iter_mut().find(|(d, _)| *d == dir) {
                Some((_, group)) => group.push(image),
                None => by_dir.push((dir, vec![image])),
            },
            Err(e) => report.errors.push(failed_image(image, &e)),
        }
    }
    for (dir, group) in by_dir {
        // Flatpak : les dossiers des images et celui de la sortie (05/12/2026).
        let read: Vec<&Path> = group.iter().map(|i| i.parent().unwrap_or(i)).collect();
        let mut cmd = dt.cli.command_with_access(&read, &[&dir, &dt.config_dir]);
        for image in &group {
            cmd.arg("--import").arg(image);
        }
        // darktable ajoute `_01`… plutôt que d'écraser.
        let pattern = output_pattern(&dir, req.name);
        cmd.arg(
            pattern
                .clone()
                .unwrap_or_else(|| output_pattern(&dir, NAME).expect("{name}")),
        );
        let first = report.written.len();
        {
            // Un seul darktable-cli à la fois (même configuration que les rendus).
            let _turn = crate::develop::develop_turn(&AtomicBool::new(false));
            run(cmd, &dir, &mut report)?;
        }
        if pattern.is_none() {
            rename_written(&mut report, first, &group, req);
        }
    }
    for clone in clones {
        // `{name}` : nommé comme darktable nomme ses clones, `IMG_01` ([`export_name`]).
        let path = clone.path();
        let named = folder_of(folder, &clone.photo)
            .and_then(|dir| Ok(dir.join(name_of(req.name, &path, req.number(&path))?)));
        let out = match named {
            Ok(out) => out,
            Err(e) => {
                report.errors.push(failed_image(&path, &e));
                continue;
            }
        };
        let dir = out.parent().map(Path::to_path_buf).unwrap_or_default();
        let read = [
            clone.photo.parent().unwrap_or(&clone.photo),
            clone.sidecar.parent().unwrap_or(&clone.sidecar),
        ];
        let mut cmd = dt.cli.command_with_access(&read, &[&dir, &dt.config_dir]);
        cmd.arg(&clone.photo).arg(&clone.sidecar).arg(out);
        let _turn = crate::develop::develop_turn(&AtomicBool::new(false));
        run(cmd, &dir, &mut report)?;
    }
    if report.written.is_empty() && !errors.is_empty() {
        let last = errors
            .iter()
            .rev()
            .find_map(|m| crate::develop::error_line(m));
        return Err(DevelopError::Failed(
            Engine::Darktable,
            last.unwrap_or("darktable-cli").to_string(),
        ));
    }
    report.failed = total.saturating_sub(report.written.len());
    Ok(report)
}

/// Renomme les fichiers que darktable vient d'écrire (`report.written` depuis `first`,
/// sous le nom de l'image) d'après le gabarit de `req` (#485) : l'image de chacun
/// retrouvée dans `group` par son nom (darktable ajoute `_01` à un nom pris), jamais
/// d'écrasement. Un renommage impossible laisse le fichier sous son nom, et le dit au
/// journal.
fn rename_written(report: &mut Report, first: usize, group: &[&PathBuf], req: &Request<'_>) {
    let mut used = vec![false; group.len()];
    for written in &mut report.written[first..] {
        let stem = written
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let base = stem.rsplit_once('_').map_or(stem.as_str(), |(b, _)| b);
        let Some(i) = (0..group.len()).find(|&i| {
            let name = export_name(group[i]);
            !used[i] && (name == stem || name == base)
        }) else {
            continue;
        };
        used[i] = true;
        let image = group[i];
        let Ok(name) = name_of(req.name, image, req.number(image)) else {
            continue;
        };
        let (Some(dir), Some(ext)) = (written.parent(), written.extension()) else {
            continue;
        };
        let target = unique_path(dir, &name, &ext.to_string_lossy());
        match std::fs::rename(&*written, &target) {
            Ok(()) => *written = target,
            Err(e) => {
                crate::log::error(
                    "export",
                    &format!("rename after export failed: {e}"),
                    &format!("from: {}\nto: {}", written.display(), target.display()),
                );
            }
        }
    }
}

/// Une image qui n'a pas pu être exportée : au journal (issue n° 398), et la ligne du
/// rapport d'export.
fn failed_image(image: &Path, error: &dyn std::fmt::Display) -> (PathBuf, String) {
    let error = error.to_string();
    crate::log::error(
        "export",
        &format!("export failed: {error}"),
        &format!("image: {}", image.display()),
    );
    (image.to_path_buf(), error)
}

/// Lance darktable (`cmd`, sorties lues au fil de l'eau) jusqu'au bout : chaque fichier
/// écrit va dans `report` et `progress` (sur `total`). Rend son statut et ses messages
/// d'erreur ; `cancel` l'arrête.
///
/// darktable écrit ses lignes « exported to » dans un tampon quand sa sortie est un
/// tuyau : elles n'arrivent qu'à sa fin (retour du 20/11/2026 : 0 / 14 tout le long d'un
/// export de quatre minutes). La progression suit donc aussi les fichiers qui apparaissent
/// dans `dir`, le dossier de sortie ([`new_files`]) ; `report` ne prend que les chemins
/// donnés par darktable.
fn run_darktable(
    mut cmd: Command,
    dir: &Path,
    total: usize,
    cancel: &AtomicBool,
    report: &mut Report,
    progress: &mut impl FnMut(usize, usize, &Path),
) -> Result<(std::process::ExitStatus, String), DevelopError> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Fichiers déjà là avant le lancement : pas les nôtres.
    let before = list_files(dir);
    let mut child = crate::process::spawn(&mut cmd)
        .map_err(|e| DevelopError::Failed(Engine::Darktable, e.to_string()))?;
    // Sorties lues dans des fils à part : darktable ne se bloque jamais sur un tuyau plein.
    let (tx, rx) = std::sync::mpsc::channel();
    let stdout = child.stdout.take().expect("stdout");
    let lines = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(path) = exported_path(&line) {
                let _ = tx.send(path);
            }
        }
    });
    let mut stderr = child.stderr.take().expect("stderr");
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    // Un chemin donné par darktable ; la progression ne recule jamais (les fichiers vus
    // dans le dossier l'ont souvent déjà avancée).
    fn written(
        report: &mut Report,
        path: PathBuf,
        shown: &mut usize,
        total: usize,
        progress: &mut impl FnMut(usize, usize, &Path),
    ) {
        report.written.push(path);
        *shown = (*shown).max(report.written.len());
        progress(*shown, total, report.written.last().expect("ajouté"));
    }
    let base = report.written.len();
    let mut shown = base;
    let mut looked = std::time::Instant::now();
    let status = loop {
        for path in rx.try_iter() {
            written(report, path, &mut shown, total, progress);
        }
        if looked.elapsed() >= POLL_OUTPUT {
            looked = std::time::Instant::now();
            let appeared = new_files(&before, dir);
            if let Some(last) = appeared.last()
                && base + appeared.len() > shown
            {
                shown = (base + appeared.len()).min(total);
                progress(shown, total, last);
            }
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DevelopError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(DevelopError::Failed(Engine::Darktable, e.to_string())),
        }
    };
    let message = errors.join().unwrap_or_default();
    // Dernières lignes de la sortie, lues jusqu'au bout après la fin du programme (toutes,
    // quand darktable les gardait en tampon : 20 ms d'attente n'y suffisaient pas toujours).
    let _ = lines.join();
    for path in rx.try_iter() {
        written(report, path, &mut shown, total, progress);
    }
    Ok((status, message))
}

// --- Sans darktable : LibRaw, ou le JPEG boîtier -----------------------------------------

/// Image exportée sans darktable : on exporte ce qu'on regarde (idée de l'utilisateur,
/// 19/10/2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {
    /// Rendu de base par LibRaw (la touche `b`, « rendu RAW »).
    LibRaw,
    /// Le JPEG embarqué du RAW (« JPEG boîtier »), à sa taille.
    Embedded,
}

/// Le profil peut-il être exporté **sans darktable** ? Sinon, la raison : pas de fichier
/// `.icc` ni de Display P3 (LibRaw ne les produit pas), pas de TIFF 32 bits.
pub fn libraw_check(profile: &Profile, _local: Local) -> Result<(), String> {
    profile.check()?;
    if libraw_space(&profile.color).is_none() {
        return Err(crate::t!(
            "export-libraw-color",
            profile = profile.id.as_str(),
            color = profile.color.as_str()
        ));
    }
    if profile.bits > 16 {
        return Err(crate::t!(
            "export-libraw-bits",
            profile = profile.id.as_str()
        ));
    }
    Ok(())
}

/// Espace de sortie LibRaw et profil ICC (généré par `moxcms`) d'un espace de profil.
/// Mêmes espaces que darktable : ProPhoto, Rec709 et Rec2020 **linéaires** ; sRGB et Adobe
/// RGB avec leur courbe. `""` (celui du développement) : sRGB, l'espace des aperçus.
fn libraw_space(color: &str) -> Option<(crate::raw::OutputSpace, moxcms::ColorProfile)> {
    use crate::raw::OutputSpace;
    use moxcms::{ColorProfile, ToneReprCurve};
    let linear = |mut p: ColorProfile, name: &str| {
        // Courbe vide : identité (norme ICC, `curv` sans entrée).
        p.red_trc = Some(ToneReprCurve::Lut(Vec::new()));
        p.green_trc = Some(ToneReprCurve::Lut(Vec::new()));
        p.blue_trc = Some(ToneReprCurve::Lut(Vec::new()));
        // Sinon l'étiquette CICP (sRGB, Rec.2020) passe avant les courbes : une image
        // convertie vers cet espace gardait la courbe d'origine (13/11/2026).
        p.cicp = None;
        p.description = Some(moxcms::ProfileText::PlainString(name.into()));
        p
    };
    let flat = (1.0, 1.0);
    Some(match color.trim().to_lowercase().as_str() {
        "" | "srgb" => (
            OutputSpace {
                color: 1,
                gamma: (1.0 / 2.4, 12.92),
            },
            ColorProfile::new_srgb(),
        ),
        "adobergb" => (
            OutputSpace {
                color: 2,
                gamma: (1.0 / 2.199_218_8, 0.0),
            },
            ColorProfile::new_adobe_rgb(),
        ),
        "prophoto" => (
            OutputSpace {
                color: 4,
                gamma: flat,
            },
            linear(ColorProfile::new_pro_photo_rgb(), "Linear ProPhoto RGB"),
        ),
        "rec709" => (
            OutputSpace {
                color: 1,
                gamma: flat,
            },
            linear(ColorProfile::new_srgb(), "Linear Rec709 RGB"),
        ),
        "rec2020" => (
            OutputSpace {
                color: 8,
                gamma: flat,
            },
            linear(ColorProfile::new_bt2020(), "Linear Rec2020 RGB"),
        ),
        _ => return None,
    })
}

use crate::colour::Origin;

/// Le profil d'export `color` est-il déjà l'espace `origin` (rien à convertir) ? `""` :
/// oui (l'espace d'origine est gardé).
fn origin_is(origin: &Origin, color: &str) -> bool {
    match color.trim().to_lowercase().as_str() {
        "" => true,
        "srgb" => *origin == Origin::Srgb,
        "adobergb" => *origin == Origin::AdobeRgb,
        _ => false,
    }
}

/// Image déjà développée à exporter (JPEG boîtier d'un RAW, ou image plate) : ses pixels
/// (orientation appliquée), son espace d'origine, et les octets JPEG à copier tels quels
/// si c'en est un (orientation du RAW posée dans l'EXIF pour un JPEG boîtier).
struct Developed {
    pixels: crate::raw::Rgb16,
    origin: Origin,
    jpeg: Option<Vec<u8>>,
}

fn developed(image: &Path) -> Result<Developed, DevelopError> {
    let failed = |e: &dyn std::fmt::Display| DevelopError::Other(e.to_string());
    let to16 = |bmp: crate::bitmap::Bitmap| {
        let data = bmp.data.iter().map(|&v| u16::from(v) * 257).collect();
        crate::raw::Rgb16::from_raw(bmp.width, bmp.height, data)
            .ok_or_else(|| DevelopError::Other("image".into()))
    };
    if kind_of(image) == Some(MediaKind::Raw) {
        let mut raw = crate::raw::RawFile::open(image).map_err(|e| failed(&e))?;
        let rotation = raw.orientation();
        let crate::raw::Thumbnail::Jpeg(bytes) = raw.thumbnail().map_err(|e| failed(&e))? else {
            // Aperçu non compressé (rare) : pas d'espace connu, sRGB.
            let bmp = crate::preview::embedded_full(image).map_err(|e| failed(&e))?;
            return Ok(Developed {
                pixels: to16(bmp)?,
                origin: Origin::Srgb,
                jpeg: None,
            });
        };
        let exif_orientation = match rotation {
            crate::bitmap::Rotation::None => 1,
            crate::bitmap::Rotation::Cw90 => 6,
            crate::bitmap::Rotation::Cw180 => 3,
            crate::bitmap::Rotation::Cw270 => 8,
        };
        let bmp = crate::jpeg::decode(&bytes, 0).map_err(|e| failed(&e))?;
        return Ok(Developed {
            pixels: to16(bmp.rotate(rotation))?,
            origin: Origin::of_jpeg(&bytes),
            jpeg: crate::jpeg::set_orientation(&bytes, exif_orientation),
        });
    }
    let bytes = std::fs::read(image).map_err(|e| failed(&e))?;
    let origin = Origin::of_file(&bytes);
    let pixels = match crate::flat::decode_deep(image).map_err(|e| failed(&e))? {
        crate::flat::Deep::Bits16(img) => img,
        crate::flat::Deep::Bits8(bmp) => to16(bmp)?,
    };
    let jpeg = crate::jpeg::dimensions(&bytes).is_some().then_some(bytes);
    Ok(Developed {
        pixels,
        origin,
        jpeg,
    })
}

/// Version (recadrage, [`crate::versions`]) à exporter : son cadre et son nom (ajouté au
/// nom du fichier : `DSCF0001-Story.jpg`), et ses morceaux : un fichier par morceau,
/// numéroté (`DSCF0001-Pano_1.jpg`, `DSCF0001-Pano_2.jpg`).
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    /// Cadre, en proportions de l'image.
    pub crop: crate::versions::Rect,
    /// Nom de la version.
    pub name: String,
    /// Morceaux.
    pub tiles: crate::versions::Tiles,
}

impl Cut {
    /// Pour un nom de fichier : `-` puis le nom, sans les caractères interdits par les
    /// systèmes (`/ \ : * ? " < > |`).
    fn suffix(&self) -> String {
        format!("-{}", clean_name(&self.name))
    }
}

/// Ce qu'on exporte, hors images : profil, dossier, version (recadrage) et accentuation.
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    /// Profil d'export.
    pub profile: &'a Profile,
    /// Dossier (voir [`Profile::folder`]).
    pub folder: &'a str,
    /// Gabarit des noms de fichiers (voir [`Profile::file_name`]).
    pub name: &'a str,
    /// Ordre de l'export, pour le compteur `{n}` des noms (le rang dans cette liste ;
    /// absente : 1).
    pub order: &'a [PathBuf],
    /// Version à exporter (recadrage), sinon l'image entière.
    pub cut: Option<&'a Cut>,
    /// Paramètres de l'accentuation de sortie.
    pub sharpening: Sharpening,
    /// JPEG de paires dont le RAW est aussi exporté, et le suffixe ajouté à leur nom
    /// (`DSCF0001-camera.jpg` à côté de `DSCF0001.jpg`, rendu du RAW).
    pub paired: Option<(&'a HashSet<PathBuf>, &'a str)>,
    /// Rendu LibRaw (`[render]`) : le même qu'à l'écran, « on exporte ce qu'on regarde »
    /// (revue du 28/10/2026 : l'export prenait les valeurs par défaut).
    pub render: crate::raw::RenderOptions,
    /// Métadonnées de création posées sur les fichiers écrits (#277, le jeu de la clé
    /// `metadata` du profil ; jamais avec [`STRIP`]).
    pub iptc: Option<&'a crate::iptc::IptcSet>,
    /// Export intermédiaire d'un HEIC ([`run`]) : un TIFF 8 bits, sauf un JPEG d'origine
    /// gardé tel quel (sans recompression, ses métadonnées intactes), converti ensuite.
    heic_step: bool,
    /// Taille demandée à darktable (largeur, hauteur), à la place du côté long du profil
    /// ([`export_via_tiff`] sans haute qualité : la taille utile de la version).
    bounds: Option<(u32, u32)>,
}

impl<'a> Request<'a> {
    /// Image entière, accentuation par défaut.
    pub fn new(profile: &'a Profile, folder: &'a str) -> Request<'a> {
        Request {
            profile,
            folder,
            name: &profile.file_name,
            order: &[],
            cut: None,
            sharpening: Sharpening::default(),
            paired: None,
            render: crate::raw::RenderOptions::default(),
            iptc: None,
            heic_step: false,
            bounds: None,
        }
    }

    /// Métadonnées de création à poser sur les fichiers écrits.
    pub fn iptc(self, iptc: Option<&'a crate::iptc::IptcSet>) -> Request<'a> {
        Request { iptc, ..self }
    }

    /// Rendu LibRaw `render` (à pleine résolution, quoi qu'il en dise).
    pub fn render(self, render: crate::raw::RenderOptions) -> Request<'a> {
        Request {
            render: crate::raw::RenderOptions {
                half_size: false,
                ..render
            },
            ..self
        }
    }

    /// Noms d'après le gabarit `name` (un autre que celui du profil, pour cette fois).
    pub fn name(self, name: &'a str) -> Request<'a> {
        Request { name, ..self }
    }

    /// Ordre de l'export (compteur `{n}` des noms).
    pub fn order(self, order: &'a [PathBuf]) -> Request<'a> {
        Request { order, ..self }
    }

    /// Rang de `image` dans l'ordre de l'export, à partir de 1.
    fn number(&self, image: &Path) -> usize {
        self.order
            .iter()
            .position(|p| p == image)
            .map_or(1, |i| i + 1)
    }

    /// Exporter la version `cut`.
    pub fn cut(self, cut: Option<&'a Cut>) -> Request<'a> {
        Request { cut, ..self }
    }

    /// Paramètres de l'accentuation (`[export.sharpening]`).
    pub fn sharpening(self, sharpening: Sharpening) -> Request<'a> {
        Request { sharpening, ..self }
    }

    /// Ajouté au nom du fichier de `image` : version (`-Story`) et son morceau n° `tile`
    /// s'il y en a plusieurs (`-Pano_2`), puis JPEG de paire (`-camera`).
    fn extra(&self, image: &Path, tile: Option<usize>) -> String {
        let mut extra = self.cut.map(Cut::suffix).unwrap_or_default();
        if let Some(n) = tile {
            extra.push_str(&format!("_{n}"));
        }
        if let Some((paired, suffix)) = self.paired
            && paired.contains(image)
        {
            extra.push_str(suffix);
        }
        extra
    }
}

/// Ce que contient un export : des RAW (rendus), des images déjà développées (JPEG,
/// TIFF… : copiées, converties ou réduites), ou les deux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Seulement des RAW.
    Raw,
    /// Seulement des images déjà développées (JPEG boîtier compris).
    Flat,
    /// Les deux.
    Mixed,
}

impl Kind {
    /// Le profil s'applique-t-il à cet export ? Pour un mélange : seulement les profils
    /// valables pour les deux (le plus petit dénominateur, retour du 19/10/2026).
    pub fn allows(self, profile: &Profile) -> bool {
        match self {
            Kind::Raw => profile.applies_to.allows(false),
            Kind::Flat => profile.applies_to.allows(true),
            Kind::Mixed => profile.applies_to == AppliesTo::All,
        }
    }
}

/// Images d'un export, rangées : RAW, images déjà développées, et parmi elles les JPEG de
/// paires dont le RAW est aussi exporté.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    /// RAW (rendus par darktable, LibRaw, ou leur JPEG boîtier), et développements, ceux
    /// des images plates compris (rendus par leur logiciel).
    pub raws: Vec<PathBuf>,
    /// Images déjà développées.
    pub flats: Vec<PathBuf>,
    /// JPEG de paires (leur RAW est dans `raws`) : exportés aussi, nom suffixé.
    pub paired: HashSet<PathBuf>,
}

impl Batch {
    /// Range `images` (sans doublon). Retour du 19/10/2026 : le JPEG d'une paire est
    /// exporté **en plus** de son RAW (l'un développé par l'appareil, l'autre par darktable
    /// ou LibRaw), sous un autre nom ; sauf `embedded` (on exporte le JPEG boîtier des
    /// RAW : ce serait deux fois la même image de l'appareil), où il est laissé de côté.
    pub fn new(images: &[PathBuf], embedded: bool) -> Batch {
        let images = if embedded {
            sources(images)
        } else {
            let mut seen = HashSet::new();
            images.iter().filter(|p| seen.insert(*p)).cloned().collect()
        };
        // Le développement d'une image plate (`IMG@dt.JPG` : un JPEG développé dans
        // darktable) est un rendu, comme celui d'un RAW : il va à son logiciel
        // ([`Renderers::split`]). Rangé d'après son extension, il partait comme sa photo,
        // sans son développement (retour du 29/12/2026).
        let (raws, flats): (Vec<PathBuf>, Vec<PathBuf>) = images.into_iter().partition(|p| {
            kind_of(p) == Some(MediaKind::Raw) || crate::developments::get(p).is_some()
        });
        let raw_stems: HashSet<PathBuf> = raws.iter().map(|p| p.with_extension("")).collect();
        let paired = flats
            .iter()
            .filter(|p| raw_stems.contains(&p.with_extension("")))
            .cloned()
            .collect();
        Batch {
            raws,
            flats,
            paired,
        }
    }

    /// Ce que contient l'export ; `embedded` : les RAW sont exportés par leur JPEG
    /// boîtier, une image déjà développée.
    pub fn kind(&self, embedded: bool) -> Kind {
        let raws = !self.raws.is_empty() && !embedded;
        let flats = !self.flats.is_empty() || (embedded && !self.raws.is_empty());
        match (raws, flats) {
            (true, true) => Kind::Mixed,
            (true, false) => Kind::Raw,
            _ => Kind::Flat,
        }
    }

    /// Nombre d'images exportées.
    pub fn len(&self) -> usize {
        self.raws.len() + self.flats.len()
    }

    /// Vrai si rien n'est à exporter.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Comment les RAW d'un export sont rendus.
#[derive(Clone, Copy, Debug)]
pub enum Renderer<'a> {
    /// Par darktable.
    Darktable(&'a Darktable),
    /// Par RapidRAW (voir [`export_rapidraw`]).
    RapidRaw(&'a RapidRaw),
    /// Par RawTherapee ou ART (voir [`export_profile_tool`]).
    Profile(&'a ProfileTool),
    /// Par Greycard, pour ses développements (voir [`export_greycard`]).
    Greycard(&'a crate::develop::Greycard),
    /// Sans logiciel de développement : LibRaw ou JPEG boîtier.
    Local(Local),
}

/// Les logiciels d'un export (31/10/2026, modèle des développements) : **chaque
/// développement est rendu par son logiciel** s'il est là (on exporte ce qu'on regarde :
/// une copie RapidRAW est l'image de RapidRAW, un clone darktable celle de darktable), les
/// photos par `photos`. Un développement dont le logiciel manque est exporté comme sa
/// photo, par `photos`.
#[derive(Clone, Copy, Debug)]
pub struct Renderers<'a> {
    /// Les photos sans développement, et les développements sans leur logiciel.
    pub photos: Renderer<'a>,
    /// darktable, pour ses développements.
    pub darktable: Option<&'a Darktable>,
    /// RapidRAW, pour ses développements.
    pub rapidraw: Option<&'a RapidRaw>,
    /// RawTherapee et ART, pour leurs développements (07/11/2026 : ils partaient comme
    /// leur photo, sans leur développement).
    pub profile_tools: [Option<&'a ProfileTool>; 2],
    /// Greycard, pour ses développements (05/12/2026).
    pub greycard: Option<&'a crate::develop::Greycard>,
}

impl<'a> Renderers<'a> {
    /// `photos` seul ; s'il est darktable ou RapidRAW, ses développements sont à lui.
    pub fn new(photos: Renderer<'a>) -> Renderers<'a> {
        Renderers {
            photos,
            darktable: match photos {
                Renderer::Darktable(dt) => Some(dt),
                _ => None,
            },
            rapidraw: match photos {
                Renderer::RapidRaw(rr) => Some(rr),
                _ => None,
            },
            profile_tools: match photos {
                Renderer::Profile(t) if t.engine == Engine::RawTherapee => [Some(t), None],
                Renderer::Profile(t) => [None, Some(t)],
                _ => [None, None],
            },
            greycard: None,
        }
    }

    /// Avec Greycard pour ses développements.
    pub fn greycard(self, greycard: Option<&'a crate::develop::Greycard>) -> Renderers<'a> {
        Renderers {
            greycard: greycard.or(self.greycard),
            ..self
        }
    }

    /// Avec RawTherapee ou ART (`tool`) pour ses développements.
    pub fn profile_tool(self, tool: Option<&'a ProfileTool>) -> Renderers<'a> {
        let mut tools = self.profile_tools;
        if let Some(t) = tool {
            let slot = usize::from(t.engine != Engine::RawTherapee);
            tools[slot] = tools[slot].or(Some(t));
        }
        Renderers {
            profile_tools: tools,
            ..self
        }
    }

    /// RawTherapee ou ART (`engine`), s'il est là.
    fn tool(&self, engine: Engine) -> Option<&'a ProfileTool> {
        self.profile_tools
            .into_iter()
            .flatten()
            .find(|t| t.engine == engine)
    }

    /// Avec darktable pour ses développements.
    pub fn darktable(self, darktable: Option<&'a Darktable>) -> Renderers<'a> {
        Renderers {
            darktable: darktable.or(self.darktable),
            ..self
        }
    }

    /// Avec RapidRAW pour ses développements.
    pub fn rapidraw(self, rapidraw: Option<&'a RapidRaw>) -> Renderers<'a> {
        Renderers {
            rapidraw: rapidraw.or(self.rapidraw),
            ..self
        }
    }

    /// Range `raws` par logiciel : les développements RapidRAW (si RapidRAW est là), les
    /// développements darktable (si darktable est là, et n'est pas déjà `photos` : il les
    /// prend dans le même lancement), le reste pour `photos`. Ordre de `raws` conservé.
    pub fn split(&self, raws: &[PathBuf]) -> Split {
        let mut split = Split::default();
        for raw in raws {
            let engine = crate::developments::get(raw).map(|d| d.engine);
            let photos_engine = match self.photos {
                Renderer::Profile(t) => Some(t.engine),
                _ => None,
            };
            match engine {
                // RawTherapee, ART : chacun ses développements (sauf s'il rend déjà les
                // photos : ils vont avec elles).
                Some(e @ (Engine::RawTherapee | Engine::Art))
                    if self.tool(e).is_some() && photos_engine != Some(e) =>
                {
                    split.profiles.push((e, raw.clone()));
                }
                Some(Engine::RapidRaw) if self.rapidraw.is_some() => {
                    split.rapidraw.push(raw.clone())
                }
                Some(Engine::Greycard) if self.greycard.is_some() => {
                    split.greycard.push(raw.clone())
                }
                Some(Engine::Darktable)
                    if self.darktable.is_some()
                        && !matches!(self.photos, Renderer::Darktable(_)) =>
                {
                    split.darktable.push(raw.clone());
                }
                _ => split.photos.push(raw.clone()),
            }
        }
        split
    }
}

/// Les RAW d'un export rangés par logiciel ([`Renderers::split`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Split {
    /// Développements RapidRAW, rendus par RapidRAW.
    pub rapidraw: Vec<PathBuf>,
    /// Développements darktable, rendus par darktable.
    pub darktable: Vec<PathBuf>,
    /// Le reste, rendu par [`Renderers::photos`].
    pub photos: Vec<PathBuf>,
    /// Développements RawTherapee et ART, chacun rendu par son logiciel.
    pub profiles: Vec<(Engine, PathBuf)>,
    /// Développements Greycard, rendus par Greycard.
    pub greycard: Vec<PathBuf>,
}

/// Exporte `batch` comme [`export_batch`] ; un profil HEIC exporte d'abord en **TIFF 8
/// bits** (sans perte : pas de JPEG recompressé en HEIC, retour du 10/12/2026 ; le HEIC
/// en sort aussi plus léger), avec tout le reste du profil (rendu, version,
/// accentuation, métadonnées) ; un JPEG d'origine que le profil copierait sans
/// recompression est gardé tel quel (une seule compression avec perte, ses métadonnées
/// intactes). Puis chaque fichier écrit est converti en HEIC par macOS ([`to_heic`]), qui
/// garde ses métadonnées, et l'intermédiaire est retiré. Ainsi chaque logiciel de
/// développement donne du HEIC sans rien savoir de ce format.
pub fn run(
    batch: &Batch,
    renderers: Renderers<'_>,
    req: &Request<'_>,
    pair_suffix: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    if req.profile.format != Format::Heic {
        return export_batch(batch, renderers, req, pair_suffix, cancel, progress);
    }
    req.profile.check().map_err(DevelopError::Other)?;
    // Un format que cette machine n'écrit pas (HEIC hors macOS) : refusé ici, à l'export,
    // jamais à la lecture des réglages (retour de la CI du 10/12/2026 : le préréglage
    // fourni « Partage », en HEIC, rendait toute configuration invalide sous Linux et
    // Windows).
    if !req.profile.format.available() {
        return Err(DevelopError::Other(crate::t!(
            "export-format-unavailable",
            profile = req.profile.id.as_str(),
            format = req.profile.format.key()
        )));
    }
    let tiff = Profile {
        format: Format::Tiff,
        bits: 8,
        ..req.profile.clone()
    };
    let inner = Request {
        profile: &tiff,
        heic_step: true,
        ..*req
    };
    // La progression nomme le fichier qui restera (le HEIC), pas l'intermédiaire.
    let step = |done: usize, total: usize, path: &Path| {
        progress(done, total, &path.with_extension(Format::Heic.extension()))
    };
    let mut report = export_batch(batch, renderers, &inner, pair_suffix, cancel, step)?;
    let mut written = Vec::with_capacity(report.written.len());
    for file in std::mem::take(&mut report.written) {
        if cancel.load(Ordering::Relaxed) {
            return Err(DevelopError::Cancelled);
        }
        match to_heic(&file, req.profile.quality) {
            Ok(heic) => written.push(heic),
            Err(e) => {
                report.errors.push((file.clone(), e));
                report.failed += 1;
            }
        }
    }
    report.written = written;
    // Tous réencodés en HEIC : aucun n'est resté tel quel.
    report.passthrough = 0;
    Ok(report)
}

/// Convertit l'image `source` (TIFF, JPEG…) en HEIC à côté (même nom, `.heic`, sans
/// écraser), à la qualité `quality` (1 à 100), par `sips` (macOS) ; `source` est retirée
/// une fois le HEIC écrit. Le chemin du HEIC.
pub fn to_heic(source: &Path, quality: u8) -> Result<PathBuf, String> {
    let dir = source.parent().unwrap_or(Path::new("."));
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let out = unique_path(dir, &stem, Format::Heic.extension());
    let output = heic_command(source, &out, quality)
        .stdout(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() || !out.is_file() {
        let _ = std::fs::remove_file(&out);
        let why = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(crate::t!("export-heic-failed", reason = why));
    }
    std::fs::remove_file(source).map_err(|e| e.to_string())?;
    Ok(out)
}

/// La commande `sips` qui écrit `out` en HEIC depuis `input`.
fn heic_command(input: &Path, out: &Path, quality: u8) -> Command {
    let mut command = Command::new(SIPS);
    command
        .args(["-s", "format", "heic", "-s", "formatOptions"])
        .arg(quality.clamp(1, 100).to_string())
        .arg(input)
        .arg("--out")
        .arg(out);
    command
}

/// Exporte `batch` : les RAW par `renderers` (chaque développement par son logiciel ;
/// darktable passe par un TIFF temporaire s'il faut recadrer ou accentuer), puis les
/// images déjà développées (copiées, converties ou réduites ; JPEG de paire suffixé de
/// `pair_suffix`). Une progression, un bilan.
fn export_batch(
    batch: &Batch,
    renderers: Renderers<'_>,
    req: &Request<'_>,
    pair_suffix: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    let total = batch.len();
    let mut report = Report::default();
    let split = renderers.split(&batch.raws);
    let mut parts: Vec<(Renderer<'_>, &[PathBuf])> = Vec::new();
    if let Some(rr) = renderers.rapidraw
        && !split.rapidraw.is_empty()
    {
        parts.push((Renderer::RapidRaw(rr), &split.rapidraw));
    }
    if let Some(dt) = renderers.darktable
        && !split.darktable.is_empty()
    {
        parts.push((Renderer::Darktable(dt), &split.darktable));
    }
    if let Some(gc) = renderers.greycard
        && !split.greycard.is_empty()
    {
        parts.push((Renderer::Greycard(gc), &split.greycard));
    }
    let by_tool: Vec<(&ProfileTool, Vec<PathBuf>)> = [Engine::RawTherapee, Engine::Art]
        .into_iter()
        .filter_map(|e| {
            let images: Vec<PathBuf> = split
                .profiles
                .iter()
                .filter(|(pe, _)| *pe == e)
                .map(|(_, p)| p.clone())
                .collect();
            (!images.is_empty()).then(|| renderers.tool(e).map(|t| (t, images)))?
        })
        .collect();
    for (tool, images) in &by_tool {
        parts.push((Renderer::Profile(tool), images));
    }
    if !split.photos.is_empty() {
        parts.push((renderers.photos, &split.photos));
    }
    // Images faites (une version en morceaux écrit plusieurs fichiers par image).
    let mut offset = 0;
    for (renderer, images) in parts {
        let step = |done: usize, _: usize, path: &Path| progress(offset + done, total, path);
        let part = render_raws(renderer, images, req, cancel, step)?;
        report.merge(part);
        offset += images.len();
    }
    if !batch.flats.is_empty() {
        let flats = Request {
            paired: Some((&batch.paired, pair_suffix)),
            ..*req
        };
        let step = |done: usize, _: usize, path: &Path| progress(offset + done, total, path);
        let part = export_libraw(&batch.flats, &flats, Local::LibRaw, cancel, step)?;
        report.merge(part);
    }
    // Toutes les métadonnées retirées (25/11/2026), ou celles de création ajoutées
    // (#277) : dans chaque fichier écrit, sans recompression.
    if req.profile.metadata == STRIP {
        for file in &report.written {
            if let Err(e) = crate::strip::strip(file) {
                report.errors.push((file.clone(), e));
            }
        }
    } else if let Some(set) = req.iptc.filter(|s| !s.is_empty()) {
        for file in &report.written {
            if let Err(e) = crate::iptc::stamp(file, set, crate::xmp::Convention::default(), false)
            {
                report.errors.push((file.clone(), e));
            }
        }
    }
    Ok(report)
}

/// Les RAW `images` par `renderer`.
fn render_raws(
    renderer: Renderer<'_>,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    match renderer {
        Renderer::Darktable(dt) if req.cut.is_some() || req.profile.sharpen != Sharpen::None => {
            export_via_tiff(dt, images, req, cancel, progress)
        }
        Renderer::Darktable(dt) => export(dt, images, req, cancel, progress),
        Renderer::RapidRaw(rr) => export_rapidraw(rr, images, req, cancel, progress),
        Renderer::Profile(tool) => export_profile_tool(tool, images, req, cancel, progress),
        Renderer::Greycard(gc) => export_greycard(gc, images, req, cancel, progress),
        Renderer::Local(local) => export_libraw(images, req, local, cancel, progress),
    }
}

/// Exporte `images` **par RapidRAW** (`rapidraw export`, un lancement par image : la
/// commande ne prend qu'une image et ses réglages). RapidRAW rend un **TIFF 16 bits**
/// temporaire à pleine taille, toujours en **sRGB** (le seul espace qu'il produit) ;
/// l'image est ensuite convertie dans l'espace du profil (`moxcms`, mêmes espaces qu'avec
/// LibRaw : [`libraw_check`]), recadrée, réduite, accentuée et écrite comme les autres
/// ([`finish`]). Un espace plus large que sRGB n'y gagne rien : le rendu est sRGB.
///
/// Le développement principal (`IMG.RAF.rrdata`) est appliqué par RapidRAW lui-même ; une
/// copie virtuelle passe ses réglages par `--adjustments` ; une photo sans développement
/// reçoit ses réglages par défaut. Nommé comme RapidRAW nomme ses propres exports
/// ([`export_name`]). Une image en échec n'arrête pas les autres ([`Report::errors`]).
pub fn export_rapidraw(
    rr: &RapidRaw,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    libraw_check(req.profile, Local::LibRaw).map_err(DevelopError::Other)?;
    let images = sources(images);
    let total = images.len();
    let mut report = Report::default();
    let tmp = rr.work_dir.join(format!("export-{}", std::process::id()));
    std::fs::create_dir_all(&tmp)
        .map_err(|e| DevelopError::Failed(Engine::RapidRaw, e.to_string()))?;
    let result = (|| {
        for (i, image) in images.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(DevelopError::Cancelled);
            }
            match rapidraw_one(rr, &tmp, i, image, req, cancel) {
                Ok(outs) => {
                    report.written.extend(outs);
                    if let Some(last) = report.written.last() {
                        progress(i + 1, total, last);
                    }
                }
                Err(DevelopError::Cancelled) => return Err(DevelopError::Cancelled),
                Err(e) => report.errors.push(failed_image(image, &e)),
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result?;
    report.failed = report.errors.len();
    Ok(report)
}

/// Exporte `images` **par Greycard** (05/12/2026, #624), un lancement par image : la
/// photo et son `.gcd` sur une copie de travail ([`crate::develop::Greycard`]), rendues en
/// **TIFF 16 bits** pleine taille dans l'espace de ses réglages d'export par défaut (sRGB,
/// profil ICC lu), puis converties dans l'espace du préréglage, recadrées, réduites,
/// accentuées et écrites comme les autres ([`finish`]). Comme pour RapidRAW, un espace plus
/// large que sRGB n'y gagne rien : la ligne de commande de Greycard n'en choisit pas
/// d'autre sans préréglage d'export à lui. Une image en échec n'arrête pas les autres.
pub fn export_greycard(
    gc: &crate::develop::Greycard,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    libraw_check(req.profile, Local::LibRaw).map_err(DevelopError::Other)?;
    let images = sources(images);
    let total = images.len();
    let mut report = Report::default();
    for (i, image) in images.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(DevelopError::Cancelled);
        }
        let one = || {
            let sidecar = crate::developments::get(image)
                .filter(|d| d.engine == Engine::Greycard)
                .map(|d| d.sidecar)
                .ok_or_else(|| {
                    DevelopError::Failed(Engine::Greycard, crate::t!("export-no-profile"))
                })?;
            let developed = gc.render_tiff(image, &sidecar, cancel, developed)?;
            let (pixels, icc) = in_profile_space(developed, req.profile)?;
            finish(image, pixels, icc.as_deref(), req)
        };
        match one() {
            Ok(outs) => {
                report.written.extend(outs);
                if let Some(last) = report.written.last() {
                    progress(i + 1, total, last);
                }
            }
            Err(DevelopError::Cancelled) => return Err(DevelopError::Cancelled),
            Err(e) => report.errors.push(failed_image(image, &e)),
        }
    }
    report.failed = report.errors.len();
    Ok(report)
}

/// Exporte `images` **par RawTherapee ou ART** (`tool`), en pleine résolution : chaque
/// image est rendue avec son profil (`.pp3` / `.arp` : celui du développement, ou celui de
/// la photo) en **TIFF 16 bits** temporaire, dans l'espace couleur du profil (son ICC est
/// lu), puis convertie dans l'espace du préréglage, recadrée, réduite, accentuée et écrite
/// comme les autres ([`finish`]). Avant le 07/11/2026, un développement RawTherapee ou
/// ART était exporté comme sa photo (rendu LibRaw), sans son développement. Une image en
/// échec n'arrête pas les autres ([`Report::errors`]).
pub fn export_profile_tool(
    tool: &ProfileTool,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    libraw_check(req.profile, Local::LibRaw).map_err(DevelopError::Other)?;
    let images = sources(images);
    let total = images.len();
    let mut report = Report::default();
    let tmp = tool
        .work_dir
        .join(format!("export-tiff-{}", std::process::id()));
    let result = (|| {
        for (i, image) in images.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(DevelopError::Cancelled);
            }
            match profile_tool_one(tool, &tmp.join(i.to_string()), image, req, cancel) {
                Ok(outs) => {
                    report.written.extend(outs);
                    if let Some(last) = report.written.last() {
                        progress(i + 1, total, last);
                    }
                }
                Err(DevelopError::Cancelled) => return Err(DevelopError::Cancelled),
                Err(e) => report.errors.push(failed_image(image, &e)),
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result?;
    report.failed = report.errors.len();
    Ok(report)
}

/// Un rendu RawTherapee / ART de `image` (TIFF 16 bits dans `dir`), fini comme les autres
/// exports ; voir [`export_profile_tool`].
fn profile_tool_one(
    tool: &ProfileTool,
    dir: &Path,
    image: &Path,
    req: &Request<'_>,
    cancel: &AtomicBool,
) -> Result<Vec<PathBuf>, DevelopError> {
    let sidecar = tool
        .engine
        .sidecar(image)
        .ok_or_else(|| DevelopError::Failed(tool.engine, crate::t!("export-no-profile")))?;
    let tiff = tool.render_tiff(image, &sidecar, dir, cancel)?;
    let developed = developed(&tiff)?;
    let (pixels, icc) = in_profile_space(developed, req.profile)?;
    finish(image, pixels, icc.as_deref(), req)
}

/// Un rendu RapidRAW de `image` (TIFF 16 bits sRGB dans `tmp`), fini comme les autres
/// exports ; voir [`export_rapidraw`].
fn rapidraw_one(
    rr: &RapidRaw,
    tmp: &Path,
    i: usize,
    image: &Path,
    req: &Request<'_>,
    cancel: &AtomicBool,
) -> Result<Vec<PathBuf>, DevelopError> {
    let failed = |e: &dyn std::fmt::Display| DevelopError::Failed(Engine::RapidRaw, e.to_string());
    // Un seul rendu de développement à la fois, rendus et exports confondus.
    let Some(_turn) = crate::develop::develop_turn(cancel) else {
        return Err(DevelopError::Cancelled);
    };
    let development = crate::developments::get(image);
    let photo = development.as_ref().map_or(image, |d| d.photo.as_path());
    // Une copie virtuelle : RapidRAW n'exporte que la photo, ses réglages à elle lui sont
    // passés (`--adjustments`, comme pour ses rendus : `develop::RapidRaw`).
    let adjustments = match &development {
        Some(d) if d.engine == Engine::RapidRaw && d.copy != crate::developments::Copy::Main => {
            let text = std::fs::read_to_string(&d.sidecar).map_err(|e| failed(&e))?;
            let json = crate::rrdata::adjustments(&text).map_err(|e| failed(&e))?;
            let file = tmp.join(format!("adjustments-{i}.json"));
            std::fs::write(&file, json.to_string()).map_err(|e| failed(&e))?;
            Some(file)
        }
        _ => None,
    };
    let tiff = tmp.join(format!("render-{i}.tif"));
    let log = tmp.join(format!("render-{i}.log"));
    // Messages dans un fichier plutôt qu'un tube : un programme bavard ne bloque pas.
    let messages = std::fs::File::create(&log).map_err(|e| failed(&e))?;
    let mut command = rr
        .cli
        .command_with_access(&[photo.parent().unwrap_or(photo)], &[tmp]);
    command.arg("export").arg(photo);
    if let Some(file) = &adjustments {
        command.arg("--adjustments").arg(file);
    }
    command
        .arg("--output")
        .arg(&tiff)
        .args(["--format", "tiff", "--tiff-bit-depth", "16"])
        .stdin(Stdio::null())
        .stdout(messages.try_clone().map_err(|e| failed(&e))?)
        .stderr(messages);
    let child = crate::process::spawn(&mut command).map_err(|e| {
        crate::develop::tool_failed(
            Engine::RapidRaw,
            Some(image),
            &command,
            None,
            &e.to_string(),
            "rapidraw export",
        )
    })?;
    let status = crate::develop::wait(child, Engine::RapidRaw, cancel)?;
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    if !status.success() || !tiff.is_file() {
        if text.contains("already running") {
            return Err(failed(&crate::t!("develop-rapidraw-open")));
        }
        return Err(crate::develop::tool_failed(
            Engine::RapidRaw,
            Some(image),
            &command,
            Some(status),
            &text,
            "rapidraw export",
        ));
    }
    let pixels = match crate::flat::decode_deep(&tiff).map_err(|e| failed(&e))? {
        crate::flat::Deep::Bits16(img) => img,
        crate::flat::Deep::Bits8(bmp) => {
            let data = bmp.data.iter().map(|&v| u16::from(v) * 257).collect();
            crate::raw::Rgb16::from_raw(bmp.width, bmp.height, data)
                .ok_or_else(|| failed(&"image"))?
        }
    };
    // Interface de RapidRAW ouverte : une image toute noire, sans erreur (voir
    // `develop.md`) ; le bruit du capteur suffit à dépasser 0 sur une vraie photo.
    if pixels.as_raw().iter().all(|&v| v == 0) {
        return Err(failed(&crate::t!("develop-rapidraw-open")));
    }
    let developed = Developed {
        pixels,
        origin: Origin::Srgb,
        jpeg: None,
    };
    let (pixels, icc) = in_profile_space(developed, req.profile)?;
    finish(image, pixels, icc.as_deref(), req)
}

impl Report {
    fn merge(&mut self, other: Report) {
        self.written.extend(other.written);
        self.failed += other.failed;
        self.errors.extend(other.errors);
        self.passthrough += other.passthrough;
    }
}

/// Exporte `images` **sans darktable** : RAW développés par LibRaw (le rendu « plat » de
/// `tri` : balance des blancs du boîtier, sans luminosité automatique) ou leur JPEG
/// boîtier (`local`), images plates réencodées. Une image déjà développée (JPEG boîtier,
/// image plate) garde son espace d'origine (`""`), ou y est **convertie** (`moxcms`) ;
/// un JPEG est copié tel quel si possible ([`Profile::passthrough`]). Même dossier, mêmes
/// noms et même progression que [`export`] ; une image en échec n'arrête pas les autres
/// (raison dans [`Report::errors`]).
pub fn export_libraw(
    images: &[PathBuf],
    req: &Request<'_>,
    local: Local,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    let profile = req.profile;
    libraw_check(profile, local).map_err(DevelopError::Other)?;
    let images = sources(images);
    let total = images.len();
    let mut report = Report::default();
    for (i, image) in images.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(DevelopError::Cancelled);
        }
        match export_one(image, req, local, cancel) {
            Ok((outs, copied)) => {
                report.passthrough += usize::from(copied);
                report.written.extend(outs);
                if let Some(last) = report.written.last() {
                    progress(i + 1, total, last);
                }
            }
            Err(DevelopError::Cancelled) => return Err(DevelopError::Cancelled),
            Err(e) => report.errors.push(failed_image(image, &e)),
        }
    }
    report.failed = report.errors.len();
    Ok(report)
}

/// Exporte une image ; `true` : copiée sans recompression.
fn export_one(
    image: &Path,
    req: &Request<'_>,
    local: Local,
    cancel: &AtomicBool,
) -> Result<(Vec<PathBuf>, bool), DevelopError> {
    let (profile, cut) = (req.profile, req.cut);
    let failed = |e: &dyn std::fmt::Display| DevelopError::Other(e.to_string());
    // Un développement (`IMG@rr.RAF`) se lit dans sa photo ; le fichier écrit porte son nom
    // ([`export_name`]).
    let file = crate::media::source(image);
    // Les réglages de visualisation (exposition, balance, noir et blanc) : on exporte ce
    // qu'on regarde (13/11/2026, ils ne suivaient pas). Un réglage illisible n'empêche
    // pas l'export ; « JPEG tel quel » reste une copie pure.
    let layers = (!profile.is_as_is())
        .then(|| crate::adjust::read(image).ok().flatten())
        .flatten();
    let total = layers.map(|l| l.total()).unwrap_or_default();
    let mono = layers.and_then(|l| l.mono);
    let adjusted = layers.is_some_and(|l| !l.is_none());
    let (pixels, icc) = if kind_of(&file) == Some(MediaKind::Raw) && local == Local::LibRaw {
        let (space, target) = libraw_space(&profile.color).expect("vérifié");
        let mut raw = crate::raw::RawFile::open(&file).map_err(|e| failed(&e))?;
        // L'exposition sur les données du capteur (hautes lumières récupérables), le reste
        // sur l'image rendue.
        let render = crate::raw::RenderOptions {
            exposure: total.exposure,
            ..req.render
        };
        let mut pixels = raw
            .render_deep(&render, space, cancel)
            .map_err(|e| match e {
                crate::raw::RawError::Cancelled => DevelopError::Cancelled,
                e => failed(&e),
            })?;
        let rest = crate::adjust::Adjust {
            exposure: render.exposure_rest(),
            ..total
        };
        crate::adjust::apply_rgb16(&mut pixels, &target, rest, mono).map_err(|e| failed(&e))?;
        let icc = target.encode().map_err(|e| failed(&format!("{e:?}")))?;
        (pixels, Some(icc))
    } else {
        let mut developed = developed(&file)?;
        let (w, h) = developed.pixels.dimensions();
        let fits = profile.max_side == 0 || w.max(h) <= profile.max_side;
        // Sans recompression : JPEG vers JPEG, sans recadrage ni réduction, sans changer
        // d'espace, sans réglage.
        if profile.passthrough
            && cut.is_none()
            && !adjusted
            && profile.sharpen == Sharpen::None
            && (profile.format == Format::Jpeg || req.heic_step)
            && fits
            && origin_is(&developed.origin, &profile.color)
            && let Some(bytes) = &developed.jpeg
        {
            return write_bytes(image, req, bytes).map(|out| (vec![out], true));
        }
        if adjusted {
            // Dans son espace d'origine, avant une éventuelle conversion.
            let space = developed
                .origin
                .profile()
                .ok_or_else(|| DevelopError::Other(crate::t!("export-bad-icc")))?;
            crate::adjust::apply_rgb16(&mut developed.pixels, &space, total, mono)
                .map_err(|e| failed(&e))?;
            developed.jpeg = None;
        }
        in_profile_space(developed, profile)?
    };
    finish(image, pixels, icc.as_deref(), req).map(|outs| (outs, false))
}

/// Une image déjà développée dans l'espace du profil : gardée telle quelle (même espace,
/// avec son profil ICC), ou **convertie** depuis son espace d'origine (`moxcms`, 16 bits),
/// avec le profil ICC du nouvel espace.
fn in_profile_space(
    developed: Developed,
    profile: &Profile,
) -> Result<(crate::raw::Rgb16, Option<Vec<u8>>), DevelopError> {
    let failed = |e: &dyn std::fmt::Display| DevelopError::Other(e.to_string());
    let Developed {
        mut pixels, origin, ..
    } = developed;
    if origin_is(&origin, &profile.color) {
        return Ok((pixels, origin.icc()));
    }
    let (w, h) = pixels.dimensions();
    let (_, target) = libraw_space(&profile.color).expect("vérifié");
    let source = origin
        .profile()
        .ok_or_else(|| DevelopError::Other(crate::t!("export-bad-icc")))?;
    let transform = source
        .create_transform_16bit(
            moxcms::Layout::Rgb,
            &target,
            moxcms::Layout::Rgb,
            moxcms::TransformOptions::default(),
        )
        .map_err(|e| failed(&format!("{e:?}")))?;
    let mut out = vec![0u16; pixels.as_raw().len()];
    transform
        .transform(pixels.as_raw(), &mut out)
        .map_err(|e| failed(&format!("{e:?}")))?;
    pixels = crate::raw::Rgb16::from_raw(w, h, out).expect("même taille");
    let icc = target.encode().map_err(|e| failed(&format!("{e:?}")))?;
    Ok((pixels, Some(icc)))
}

/// Fin d'un export : recadrage (version), réduction au côté maximal du profil,
/// accentuation de sortie, écriture au format du profil avec le profil ICC `icc`. Une
/// version en plusieurs morceaux donne un fichier par morceau, dans l'ordre de lecture,
/// chacun réduit et accentué pour lui-même (le côté maximal vaut pour un morceau : une
/// publication Instagram).
fn finish(
    image: &Path,
    pixels: crate::raw::Rgb16,
    icc: Option<&[u8]>,
    req: &Request<'_>,
) -> Result<Vec<PathBuf>, DevelopError> {
    let Some(cut) = req.cut else {
        return finish_one(image, pixels, icc, req, None).map(|out| vec![out]);
    };
    let (w, h) = pixels.dimensions();
    let cells = cut.tiles.pixel_cells(cut.crop.pixels(w, h));
    let several = cells.len() > 1;
    let mut written = Vec::with_capacity(cells.len());
    for (i, (x, y, cw, ch)) in cells.into_iter().enumerate() {
        let part = image::imageops::crop_imm(&pixels, x, y, cw, ch).to_image();
        let tile = several.then_some(i + 1);
        match finish_one(image, part, icc, req, tile) {
            Ok(out) => written.push(out),
            Err(e) => {
                // Tout ou rien : un carrousel incomplet ne sert à rien.
                for out in &written {
                    let _ = std::fs::remove_file(out);
                }
                return Err(e);
            }
        }
    }
    Ok(written)
}

/// Un fichier d'export : `pixels` déjà recadrés, réduits, accentués et écrits ; `tile` : le
/// numéro du morceau, s'il y en a plusieurs.
fn finish_one(
    image: &Path,
    mut pixels: crate::raw::Rgb16,
    icc: Option<&[u8]>,
    req: &Request<'_>,
    tile: Option<usize>,
) -> Result<PathBuf, DevelopError> {
    let (profile, sharpening) = (req.profile, &req.sharpening);
    let (w, h) = pixels.dimensions();
    let side = profile.max_side;
    if side > 0 && w.max(h) > side {
        let scale = f64::from(side) / f64::from(w.max(h));
        let (nw, nh) = (
            ((f64::from(w) * scale).round() as u32).max(1),
            ((f64::from(h) * scale).round() as u32).max(1),
        );
        pixels = image::imageops::resize(&pixels, nw, nh, image::imageops::FilterType::Lanczos3);
    }
    // Après la réduction, comme Lightroom : on accentue ce qui sera vu.
    if let Some(u) = sharpening.of(profile.sharpen) {
        pixels = unsharp(&pixels, u);
    }
    let extra = req.extra(image, tile);
    let out = output_path(image, req, &extra, profile.format.extension())?;
    write_image(&out, &pixels, profile, icc).map_err(|e| {
        let _ = std::fs::remove_file(&out);
        DevelopError::Other(e.to_string())
    })?;
    // Écrite par `tri` : sans l'EXIF de la photo. Sa prise de vue en XMP (date surtout :
    // Photos range par date), sauf pour un préréglage qui retire tout (10/12/2026).
    if profile.metadata != STRIP {
        stamp_capture(image, &out);
    }
    Ok(out)
}

/// Pose sur `out` (écrit par `tri`) la prise de vue de la photo `image` (voir
/// [`crate::metadata::Metadata::capture_xmp`]). Sans effet si elle est illisible : l'image
/// exportée reste bonne.
fn stamp_capture(image: &Path, out: &Path) {
    let source = crate::media::source(image);
    let file = crate::media::MediaFile {
        path: source.to_path_buf(),
        kind: kind_of(&source).unwrap_or(MediaKind::Flat),
    };
    if let Ok(meta) = crate::metadata::read(&file)
        && crate::embedded::supports(out)
    {
        let _ = crate::embedded::rewrite(out, &|xml| meta.capture_xmp(xml));
    }
}

/// Exporte `images` **par darktable, en passant par un TIFF 16 bits temporaire** (espace
/// du profil, pleine définition, une image à la fois : la progression avance à chaque
/// image et chaque TIFF est effacé aussitôt l'image écrite), puis recadré (version `cut`), réduit,
/// accentué et écrit au format du profil : pour ce que darktable ne fait pas lui-même. Une
/// seule compression, jamais deux.
pub fn export_via_tiff(
    dt: &Darktable,
    images: &[PathBuf],
    req: &Request<'_>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize, &Path),
) -> Result<Report, DevelopError> {
    let profile = req.profile;
    use image::ImageDecoder;
    let failed = |e: &dyn std::fmt::Display| DevelopError::Other(e.to_string());
    let images = sources(images);
    let tmp = dt.config_dir.join(format!("render-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let render = Profile {
        format: Format::Tiff,
        bits: 16,
        max_side: 0,
        file_name: NAME.into(),
        passthrough: false,
        applies_to: AppliesTo::All,
        sharpen: Sharpen::None,
        ..profile.clone()
    };
    // Sans haute qualité, darktable ne rend que la taille utile (10/12/2026 : l'image
    // entière en pleine définition pour une version Web, 3 Go, tuée faute de mémoire).
    let bounds = (!dt.high_quality)
        .then(|| render_bounds(req.cut, profile.max_side))
        .flatten();
    let result = (|| {
        let folder = tmp.display().to_string();
        let total = images.len();
        let mut done = 0;
        let mut report = Report::default();
        // Une image à la fois : rendue par darktable, terminée, puis la suivante (retour
        // du 20/11/2026 : tout le dossier était rendu d'abord, sans progression, la barre
        // restait à 0 / 18 pendant des minutes ; et les TIFF de 150 Mo s'accumulaient).
        for image in &images {
            if cancel.load(Ordering::Relaxed) {
                return Err(DevelopError::Cancelled);
            }
            let rendered = match export(
                dt,
                std::slice::from_ref(image),
                &Request {
                    bounds,
                    ..Request::new(&render, &folder)
                },
                cancel,
                |_, _, _| {},
            ) {
                Ok(rendered) => rendered,
                Err(DevelopError::Cancelled) => return Err(DevelopError::Cancelled),
                Err(e) => {
                    report.errors.push(failed_image(image, &e));
                    continue;
                }
            };
            let Some(file) = rendered.written.first() else {
                report.errors.push(failed_image(image, &"darktable"));
                continue;
            };
            let finished = (|| {
                let mut decoder = image::ImageReader::open(file)
                    .and_then(|r| r.with_guessed_format())
                    .map_err(|e| failed(&e))?
                    .into_decoder()
                    .map_err(|e| failed(&e))?;
                let icc = decoder.icc_profile().ok().flatten();
                let pixels = image::DynamicImage::from_decoder(decoder)
                    .map_err(|e| failed(&e))?
                    .into_rgb16();
                finish(image, pixels, icc.as_deref(), req)
            })();
            for written in &rendered.written {
                let _ = std::fs::remove_file(written);
            }
            match finished {
                Ok(outs) => {
                    report.written.extend(outs);
                    done += 1;
                    if let Some(last) = report.written.last() {
                        progress(done, total, last);
                    }
                }
                Err(e) => report.errors.push(failed_image(image, &e)),
            }
        }
        if report.written.is_empty() && report.errors.is_empty() && total > 0 {
            return Err(DevelopError::Other(crate::t!("export-version-empty")));
        }
        report.failed = total - done;
        Ok(report)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

/// Marge de la taille demandée à darktable ([`render_bounds`]), pour les arrondis : la
/// réduction finale reste à `tri`.
const BOUNDS_MARGIN: f64 = 1.02;

/// Taille (largeur, hauteur) à demander à darktable pour que chaque morceau du cadre de
/// `cut` (l'image entière sans version) garde au moins `side` pixels sur son côté long ;
/// `None` (pleine définition) si le profil ne réduit pas. darktable fait tenir l'image
/// dans ce rectangle sans l'agrandir : elle en touche la largeur (le morceau garde alors
/// `side` en largeur) ou la hauteur (`side` en hauteur), sans connaître ses proportions.
fn render_bounds(cut: Option<&Cut>, side: u32) -> Option<(u32, u32)> {
    if side == 0 {
        return None;
    }
    let (fw, fh) = cut.map_or((1.0, 1.0), |c| {
        (
            c.crop.w / f64::from(c.tiles.columns.max(1)),
            c.crop.h / f64::from(c.tiles.rows.max(1)),
        )
    });
    let need = |f: f64| (f64::from(side) * BOUNDS_MARGIN / f.clamp(1e-3, 1.0)).ceil() as u32;
    Some((need(fw), need(fh)))
}

/// Fichier de sortie de `image` (dossier créé, jamais d'écrasement) : nom d'après le
/// gabarit de `req`, puis `extra` (version, morceau, JPEG de paire).
fn output_path(
    image: &Path,
    req: &Request<'_>,
    extra: &str,
    ext: &str,
) -> Result<PathBuf, DevelopError> {
    let failed = |e: crate::naming::TemplateError| DevelopError::Other(e.to_string());
    let dir = folder_of(req.folder, image).map_err(failed)?;
    let name = name_of(req.name, image, req.number(image)).map_err(failed)?;
    std::fs::create_dir_all(&dir).map_err(|e| DevelopError::Other(e.to_string()))?;
    Ok(unique_path(&dir, &format!("{name}{extra}"), ext))
}

/// Nom (sans extension) du fichier exporté de `image` : celui de la photo. Un
/// développement prend le nom que son logiciel donne à ses propres exports, pour s'y
/// retrouver : clone darktable `IMG_01` (son numéro), copie virtuelle RapidRAW `IMG_VC01`
/// (son rang parmi les copies de la photo) ; le développement principal, le nom de la
/// photo, comme elle.
pub fn export_name(image: &Path) -> String {
    use crate::developments::Rank;
    let stem = |p: &Path| {
        p.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let Some(development) = crate::developments::get(image) else {
        return stem(image);
    };
    let photo = stem(&development.photo);
    // Une version Greycard : comme Greycard nomme ses exports (`photo-Warm`).
    if let Some(name) = development.version_name() {
        let name: String = name
            .chars()
            .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
            .collect();
        return format!("{photo}-{name}");
    }
    match development.rank(&crate::developments::of(&development.photo)) {
        Rank::Main => photo,
        Rank::Clone(n) => format!("{photo}_{n:02}"),
        Rank::Copy(n) => format!("{photo}_VC{n:02}"),
    }
}

/// Écrit `bytes` (JPEG sans recompression) à la place de l'export de `image`.
fn write_bytes(image: &Path, req: &Request<'_>, bytes: &[u8]) -> Result<PathBuf, DevelopError> {
    let out = output_path(image, req, &req.extra(image, None), "jpg")?;
    std::fs::write(&out, bytes).map_err(|e| DevelopError::Other(e.to_string()))?;
    Ok(out)
}

/// `dir/nom.ext`, ou `nom_01.ext`, `nom_02.ext`… : jamais d'écrasement (comme darktable).
fn unique_path(dir: &Path, name: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{name}.{ext}"));
    if !first.exists() {
        return first;
    }
    (1..)
        .map(|n| dir.join(format!("{name}_{n:02}.{ext}")))
        .find(|p| !p.exists())
        .expect("un nom libre")
}

/// Écrit `pixels` au format du profil, avec le profil ICC `icc`.
fn write_image(
    out: &Path,
    pixels: &crate::raw::Rgb16,
    profile: &Profile,
    icc: Option<&[u8]>,
) -> Result<(), image::ImageError> {
    use image::{ExtendedColorType, ImageEncoder};
    let (w, h) = pixels.dimensions();
    let file = std::io::BufWriter::new(std::fs::File::create(out)?);
    let eight = || -> Vec<u8> {
        pixels
            .as_raw()
            .iter()
            .map(|&v| ((u32::from(v) + 128) / 257) as u8)
            .collect()
    };
    let sixteen = || -> Vec<u8> {
        pixels
            .as_raw()
            .iter()
            .flat_map(|v| v.to_ne_bytes())
            .collect()
    };
    let deep = profile.bits >= 16;
    let (bytes, color) = if deep {
        (sixteen(), ExtendedColorType::Rgb16)
    } else {
        (eight(), ExtendedColorType::Rgb8)
    };
    let unsupported = |e| image::ImageError::Unsupported(e);
    match profile.format {
        Format::Jpeg => {
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(file, profile.quality);
            if let Some(icc) = icc {
                enc.set_icc_profile(icc.to_vec()).map_err(unsupported)?;
            }
            enc.write_image(&eight(), w, h, ExtendedColorType::Rgb8)
        }
        // HEIC : jamais écrit ici, il part d'un TIFF fini ([`run`]) ; à défaut, un TIFF.
        Format::Tiff | Format::Heic => {
            let mut enc = image::codecs::tiff::TiffEncoder::new(file);
            if let Some(icc) = icc {
                enc.set_icc_profile(icc.to_vec()).map_err(unsupported)?;
            }
            enc.write_image(&bytes, w, h, color)
        }
        Format::Png => {
            let mut enc = image::codecs::png::PngEncoder::new(file);
            if let Some(icc) = icc {
                enc.set_icc_profile(icc.to_vec()).map_err(unsupported)?;
            }
            enc.write_image(&bytes, w, h, color)
        }
    }
}

/// Intervalle entre deux regards dans le dossier de sortie pendant un export darktable.
const POLL_OUTPUT: Duration = Duration::from_millis(500);

/// Fichiers de `dir` (sans les sous-dossiers ni les fichiers cachés).
fn list_files(dir: &Path) -> HashSet<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default()
}

/// Fichiers apparus dans `dir` depuis `before`, du plus ancien au plus récent.
fn new_files(before: &HashSet<PathBuf>, dir: &Path) -> Vec<PathBuf> {
    let mut new: Vec<(std::time::SystemTime, PathBuf)> = list_files(dir)
        .into_iter()
        .filter(|p| !before.contains(p))
        .map(|p| {
            let at = std::fs::metadata(&p)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (at, p)
        })
        .collect();
    new.sort();
    new.into_iter().map(|(_, p)| p).collect()
}

/// Chemin d'une ligne « `[export_job] exported to `…'` » de darktable.
fn exported_path(line: &str) -> Option<PathBuf> {
    let rest = &line[line.find("exported to `")? + "exported to `".len()..];
    let end = rest.rfind('\'')?;
    Some(PathBuf::from(&rest[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn darktable_progress_follows_the_files_before_its_buffered_lines() {
        // Retour du 20/11/2026 : darktable n'envoie ses « exported to » qu'à sa fin
        // (sortie en tampon dans un tuyau) ; la barre restait à 0 / 14.
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        let (a, b) = (out.join("a.jpg"), out.join("b.jpg"));
        let script = format!(
            "touch '{a}'; sleep 1.2; touch '{b}'; sleep 1.2; \
             echo \"[export_job] exported to \\`{a}'\"; \
             echo \"[export_job] exported to \\`{b}'\"",
            a = a.display(),
            b = b.display()
        );
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(script);
        let mut seen: Vec<(usize, std::time::Instant)> = Vec::new();
        let mut report = Report::default();
        let (status, _) = run_darktable(
            cmd,
            &out,
            2,
            &AtomicBool::new(false),
            &mut report,
            &mut |n, _, _| seen.push((n, std::time::Instant::now())),
        )
        .unwrap();
        let end = std::time::Instant::now();
        assert!(status.success());
        assert_eq!(report.written, [a, b]);
        let counts: Vec<usize> = seen.iter().map(|(n, _)| *n).collect();
        assert!(counts.windows(2).all(|w| w[0] <= w[1]), "{counts:?}");
        assert_eq!(counts.last(), Some(&2));
        // La première image comptée bien avant la fin de darktable.
        let first = seen.iter().find(|(n, _)| *n == 1).expect("1 / 2 montré");
        assert!(end - first.1 > Duration::from_millis(800), "{counts:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_export_through_tiff_moves_on_image_by_image() {
        // Retour du 20/11/2026 (préréglage qui accentue : rendu TIFF par darktable) : tout
        // était rendu d'abord, sans progression ; la barre restait à 0 / 18. Maintenant
        // une image à la fois, terminée avant la suivante, son TIFF effacé.
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let photos = dir.path().join("photos");
        std::fs::create_dir(&photos).unwrap();
        let images: Vec<PathBuf> = ["a", "b", "c"]
            .iter()
            .map(|n| photos.join(format!("{n}.RAF")))
            .collect();
        for image in &images {
            std::fs::write(image, b"raw").unwrap();
        }
        let tiff = dir.path().join("render.tif");
        image::RgbImage::from_pixel(40, 30, image::Rgb([120, 90, 60]))
            .save(&tiff)
            .unwrap();
        // Faux darktable-cli : les images après `--import`, le gabarit de sortie (premier
        // argument seul), un TIFF par image ; ses lignes à la fin, comme le vrai.
        let launches = dir.path().join("launches");
        let script = dir.path().join("darktable-cli");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho x >> '{launches}'\nimages=''\npattern=''\n\
                 while [ $# -gt 0 ]; do case \"$1\" in\n\
                 --import) images=\"$images $2\"; shift 2;;\n\
                 --core) shift;;\n\
                 --*) shift 2;;\n\
                 *) [ -z \"$pattern\" ] && pattern=\"$1\"; shift;;\n\
                 esac; done\n\
                 lines=''\n\
                 for i in $images; do s=$(basename \"$i\"); s=${{s%.*}}; \
                 out=$(printf '%s' \"$pattern\" | sed \"s|\\$(FILE_NAME)|$s|\").tif; \
                 mkdir -p \"$(dirname \"$out\")\"; cp '{tiff}' \"$out\"; \
                 lines=\"$lines\\n[export_job] exported to \\`$out'\"; done\n\
                 printf \"$lines\\n\"\n",
                launches = launches.display(),
                tiff = tiff.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let dt = Darktable {
            cli: crate::develop::Cli {
                program: script,
                args: Vec::new(),
            },
            config_dir: dir.path().join("cfg"),
            high_quality: false,
            resources: String::new(),
        };
        // Comme le préréglage de l'utilisateur : JPEG sRGB accentué pour le tirage.
        let print = Profile {
            sharpen: Sharpen::Print,
            ..Profiles::default().get("web").unwrap().clone()
        };
        let out = dir.path().join("out");
        let folder = out.display().to_string();
        let mut seen: Vec<(usize, usize)> = Vec::new();
        let report = export_via_tiff(
            &dt,
            &images,
            &Request::new(&print, &folder),
            &AtomicBool::new(false),
            |n, _, _| {
                let runs = std::fs::read_to_string(&launches).unwrap_or_default();
                seen.push((n, runs.lines().count()));
            },
        )
        .unwrap();
        assert_eq!(report.written.len(), 3, "{report:?}");
        assert_eq!(report.failed, 0);
        // Chaque image comptée juste après son propre lancement de darktable.
        assert_eq!(seen, [(1, 1), (2, 2), (3, 3)]);
        assert!(
            !dt.config_dir
                .join(format!("render-{}", std::process::id()))
                .exists(),
            "TIFF temporaires effacés"
        );
    }

    #[test]
    fn without_high_quality_darktable_renders_only_what_a_version_needs() {
        // 10/12/2026 : une version Web demandait l'image entière en pleine définition
        // (3 Go, darktable tué faute de mémoire sur une Mint).
        use crate::versions::{Rect, Tiles};
        assert_eq!(render_bounds(None, 0), None, "pleine définition");
        let cut = |crop: Rect, tiles: Tiles| Cut {
            crop,
            name: "v".into(),
            tiles,
        };
        let story = cut(Rect::from([0.3, 0.0, 0.375, 1.0]), Tiles::default());
        let side = 1920;
        let bounds = render_bounds(Some(&story), side).unwrap();
        // darktable fait tenir une image 6240 × 4160 dans ce rectangle, sans l'agrandir.
        for (w, h) in [(6240_u32, 4160_u32), (4160, 6240), (6000, 6000)] {
            let scale = (f64::from(bounds.0) / f64::from(w))
                .min(f64::from(bounds.1) / f64::from(h))
                .min(1.0);
            let (rw, rh) = (f64::from(w) * scale, f64::from(h) * scale);
            let long = (0.375 * rw).max(rh);
            assert!(long >= f64::from(side), "{w}×{h} : {long}");
            assert!(
                rw.max(rh) < 0.8 * f64::from(w.max(h)),
                "bien moins que l'image"
            );
        }
        // Un carrousel de 3 morceaux : chaque morceau garde la taille du préréglage.
        let carousel = cut(Rect::from([0.0, 0.1, 1.0, 0.5]), Tiles::strip(3));
        let (bw, bh) = render_bounds(Some(&carousel), 1080).unwrap();
        assert!(f64::from(bw) / 3.0 >= 1080.0 && f64::from(bh) * 0.5 >= 1080.0);
        // L'image entière, accentuée : la taille du préréglage, à peine plus.
        assert_eq!(render_bounds(None, 2048), Some((2089, 2089)));
        let web = Profiles::default().get("web").unwrap().clone();
        let (a, _) = web.darktable_args(false, Some((2089, 5000))).unwrap();
        assert!(a.windows(2).any(|w| w == ["--width", "2089"]));
        assert!(a.windows(2).any(|w| w == ["--height", "5000"]));
        assert!(a.windows(2).any(|w| w == ["--hq", "false"]));
        assert!(args(&web).windows(2).any(|w| w == ["--hq", "true"]));
    }

    #[cfg(unix)]
    #[test]
    fn darktable_gets_its_memory_level_and_a_kill_by_the_system_is_explained() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("a.RAF");
        std::fs::write(&image, b"raw").unwrap();
        let seen = dir.path().join("args");
        // Faux darktable-cli : note ses arguments, puis le système le tue (comme le noyau
        // quand la mémoire manque), après un avertissement sans rapport.
        let script = dir.path().join("darktable-cli");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\necho \"$@\" > '{}'\n\
                 echo 'Failed to load module: libgvfsdbus.so' >&2\nkill -9 $$\n",
                seen.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let dt = Darktable {
            cli: crate::develop::Cli {
                program: script,
                args: Vec::new(),
            },
            config_dir: dir.path().join("cfg"),
            high_quality: false,
            resources: "small".into(),
        };
        let story = Cut {
            crop: crate::versions::Rect::from([0.3, 0.0, 0.375, 1.0]),
            name: "Story".into(),
            tiles: crate::versions::Tiles::default(),
        };
        let web = Profiles::default().get("web").unwrap().clone();
        let folder = dir.path().join("out").display().to_string();
        let report = export_via_tiff(
            &dt,
            std::slice::from_ref(&image),
            &Request::new(&web, &folder).cut(Some(&story)),
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        let args = std::fs::read_to_string(&seen).unwrap();
        assert!(args.contains("--conf resourcelevel=small"), "{args}");
        assert!(args.contains("--hq false"), "{args}");
        let (w, h) = render_bounds(Some(&story), web.max_side).unwrap();
        assert!(
            args.contains(&format!("--width {w} --height {h}")),
            "{args}"
        );
        let (_, error) = &report.errors[0];
        assert!(error.contains(&crate::develop::killed_message()), "{error}");
        assert!(!error.contains("libgvfsdbus"), "{error}");
    }

    #[test]
    fn new_files_are_those_that_appear_oldest_first() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("old.jpg"), b"x").unwrap();
        std::fs::write(dir.path().join(".hidden"), b"x").unwrap();
        let before = list_files(dir.path());
        assert_eq!(before.len(), 1);
        assert!(new_files(&before, dir.path()).is_empty());
        std::fs::write(dir.path().join("b.jpg"), b"x").unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(dir.path().join("a.jpg"), b"x").unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        assert_eq!(
            new_files(&before, dir.path()),
            [dir.path().join("b.jpg"), dir.path().join("a.jpg")]
        );
        // Dossier absent : rien, sans erreur.
        assert!(list_files(&dir.path().join("none")).is_empty());
    }

    #[test]
    fn the_export_renders_like_the_screen() {
        // Revue du 28/10/2026 : l'export LibRaw prenait le rendu par défaut, pas `[render]`.
        let profiles = Profiles::default();
        let profile = profiles.get("web").unwrap();
        let settings = crate::settings::RenderSection {
            camera_wb: false,
            bright: 1.4,
            auto_bright: false,
        };
        let wanted = crate::raw::RenderOptions {
            half_size: true,
            ..settings.options()
        };
        let req = Request::new(profile, "out").render(wanted);
        assert_eq!(req.render.bright, 1.4);
        assert!(!req.render.camera_wb);
        assert!(!req.render.half_size, "toujours à pleine résolution");
    }

    fn args(profile: &Profile) -> Vec<String> {
        let (mut a, c) = profile.darktable_args(true, None).unwrap();
        a.extend(c);
        a
    }

    #[test]
    fn default_profiles_match_the_users_two_uses() {
        let p = Profiles::default();
        let edit = p.get("edit").unwrap();
        assert_eq!(
            (edit.format, edit.bits, edit.color.as_str()),
            (Format::Tiff, 16, "prophoto")
        );
        let a = args(edit);
        assert!(a.windows(2).any(|w| w == ["--icc-type", "PROPHOTO_RGB"]));
        assert!(a.contains(&"plugins/imageio/format/tiff/bpp=16".to_string()));
        assert!(a.windows(2).any(|w| w == ["--out-ext", "tif"]));
        let web = p.get("web").unwrap();
        let a = args(web);
        assert!(a.windows(2).any(|w| w == ["--icc-type", "SRGB"]));
        assert!(a.windows(2).any(|w| w == ["--width", "2048"]));
        assert!(a.contains(&"plugins/imageio/format/jpeg/quality=90".to_string()));
    }

    #[test]
    fn written_keys_complete_the_profile_of_the_same_id() {
        #[derive(Deserialize)]
        struct S {
            export: ExportSettings,
        }
        let s: S = toml::from_str(
            r#"
            [export.profiles.web]
            quality = 80
            [export.profiles.print]
            name = "Tirage"
            format = "tiff"
            bits = 8
            color = "~/profils/papier.icc"
            intent = "relative"
            "#,
        )
        .unwrap();
        let p = &s.export.profiles;
        let ids: Vec<&str> = p.0.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            ["edit", "asis", "web", "share", "print"],
            "fournis d'abord, gardés"
        );
        let web = p.get("web").unwrap();
        assert_eq!(
            (web.quality, web.max_side),
            (80, 2048),
            "le reste du profil fourni"
        );
        let print = p.get("print").unwrap();
        let a = args(print);
        assert!(a.windows(2).any(|w| w == ["--icc-type", "FILE"]));
        assert!(
            a.iter()
                .any(|x| x.ends_with("profils/papier.icc") && !x.starts_with('~'))
        );
        assert!(
            a.windows(2)
                .any(|w| w == ["--icc-intent", "RELATIVE_COLORIMETRIC"])
        );
    }

    #[test]
    fn incoherent_profiles_are_refused_with_a_reason() {
        let bad = [
            Profile {
                bits: 16,
                ..Profile::base("a")
            },
            Profile {
                quality: 0,
                ..Profile::base("b")
            },
            Profile {
                color: "pantone".into(),
                ..Profile::base("c")
            },
            Profile {
                intent: "joli".into(),
                ..Profile::base("d")
            },
            // ProPhoto en JPEG (8 bits) : refusé.
            Profile {
                color: "prophoto".into(),
                ..Profile::base("e")
            },
            Profile {
                format: Format::Tiff,
                color: "rec2020".into(),
                ..Profile::base("f")
            },
        ];
        for p in bad {
            let reason = p.check().unwrap_err();
            assert!(reason.contains(&p.id), "{reason}");
        }
        assert!(Profile::base("ok").check().is_ok());
    }

    #[test]
    fn prophoto_in_jpeg_is_refused_when_reading_the_settings() {
        #[derive(Debug, Deserialize)]
        struct S {
            #[allow(dead_code)]
            export: ExportSettings,
        }
        // Le profil « edit » (ProPhoto) passé en JPEG : refusé, raison donnée.
        let e = toml::from_str::<S>("[export.profiles.edit]\nformat = \"jpeg\"\n").unwrap_err();
        assert!(e.to_string().contains("16"), "{e}");
        // En TIFF 8 bits aussi ; en sRGB, le JPEG passe.
        assert!(toml::from_str::<S>("[export.profiles.edit]\nbits = 8\n").is_err());
        let ok = "[export.profiles.edit]\nformat = \"jpeg\"\ncolor = \"srgb\"\n";
        assert!(toml::from_str::<S>(ok).is_ok());
        assert!(color_fits("prophoto", 16) && !color_fits("ProPhoto", 8));
        assert!(color_fits("adobergb", 8) && color_fits("~/papier.icc", 8));
        assert!(
            COLORS_8BIT
                .iter()
                .all(|c| COLORS.contains(c) && color_fits(c, 8))
        );
    }

    #[test]
    fn a_profile_says_what_it_applies_to() {
        let p = Profiles::default();
        assert_eq!(p.get("asis").unwrap().applies_to, AppliesTo::Flat);
        assert_eq!(p.get("web").unwrap().applies_to, AppliesTo::All);
        assert!(AppliesTo::Flat.allows(true) && !AppliesTo::Flat.allows(false));
        assert!(AppliesTo::Raw.allows(false) && !AppliesTo::Raw.allows(true));
        assert!(AppliesTo::All.allows(true) && AppliesTo::All.allows(false));
        #[derive(Deserialize)]
        struct S {
            export: ExportSettings,
        }
        let s: S = toml::from_str("[export.profiles.web]\napplies_to = \"raw\"\n").unwrap();
        assert_eq!(
            s.export.profiles.get("web").unwrap().applies_to,
            AppliesTo::Raw
        );
        assert!(toml::from_str::<S>("[export.profiles.web]\napplies_to = \"tout\"\n").is_err());
    }

    #[test]
    fn the_proposed_profile_comes_from_the_settings() {
        let mut s = ExportSettings::default();
        // Par défaut : Retouche pour un rendu, JPEG tel quel pour une image développée.
        assert_eq!(s.applicable(false)[s.default_index(false)].id, "edit");
        assert_eq!(s.applicable(true)[s.default_index(true)].id, "asis");
        // Changé dans les réglages.
        s.default_raw = "web".into();
        assert_eq!(s.applicable(false)[s.default_index(false)].id, "web");
        // Inconnu, ou qui ne s'applique pas (JPEG tel quel pour un rendu) : le premier.
        s.default_raw = "asis".into();
        assert_eq!(s.default_index(false), 0);
        s.default_flat = "nulle-part".into();
        assert_eq!(s.default_index(true), 0);
    }

    #[test]
    fn output_sharpening_raises_edges_and_leaves_flat_areas_alone() {
        // Marche grise : 20 000 / 40 000.
        let step = crate::raw::Rgb16::from_fn(40, 20, |x, _| {
            let v = if x < 20 { 20_000 } else { 40_000 };
            image::Rgb([v, v, v])
        });
        let s = Sharpening::default();
        let sharp = unsharp(&step, s.of(Sharpen::Screen).unwrap());
        // Au bord, le côté clair éclaircit, le côté sombre fonce ; loin du bord, rien.
        assert!(sharp.get_pixel(20, 10)[0] > 40_000);
        assert!(sharp.get_pixel(19, 10)[0] < 20_000);
        assert_eq!(sharp.get_pixel(2, 10)[0], 20_000);
        assert_eq!(sharp.get_pixel(37, 10)[0], 40_000);
        // Tirage : rayon plus large, le halo s'étend plus loin.
        let print = unsharp(&step, s.of(Sharpen::Print).unwrap());
        assert!(print.get_pixel(21, 10)[0] > sharp.get_pixel(21, 10)[0]);
        assert_eq!(s.of(Sharpen::None), None);
        // Profils fournis : Web accentue pour l'écran, Retouche et JPEG tel quel jamais.
        let p = Profiles::default();
        assert_eq!(p.get("web").unwrap().sharpen, Sharpen::Screen);
        assert_eq!(p.get("edit").unwrap().sharpen, Sharpen::None);
        assert_eq!(p.get("asis").unwrap().sharpen, Sharpen::None);
    }

    #[test]
    fn a_pair_exports_both_developments_under_two_names() {
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join("DSCF0001.RAF");
        let jpg = dir.path().join("DSCF0001.JPG");
        let alone = dir.path().join("autre.jpg");
        std::fs::write(&raw, b"raw").unwrap();
        image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 150]))
            .save(&jpg)
            .unwrap();
        std::fs::copy(&jpg, &alone).unwrap();
        let images = vec![raw.clone(), jpg.clone(), alone.clone(), raw.clone()];
        let batch = Batch::new(&images, false);
        assert_eq!(batch.raws, std::slice::from_ref(&raw));
        assert_eq!(batch.flats, [jpg.clone(), alone.clone()]);
        assert!(batch.paired.contains(&jpg) && !batch.paired.contains(&alone));
        assert_eq!(batch.kind(false), Kind::Mixed);
        // JPEG boîtier : la paire une seule fois, tout est « déjà développé ».
        let embedded = Batch::new(&images, true);
        assert_eq!(embedded.flats, std::slice::from_ref(&alone));
        assert_eq!(embedded.kind(true), Kind::Flat);
        // Mélange : seulement les profils valables pour les deux.
        let p = Profiles::default();
        assert!(Kind::Mixed.allows(p.get("web").unwrap()));
        assert!(!Kind::Mixed.allows(p.get("asis").unwrap()));
        // Les images développées seules : le JPEG de paire prend le suffixe.
        let only_flats = Batch {
            raws: Vec::new(),
            ..batch.clone()
        };
        let report = run(
            &only_flats,
            Renderers::new(Renderer::Local(Local::LibRaw)),
            &Request::new(p.get("asis").unwrap(), "out"),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        let names: Vec<String> = report
            .written
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["DSCF0001-camera.jpg", "autre.jpg"]);
        assert_eq!(report.passthrough, 2, "copiés tels quels");
    }

    #[test]
    fn the_preset_s_creation_metadata_go_into_the_written_files() {
        // #277 : la clé `iptc` d'un préréglage : le jeu posé dans chaque fichier écrit, une
        // copie sans recompression comprise (seul le paquet XMP change).
        let dir = tempfile::tempdir().unwrap();
        let jpg = dir.path().join("photo.jpg");
        image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 150]))
            .save(&jpg)
            .unwrap();
        let batch = Batch::new(std::slice::from_ref(&jpg), false);
        let set = crate::iptc::IptcSet {
            creator: "Ana Lima".into(),
            ..Default::default()
        };
        let profile = Profiles::default().get("asis").unwrap().clone();
        let report = run(
            &batch,
            Renderers::new(Renderer::Local(Local::LibRaw)),
            &Request::new(&profile, "out").iptc(Some(&set)),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let written = &report.written[0];
        assert_eq!(
            crate::iptc::read(written),
            [("creator", "Ana Lima".to_string())]
        );
        assert!(crate::iptc::read(&jpg).is_empty(), "l'original intact");
    }

    /// Partage en HEIC (10/12/2026) : un JPEG d'origine est converti tel quel (une seule
    /// compression avec perte), une autre image passe par un TIFF 8 bits (retour du
    /// 10/12/2026 : pas de JPEG recompressé en HEIC) ; métadonnées de création gardées,
    /// aucun intermédiaire laissé derrière, originaux intacts.
    #[test]
    #[cfg(target_os = "macos")]
    fn the_share_preset_writes_heic_with_its_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let jpg = dir.path().join("photo.jpg");
        let png = dir.path().join("dessin.png");
        let pixels = image::RgbImage::from_fn(300, 200, |x, y| image::Rgb([x as u8, y as u8, 150]));
        pixels.save(&jpg).unwrap();
        pixels.save(&png).unwrap();
        let set = crate::iptc::IptcSet {
            creator: "Ana Lima".into(),
            ..Default::default()
        };
        let share = Profiles::default().get("share").unwrap().clone();
        assert_eq!((share.format, share.quality), (Format::Heic, 80));
        let images = [jpg.clone(), png.clone()];
        let batch = Batch::new(&images, false);
        let mut steps = Vec::new();
        let report = run(
            &batch,
            Renderers::new(Renderer::Local(Local::LibRaw)),
            &Request::new(&share, "out").iptc(Some(&set)),
            "-camera",
            &AtomicBool::new(false),
            |_, _, path| steps.push(path.to_path_buf()),
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.passthrough, 0, "tout réencodé en HEIC");
        let names: Vec<String> = report
            .written
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["photo.heic", "dessin.heic"]);
        for heic in &report.written {
            let bytes = std::fs::read(heic).unwrap();
            assert_eq!(&bytes[4..12], b"ftypheic", "un vrai HEIC");
            assert!(
                bytes.windows(8).any(|w| w == b"Ana Lima"),
                "le créateur posé avant la conversion est resté dans le HEIC"
            );
        }
        let mut out: Vec<_> = std::fs::read_dir(report.written[0].parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        out.sort();
        assert_eq!(
            out,
            ["dessin.heic", "photo.heic"],
            "aucun intermédiaire laissé"
        );
        // La progression nomme les HEIC, pas les intermédiaires (TIFF, JPEG d'origine).
        assert!(
            steps
                .iter()
                .all(|p| p.extension().is_some_and(|e| e == "heic")),
            "{steps:?}"
        );
        assert!(crate::iptc::read(&jpg).is_empty(), "l'original intact");
    }

    /// Une image réencodée par `tri` garde sa prise de vue (10/12/2026 : sans EXIF, Photos
    /// la datait du jour de l'import) ; un préréglage qui retire tout n'en garde rien.
    #[test]
    fn a_reencoded_image_keeps_its_capture_date() {
        let dir = tempfile::tempdir().unwrap();
        let jpg = dir.path().join("photo.jpg");
        std::fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/exif.jpg"),
            &jpg,
        )
        .unwrap();
        let batch = Batch::new(std::slice::from_ref(&jpg), false);
        let export = |profile: &Profile| {
            let report = run(
                &batch,
                Renderers::new(Renderer::Local(Local::LibRaw)),
                &Request::new(profile, profile.id.as_str()),
                "-camera",
                &AtomicBool::new(false),
                |_, _, _| {},
            )
            .unwrap();
            assert!(report.errors.is_empty(), "{:?}", report.errors);
            assert_eq!(report.passthrough, 0, "réencodée");
            report.written[0].clone()
        };
        let png = Profile {
            format: Format::Png,
            passthrough: false,
            ..Profile::base("png")
        };
        let written = export(&png);
        assert_eq!(
            crate::metadata::exif_date(&written),
            None,
            "pas d'EXIF écrit"
        );
        assert_eq!(
            crate::metadata::xmp_date(&written).as_deref(),
            Some("2026-10-16 14:32:05")
        );
        let stripped = Profile {
            metadata: STRIP.into(),
            ..Profile::base("bare")
        };
        let written = export(&Profile {
            passthrough: false,
            ..stripped
        });
        assert_eq!(crate::metadata::xmp_date(&written), None);
    }

    /// Un préréglage HEIC (« Partage » fourni compris) se lit partout : seul l'export le
    /// refuse là où le système ne l'écrit pas.
    #[test]
    fn a_heic_preset_is_valid_settings_on_every_system() {
        let heic = Profile {
            format: Format::Heic,
            ..Profile::base("x")
        };
        assert!(heic.check().is_ok());
        assert!(Profiles::default().get("share").unwrap().check().is_ok());
        let settings: ExportSettings =
            toml::from_str("[profiles.web]\napplies_to = \"raw\"\n").unwrap();
        assert_eq!(
            settings.share_profile().format == Format::Heic,
            Format::Heic.available()
        );
    }

    #[test]
    fn heic_is_offered_only_where_the_system_writes_it() {
        let settings = ExportSettings::default();
        let heic = Format::Heic.available();
        assert_eq!(heic, cfg!(target_os = "macos"));
        assert_eq!(Format::offered().contains(&Format::Heic), heic);
        // Ailleurs : pas proposé à l'export, refusé par la vérification, et le partage
        // reste en JPEG.
        let share_listed = settings.applicable(false).iter().any(|p| p.id == "share");
        assert_eq!(share_listed, heic);
        let share = settings.share_profile();
        if heic {
            assert_eq!(share.format, Format::Heic);
            assert!(share.check().is_ok());
        } else {
            assert_eq!((share.format, share.quality), (Format::Jpeg, 95));
            // Refusé à l'export seulement.
            let heic_profile = Profile {
                format: Format::Heic,
                ..Profile::base("x")
            };
            let dir = tempfile::tempdir().unwrap();
            let jpg = dir.path().join("photo.jpg");
            image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 150]))
                .save(&jpg)
                .unwrap();
            let batch = Batch::new(std::slice::from_ref(&jpg), false);
            let refused = run(
                &batch,
                Renderers::new(Renderer::Local(Local::LibRaw)),
                &Request::new(&heic_profile, "out"),
                "-camera",
                &AtomicBool::new(false),
                |_, _, _| {},
            );
            assert!(refused.is_err());
        }
        let command = heic_command(Path::new("/a/b.jpg"), Path::new("/a/b.heic"), 0);
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "-s",
                "format",
                "heic",
                "-s",
                "formatOptions",
                "1",
                "/a/b.jpg",
                "--out",
                "/a/b.heic"
            ]
        );
    }

    #[test]
    fn a_preset_that_strips_metadata_writes_only_the_image() {
        // 25/11/2026 : `metadata = "strip"` (export pour le web) : ni EXIF, ni XMP dans le
        // fichier écrit, même un jeu de création demandé n'y entre pas ; l'original intact.
        let dir = tempfile::tempdir().unwrap();
        let jpg = dir.path().join("photo.jpg");
        image::RgbImage::from_pixel(30, 20, image::Rgb([90, 120, 150]))
            .save(&jpg)
            .unwrap();
        let set = crate::iptc::IptcSet {
            creator: "Ana Lima".into(),
            ..Default::default()
        };
        crate::iptc::stamp(&jpg, &set, crate::xmp::Convention::default(), false).unwrap();
        let batch = Batch::new(std::slice::from_ref(&jpg), false);
        let profile = Profile {
            metadata: STRIP.into(),
            ..Profiles::default().get("asis").unwrap().clone()
        };
        let report = run(
            &batch,
            Renderers::new(Renderer::Local(Local::LibRaw)),
            &Request::new(&profile, "out").iptc(Some(&set)),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let written = std::fs::read(&report.written[0]).unwrap();
        let has = |needle: &[u8]| written.windows(needle.len()).any(|w| w == needle);
        assert!(!has(b"Ana Lima") && !has(b"x:xmpmeta"), "plus de XMP");
        assert!(crate::iptc::read(&report.written[0]).is_empty());
        assert!(!crate::iptc::read(&jpg).is_empty(), "l'original intact");
        // L'ancienne clé `iptc` est toujours lue ; avec la nouvelle, celle-ci l'emporte.
        let text = "[profiles.web]\niptc = \"mine\"\n";
        let old: ExportSettings = toml::from_str(text).unwrap();
        assert_eq!(old.profiles.get("web").unwrap().metadata, "mine");
        let both = "[profiles.web]\niptc = \"mine\"\nmetadata = \"strip\"\n";
        let both: ExportSettings = toml::from_str(both).unwrap();
        assert_eq!(both.profiles.get("web").unwrap().metadata, STRIP);
    }

    #[test]
    fn developments_are_named_like_their_software_and_rendered_by_it() {
        use crate::develop::Cli;
        use crate::developments::{Copy, Development, set_for};
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("DSCF0001.RAF");
        let dev = |engine, copy, sidecar: &str| Development {
            engine,
            copy,
            photo: photo.clone(),
            sidecar: dir.path().join(sidecar),
        };
        let main_dt = dev(Engine::Darktable, Copy::Main, "DSCF0001.RAF.xmp");
        let clone = dev(Engine::Darktable, Copy::Clone(2), "DSCF0001_02.RAF.xmp");
        let main_rr = dev(Engine::RapidRaw, Copy::Main, "DSCF0001.RAF.rrdata");
        let copy_a = dev(
            Engine::RapidRaw,
            Copy::Virtual("c33b94".into()),
            "DSCF0001.RAF.c33b94.rrdata",
        );
        let copy_b = dev(
            Engine::RapidRaw,
            Copy::Virtual("0a1b".into()),
            "DSCF0001.RAF.0a1b.rrdata",
        );
        set_for(
            &photo,
            &[
                main_dt.clone(),
                clone.clone(),
                main_rr.clone(),
                copy_a.clone(),
                copy_b.clone(),
            ],
        );
        // Nommés comme leur logiciel nomme ses exports.
        assert_eq!(export_name(&photo), "DSCF0001");
        assert_eq!(export_name(&main_dt.path()), "DSCF0001");
        assert_eq!(export_name(&clone.path()), "DSCF0001_02");
        assert_eq!(export_name(&main_rr.path()), "DSCF0001");
        assert_eq!(export_name(&copy_a.path()), "DSCF0001_VC01");
        assert_eq!(export_name(&copy_b.path()), "DSCF0001_VC02");
        // Chaque développement est rendu par son logiciel, s'il est là.
        let dt = Darktable {
            cli: Cli::native(dir.path().join("darktable-cli")),
            config_dir: dir.path().join("dt"),
            high_quality: true,
            resources: String::new(),
        };
        let rr = RapidRaw {
            cli: Cli::native(dir.path().join("rapidraw")),
            work_dir: dir.path().join("rr"),
        };
        let raws = vec![photo.clone(), clone.path(), copy_a.path(), main_rr.path()];
        let both = Renderers::new(Renderer::Darktable(&dt))
            .rapidraw(Some(&rr))
            .split(&raws);
        assert_eq!(both.rapidraw, [copy_a.path(), main_rr.path()]);
        assert!(
            both.darktable.is_empty(),
            "darktable prend ses clones avec les photos"
        );
        assert_eq!(both.photos, [photo.clone(), clone.path()]);
        let local = Renderers::new(Renderer::Local(Local::LibRaw))
            .darktable(Some(&dt))
            .split(&raws);
        assert_eq!(local.darktable, [clone.path()]);
        assert_eq!(
            local.photos,
            [photo.clone(), copy_a.path(), main_rr.path()],
            "sans RapidRAW, ses développements sont exportés comme leur photo"
        );
        let none = Renderers::new(Renderer::Local(Local::LibRaw)).split(&raws);
        assert_eq!(none.photos, raws);
        let rapid = Renderers::new(Renderer::RapidRaw(&rr)).split(&raws);
        assert_eq!(rapid.rapidraw, [copy_a.path(), main_rr.path()]);
        assert_eq!(rapid.photos, [photo.clone(), clone.path()]);
    }

    /// Un faux `rawtherapee-cli` / `ART-cli` (script) : il copie `tiff` dans le dossier
    /// `-o` (`<nom>.tif`), après avoir vérifié qu'on lui demande un TIFF 16 bits.
    #[cfg(unix)]
    fn fake_profile_tool(dir: &Path, engine: Engine, tiff: &Path) -> ProfileTool {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join(format!("{}-cli", engine.id()));
        let body = format!(
            "#!/bin/sh\n[ \"$1\" = -o ] || exit 2\n[ \"$3\" = -p ] || exit 3\n[ -f \"$4\" ] || exit 4\n[ \"$5\" = -t ] || exit 5\n[ \"$6\" = -b16 ] || exit 6\n[ \"$8\" = -c ] || exit 8\n[ -f \"$9\" ] || exit 9\ncp '{}' \"$2/photo.tif\"\n",
            tiff.display()
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        ProfileTool {
            engine,
            cli: crate::develop::Cli::native(script),
            work_dir: dir.join(format!("work-{}", engine.id())),
        }
    }

    #[test]
    #[cfg(unix)]
    fn the_development_of_a_jpeg_is_exported_by_its_software() {
        // Retour du 29/12/2026 : un JPEG développé dans darktable (noir et blanc) était
        // exporté tel qu'à l'origine, en couleur. Son développement est un rendu.
        let dir = tempfile::tempdir().unwrap();
        let tiff = dir.path().join("rendu.tif");
        image::ImageBuffer::<image::Rgb<u16>, _>::from_pixel(
            400,
            300,
            image::Rgb([30000, 30000, 30000]),
        )
        .save(&tiff)
        .unwrap();
        let photo = dir.path().join("couleur.jpg");
        image::RgbImage::from_pixel(40, 30, image::Rgb([200, 60, 20]))
            .save(&photo)
            .unwrap();
        let engine = Engine::RawTherapee;
        let sidecar = crate::pp3::path(&photo, engine.profile_extension().unwrap());
        std::fs::write(&sidecar, "[Exposure]\nCompensation=1\n").unwrap();
        let development = crate::developments::Development {
            engine,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar,
        };
        crate::developments::set_for(&photo, std::slice::from_ref(&development));
        // Le développement est un rendu, la photo une image déjà développée.
        let batch = Batch::new(&[development.path(), photo.clone()], false);
        assert_eq!(batch.raws, [development.path()]);
        assert_eq!(batch.flats, std::slice::from_ref(&photo));
        assert!(batch.paired.is_empty());
        let batch = Batch::new(&[development.path()], false);
        assert_eq!(batch.kind(false), Kind::Raw);
        let tool = fake_profile_tool(dir.path(), engine, &tiff);
        let renderers = Renderers::new(Renderer::Local(Local::LibRaw)).profile_tool(Some(&tool));
        let profile = Profiles::default().get("web").unwrap().clone();
        let folder = dir.path().join("out").display().to_string();
        let report = run(
            &batch,
            renderers,
            &Request::new(&profile, &folder),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.written.len(), 1);
        assert_eq!(report.passthrough, 0);
        let img = image::open(&report.written[0]).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (400, 300), "le rendu du logiciel");
        let p = img.get_pixel(200, 150);
        assert!(p[0].abs_diff(p[1]) < 4 && p[1].abs_diff(p[2]) < 4, "{p:?}");
        crate::developments::set_for(&photo, &[]);
    }

    #[test]
    #[cfg(unix)]
    fn rawtherapee_and_art_developments_are_exported_by_their_software() {
        // GROS bug du 07/11/2026 : un développement RawTherapee ou ART partait comme sa
        // photo (rendu LibRaw), sans son développement. Il est rendu par son logiciel, en
        // pleine résolution (TIFF 16 bits), puis fini comme les autres exports.
        let dir = tempfile::tempdir().unwrap();
        let tiff = dir.path().join("rendu.tif");
        image::ImageBuffer::<image::Rgb<u16>, _>::from_pixel(
            400,
            300,
            image::Rgb([40000, 20000, 10000]),
        )
        .save(&tiff)
        .unwrap();
        for engine in [Engine::RawTherapee, Engine::Art] {
            let photo = dir.path().join(format!("{}.RAF", engine.id()));
            std::fs::write(&photo, b"raw").unwrap();
            let sidecar = crate::pp3::path(&photo, engine.profile_extension().unwrap());
            std::fs::write(&sidecar, "[Exposure]\nCompensation=1\n").unwrap();
            let development = crate::developments::Development {
                engine,
                copy: crate::developments::Copy::Main,
                photo: photo.clone(),
                sidecar: sidecar.clone(),
            };
            crate::developments::set_for(&photo, std::slice::from_ref(&development));
            let tool = fake_profile_tool(dir.path(), engine, &tiff);
            // Le développement va à son logiciel, la photo à `photos`.
            let renderers =
                Renderers::new(Renderer::Local(Local::LibRaw)).profile_tool(Some(&tool));
            let raws = [development.path(), photo.clone()];
            let split = renderers.split(&raws);
            assert_eq!(split.profiles, [(engine, development.path())]);
            assert_eq!(split.photos, std::slice::from_ref(&photo));
            // L'export : le rendu du logiciel, à sa pleine taille.
            let profile = Profiles::default().get("web").unwrap().clone();
            let folder = dir.path().join(format!("out-{}", engine.id()));
            let folder = folder.display().to_string();
            let batch = Batch::new(&[development.path()], false);
            let report = run(
                &batch,
                renderers,
                &Request::new(&profile, &folder),
                "-camera",
                &AtomicBool::new(false),
                |_, _, _| {},
            )
            .unwrap();
            assert!(report.errors.is_empty(), "{:?}", report.errors);
            assert_eq!(report.written.len(), 1);
            let img = image::open(&report.written[0]).unwrap().to_rgb8();
            assert_eq!(img.dimensions(), (400, 300), "pleine résolution");
            let p = img.get_pixel(200, 150);
            assert!(p[0] > p[1] && p[1] > p[2], "le rendu du logiciel : {p:?}");
            crate::developments::set_for(&photo, &[]);
        }
    }

    #[test]
    #[cfg(unix)]
    fn greycard_developments_are_exported_by_greycard() {
        // 05/12/2026 (#624) : un développement Greycard est rendu par Greycard en TIFF
        // 16 bits pleine taille (`greycard export <photo> <x.tif>`, sans `--long-edge`), sur
        // une copie de travail avec son `.gcd`, puis fini comme les autres exports.
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let tiff = dir.path().join("rendu.tif");
        image::ImageBuffer::<image::Rgb<u16>, _>::from_pixel(
            400,
            300,
            image::Rgb([40000, 20000, 10000]),
        )
        .save(&tiff)
        .unwrap();
        let photo = dir.path().join("DSCF7115.RAF");
        std::fs::write(&photo, b"raw").unwrap();
        let [sidecar, _] = crate::gcd::paths(&photo);
        std::fs::write(
            &sidecar,
            r#"{"floors":{"read":10,"write":10},"current":{"light":{"exposure":1.0}}}"#,
        )
        .unwrap();
        let development = crate::developments::Development {
            engine: Engine::Greycard,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::set_for(&photo, std::slice::from_ref(&development));
        // Le faux Greycard : `export <photo> <sortie.tif> --on-exists overwrite`, le `.gcd`
        // à côté de la photo de travail.
        let script = dir.path().join("greycard");
        let body = format!(
            "#!/bin/sh\n[ \"$1\" = export ] || exit 11\n[ -f \"$2.gcd\" ] || exit 12\ncase \"$3\" in *.tif) ;; *) exit 13 ;; esac\n[ \"$4\" = --on-exists ] || exit 14\ncp '{}' \"$3\"\n",
            tiff.display()
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let gc = crate::develop::Greycard {
            cli: crate::develop::Cli::native(script),
            work_dir: dir.path().join("work"),
        };
        let renderers = Renderers::new(Renderer::Local(Local::LibRaw)).greycard(Some(&gc));
        let raws = [development.path(), photo.clone()];
        let split = renderers.split(&raws);
        assert_eq!(split.greycard, [development.path()]);
        assert_eq!(split.photos, std::slice::from_ref(&photo));
        let profile = Profiles::default().get("web").unwrap().clone();
        let folder = dir.path().join("out").display().to_string();
        let batch = Batch::new(&[development.path()], false);
        let report = run(
            &batch,
            renderers,
            &Request::new(&profile, &folder),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.written.len(), 1);
        let img = image::open(&report.written[0]).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (400, 300), "pleine résolution");
        let p = img.get_pixel(200, 150);
        assert!(p[0] > p[1] && p[1] > p[2], "le rendu de Greycard : {p:?}");
        // Le `.gcd` intact, rien de laissé dans le dossier de travail.
        assert!(
            std::fs::read_to_string(&sidecar)
                .unwrap()
                .contains("exposure")
        );
        let left: Vec<_> = std::fs::read_dir(dir.path().join("work"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, [std::ffi::OsString::from("settings")], "{left:?}");
        crate::developments::set_for(&photo, &[]);
    }

    #[test]
    #[cfg(unix)]
    fn a_greycard_version_is_exported_under_its_name() {
        // 05/12/2026 : une version rendue par `--version-name`, un nom propre posé sur la
        // copie de travail (deux versions peuvent porter le même) ; nommée comme Greycard
        // nomme ses exports (`photo-Warm`).
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let tiff = dir.path().join("rendu.tif");
        image::ImageBuffer::<image::Rgb<u16>, _>::from_pixel(
            40,
            30,
            image::Rgb([40000, 20000, 10000]),
        )
        .save(&tiff)
        .unwrap();
        let photo = dir.path().join("DSCF7116.RAF");
        std::fs::write(&photo, b"raw").unwrap();
        let [sidecar, _] = crate::gcd::paths(&photo);
        let gcd = r#"{"floors":{"read":10,"write":10},"versions":[{"id":"0123456789abcdef","name":"Warm","made":1,"line":{"current":{"light":{"exposure":1.0}}}}]}"#;
        std::fs::write(&sidecar, gcd).unwrap();
        let names = vec!["DSCF7116.RAF.gcd".to_string()];
        let found = crate::developments::find(
            &photo,
            &names,
            &|_| false,
            &|_| false,
            &|_| false,
            &|_| false,
            &|g| crate::gcd::file_lines(g),
        );
        assert_eq!(found.len(), 1, "l'original n'est pas retouché");
        crate::developments::set_for(&photo, &found);
        let version = found[0].path();
        assert_eq!(export_name(&version), "DSCF7116-Warm");
        let script = dir.path().join("greycard");
        let body = format!(
            "#!/bin/sh\n[ \"$6\" = --version-name ] || exit 16\n[ \"$7\" = tri-version-0123456789abcdef ] || exit 17\ngrep -q '\"tri-version-0123456789abcdef\"' \"$2.gcd\" || exit 18\ncp '{}' \"$3\"\n",
            tiff.display()
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let gc = crate::develop::Greycard {
            cli: crate::develop::Cli::native(script),
            work_dir: dir.path().join("work"),
        };
        let profile = Profiles::default().get("web").unwrap().clone();
        let folder = dir.path().join("out").display().to_string();
        let report = run(
            &Batch::new(std::slice::from_ref(&version), false),
            Renderers::new(Renderer::Local(Local::LibRaw)).greycard(Some(&gc)),
            &Request::new(&profile, &folder),
            "-camera",
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(
            report.written[0].file_stem().unwrap(),
            "DSCF7116-Warm",
            "{:?}",
            report.written
        );
        assert_eq!(
            std::fs::read_to_string(&sidecar).unwrap(),
            gcd,
            ".gcd intact"
        );
        crate::developments::set_for(&photo, &[]);
    }

    /// Export réel par RawTherapee : `TRI_TEST_RAW` et `rawtherapee-cli` installé. Le RAW
    /// est copié dans un dossier temporaire, avec un profil qui éclaircit d'un IL.
    #[test]
    #[ignore]
    fn rawtherapee_exports_a_development_in_full_resolution() {
        let Some(raw) = std::env::var_os("TRI_TEST_RAW").map(PathBuf::from) else {
            return;
        };
        let Some(cli) = crate::develop::find_profile_cli(Engine::RawTherapee, "auto") else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join(raw.file_name().unwrap());
        std::fs::copy(&raw, &photo).unwrap();
        let sidecar = crate::pp3::path(&photo, "pp3");
        std::fs::write(&sidecar, "[Exposure]\nCompensation=1\n").unwrap();
        let development = crate::developments::Development {
            engine: Engine::RawTherapee,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar,
        };
        crate::developments::set_for(&photo, std::slice::from_ref(&development));
        let tool = ProfileTool {
            engine: Engine::RawTherapee,
            cli,
            work_dir: dir.path().join("work"),
        };
        let mut profile = Profiles::default().get("web").unwrap().clone();
        profile.max_side = 0;
        let folder = dir.path().join("out").display().to_string();
        let report = export_profile_tool(
            &tool,
            &[development.path()],
            &Request::new(&profile, &folder),
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        crate::developments::set_for(&photo, &[]);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let img = image::open(&report.written[0]).unwrap();
        let long = img.width().max(img.height());
        eprintln!("export RawTherapee : {} × {}", img.width(), img.height());
        assert!(long > 4000, "pleine résolution, pas l'aperçu : {long}");
    }

    /// Export réel par RapidRAW : `TRI_TEST_RAW` et RapidRAW installé (interface fermée).
    #[test]
    #[ignore]
    fn rapidraw_exports_a_raw_reduced_to_the_profile() {
        let Some(raw) = std::env::var_os("TRI_TEST_RAW").map(PathBuf::from) else {
            return;
        };
        let Some(cli) = crate::develop::find_rapidraw("auto") else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let rr = RapidRaw {
            cli,
            work_dir: dir.path().join("work"),
        };
        let profile = Profile {
            max_side: 600,
            ..Profiles::default().get("web").unwrap().clone()
        };
        let folder = dir.path().join("out").display().to_string();
        let report = export_rapidraw(
            &rr,
            std::slice::from_ref(&raw),
            &Request::new(&profile, &folder),
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(report.written.len(), 1);
        let out = &report.written[0];
        let stem = raw.file_stem().unwrap().to_string_lossy();
        assert!(
            out.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&*stem),
            "{out:?}"
        );
        let img = image::open(out).unwrap();
        assert_eq!(img.width().max(img.height()), 600);
        assert!(
            std::fs::read_dir(dir.path().join("work")).map_or(true, |d| d.count() == 0),
            "fichiers temporaires effacés"
        );
    }

    #[test]
    fn a_pairs_jpeg_is_not_exported_twice() {
        let images: Vec<PathBuf> = [
            "a/DSCF1.RAF",
            "a/DSCF1.JPG",
            "a/DSCF2.JPG",
            "b/DSCF1.JPG",
            "a/DSCF1.RAF",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        assert_eq!(
            sources(&images),
            ["a/DSCF1.RAF", "a/DSCF2.JPG", "b/DSCF1.JPG"].map(PathBuf::from)
        );
    }

    #[test]
    fn the_file_name_is_a_template() {
        // #485 : les champs du renommage par lot ; `{name}` est le nom d'export.
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("séance_été/DSCF0001.RAF");
        assert_eq!(name_of("{name}", &image, 1).unwrap(), "DSCF0001");
        assert_eq!(
            name_of("", &image, 1).unwrap(),
            "DSCF0001",
            "vide : {{name}}"
        );
        assert_eq!(name_of("{name}-web", &image, 1).unwrap(), "DSCF0001-web");
        assert_eq!(
            name_of("{folder}_{n:3}", &image, 7).unwrap(),
            "séance_été_007"
        );
        // Un caractère interdit vient d'un champ ou du texte : remplacé.
        assert_eq!(name_of("{name}:a/b", &image, 1).unwrap(), "DSCF0001_a_b");
        // `{source}` est un dossier ; champ inconnu refusé ; date absente : l'image échoue.
        assert!(check_name("{source}_{name}").is_err());
        assert!(check_name("{nom}").is_err());
        assert!(check_name("{date}_{n}").is_ok());
        assert!(name_of("{date}", &image, 1).is_err(), "fichier illisible");
    }

    #[test]
    fn the_former_suffix_folds_into_the_file_name() {
        #[derive(Deserialize)]
        struct S {
            p: Profiles,
        }
        let read = |text: &str| toml::from_str::<S>(text).unwrap().p;
        let p = read("[p.web]\nsuffix = \"-web\"\n");
        assert_eq!(p.get("web").unwrap().file_name, "{name}-web");
        let p = read("[p.web]\nfile_name = \"{date}\"\nsuffix = \"-x\"\n");
        assert_eq!(p.get("web").unwrap().file_name, "{date}-x");
        assert_eq!(Profiles::default().get("edit").unwrap().file_name, NAME);
        // Un gabarit invalide est refusé à la lecture, comme toute valeur invalide.
        assert!(toml::from_str::<S>("[p.web]\nfile_name = \"{source}\"\n").is_err());
    }

    #[test]
    fn the_counter_follows_the_export_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut images = Vec::new();
        for name in ["b.png", "a.png"] {
            let path = dir.path().join(name);
            image::RgbImage::from_pixel(8, 8, image::Rgb([9, 9, 9]))
                .save(&path)
                .unwrap();
            images.push(path);
        }
        let profile = Profile {
            file_name: "web_{n:2}".into(),
            ..Profile::base("t")
        };
        let report = export_libraw(
            &images,
            &Request::new(&profile, "out").order(&images),
            Local::LibRaw,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        let names: Vec<String> = report
            .written
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["web_01.jpg", "web_02.jpg"],
            "b puis a : l'ordre donné"
        );
        // Pour une fois, un autre gabarit que celui du profil.
        let again = export_libraw(
            &images[..1],
            &Request::new(&profile, "out").name("{name}-{n}"),
            Local::LibRaw,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert!(
            again.written[0].ends_with("out/b-1.jpg"),
            "{:?}",
            again.written
        );
    }

    #[test]
    fn darktable_files_are_renamed_after_the_export() {
        // Un gabarit avec d'autres champs que `{name}` : darktable écrit sous le nom de
        // l'image, tri renomme ensuite, sans écraser.
        let dir = tempfile::tempdir().unwrap();
        let images: Vec<PathBuf> = ["A.RAF", "B.RAF"]
            .iter()
            .map(|n| dir.path().join(n))
            .collect();
        let out = dir.path().join("export");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("web_02.jpg"), b"pris").unwrap();
        let mut report = Report::default();
        for name in ["B.jpg", "A.jpg"] {
            std::fs::write(out.join(name), name).unwrap();
            report.written.push(out.join(name));
        }
        let profile = Profile {
            file_name: "web_{n:2}".into(),
            ..Profile::base("t")
        };
        let req = Request::new(&profile, "export").order(&images);
        let group: Vec<&PathBuf> = images.iter().collect();
        rename_written(&mut report, 0, &group, &req);
        assert_eq!(
            report.written,
            [out.join("web_02_01.jpg"), out.join("web_01.jpg")],
            "B est la 2e, son nom était pris"
        );
        assert_eq!(std::fs::read(out.join("web_01.jpg")).unwrap(), b"A.jpg");
        assert_eq!(std::fs::read(out.join("web_02.jpg")).unwrap(), b"pris");
    }

    #[test]
    fn the_folder_is_a_template_with_the_source_folder() {
        // #480 : `{source}` explicite ; un ancien dossier relatif vaut `{source}/…`.
        let image = Path::new("/photos/2026-11-14_séance été/DSCF0001.RAF");
        let source = Path::new("/photos/2026-11-14_séance été");
        assert_eq!(folder_template("export"), "{source}/export");
        assert_eq!(folder_template(""), "{source}");
        assert_eq!(folder_template("."), "{source}");
        assert_eq!(folder_template("{source}/web"), "{source}/web");
        assert_eq!(folder_template("~/Web"), "~/Web");
        assert_eq!(folder_for("export", image), source.join("export"));
        assert_eq!(folder_for("{source}/export", image), source.join("export"));
        assert_eq!(folder_for("", image), source);
        assert_eq!(
            folder_for("{source}/{folder_short}", image),
            source.join("séance_été"),
            "champs de tri::naming"
        );
        assert_eq!(
            output_pattern(&source.join("web"), "{name}-web"),
            Some(source.join("web/$(FILE_NAME)-web"))
        );
        assert_eq!(
            output_pattern(&source.join("web"), ""),
            Some(source.join("web/$(FILE_NAME)"))
        );
        assert_eq!(
            output_pattern(&source.join("web"), "{date}_{name}"),
            None,
            "autre champ : renommé après darktable"
        );
        // Ni compteur, ni champ inconnu ; un champ sans valeur échoue pour l'image.
        assert!(check_folder("{source}/{n}").is_err());
        assert!(check_folder("~/{dat}").is_err());
        assert!(
            folder_of("~/{date}", image).is_err(),
            "pas de date sans le fichier"
        );
        #[cfg(not(windows))]
        {
            assert_eq!(folder_for("/exports", image), Path::new("/exports"));
            assert_eq!(
                folder_for("/exports/{folder_short}", image),
                Path::new("/exports/séance_été")
            );
            assert_eq!(
                folder_for("/{folder}", image),
                Path::new("/2026-11-14_séance_été"),
                "le dossier en entier"
            );
            let home = crate::settings::expand_home("~");
            assert_eq!(folder_for("~/Exports", image), home.join("Exports"));
        }
        // Dossier propre à chaque profil, complété comme les autres clés.
        #[derive(Deserialize)]
        struct S {
            export: ExportSettings,
        }
        let s: S = toml::from_str("[export.profiles.web]\nfolder = \"~/Web\"\n").unwrap();
        assert_eq!(s.export.profiles.get("web").unwrap().folder, "~/Web");
        assert_eq!(
            s.export.profiles.get("edit").unwrap().folder,
            "{source}/export"
        );
    }

    #[test]
    fn darktable_progress_lines_are_read() {
        let line = "    18.2887 [export_job] exported to `/tmp/out/DSCF0331.tif'";
        assert_eq!(
            exported_path(line),
            Some(PathBuf::from("/tmp/out/DSCF0331.tif"))
        );
        assert_eq!(exported_path("[export] creating pixelpipe"), None);
    }

    #[test]
    fn without_darktable_most_profiles_still_work() {
        let p = Profiles::default();
        assert!(
            libraw_check(p.get("edit").unwrap(), Local::LibRaw).is_ok(),
            "Retouche"
        );
        assert!(
            libraw_check(p.get("web").unwrap(), Local::LibRaw).is_ok(),
            "Web"
        );
        let p3 = Profile {
            color: "display-p3".into(),
            ..Profile::base("p3")
        };
        assert!(libraw_check(&p3, Local::LibRaw).unwrap_err().contains("p3"));
        let float = Profile {
            format: Format::Tiff,
            bits: 32,
            color: "prophoto".into(),
            ..Profile::base("f32")
        };
        assert!(libraw_check(&float, Local::LibRaw).is_err());
        // JPEG boîtier : converti au besoin (Web comme Retouche).
        assert!(libraw_check(p.get("web").unwrap(), Local::Embedded).is_ok());
        assert!(libraw_check(p.get("edit").unwrap(), Local::Embedded).is_ok());
        for color in ["", "srgb", "adobergb", "prophoto", "rec709", "rec2020"] {
            let (_, icc) = libraw_space(color).unwrap();
            assert!(icc.encode().is_ok(), "{color}");
        }
    }

    #[test]
    fn nothing_is_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let first = unique_path(dir.path(), "DSCF0001-web", "jpg");
        assert_eq!(first, dir.path().join("DSCF0001-web.jpg"));
        std::fs::write(&first, b"x").unwrap();
        let second = unique_path(dir.path(), "DSCF0001-web", "jpg");
        assert_eq!(second, dir.path().join("DSCF0001-web_01.jpg"));
    }

    /// Une version en deux morceaux (13/11/2026) : deux fichiers numérotés, de même
    /// taille, côte à côte dans l'image, chacun réduit au côté maximal du profil.
    #[test]
    fn a_version_in_tiles_is_exported_one_file_per_tile() {
        use crate::versions::{Frame, Ratio, Rect, Tiles};
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.png");
        // Moitié gauche rouge, moitié droite bleue : chaque morceau garde la sienne.
        image::RgbImage::from_fn(601, 400, |x, _| {
            if x < 300 {
                image::Rgb([255, 0, 0])
            } else {
                image::Rgb([0, 0, 255])
            }
        })
        .save(&src)
        .unwrap();
        let frame = Frame {
            ratio: Ratio::Fixed(4, 5),
            tiles: Tiles::strip(2),
        };
        let cut = Cut {
            crop: Rect::fit(frame, 601.0 / 400.0),
            name: "Pano".into(),
            tiles: frame.tiles,
        };
        let profile = Profile {
            format: Format::Png,
            bits: 8,
            max_side: 100,
            ..Profile::base("t")
        };
        let mut steps = Vec::new();
        let report = export_libraw(
            std::slice::from_ref(&src),
            &Request::new(&profile, "export").cut(Some(&cut)),
            Local::LibRaw,
            &AtomicBool::new(false),
            |done, total, _| steps.push((done, total)),
        )
        .unwrap();
        assert_eq!(report.failed, 0, "{:?}", report.errors);
        assert_eq!(steps, [(1, 1)], "une image faite, pas deux");
        let names: Vec<_> = report
            .written
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["photo-Pano_1.png", "photo-Pano_2.png"]);
        for (out, colour) in report.written.iter().zip([[255, 0, 0], [0, 0, 255]]) {
            let img = image::open(out).unwrap().to_rgb8();
            assert_eq!(img.dimensions(), (80, 100), "un 4:5 réduit à 100 px");
            assert_eq!(img.get_pixel(40, 50).0, colour);
        }
    }

    #[test]
    fn a_flat_image_is_exported_with_its_icc_profile() {
        use image::ImageDecoder;
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.png");
        image::RgbImage::from_pixel(300, 200, image::Rgb([200, 100, 50]))
            .save(&src)
            .unwrap();
        for (format, bits, ext) in [
            (Format::Jpeg, 8, "jpg"),
            (Format::Tiff, 16, "tif"),
            (Format::Png, 16, "png"),
        ] {
            let profile = Profile {
                format,
                bits,
                max_side: 150,
                file_name: "{name}-test".into(),
                ..Profile::base("t")
            };
            let report = export_libraw(
                std::slice::from_ref(&src),
                &Request::new(&profile, "export"),
                Local::LibRaw,
                &AtomicBool::new(false),
                |_, _, _| {},
            )
            .unwrap();
            assert_eq!(report.failed, 0, "{:?}", report.errors);
            let out = &report.written[0];
            assert_eq!(*out, dir.path().join(format!("export/photo-test.{ext}")));
            let reader = image::ImageReader::open(out)
                .unwrap()
                .with_guessed_format()
                .unwrap();
            let mut decoder = reader.into_decoder().unwrap();
            assert_eq!(decoder.dimensions(), (150, 100), "{ext}");
            assert!(
                decoder.icc_profile().unwrap().is_some(),
                "profil ICC dans le {ext}"
            );
            let depth = decoder.color_type().bits_per_pixel() / 3;
            assert_eq!(depth, u16::from(bits), "{ext}");
        }
        // Une image plate (sans profil : sRGB) vers ProPhoto : convertie, profil intégré.
        let prophoto = Profile {
            format: Format::Tiff,
            bits: 16,
            color: "prophoto".into(),
            ..Profile::base("pp")
        };
        let report = export_libraw(
            &[src],
            &Request::new(&prophoto, "export"),
            Local::LibRaw,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(report.failed, 0, "{:?}", report.errors);
        let mut decoder = image::ImageReader::open(&report.written[0])
            .unwrap()
            .with_guessed_format()
            .unwrap()
            .into_decoder()
            .unwrap();
        let icc = decoder.icc_profile().unwrap().unwrap();
        let wide: Vec<u8> = b"ProPhoto".iter().flat_map(|&b| [0, b]).collect();
        let named = icc.windows(8).any(|w| w == b"ProPhoto")
            || icc.windows(16).any(|w| w == wide.as_slice());
        assert!(named, "profil ProPhoto");
    }

    /// Les réglages de visualisation suivent à l'export (13/11/2026) : l'image exportée
    /// est celle qu'on regarde ; pas de copie sans recompression d'une image réglée, sauf
    /// le « JPEG tel quel », copie pure.
    #[test]
    fn adjustments_follow_the_export_but_not_an_as_is_copy() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.jpg");
        image::RgbImage::from_pixel(60, 40, image::Rgb([100, 100, 100]))
            .save(&src)
            .unwrap();
        let original = std::fs::read(&src).unwrap();
        let mut layers = crate::adjust::Layers::default();
        layers.correction.exposure = 1.0;
        crate::adjust::write(&src, Some(&layers), crate::xmp::Convention::Darktable).unwrap();
        let cancel = AtomicBool::new(false);
        let run = |p: &Profile, folder: &str| {
            let report = export_libraw(
                std::slice::from_ref(&src),
                &Request::new(p, folder),
                Local::Embedded,
                &cancel,
                |_, _, _| {},
            )
            .unwrap();
            assert_eq!(report.failed, 0, "{:?}", report.errors);
            report
        };
        let web = Profile {
            passthrough: true,
            ..Profile::base("web")
        };
        let report = run(&web, "web");
        assert_eq!(report.passthrough, 0, "réglée : réencodée");
        let out = image::open(&report.written[0]).unwrap().to_rgb8();
        let v = out.get_pixel(30, 20).0[0];
        assert!(v > 125, "+1 IL : plus clair ({v})");
        // En 16 bits ProPhoto aussi (conversion après les réglages).
        let prophoto = Profile {
            format: Format::Tiff,
            bits: 16,
            color: "prophoto".into(),
            ..Profile::base("pp")
        };
        let report = run(&prophoto, "pp");
        let tiff = image::open(&report.written[0]).unwrap().to_rgb16();
        let plain = {
            crate::adjust::write(&src, None, crate::xmp::Convention::Darktable).unwrap();
            let report = run(&prophoto, "pp-plain");
            crate::adjust::write(&src, Some(&layers), crate::xmp::Convention::Darktable).unwrap();
            image::open(&report.written[0]).unwrap().to_rgb16()
        };
        assert!(tiff.get_pixel(30, 20).0[1] > plain.get_pixel(30, 20).0[1]);
        // « JPEG tel quel » : copie pure, réglages ou non.
        let as_is = Profile {
            passthrough: true,
            color: String::new(),
            max_side: 0,
            sharpen: Sharpen::None,
            format: Format::Jpeg,
            ..Profile::base("asis")
        };
        assert!(as_is.is_as_is());
        let report = run(&as_is, "asis");
        assert_eq!(std::fs::read(&report.written[0]).unwrap(), original);
    }

    /// Les espaces linéaires le sont vraiment : un gris sRGB 0,5 converti vers Linear
    /// Rec709 donne 0,214 (l'étiquette CICP du profil sRGB l'emportait sur les courbes).
    #[test]
    fn linear_export_spaces_are_linear() {
        for color in ["rec709", "rec2020", "prophoto"] {
            let (_, target) = libraw_space(color).expect(color);
            let t = moxcms::ColorProfile::new_srgb()
                .create_transform_f32(
                    moxcms::Layout::Rgb,
                    &target,
                    moxcms::Layout::Rgb,
                    moxcms::TransformOptions::default(),
                )
                .unwrap();
            let mut out = [0f32; 3];
            t.transform(&[0.5, 0.5, 0.5], &mut out).unwrap();
            assert!((out[1] - 0.214).abs() < 0.01, "{color} : {out:?}");
        }
    }

    #[test]
    fn a_jpeg_is_copied_untouched_unless_it_must_shrink() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.jpg");
        image::RgbImage::from_pixel(300, 200, image::Rgb([200, 100, 50]))
            .save(&src)
            .unwrap();
        let original = std::fs::read(&src).unwrap();
        let profile = |max_side| Profile {
            passthrough: true,
            max_side,
            ..Profile::base("web")
        };
        let cancel = AtomicBool::new(false);
        let run = |p: &Profile| {
            export_libraw(
                std::slice::from_ref(&src),
                &Request::new(p, "out"),
                Local::Embedded,
                &cancel,
                |_, _, _| {},
            )
            .unwrap()
        };
        // Assez petite : copiée octet par octet.
        let report = run(&profile(2048));
        assert_eq!(report.passthrough, 1);
        assert_eq!(std::fs::read(&report.written[0]).unwrap(), original);
        // « JPEG tel quel » (profil fourni) : copie pure et simple, rien de touché.
        let asis = Profiles::default().get("asis").unwrap().clone();
        let report = run(&asis);
        assert_eq!(report.passthrough, 1);
        assert_eq!(std::fs::read(&report.written[0]).unwrap(), original);
        std::fs::remove_file(&report.written[0]).unwrap();
        // À réduire : réencodée (pas de copie possible), sans écraser la première.
        let report = run(&profile(150));
        assert_eq!(report.passthrough, 0);
        assert_eq!(report.written[0], dir.path().join("out/photo_01.jpg"));
        assert_eq!(
            image::image_dimensions(&report.written[0]).unwrap(),
            (150, 100)
        );
    }

    #[test]
    fn an_adobe_rgb_jpeg_is_kept_as_is_or_converted_for_the_web() {
        use image::{ImageDecoder, ImageEncoder};
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("boitier.jpg");
        // JPEG Adobe RGB (profil intégré), vert saturé.
        let adobe = moxcms::ColorProfile::new_adobe_rgb().encode().unwrap();
        let pixels = image::RgbImage::from_pixel(64, 48, image::Rgb([20, 220, 40]));
        let mut bytes = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 95);
        enc.set_icc_profile(adobe).unwrap();
        enc.write_image(pixels.as_raw(), 64, 48, image::ExtendedColorType::Rgb8)
            .unwrap();
        std::fs::write(&src, &bytes).unwrap();
        assert_eq!(Origin::of_jpeg(&bytes), Origin::AdobeRgb, "reconnu");
        let profiles = Profiles::default();
        let run = |p: &Profile| {
            export_libraw(
                std::slice::from_ref(&src),
                &Request::new(p, "out"),
                Local::Embedded,
                &AtomicBool::new(false),
                |_, _, _| {},
            )
            .unwrap()
        };
        // « JPEG tel quel » : copie pure et simple, toujours Adobe RGB.
        let asis = run(profiles.get("asis").unwrap());
        assert_eq!(asis.passthrough, 1);
        assert_eq!(std::fs::read(&asis.written[0]).unwrap(), bytes);
        // « Web » (sRGB) : converti, pas copié, profil sRGB.
        let web = run(profiles.get("web").unwrap());
        assert_eq!(web.passthrough, 0, "un autre espace : pas de copie");
        let out = std::fs::read(&web.written[0]).unwrap();
        assert_eq!(Origin::of_jpeg(&out), Origin::Srgb);
        let mut decoder =
            image::codecs::jpeg::JpegDecoder::new(std::io::Cursor::new(&out)).unwrap();
        assert!(decoder.icc_profile().unwrap().is_some());
        // Le vert Adobe RGB, hors du gamut sRGB : sa composante verte reste au maximum,
        // le rouge et le bleu changent (conversion faite).
        let px = image::load_from_memory(&out)
            .unwrap()
            .to_rgb8()
            .get_pixel(32, 24)
            .0;
        assert_ne!(px, [20, 220, 40], "converti : {px:?}");
    }

    /// Version exportée par darktable (rendu TIFF 16 bits temporaire, recadré, puis
    /// profil) : `TRI_TEST_DARKTABLE_RAW`, copié.
    #[test]
    #[ignore]
    fn darktable_exports_a_cropped_version() {
        let cli = crate::develop::find_darktable("auto").expect("darktable installé");
        let original = PathBuf::from(std::env::var("TRI_TEST_DARKTABLE_RAW").expect("RAW de test"));
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let mut name = original.file_name().unwrap().to_os_string();
        name.push(".xmp");
        std::fs::copy(original.with_file_name(&name), raw.with_file_name(&name)).unwrap();
        let dt = Darktable {
            cli,
            config_dir: dir.path().join("cfg"),
            high_quality: true,
            resources: String::new(),
        };
        // Cadre 1:1 calculé sur l'image vue : le développé, recadré dans darktable
        // (2763 × 4912 pour le RAW de test), pas sur l'image entière du capteur.
        let ratio = crate::versions::Ratio::Fixed(1, 1);
        let cut = Cut {
            crop: crate::versions::Rect::fit(ratio, 2763.0 / 4912.0),
            name: "Story".into(),
            tiles: crate::versions::Tiles::ONE,
        };
        let web = Profiles::default().get("web").unwrap().clone();
        let report = export_via_tiff(
            &dt,
            std::slice::from_ref(&raw),
            &Request::new(&web, "export").cut(Some(&cut)),
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        let out = &report.written[0];
        assert_eq!(out.file_name().unwrap(), "DSCF0331-Story.jpg");
        let (w, h) = image::image_dimensions(out).unwrap();
        assert_eq!(w.max(h), 2048, "côté long du profil Web");
        assert!(w.abs_diff(h) <= 2, "carré : {w} × {h}");
        assert!(
            !dt.config_dir
                .join(format!("render-{}", std::process::id()))
                .exists()
        );
    }

    /// Export LibRaw réel : `TRI_TEST_RAW` (RAW hors du dépôt), copié.
    #[test]
    #[ignore]
    fn libraw_exports_a_raw_in_16_bit_prophoto() {
        use image::ImageDecoder;
        let original = PathBuf::from(std::env::var("TRI_TEST_RAW").expect("RAW de test"));
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let profiles = Profiles::default();
        let report = export_libraw(
            &[raw],
            &Request::new(profiles.get("edit").unwrap(), "export"),
            Local::LibRaw,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(report.failed, 0, "{:?}", report.errors);
        let reader = image::ImageReader::open(&report.written[0])
            .unwrap()
            .with_guessed_format()
            .unwrap();
        let mut decoder = reader.into_decoder().unwrap();
        assert_eq!(decoder.color_type(), image::ColorType::Rgb16);
        assert!(decoder.icc_profile().unwrap().is_some());
    }

    /// Export réel : seulement si darktable est installé et `TRI_TEST_DARKTABLE_RAW`
    /// désigne un RAW développé (avec son sidecar), hors du dépôt.
    #[test]
    #[ignore]
    fn darktable_exports_a_tiff_and_a_jpeg() {
        let cli = crate::develop::find_darktable("auto").expect("darktable-cli installé");
        let original = PathBuf::from(std::env::var("TRI_TEST_DARKTABLE_RAW").expect("RAW de test"));
        // Sur une copie : jamais les fichiers de l'utilisateur.
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let mut name = original.file_name().unwrap().to_os_string();
        name.push(".xmp");
        let sidecar = raw.with_file_name(&name);
        std::fs::copy(original.with_file_name(&name), &sidecar).unwrap();
        let before = std::fs::read(&sidecar).unwrap();
        let dt = Darktable {
            cli,
            config_dir: dir.path().join("cfg"),
            high_quality: true,
            resources: String::new(),
        };
        // Dossier du profil (relatif) : `export` à côté de l'image.
        let out = dir.path().join("export");
        let profiles = Profiles::default();
        let cancel = AtomicBool::new(false);
        let mut seen = Vec::new();
        let tiff = export(
            &dt,
            std::slice::from_ref(&raw),
            &Request::new(profiles.get("edit").unwrap(), "export"),
            &cancel,
            |d, t, p| seen.push((d, t, p.to_path_buf())),
        )
        .unwrap();
        assert_eq!(tiff.written.len(), 1);
        assert_eq!(seen.len(), 1, "progression : un fichier");
        assert_eq!(tiff.written[0].extension().unwrap(), "tif");
        assert_eq!(tiff.written[0].parent().unwrap(), out, "à côté de l'image");
        let out_folder = out.display().to_string();
        let web = export(
            &dt,
            &[raw],
            &Request::new(profiles.get("web").unwrap(), &out_folder),
            &cancel,
            |_, _, _| {},
        )
        .unwrap();
        let (w, h) = image::image_dimensions(&web.written[0]).unwrap();
        assert_eq!(w.max(h), 2048);
        assert_eq!(std::fs::read(&sidecar).unwrap(), before, "sidecar intact");
    }
}
