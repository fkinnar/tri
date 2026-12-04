//! Versions d'une photo (décidé le 19/10/2026 avec l'utilisateur) : des **recadrages**
//! (story 9:16, publication 4:5…) gardés comme des *instructions*, jamais comme des copies.
//! Corriger le développement suffit : toutes les versions suivent à l'export.
//!
//! - On recadre **ce qu'on voit** ([`Source`]) : le développé de darktable (par-dessus son
//!   éventuel recadrage), le rendu RAW de LibRaw, ou le JPEG boîtier.
//! - Une version a un nom, un cadre ([`Rect`], en proportions de l'image vue, redressée),
//!   un rapport ([`Ratio`]) et, en option, un profil d'export (qui pré-remplit la boîte).
//! - Un cadre peut être coupé en **morceaux** égaux ([`Tiles`], idée de l'utilisateur du
//!   13/11/2026) : une bande 8:5 coupée en deux 4:5 pour un carrousel Instagram qui fait
//!   défiler le panorama. Le rapport est alors celui d'un morceau ; le cadre entier s'en
//!   déduit ([`Frame`]). Une bande horizontale seulement dans l'interface pour l'instant,
//!   mais la géométrie fait aussi les bandes verticales et les grilles (2 × 2, 3 × 3).
//! - Stockage : le sidecar XMP de la photo, liste `tri:Versions` (un objet JSON par
//!   élément, [`crate::xmp::VERSIONS`]) ; les autres logiciels l'ignorent, rien d'autre
//!   n'est touché. Une version illisible (écrite par une version plus récente de `tri`)
//!   est gardée telle quelle.
//!
//! La géométrie du cadre (rapports, orientation, poignées) est ici, testée sans interface :
//! l'interface ne fait que la dessiner. Voir `doc/en/versions.md`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::xmp::{self, Convention};

/// Image recadrée : celle qu'on regardait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// JPEG boîtier (aperçu embarqué).
    #[default]
    Embedded,
    /// Rendu de base par LibRaw.
    Raw,
    /// Développé par darktable.
    Developed,
}

/// Rapport largeur / hauteur du cadre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    /// Libre.
    Free,
    /// Celui de l'image ; `flipped` : tourné d'un quart (portrait ↔ paysage).
    Original {
        /// Orientation inverse de celle de l'image.
        flipped: bool,
    },
    /// Fixe, `w:h` (4:5 portrait, 5:4 paysage…).
    Fixed(u32, u32),
}

impl Ratio {
    /// Rapports proposés (dans l'ordre des touches 1 à 7), en paysage pour les fixes ;
    /// [`Ratio::rotated`] les met en portrait.
    pub const PRESETS: [Ratio; 7] = [
        Ratio::Free,
        Ratio::Original { flipped: false },
        Ratio::Fixed(1, 1),
        Ratio::Fixed(5, 4),
        Ratio::Fixed(3, 2),
        Ratio::Fixed(16, 9),
        Ratio::Fixed(4, 3),
    ];

    /// Largeur / hauteur en pixels pour une image de rapport `aspect` ; `None` : libre.
    pub fn value(self, aspect: f64) -> Option<f64> {
        match self {
            Ratio::Free => None,
            Ratio::Original { flipped: false } => Some(aspect),
            Ratio::Original { flipped: true } => Some(1.0 / aspect),
            Ratio::Fixed(w, h) => Some(f64::from(w.max(1)) / f64::from(h.max(1))),
        }
    }

    /// Orientation inversée (portrait ↔ paysage) ; libre et 1:1 inchangés.
    pub fn rotated(self) -> Ratio {
        match self {
            Ratio::Free => Ratio::Free,
            Ratio::Original { flipped } => Ratio::Original { flipped: !flipped },
            Ratio::Fixed(w, h) => Ratio::Fixed(h, w),
        }
    }

    /// Même rapport, sans tenir compte de l'orientation (pour allumer le bon bouton).
    pub fn same_shape(self, other: Ratio) -> bool {
        self == other || self == other.rotated()
    }

    /// Libellé : « libre », « original », « 4:5 »… (stocké tel quel dans le XMP).
    pub fn label(self) -> String {
        match self {
            Ratio::Free => "free".into(),
            Ratio::Original { flipped: false } => "original".into(),
            Ratio::Original { flipped: true } => "original-rotated".into(),
            Ratio::Fixed(w, h) => format!("{w}:{h}"),
        }
    }

    /// Un rapport tapé par l'utilisateur (07/11/2026, idée de l'utilisateur : « 17:23 ») :
    /// `l:h`, `l/h`, `lxh` ou `l×h`, avec des décimales au besoin (`1.91:1`, le paysage
    /// d'Instagram), ramené à des entiers simplifiés (191:100). `None` : illisible, nul,
    /// ou plus de mille fois plus long que large.
    pub fn parse_custom(text: &str) -> Option<Ratio> {
        let text = text
            .trim()
            .replace(['/', 'x', 'X', '×'], ":")
            .replace(',', ".");
        let (w, h) = text.split_once(':')?;
        let (w, h): (f64, f64) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
        if !(w > 0.0 && h > 0.0) || w / h > 1000.0 || h / w > 1000.0 {
            return None;
        }
        // Deux décimales au plus, en entiers.
        let (mut a, mut b) = ((w * 100.0).round() as u64, (h * 100.0).round() as u64);
        let gcd = |mut x: u64, mut y: u64| {
            while y != 0 {
                (x, y) = (y, x % y);
            }
            x
        };
        let g = gcd(a, b).max(1);
        (a, b) = (a / g, b / g);
        Some(Ratio::Fixed(u32::try_from(a).ok()?, u32::try_from(b).ok()?))
    }

    /// Lit un libellé de [`Ratio::label`].
    pub fn parse(text: &str) -> Option<Ratio> {
        match text.trim() {
            "free" => Some(Ratio::Free),
            "original" => Some(Ratio::Original { flipped: false }),
            "original-rotated" => Some(Ratio::Original { flipped: true }),
            other => {
                let (w, h) = other.split_once(':')?;
                let (w, h) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
                (w > 0 && h > 0).then_some(Ratio::Fixed(w, h))
            }
        }
    }
}

impl Serialize for Ratio {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.label())
    }
}

impl<'de> Deserialize<'de> for Ratio {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Ratio::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("rapport : {text}")))
    }
}

/// Dallage d'une version : le cadre coupé en `columns` × `rows` morceaux égaux, exportés
/// chacun dans son fichier (`DSCF0001-Pano_1.jpg`, `_2`…), dans l'ordre de lecture (de
/// gauche à droite, puis de haut en bas). 1 × 1 : un seul morceau, le cadre entier.
/// Stocké `[colonnes, lignes]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "[u32; 2]", into = "[u32; 2]")]
pub struct Tiles {
    /// Morceaux côte à côte.
    pub columns: u32,
    /// Morceaux l'un sous l'autre.
    pub rows: u32,
}

impl Default for Tiles {
    fn default() -> Self {
        Tiles::ONE
    }
}

impl From<[u32; 2]> for Tiles {
    fn from([columns, rows]: [u32; 2]) -> Self {
        Tiles {
            columns: columns.clamp(1, Tiles::MAX),
            rows: rows.clamp(1, Tiles::MAX),
        }
    }
}

impl From<Tiles> for [u32; 2] {
    fn from(t: Tiles) -> Self {
        [t.columns, t.rows]
    }
}

impl Tiles {
    /// Un seul morceau : le cadre entier.
    pub const ONE: Tiles = Tiles {
        columns: 1,
        rows: 1,
    };

    /// Le plus de morceaux sur un côté (un carrousel Instagram en prend 20 au plus ; au-delà,
    /// des morceaux trop fins).
    pub const MAX: u32 = 10;

    /// Une bande horizontale de `n` morceaux (le carrousel).
    pub fn strip(n: u32) -> Tiles {
        Tiles::from([n, 1])
    }

    /// Nombre de morceaux.
    pub fn count(self) -> u32 {
        self.columns * self.rows
    }

    /// Un seul morceau (rien à couper).
    pub fn is_one(&self) -> bool {
        self.count() == 1
    }

    /// Les morceaux de `rect`, dans l'ordre de lecture.
    pub fn cells(self, rect: Rect) -> Vec<Rect> {
        let (w, h) = (
            rect.w / f64::from(self.columns),
            rect.h / f64::from(self.rows),
        );
        (0..self.rows)
            .flat_map(|r| (0..self.columns).map(move |c| (c, r)))
            .map(|(c, r)| Rect {
                x: rect.x + w * f64::from(c),
                y: rect.y + h * f64::from(r),
                w,
                h,
            })
            .collect()
    }

    /// Les morceaux d'un cadre en pixels `(x, y, largeur, hauteur)`, tous exactement de la
    /// même taille : le cadre est d'abord ramené à un multiple du nombre de colonnes (de
    /// lignes), les pixels en trop partagés entre les deux bords. Rien à couper : le cadre.
    pub fn pixel_cells(self, (x, y, w, h): (u32, u32, u32, u32)) -> Vec<(u32, u32, u32, u32)> {
        let cw = (w / self.columns).max(1);
        let ch = (h / self.rows).max(1);
        let x0 = x + w.saturating_sub(cw * self.columns) / 2;
        let y0 = y + h.saturating_sub(ch * self.rows) / 2;
        (0..self.rows)
            .flat_map(|r| (0..self.columns).map(move |c| (c, r)))
            .map(|(c, r)| (x0 + cw * c, y0 + ch * r, cw, ch))
            .collect()
    }
}

/// Forme d'un cadre : le rapport d'un morceau et le dallage. C'est elle que la géométrie
/// ([`Rect::fit`], [`Rect::with_ratio`], [`Rect::drag`]) garde ; un [`Ratio`] seul est un
/// cadre d'un seul morceau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Rapport d'un morceau.
    pub ratio: Ratio,
    /// Dallage.
    pub tiles: Tiles,
}

impl From<Ratio> for Frame {
    fn from(ratio: Ratio) -> Self {
        Frame {
            ratio,
            tiles: Tiles::ONE,
        }
    }
}

impl Frame {
    /// Largeur / hauteur en pixels du cadre entier, pour une image de rapport `aspect` ;
    /// `None` : libre (les morceaux se partagent alors un cadre libre).
    pub fn value(self, aspect: f64) -> Option<f64> {
        self.ratio
            .value(aspect)
            .map(|r| r * f64::from(self.tiles.columns) / f64::from(self.tiles.rows))
    }
}

/// Cadre, en proportions de l'image vue (redressée) : origine en haut à gauche, tout entre
/// 0 et 1. Stocké `[x, y, largeur, hauteur]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 4]", into = "[f64; 4]")]
pub struct Rect {
    /// Bord gauche.
    pub x: f64,
    /// Bord haut.
    pub y: f64,
    /// Largeur.
    pub w: f64,
    /// Hauteur.
    pub h: f64,
}

impl From<[f64; 4]> for Rect {
    fn from([x, y, w, h]: [f64; 4]) -> Self {
        Rect { x, y, w, h }.clamped()
    }
}

impl From<Rect> for [f64; 4] {
    fn from(r: Rect) -> Self {
        // Arrondi à 1e-5 : fichier lisible, précision bien au-delà du pixel.
        let round = |v: f64| (v * 1e5).round() / 1e5;
        [round(r.x), round(r.y), round(r.w), round(r.h)]
    }
}

/// Plus petit côté d'un cadre, en proportion de l'image (pour ne pas le perdre).
pub const MIN_SIDE: f64 = 0.02;

impl Rect {
    /// L'image entière.
    pub const FULL: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };

    /// Ramené dans l'image, côtés d'au moins [`MIN_SIDE`].
    pub fn clamped(self) -> Rect {
        let w = self.w.clamp(MIN_SIDE, 1.0);
        let h = self.h.clamp(MIN_SIDE, 1.0);
        Rect {
            x: self.x.clamp(0.0, 1.0 - w),
            y: self.y.clamp(0.0, 1.0 - h),
            w,
            h,
        }
    }

    /// Le plus grand cadre de forme `frame` (un rapport, ou un rapport et des morceaux), centré dans une image de rapport `aspect`
    /// (largeur / hauteur en pixels).
    pub fn fit(frame: impl Into<Frame>, aspect: f64) -> Rect {
        let Some(r) = frame.into().value(aspect) else {
            return Rect::FULL;
        };
        // En proportions, largeur / hauteur = r / aspect.
        let k = r / aspect;
        let (w, h) = if k >= 1.0 { (1.0, 1.0 / k) } else { (k, 1.0) };
        Rect {
            x: (1.0 - w) / 2.0,
            y: (1.0 - h) / 2.0,
            w,
            h,
        }
    }

    /// Le même cadre de forme `frame`, autour du même centre, aussi grand que possible
    /// sans dépasser l'aire actuelle ni l'image (changement de rapport ou d'orientation).
    pub fn with_ratio(self, frame: impl Into<Frame>, aspect: f64) -> Rect {
        let Some(r) = frame.into().value(aspect) else {
            return self;
        };
        let k = r / aspect;
        let area = self.w * self.h;
        let (mut w, mut h) = ((area * k).sqrt(), (area / k).sqrt());
        let fit = (1.0 / w).min(1.0 / h).min(1.0);
        w *= fit;
        h *= fit;
        let (cx, cy) = (self.x + self.w / 2.0, self.y + self.h / 2.0);
        Rect {
            x: cx - w / 2.0,
            y: cy - h / 2.0,
            w,
            h,
        }
        .clamped()
    }

    /// Le plus grand cadre de forme `frame` qui tienne dans l'image, centré autant que
    /// possible sur le centre actuel (changement d'orientation, retour du 28/11/2026 :
    /// garder l'aire réduisait le cadre à chaque quart de tour).
    pub fn largest_around(self, frame: impl Into<Frame>, aspect: f64) -> Rect {
        let fit = Rect::fit(frame, aspect);
        let (cx, cy) = (self.x + self.w / 2.0, self.y + self.h / 2.0);
        Rect {
            x: cx - fit.w / 2.0,
            y: cy - fit.h / 2.0,
            ..fit
        }
        .clamped()
    }

    /// Cadre en pixels (x, y, largeur, hauteur) d'une image de `width` × `height`.
    pub fn pixels(self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let (fw, fh) = (f64::from(width), f64::from(height));
        let x = (self.x * fw).round() as u32;
        let y = (self.y * fh).round() as u32;
        let w = ((self.w * fw).round() as u32).clamp(1, width.saturating_sub(x).max(1));
        let h = ((self.h * fh).round() as u32).clamp(1, height.saturating_sub(y).max(1));
        (
            x.min(width.saturating_sub(1)),
            y.min(height.saturating_sub(1)),
            w,
            h,
        )
    }

    /// Déplace la poignée `handle` de `(dx, dy)` (en proportions), en gardant le rapport
    /// `frame` (image de rapport `aspect`) et le cadre dans l'image. Un angle garde l'angle
    /// opposé fixe ; un côté, le côté opposé (et, rapport fixe, le centre de l'autre axe).
    pub fn drag(
        self,
        handle: Handle,
        dx: f64,
        dy: f64,
        frame: impl Into<Frame>,
        aspect: f64,
    ) -> Rect {
        if handle == Handle::Move {
            return Rect {
                x: self.x + dx,
                y: self.y + dy,
                ..self
            }
            .clamped();
        }
        let (left, top, right, bottom) = (self.x, self.y, self.x + self.w, self.y + self.h);
        let (mut l, mut t, mut r, mut b) = (left, top, right, bottom);
        if handle.left() {
            l = (left + dx).clamp(0.0, right - MIN_SIDE);
        }
        if handle.right() {
            r = (right + dx).clamp(left + MIN_SIDE, 1.0);
        }
        if handle.top() {
            t = (top + dy).clamp(0.0, bottom - MIN_SIDE);
        }
        if handle.bottom() {
            b = (bottom + dy).clamp(top + MIN_SIDE, 1.0);
        }
        let Some(value) = frame.into().value(aspect) else {
            return Rect {
                x: l,
                y: t,
                w: r - l,
                h: b - t,
            }
            .clamped();
        };
        // Rapport fixe : largeur / hauteur en proportions = k.
        let k = value / aspect;
        let (mut w, mut h) = (r - l, b - t);
        let horizontal = handle.left() || handle.right();
        let vertical = handle.top() || handle.bottom();
        if horizontal && vertical {
            // Angle : la dimension la plus tirée commande l'autre.
            if w / k > h {
                h = w / k;
            } else {
                w = h * k;
            }
        } else if horizontal {
            h = w / k;
        } else {
            w = h * k;
        }
        // Place disponible depuis le point fixe.
        let (cx, cy) = (self.x + self.w / 2.0, self.y + self.h / 2.0);
        let max_w = if handle.left() {
            right
        } else if handle.right() {
            1.0 - left
        } else {
            2.0 * cx.min(1.0 - cx)
        };
        let max_h = if handle.top() {
            bottom
        } else if handle.bottom() {
            1.0 - top
        } else {
            2.0 * cy.min(1.0 - cy)
        };
        let fit = (max_w / w).min(max_h / h).min(1.0);
        w = (w * fit).max(MIN_SIDE);
        h = (h * fit).max(MIN_SIDE);
        let x = if handle.left() {
            right - w
        } else if handle.right() {
            left
        } else {
            cx - w / 2.0
        };
        let y = if handle.top() {
            bottom - h
        } else if handle.bottom() {
            top
        } else {
            cy - h / 2.0
        };
        Rect { x, y, w, h }.clamped()
    }
}

/// Partie du cadre qu'on tire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// Tout le cadre (déplacer).
    Move,
    /// Côté haut.
    Top,
    /// Côté bas.
    Bottom,
    /// Côté gauche.
    Left,
    /// Côté droit.
    Right,
    /// Angle haut gauche.
    TopLeft,
    /// Angle haut droit.
    TopRight,
    /// Angle bas gauche.
    BottomLeft,
    /// Angle bas droit.
    BottomRight,
}

impl Handle {
    fn left(self) -> bool {
        matches!(self, Handle::Left | Handle::TopLeft | Handle::BottomLeft)
    }
    fn right(self) -> bool {
        matches!(self, Handle::Right | Handle::TopRight | Handle::BottomRight)
    }
    fn top(self) -> bool {
        matches!(self, Handle::Top | Handle::TopLeft | Handle::TopRight)
    }
    fn bottom(self) -> bool {
        matches!(
            self,
            Handle::Bottom | Handle::BottomLeft | Handle::BottomRight
        )
    }
}

/// Préréglage de recadrage (idée de l'utilisateur, 19/10/2026) : « Story » = 9:16 et le
/// profil d'export Web. On le choisit dans la barre du recadrage, puis on ajuste le cadre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preset {
    /// Identifiant (`[versions.presets.<id>]`).
    pub id: String,
    /// Nom (de la version créée) ; vide : nom traduit des préréglages fournis, sinon
    /// l'identifiant.
    pub name: String,
    /// Rapport, orientation comprise (9:16 : portrait).
    pub ratio: Ratio,
    /// Profil d'export proposé ; vide : aucun.
    pub profile: String,
    /// Morceaux côte à côte (colonnes) ; 1 : pas coupé en largeur.
    pub tiles: u32,
    /// Morceaux l'un sous l'autre (lignes) ; 1 : pas coupé en hauteur.
    pub rows: u32,
}

impl Preset {
    fn new(id: &str, ratio: Ratio, profile: &str) -> Preset {
        Preset {
            id: id.into(),
            name: String::new(),
            ratio,
            profile: profile.into(),
            tiles: 1,
            rows: 1,
        }
    }

    /// Les clés du préréglage telles qu'écrites dans `[versions.presets.<id>]`.
    pub fn entries(&self) -> Vec<(&'static str, crate::config_edit::Value)> {
        use crate::config_edit::Value;
        vec![
            ("name", Value::Str(self.name.clone())),
            ("ratio", Value::Str(self.ratio.label())),
            ("profile", Value::Str(self.profile.clone())),
            ("tiles", Value::Int(i64::from(self.tiles))),
            ("rows", Value::Int(i64::from(self.rows))),
        ]
    }

    /// Les préréglages fournis : story (9:16), publication (4:5) et carrousel (deux 4:5
    /// côte à côte, 13/11/2026), pour le web.
    pub fn defaults() -> Vec<Preset> {
        vec![
            Preset::new("story", Ratio::Fixed(9, 16), "web"),
            Preset::new("post", Ratio::Fixed(4, 5), "web"),
            Preset {
                tiles: 2,
                ..Preset::new("carousel", Ratio::Fixed(4, 5), "web")
            },
        ]
    }

    /// Le dallage du préréglage.
    pub fn tiles(&self) -> Tiles {
        Tiles::from([self.tiles, self.rows])
    }
}

/// Un préréglage tel qu'écrit dans le fichier : chaque clé absente vient du préréglage
/// fourni de même identifiant (comme les profils d'export).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PresetToml {
    name: Option<String>,
    ratio: Option<String>,
    profile: Option<String>,
    tiles: Option<u32>,
    rows: Option<u32>,
}

/// Les préréglages : fournis, puis ceux de l'utilisateur (par identifiant).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presets(pub Vec<Preset>);

impl Default for Presets {
    fn default() -> Self {
        Presets(Preset::defaults())
    }
}

impl<'de> Deserialize<'de> for Presets {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let written = std::collections::BTreeMap::<String, PresetToml>::deserialize(d)?;
        let mut list = Preset::defaults();
        for (id, t) in written {
            let index = match list.iter().position(|p| p.id == id) {
                Some(i) => i,
                None => {
                    list.push(Preset::new(&id, Ratio::Free, ""));
                    list.len() - 1
                }
            };
            let p = &mut list[index];
            if let Some(v) = t.name {
                p.name = v;
            }
            if let Some(v) = t.ratio {
                p.ratio = Ratio::parse(&v).ok_or_else(|| {
                    serde::de::Error::custom(crate::t!(
                        "preset-bad-ratio",
                        preset = id.as_str(),
                        value = v.as_str()
                    ))
                })?;
            }
            if let Some(v) = t.profile {
                p.profile = v;
            }
            if let Some(v) = t.tiles {
                p.tiles = v.clamp(1, Tiles::MAX);
            }
            if let Some(v) = t.rows {
                p.rows = v.clamp(1, Tiles::MAX);
            }
        }
        Ok(Presets(list))
    }
}

/// Réglages des versions (section `[versions]`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VersionSettings {
    /// Rapports ajoutés à la liste de la barre des versions (« + » à côté du rapport
    /// personnalisé, 07/11/2026), après ceux fournis.
    pub ratios: Vec<Ratio>,
    /// Préréglages de version (`[versions.presets.<id>]`).
    pub presets: Presets,
}

/// Deux noms de version, de préréglage ou de profil se confondent : même texte, casse et
/// espaces autour mis à part (issues n° 14 et 17).
pub fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// `base`, ou s'il est pris (`taken`), `base (2)`, `base (3)`…
pub fn free_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let base = base.trim();
    if !taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} ({n})"))
        .find(|n| !taken(n))
        .expect("un nom libre")
}

/// Identifiant libre pour un nouveau préréglage ou profil nommé `name` : minuscules,
/// lettres et chiffres (accents retirés), tirets ; suivi d'un numéro s'il est déjà pris.
pub fn new_id(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let plain: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        })
        .collect();
    let base: String = plain
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if base.is_empty() {
        "preset".to_string()
    } else {
        base
    };
    if !taken(&base) {
        return base;
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|id| !taken(id))
        .expect("un identifiant libre")
}

/// Une version d'une photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Version {
    /// Nom (« Story », « 4:5 »…).
    pub name: String,
    /// Cadre.
    pub crop: Rect,
    /// Rapport choisi (gardé pour retoucher le cadre plus tard).
    pub ratio: Ratio,
    /// Image recadrée.
    #[serde(default)]
    pub source: Source,
    /// Profil d'export proposé pour cette version (pré-remplit la boîte d'export).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Morceaux (13/11/2026) ; non écrit pour un seul (les versions d'avant restent
    /// identiques).
    #[serde(default, skip_serializing_if = "Tiles::is_one")]
    pub tiles: Tiles,
    /// Version par défaut de la photo (#647, 04/12/2026) : celle que montrent la grille et
    /// le plein écran en mode « Par défaut », choisie par Maj+Entrée. Une seule par photo
    /// ([`Versions::set_default`]) ; non écrit quand faux.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub default: bool,
}

impl Version {
    /// Forme du cadre : rapport d'un morceau et dallage.
    pub fn frame(&self) -> Frame {
        Frame {
            ratio: self.ratio,
            tiles: self.tiles,
        }
    }
}

/// Version montrée d'une photo dans la grille et en arrivant sur elle en plein écran
/// (#647, décidé le 04/12/2026) : l'image entière, sa version par défaut, ou sa dernière
/// version ; une photo sans la version voulue montre l'image entière.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shown {
    /// L'image entière (comme avant #647).
    #[default]
    Original,
    /// La version par défaut (Maj+Entrée).
    Default,
    /// La dernière version créée.
    Latest,
}

impl Shown {
    /// Tous les choix, dans l'ordre des listes.
    pub const ALL: [Shown; 3] = [Shown::Original, Shown::Default, Shown::Latest];

    /// Identifiant du fichier de configuration.
    pub fn id(self) -> &'static str {
        match self {
            Shown::Original => "original",
            Shown::Default => "default",
            Shown::Latest => "latest",
        }
    }

    /// Depuis l'identifiant du fichier de configuration.
    pub fn from_id(id: &str) -> Option<Shown> {
        Shown::ALL.into_iter().find(|s| s.id() == id)
    }
}

impl Serialize for Shown {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for Shown {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let id = String::deserialize(d)?;
        Shown::from_id(&id).ok_or_else(|| {
            serde::de::Error::custom(format!("« {id} » : original, default ou latest attendu"))
        })
    }
}

/// Les versions d'une photo, dans l'ordre, et les éléments illisibles gardés tels quels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Versions {
    /// Versions lues.
    pub list: Vec<Version>,
    /// Éléments gardés tels quels, réécrits à la fin de la liste : illisibles (écrits par
    /// une version plus récente de `tri` ?), ou versions de l'autre image qui partage le
    /// sidecar (une photo et son développement darktable principal, [`read`]).
    pub unknown: Vec<String>,
    /// L'image entière est la version par défaut, choisie (Maj+Entrée sur l'original,
    /// retour du 04/12/2026) : distinct de « pas de version par défaut ». Écrit comme un
    /// élément à part de la liste ([`ORIGINAL_DEFAULT`]).
    pub original_default: bool,
    /// Lues pour le développement darktable qui partage le sidecar de sa photo ([`read`]) :
    /// le marqueur de l'image entière écrit est le sien.
    pub developed: bool,
}

/// Qui est la version par défaut d'une photo (#647).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultVersion {
    /// Pas choisie.
    Unset,
    /// L'image entière, choisie.
    Original,
    /// La version de ce rang.
    Version(usize),
}

/// Élément de `tri:Versions` qui dit que l'image entière est la version par défaut :
/// `{"default":"original","for":"photo"}` (ou `"developed"` pour le développement qui
/// partage le sidecar). Les versions plus anciennes de `tri` le gardent tel quel.
#[derive(Debug, Serialize, Deserialize)]
struct OriginalDefault {
    default: String,
    #[serde(rename = "for")]
    side: String,
}

impl OriginalDefault {
    fn item(developed: bool) -> String {
        serde_json::to_string(&OriginalDefault {
            default: "original".into(),
            side: if developed { "developed" } else { "photo" }.into(),
        })
        .expect("marqueur sérialisable")
    }

    /// `Some(développement ?)` si `item` est un tel marqueur.
    fn parse(item: &str) -> Option<bool> {
        serde_json::from_str::<OriginalDefault>(item)
            .ok()
            .filter(|m| m.default == "original")
            .map(|m| m.side == "developed")
    }
}

impl Versions {
    /// Depuis les éléments de `tri:Versions`.
    pub fn from_items(items: &[String]) -> Versions {
        let mut versions = Versions::default();
        for item in items {
            if OriginalDefault::parse(item).is_some() {
                // Lequel des deux (photo, développement) : décidé par [`read`].
                versions.unknown.push(item.clone());
                continue;
            }
            match serde_json::from_str(item) {
                Ok(v) => versions.list.push(v),
                Err(_) => versions.unknown.push(item.clone()),
            }
        }
        versions
    }

    /// Reprend de [`Versions::unknown`] le marqueur de l'image entière qui la concerne :
    /// celui de son côté (`Some(développement ?)`), ou n'importe lequel (`None`).
    fn take_original_marker(&mut self, side: Option<bool>) {
        if let Some(at) = self
            .unknown
            .iter()
            .position(|i| OriginalDefault::parse(i).is_some_and(|d| side.is_none_or(|s| s == d)))
        {
            self.unknown.remove(at);
            self.original_default = true;
        }
    }

    /// Éléments à écrire dans `tri:Versions`.
    pub fn items(&self) -> Vec<String> {
        self.list
            .iter()
            .map(|v| serde_json::to_string(v).expect("version sérialisable"))
            .chain(
                self.original_default
                    .then(|| OriginalDefault::item(self.developed)),
            )
            .chain(self.unknown.iter().cloned())
            .collect()
    }

    /// `name` est déjà le nom d'une version, sans tenir compte de la casse ni des espaces
    /// autour (« story » et « Story » se confondraient dans une liste ; issue n° 14).
    pub fn name_taken(&self, name: &str) -> bool {
        self.list.iter().any(|v| same_name(&v.name, name))
    }

    /// Nom proposé pour une nouvelle version de rapport `ratio` : son libellé (« 4:5 »,
    /// « Libre »…), suivi d'un numéro s'il est déjà pris.
    pub fn new_name(&self, base: &str) -> String {
        free_name(base, |n| self.name_taken(n))
    }

    /// Rang de la version par défaut, s'il y en a une (#647).
    pub fn default_index(&self) -> Option<usize> {
        self.list.iter().position(|v| v.default)
    }

    /// Fait de la version n° `index` la version par défaut de la photo, ou d'aucune
    /// (`None` : pas de version par défaut) ; les autres perdent ce rôle. Vrai si quelque
    /// chose a changé.
    pub fn set_default(&mut self, index: Option<usize>) -> bool {
        self.set_default_choice(match index {
            Some(i) => DefaultVersion::Version(i),
            None => DefaultVersion::Unset,
        })
    }

    /// La version par défaut : pas choisie, l'image entière, ou une version.
    pub fn default_choice(&self) -> DefaultVersion {
        match self.default_index() {
            Some(i) => DefaultVersion::Version(i),
            None if self.original_default => DefaultVersion::Original,
            None => DefaultVersion::Unset,
        }
    }

    /// Choisit la version par défaut (une seule). Vrai si quelque chose a changé.
    pub fn set_default_choice(&mut self, choice: DefaultVersion) -> bool {
        let index = match choice {
            DefaultVersion::Version(i) if i < self.list.len() => Some(i),
            _ => None,
        };
        let original = choice == DefaultVersion::Original;
        let mut changed = self.original_default != original;
        self.original_default = original;
        for (i, v) in self.list.iter_mut().enumerate() {
            let on = Some(i) == index;
            changed |= v.default != on;
            v.default = on;
        }
        changed
    }

    /// Rang de la version à montrer selon `choice` (#647) : aucune pour l'original, la
    /// version par défaut, ou la dernière créée (les versions sont gardées dans l'ordre
    /// de création).
    pub fn pick(&self, choice: Shown) -> Option<usize> {
        match choice {
            Shown::Original => None,
            Shown::Default => self.default_index(),
            Shown::Latest => self.list.len().checked_sub(1),
        }
    }

    /// Les autres versions que la n° `index` (pour juger d'un nom pendant qu'on la modifie).
    pub fn without(&self, index: Option<usize>) -> Versions {
        let mut others = self.clone();
        if let Some(i) = index.filter(|&i| i < others.list.len()) {
            others.list.remove(i);
        }
        others
    }
}

/// Versions de `image`, lues dans son sidecar (aucune sans sidecar).
///
/// Une photo et son développement darktable principal (`IMG.RAF` et `IMG@dt.RAF`)
/// partagent le sidecar `IMG.RAF.xmp`, donc la liste `tri:Versions` (retour du
/// 04/12/2026 : les versions faites sur le développement apparaissaient aussi sur la
/// photo, sur un rendu qu'elle n'a pas). Chacune n'y voit que les siennes : le
/// développement celles cadrées sur un rendu développé, la photo les autres ; celles de
/// l'autre restent dans [`Versions::unknown`], réécrites telles quelles par [`write`].
pub fn read(image: &Path) -> Result<Versions, xmp::XmpError> {
    let mut versions = Versions::from_items(&xmp::read_list_of(image, xmp::VERSIONS)?);
    if let Some(developed) = shared_with_development(image) {
        let (mine, theirs): (Vec<Version>, Vec<Version>) = versions
            .list
            .into_iter()
            .partition(|v| (v.source == Source::Developed) == developed);
        versions.list = mine;
        let mut others: Vec<String> = theirs
            .iter()
            .map(|v| serde_json::to_string(v).expect("version sérialisable"))
            .collect();
        others.append(&mut versions.unknown);
        versions.unknown = others;
        // Le marqueur de l'image entière : celui de son côté seulement.
        versions.take_original_marker(Some(developed));
        versions.developed = developed;
    } else {
        versions.take_original_marker(None);
    }
    Ok(versions)
}

/// `image` partage son sidecar avec l'autre moitié d'une paire photo / développement
/// darktable principal : `Some(true)` pour le développement (ses versions sont sur un
/// rendu développé), `Some(false)` pour la photo ; `None` sinon (clone, autre logiciel,
/// autre convention de sidecar, développements pas encore connus).
fn shared_with_development(image: &Path) -> Option<bool> {
    use crate::develop::Engine;
    use crate::developments::{self, Copy};
    let main =
        |d: &developments::Development| d.engine == Engine::Darktable && d.copy == Copy::Main;
    if let Some(d) = developments::get(image) {
        return main(&d).then_some(true);
    }
    developments::of(image)
        .iter()
        .any(|d| main(d) && d.sidecar == xmp::sidecar_path(image, Convention::Darktable))
        .then_some(false)
}

/// Les images de `images` qui ont au moins une version, d'après leurs sidecars (résumé
/// du dossier, issue n° 388 : une lecture par image, à faire en fond). Un sidecar
/// illisible compte comme sans version.
pub fn with_versions(images: &[PathBuf]) -> Vec<PathBuf> {
    images
        .iter()
        .filter(|image| read(image).is_ok_and(|v| !v.list.is_empty()))
        .cloned()
        .collect()
}

/// Écrit les versions de `image` dans son sidecar (créé selon `default` s'il le faut) ;
/// seule la liste `tri:Versions` change. Renvoie le sidecar.
pub fn write(
    image: &Path,
    versions: &Versions,
    default: Convention,
) -> Result<PathBuf, xmp::XmpError> {
    xmp::write_list(image, xmp::VERSIONS, &versions.items(), default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_the_frame_takes_the_largest_one_that_fits() {
        // Retour du 28/11/2026 : à aire égale, chaque quart de tour rapetissait le cadre.
        // Image 3:2 ; 16:9 sur toute la largeur, puis 9:16 sur toute la hauteur, puis de
        // nouveau toute la largeur.
        let aspect = 1.5;
        let wide = Rect::fit(Ratio::Fixed(16, 9), aspect);
        assert!((wide.w - 1.0).abs() < 1e-9, "{wide:?}");
        let tall = wide.largest_around(Ratio::Fixed(9, 16), aspect);
        assert!((tall.h - 1.0).abs() < 1e-9, "{tall:?}");
        assert!((tall.x + tall.w / 2.0 - 0.5).abs() < 1e-9, "centré");
        let back = tall.largest_around(Ratio::Fixed(16, 9), aspect);
        assert!((back.w - 1.0).abs() < 1e-9, "{back:?}");
        // Décentré : le centre gardé autant que possible, sans sortir de l'image.
        let left = Rect {
            x: 0.0,
            y: 0.2,
            w: 0.3,
            h: 0.3,
        };
        let turned = left.largest_around(Ratio::Fixed(9, 16), aspect);
        assert_eq!(turned.x, 0.0);
        assert!((turned.h - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_photo_and_its_darktable_development_keep_their_own_versions() {
        // Retour du 04/12/2026 (#648) : `IMG.RAF` et `IMG@dt.RAF` partagent `IMG.RAF.xmp` ;
        // les versions du développement apparaissaient sur la photo, sans leur rendu.
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("B.RAF");
        let sidecar = dir.path().join("B.RAF.xmp");
        let darktable = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:darktable="http://darktable.sf.net/" darktable:history_end="1"/></rdf:RDF></x:xmpmeta>"#;
        std::fs::write(&sidecar, darktable).unwrap();
        let development = crate::developments::Development {
            engine: crate::develop::Engine::Darktable,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::register(&development);
        let dev = development.path();
        let version = |name: &str, source| Version {
            name: name.into(),
            crop: Rect::FULL,
            ratio: Ratio::Free,
            source,
            profile: None,
            tiles: Tiles::ONE,
            default: false,
        };
        // Une version de chaque, écrites par chacun : l'autre n'en perd rien.
        let mut mine = read(&dev).unwrap();
        mine.list.push(version("Story", Source::Developed));
        write(&dev, &mine, Convention::Darktable).unwrap();
        let mut theirs = read(&photo).unwrap();
        assert!(theirs.list.is_empty(), "pas celle du développement");
        theirs.list.push(version("Post", Source::Embedded));
        write(&photo, &theirs, Convention::Darktable).unwrap();
        let names = |v: Versions| v.list.into_iter().map(|v| v.name).collect::<Vec<_>>();
        assert_eq!(names(read(&dev).unwrap()), ["Story"]);
        assert_eq!(names(read(&photo).unwrap()), ["Post"]);
        // Supprimer celle de la photo garde celle du développement.
        let mut theirs = read(&photo).unwrap();
        theirs.list.clear();
        write(&photo, &theirs, Convention::Darktable).unwrap();
        assert_eq!(names(read(&dev).unwrap()), ["Story"]);
        assert!(read(&photo).unwrap().list.is_empty());
        // L'image entière choisie comme version par défaut (04/12/2026) : distincte de
        // « pas choisie », et propre à chacun des deux.
        let mut mine = read(&dev).unwrap();
        assert_eq!(mine.default_choice(), DefaultVersion::Unset);
        assert!(mine.set_default_choice(DefaultVersion::Original));
        write(&dev, &mine, Convention::Darktable).unwrap();
        assert_eq!(
            read(&dev).unwrap().default_choice(),
            DefaultVersion::Original
        );
        assert_eq!(
            read(&photo).unwrap().default_choice(),
            DefaultVersion::Unset
        );
        let mut theirs = read(&photo).unwrap();
        theirs.set_default_choice(DefaultVersion::Original);
        write(&photo, &theirs, Convention::Darktable).unwrap();
        assert_eq!(
            read(&dev).unwrap().default_choice(),
            DefaultVersion::Original
        );
        assert_eq!(
            read(&photo).unwrap().default_choice(),
            DefaultVersion::Original
        );
        // Une version choisie ensuite remplace l'image entière, chez lui seulement.
        let mut mine = read(&dev).unwrap();
        assert!(mine.set_default_choice(DefaultVersion::Version(0)));
        write(&dev, &mine, Convention::Darktable).unwrap();
        assert_eq!(
            read(&dev).unwrap().default_choice(),
            DefaultVersion::Version(0)
        );
        assert_eq!(
            read(&photo).unwrap().default_choice(),
            DefaultVersion::Original
        );
    }

    #[test]
    fn one_default_version_at_most_and_the_shown_one_follows_the_choice() {
        let version = |name: &str| Version {
            name: name.into(),
            crop: Rect::FULL,
            ratio: Ratio::Free,
            source: Source::Embedded,
            profile: None,
            tiles: Tiles::ONE,
            default: false,
        };
        let mut versions = Versions::default();
        assert_eq!(versions.pick(Shown::Latest), None);
        versions.list = vec![version("Story"), version("Post"), version("Print")];
        assert_eq!(versions.pick(Shown::Original), None);
        assert_eq!(versions.pick(Shown::Default), None, "pas encore choisie");
        assert_eq!(versions.pick(Shown::Latest), Some(2));
        assert!(versions.set_default(Some(0)));
        assert!(versions.set_default(Some(1)));
        assert!(!versions.set_default(Some(1)), "déjà elle");
        assert_eq!(versions.default_index(), Some(1));
        assert_eq!(versions.list.iter().filter(|v| v.default).count(), 1);
        assert_eq!(versions.pick(Shown::Default), Some(1));
        // Écrit seulement pour elle, et relu.
        let items = versions.items();
        assert!(!items[0].contains("default"), "{}", items[0]);
        assert!(items[1].contains("\"default\":true"), "{}", items[1]);
        assert_eq!(Versions::from_items(&items).default_index(), Some(1));
        assert!(versions.set_default(None));
        assert_eq!(versions.default_index(), None);
        for s in Shown::ALL {
            assert_eq!(Shown::from_id(s.id()), Some(s));
        }
    }

    #[test]
    fn a_custom_ratio_is_read_in_several_forms() {
        assert_eq!(Ratio::parse_custom("17:23"), Some(Ratio::Fixed(17, 23)));
        assert_eq!(Ratio::parse_custom(" 17 / 23 "), Some(Ratio::Fixed(17, 23)));
        assert_eq!(Ratio::parse_custom("4x5"), Some(Ratio::Fixed(4, 5)));
        assert_eq!(Ratio::parse_custom("4×5"), Some(Ratio::Fixed(4, 5)));
        assert_eq!(Ratio::parse_custom("1.91:1"), Some(Ratio::Fixed(191, 100)));
        assert_eq!(Ratio::parse_custom("1,5:1"), Some(Ratio::Fixed(3, 2)));
        assert_eq!(
            Ratio::parse_custom("10:8"),
            Some(Ratio::Fixed(5, 4)),
            "simplifié"
        );
        for bad in ["", "17", "0:1", "a:b", "-1:2", "5000:1"] {
            assert_eq!(Ratio::parse_custom(bad), None, "{bad}");
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn ratios_read_back_and_turn() {
        for r in [
            Ratio::Free,
            Ratio::Original { flipped: false },
            Ratio::Original { flipped: true },
            Ratio::Fixed(4, 5),
        ] {
            assert_eq!(Ratio::parse(&r.label()), Some(r));
        }
        assert_eq!(Ratio::Fixed(5, 4).rotated(), Ratio::Fixed(4, 5));
        assert!(Ratio::Fixed(4, 5).same_shape(Ratio::Fixed(5, 4)));
        assert_eq!(Ratio::parse("0:3"), None);
        // Image 3:2 : « original » vaut 1,5, tourné 2/3.
        assert_eq!(Ratio::Original { flipped: false }.value(1.5), Some(1.5));
        assert!(close(
            Ratio::Original { flipped: true }.value(1.5).unwrap(),
            2.0 / 3.0
        ));
    }

    #[test]
    fn the_largest_frame_of_a_ratio_is_centred() {
        // Image 3:2, cadre 4:5 (portrait) : toute la hauteur, largeur 4/5 × 2/3.
        let r = Rect::fit(Ratio::Fixed(4, 5), 1.5);
        assert!(close(r.h, 1.0) && close(r.w, 0.8 / 1.5));
        assert!(close(r.x, (1.0 - r.w) / 2.0) && close(r.y, 0.0));
        // En pixels, sur 6000 × 4000 : 3200 × 4000.
        assert_eq!(r.pixels(6000, 4000), (1400, 0, 3200, 4000));
        // 16:9 dans du 3:2 : toute la largeur.
        let r = Rect::fit(Ratio::Fixed(16, 9), 1.5);
        assert!(close(r.w, 1.0) && close(r.h, 1.5 / (16.0 / 9.0)));
        assert_eq!(Rect::fit(Ratio::Free, 1.5), Rect::FULL);
    }

    #[test]
    fn turning_the_frame_keeps_its_centre_and_stays_inside() {
        let r = Rect::fit(Ratio::Fixed(4, 5), 1.5);
        let turned = r.with_ratio(Ratio::Fixed(5, 4), 1.5);
        let px = turned.pixels(6000, 4000);
        assert!(
            (f64::from(px.2) / f64::from(px.3) - 1.25).abs() < 0.01,
            "{px:?}"
        );
        assert!(close(turned.x + turned.w / 2.0, 0.5) && close(turned.y + turned.h / 2.0, 0.5));
        assert!(turned.x >= 0.0 && turned.y >= 0.0 && turned.x + turned.w <= 1.0 + 1e-9);
    }

    #[test]
    fn handles_keep_the_ratio_and_the_opposite_corner() {
        let ratio = Ratio::Fixed(1, 1);
        let start = Rect::fit(ratio, 1.5);
        // Angle bas droit tiré vers le haut gauche : l'angle haut gauche ne bouge pas.
        let r = start.drag(Handle::BottomRight, -0.2, -0.1, ratio, 1.5);
        assert!(close(r.x, start.x) && close(r.y, start.y));
        let px = r.pixels(6000, 4000);
        assert!(px.2.abs_diff(px.3) <= 1, "carré : {px:?}");
        // Côté droit, rapport fixe : la hauteur suit, centrée.
        let r = start.drag(Handle::Right, -0.1, 0.0, ratio, 1.5);
        assert!(close(r.x, start.x));
        assert!(close(r.y + r.h / 2.0, start.y + start.h / 2.0));
        // Libre : seul le côté bouge.
        let r = Rect::FULL.drag(Handle::Left, 0.25, 0.3, Ratio::Free, 1.5);
        assert_eq!((r.x, r.y, r.w, r.h), (0.25, 0.0, 0.75, 1.0));
        // Déplacer : reste dans l'image.
        let r = start.drag(Handle::Move, 5.0, -5.0, ratio, 1.5);
        assert!(close(r.x + r.w, 1.0) && close(r.y, 0.0));
        // Jamais plus petit que le minimum, jamais retourné.
        let r = start.drag(Handle::BottomRight, -9.0, -9.0, Ratio::Free, 1.5);
        assert!(r.w >= MIN_SIDE && r.h >= MIN_SIDE);
    }

    #[test]
    fn a_frame_is_cut_into_equal_tiles() {
        // Deux 4:5 côte à côte dans une image 3:2 : un cadre 8:5, toute la largeur.
        let frame = Frame {
            ratio: Ratio::Fixed(4, 5),
            tiles: Tiles::strip(2),
        };
        assert!(close(frame.value(1.5).unwrap(), 1.6));
        let r = Rect::fit(frame, 1.5);
        assert!(close(r.w, 1.0) && close(r.h, 1.5 / 1.6));
        let cells = frame.tiles.cells(r);
        assert_eq!(cells.len(), 2);
        assert!(close(cells[0].w, 0.5) && close(cells[1].x, 0.5));
        // Tiré par un angle, le cadre garde la forme des deux morceaux.
        let d = r.drag(Handle::BottomRight, -0.2, -0.2, frame, 1.5);
        assert!(close((d.w * 1.5) / d.h, 1.6));
        // Au pixel près : tous de la même taille, le reste partagé entre les bords.
        assert_eq!(
            Tiles::strip(2).pixel_cells((10, 0, 6001, 3750)),
            vec![(10, 0, 3000, 3750), (3010, 0, 3000, 3750)]
        );
        assert_eq!(
            Tiles::strip(3).pixel_cells((0, 0, 3001, 100)),
            vec![
                (0, 0, 1000, 100),
                (1000, 0, 1000, 100),
                (2000, 0, 1000, 100)
            ]
        );
        // Une grille, dans l'ordre de lecture (pour plus tard : 2 × 2, 3 × 3).
        let grid = Tiles::from([2, 2]).pixel_cells((0, 0, 200, 101));
        assert_eq!(
            grid,
            vec![
                (0, 0, 100, 50),
                (100, 0, 100, 50),
                (0, 50, 100, 50),
                (100, 50, 100, 50)
            ]
        );
        assert_eq!(Tiles::ONE.pixel_cells((5, 6, 7, 8)), vec![(5, 6, 7, 8)]);
        // Bornés.
        assert_eq!(
            Tiles::from([0, 99]),
            Tiles {
                columns: 1,
                rows: Tiles::MAX
            }
        );
    }

    #[test]
    fn tiles_are_written_only_when_there_are_several() {
        let mut v = Version {
            name: "Pano".into(),
            crop: Rect::FULL,
            ratio: Ratio::Fixed(4, 5),
            source: Source::Embedded,
            profile: None,
            tiles: Tiles::ONE,
            default: false,
        };
        let one = serde_json::to_string(&v).unwrap();
        assert!(!one.contains("tiles"), "{one}");
        v.tiles = Tiles::strip(3);
        let three = serde_json::to_string(&v).unwrap();
        assert!(three.contains(r#""tiles":[3,1]"#), "{three}");
        let back: Version = serde_json::from_str(&three).unwrap();
        assert_eq!(back.tiles, Tiles::strip(3));
        let old: Version = serde_json::from_str(&one).unwrap();
        assert_eq!(
            old.tiles,
            Tiles::ONE,
            "une version d'avant : un seul morceau"
        );
    }

    #[test]
    fn presets_come_with_defaults_and_complete_from_them() {
        #[derive(Deserialize)]
        struct S {
            versions: VersionSettings,
        }
        let s: S = toml::from_str(
            "[versions.presets.story]\nprofile = \"\"\n[versions.presets.tirage]\nname = \"Tirage A4\"\nratio = \"3:2\"\nprofile = \"edit\"\n",
        )
        .unwrap();
        let p = &s.versions.presets.0;
        let ids: Vec<&str> = p.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["story", "post", "carousel", "tirage"]);
        assert_eq!(p[2].tiles(), Tiles::strip(2), "le carrousel : deux 4:5");
        assert_eq!(
            p[0].ratio,
            Ratio::Fixed(9, 16),
            "le reste du préréglage fourni"
        );
        assert_eq!(p[0].profile, "");
        assert_eq!(p[3].ratio, Ratio::Fixed(3, 2));
        assert_eq!(p[3].tiles(), Tiles::ONE);
        let grid: S =
            toml::from_str("[versions.presets.grille]\nratio = \"1:1\"\ntiles = 3\nrows = 3\n")
                .unwrap();
        assert_eq!(grid.versions.presets.0[3].tiles(), Tiles::from([3, 3]));
        assert!(toml::from_str::<S>("[versions.presets.x]\nratio = \"large\"\n").is_err());
        let taken = |id: &str| ["story", "tirage-a4"].contains(&id);
        assert_eq!(new_id("Tirage A4", taken), "tirage-a4-2");
        assert_eq!(new_id("Été 2026 !", taken), "ete-2026");
        assert_eq!(new_id("  ", taken), "preset");
    }

    #[test]
    fn the_images_with_versions_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let with = dir.path().join("a.RAF");
        let without = dir.path().join("b.RAF");
        for image in [&with, &without] {
            std::fs::write(image, b"raw").unwrap();
        }
        let mut versions = Versions::default();
        versions.list.push(Version {
            name: "Story".into(),
            crop: Rect::fit(Ratio::Fixed(9, 16), 1.5),
            ratio: Ratio::Fixed(9, 16),
            source: Source::Developed,
            profile: None,
            tiles: Tiles::ONE,
            default: false,
        });
        write(&with, &versions, Convention::Darktable).unwrap();
        // Des notes seules ne font pas une version.
        let notes = xmp::Notes {
            stars: 2,
            ..Default::default()
        };
        xmp::write(&without, &notes, Convention::Darktable).unwrap();
        assert_eq!(with_versions(&[with.clone(), without]), vec![with]);
    }

    #[test]
    fn versions_survive_the_sidecar_and_unknown_ones_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        std::fs::write(&image, b"raw").unwrap();
        assert_eq!(read(&image).unwrap(), Versions::default(), "pas de sidecar");
        let mut versions = Versions::default();
        versions.list.push(Version {
            name: "Story".into(),
            crop: Rect::fit(Ratio::Fixed(9, 16), 1.5),
            ratio: Ratio::Fixed(9, 16),
            source: Source::Developed,
            profile: Some("web".into()),
            tiles: Tiles::ONE,
            default: false,
        });
        versions.unknown.push(r#"{"futur":true}"#.into());
        let sidecar = write(&image, &versions, Convention::Darktable).unwrap();
        assert_eq!(sidecar, dir.path().join("DSCF0001.RAF.xmp"));
        let back = read(&image).unwrap();
        assert_eq!(back.list.len(), 1);
        assert_eq!(back.list[0].name, "Story");
        assert_eq!(back.list[0].ratio, Ratio::Fixed(9, 16));
        assert_eq!(back.unknown, versions.unknown, "gardée telle quelle");
        // Les notes écrites ensuite ne touchent pas aux versions.
        let notes = xmp::Notes {
            stars: 4,
            ..Default::default()
        };
        xmp::write(&image, &notes, Convention::Darktable).unwrap();
        assert_eq!(read(&image).unwrap().list.len(), 1);
        assert_eq!(versions.new_name("Story"), "Story (2)");
        assert_eq!(versions.new_name("4:5"), "4:5");
        // Issue n° 14 : casse et espaces ne font pas un autre nom ; la version modifiée
        // garde le sien.
        assert!(versions.name_taken(" story "));
        assert_eq!(versions.new_name("STORY"), "STORY (2)");
        assert!(!versions.without(Some(0)).name_taken("Story"));
        assert!(versions.without(None).name_taken("Story"));
    }
}
