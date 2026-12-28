//! Palettes de couleurs (#492, idée de l'utilisateur, 15/11/2026 : construire des
//! moodboards à partir de ses photos et d'images de référence).
//!
//! Chaque image reçoit une **palette** ([`Palette`]) : ses couleurs principales, de 5 à 8,
//! chacune avec sa **part** de l'image. Calculée une fois sur une petite version de
//! l'image, gardée dans le cache d'analyse (donnée dérivée, pas une note de
//! l'utilisateur : rien dans le XMP), comme les empreintes de [`crate::similarity`].
//!
//! - **Extraction** ([`extract`]) : k-moyennes dans l'espace **OKLab** (perceptuel : des
//!   écarts égaux s'y voient à peu près égaux), initialisées sans hasard (même image, même
//!   palette), couleurs trop proches fusionnées, miettes retirées.
//! - **Distance** entre deux palettes ([`distance`]) : le coût de transport des parts de
//!   l'une vers l'autre (« Earth Mover's Distance »), approché en servant d'abord les
//!   couples les plus proches ; instantané sur des milliers de palettes.
//! - **Part d'une couleur** ([`Palette::share_near`]) : « contient assez de ce bleu ».
//!
//! Trois **sources** sont prévues (décision de l'utilisateur, 21/11/2026) : le JPEG
//! boîtier, les données brutes de LibRaw et les rendus finis ; le choix de la source et le
//! cache viennent ensuite, ce module ne voit qu'une image.
//!
//! Les images arrivent dans l'espace de travail de `tri` ([`crate::colour`] : primaires
//! Rec.2020, courbe sRGB) ; OKLab est calculé depuis la lumière linéaire.

use serde::{Deserialize, Serialize};

use crate::bitmap::Bitmap;
use crate::colour;

/// Version du calcul (dans la clé du cache : la changer recalcule tout).
pub const VERSION: u32 = 5;

/// Source d'une palette (décision de l'utilisateur, 21/11/2026) : trois usages, une
/// palette par image et par source dans le cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// JPEG boîtier (embarqué dans le RAW, ou le JPEG lui-même) : la vignette.
    Camera,
    /// Données brutes de LibRaw (rendu RAW de `tri`, sans traitement) ; une image plate :
    /// l'image elle-même, comme [`Source::Camera`].
    Raw,
    /// Rendu fini d'un logiciel de développement (un développement de la liste).
    Developed(crate::develop::Engine),
}

impl Source {
    /// Identifiant (index des palettes, #561) : `camera`, `raw`, ou celui du logiciel.
    pub fn id(self) -> &'static str {
        match self {
            Source::Camera => "camera",
            Source::Raw => "raw",
            Source::Developed(engine) => engine.id(),
        }
    }

    /// Source d'après son identifiant ([`Source::id`]).
    pub fn parse(id: &str) -> Option<Source> {
        match id {
            "camera" => Some(Source::Camera),
            "raw" => Some(Source::Raw),
            id => crate::develop::Engine::from_id(id).map(Source::Developed),
        }
    }
}

/// Source choisie dans l'interface ou en ligne de commande (sur le modèle du rendu
/// affiché, retour du 21/11/2026) : JPEG boîtier, un logiciel de développement (tous ses
/// développements, clones compris), ou les données brutes. Dans un fichier :
/// `"camera"`, `"raw"`, ou l'identifiant du logiciel (`"darktable"`…).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum SourceKind {
    /// JPEG boîtier.
    #[default]
    Camera,
    /// Données brutes de LibRaw.
    Raw,
    /// Les développements de ce logiciel.
    Developed(crate::develop::Engine),
    /// Comme la couverture de la grille : le rendu de chaque développement, et pour une
    /// photo sans développement, son JPEG boîtier.
    Cover,
}

impl SourceKind {
    /// Tous, dans l'ordre de l'interface (comme le rendu affiché : JPEG boîtier, les
    /// logiciels, RAW).
    pub fn all() -> Vec<SourceKind> {
        std::iter::once(SourceKind::Camera)
            .chain(std::iter::once(SourceKind::Cover))
            .chain(crate::develop::Engine::ALL.map(SourceKind::Developed))
            .chain(std::iter::once(SourceKind::Raw))
            .collect()
    }

    /// Nom dans la ligne de commande et le fichier de configuration.
    pub fn id(self) -> &'static str {
        match self {
            SourceKind::Camera => "camera",
            SourceKind::Raw => "raw",
            SourceKind::Cover => "cover",
            SourceKind::Developed(engine) => engine.id(),
        }
    }

    /// Lit [`SourceKind::id`] ; `"developed"` (avant le choix par logiciel) : darktable.
    pub fn parse(text: &str) -> Option<SourceKind> {
        if text == "developed" {
            return Some(SourceKind::Developed(crate::develop::Engine::Darktable));
        }
        Self::all().into_iter().find(|k| k.id() == text)
    }

    /// Source de la palette de `file` pour ce choix : une image plate n'a pas de données
    /// brutes (son image) ; un logiciel : seulement ses développements (`None` sinon).
    pub fn source_for(self, file: &crate::media::MediaFile) -> Option<Source> {
        match self {
            SourceKind::Camera => Some(Source::Camera),
            SourceKind::Raw if file.kind == crate::media::MediaKind::Raw => Some(Source::Raw),
            SourceKind::Raw => Some(Source::Camera),
            SourceKind::Developed(engine) => crate::developments::get(&file.path)
                .filter(|d| d.engine == engine)
                .map(|_| Source::Developed(engine)),
            // Un développement : son rendu ; une photo qui en a : rien (ses développements
            // portent ses palettes) ; sinon son JPEG boîtier.
            SourceKind::Cover => match crate::developments::get(&file.path) {
                Some(d) => Some(Source::Developed(d.engine)),
                None if crate::developments::of(&file.path).is_empty() => Some(Source::Camera),
                None => None,
            },
        }
    }
}

/// Écrit (état d'affichage) par son identifiant.
impl From<SourceKind> for String {
    fn from(kind: SourceKind) -> String {
        kind.id().to_string()
    }
}

/// Relu de son identifiant ; inconnu (logiciel retiré) : le JPEG boîtier, sans perdre le
/// reste de l'état d'affichage.
impl From<String> for SourceKind {
    fn from(text: String) -> SourceKind {
        SourceKind::parse(&text).unwrap_or_default()
    }
}

/// Réglages (section `[colours]` du fichier de configuration).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PaletteSettings {
    /// Couleurs cherchées dans une image (au plus ; moins après fusion des proches).
    pub colors: usize,
    /// Côté de la grille de points lus dans l'image (`side × side` au plus) : la palette
    /// ne dépend pas des détails, une petite image suffit.
    pub side: u32,
    /// Passes des k-moyennes.
    pub iterations: u32,
    /// Deux couleurs plus proches que cette distance OKLab sont fusionnées (0,03 : à
    /// peine distinguables côte à côte).
    pub merge: f32,
    /// Part minimale d'une couleur (0 à 1) : en deçà, retirée (miettes, bruit).
    pub min_share: f32,
    /// Poids de la teinte et de la saturation (a et b d'OKLab) face à la clarté dans la
    /// distance entre palettes (retour du 21/11/2026 : à poids égal, une photo brune au
    /// fond sombre semblait aussi proche d'une photo violette au fond sombre que les autres
    /// violettes : la clarté l'emportait).
    pub chroma_weight: f32,
    /// « Palettes proches » : seuil de départ du curseur (distance, voir [`distance`]).
    pub similar_threshold: f32,
    /// « Palettes proches » : seuil au bout du curseur.
    pub similar_max: f32,
    /// « Contient cette couleur » : tolérance de départ (distance d'une couleur de la
    /// palette à la couleur cherchée, comptée comme [`distance`]).
    pub colour_radius: f32,
    /// « Contient cette couleur » : tolérance au bout du curseur.
    pub colour_radius_max: f32,
    /// « Contient cette couleur » : les couleurs de la palette plus petites que cette part
    /// de l'image (0 à 1) ne comptent pas (miettes).
    pub colour_min_share: f32,
    /// « Contient cette couleur », d'après les vrais pixels : part minimale de l'image proche
    /// de la couleur (0 à 1). Plus petite que `colour_min_share` : un détail qu'on pipette
    /// (un reflet) suffit (retour du 21/11/2026).
    pub colour_coverage: f32,
    /// Chroma (OKLab) sous lequel une couleur est un gris : une image dont toutes les
    /// couleurs le sont est en noir et blanc, et les recherches ne la mélangent pas aux
    /// images en couleur.
    pub mono_chroma: f32,
    /// Chroma au plus d'une image monochrome teintée (sépia, virage).
    pub mono_toned_chroma: f32,
    /// Empiler par palette : distance entre palettes ramenée à l'échelle des empreintes
    /// (divisée par cette valeur, bornée à 1), sur laquelle le curseur des piles est calé.
    pub stack_scale: f32,
    /// Pipette : côté de la zone moyennée autour du point visé, en part du grand côté de
    /// l'image (montrée par le collimateur de la loupe).
    pub pick_area: f32,
    /// Écart de teintes au plus (degrés) d'une image monochrome teintée : ses couleurs
    /// suivent une seule teinte.
    pub mono_hue_spread: f32,
    /// Contient ces couleurs, recherche hiérarchique : poids de chaque couleur face à la
    /// précédente (0,4 : la deuxième compte 0,4 fois la première, la troisième 0,16 fois… ;
    /// mesuré le 23/11/2026 : à 0,6, la deuxième couleur pesait encore trop).
    pub colour_hierarchy: f32,
    /// Contient ces couleurs, recherche hiérarchique : poids de la proximité (distance
    /// rapportée à la tolérance) face à la présence (part de l'image), qui décide d'abord.
    pub colour_proximity: f32,
    /// Couleur moyenne : poids de la clarté face à la teinte et la saturation (comptées
    /// `chroma_weight` fois) ; petit, une photo sombre à dominante bleue reste bleue.
    pub mean_lightness: f32,
    /// Contient ces couleurs, recherche hiérarchique : tolérance élargie à chaque rang, en
    /// part de celle de la première (0,25 : la deuxième ×1,25, la troisième ×1,5…).
    pub colour_widen: f32,
    /// Couleurs perçues (palette en grand, expérience) : part de la teinte de l'entourage
    /// retirée de chaque pixel (adaptation de l'œil à la lumière dominante).
    pub perceived_adaptation: f32,
    /// Couleurs perçues : taille de l'entourage, en part du grand côté de l'image.
    pub perceived_surround: f32,
    /// Couleurs perçues : poids des zones qui tranchent sur leur entourage.
    pub perceived_salience: f32,
    /// Couleurs perçues : saturation rendue après l'adaptation (1 : telle quelle), pour
    /// `perceived_saturation_colours` couleurs.
    pub perceived_saturation: f32,
    /// Couleurs perçues : nombre de couleurs auquel vaut `perceived_saturation`.
    pub perceived_saturation_colours: usize,
    /// Couleurs perçues : pente de la saturation selon le nombre de couleurs (le surplus
    /// au-delà de 1 varie comme (référence / couleurs) ^ pente ; 0 : la même partout).
    pub perceived_saturation_falloff: f32,
    /// Vue par palette ([`posterize_with`]) : poids de la clarté face à la teinte pour
    /// choisir les couleurs et la couleur de chaque pixel (1 : OKLab tel quel ; plus, les
    /// zones claires et sombres se séparent d'abord, comme pour une étude de valeurs).
    pub posterize_lightness: f32,
    /// Couleurs perçues : grand côté (pixels) de l'image d'où la palette perçue du cache
    /// est tirée (réduite d'abord : le calcul porte sur chaque pixel).
    pub perceived_side: u32,
    /// Teintes isolées : part de l'image (0 à 1) au-delà de laquelle une teinte saturée,
    /// loin de toutes les couleurs choisies, en reçoit une (retour du 09/12/2026 : un
    /// bonnet rouge, 5 % de l'image, fondu dans le brun des ombres). 0 : jamais.
    pub distinct_share: f32,
    /// Teintes isolées : écart de teinte et de saturation (a, b d'OKLab) au-delà duquel une
    /// couleur n'est pas rendue par la couleur choisie la plus proche.
    pub distinct_gap: f32,
    /// Vue par palette, familles de teintes ([`to_family`]) : poids de la clarté face à la
    /// teinte (une teinte franche compte 1).
    pub family_lightness: f32,
    /// Familles de teintes : poids du chroma (saturation) en plus de la teinte.
    pub family_chroma: f32,
    /// Familles de teintes : chroma au-delà des gris (`family_grey`) à partir duquel la
    /// teinte compte à moitié (elle compte pleinement un peu au-delà).
    pub family_ramp: f32,
    /// Familles de teintes : chroma sous lequel une couleur est un gris, sans teinte (retour
    /// du 09/12/2026 : à 0,03, une table de bois pâle, 0,028, passait pour grise ; à 0,01,
    /// le bruit des noirs repassait devant la peau).
    pub family_grey: f32,
    /// Familles de teintes, « Auto » : écart de teinte (dans l'espace des familles, une
    /// teinte franche comptant 1) au-delà duquel un point n'est pas rendu par sa couleur.
    pub family_gap: f32,
    /// Familles de teintes, « Auto » : écart de clarté (L d'OKLab) au-delà duquel un point
    /// n'est pas rendu par sa couleur (retour du 09/12/2026 : un chien presque noir, 7 %,
    /// la clarté ne comptant qu'à moitié, restait fondu dans les clairs).
    pub family_light_gap: f32,
    /// « Auto » : part de l'image sous laquelle une couleur est une miette, rendue à la
    /// plus proche (retour du 09/12/2026 : à 2 %, un pull de 2 % disparaissait).
    pub crumbs: f32,
    /// Recherches de couleur ([`search_distance`]) : poids de l'écart de clarté.
    pub colour_lightness: f32,
    /// Recherches de couleur : poids de l'écart de saturation (chroma d'OKLab).
    pub colour_chroma: f32,
    /// Recherches de couleur : poids de l'écart de teinte (proportionnel à la saturation).
    pub colour_hue: f32,
    /// Recherches de couleur : adoucissement des écarts de saturation et de teinte quand la
    /// saturation monte (comme CIEDE2000).
    pub colour_damping: f32,
    /// Vue en grand de l'interface ([`posterize_shaded`]) et « Auto » : couleurs choisies
    /// dans l'espace des ombres ([`to_shade`], le calcul du 06/12/2026) plutôt que par
    /// familles de teintes. Essai (retour du 09/12/2026), case « Ombres » de la boîte.
    pub shadow_space: bool,
}

impl Default for PaletteSettings {
    fn default() -> Self {
        Self {
            colors: 6,
            side: 96,
            iterations: 12,
            merge: 0.03,
            min_share: 0.02,
            chroma_weight: 2.0,
            similar_threshold: 0.12,
            similar_max: 0.5,
            colour_radius: 0.1,
            colour_radius_max: 0.4,
            colour_min_share: 0.02,
            colour_coverage: 0.005,
            mono_chroma: 0.03,
            mono_toned_chroma: 0.08,
            stack_scale: 0.5,
            pick_area: 0.02,
            mono_hue_spread: 15.0,
            colour_hierarchy: 0.4,
            colour_proximity: 0.25,
            mean_lightness: 0.3,
            colour_widen: 0.25,
            perceived_adaptation: 0.8,
            perceived_surround: 0.2,
            perceived_salience: 1.0,
            perceived_saturation: 1.4,
            perceived_saturation_colours: 4,
            perceived_saturation_falloff: 0.5,
            perceived_side: 512,
            posterize_lightness: 1.0,
            distinct_share: 0.02,
            distinct_gap: 0.1,
            family_lightness: 0.5,
            family_chroma: 0.5,
            family_ramp: 0.02,
            family_grey: 0.015,
            family_gap: 0.4,
            family_light_gap: 0.35,
            crumbs: 0.01,
            colour_lightness: 1.0,
            colour_chroma: 8.0,
            colour_hue: 20.0,
            colour_damping: 12.0,
            shadow_space: false,
        }
    }
}

/// Une couleur de la palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swatch {
    /// La couleur, en OKLab (L de 0 à 1, a et b autour de 0).
    pub oklab: [f32; 3],
    /// Sa part de l'image (0 à 1 ; les parts d'une palette font 1).
    pub share: f32,
}

impl Swatch {
    /// La couleur en sRGB 8 bits (pour l'écrire, `#rrggbb`), écrêtée au gamut sRGB.
    pub fn srgb(&self) -> [u8; 3] {
        let linear = oklab_to_linear_srgb(self.oklab);
        linear.map(|c| (encode_srgb(c.clamp(0.0, 1.0)) * 255.0).round() as u8)
    }

    /// La couleur dans l'espace de travail (8 bits, comme les images du cache) : à
    /// afficher comme elles.
    pub fn working(&self) -> [u8; 3] {
        let linear = colour::srgb_linear_to_working(oklab_to_linear_srgb(self.oklab));
        linear.map(|c| (encode_srgb(c.clamp(0.0, 1.0)) * 255.0).round() as u8)
    }

    /// Teinte (degrés, 0 à 360) et chroma (0 : gris) : sa place sur la roue chromatique.
    pub fn hue_chroma(&self) -> (f32, f32) {
        let [_, a, b] = self.oklab;
        (b.atan2(a).to_degrees().rem_euclid(360.0), a.hypot(b))
    }
}

/// Palette d'une image : ses couleurs, de la plus présente à la moins présente.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    /// Les couleurs, parts décroissantes.
    pub swatches: Vec<Swatch>,
    /// Couverture fine des couleurs, pour « contient cette couleur » ([`Coverage`]).
    pub coverage: Coverage,
    /// La même palette en couleurs perçues ([`extract_perceived`]), rangée avec elle : les
    /// recherches la prennent quand les couleurs perçues sont choisies ([`Palette::view`]).
    pub perceived: Option<Box<Palette>>,
}

/// Cases de clarté de [`Coverage`] (L de 0 à 1, pas de 0,04).
const COVER_L: u32 = 25;
/// Cases de a et de b (de -0,32 à 0,32, pas de 0,016 : ×2 pour la saturation, ~0,03).
const COVER_AB: u32 = 40;
/// Bornes de a et b dans [`Coverage`] (un sRGB très saturé atteint ~0,32).
const COVER_AB_MAX: f32 = 0.32;

/// Couverture fine des couleurs d'une image : ses points d'échantillonnage comptés par
/// petites cases OKLab. Retour du 21/11/2026 : la palette (6 couleurs moyennes) fondait
/// la peau dans l'ombre dans une couleur bien moins saturée ; la couleur pipetée sur la
/// photo ne retrouvait pas la photo. « Contient cette couleur » mesure ici la vraie part
/// des pixels proches ([`Coverage::reach`], [`Coverage::share_within`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Cases occupées (numéro, nombre de points), dans l'ordre des numéros.
    bins: Vec<(u16, u16)>,
    /// Nombre total de points.
    total: u32,
}

impl Coverage {
    /// Couverture des points `samples` (OKLab).
    pub fn from_samples(samples: &[[f32; 3]]) -> Coverage {
        let mut counts: std::collections::BTreeMap<u16, u32> = Default::default();
        for &p in samples {
            *counts.entry(cover_bin(p)).or_default() += 1;
        }
        Coverage {
            bins: counts
                .into_iter()
                .map(|(bin, n)| (bin, n.min(u32::from(u16::MAX)) as u16))
                .collect(),
            total: samples.len() as u32,
        }
    }

    /// Vrai sans aucun point (palette d'une ancienne version, image vide).
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// Part des pixels à moins de `radius` de `oklab` ([`search_distance`]).
    pub fn share_within(&self, oklab: [f32; 3], radius: f32, settings: &PaletteSettings) -> f32 {
        let near: u32 = self
            .bins
            .iter()
            .filter(|(bin, _)| search_distance(cover_point(*bin, oklab), oklab, settings) <= radius)
            .map(|&(_, n)| u32::from(n))
            .sum();
        near as f32 / self.total.max(1) as f32
    }

    /// Part des pixels dont le chroma (saturation OKLab) dépasse `chroma`.
    pub fn share_chroma_above(&self, chroma: f32) -> f32 {
        let above: u32 = self
            .bins
            .iter()
            .filter(|(bin, _)| {
                let [_, a, b] = cover_centre(*bin);
                a.hypot(b) > chroma
            })
            .map(|&(_, n)| u32::from(n))
            .sum();
        above as f32 / self.total.max(1) as f32
    }

    /// Part des pixels **sûrement** plus saturés que `chroma` : leur case entière l'est
    /// (son point le plus proche du gris). Retour du 22/11/2026 : un gris de JPEG à peine
    /// teinté (chroma ~0,026) tombait dans une case de centre 0,034 ; jugée sur les
    /// centres, une photo en noir et blanc passait pour colorée.
    pub fn share_surely_above(&self, chroma: f32) -> f32 {
        let step = 2.0 * COVER_AB_MAX / COVER_AB as f32;
        let nearest_to_zero = |c: f32| (c.abs() - step / 2.0).max(0.0);
        let above: u32 = self
            .bins
            .iter()
            .filter(|(bin, _)| {
                let [_, a, b] = cover_centre(*bin);
                nearest_to_zero(a).hypot(nearest_to_zero(b)) > chroma
            })
            .map(|&(_, n)| u32::from(n))
            .sum();
        above as f32 / self.total.max(1) as f32
    }

    /// Distance à `oklab` en deçà de laquelle se trouve au moins `min_share` de l'image
    /// (les miettes plus petites ne comptent pas) ; `None` sans point.
    pub fn reach(
        &self,
        oklab: [f32; 3],
        settings: &PaletteSettings,
        min_share: f32,
    ) -> Option<f32> {
        if self.is_empty() {
            return None;
        }
        let mut near: Vec<(f32, u16)> = self
            .bins
            .iter()
            .map(|&(bin, n)| (search_distance(cover_point(bin, oklab), oklab, settings), n))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wanted = (min_share.max(0.0) * self.total as f32).max(1.0);
        let mut seen = 0.0;
        for (d, n) in near {
            seen += f32::from(n);
            if seen >= wanted {
                return Some(d);
            }
        }
        None
    }
}

/// Case de [`Coverage`] d'une couleur OKLab.
fn cover_bin([l, a, b]: [f32; 3]) -> u16 {
    let index = |v: f32, lo: f32, hi: f32, n: u32| {
        (((v - lo) / (hi - lo) * n as f32).floor().max(0.0) as u32).min(n - 1)
    };
    let l = index(l, 0.0, 1.0, COVER_L);
    let a = index(a, -COVER_AB_MAX, COVER_AB_MAX, COVER_AB);
    let b = index(b, -COVER_AB_MAX, COVER_AB_MAX, COVER_AB);
    ((l * COVER_AB + a) * COVER_AB + b) as u16
}

/// Le point de la case `bin` de [`Coverage`] d'où une recherche mesure la distance à
/// `oklab` : à mi-chemin entre son centre et son point le plus proche de `oklab` (retour du
/// 09/12/2026 : la teinte et la saturation comptant plusieurs fois, l'écart dû aux cases
/// passait la tolérance de départ, une couleur pipetée ne retrouvait plus sa photo ; le
/// point le plus proche, lui, laissait entrer des couleurs lointaines).
fn cover_point(bin: u16, oklab: [f32; 3]) -> [f32; 3] {
    let centre = cover_centre(bin);
    let half = [
        0.5 / COVER_L as f32,
        COVER_AB_MAX / COVER_AB as f32,
        COVER_AB_MAX / COVER_AB as f32,
    ];
    std::array::from_fn(|i| {
        let nearest = oklab[i].clamp(centre[i] - half[i], centre[i] + half[i]);
        (centre[i] + nearest) / 2.0
    })
}

/// Centre d'une case de [`Coverage`].
fn cover_centre(bin: u16) -> [f32; 3] {
    let bin = u32::from(bin);
    let (b, a, l) = (
        bin % COVER_AB,
        bin / COVER_AB % COVER_AB,
        bin / COVER_AB / COVER_AB,
    );
    let ab = |i: u32| -COVER_AB_MAX + (i as f32 + 0.5) * 2.0 * COVER_AB_MAX / COVER_AB as f32;
    [(l as f32 + 0.5) / COVER_L as f32, ab(a), ab(b)]
}

impl Palette {
    /// Part de l'image dont la couleur est à moins de `radius` de `oklab`
    /// ([`search_distance`]) : « contient assez de ce bleu ».
    pub fn share_near(&self, oklab: [f32; 3], radius: f32, settings: &PaletteSettings) -> f32 {
        if !self.coverage.is_empty() {
            return self.coverage.share_within(oklab, radius, settings);
        }
        self.swatches
            .iter()
            .filter(|s| search_distance(s.oklab, oklab, settings) <= radius)
            .map(|s| s.share)
            .sum()
    }

    /// Vrai si l'image est en **noir et blanc** pur : toutes ses couleurs (et ses vrais
    /// pixels, sauf les miettes sous `min_share`) ont un chroma sous `mono.chroma`. Une
    /// image teintée (sépia, virage) ne l'est pas.
    pub fn is_grey(&self, mono: Monochrome, min_share: f32) -> bool {
        if !self.coverage.is_empty() {
            return self.coverage.share_surely_above(mono.chroma) <= min_share;
        }
        self.swatches
            .iter()
            .filter(|s| s.share >= min_share)
            .all(|s| s.hue_chroma().1 < mono.chroma)
    }

    /// Vrai si l'image est monochrome : en noir et blanc (toutes ses couleurs, sauf les
    /// miettes sous `min_share`, ont un chroma sous `mono.chroma`), ou **teintée** (sépia,
    /// virage : les couleurs plus saturées restent sous `mono.toned_chroma` et leurs
    /// teintes dans `mono.hue_spread` degrés, alignées sur une seule teinte). Les recherches
    /// ne mélangent pas monochromes et couleur (retours du 21/11/2026).
    pub fn is_monochrome(&self, mono: Monochrome, min_share: f32) -> bool {
        // Les vrais pixels d'abord (retour du 21/11/2026, vidéo) : un portrait chaud et peu
        // saturé, sur fond sombre, avait toutes ses couleurs moyennes sous le seuil des
        // teintées, alignées ; jugé « sépia », il était écarté d'une recherche de couleur
        // pipetée sur lui. Plus de `min_share` des pixels au-delà de ce seuil : en couleur.
        if !self.coverage.is_empty()
            && self.coverage.share_chroma_above(mono.toned_chroma) > min_share
        {
            return false;
        }
        let mut hues = Vec::new();
        for s in self.swatches.iter().filter(|s| s.share >= min_share) {
            let (hue, chroma) = s.hue_chroma();
            if chroma < mono.chroma {
                continue;
            }
            if chroma >= mono.toned_chroma {
                return false;
            }
            hues.push(hue);
        }
        hue_range(&mut hues) <= mono.hue_spread
    }

    /// Couleur moyenne de l'image (OKLab) : celles de la palette, pondérées par leur part ;
    /// `None` sans couleur.
    pub fn mean(&self) -> Option<[f32; 3]> {
        let total: f32 = self.swatches.iter().map(|s| s.share).sum();
        if total <= 0.0 {
            return None;
        }
        let mut m = [0.0; 3];
        for s in &self.swatches {
            for (k, v) in m.iter_mut().enumerate() {
                *v += s.oklab[k] * s.share / total;
            }
        }
        Some(m)
    }

    /// « Contient ces couleurs » (#492) : coût de la palette face à `query`, plus petit
    /// pour une image qui répond mieux ; `None` si l'une des couleurs manque (plus loin que
    /// la tolérance, voir [`Palette::nearest`]).
    ///
    /// Recherche absolue : la moyenne des distances (une couleur seule : sa distance).
    /// Hiérarchique : chaque couleur compte `query.hierarchy` fois la précédente, et sa
    /// présence (part de l'image à moins de la tolérance) s'y ajoute : l'image où la
    /// 1ʳᵉ couleur est la plus proche et la plus présente passe devant.
    pub fn colours_cost(
        &self,
        query: &ColourQuery,
        settings: &PaletteSettings,
        min_share: f32,
    ) -> Option<f32> {
        let chroma_weight = settings.chroma_weight;
        // Couleur moyenne : la teinte et la saturation surtout, la clarté peu (une photo à
        // dominante bleue mais sombre reste « bleue en moyenne »).
        if let Some(lightness) = query.mean {
            let wanted = *query.colours.first()?;
            let m = self.mean()?;
            let d = ((lightness * (m[0] - wanted[0])).powi(2)
                + (chroma_weight * (m[1] - wanted[1])).powi(2)
                + (chroma_weight * (m[2] - wanted[2])).powi(2))
            .sqrt();
            return (d <= query.radius).then_some(d);
        }
        let (mut sum, mut weights, mut weight) = (0.0, 0.0, 1.0);
        for (rank, &oklab) in query.colours.iter().enumerate() {
            // Hiérarchique : la tolérance s'élargit de rang en rang (idée de l'utilisateur,
            // 23/11/2026 : la première couleur plus précise que la dernière).
            let radius = match query.hierarchy {
                Some(_) => query.radius * (1.0 + query.widen * rank as f32),
                None => query.radius,
            };
            let d = self.nearest(oklab, settings, min_share)?;
            if d > radius {
                return None;
            }
            // Hiérarchique : la présence d'abord (mesuré le 23/11/2026 sur 300 photos :
            // la proximité, ajoutée à part égale, l'emportait, et l'ordre changeait à
            // peine), la proximité (rapportée à la tolérance) pour départager.
            let cost = match query.hierarchy {
                None => d,
                Some(_) => {
                    let share = self.share_near(oklab, radius, settings);
                    (1.0 - share) + query.proximity * d / radius.max(1e-6)
                }
            };
            sum += weight * cost;
            weights += weight;
            if let Some(h) = query.hierarchy {
                weight *= h.clamp(0.0, 1.0);
            }
        }
        (weights > 0.0).then_some(sum / weights)
    }

    /// Distance de la couleur de la palette la plus proche de `oklab` (comptée comme
    /// [`distance`]), parmi celles d'au moins `min_share` de l'image ; `None` s'il n'y en a
    /// aucune. « Contient cette couleur » : plus elle est petite, plus l'image la contient.
    pub fn nearest(
        &self,
        oklab: [f32; 3],
        settings: &PaletteSettings,
        min_share: f32,
    ) -> Option<f32> {
        // La vraie part des pixels proches (couverture), sinon les couleurs de la palette.
        if !self.coverage.is_empty() {
            return self.coverage.reach(oklab, settings, min_share);
        }
        self.swatches
            .iter()
            .filter(|s| s.share >= min_share)
            .map(|s| search_distance(s.oklab, oklab, settings))
            .min_by(f32::total_cmp)
    }

    /// Format binaire du cache d'analyse : version, nombre de couleurs, puis pour chacune
    /// L, a, b et sa part (f32).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(5 + self.swatches.len() * 16);
        out.extend_from_slice(&VERSION.to_le_bytes());
        self.write_body(&mut out);
        // Puis la palette perçue (version 3) : 1 et son corps, ou 0.
        match &self.perceived {
            Some(p) => {
                out.push(1);
                p.write_body(&mut out);
            }
            None => out.push(0),
        }
        out
    }

    /// Les couleurs et la couverture, sans la version ni la palette perçue.
    fn write_body(&self, out: &mut Vec<u8>) {
        out.push(self.swatches.len() as u8);
        for s in &self.swatches {
            for v in s.oklab.iter().chain([&s.share]) {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        // Puis la couverture : nombre de points, nombre de cases, (case, points) en u16.
        out.extend_from_slice(&self.coverage.total.to_le_bytes());
        out.extend_from_slice(&(self.coverage.bins.len() as u32).to_le_bytes());
        for &(bin, n) in &self.coverage.bins {
            out.extend_from_slice(&bin.to_le_bytes());
            out.extend_from_slice(&n.to_le_bytes());
        }
    }

    /// Relit [`Palette::to_bytes`] ; `None` si l'entrée est illisible ou d'une autre
    /// version.
    pub fn from_bytes(bytes: &[u8]) -> Option<Palette> {
        let version = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
        if version != VERSION {
            return None;
        }
        let (mut palette, used) = Palette::read_body(bytes.get(4..)?)?;
        let rest = bytes.get(4 + used..)?;
        palette.perceived = match rest.first()? {
            1 => Some(Box::new(Palette::read_body(&rest[1..])?.0)),
            _ => None,
        };
        Some(palette)
    }

    /// Relit [`Palette::write_body`] ; la palette et les octets lus.
    fn read_body(bytes: &[u8]) -> Option<(Palette, usize)> {
        let n = *bytes.first()? as usize;
        let body = bytes.get(1..1 + n * 16)?;
        let f = |i: usize| f32::from_le_bytes(body[i * 4..i * 4 + 4].try_into().unwrap());
        let swatches = (0..n)
            .map(|k| Swatch {
                oklab: [f(k * 4), f(k * 4 + 1), f(k * 4 + 2)],
                share: f(k * 4 + 3),
            })
            .collect();
        let rest = bytes.get(1 + n * 16..)?;
        let u32_at = |i: usize| Some(u32::from_le_bytes(rest.get(i..i + 4)?.try_into().ok()?));
        let total = u32_at(0)?;
        let count = u32_at(4)? as usize;
        let body = rest.get(8..8 + count * 4)?;
        let u16_at = |i: usize| u16::from_le_bytes([body[i], body[i + 1]]);
        let bins = (0..count)
            .map(|k| (u16_at(k * 4), u16_at(k * 4 + 2)))
            .collect();
        Some((
            Palette {
                swatches,
                coverage: Coverage { bins, total },
                perceived: None,
            },
            1 + n * 16 + 8 + count * 4,
        ))
    }

    /// Cette palette, ou en couleurs perçues avec `perceived` (la sienne, si elle en a).
    pub fn view(&self, perceived: bool) -> &Palette {
        match &self.perceived {
            Some(p) if perceived => p,
            _ => self,
        }
    }
}

/// Palette de `bitmap` (espace de travail de `tri`).
pub fn extract(bitmap: &Bitmap, settings: &PaletteSettings) -> Palette {
    let samples = sample(bitmap, settings.side.max(1));
    let k = settings.colors.clamp(1, 16);
    if samples.is_empty() {
        return Palette::default();
    }
    // Par familles de teintes, comme la vue en grand (retour du 09/12/2026 : le panneau et
    // les recherches gardaient l'ancien calcul ; un pull mauve sourd parmi des gris n'y
    // était pas).
    let fam: Vec<[f32; 3]> = samples.iter().map(|&p| to_family(p, settings)).collect();
    let scaled = cluster_best_halves(&fam, k, settings.iterations);
    let centres = member_means(&fam, &scaled, &samples, None);
    let mut counts = vec![0usize; scaled.len()];
    for p in &fam {
        counts[nearest(&scaled, *p)] += 1;
    }
    let total = samples.len() as f32;
    let mut swatches: Vec<Swatch> = centres
        .into_iter()
        .zip(counts)
        .filter(|(_, n)| *n > 0)
        .map(|(oklab, n)| Swatch {
            oklab,
            share: n as f32 / total,
        })
        .collect();
    merge_close(&mut swatches, settings.merge);
    // Les miettes comme en « Auto » (`crumbs`).
    swatches.retain(|s| s.share >= settings.crumbs);
    let kept: f32 = swatches.iter().map(|s| s.share).sum();
    if kept > 0.0 {
        for s in &mut swatches {
            s.share /= kept;
        }
    }
    swatches.sort_by(|a, b| b.share.total_cmp(&a.share));
    Palette {
        swatches,
        coverage: Coverage::from_samples(&samples),
        perceived: None,
    }
}

/// Distance entre deux palettes (0 : identiques) : coût de transport de leurs parts, en
/// servant d'abord les couples de couleurs les plus proches (approche gloutonne de
/// l'« Earth Mover's Distance », exacte dans les cas simples et toujours au moins aussi
/// grande que la vraie). Distances entre couleurs dans OKLab, teinte et saturation (a, b)
/// comptées `chroma_weight` fois (1 : OKLab tel quel). Une palette vide : distance
/// infinie.
pub fn distance(a: &Palette, b: &Palette, chroma_weight: f32) -> f32 {
    if a.swatches.is_empty() || b.swatches.is_empty() {
        return f32::INFINITY;
    }
    let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
    for (i, x) in a.swatches.iter().enumerate() {
        for (j, y) in b.swatches.iter().enumerate() {
            pairs.push((weighted_distance(x.oklab, y.oklab, chroma_weight), i, j));
        }
    }
    pairs.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut left_a: Vec<f32> = a.swatches.iter().map(|s| s.share).collect();
    let mut left_b: Vec<f32> = b.swatches.iter().map(|s| s.share).collect();
    let mut cost = 0.0;
    for (d, i, j) in pairs {
        let flow = left_a[i].min(left_b[j]);
        if flow > 0.0 {
            cost += flow * d;
            left_a[i] -= flow;
            left_b[j] -= flow;
        }
    }
    cost
}

/// « Palettes proches » (#492) : les éléments de `items` dont la palette est à moins de
/// `threshold` de la référence, du plus proche au plus lointain (ordre gardé à distance
/// égale). `distance` dit, pour chacun : `None` s'il n'a pas de palette possible (une photo
/// sans rendu fini) — retiré ; `Some(None)` si elle n'est pas encore calculée — **gardé, à
/// la fin**, sans quoi elle ne serait jamais calculée (le calcul en fond ne voit que la
/// liste affichée) ; `Some(Some(d))` sinon.
pub fn rank_similar<T>(
    items: Vec<T>,
    distance: impl Fn(&T) -> Option<Option<f32>>,
    threshold: f32,
) -> Vec<T> {
    rank_similar_by(items, distance, threshold, false)
}

/// [`rank_similar`], du plus lointain au plus proche avec `descending` (tri inversé) ;
/// ceux pas encore calculés toujours à la fin.
pub fn rank_similar_by<T>(
    items: Vec<T>,
    distance: impl Fn(&T) -> Option<Option<f32>>,
    threshold: f32,
    descending: bool,
) -> Vec<T> {
    let mut known: Vec<(f32, T)> = Vec::new();
    let mut unknown: Vec<T> = Vec::new();
    for item in items {
        match distance(&item) {
            None => {}
            Some(None) => unknown.push(item),
            Some(Some(d)) if d <= threshold => known.push((d, item)),
            Some(Some(_)) => {}
        }
    }
    known.sort_by(|a, b| a.0.total_cmp(&b.0));
    if descending {
        known.reverse();
    }
    known.into_iter().map(|(_, t)| t).chain(unknown).collect()
}

/// Comme [`rank_similar`], sans trier (#492, 23/11/2026 : le filtre filtre, le tri trie) :
/// les éléments gardés restent dans leur ordre, ceux dont la palette n'est pas encore
/// calculée à leur place.
pub fn keep_similar<T>(
    items: Vec<T>,
    distance: impl Fn(&T) -> Option<Option<f32>>,
    threshold: f32,
) -> Vec<T> {
    items
        .into_iter()
        .filter(|item| match distance(item) {
            None => false,
            Some(None) => true,
            Some(Some(d)) => d <= threshold,
        })
        .collect()
}

/// Lit une couleur `#rrggbb` (ou `rrggbb`) ; `None` sinon.
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// « Contient ces couleurs » (#492) : les couleurs cherchées (OKLab, la plus importante
/// d'abord), la tolérance, et `hierarchy` : `None` pour une recherche absolue (toutes
/// pèsent pareil), sinon le poids de chacune face à la précédente.
#[derive(Clone, Debug, PartialEq)]
pub struct ColourQuery {
    /// Couleurs cherchées, en OKLab, la plus importante d'abord.
    pub colours: Vec<[f32; 3]>,
    /// Tolérance : distance au plus de chaque couleur (voir [`Palette::nearest`]).
    pub radius: f32,
    /// `None` : recherche absolue ; sinon poids de chaque couleur face à la précédente.
    pub hierarchy: Option<f32>,
    /// Recherche hiérarchique : poids de la proximité face à la présence.
    pub proximity: f32,
    /// Recherche hiérarchique : la tolérance de chaque couleur, plus large de cette part
    /// de celle de la première à chaque rang (0,25 : la 2ᵉ ×1,25, la 3ᵉ ×1,5…).
    pub widen: f32,
    /// Recherche de la couleur **moyenne** (#492, 23/11/2026) : `Some(poids de la
    /// clarté)`, la première couleur seule comparée à la moyenne de l'image (voir
    /// [`Palette::mean`]) ; `None` sinon.
    pub mean: Option<f32>,
}

/// Seuils de « monochrome » (voir [`Palette::is_monochrome`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monochrome {
    /// Chroma sous lequel une couleur est un gris.
    pub chroma: f32,
    /// Chroma au plus d'une image teintée (sépia).
    pub toned_chroma: f32,
    /// Écart de teintes au plus d'une image teintée (degrés).
    pub hue_spread: f32,
}

impl PaletteSettings {
    /// Les seuils de « monochrome » de ces réglages.
    pub fn monochrome(&self) -> Monochrome {
        Monochrome {
            chroma: self.mono_chroma,
            toned_chroma: self.mono_toned_chroma,
            hue_spread: self.mono_hue_spread,
        }
    }
}

/// Étendue de teintes (degrés) sur le cercle : le plus petit arc qui les contient toutes
/// (0 sans teinte ou pour une seule).
fn hue_range(hues: &mut [f32]) -> f32 {
    if hues.len() < 2 {
        return 0.0;
    }
    hues.sort_by(f32::total_cmp);
    let mut largest_gap = 360.0 - (hues[hues.len() - 1] - hues[0]);
    for w in hues.windows(2) {
        largest_gap = largest_gap.max(w[1] - w[0]);
    }
    360.0 - largest_gap
}

/// Distance des recherches de couleur (« contient cette couleur », retour du 09/12/2026 :
/// un ocre pipeté retrouvait des portraits sans jaune, leurs ombres de peau orangées étant
/// proches en OKLab) : l'écart de clarté, de saturation (chroma) et de **teinte** séparés,
/// comptés `colour_lightness`, `colour_chroma` et `colour_hue` fois, ces deux derniers
/// adoucis quand la saturation monte (divisés par 1 + `colour_damping` × le chroma moyen,
/// comme CIEDE2000 : deux bleus très saturés à deux degrés l'un de l'autre restent
/// voisins). L'écart de teinte est proportionnel à la saturation : deux gris voisins
/// restent voisins (les familles de teintes, essayées d'abord, les séparaient : 0,22).
pub fn search_distance(a: [f32; 3], b: [f32; 3], settings: &PaletteSettings) -> f32 {
    let (ca, cb) = (a[1].hypot(a[2]), b[1].hypot(b[2]));
    let dab2 = (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    let dc = ca - cb;
    let dh2 = (dab2 - dc * dc).max(0.0);
    let soften = 1.0 + settings.colour_damping * (ca + cb) / 2.0;
    ((settings.colour_lightness * (a[0] - b[0])).powi(2)
        + (settings.colour_chroma * dc / soften).powi(2)
        + (settings.colour_hue / soften).powi(2) * dh2)
        .sqrt()
}

/// Distance dans OKLab, a et b comptés `chroma_weight` fois.
pub fn weighted_distance(a: [f32; 3], b: [f32; 3], chroma_weight: f32) -> f32 {
    let w = chroma_weight;
    ((a[0] - b[0]).powi(2) + (w * (a[1] - b[1])).powi(2) + (w * (a[2] - b[2])).powi(2)).sqrt()
}

/// Distance euclidienne dans OKLab.
pub fn oklab_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// La couleur `oklab` ramenée dans le gamut sRGB en gardant sa clarté et sa teinte : son
/// chroma réduit juste assez (une couleur trop saturée pour l'écran, coupée composante par
/// composante, changeait de teinte et faisait des taches au bord de la roue du sélecteur).
pub fn gamut_map(oklab: [f32; 3]) -> [f32; 3] {
    let inside = |c: [f32; 3]| {
        oklab_to_linear_srgb(c)
            .iter()
            .all(|v| (-1e-4..=1.0 + 1e-4).contains(v))
    };
    if inside(oklab) {
        return oklab;
    }
    let [l, a, b] = oklab;
    let l = l.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if inside([l, a * mid, b * mid]) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    [l, a * lo, b * lo]
}

/// Liens entre images voisines pour **empiler par palette** (#492, idée de l'utilisateur,
/// 21/11/2026 : séparer les séries, un éclairage, un fond, plutôt que les rafales) : la
/// distance de leurs palettes ramenée à l'échelle des empreintes (`settings.stack_scale`),
/// avec l'écart de temps de prise de vue (`times`, de leurs empreintes). Une palette
/// inconnue : pas de lien (coupé, comme une empreinte manquante).
pub fn stack_links(
    palettes: &[Option<&Palette>],
    times: &[Option<i64>],
    settings: &PaletteSettings,
) -> Vec<Option<crate::similarity::Link>> {
    palettes
        .windows(2)
        .enumerate()
        .map(|(i, w)| {
            let (a, b) = (w[0]?, w[1]?);
            let d = distance(a, b, settings.chroma_weight);
            let gap_s = match (
                times.get(i).copied().flatten(),
                times.get(i + 1).copied().flatten(),
            ) {
                (Some(x), Some(y)) => Some((y - x).abs() as f32),
                _ => None,
            };
            Some(crate::similarity::Link {
                distance: (d / settings.stack_scale.max(1e-6)).min(1.0),
                gap_s,
            })
        })
        .collect()
}

/// Clé du seuil « palettes proches » retenu par dossier.
const SIMILAR_KEY: &str = "palette-similar";
/// Clé de la tolérance « contient cette couleur » retenue par dossier.
const COLOUR_KEY: &str = "palette-colour";

/// Seuil « palettes proches » retenu pour le dossier `dir` (comme les autres curseurs).
pub fn folder_threshold(data: Option<&std::path::Path>, dir: &std::path::Path) -> Option<f32> {
    crate::store::value(data, dir, SIMILAR_KEY)
}

/// Retient le seuil « palettes proches » pour `dir` ; `None` : l'oublie (valeur de départ).
pub fn remember_threshold(
    data: Option<&std::path::Path>,
    dir: &std::path::Path,
    value: Option<f32>,
) -> std::io::Result<()> {
    crate::store::set_value(data, dir, SIMILAR_KEY, value)
}

/// Tolérance « contient cette couleur » retenue pour le dossier `dir`.
pub fn folder_radius(data: Option<&std::path::Path>, dir: &std::path::Path) -> Option<f32> {
    crate::store::value(data, dir, COLOUR_KEY)
}

/// Retient la tolérance « contient cette couleur » pour `dir` ; `None` : l'oublie.
pub fn remember_radius(
    data: Option<&std::path::Path>,
    dir: &std::path::Path,
    value: Option<f32>,
) -> std::io::Result<()> {
    crate::store::set_value(data, dir, COLOUR_KEY, value)
}

/// Un pixel 8 bits de l'espace de travail, en OKLab.
pub fn working_to_oklab(rgb: [u8; 3]) -> [f32; 3] {
    let linear = rgb.map(|c| decode_srgb(f32::from(c) / 255.0));
    linear_srgb_to_oklab(colour::working_to_srgb_linear(linear))
}

/// Un pixel sRGB 8 bits (une couleur tapée `#rrggbb`), en OKLab.
pub fn srgb_to_oklab(rgb: [u8; 3]) -> [f32; 3] {
    linear_srgb_to_oklab(rgb.map(|c| decode_srgb(f32::from(c) / 255.0)))
}

/// [`cluster`], chaque point pesant `weights[i]` dans le calcul des centres (`None` : 1).
fn cluster_weighted(
    samples: &[[f32; 3]],
    weights: Option<&[f32]>,
    k: usize,
    iterations: u32,
) -> (Vec<[f32; 3]>, Vec<usize>) {
    cluster_from(samples, weights, initial_centres(samples, k), iterations)
}

/// [`cluster_weighted`] partie de deux départs, le sien et des centres aussi éloignés
/// que possible les uns des autres ([`spread_centres`]) : le meilleur des deux (plus
/// petite somme des carrés des écarts). Pour la vue par palette (retour du 24/11/2026 :
/// les k-moyennes restaient prises dans un minimum local, une chemise claire avec le fond
/// sombre plutôt qu'avec le visage) ; les palettes du cache gardent un seul départ.
fn cluster_best(
    samples: &[[f32; 3]],
    weights: Option<&[f32]>,
    k: usize,
    iterations: u32,
) -> Vec<[f32; 3]> {
    let cost = |centres: &[[f32; 3]]| -> f64 {
        samples
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let c = centres[nearest(centres, *p)];
                let w = f64::from(weights.map_or(1.0, |w| w[i]));
                w * f64::from(oklab_distance(*p, c).powi(2))
            })
            .sum()
    };
    let a = cluster_weighted(samples, weights, k, iterations).0;
    let b = cluster_from(samples, weights, spread_centres(samples, k), iterations).0;
    if cost(&b) < cost(&a) { b } else { a }
}

/// [`cluster_best`] avec un troisième départ, par découpages ([`split_centres`]), le
/// meilleur des trois gardé : pour « Auto » (retour du 06/12/2026 : 90 % de sombres de deux
/// teintes et quelques clairs variés, les deux départs mettaient un centre sur chaque
/// clair et laissaient les sombres ensemble, coincés là).
fn cluster_best_split(samples: &[[f32; 3]], k: usize, iterations: u32) -> Vec<[f32; 3]> {
    let cost = |centres: &[[f32; 3]]| -> f64 {
        samples
            .iter()
            .map(|p| f64::from(oklab_distance(*p, centres[nearest(centres, *p)]).powi(2)))
            .sum()
    };
    let best = cluster_best(samples, None, k, iterations);
    let split = split_centres(samples, k, iterations);
    if split.len() == k && cost(&split) < cost(&best) {
        split
    } else {
        best
    }
}

/// Départ par découpages : un centre (la moyenne), puis tant qu'il en manque, le groupe
/// qui coûte le plus (somme des carrés des écarts) reçoit un second centre, son point le
/// plus éloigné, et les k-moyennes reprennent. Les grandes masses sont coupées d'abord.
fn split_centres(samples: &[[f32; 3]], k: usize, iterations: u32) -> Vec<[f32; 3]> {
    let n = samples.len() as f32;
    if samples.is_empty() {
        return Vec::new();
    }
    let mean = samples.iter().fold([0.0f32; 3], |m, p| {
        [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n]
    });
    let mut centres = vec![mean];
    while centres.len() < k {
        let members: Vec<usize> = samples.iter().map(|p| nearest(&centres, *p)).collect();
        let mut cost = vec![0.0f64; centres.len()];
        let mut far = vec![(0.0f32, None::<usize>); centres.len()];
        for (i, (&m, p)) in members.iter().zip(samples).enumerate() {
            let d = oklab_distance(*p, centres[m]);
            cost[m] += f64::from(d * d);
            if d > far[m].0 {
                far[m] = (d, Some(i));
            }
        }
        let worst = (0..centres.len())
            .max_by(|&a, &b| cost[a].total_cmp(&cost[b]))
            .unwrap_or(0);
        let Some(i) = far[worst].1 else {
            break;
        };
        centres.push(samples[i]);
        centres = cluster_from(samples, None, centres, iterations).0;
    }
    centres
}

/// [`cluster_best`] avec un troisième départ, par moitiés ([`halves_centres`]), le meilleur
/// des trois gardé : pour les familles de teintes ([`to_family`], retour du 09/12/2026 : le
/// départ par le point le plus éloigné prenait un pixel isolé, et les gris restaient
/// ensemble).
fn cluster_best_halves(samples: &[[f32; 3]], k: usize, iterations: u32) -> Vec<[f32; 3]> {
    let cost = |centres: &[[f32; 3]]| -> f64 {
        samples
            .iter()
            .map(|p| f64::from(oklab_distance(*p, centres[nearest(centres, *p)]).powi(2)))
            .sum()
    };
    let best = cluster_best(samples, None, k, iterations);
    let halves = halves_centres(samples, k, iterations);
    if halves.len() == k && cost(&halves) < cost(&best) {
        halves
    } else {
        best
    }
}

/// Départ par moitiés : un centre (la moyenne), puis tant qu'il en manque, le groupe qui
/// coûte le plus est coupé en deux le long de son axe principal (les moyennes de ses deux
/// moitiés), et les k-moyennes reprennent.
fn halves_centres(samples: &[[f32; 3]], k: usize, iterations: u32) -> Vec<[f32; 3]> {
    let mean_of = |idx: &[usize]| -> [f32; 3] {
        let n = idx.len().max(1) as f32;
        idx.iter().fold([0.0f32; 3], |m, &i| {
            let p = samples[i];
            [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n]
        })
    };
    if samples.is_empty() {
        return Vec::new();
    }
    let all: Vec<usize> = (0..samples.len()).collect();
    let mut centres = vec![mean_of(&all)];
    while centres.len() < k {
        let members: Vec<usize> = samples.iter().map(|p| nearest(&centres, *p)).collect();
        let mut cost = vec![0.0f64; centres.len()];
        for (&m, p) in members.iter().zip(samples) {
            cost[m] += f64::from(oklab_distance(*p, centres[m]).powi(2));
        }
        let worst = (0..centres.len())
            .max_by(|&a, &b| cost[a].total_cmp(&cost[b]))
            .unwrap_or(0);
        let group: Vec<usize> = (0..samples.len())
            .filter(|&i| members[i] == worst)
            .collect();
        let m = mean_of(&group);
        // Axe principal (itérations de puissance sur la covariance, départ fixe).
        let mut cov = [[0.0f64; 3]; 3];
        for &i in &group {
            let d: [f64; 3] = std::array::from_fn(|c| f64::from(samples[i][c] - m[c]));
            for (r, row) in cov.iter_mut().enumerate() {
                for (c, v) in row.iter_mut().enumerate() {
                    *v += d[r] * d[c];
                }
            }
        }
        let mut axis = [1.0f64, 0.7, 0.4];
        for _ in 0..30 {
            let next: [f64; 3] = std::array::from_fn(|r| (0..3).map(|c| cov[r][c] * axis[c]).sum());
            let norm = next.iter().map(|v| v * v).sum::<f64>().sqrt();
            if norm <= 1e-12 {
                break;
            }
            axis = next.map(|v| v / norm);
        }
        let side = |i: usize| -> bool {
            (0..3)
                .map(|c| f64::from(samples[i][c] - m[c]) * axis[c])
                .sum::<f64>()
                > 0.0
        };
        let (a, b): (Vec<usize>, Vec<usize>) = group.iter().partition(|&&i| side(i));
        if a.is_empty() || b.is_empty() {
            break;
        }
        centres[worst] = mean_of(&b);
        centres.push(mean_of(&a));
        centres = cluster_from(samples, None, centres, iterations).0;
    }
    centres
}

/// Centres de départ éloignés : le point le plus sombre, puis à chaque fois le point le
/// plus loin des centres déjà pris (sans hasard).
fn spread_centres(samples: &[[f32; 3]], k: usize) -> Vec<[f32; 3]> {
    let Some(&first) = samples.iter().min_by(|a, b| a[0].total_cmp(&b[0])) else {
        return Vec::new();
    };
    let mut centres = vec![first];
    let mut nearest_sq: Vec<f32> = samples
        .iter()
        .map(|p| oklab_distance(*p, first).powi(2))
        .collect();
    while centres.len() < k {
        let Some((i, &d)) = nearest_sq
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
        else {
            break;
        };
        if d <= 1e-12 {
            break;
        }
        let c = samples[i];
        centres.push(c);
        for (n, p) in nearest_sq.iter_mut().zip(samples) {
            *n = n.min(oklab_distance(*p, c).powi(2));
        }
    }
    centres
}

/// Les centres et le nombre de points de chacun.
fn cluster_counts(samples: &[[f32; 3]], centres: Vec<[f32; 3]>) -> (Vec<[f32; 3]>, Vec<usize>) {
    let mut counts = vec![0usize; centres.len()];
    for p in samples {
        counts[nearest(&centres, *p)] += 1;
    }
    (centres, counts)
}

/// Teintes isolées gardées (retour du 09/12/2026) : les k-moyennes comptent des surfaces ;
/// un bonnet rouge (5 % de l'image) coûtait moins fondu dans le brun des ombres que deux
/// tons de pull confondus, et disparaissait sous 6 couleurs, alors que l'œil le retient.
/// Tant que des points saturés (chroma d'au moins `mono_toned_chroma`), d'une même teinte,
/// à plus de `distinct_gap` (a, b) de leur couleur et pesant au moins `distinct_share` de
/// l'image restent, ils prennent la place de la couleur la moins coûteuse à retirer (ses
/// points rejoignant leur deuxième couleur), puis les k-moyennes reprennent. `flat` : chaque
/// point en OKLab (teinte et chroma mesurés là, une couleur étant la moyenne de ses
/// points) ; sans teinte isolée, `centres` est rendu tel quel.
fn keep_distinct_hues(
    samples: &[[f32; 3]],
    weights: Option<&[f32]>,
    mut centres: Vec<[f32; 3]>,
    settings: &PaletteSettings,
    flat: &[[f32; 3]],
) -> Vec<[f32; 3]> {
    let k = centres.len();
    if k < 2 || samples.is_empty() || settings.distinct_share <= 0.0 {
        return centres;
    }
    let weight = |i: usize| weights.map_or(1.0, |w| w[i]);
    let total: f32 = (0..samples.len()).map(weight).sum();
    if total <= 0.0 {
        return centres;
    }
    let gap = settings.distinct_gap;
    let ab = |p: [f32; 3], q: [f32; 3]| ((p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
    let mut kept: Vec<usize> = Vec::new();
    for _ in 1..k {
        let members: Vec<usize> = samples.iter().map(|p| nearest(&centres, *p)).collect();
        let plain_centres = member_means(samples, &centres, flat, weights);
        let orphans = isolated(flat, &plain_centres, &members, settings);
        let share = |set: &[usize]| set.iter().map(|&i| weight(i)).sum::<f32>() / total;
        if share(&orphans) < settings.distinct_share {
            break;
        }
        // La teinte la plus fournie parmi eux (sur 400 points au plus), et ses voisins.
        let stride = (orphans.len() / 400).max(1);
        let Some(&seed) = orphans.iter().step_by(stride).max_by_key(|&&i| {
            orphans
                .iter()
                .filter(|&&j| ab(flat[i], flat[j]) < gap / 2.0)
                .count()
        }) else {
            break;
        };
        let group: Vec<usize> = orphans
            .iter()
            .copied()
            .filter(|&j| ab(flat[seed], flat[j]) < gap / 2.0)
            .collect();
        if share(&group) < settings.distinct_share {
            break;
        }
        let gw: f32 = group.iter().map(|&i| weight(i)).sum();
        let mut mean = [0.0f32; 3];
        for &i in &group {
            for (c, m) in mean.iter_mut().enumerate() {
                *m += samples[i][c] * weight(i) / gw;
            }
        }
        // La couleur la moins coûteuse à retirer, hors celles déjà gardées ainsi.
        let mut cost = vec![0.0f64; k];
        for (i, (&m, p)) in members.iter().zip(samples).enumerate() {
            let second = centres
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != m)
                .map(|(_, c)| oklab_distance(*p, *c).powi(2))
                .fold(f32::INFINITY, f32::min);
            cost[m] += f64::from(weight(i) * (second - oklab_distance(*p, centres[m]).powi(2)));
        }
        let Some(drop) = (0..k)
            .filter(|j| !kept.contains(j))
            .min_by(|&a, &b| cost[a].total_cmp(&cost[b]))
        else {
            break;
        };
        let mut next = centres.clone();
        next[drop] = mean;
        let next = cluster_from(samples, weights, next, settings.iterations).0;
        // Gardé seulement si moins de points restent sans leur teinte (sinon, la couleur
        // retirée était elle-même une teinte à part : on garde la répartition d'avant).
        let members: Vec<usize> = samples.iter().map(|p| nearest(&next, *p)).collect();
        let plain_next = member_means(samples, &next, flat, weights);
        if share(&isolated(flat, &plain_next, &members, settings)) >= share(&orphans) {
            break;
        }
        centres = next;
        kept.push(drop);
    }
    centres
}

/// Couleur (OKLab, d'après `flat`) de chaque centre : la moyenne de ses points (`samples`,
/// espace du calcul), pondérée ; un centre sans point prend celle du point le plus proche.
fn member_means(
    samples: &[[f32; 3]],
    centres: &[[f32; 3]],
    flat: &[[f32; 3]],
    weights: Option<&[f32]>,
) -> Vec<[f32; 3]> {
    let mut sums = vec![[0.0f64; 4]; centres.len()];
    for (i, p) in samples.iter().enumerate() {
        let w = f64::from(weights.map_or(1.0, |w| w[i]));
        let s = &mut sums[nearest(centres, *p)];
        for c in 0..3 {
            s[c] += w * f64::from(flat[i][c]);
        }
        s[3] += w;
    }
    sums.iter()
        .zip(centres)
        .map(|(s, c)| {
            if s[3] > 0.0 {
                [
                    (s[0] / s[3]) as f32,
                    (s[1] / s[3]) as f32,
                    (s[2] / s[3]) as f32,
                ]
            } else {
                let i = (0..samples.len())
                    .min_by(|&a, &b| {
                        oklab_distance(samples[a], *c).total_cmp(&oklab_distance(samples[b], *c))
                    })
                    .unwrap_or(0);
                flat.get(i).copied().unwrap_or(*c)
            }
        })
        .collect()
}

/// Espace des **familles de teintes** de la vue par palette (retour du 09/12/2026 : une
/// peau rosée allait avec le pull kaki, plus proche en clarté et en saturation, quand
/// l'œil la range avec le bonnet rouge, de même teinte) : la teinte d'abord, pleine dès
/// que la couleur sort des gris (chroma au-delà de `family_grey`, rampe `family_ramp`),
/// plus `family_chroma` fois le chroma ; la clarté comptée `family_lightness` fois. Les
/// gris n'ont plus de teinte (leur bruit ne les sépare pas).
fn to_family(p: [f32; 3], settings: &PaletteSettings) -> [f32; 3] {
    let l = settings.family_lightness * p[0];
    let c = p[1].hypot(p[2]);
    if c <= 1e-6 {
        return [l, 0.0, 0.0];
    }
    let over = (c - settings.family_grey).max(0.0);
    let r = over / (over + settings.family_ramp.max(1e-6)) + settings.family_chroma * c;
    [l, r * p[1] / c, r * p[2] / c]
}

/// Les points (OKLab) saturés, à plus de `distinct_gap` en teinte et saturation (a, b) de
/// leur couleur (`members[i]` dans `centres`, OKLab) : une teinte que la palette ne rend
/// pas ([`keep_distinct_hues`]).
fn isolated(
    points: &[[f32; 3]],
    centres: &[[f32; 3]],
    members: &[usize],
    settings: &PaletteSettings,
) -> Vec<usize> {
    (0..points.len())
        .filter(|&i| {
            let (p, c) = (points[i], centres[members[i]]);
            p[1].hypot(p[2]) >= settings.mono_toned_chroma
                && (p[1] - c[1]).hypot(p[2] - c[2]) >= settings.distinct_gap
        })
        .collect()
}

/// Les k-moyennes à partir de `centres`.
fn cluster_from(
    samples: &[[f32; 3]],
    weights: Option<&[f32]>,
    mut centres: Vec<[f32; 3]>,
    iterations: u32,
) -> (Vec<[f32; 3]>, Vec<usize>) {
    let mut members = vec![0usize; samples.len()];
    for _ in 0..iterations.max(1) {
        for (m, p) in members.iter_mut().zip(samples) {
            *m = nearest(&centres, *p);
        }
        let mut sums = vec![[0.0f64; 4]; centres.len()];
        for (i, (m, p)) in members.iter().zip(samples).enumerate() {
            let w = f64::from(weights.map_or(1.0, |w| w[i]));
            let s = &mut sums[*m];
            s[0] += w * f64::from(p[0]);
            s[1] += w * f64::from(p[1]);
            s[2] += w * f64::from(p[2]);
            s[3] += w;
        }
        let mut moved = false;
        for (c, s) in centres.iter_mut().zip(&sums) {
            if s[3] > 0.0 {
                let next = [
                    (s[0] / s[3]) as f32,
                    (s[1] / s[3]) as f32,
                    (s[2] / s[3]) as f32,
                ];
                moved |= oklab_distance(next, *c) > 1e-5;
                *c = next;
            }
        }
        if !moved {
            break;
        }
    }
    let mut counts = vec![0usize; centres.len()];
    for p in samples {
        counts[nearest(&centres, *p)] += 1;
    }
    (centres, counts)
}

/// Vue « par palette » (#492, idée de l'utilisateur, 23/11/2026) : l'image en `k`
/// couleurs, chaque pixel remplacé par la plus proche (OKLab) des `k` couleurs principales
/// de l'image (k-moyennes sans fusion ni miettes, comme [`extract`]) ; `k = 1` : sa
/// couleur moyenne, la dominante. Voir les rapports de masses colorées. Renvoie l'image
/// (même taille, espace de travail) et ses couleurs, les plus présentes d'abord (part
/// des pixels).
pub fn posterize(bitmap: &Bitmap, k: usize, settings: &PaletteSettings) -> (Bitmap, Vec<Swatch>) {
    posterize_with(bitmap, k, settings, false)
}

/// [`posterize`], en **couleurs perçues** avec `perceived` (expérience du 23/11/2026, idée
/// de l'utilisateur : sous une lumière violette, un visage beige rosé paraît orange) :
/// chaque pixel est vu après adaptation à la lumière de son entourage (une part
/// `perceived_adaptation` de la teinte moyenne d'un voisinage de `perceived_surround` du
/// grand côté, retirée en OKLab), et les zones qui tranchent sur leur entourage pèsent
/// plus (`perceived_salience`) dans le choix des couleurs. `k = 0` : l'image perçue,
/// sans réduction.
pub fn posterize_with(
    bitmap: &Bitmap,
    k: usize,
    settings: &PaletteSettings,
    perceived: bool,
) -> (Bitmap, Vec<Swatch>) {
    if perceived {
        return posterize_perceived(bitmap, k, settings);
    }
    posterize_in(bitmap, k, settings, false)
}

/// [`posterize`], les couleurs choisies **comme l'œil les voit dans les ombres**
/// ([`shade_distance`] : teintes rapportées à la clarté), pour « Auto » (retour du
/// 06/12/2026 : sur une photo sombre, un pull bleu nuit et un fond jaune foncé tombaient
/// dans la même couleur dès ce choix, les 8 couleurs dépensées sur le visage).
pub fn posterize_shaded(
    bitmap: &Bitmap,
    k: usize,
    settings: &PaletteSettings,
) -> (Bitmap, Vec<Swatch>) {
    posterize_in(bitmap, k, settings, uses_shade(settings))
}

/// Vrai si la vue en grand et « Auto » choisissent leurs couleurs dans l'espace des ombres
/// : demandé (`shadow_space`), ou la clarté renforcée (« Masses », une étude de valeurs) ;
/// sinon par familles de teintes ([`to_family`], retour du 09/12/2026).
fn uses_shade(settings: &PaletteSettings) -> bool {
    settings.shadow_space || (settings.posterize_lightness - 1.0).abs() >= 1e-3
}

/// Un point OKLab dans l'espace où la vue en grand choisit ses couleurs ([`uses_shade`]) :
/// les retouches qui suivent ([`merge_soft`], [`settle_ambiguous`]) jugent là aussi (retour
/// du 09/12/2026 : jugée dans les ombres, la peau choisie par familles revenait au kaki).
fn view_space(p: [f32; 3], settings: &PaletteSettings) -> [f32; 3] {
    if uses_shade(settings) {
        to_shade(p)
    } else {
        to_family(p, settings)
    }
}

/// Écart de deux couleurs (OKLab) dans l'espace de la vue en grand ([`view_space`]).
fn view_distance(x: [f32; 3], y: [f32; 3], settings: &PaletteSettings) -> f32 {
    oklab_distance(view_space(x, settings), view_space(y, settings))
}

/// OKLab vers l'espace de [`shade_distance`] (`a`, `b` rapportés à la clarté), et retour.
fn to_shade(p: [f32; 3]) -> [f32; 3] {
    let k = (0.6 + SHADE_FLOOR) / (p[0].max(0.0) + SHADE_FLOOR);
    [p[0], p[1] * k, p[2] * k]
}

fn from_shade(p: [f32; 3]) -> [f32; 3] {
    let k = (0.6 + SHADE_FLOOR) / (p[0].max(0.0) + SHADE_FLOOR);
    [p[0], p[1] / k, p[2] / k]
}

/// [`posterize_with`] hors couleurs perçues, dans l'espace des ombres avec `shade`.
fn posterize_in(
    bitmap: &Bitmap,
    k: usize,
    settings: &PaletteSettings,
    shade: bool,
) -> (Bitmap, Vec<Swatch>) {
    // « Auto » : l'espace des ombres ; la vue en couleurs : celui des familles de teintes
    // ([`to_family`]) ; « Masses » (la clarté pesant plus, une étude de valeurs) : OKLab.
    let family = !shade && (settings.posterize_lightness - 1.0).abs() < 1e-3;
    let space = |p: [f32; 3]| {
        if shade {
            to_shade(p)
        } else if family {
            to_family(p, settings)
        } else {
            p
        }
    };
    let (w, h) = (bitmap.width, bitmap.height);
    let n = (w * h) as usize;
    let samples = sample(bitmap, settings.side.max(1));
    if samples.is_empty() || bitmap.data.len() < n * 3 {
        return (bitmap.clone(), Vec::new());
    }
    // Clarté comptée `posterize_lightness` fois face à la teinte (k-moyennes et choix de
    // la couleur de chaque pixel ; les couleurs rendues restent les vraies : la moyenne
    // des points de chacune).
    let (up, down) = lightness_scale(settings);
    let mean = |points: &[[f32; 3]]| {
        let m = points.len() as f32;
        points.iter().fold([0.0f32; 3], |a, p| {
            [a[0] + p[0] / m, a[1] + p[1] / m, a[2] + p[2] / m]
        })
    };
    let split = |points: &[[f32; 3]]| -> Vec<[f32; 3]> {
        // Les familles de teintes gardent d'elles-mêmes une teinte isolée.
        if family {
            return cluster_best_halves(points, k.min(16), settings.iterations);
        }
        // « Masses » à clarté renforcée : une étude de valeurs, sans réservation de teinte
        // (ses couleurs viennent de la répartition sans ce poids, une masse de clarté n'est
        // pas une teinte : le rouge réservé s'y posait sur une autre masse).
        if !shade {
            return cluster_best(points, None, k.min(16), settings.iterations);
        }
        let centres = cluster_best_split(points, k.min(16), settings.iterations);
        keep_distinct_hues(points, None, centres, settings, &samples)
    };
    let spaced: Vec<[f32; 3]> = samples.iter().map(|&p| up.apply(space(p))).collect();
    let (scaled, centres) = if k <= 1 {
        let m = mean(&samples);
        (vec![up.apply(space(m))], vec![m])
    } else {
        let scaled = split(&spaced);
        let centres = if family {
            member_means(&spaced, &scaled, &samples, None)
        } else if shade {
            scaled.iter().map(|&c| from_shade(down.apply(c))).collect()
        } else {
            scaled.iter().map(|&c| down.apply(c)).collect()
        };
        (scaled, centres)
    };
    // La clarté pesant plus : les couleurs de la répartition sans ce poids.
    // (jamais en familles : leur poids de clarté est le sien).
    let centres = steady_colours(centres, settings, || {
        cluster_best(&samples, None, k.min(16), settings.iterations)
    });
    let colours: Vec<[u8; 3]> = centres
        .iter()
        .map(|&oklab| Swatch { oklab, share: 0.0 }.working())
        .collect();
    // Chaque pixel : sa couleur la plus proche ; un pixel déjà vu (même valeur) n'est pas
    // reconverti (les aplats, les ciels).
    let mut memo: std::collections::HashMap<[u8; 3], u8> = std::collections::HashMap::new();
    let mut counts = vec![0usize; centres.len()];
    let mut data = Vec::with_capacity(n * 3);
    for &rgb in bitmap.data[..n * 3].as_chunks::<3>().0 {
        let i = *memo
            .entry(rgb)
            .or_insert_with(|| nearest(&scaled, up.apply(space(working_to_oklab(rgb)))) as u8);
        counts[i as usize] += 1;
        data.extend_from_slice(&colours[i as usize]);
    }
    let mut swatches: Vec<Swatch> = centres
        .into_iter()
        .zip(counts)
        .filter(|(_, c)| *c > 0)
        .map(|(oklab, c)| Swatch {
            oklab,
            share: c as f32 / n as f32,
        })
        .collect();
    swatches.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: w,
            height: h,
            data,
        },
        swatches,
    )
}

/// [`posterize_with`] en couleurs perçues.
fn posterize_perceived(
    bitmap: &Bitmap,
    k: usize,
    settings: &PaletteSettings,
) -> (Bitmap, Vec<Swatch>) {
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    let n = w * h;
    if n == 0 || bitmap.data.len() < n * 3 {
        return (bitmap.clone(), Vec::new());
    }
    let (perceived, weight) = perceive(bitmap, settings, perceived_saturation(k, settings));
    let to_bitmap = |colours: &[[f32; 3]]| -> Vec<u8> {
        let mut data = Vec::with_capacity(n * 3);
        for c in colours {
            data.extend_from_slice(
                &Swatch {
                    oklab: *c,
                    share: 0.0,
                }
                .working(),
            );
        }
        data
    };
    let (points, weights) = grid(&perceived, &weight, w, h, settings.side);
    // L'image perçue entière (k = 0) : intacte (sans saturation), avec la palette du cran
    // `colors` (retours du 23/11/2026 : à droite rien ne venait, puis elle différait du
    // cran 6 : calculée sans la saturation de ce cran).
    if k == 0 {
        let swatches = extract_perceived(bitmap, settings).swatches;
        return (
            Bitmap {
                width: bitmap.width,
                height: bitmap.height,
                data: to_bitmap(&perceived),
            },
            swatches,
        );
    }
    let (up, down) = lightness_scale(settings);
    // Par familles de teintes, comme la vue mesurée (retour du 09/12/2026 : les couleurs
    // perçues gardaient l'ancien calcul) ; « Ombres » ou « Masses » renforcées : OKLab.
    let family = !uses_shade(settings) && k > 1;
    let space = |p: [f32; 3]| {
        if family {
            to_family(p, settings)
        } else {
            up.apply(p)
        }
    };
    if family {
        let fam: Vec<[f32; 3]> = points.iter().map(|&p| to_family(p, settings)).collect();
        let k = k.min(16);
        let cost = |centres: &[[f32; 3]]| -> f64 {
            fam.iter()
                .zip(&weights)
                .map(|(p, &w)| {
                    f64::from(w)
                        * f64::from(oklab_distance(*p, centres[nearest(centres, *p)]).powi(2))
                })
                .sum()
        };
        let best = cluster_best(&fam, Some(&weights), k, settings.iterations);
        let halves = cluster_from(
            &fam,
            Some(&weights),
            halves_centres(&fam, k, settings.iterations),
            settings.iterations,
        )
        .0;
        let scaled = if halves.len() == k && cost(&halves) < cost(&best) {
            halves
        } else {
            best
        };
        let centres = member_means(&fam, &scaled, &points, Some(&weights));
        return finish_perceived(bitmap, &perceived, &scaled, centres, space, to_bitmap);
    }
    let scaled = if k <= 1 {
        let total: f32 = weights.iter().sum::<f32>().max(1e-6);
        let mut m = [0.0f32; 3];
        for (p, wt) in points.iter().zip(&weights) {
            for c in 0..3 {
                m[c] += p[c] * wt / total;
            }
        }
        vec![up.apply(m)]
    } else {
        let flat = &points;
        let points: Vec<[f32; 3]> = points.iter().map(|&p| up.apply(p)).collect();
        let centres = cluster_best(&points, Some(&weights), k.min(16), settings.iterations);
        keep_distinct_hues(&points, Some(&weights), centres, settings, flat)
    };
    let centres: Vec<[f32; 3]> = scaled.iter().map(|&c| down.apply(c)).collect();
    let centres = steady_colours(centres, settings, || {
        let centres = cluster_best(&points, Some(&weights), k.min(16), settings.iterations);
        keep_distinct_hues(&points, Some(&weights), centres, settings, &points)
    });
    finish_perceived(bitmap, &perceived, &scaled, centres, space, to_bitmap)
}

/// Fin de [`posterize_perceived`] : chaque pixel perçu prend la couleur de son centre
/// le plus proche (dans `space`), parts comptées.
fn finish_perceived(
    bitmap: &Bitmap,
    perceived: &[[f32; 3]],
    scaled: &[[f32; 3]],
    centres: Vec<[f32; 3]>,
    space: impl Fn([f32; 3]) -> [f32; 3],
    to_bitmap: impl Fn(&[[f32; 3]]) -> Vec<u8>,
) -> (Bitmap, Vec<Swatch>) {
    let n = perceived.len();
    let mut counts = vec![0usize; centres.len()];
    let mut out = Vec::with_capacity(n);
    for p in perceived {
        let i = nearest(scaled, space(*p));
        counts[i] += 1;
        out.push(centres[i]);
    }
    let data = to_bitmap(&out);
    let mut swatches: Vec<Swatch> = centres
        .into_iter()
        .zip(counts)
        .filter(|(_, c)| *c > 0)
        .map(|(oklab, c)| Swatch {
            oklab,
            share: c as f32 / n.max(1) as f32,
        })
        .collect();
    swatches.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: bitmap.width,
            height: bitmap.height,
            data,
        },
        swatches,
    )
}

/// Palette de `bitmap` en **couleurs perçues** (comme [`posterize_with`] avec
/// `perceived`, au cran `colors`), fusions et miettes retirées comme [`extract`] : celle
/// rangée dans le cache avec la palette mesurée ([`Palette::perceived`]), pour les
/// recherches en couleurs perçues. L'image est d'abord réduite à `perceived_side` (le
/// calcul porte sur chaque pixel ; l'entourage est en part de l'image, la réduction ne le
/// change pas).
pub fn extract_perceived(bitmap: &Bitmap, settings: &PaletteSettings) -> Palette {
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    if w == 0 || h == 0 || bitmap.data.len() < w * h * 3 {
        return Palette::default();
    }
    let side = settings.perceived_side.max(16);
    let reduced;
    let bitmap = if bitmap.width.max(bitmap.height) > side {
        reduced = bitmap.clone().fit(side);
        &reduced
    } else {
        bitmap
    };
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    let k = settings.colors.clamp(1, 16);
    let (perceived, weight) = perceive(bitmap, settings, perceived_saturation(k, settings));
    let (points, weights) = grid(&perceived, &weight, w, h, settings.side);
    if points.is_empty() {
        return Palette::default();
    }
    let (centres, _) = cluster_weighted(&points, Some(&weights), k, settings.iterations);
    let centres = keep_distinct_hues(&points, Some(&weights), centres, settings, &points);
    let (centres, counts) = cluster_counts(&points, centres);
    let total = points.len() as f32;
    let mut swatches: Vec<Swatch> = centres
        .into_iter()
        .zip(counts)
        .filter(|(_, n)| *n > 0)
        .map(|(oklab, n)| Swatch {
            oklab,
            share: n as f32 / total,
        })
        .collect();
    merge_close(&mut swatches, settings.merge);
    swatches.retain(|s| s.share >= settings.min_share);
    let kept: f32 = swatches.iter().map(|s| s.share).sum();
    if kept > 0.0 {
        for s in &mut swatches {
            s.share /= kept;
        }
    }
    swatches.sort_by(|a, b| b.share.total_cmp(&a.share));
    Palette {
        swatches,
        coverage: Coverage::from_samples(&points),
        perceived: None,
    }
}

/// Les points d'une grille de `side × side` au plus (comme `sample`) sur une image
/// `w × h` de couleurs `colours`, avec leur poids.
fn grid(
    colours: &[[f32; 3]],
    weight: &[f32],
    w: usize,
    h: usize,
    side: u32,
) -> (Vec<[f32; 3]>, Vec<f32>) {
    let step = (w.max(h) / side.max(1) as usize).max(1);
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for y in (step / 2..h).step_by(step) {
        for x in (step / 2..w).step_by(step) {
            points.push(colours[y * w + x]);
            weights.push(weight[y * w + x]);
        }
    }
    (points, weights)
}

/// Couleurs rendues des masses quand la clarté pèse plus (`posterize_lightness` ≠ 1) :
/// celles de la répartition par la teinte seule (`reference`, calculée seulement alors),
/// chaque masse prenant la plus proche, une chacune (retour du 24/11/2026 : en bougeant le
/// curseur de la clarté, la couleur changeait, la chemise rejointe tirant l'orange du
/// visage vers le lavande). Seule l'étendue des masses suit le curseur.
fn steady_colours(
    centres: Vec<[f32; 3]>,
    settings: &PaletteSettings,
    reference: impl FnOnce() -> Vec<[f32; 3]>,
) -> Vec<[f32; 3]> {
    if (settings.posterize_lightness - 1.0).abs() < 1e-3 || centres.len() <= 1 {
        return centres;
    }
    let reference = reference();
    if reference.len() != centres.len() {
        return centres;
    }
    // Les couples les plus proches d'abord, chaque couleur une seule fois.
    let mut pairs: Vec<(f32, usize, usize)> = centres
        .iter()
        .enumerate()
        .flat_map(|(i, &c)| {
            reference
                .iter()
                .enumerate()
                .map(move |(j, &r)| (oklab_distance(c, r), i, j))
        })
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = centres.clone();
    let (mut done, mut used) = (vec![false; centres.len()], vec![false; reference.len()]);
    for (_, i, j) in pairs {
        if !done[i] && !used[j] {
            out[i] = reference[j];
            done[i] = true;
            used[j] = true;
        }
    }
    out
}

/// Clarté (L d'OKLab) multipliée par `posterize_lightness` pour la vue par palette, et
/// l'inverse : à plus de 1, les zones de même clarté se rejoignent malgré leur teinte (une
/// chemise claire sous une lumière violette avec le visage, plutôt qu'avec le fond).
fn lightness_scale(settings: &PaletteSettings) -> (Scale, Scale) {
    let f = settings.posterize_lightness.max(0.05);
    (Scale(f), Scale(1.0 / f))
}

/// Une clarté multipliée par un facteur ([`lightness_scale`]).
#[derive(Clone, Copy)]
struct Scale(f32);

impl Scale {
    fn apply(self, p: [f32; 3]) -> [f32; 3] {
        [p[0] * self.0, p[1], p[2]]
    }
}

/// Saturation rendue après l'adaptation pour `k` couleurs (`k = 0` : l'image entière,
/// intacte).
fn perceived_saturation(k: usize, settings: &PaletteSettings) -> f32 {
    let reference = settings.perceived_saturation_colours.max(1) as f32;
    let extra = settings.perceived_saturation - 1.0;
    if k == 0 {
        1.0
    } else {
        (1.0 + extra * (reference / k as f32).powf(settings.perceived_saturation_falloff.max(0.0)))
            .max(0.0)
    }
}

/// Chaque pixel de `bitmap` (taille vérifiée par l'appelant) en couleurs perçues
/// (OKLab, adapté à son entourage, saturation `saturation`) et son poids (ce qui tranche
/// sur l'entourage pèse plus).
fn perceive(
    bitmap: &Bitmap,
    settings: &PaletteSettings,
    saturation: f32,
) -> (Vec<[f32; 3]>, Vec<f32>) {
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    let n = w * h;
    // L'image en OKLab (un pixel déjà vu n'est pas reconverti).
    let mut memo: std::collections::HashMap<[u8; 3], [f32; 3]> = std::collections::HashMap::new();
    let lab: Vec<[f32; 3]> = bitmap.data[..n * 3]
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&rgb| *memo.entry(rgb).or_insert_with(|| working_to_oklab(rgb)))
        .collect();
    // La teinte de l'entourage : a et b floutés (moyenne d'un carré, deux passes).
    let radius = ((w.max(h) as f32 * settings.perceived_surround.clamp(0.0, 1.0)) as usize).max(1);
    let a: Vec<f32> = lab.iter().map(|p| p[1]).collect();
    let b: Vec<f32> = lab.iter().map(|p| p[2]).collect();
    let around_a = box_blur(&box_blur(&a, w, h, radius), w, h, radius);
    let around_b = box_blur(&box_blur(&b, w, h, radius), w, h, radius);
    let adapt = settings.perceived_adaptation.clamp(0.0, 1.0);
    // Retirer la lumière dominante ôte aussi de la couleur à tout le reste : rendue par
    // `perceived_saturation` (retour du 23/11/2026 : « infiniment plus naturel », mais
    // terne).
    // Dégressive (retour du 23/11/2026) : moins de couleurs, chacune plus moyenne, plus
    // terne ; `perceived_saturation` vaut pour `perceived_saturation_colours` couleurs,
    // et le surplus varie comme (référence / k) ^ `perceived_saturation_falloff` ;
    // l'image entière (k = 0) n'est pas touchée (retour du 23/11/2026).
    let perceived: Vec<[f32; 3]> = (0..n)
        .map(|i| {
            [
                lab[i][0],
                saturation * (lab[i][1] - adapt * around_a[i]),
                saturation * (lab[i][2] - adapt * around_b[i]),
            ]
        })
        .collect();
    // Ce qui tranche sur l'entourage pèse plus (l'écart de teinte, en part d'un écart
    // franc de 0,1).
    let weight: Vec<f32> = (0..n)
        .map(|i| {
            let d = (lab[i][1] - around_a[i]).hypot(lab[i][2] - around_b[i]);
            1.0 + settings.perceived_salience.max(0.0) * d / 0.1
        })
        .collect();
    (perceived, weight)
}

/// Niveaux de gris des couleurs `swatches` (« N&B » des couleurs en grand, idée de
/// l'utilisateur du 24/11/2026, à la place des fausses couleurs, « en moins criard ») : la
/// clarté OKLab de chacune, rangée de la plus sombre (0, noir) à la plus claire (1, blanc)
/// à pas égaux selon le nombre de couleurs ; une seule couleur : 0,5. Dans l'ordre de
/// `swatches`.
pub fn grey_levels(swatches: &[Swatch]) -> Vec<f32> {
    let n = swatches.len();
    if n <= 1 {
        return vec![0.5; n];
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| swatches[a].oklab[0].total_cmp(&swatches[b].oklab[0]));
    let mut levels = vec![0.0; n];
    for (rank, i) in order.into_iter().enumerate() {
        levels[i] = rank as f32 / (n - 1) as f32;
    }
    levels
}

/// Mode « masses » (idée de l'utilisateur, 24/11/2026 : une carte claire de la photo,
/// pour la composition, sans les détails) : `bitmap`, une image postérisée dont chaque
/// pixel a l'une des couleurs `swatches` ([`Swatch::working`]), nettoyée. Chaque tache
/// plus petite que `min_area` (part de l'image) prend la couleur de la masse qui
/// l'entoure, puis les bords sont lissés par un filtre majoritaire de rayon `smooth` (part
/// du grand côté), puis les taches redevenues trop petites sont reprises. Renvoie l'image
/// et ses couleurs, parts recalculées, les plus présentes d'abord. Un pixel d'une autre
/// couleur est laissé tel quel.
pub fn masses(
    bitmap: &Bitmap,
    swatches: &[Swatch],
    min_area: f32,
    smooth: f32,
) -> (Bitmap, Vec<Swatch>) {
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    let n = w * h;
    if n == 0 || swatches.is_empty() || bitmap.data.len() < n * 3 {
        return (bitmap.clone(), swatches.to_vec());
    }
    let colours: Vec<[u8; 3]> = swatches.iter().map(Swatch::working).collect();
    let index: std::collections::HashMap<[u8; 3], u8> = colours
        .iter()
        .enumerate()
        .map(|(i, &c)| (c, i as u8))
        .collect();
    // L'étiquette de chaque pixel ; `u8::MAX` : une couleur inconnue, intouchée.
    let mut labels: Vec<u8> = bitmap.data[..n * 3]
        .as_chunks::<3>()
        .0
        .iter()
        .map(|rgb| index.get(rgb).copied().unwrap_or(u8::MAX))
        .collect();
    let min_pixels = (min_area.clamp(0.0, 1.0) * n as f32) as usize;
    absorb_small(&mut labels, w, h, min_pixels, colours.len());
    let radius = (smooth.clamp(0.0, 1.0) * w.max(h) as f32).round() as usize;
    if radius > 0 {
        majority(&mut labels, w, h, radius, colours.len());
        absorb_small(&mut labels, w, h, min_pixels, colours.len());
    }
    let mut counts = vec![0usize; colours.len()];
    let mut data = Vec::with_capacity(n * 3);
    for (i, &l) in labels.iter().enumerate() {
        match colours.get(l as usize) {
            Some(c) => {
                counts[l as usize] += 1;
                data.extend_from_slice(c);
            }
            None => data.extend_from_slice(&bitmap.data[i * 3..i * 3 + 3]),
        }
    }
    let mut out: Vec<Swatch> = swatches
        .iter()
        .zip(counts)
        .filter(|(_, c)| *c > 0)
        .map(|(s, c)| Swatch {
            oklab: s.oklab,
            share: c as f32 / n as f32,
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: bitmap.width,
            height: bitmap.height,
            data,
        },
        out,
    )
}

/// Écart de deux couleurs **tel que l'œil le voit aussi dans les ombres** (retour du
/// 06/12/2026 : un pull bleu nuit et un fond jaune foncé, à 0,05 l'un de l'autre en
/// OKLab, fusionnaient alors qu'on les voit franchement différents) : l'écart de clarté,
/// et celui des teintes rapportées à leur clarté (`a` et `b` divisés par `L` +
/// [`SHADE_FLOOR`], un noir restant neutre), ramené à l'échelle d'OKLab vers le milieu
/// des clartés. En pleine lumière, à peu près la distance OKLab.
pub fn shade_distance(x: [f32; 3], y: [f32; 3]) -> f32 {
    let scale = 0.6 + SHADE_FLOOR;
    let chroma = |c: [f32; 3]| {
        let k = scale / (c[0].max(0.0) + SHADE_FLOOR);
        [c[1] * k, c[2] * k]
    };
    let (cx, cy) = (chroma(x), chroma(y));
    let dl = x[0] - y[0];
    (dl * dl + (cx[0] - cy[0]).powi(2) + (cx[1] - cy[1]).powi(2)).sqrt()
}

/// Clarté ajoutée sous la division de [`shade_distance`] : sans elle, le bruit des noirs
/// profonds (a et b presque nuls, L aussi) passerait pour des couleurs vives.
const SHADE_FLOOR: f32 = 0.1;

/// Les pixels **ambigus** de `posterized` (réduction de `image` aux couleurs `swatches`)
/// rattachés à leur voisinage (idée de l'utilisateur, 06/12/2026 : le bord sombre d'un fond
/// jaune, vignetté, prenait le bleu nuit du pull ; entouré de jaune, il devait tirer vers
/// le jaune). Un pixel est sûr quand sa vraie couleur est nettement plus proche de sa
/// couleur que de la deuxième ([`shade_distance`] ; écart au plus `ratio` fois le second),
/// ambigu sinon (noirs, ombres, vignetage). Les couleurs des pixels sûrs se propagent de
/// proche en proche (4-voisins) dans les pixels ambigus, chacun ne prenant que l'une de
/// ses deux couleurs les plus proches ; sinon il garde la sienne. Renvoie l'image et ses
/// couleurs, parts recalculées, les plus présentes d'abord.
pub fn settle_ambiguous(
    image: &Bitmap,
    posterized: &Bitmap,
    swatches: &[Swatch],
    ratio: f32,
    settings: &PaletteSettings,
) -> (Bitmap, Vec<Swatch>) {
    let (w, h) = (posterized.width as usize, posterized.height as usize);
    let n = w * h;
    // Par familles de teintes, les quasi-noirs n'ont pas de teinte : rien d'ambigu à
    // rattacher, et la peau, entre le rouge et le kaki, y perdait sa couleur (retour du
    // 09/12/2026). Seulement dans l'espace des ombres.
    if !uses_shade(settings)
        || n == 0
        || swatches.len() < 2
        || image.width != posterized.width
        || image.height != posterized.height
        || image.data.len() < n * 3
        || posterized.data.len() < n * 3
    {
        return (posterized.clone(), swatches.to_vec());
    }
    let colours: Vec<[u8; 3]> = swatches.iter().map(Swatch::working).collect();
    let index: std::collections::HashMap<[u8; 3], u8> = colours
        .iter()
        .enumerate()
        .map(|(i, &c)| (c, i as u8))
        .collect();
    let centres: Vec<[f32; 3]> = swatches
        .iter()
        .map(|s| view_space(s.oklab, settings))
        .collect();
    // Les deux couleurs les plus proches de chaque vraie couleur, et si elle est sûre.
    let mut memo: std::collections::HashMap<[u8; 3], (u8, u8, bool)> =
        std::collections::HashMap::new();
    let mut choice = Vec::with_capacity(n);
    for &rgb in image.data[..n * 3].as_chunks::<3>().0 {
        let c = *memo.entry(rgb).or_insert_with(|| {
            let p = view_space(working_to_oklab(rgb), settings);
            let mut d: Vec<(f32, u8)> = centres
                .iter()
                .enumerate()
                .map(|(i, &c)| (oklab_distance(p, c), i as u8))
                .collect();
            d.sort_by(|a, b| a.0.total_cmp(&b.0));
            (d[0].1, d[1].1, d[0].0 <= ratio * d[1].0)
        });
        choice.push(c);
    }
    const NONE: u8 = u8::MAX;
    let mut labels: Vec<u8> = posterized.data[..n * 3]
        .as_chunks::<3>()
        .0
        .iter()
        .map(|rgb| index.get(rgb).copied().unwrap_or(NONE))
        .collect();
    // Départ : les pixels sûrs ; les ambigus attendent leur voisinage.
    let mut queue = std::collections::VecDeque::new();
    let mut settled = vec![false; n];
    for i in 0..n {
        if labels[i] == NONE || choice[i].2 {
            settled[i] = true;
            if labels[i] != NONE {
                queue.push_back(i);
            }
        }
    }
    // De proche en proche depuis les pixels sûrs ; puis les ambigus que rien n'a
    // atteints (aucun voisin d'une de leurs deux couleurs) prennent la leur et propagent à
    // leur tour, en un seul passage.
    let spread = |queue: &mut std::collections::VecDeque<usize>,
                  labels: &mut Vec<u8>,
                  settled: &mut Vec<bool>| {
        while let Some(i) = queue.pop_front() {
            let (x, y) = (i % w, i / w);
            let neighbours = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for j in neighbours.into_iter().flatten() {
                if settled[j] {
                    continue;
                }
                let (best, second, _) = choice[j];
                if labels[i] == best || labels[i] == second {
                    labels[j] = labels[i];
                    settled[j] = true;
                    queue.push_back(j);
                }
            }
        }
    };
    spread(&mut queue, &mut labels, &mut settled);
    for i in 0..n {
        if !settled[i] {
            labels[i] = choice[i].0;
            settled[i] = true;
            queue.push_back(i);
            spread(&mut queue, &mut labels, &mut settled);
        }
    }
    let mut counts = vec![0usize; colours.len()];
    let mut data = Vec::with_capacity(n * 3);
    for (i, &l) in labels.iter().enumerate() {
        match colours.get(l as usize) {
            Some(c) => {
                counts[l as usize] += 1;
                data.extend_from_slice(c);
            }
            None => data.extend_from_slice(&posterized.data[i * 3..i * 3 + 3]),
        }
    }
    let mut out: Vec<Swatch> = swatches
        .iter()
        .zip(counts)
        .filter(|(_, c)| *c > 0)
        .map(|(s, c)| Swatch {
            oklab: s.oklab,
            share: c as f32 / n as f32,
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: posterized.width,
            height: posterized.height,
            data,
        },
        out,
    )
}

/// Le **nombre de couleurs que la photo demande** (« Auto », idée de l'utilisateur,
/// 06/12/2026), et l'image réduite à lui. Deux règles, sans seuil de couleur :
///
/// 1. **Le coude** : de 1 à `max` couleurs ([`posterize_shaded`], sur l'image réduite à
///    `side`), on garde le premier nombre au-delà duquel une couleur de plus ne réduit plus
///    l'écart entre l'image et sa réduction d'au moins `gain` (part, 0,4 : 40 %). Une
///    grande masse de deux teintes proches (un pull bleu nuit sur un fond jaune foncé, à
///    0,15 l'un de l'autre et reliés par leurs ombres) coûte cher tant qu'elle n'est pas
///    coupée : le coude la coupe, là où une fusion par la couleur les réunissait.
/// 2. **Les dégradés** : deux couleurs voisines qui se fondent l'une dans l'autre (de part
///    et d'autre de leur frontière, les vrais pixels diffèrent de moins de `soft` fois
///    l'écart de leurs couleurs : 0,3 ; 0,17 à 0,21 entre les bandes d'un ciel, 0,35 et
///    plus aux vrais bords d'un portrait) sont fusionnées : un ciel reste un ciel.
pub fn auto_colours(
    image: &Bitmap,
    max: usize,
    settings: &PaletteSettings,
    gain: f32,
    soft: f32,
    side: u32,
) -> (Bitmap, Vec<Swatch>) {
    let k = auto_count(image, max, settings, gain, side);
    let (posterized, swatches) = posterize_shaded(image, k, settings);
    let (posterized, swatches) = merge_soft(image, &posterized, &swatches, soft, settings);
    drop_crumbs(image, &posterized, &swatches, settings)
}

/// « Auto » sans miettes (retour du 09/12/2026) : les couleurs de moins de `crumbs` de
/// l'image (les pixels mêlés d'un bord, en JPEG) rendent leurs pixels à la couleur gardée
/// la plus proche de leur vraie couleur ([`view_distance`]). Rien de retiré s'il ne reste
/// aucune couleur.
pub fn drop_crumbs(
    image: &Bitmap,
    posterized: &Bitmap,
    swatches: &[Swatch],
    settings: &PaletteSettings,
) -> (Bitmap, Vec<Swatch>) {
    let n = (posterized.width * posterized.height) as usize;
    let kept: Vec<usize> = (0..swatches.len())
        .filter(|&i| swatches[i].share >= settings.crumbs)
        .collect();
    if kept.is_empty()
        || kept.len() == swatches.len()
        || image.data.len() < n * 3
        || posterized.data.len() < n * 3
    {
        return (posterized.clone(), swatches.to_vec());
    }
    let index: std::collections::HashMap<[u8; 3], usize> = swatches
        .iter()
        .enumerate()
        .map(|(i, s)| (s.working(), i))
        .collect();
    let mut counts = vec![0usize; swatches.len()];
    let mut data = Vec::with_capacity(n * 3);
    let real = image.data[..n * 3].as_chunks::<3>().0;
    for (px, rgb) in posterized.data[..n * 3].as_chunks::<3>().0.iter().zip(real) {
        let mut i = index.get(px).copied().unwrap_or(kept[0]);
        if !kept.contains(&i) {
            let p = working_to_oklab(*rgb);
            i = *kept
                .iter()
                .min_by(|&&a, &&b| {
                    view_distance(p, swatches[a].oklab, settings).total_cmp(&view_distance(
                        p,
                        swatches[b].oklab,
                        settings,
                    ))
                })
                .unwrap_or(&kept[0]);
        }
        counts[i] += 1;
        data.extend_from_slice(&swatches[i].working());
    }
    let mut out: Vec<Swatch> = kept
        .iter()
        .map(|&i| Swatch {
            oklab: swatches[i].oklab,
            share: counts[i] as f32 / n.max(1) as f32,
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: posterized.width,
            height: posterized.height,
            data,
        },
        out,
    )
}

/// Règle 1 d'[`auto_colours`] seule : le nombre de couleurs au coude.
pub fn auto_count(
    image: &Bitmap,
    max: usize,
    settings: &PaletteSettings,
    gain: f32,
    side: u32,
) -> usize {
    let small = image.clone().fit(side.max(16));
    // L'espace où « Auto » répartit ([`posterize_shaded`]) : l'erreur s'y mesure.
    let family = !uses_shade(settings);
    let space = |p: [f32; 3]| {
        if family {
            to_family(p, settings)
        } else {
            to_shade(p)
        }
    };
    let flat: Vec<[f32; 3]> = small
        .data
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&p| working_to_oklab(p))
        .collect();
    let pixels: Vec<[f32; 3]> = flat.iter().map(|&p| space(p)).collect();
    let error = |swatches: &[Swatch]| -> f64 {
        let centres: Vec<[f32; 3]> = swatches.iter().map(|s| space(s.oklab)).collect();
        pixels
            .iter()
            .map(|&p| f64::from(oklab_distance(p, centres[nearest(&centres, p)]).powi(2)))
            .sum::<f64>()
            / pixels.len().max(1) as f64
    };
    // Part des points d'une teinte que la palette ne rend pas (retour du 09/12/2026 : un
    // bonnet rouge, 5 % de l'image, gagnait trop peu sur l'erreur pour une couleur de plus,
    // et « Auto » s'arrêtait avant lui).
    let unrendered = |swatches: &[Swatch]| -> f32 {
        unrendered_share(&flat, &pixels, swatches, settings, family, &space)
    };
    let max = max.clamp(1, 16);
    let mut k = 1;
    let mut current = posterize_shaded(&small, 1, settings).1;
    let mut previous = error(&current);
    for next in 2..=max {
        let swatches = posterize_shaded(&small, next, settings).1;
        let now = error(&swatches);
        let missing = settings.distinct_share > 0.0
            && unrendered(&current) >= settings.distinct_share
            && unrendered(&swatches) < unrendered(&current);
        if !missing && (previous <= 0.0 || 1.0 - now / previous < f64::from(gain)) {
            break;
        }
        current = swatches;
        k = next;
        previous = now;
    }
    k
}

/// Part des points (`flat` en OKLab, `pixels` dans l'espace de « Auto », `space`) que la
/// palette `swatches` ne rend pas : par familles (`family`), une teinte à plus de
/// `family_gap` de celle de sa couleur, ou une clarté à plus de `family_light_gap` de la
/// sienne (retour du 09/12/2026 : un pull mauve sourd parmi des gris, un chien presque noir
/// parmi des clairs) ; sinon une teinte isolée ([`isolated`]).
fn unrendered_share(
    flat: &[[f32; 3]],
    pixels: &[[f32; 3]],
    swatches: &[Swatch],
    settings: &PaletteSettings,
    family: bool,
    space: &impl Fn([f32; 3]) -> [f32; 3],
) -> f32 {
    let centres: Vec<[f32; 3]> = swatches.iter().map(|s| space(s.oklab)).collect();
    let plain: Vec<[f32; 3]> = swatches.iter().map(|s| s.oklab).collect();
    let members: Vec<usize> = pixels.iter().map(|&p| nearest(&centres, p)).collect();
    if family {
        let far = pixels
            .iter()
            .zip(&members)
            .zip(flat)
            .filter(|&((p, &m), f)| {
                let c = centres[m];
                (p[1] - c[1]).hypot(p[2] - c[2]) >= settings.family_gap
                    || (f[0] - plain[m][0]).abs() >= settings.family_light_gap
            })
            .count();
        return far as f32 / pixels.len().max(1) as f32;
    }
    isolated(flat, &plain, &members, settings).len() as f32 / flat.len().max(1) as f32
}

/// Les couleurs voisines qui se fondent l'une dans l'autre fusionnées ([`auto_colours`],
/// règle 2) : pour chaque couple qui se touche (4-voisins), l'écart moyen des vrais pixels
/// de part et d'autre de la frontière, rapporté à l'écart de leurs couleurs
/// ([`shade_distance`]) ; sous `soft`, fusionnés (moyenne pondérée par les parts).
pub fn merge_soft(
    image: &Bitmap,
    posterized: &Bitmap,
    swatches: &[Swatch],
    soft: f32,
    settings: &PaletteSettings,
) -> (Bitmap, Vec<Swatch>) {
    let (w, h) = (posterized.width as usize, posterized.height as usize);
    let n = w * h;
    let m = swatches.len();
    if m < 2 || image.data.len() < n * 3 || posterized.data.len() < n * 3 {
        return (posterized.clone(), swatches.to_vec());
    }
    let index: std::collections::HashMap<[u8; 3], usize> = swatches
        .iter()
        .enumerate()
        .map(|(i, s)| (s.working(), i))
        .collect();
    let labels: Vec<Option<usize>> = posterized.data[..n * 3]
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| index.get(p).copied())
        .collect();
    let mut memo: std::collections::HashMap<[u8; 3], [f32; 3]> = std::collections::HashMap::new();
    let real: Vec<[f32; 3]> = image.data[..n * 3]
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&p| *memo.entry(p).or_insert_with(|| working_to_oklab(p)))
        .collect();
    // De part et d'autre de chaque frontière, les vrais pixels à `reach` de distance (2 %
    // du grand côté) : juste à la frontière, ils se ressemblent toujours (elle passe entre
    // deux couleurs voisines), même sur un vrai bord ; un peu plus loin, ceux d'un dégradé
    // restent proches, ceux d'un bord (même doux) diffèrent.
    let reach = (w.max(h) / 50).max(2);
    let mut count = vec![0usize; m * m];
    let mut sum = vec![0.0f64; m * m];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let pairs = [
                (x + 1 < w).then(|| (i + 1, x >= reach && x + 1 + reach < w, 1)),
                (y + 1 < h).then(|| (i + w, y >= reach && y + 1 + reach < h, w)),
            ];
            for (j, inside, step) in pairs.into_iter().flatten() {
                if let (Some(a), Some(b)) = (labels[i], labels[j])
                    && a != b
                    && inside
                {
                    let (a, b) = (a.min(b), a.max(b));
                    count[a * m + b] += 1;
                    let (before, after) = (i - reach * step, j + reach * step);
                    sum[a * m + b] += f64::from(view_distance(real[before], real[after], settings));
                }
            }
        }
    }
    // Les couples qui se fondent, réunis : sur une vraie frontière (un quart du grand côté
    // au moins), pas un contact de quelques pixels (un visage qui effleure un pull).
    let mut group: Vec<usize> = (0..m).collect();
    fn root(group: &mut [usize], mut i: usize) -> usize {
        while group[i] != i {
            group[i] = group[group[i]];
            i = group[i];
        }
        i
    }
    let least = (w.max(h) / 4).max(4);
    for a in 0..m {
        for b in a + 1..m {
            let c = count[a * m + b];
            if c < least {
                continue;
            }
            let gap = f64::from(view_distance(
                swatches[a].oklab,
                swatches[b].oklab,
                settings,
            ));
            if gap > 0.0 && sum[a * m + b] / (c as f64) < f64::from(soft) * gap {
                let (ra, rb) = (root(&mut group, a), root(&mut group, b));
                group[rb] = ra;
            }
        }
    }
    let roots: Vec<usize> = (0..m).map(|i| root(&mut group, i)).collect();
    let mut merged: Vec<(usize, Swatch)> = Vec::new();
    for (i, s) in swatches.iter().enumerate() {
        match merged.iter_mut().find(|(r, _)| *r == roots[i]) {
            Some((_, g)) => {
                let share = (g.share + s.share).max(f32::EPSILON);
                g.oklab =
                    std::array::from_fn(|c| (g.oklab[c] * g.share + s.oklab[c] * s.share) / share);
                g.share += s.share;
            }
            None => merged.push((roots[i], *s)),
        }
    }
    if merged.len() == m {
        return (posterized.clone(), swatches.to_vec());
    }
    let colour_of: Vec<[u8; 3]> = (0..m)
        .map(|i| {
            merged
                .iter()
                .find(|(r, _)| *r == roots[i])
                .map_or(swatches[i].working(), |(_, g)| g.working())
        })
        .collect();
    let mut data = posterized.data[..n * 3].to_vec();
    for (px, l) in data.as_chunks_mut::<3>().0.iter_mut().zip(&labels) {
        if let Some(l) = l {
            *px = colour_of[*l];
        }
    }
    let mut out: Vec<Swatch> = merged.into_iter().map(|(_, s)| s).collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: posterized.width,
            height: posterized.height,
            data,
        },
        out,
    )
}

/// Couleurs **au nombre trouvé** (idée de l'utilisateur, 06/12/2026 : que les couleurs
/// franchement différentes restent à part, et les couleurs proches se rejoignent) :
/// `bitmap`, une image postérisée aux couleurs `swatches` ([`Swatch::working`]), dont les
/// deux couleurs les plus proches ([`shade_distance`]) sont fusionnées tant qu'elles sont
/// à moins de `radius` (couleur fusionnée : la moyenne pondérée par les parts). Renvoie
/// l'image et ses couleurs, les plus présentes d'abord : leur nombre est celui que la
/// photo demande à ce seuil. Le mode « masses » ([`masses`]) s'applique ensuite, comme
/// au nombre choisi.
pub fn merge_colours(bitmap: &Bitmap, swatches: &[Swatch], radius: f32) -> (Bitmap, Vec<Swatch>) {
    let n = (bitmap.width * bitmap.height) as usize;
    if n == 0 || swatches.len() < 2 || bitmap.data.len() < n * 3 {
        return (bitmap.clone(), swatches.to_vec());
    }
    // Groupes de couleurs d'origine, fusionnés deux à deux.
    let mut groups: Vec<(Swatch, Vec<usize>)> = swatches
        .iter()
        .enumerate()
        .map(|(i, &s)| (s, vec![i]))
        .collect();
    loop {
        let mut closest: Option<(f32, usize, usize)> = None;
        for i in 0..groups.len() {
            for j in i + 1..groups.len() {
                let d = shade_distance(groups[i].0.oklab, groups[j].0.oklab);
                if d < radius && closest.is_none_or(|c| d < c.0) {
                    closest = Some((d, i, j));
                }
            }
        }
        let Some((_, i, j)) = closest else {
            break;
        };
        let (b, members) = groups.remove(j);
        let a = groups[i].0;
        let share = (a.share + b.share).max(f32::EPSILON);
        groups[i].0 = Swatch {
            oklab: std::array::from_fn(|c| (a.oklab[c] * a.share + b.oklab[c] * b.share) / share),
            share: a.share + b.share,
        };
        groups[i].1.extend(members);
    }
    if groups.len() == swatches.len() {
        return (bitmap.clone(), swatches.to_vec());
    }
    let to: std::collections::HashMap<[u8; 3], [u8; 3]> = groups
        .iter()
        .flat_map(|(merged, members)| {
            let c = merged.working();
            members.iter().map(move |&m| (swatches[m].working(), c))
        })
        .collect();
    let mut data = bitmap.data[..n * 3].to_vec();
    for px in data.as_chunks_mut::<3>().0 {
        if let Some(c) = to.get(px) {
            *px = *c;
        }
    }
    let mut merged: Vec<Swatch> = groups.into_iter().map(|(s, _)| s).collect();
    merged.sort_by(|a, b| b.share.total_cmp(&a.share));
    (
        Bitmap {
            width: bitmap.width,
            height: bitmap.height,
            data,
        },
        merged,
    )
}

/// Lissage **automatique** du mode « masses » (idée de l'utilisateur, 06/12/2026 : le but
/// est de grands aplats qui schématisent l'image ; il mettait le lissage au plus fort) : le
/// plus fort lissage, jusqu'à `max` (part du grand côté), qui garde toutes les couleurs de
/// `posterized` (ses `swatches`) ; la taille minimale d'une tache le suit
/// (`area_per_smooth` fois le lissage, part de l'image). Cherché par dichotomie sur
/// l'image réduite à `side` au plus proche voisin (les deux valeurs sont des parts de
/// l'image : elles valent à toute taille), en `steps` essais.
pub fn auto_smooth(
    posterized: &Bitmap,
    swatches: &[Swatch],
    max: f32,
    area_per_smooth: f32,
    side: u32,
    steps: u32,
) -> f32 {
    let target = swatches.len();
    if target < 2 || max <= 0.0 {
        return max.max(0.0);
    }
    let small = nearest_fit(posterized, side.max(16));
    let keeps = |smooth: f32| {
        masses(&small, swatches, area_per_smooth * smooth, smooth)
            .1
            .len()
            >= target
    };
    if keeps(max) {
        return max;
    }
    let (mut lo, mut hi) = (0.0f32, max);
    for _ in 0..steps.max(1) {
        let mid = (lo + hi) / 2.0;
        if keeps(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// `bitmap` réduit au plus proche voisin, grand côté `side` au plus : aucune couleur
/// nouvelle (une réduction lissée en mélangerait, inconnues de [`masses`]).
fn nearest_fit(bitmap: &Bitmap, side: u32) -> Bitmap {
    let (w, h) = (bitmap.width, bitmap.height);
    let long = w.max(h);
    if long <= side || w == 0 || h == 0 {
        return bitmap.clone();
    }
    let (nw, nh) = (
        (w as u64 * side as u64 / long as u64).max(1) as u32,
        (h as u64 * side as u64 / long as u64).max(1) as u32,
    );
    let mut data = Vec::with_capacity((nw * nh * 3) as usize);
    for y in 0..nh {
        let sy = (y as u64 * h as u64 / nh as u64) as usize;
        for x in 0..nw {
            let sx = (x as u64 * w as u64 / nw as u64) as usize;
            let i = (sy * w as usize + sx) * 3;
            data.extend_from_slice(&bitmap.data[i..i + 3]);
        }
    }
    Bitmap {
        width: nw,
        height: nh,
        data,
    }
}

/// Taches (4-connexes, même étiquette) de moins de `min_pixels` pixels : reprises par
/// l'étiquette la plus présente sur leur pourtour, des plus petites aux plus grandes.
fn absorb_small(labels: &mut [u8], w: usize, h: usize, min_pixels: usize, k: usize) {
    if min_pixels <= 1 {
        return;
    }
    // Deux passes : une tache reprise peut en laisser une autre, voisine, isolée.
    for _ in 0..2 {
        let mut component = vec![u32::MAX; w * h];
        let mut spots: Vec<Vec<usize>> = Vec::new();
        let mut stack = Vec::new();
        for start in 0..w * h {
            if component[start] != u32::MAX || labels[start] as usize >= k {
                continue;
            }
            let id = spots.len() as u32;
            let label = labels[start];
            let mut pixels = Vec::new();
            component[start] = id;
            stack.push(start);
            while let Some(i) = stack.pop() {
                pixels.push(i);
                let (x, y) = (i % w, i / w);
                let mut visit = |j: usize| {
                    if component[j] == u32::MAX && labels[j] == label {
                        component[j] = id;
                        stack.push(j);
                    }
                };
                if x > 0 {
                    visit(i - 1);
                }
                if x + 1 < w {
                    visit(i + 1);
                }
                if y > 0 {
                    visit(i - w);
                }
                if y + 1 < h {
                    visit(i + w);
                }
            }
            spots.push(pixels);
        }
        let mut small: Vec<usize> = (0..spots.len())
            .filter(|&s| spots[s].len() < min_pixels)
            .collect();
        if small.is_empty() {
            return;
        }
        small.sort_by_key(|&s| spots[s].len());
        for s in small {
            let own = labels[spots[s][0]];
            let mut around = vec![0usize; k];
            for &i in &spots[s] {
                let (x, y) = (i % w, i / w);
                let mut count = |j: usize| {
                    let l = labels[j];
                    if l != own && (l as usize) < k {
                        around[l as usize] += 1;
                    }
                };
                if x > 0 {
                    count(i - 1);
                }
                if x + 1 < w {
                    count(i + 1);
                }
                if y > 0 {
                    count(i - w);
                }
                if y + 1 < h {
                    count(i + w);
                }
            }
            if let Some((best, _)) = around
                .iter()
                .enumerate()
                .filter(|(_, c)| **c > 0)
                .max_by_key(|(_, c)| **c)
            {
                for &i in &spots[s] {
                    labels[i] = best as u8;
                }
            }
        }
    }
}

/// Filtre majoritaire : chaque pixel prend l'étiquette la plus présente dans le carré de
/// côté `2 × radius + 1` autour de lui (une moyenne glissante par étiquette).
fn majority(labels: &mut [u8], w: usize, h: usize, radius: usize, k: usize) {
    let mut best = vec![0.0f32; w * h];
    let mut chosen = labels.to_vec();
    for l in 0..k {
        let indicator: Vec<f32> = labels
            .iter()
            .map(|&v| if v as usize == l { 1.0 } else { 0.0 })
            .collect();
        let share = box_blur(&indicator, w, h, radius);
        for i in 0..w * h {
            if share[i] > best[i] && (labels[i] as usize) < k {
                best[i] = share[i];
                chosen[i] = l as u8;
            }
        }
    }
    labels.copy_from_slice(&chosen);
}

/// Moyenne de `values` (une grille `w × h`) sur un carré de côté `2 × radius + 1`, bords
/// compris (en deux passes, lignes puis colonnes, par sommes glissantes).
fn box_blur(values: &[f32], w: usize, h: usize, radius: usize) -> Vec<f32> {
    let mut rows = vec![0.0f32; w * h];
    for y in 0..h {
        let line = &values[y * w..(y + 1) * w];
        let mut prefix = vec![0.0f64; w + 1];
        for x in 0..w {
            prefix[x + 1] = prefix[x] + f64::from(line[x]);
        }
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(radius), (x + radius + 1).min(w));
            rows[y * w + x] = ((prefix[hi] - prefix[lo]) / (hi - lo) as f64) as f32;
        }
    }
    let mut out = vec![0.0f32; w * h];
    for x in 0..w {
        let mut prefix = vec![0.0f64; h + 1];
        for y in 0..h {
            prefix[y + 1] = prefix[y] + f64::from(rows[y * w + x]);
        }
        for y in 0..h {
            let (lo, hi) = (y.saturating_sub(radius), (y + radius + 1).min(h));
            out[y * w + x] = ((prefix[hi] - prefix[lo]) / (hi - lo) as f64) as f32;
        }
    }
    out
}

/// Points de l'image, en OKLab : une grille d'au plus `side × side`.
fn sample(bitmap: &Bitmap, side: u32) -> Vec<[f32; 3]> {
    let (w, h) = (bitmap.width, bitmap.height);
    if w == 0 || h == 0 || bitmap.data.len() < (w * h * 3) as usize {
        return Vec::new();
    }
    let step = (w.max(h) / side).max(1);
    let mut out = Vec::with_capacity(((w / step + 1) * (h / step + 1)) as usize);
    for y in (step / 2..h).step_by(step as usize) {
        for x in (step / 2..w).step_by(step as usize) {
            let i = ((y * w + x) * 3) as usize;
            out.push(working_to_oklab([
                bitmap.data[i],
                bitmap.data[i + 1],
                bitmap.data[i + 2],
            ]));
        }
    }
    out
}

/// Centres de départ, sans hasard : le point le plus proche de la moyenne, puis à chaque
/// fois le point au milieu (en cumul) des distances au carré aux centres déjà pris
/// (k-moyennes++ sans tirage : même image, même palette).
fn initial_centres(samples: &[[f32; 3]], k: usize) -> Vec<[f32; 3]> {
    let n = samples.len() as f32;
    let mean = samples.iter().fold([0.0f32; 3], |m, p| {
        [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n]
    });
    let first = samples
        .iter()
        .min_by(|a, b| oklab_distance(**a, mean).total_cmp(&oklab_distance(**b, mean)))
        .copied()
        .unwrap_or(mean);
    let mut centres = vec![first];
    let mut nearest_sq: Vec<f32> = samples
        .iter()
        .map(|p| oklab_distance(*p, first).powi(2))
        .collect();
    while centres.len() < k {
        let total: f64 = nearest_sq.iter().map(|d| f64::from(*d)).sum();
        if total <= 1e-12 {
            break;
        }
        let half = total / 2.0;
        let mut acc = 0.0;
        let mut chosen = samples.len() - 1;
        for (i, d) in nearest_sq.iter().enumerate() {
            acc += f64::from(*d);
            if acc >= half {
                chosen = i;
                break;
            }
        }
        let c = samples[chosen];
        centres.push(c);
        for (d, p) in nearest_sq.iter_mut().zip(samples) {
            *d = d.min(oklab_distance(*p, c).powi(2));
        }
    }
    centres
}

fn nearest(centres: &[[f32; 3]], p: [f32; 3]) -> usize {
    let mut best = (f32::INFINITY, 0);
    for (i, c) in centres.iter().enumerate() {
        let d = (c[0] - p[0]).powi(2) + (c[1] - p[1]).powi(2) + (c[2] - p[2]).powi(2);
        if d < best.0 {
            best = (d, i);
        }
    }
    best.1
}

/// Fusionne les couleurs plus proches que `radius` (moyenne pondérée par leurs parts).
fn merge_close(swatches: &mut Vec<Swatch>, radius: f32) {
    loop {
        let mut closest: Option<(f32, usize, usize)> = None;
        for i in 0..swatches.len() {
            for j in i + 1..swatches.len() {
                let d = oklab_distance(swatches[i].oklab, swatches[j].oklab);
                if d < radius && closest.is_none_or(|c| d < c.0) {
                    closest = Some((d, i, j));
                }
            }
        }
        let Some((_, i, j)) = closest else {
            return;
        };
        let (a, b) = (swatches[i], swatches[j]);
        let share = a.share + b.share;
        swatches[i] = Swatch {
            oklab: std::array::from_fn(|c| (a.oklab[c] * a.share + b.oklab[c] * b.share) / share),
            share,
        };
        swatches.remove(j);
    }
}

fn decode_srgb(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn encode_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB linéaire → OKLab (Björn Ottosson, 2020).
fn linear_srgb_to_oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = 0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// OKLab → sRGB linéaire (valeurs hors de 0..1 hors du gamut sRGB).
fn oklab_to_linear_srgb([l, a, b]: [f32; 3]) -> [f32; 3] {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l_.powi(3), m_.powi(3), s_.powi(3));
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image faite de bandes verticales de couleurs (espace de travail), de largeurs
    /// données.
    fn bands(colors: &[([u8; 3], u32)]) -> Bitmap {
        let width: u32 = colors.iter().map(|(_, w)| w).sum();
        let height = 40;
        let mut data = Vec::new();
        for _ in 0..height {
            for (c, w) in colors {
                for _ in 0..*w {
                    data.extend_from_slice(c);
                }
            }
        }
        Bitmap {
            width,
            height,
            data,
        }
    }

    #[test]
    fn a_small_isolated_hue_keeps_its_colour() {
        // Retour du 09/12/2026 : fond violet, pull kaki du sombre au clair, bonnet rouge
        // (5 %) et visage (5 %). Les k-moyennes coupaient les dégradés et fondaient le rouge
        // dans le brun ; l'œil, lui, voit violet, kaki et rouge.
        let mut colours = Vec::new();
        let ramp = |from: [f32; 3], to: [f32; 3], t: f32| -> [u8; 3] {
            std::array::from_fn(|c| (from[c] + (to[c] - from[c]) * t).round() as u8)
        };
        for i in 0..40 {
            colours.push((
                ramp([50.0, 30.0, 70.0], [100.0, 70.0, 120.0], i as f32 / 39.0),
                1,
            ));
        }
        for i in 0..50 {
            colours.push((
                ramp([20.0, 20.0, 18.0], [140.0, 142.0, 135.0], i as f32 / 49.0),
                1,
            ));
        }
        colours.push(([146, 41, 45], 5));
        colours.push(([213, 179, 174], 5));
        let image = bands(&colours);
        let red = |swatches: &[Swatch]| {
            swatches.iter().any(|w| {
                let [r, g, b] = w.srgb();
                i32::from(r) > i32::from(g) + 60 && i32::from(r) > i32::from(b) + 60
            })
        };
        let s = PaletteSettings::default();
        let off = PaletteSettings {
            distinct_share: 0.0,
            ..s
        };
        // Les k-moyennes en OKLab perdent le rouge (le cas du retour) ; la réservation le
        // rend. La vue en couleurs le garde d'elle-même (familles de teintes).
        let samples = sample(&image, s.side);
        let as_swatches = |centres: &[[f32; 3]]| -> Vec<Swatch> {
            centres
                .iter()
                .map(|&oklab| Swatch { oklab, share: 0.0 })
                .collect()
        };
        let lost = cluster_best(&samples, None, 3, s.iterations);
        assert!(!red(&as_swatches(&lost)), "OKLab : rouge perdu");
        let kept = keep_distinct_hues(&samples, None, lost, &s, &samples);
        assert!(red(&as_swatches(&kept)), "réservé");
        assert!(red(&posterize(&image, 3, &off).1));
        for k in [3usize, 4, 5] {
            assert!(red(&posterize(&image, k, &s).1), "vue en grand, k = {k}");
            assert!(red(&posterize_shaded(&image, k, &s).1), "Auto, k = {k}");
        }
        assert!(red(
            &extract(&image, &PaletteSettings { colors: 3, ..s }).swatches
        ));
        // « Auto » ne s'arrête pas avant lui (le gain sur l'erreur, petit, ne suffisait pas).
        assert!(red(&auto_colours(&image, 8, &s, 0.4, 0.38, 200).1), "Auto");
        // Une image sans teinte isolée ne change pas.
        let plain = bands(&colours[..90]);
        assert_eq!(posterize(&plain, 3, &s).1, posterize(&plain, 3, &off).1);
    }

    #[test]
    fn a_pale_photo_keeps_its_few_colours() {
        // Retour du 09/12/2026 : mur blanc, table de bois pâle (chroma ~0,03), pull mauve
        // sourd (2 à 3 %) ; « Auto » par familles n'en voyait qu'une couleur, la table
        // passant pour grise et le pull pour une miette.
        // Les valeurs mesurées sur la photo (OKLab : clarté, chroma, teinte).
        let measured = |l: f32, c: f32, h: f32| {
            let h = h.to_radians();
            Swatch {
                oklab: [l, c * h.cos(), c * h.sin()],
                share: 0.0,
            }
            .working()
        };
        let image = bands(&[
            (measured(0.942, 0.005, -62.0), 50),
            (measured(0.875, 0.005, -45.0), 22),
            (measured(0.832, 0.028, 50.0), 25),
            (measured(0.468, 0.048, 0.0), 3),
        ]);
        let s = PaletteSettings::default();
        let warm = |w: &Swatch| {
            let (hue, chroma) = w.hue_chroma();
            chroma > 0.015 && (10.0..90.0).contains(&hue)
        };
        let dark = |w: &Swatch| w.oklab[0] < 0.6;
        let (_, auto) = auto_colours(&image, 8, &s, 0.4, 0.38, 200);
        assert!(auto.iter().any(warm), "la table : {auto:?}");
        assert!(auto.iter().any(dark), "le pull : {auto:?}");
        let (_, three) = posterize_shaded(&image, 3, &s);
        assert!(
            three.iter().any(warm) && three.iter().any(dark),
            "{three:?}"
        );
    }

    #[test]
    fn a_point_far_from_its_colour_in_lightness_is_unrendered() {
        // Retour du 09/12/2026 : un chien presque noir (7 %) fondu dans les clairs, la
        // clarté ne comptant qu'à moitié dans les familles ; « Auto » le voit sans couleur.
        let s = PaletteSettings::default();
        let space = |p: [f32; 3]| to_family(p, &s);
        let light = [0.75, 0.02, 0.0];
        let dog = [0.28, 0.012, 0.0];
        let flat: Vec<[f32; 3]> = std::iter::repeat_n(light, 93)
            .chain(std::iter::repeat_n(dog, 7))
            .collect();
        let pixels: Vec<[f32; 3]> = flat.iter().map(|&p| space(p)).collect();
        let one = [Swatch {
            oklab: [0.72, 0.02, 0.0],
            share: 1.0,
        }];
        let share = unrendered_share(&flat, &pixels, &one, &s, true, &space);
        assert!((share - 0.07).abs() < 1e-6, "{share}");
        let off = PaletteSettings {
            family_light_gap: 9.0,
            ..s
        };
        assert_eq!(
            unrendered_share(&flat, &pixels, &one, &off, true, &space),
            0.0
        );
    }

    #[test]
    fn auto_leaves_no_crumbs() {
        // Retour du 09/12/2026 : les pixels mêlés d'un bord (JPEG) gardaient leur couleur
        // en « Auto », une miette de 0,4 % ; rendus à la couleur la plus proche.
        let image = bands(&[
            ([30, 60, 160], 130),
            ([120, 70, 110], 1),
            ([220, 120, 40], 69),
        ]);
        let s = PaletteSettings::default();
        let (_, swatches) = auto_colours(&image, 8, &s, 0.4, 0.38, 200);
        assert!(
            swatches.iter().all(|w| w.share >= s.min_share),
            "{swatches:?}"
        );
        assert_eq!(swatches.len(), 2);
    }

    #[test]
    fn colours_are_split_by_hue_family_first() {
        // Retour du 09/12/2026 (même photo, valeurs mesurées) : la peau, de la teinte du
        // bonnet mais peu saturée et claire, allait avec le pull kaki. Rangé par familles,
        // comme l'œil : 3 couleurs, kaki, rouge, violet ; 4, la peau à part.
        let mut colours = Vec::new();
        let ramp = |from: [f32; 3], to: [f32; 3], t: f32| -> [u8; 3] {
            std::array::from_fn(|c| (from[c] + (to[c] - from[c]) * t).round() as u8)
        };
        for i in 0..33 {
            colours.push((
                ramp([70.0, 45.0, 85.0], [90.0, 60.0, 105.0], i as f32 / 32.0),
                1,
            ));
        }
        for i in 0..52 {
            colours.push((
                ramp([60.0, 62.0, 57.0], [130.0, 132.0, 125.0], i as f32 / 51.0),
                1,
            ));
        }
        colours.push(([147, 39, 42], 6));
        for i in 0..9 {
            colours.push((
                ramp([168.0, 120.0, 114.0], [241.0, 202.0, 200.0], i as f32 / 8.0),
                1,
            ));
        }
        let image = bands(&colours);
        let s = PaletteSettings::default();
        let kind = |w: &Swatch| -> &str {
            let (hue, chroma) = w.hue_chroma();
            let l = w.oklab[0];
            if chroma < 0.03 {
                "kaki"
            } else if hue < 0.0 || hue > 270.0 {
                "violet"
            } else if chroma > 0.1 {
                "rouge"
            } else if l > 0.6 {
                "peau"
            } else {
                "rouge"
            }
        };
        let kinds = |k: usize| -> Vec<String> {
            let mut v: Vec<String> = posterize(&image, k, &s)
                .1
                .iter()
                .map(|w| kind(w).to_string())
                .collect();
            v.sort();
            v
        };
        assert_eq!(kinds(3), ["kaki", "rouge", "violet"]);
        assert_eq!(kinds(4), ["kaki", "peau", "rouge", "violet"]);
        // Chaque pixel : à 3 couleurs, la peau prend celle du bonnet, pas celle du pull.
        let (out, _) = posterize(&image, 3, &s);
        let (hat, skin, sweater) = (88, 95, 70);
        assert_eq!(out.pixel(skin, 5), out.pixel(hat, 5), "peau avec le bonnet");
        assert_ne!(out.pixel(skin, 5), out.pixel(sweater, 5));
        // En couleurs perçues aussi (même retour : elles gardaient l'ancien calcul).
        let (out, _) = posterize_with(&image, 3, &s, true);
        assert_eq!(
            out.pixel(skin, 5),
            out.pixel(hat, 5),
            "perçues : peau avec le bonnet"
        );
        assert_ne!(out.pixel(skin, 5), out.pixel(sweater, 5));
    }

    #[test]
    fn shaded_posterize_keeps_dark_hues_apart() {
        // Retour du 06/12/2026 : 90 % de sombres (bleu nuit, jaune foncé) et quelques
        // clairs variés ; à 4 couleurs, le choix en OKLab dépense ses couleurs sur les
        // clairs et met les deux sombres ensemble, celui des ombres les sépare.
        let colours: [[u8; 3]; 5] = [
            [5, 12, 21],
            [48, 34, 13],
            [230, 180, 180],
            [120, 200, 90],
            [200, 90, 200],
        ];
        let (w, h) = (100u32, 40u32);
        let mut data = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                let c = match x {
                    0..45 => colours[0],
                    45..90 => colours[1],
                    90..94 => colours[2],
                    94..97 => colours[3],
                    _ => colours[4],
                };
                data.extend_from_slice(&c);
            }
        }
        let bitmap = Bitmap {
            width: w,
            height: h,
            data,
        };
        let settings = PaletteSettings::default();
        let apart = |out: &Bitmap| {
            let px = |x: usize| out.data[x * 3..x * 3 + 3].to_vec();
            px(10) != px(60)
        };
        let (shaded, sw) = posterize_shaded(&bitmap, 4, &settings);
        assert!(
            apart(&shaded),
            "familles : bleu nuit et jaune séparés {sw:?}"
        );
        // La case « Ombres » (essai) : le calcul du 06/12/2026, qui les séparait aussi.
        let shadows = PaletteSettings {
            shadow_space: true,
            ..settings
        };
        let (shaded, sw) = posterize_shaded(&bitmap, 4, &shadows);
        assert!(apart(&shaded), "ombres : bleu nuit et jaune séparés {sw:?}");
        assert_eq!(
            posterize_shaded(&bitmap, 4, &shadows).0.data,
            posterize_in(&bitmap, 4, &shadows, true).0.data
        );
        // OKLab les mettait ensemble ; la vue en couleurs (familles de teintes, retour du
        // 09/12/2026) les sépare aussi.
        let (plain, _) = posterize(&bitmap, 4, &settings);
        assert!(apart(&plain), "familles : bleu nuit et jaune séparés");
    }

    #[test]
    fn auto_keeps_a_gradient_whole_and_a_real_edge_apart() {
        // Idée du 06/12/2026 : un ciel en dégradé reste un ciel (ses bandes se fondent),
        // une silhouette sombre devant reste à part (vrai bord).
        let (w, h) = (240u32, 160u32);
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if y > 110 && (60..180).contains(&x) {
                    data.extend_from_slice(&[25, 20, 18]);
                } else {
                    let t = y as f32 / h as f32;
                    let mix = |a: f32, b: f32| (a + (b - a) * t) as u8;
                    data.extend_from_slice(&[mix(10.0, 40.0), mix(60.0, 120.0), mix(110.0, 190.0)]);
                }
            }
        }
        let image = Bitmap {
            width: w,
            height: h,
            data,
        };
        let settings = PaletteSettings::default();
        let (_, swatches) = auto_colours(&image, 8, &settings, 0.4, 0.38, 200);
        assert_eq!(swatches.len(), 2, "{swatches:?}");
    }

    #[test]
    fn auto_smooth_is_the_strongest_that_keeps_every_colour() {
        // Idée du 06/12/2026 : le plus fort lissage qui garde toutes les couleurs. Un grand
        // fond, une bande moyenne et un petit carré : au plus fort, le carré disparaîtrait.
        let (a, b, c) = (
            Swatch {
                oklab: srgb_to_oklab([200, 60, 40]),
                share: 0.0,
            },
            Swatch {
                oklab: srgb_to_oklab([40, 60, 200]),
                share: 0.0,
            },
            Swatch {
                oklab: srgb_to_oklab([60, 180, 60]),
                share: 0.0,
            },
        );
        let swatches = [a, b, c];
        let (w, h) = (200u32, 200u32);
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let s = if (90..106).contains(&x) && (90..106).contains(&y) {
                    c
                } else if y < 70 {
                    b
                } else {
                    a
                };
                data.extend_from_slice(&s.working());
            }
        }
        let image = Bitmap {
            width: w,
            height: h,
            data,
        };
        let max = 0.2;
        assert!(masses(&image, &swatches, 1.25 * max, max).1.len() < 3);
        let smooth = auto_smooth(&image, &swatches, max, 1.25, 200, 8);
        assert!(smooth > 0.0 && smooth < max, "{smooth}");
        assert_eq!(masses(&image, &swatches, 1.25 * smooth, smooth).1.len(), 3);
        // Rien à perdre : le plus fort.
        let two = [a, b];
        let mut data2 = Vec::new();
        for y in 0..h {
            for _ in 0..w {
                data2.extend_from_slice(&(if y < 100 { b } else { a }).working());
            }
        }
        let halves = Bitmap {
            width: w,
            height: h,
            data: data2,
        };
        assert_eq!(auto_smooth(&halves, &two, max, 1.25, 200, 8), max);
    }

    #[test]
    fn an_ambiguous_dark_strip_takes_the_colour_around_it() {
        // Idée de l'utilisateur, 06/12/2026 : le bord sombre d'un fond jaune, vignetté,
        // prenait le bleu nuit du pull ; entouré de jaune, il doit tirer vers le jaune.
        let (navy, yellow, dark) = ([5u8, 12, 21], [48u8, 34, 13], [9u8, 9, 10]);
        // Jugé dans l'espace des ombres, celui du réglage d'alors.
        let shadows = PaletteSettings {
            shadow_space: true,
            ..PaletteSettings::default()
        };
        let swatches = [
            Swatch {
                oklab: working_to_oklab(navy),
                share: 0.5,
            },
            Swatch {
                oklab: working_to_oklab(yellow),
                share: 0.5,
            },
        ];
        let (w, h) = (20u32, 60u32);
        let row = |y: u32| match y {
            10..14 => dark,
            0..30 => yellow,
            _ => navy,
        };
        let mut image = Vec::new();
        let mut posterized = Vec::new();
        for y in 0..h {
            for _ in 0..w {
                let c = row(y);
                image.extend_from_slice(&c);
                // La réduction seule : le noir va au bleu nuit, plus proche.
                let near = if c == dark || c == navy { 0 } else { 1 };
                posterized.extend_from_slice(&swatches[near].working());
            }
        }
        let image = Bitmap {
            width: w,
            height: h,
            data: image,
        };
        let posterized = Bitmap {
            width: w,
            height: h,
            data: posterized,
        };
        let at =
            |b: &Bitmap, y: u32| b.data[(y * w * 3) as usize..(y * w * 3 + 3) as usize].to_vec();
        assert_eq!(at(&posterized, 12), swatches[0].working().to_vec());
        let (out, _) = settle_ambiguous(&image, &posterized, &swatches, 0.5, &shadows);
        assert_eq!(
            at(&out, 12),
            swatches[1].working().to_vec(),
            "la bande : jaune"
        );
        assert_eq!(
            at(&out, 45),
            swatches[0].working().to_vec(),
            "le pull : bleu nuit"
        );
        // À 1, chaque pixel est sûr : rien ne change.
        let (same, _) = settle_ambiguous(&image, &posterized, &swatches, 1.0, &shadows);
        assert_eq!(same.data, posterized.data);
    }

    #[test]
    fn dark_navy_and_dark_yellow_stay_apart() {
        // Retour du 06/12/2026 : un pull bleu nuit sur un fond jaune foncé, proches en
        // OKLab parce que sombres, mais franchement différents à l'œil ; un noir et un
        // presque noir, eux, restent proches.
        let navy = srgb_to_oklab([5, 12, 21]);
        let yellow = srgb_to_oklab([48, 34, 13]);
        assert!(oklab_distance(navy, yellow) < 0.15);
        assert!(
            shade_distance(navy, yellow) > 0.15,
            "{}",
            shade_distance(navy, yellow)
        );
        let (black, near) = (srgb_to_oklab([4, 4, 4]), srgb_to_oklab([12, 12, 11]));
        assert!(shade_distance(black, near) < 0.05);
        // En pleine lumière, à peu près OKLab.
        let (a, b) = (srgb_to_oklab([200, 120, 60]), srgb_to_oklab([180, 140, 90]));
        let ratio = shade_distance(a, b) / oklab_distance(a, b);
        assert!((0.7..1.4).contains(&ratio), "{ratio}");
    }

    #[test]
    fn close_colours_merge_and_distinct_ones_stay() {
        // Trois bandes : deux bleus voisins et un orange. À un petit seuil, rien ne
        // fusionne ; à un seuil moyen, les deux bleus ; l'orange reste à part.
        let blue = Swatch {
            oklab: srgb_to_oklab([30, 60, 160]),
            share: 0.4,
        };
        let blue2 = Swatch {
            oklab: srgb_to_oklab([40, 70, 175]),
            share: 0.3,
        };
        let orange = Swatch {
            oklab: srgb_to_oklab([220, 120, 40]),
            share: 0.3,
        };
        let swatches = [blue, blue2, orange];
        let (w, h) = (10u32, 10u32);
        let mut data = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                let s = if x < 4 {
                    blue
                } else if x < 7 {
                    blue2
                } else {
                    orange
                };
                data.extend_from_slice(&s.working());
            }
        }
        let bitmap = Bitmap {
            width: w,
            height: h,
            data,
        };
        let (_, kept) = merge_colours(&bitmap, &swatches, 0.01);
        assert_eq!(kept.len(), 3);
        let (out, merged) = merge_colours(&bitmap, &swatches, 0.1);
        assert_eq!(merged.len(), 2, "{merged:?}");
        assert!((merged[0].share - 0.7).abs() < 1e-3, "{merged:?}");
        // Les pixels des deux bleus ont la même couleur, l'orange la sienne.
        let px = |x: usize| &out.data[x * 3..x * 3 + 3];
        assert_eq!(px(0), px(5));
        assert_ne!(px(0), px(8));
    }

    #[test]
    fn oklab_round_trips_and_white_is_l_one() {
        let white = srgb_to_oklab([255, 255, 255]);
        assert!((white[0] - 1.0).abs() < 1e-3 && white[1].abs() < 1e-3);
        for c in [[200, 30, 40], [10, 120, 230], [128, 128, 128]] {
            let s = Swatch {
                oklab: srgb_to_oklab(c),
                share: 1.0,
            };
            let back = s.srgb();
            for k in 0..3 {
                assert!(back[k].abs_diff(c[k]) <= 1, "{c:?} → {back:?}");
            }
        }
    }

    #[test]
    fn two_colours_give_two_swatches_with_their_shares() {
        // Trois quarts de rouge, un quart de bleu (dans l'espace de travail).
        let img = bands(&[([200, 40, 40], 120), ([40, 60, 200], 40)]);
        let p = extract(&img, &PaletteSettings::default());
        assert_eq!(p.swatches.len(), 2, "{p:?}");
        assert!((p.swatches[0].share - 0.75).abs() < 0.03, "{p:?}");
        let red = working_to_oklab([200, 40, 40]);
        assert!(oklab_distance(p.swatches[0].oklab, red) < 0.01);
        let sum: f32 = p.swatches.iter().map(|s| s.share).sum();
        assert!((sum - 1.0).abs() < 1e-4);
    }

    #[test]
    fn same_image_same_palette() {
        let img = bands(&[
            ([200, 40, 40], 50),
            ([40, 160, 60], 30),
            ([40, 60, 200], 20),
            ([230, 220, 90], 10),
        ]);
        let s = PaletteSettings::default();
        assert_eq!(extract(&img, &s), extract(&img, &s));
    }

    #[test]
    fn tiny_specks_and_near_duplicates_are_dropped() {
        // Deux rouges indiscernables fusionnent ; un point vert de 1 % disparaît sous un
        // seuil des miettes (`crumbs`) de 2 %.
        let img = bands(&[([200, 40, 40], 60), ([201, 41, 40], 39), ([40, 200, 40], 1)]);
        let settings = PaletteSettings {
            crumbs: 0.02,
            ..PaletteSettings::default()
        };
        let p = extract(&img, &settings);
        assert_eq!(p.swatches.len(), 1, "{p:?}");
        assert!((p.swatches[0].share - 1.0).abs() < 1e-4);
    }

    #[test]
    fn closer_palettes_have_smaller_distances() {
        let s = PaletteSettings::default();
        let a = extract(&bands(&[([200, 40, 40], 80), ([40, 60, 200], 20)]), &s);
        let near = extract(&bands(&[([190, 50, 45], 80), ([40, 60, 200], 20)]), &s);
        let far = extract(&bands(&[([40, 160, 60], 80), ([230, 220, 90], 20)]), &s);
        let w = s.chroma_weight;
        assert_eq!(distance(&a, &a, w), 0.0);
        assert!(distance(&a, &near, w) < distance(&a, &far, w));
        assert!((distance(&a, &near, w) - distance(&near, &a, w)).abs() < 1e-6);
        assert!(distance(&a, &Palette::default(), w).is_infinite());
    }

    #[test]
    fn hue_counts_more_than_lightness_for_dark_backgrounds() {
        // Retour du 21/11/2026 : référence au fond bleu nuit ; une photo violette au fond
        // sombre doit être plus proche qu'une photo brune au fond sombre, nettement.
        let s = PaletteSettings::default();
        let reference = extract(
            &bands(&[([3, 37, 106], 62), ([3, 13, 50], 18), ([36, 87, 195], 20)]),
            &s,
        );
        let purple = extract(
            &bands(&[([26, 10, 74], 50), ([176, 64, 224], 30), ([5, 8, 48], 20)]),
            &s,
        );
        let brown = extract(
            &bands(&[([26, 21, 18], 55), ([58, 42, 34], 25), ([128, 96, 80], 20)]),
            &s,
        );
        let gap = |w: f32| distance(&reference, &brown, w) - distance(&reference, &purple, w);
        assert!(gap(s.chroma_weight) > 0.0, "la violette d'abord");
        assert!(
            gap(s.chroma_weight) > 2.0 * gap(1.0),
            "l'écart se creuse : {} contre {}",
            gap(s.chroma_weight),
            gap(1.0)
        );
    }

    #[test]
    fn similar_palettes_are_kept_under_the_threshold_closest_first() {
        // a : 0,05 ; b : sans palette possible ; c : 0,01 ; d : pas encore calculée ; e : 0,2.
        let items = ["a", "b", "c", "d", "e"];
        let distance = |s: &&str| match *s {
            "a" => Some(Some(0.05)),
            "b" => None,
            "c" => Some(Some(0.01)),
            "d" => Some(None),
            _ => Some(Some(0.2)),
        };
        assert_eq!(rank_similar(items.to_vec(), distance, 0.1), ["c", "a", "d"]);
    }

    #[test]
    fn grey_and_toned_palettes_are_monochrome_a_warm_colour_one_is_not() {
        let s = PaletteSettings::default();
        let mono = s.monochrome();
        let from = |hexes: &[(&str, f32)]| Palette {
            coverage: Default::default(),
            perceived: None,
            swatches: hexes
                .iter()
                .map(|(h, share)| {
                    let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap();
                    Swatch {
                        oklab: srgb_to_oklab([v(1), v(3), v(5)]),
                        share: *share,
                    }
                })
                .collect(),
        };
        let grey = from(&[("#e6e6e6", 0.6), ("#1e1e1e", 0.4)]);
        assert!(grey.is_monochrome(mono, s.colour_min_share));
        let speck = from(&[("#e6e6e6", 0.99), ("#c81e1e", 0.01)]);
        assert!(
            speck.is_monochrome(mono, s.colour_min_share),
            "miette ignorée"
        );
        // Sépia : teintes de 64 à 78°.
        let sepia = from(&[
            ("#2b2118", 0.3),
            ("#5e4a36", 0.3),
            ("#a88b6a", 0.2),
            ("#e0cdb0", 0.2),
        ]);
        assert!(sepia.is_monochrome(mono, s.colour_min_share), "sépia");
        // Série brune en couleur (retour du 21/11/2026) : teintes de 32 à 58°.
        let brown = from(&[
            ("#151414", 0.51),
            ("#272221", 0.14),
            ("#655346", 0.11),
            ("#433831", 0.09),
            ("#d8a79d", 0.08),
            ("#a67e66", 0.07),
        ]);
        assert!(
            !brown.is_monochrome(mono, s.colour_min_share),
            "brune en couleur"
        );
        let blue = from(&[("#e6e6e6", 0.6), ("#283cc8", 0.4)]);
        assert!(!blue.is_monochrome(mono, s.colour_min_share));
        assert_eq!(hue_range(&mut [350.0, 10.0]), 20.0, "autour de 0°");
    }

    #[test]
    fn gamut_mapping_keeps_lightness_and_hue() {
        let wild = [0.6, 0.3, -0.3];
        let mapped = gamut_map(wild);
        assert_eq!(mapped[0], 0.6);
        let (h0, h1) = (wild[2].atan2(wild[1]), mapped[2].atan2(mapped[1]));
        assert!((h0 - h1).abs() < 1e-4);
        assert!(
            oklab_to_linear_srgb(mapped)
                .iter()
                .all(|v| (-1e-3..=1.001).contains(v))
        );
        let grey = [0.5, 0.0, 0.0];
        assert_eq!(gamut_map(grey), grey, "déjà dedans");
    }

    #[test]
    fn stack_links_scale_palette_distances_and_cut_on_unknown() {
        let s = PaletteSettings::default();
        let blue = extract(&bands(&[([30, 60, 200], 10)]), &s);
        let red = extract(&bands(&[([220, 40, 40], 10)]), &s);
        let links = stack_links(
            &[Some(&blue), Some(&blue), Some(&red), None],
            &[Some(0), Some(2), Some(100), None],
            &s,
        );
        assert_eq!(links.len(), 3);
        let l0 = links[0].unwrap();
        assert_eq!((l0.distance, l0.gap_s), (0.0, Some(2.0)));
        let l1 = links[1].unwrap();
        assert!(l1.distance > 0.3 && l1.distance <= 1.0, "{l1:?}");
        assert_eq!(l1.gap_s, Some(98.0));
        assert!(links[2].is_none(), "palette inconnue : coupé");
    }

    #[test]
    fn nearest_colour_ignores_specks() {
        let p = Palette {
            coverage: Default::default(),
            perceived: None,
            swatches: vec![
                Swatch {
                    oklab: [0.5, 0.1, 0.0],
                    share: 0.9,
                },
                Swatch {
                    oklab: [0.5, -0.1, 0.0],
                    share: 0.01,
                },
            ],
        };
        let target = [0.5, -0.1, 0.0];
        let s = PaletteSettings::default();
        assert_eq!(p.nearest(target, &s, 0.0), Some(0.0));
        // La miette ignorée : la couleur restante, de teinte opposée, est loin.
        let far = p.nearest(target, &s, 0.02).unwrap();
        assert!(
            (far - search_distance([0.5, 0.1, 0.0], target, &s)).abs() < 1e-6,
            "la miette ignorée"
        );
        assert_eq!(Palette::default().nearest(target, &s, 0.0), None);
    }

    #[test]
    fn share_near_finds_a_colour() {
        let p = extract(
            &bands(&[([200, 40, 40], 70), ([40, 60, 200], 30)]),
            &PaletteSettings::default(),
        );
        let blue = working_to_oklab([45, 65, 195]);
        let s = PaletteSettings::default();
        // Un bleu voisin, dans la tolérance de départ : ses 30 %.
        assert!((p.share_near(blue, s.colour_radius, &s) - 0.3).abs() < 0.03);
        assert_eq!(
            p.share_near(srgb_to_oklab([0, 255, 0]), s.colour_radius, &s),
            0.0
        );
    }

    #[test]
    fn a_colour_picked_on_the_photo_finds_the_photo() {
        // Retour du 21/11/2026 (vidéo) : la peau dans l'ombre, orangée et saturée, était
        // fondue dans une couleur moyenne de la palette, bien moins saturée ; pipetée sur
        // la photo, elle ne retrouvait pas la photo. La couverture compte les vrais pixels.
        let skin_shadow = [121u8, 66, 24];
        let image = bands(&[
            ([20, 18, 17], 50),
            ([150, 110, 85], 20),
            ([170, 130, 105], 10),
            (skin_shadow, 5),
            ([90, 80, 72], 15),
        ]);
        let s = PaletteSettings::default();
        let palette = extract(&image, &s);
        let picked = working_to_oklab(skin_shadow);
        let reach = palette.nearest(picked, &s, s.colour_min_share).unwrap();
        // Trouvée dans la tolérance de départ (les cases de la couverture laissent un petit
        // écart, que la teinte et la saturation, comptées plus, agrandissent).
        assert!(reach < s.colour_radius, "trouvée : {reach}");
        assert!(
            (palette.share_near(picked, 0.05, &s) - 0.05).abs() < 0.02,
            "5 % de l'image"
        );
        // Une couleur absente reste loin ; une miette sous la part minimale ne compte pas.
        let blue = working_to_oklab([30, 60, 200]);
        assert!(palette.nearest(blue, &s, 0.02).unwrap() > 0.3);
        assert!(palette.nearest(picked, &s, 0.2).unwrap() > reach);
    }

    #[test]
    fn a_warm_portrait_is_not_taken_for_a_toned_monochrome() {
        // Retour du 21/11/2026 (vidéo) : fond sombre, peau chaude peu saturée en moyenne ;
        // la peau dans l'ombre, plus saturée, en fait une photo en couleur. Un vrai virage
        // (sépia léger partout) reste monochrome.
        let s = PaletteSettings {
            colors: 3,
            ..PaletteSettings::default()
        };
        let mono = s.monochrome();
        let portrait = extract(
            &bands(&[
                ([20, 18, 17], 60),
                ([130, 115, 105], 25),
                ([121, 80, 50], 6),
                ([90, 82, 76], 9),
            ]),
            &s,
        );
        // Ses couleurs moyennes seules la diraient virée (le cas de la vidéo)…
        let averages_only = Palette {
            coverage: Coverage::default(),
            ..portrait.clone()
        };
        assert!(
            averages_only.is_monochrome(mono, s.colour_min_share),
            "{portrait:?}"
        );
        // … ses vrais pixels, non.
        assert!(!portrait.is_monochrome(mono, s.colour_min_share));
        let sepia = extract(
            &bands(&[
                ([40, 34, 28], 40),
                ([110, 95, 80], 30),
                ([180, 160, 140], 30),
            ]),
            &s,
        );
        assert!(sepia.is_monochrome(mono, s.colour_min_share));
    }

    #[test]
    fn grey_is_black_and_white_and_a_toning_is_not() {
        let s = PaletteSettings::default();
        let grey = extract(&bands(&[([30, 30, 30], 50), ([200, 200, 200], 50)]), &s);
        assert!(grey.is_grey(s.monochrome(), s.colour_min_share));
        let toned = extract(&bands(&[([60, 48, 38], 50), ([150, 118, 95], 50)]), &s);
        assert!(!toned.is_grey(s.monochrome(), s.colour_min_share));
    }

    #[test]
    fn an_ochre_finds_ochre_backgrounds_not_warm_skin() {
        // Retour du 09/12/2026 (vidéo) : l'ocre d'un fond pipeté (#8a651c) retrouvait des
        // portraits au fond violet, sans jaune : leurs ombres de peau orangées, la barbe, le
        // bord du bonnet étaient proches en OKLab. La teinte et la saturation comptent plus.
        let srgb = |c: [u8; 3]| {
            Swatch {
                oklab: srgb_to_oklab(c),
                share: 0.0,
            }
            .working()
        };
        let s = PaletteSettings::default();
        let ochre = srgb_to_oklab([0x8a, 0x65, 0x1c]);
        let yellow_back = bands(&[
            (srgb([0x8a, 0x65, 0x1c]), 30),
            (srgb([0x50, 0x3a, 0x10]), 20),
            (srgb([0x15, 0x18, 0x25]), 40),
            (srgb([0xc8, 0xa0, 0x90]), 10),
        ]);
        let violet_back = bands(&[
            (srgb([0x52, 0x3b, 0x61]), 40),
            (srgb([0xa0, 0x70, 0x5a]), 15),
            (srgb([0xd5, 0xa5, 0x90]), 10),
            (srgb([0x8a, 0x85, 0x80]), 15),
            (srgb([0x5e, 0x47, 0x43]), 10),
            (srgb([0xa0, 0x2f, 0x34]), 10),
        ]);
        let reach = |image: &Bitmap, s: &PaletteSettings| {
            extract(image, s)
                .nearest(ochre, s, s.colour_coverage)
                .unwrap()
        };
        assert!(reach(&yellow_back, &s) < s.colour_radius, "le fond ocre");
        assert!(
            reach(&violet_back, &s) > s.colour_radius_max,
            "ni au bout du curseur"
        );
    }

    #[test]
    fn a_small_highlight_is_found_with_the_colour_coverage() {
        // Retour du 21/11/2026 (vidéo) : un reflet orangé pipeté sur une photo violette ne
        // la retrouvait pas : moins de 2 % de l'image.
        let s = PaletteSettings::default();
        let highlight = [250u8, 170, 120];
        let image = bands(&[([60, 20, 160], 99), (highlight, 1)]);
        let palette = extract(&image, &s);
        let picked = working_to_oklab(highlight);
        assert!(
            palette.nearest(picked, &s, s.colour_min_share).unwrap() > s.colour_radius,
            "à 2 %, pas trouvé"
        );
        assert!(
            palette.nearest(picked, &s, s.colour_coverage).unwrap() < s.colour_radius,
            "à 0,5 %, trouvé"
        );
    }

    #[test]
    fn keeping_similar_items_keeps_their_order() {
        let items = vec![
            ("a", Some(Some(0.3))),
            ("b", None),
            ("c", Some(None)),
            ("d", Some(Some(0.1))),
            ("e", Some(Some(0.9))),
        ];
        let kept = keep_similar(items.clone(), |i| i.1, 0.5);
        assert_eq!(
            kept.iter().map(|i| i.0).collect::<Vec<_>>(),
            ["a", "c", "d"]
        );
        let ranked = rank_similar(items, |i| i.1, 0.5);
        assert_eq!(
            ranked.iter().map(|i| i.0).collect::<Vec<_>>(),
            ["d", "a", "c"]
        );
    }

    #[test]
    fn the_average_colour_finds_the_colour_cast_only() {
        // Idée de l'utilisateur (23/11/2026) : une photo à dominante bleue avec un peu de
        // peau sort d'une recherche de la peau ; en couleur moyenne, non.
        let s = PaletteSettings::default();
        let (blue, skin) = ([40u8, 70, 150], [210u8, 160, 130]);
        let blue_cast = extract(&bands(&[(blue, 85), (skin, 15)]), &s);
        let portrait = extract(&bands(&[(skin, 85), (blue, 15)]), &s);
        let query = |c: [u8; 3], mean| ColourQuery {
            colours: vec![working_to_oklab(c)],
            radius: s.colour_radius,
            hierarchy: None,
            proximity: s.colour_proximity,
            widen: s.colour_widen,
            mean,
        };
        let cost = |p: &Palette, q: &ColourQuery| p.colours_cost(q, &s, s.colour_coverage);
        let ordinary = query(skin, None);
        assert!(cost(&blue_cast, &ordinary).is_some() && cost(&portrait, &ordinary).is_some());
        let mean = Some(s.mean_lightness);
        assert!(
            cost(&blue_cast, &query(skin, mean)).is_none(),
            "pas à dominante chair"
        );
        assert!(cost(&portrait, &query(skin, mean)).is_some());
        assert!(cost(&blue_cast, &query(blue, mean)).is_some());
        assert!(cost(&portrait, &query(blue, mean)).is_none());
        // Plus sombre, la même dominante (la clarté compte peu ; très sombre, un bleu est
        // aussi moins saturé en OKLab : la tolérance s'élargit au curseur).
        let dark = extract(&bands(&[([30u8, 50, 110], 100)]), &s);
        assert!(cost(&dark, &query([45u8, 75, 150], mean)).is_some());
        // La recherche ordinaire, qui compte la clarté pleinement, l'écarte.
        assert!(cost(&dark, &query([45u8, 75, 150], None)).is_none());
    }

    #[test]
    fn a_hierarchical_search_widens_the_tolerance_rank_by_rank() {
        // Idée de l'utilisateur (23/11/2026) : la première couleur plus précise que la
        // dernière.
        let s = PaletteSettings::default();
        let (red, blue) = ([200u8, 30, 30], [30u8, 40, 200]);
        let palette = extract(&bands(&[(red, 60), (blue, 40)]), &s);
        let red = working_to_oklab(red);
        // Un bleu un peu à côté : à 1,1 fois la tolérance.
        let mut off = working_to_oklab(blue);
        off[0] += 0.08;
        let d = palette.nearest(off, &s, s.colour_coverage).unwrap();
        let radius = d / 1.1;
        let query = |hierarchy| ColourQuery {
            colours: vec![red, off],
            radius,
            hierarchy,
            proximity: s.colour_proximity,
            widen: s.colour_widen,
            mean: None,
        };
        let cost = |q: &ColourQuery| palette.colours_cost(q, &s, s.colour_coverage);
        assert!(cost(&query(None)).is_none(), "absolue : trop loin");
        assert!(
            cost(&query(Some(s.colour_hierarchy))).is_some(),
            "2ᵉ rang : ×1,25"
        );
        // Dans l'autre ordre, le bleu en premier garde la tolérance du curseur.
        let reversed = ColourQuery {
            colours: vec![off, red],
            ..query(Some(s.colour_hierarchy))
        };
        assert!(cost(&reversed).is_none());
    }

    #[test]
    fn posterize_shows_the_image_in_k_colours() {
        // #492 (23/11/2026) : l'image en k couleurs ; 1, sa couleur moyenne.
        let s = PaletteSettings::default();
        let image = bands(&[
            ([200u8, 30, 30], 60),
            ([30u8, 40, 200], 30),
            ([240u8, 240, 230], 10),
        ]);
        let distinct = |b: &Bitmap| {
            let mut set = std::collections::HashSet::new();
            for px in b.data.as_chunks::<3>().0 {
                set.insert(*px);
            }
            set.len()
        };
        for k in [1usize, 2, 3] {
            let (out, swatches) = posterize(&image, k, &s);
            assert_eq!((out.width, out.height), (image.width, image.height));
            assert_eq!(distinct(&out), k, "k = {k}");
            assert_eq!(swatches.len(), k);
            let total: f32 = swatches.iter().map(|w| w.share).sum();
            assert!((total - 1.0).abs() < 1e-4);
            assert!(swatches.windows(2).all(|w| w[0].share >= w[1].share));
        }
        // 3 couleurs : les vraies, rouge d'abord (60 %).
        let (_, swatches) = posterize(&image, 3, &s);
        assert!((swatches[0].share - 0.6).abs() < 0.05);
        // 1 : la moyenne, entre le rouge et le bleu.
        let (_, mean) = posterize(&image, 1, &s);
        let [r, _, b] = mean[0].srgb();
        assert!(r > 80 && b > 40, "{:?}", mean[0].srgb());
    }

    #[test]
    fn perceived_colours_remove_the_dominant_light() {
        // Expérience du 23/11/2026 : sous une lumière violette, un visage beige rosé paraît
        // orange. En couleurs perçues, la petite zone tire vers l'orange (moins de bleu :
        // b plus grand), et le fond violet perd de sa couleur.
        let s = PaletteSettings::default();
        let (violet, face) = ([60u8, 20, 150], [158u8, 123, 163]);
        let image = bands(&[(violet, 85), (face, 15)]);
        let (_, raw) = posterize(&image, 2, &s);
        let (_, seen) = posterize_with(&image, 2, &s, true);
        let small = |w: &[Swatch]| *w.iter().min_by(|a, b| a.share.total_cmp(&b.share)).unwrap();
        let large = |w: &[Swatch]| *w.iter().max_by(|a, b| a.share.total_cmp(&b.share)).unwrap();
        assert!(
            small(&seen).oklab[2] > small(&raw).oklab[2] + 0.05,
            "{raw:?} {seen:?}"
        );
        let chroma = |w: Swatch| w.hue_chroma().1;
        assert!(chroma(large(&seen)) < chroma(large(&raw)));
        // Perçues, sans réduction (k = 0) : l'image entière, adaptée.
        let (whole, palette) = posterize_with(&image, 0, &s, true);
        assert!(
            !palette.is_empty() && palette.len() <= s.colors,
            "sa palette perçue"
        );
        // La palette perçue du cache (celle que cherchent les recherches).
        assert_eq!(palette, extract_perceived(&image, &s).swatches);
        assert_eq!((whole.width, whole.height), (image.width, image.height));
    }

    #[test]
    fn several_colours_are_all_required() {
        // #492 : plusieurs couleurs cherchées ensemble ; une seule qui manque écarte.
        let s = PaletteSettings::default();
        let (red, blue, green) = ([200u8, 30, 30], [30u8, 40, 200], [30u8, 180, 40]);
        let palette = extract(&bands(&[(red, 60), (blue, 40)]), &s);
        let query = |colours: &[[u8; 3]], hierarchy| ColourQuery {
            colours: colours.iter().map(|&c| working_to_oklab(c)).collect(),
            radius: s.colour_radius,
            hierarchy,
            proximity: s.colour_proximity,
            widen: s.colour_widen,
            mean: None,
        };
        let cost = |q: &ColourQuery| palette.colours_cost(q, &s, s.colour_coverage);
        assert!(cost(&query(&[red, blue], None)).is_some());
        assert!(
            cost(&query(&[red, green], None)).is_none(),
            "le vert manque"
        );
        // Une couleur seule : sa distance, comme avant.
        assert_eq!(
            cost(&query(&[red], None)),
            palette.nearest(working_to_oklab(red), &s, s.colour_coverage)
        );
    }

    #[test]
    fn a_hierarchical_search_puts_the_first_colour_first() {
        // #492 : recherche hiérarchique, l'image où la 1ʳᵉ couleur est la plus présente
        // passe devant ; absolue, l'ordre des couleurs ne compte pas.
        let s = PaletteSettings::default();
        let (red, blue) = ([200u8, 30, 30], [30u8, 40, 200]);
        let mostly_red = extract(&bands(&[(red, 80), (blue, 20)]), &s);
        let mostly_blue = extract(&bands(&[(red, 20), (blue, 80)]), &s);
        let query = |colours: &[[u8; 3]], hierarchy| ColourQuery {
            colours: colours.iter().map(|&c| working_to_oklab(c)).collect(),
            radius: s.colour_radius,
            hierarchy,
            proximity: s.colour_proximity,
            widen: s.colour_widen,
            mean: None,
        };
        let cost = |p: &Palette, q: &ColourQuery| p.colours_cost(q, &s, s.colour_coverage).unwrap();
        let red_first = query(&[red, blue], Some(s.colour_hierarchy));
        assert!(cost(&mostly_red, &red_first) < cost(&mostly_blue, &red_first));
        let blue_first = query(&[blue, red], Some(s.colour_hierarchy));
        assert!(cost(&mostly_blue, &blue_first) < cost(&mostly_red, &blue_first));
        let absolute = query(&[red, blue], None);
        let reversed = query(&[blue, red], None);
        for p in [&mostly_red, &mostly_blue] {
            assert!((cost(p, &absolute) - cost(p, &reversed)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_barely_tinted_jpeg_grey_is_still_black_and_white() {
        // Retour du 22/11/2026 : les photos en noir et blanc sortaient d'une recherche de
        // couleur peu saturée ; leur gris à peine teinté tombait dans une case colorée.
        let s = PaletteSettings::default();
        let samples = vec![[0.5f32, 0.02, 0.017]; 100];
        let p = Palette {
            swatches: vec![Swatch {
                oklab: [0.5, 0.02, 0.017],
                share: 1.0,
            }],
            coverage: Coverage::from_samples(&samples),
            perceived: None,
        };
        let [_, a, b] = cover_centre(cover_bin(samples[0]));
        assert!(
            a.hypot(b) > s.mono_chroma,
            "centre de case au-dessus du seuil"
        );
        assert!(p.is_grey(s.monochrome(), s.colour_min_share));
    }

    #[test]
    fn coverage_bins_round_trip_their_centres() {
        for oklab in [[0.5, 0.0, 0.0], [0.9, 0.2, -0.25], [0.1, -0.3, 0.31]] {
            let c = cover_centre(cover_bin(oklab));
            assert!(weighted_distance(c, oklab, 2.0) < 0.04, "{oklab:?} → {c:?}");
        }
    }

    #[test]
    fn the_perceived_palette_is_searched_in_perceived_colours() {
        // Sous une lumière violette, le visage beige rosé paraît orange : en couleurs
        // perçues, la palette du cache a cet orange, et une recherche de l'orange la trouve
        // plus près que dans la palette mesurée.
        let s = PaletteSettings::default();
        let (violet, face) = ([60u8, 20, 150], [158u8, 123, 163]);
        let image = bands(&[(violet, 85), (face, 15)]);
        let mut p = extract(&image, &s);
        p.perceived = Some(Box::new(extract_perceived(&image, &s)));
        let seen = p.view(true);
        assert!(!seen.swatches.is_empty() && seen.swatches.len() <= s.colors);
        assert!(
            !seen.coverage.is_empty(),
            "sa couverture, pour « contient »"
        );
        assert_eq!(
            p.view(false).swatches,
            extract(&image, &s).swatches,
            "mesurée : elle-même"
        );
        // La teinte du fond retirée : le violet du fond, perçu, moins coloré.
        let chroma = |p: &Palette| p.swatches[0].hue_chroma().1;
        assert!(chroma(seen) < chroma(&p), "{p:?}");
        // L'orange que l'œil voit (le visage adapté), cherché.
        let orange = seen
            .swatches
            .iter()
            .min_by(|a, b| a.share.total_cmp(&b.share))
            .unwrap()
            .oklab;
        let near = |p: &Palette| p.nearest(orange, &s, s.colour_coverage);
        assert!(near(seen).unwrap() < near(&p).unwrap_or(f32::INFINITY));
        // Une grande image est réduite d'abord (`perceived_side`) : même palette, à peu près.
        let big = Bitmap {
            width: image.width * 8,
            height: image.height * 8,
            data: (0..image.height * 8)
                .flat_map(|y| (0..image.width * 8).map(move |x| (x / 8, y / 8)))
                .flat_map(|(x, y)| image.pixel(x, y).unwrap())
                .collect(),
        };
        let from_big = extract_perceived(&big, &s);
        let orange_big = from_big.nearest(orange, &s, s.colour_coverage);
        assert!(orange_big.is_some_and(|d| d < 0.05), "{from_big:?}");
        // Les grandes couleurs, à peu près les mêmes (la réduction peut ajouter une petite
        // couleur de bord, entre les deux).
        for (a, b) in from_big.swatches.iter().zip(&seen.swatches).take(1) {
            assert!(
                oklab_distance(a.oklab, b.oklab) < 0.03,
                "{from_big:?} {seen:?}"
            );
        }
    }

    #[test]
    fn lightness_weight_groups_light_areas_together() {
        // Retour du 24/11/2026 : sous une lumière violette, la chemise claire allait avec
        // le fond bleu sombre plutôt qu'avec le visage ; la clarté comptée plus, elle
        // rejoint le visage.
        let mut s = PaletteSettings::default();
        let (bg, shirt, face) = ([20u8, 30, 90], [110u8, 70, 190], [220u8, 130, 70]);
        let image = bands(&[(bg, 60), (shirt, 25), (face, 15)]);
        let same = |b: &Bitmap, x: u32, y: u32| b.pixel(x, 5) == b.pixel(y, 5);
        let (by_hue, _) = posterize(&image, 2, &s);
        assert!(same(&by_hue, 70, 10), "teinte : la chemise avec le fond");
        s.posterize_lightness = 4.0;
        let (by_light, swatches) = posterize(&image, 2, &s);
        assert!(
            same(&by_light, 70, 95),
            "clarté : la chemise avec le visage"
        );
        assert!(!same(&by_light, 70, 10));
        // Les couleurs restent celles de la répartition par la teinte (retour du
        // 24/11/2026 : elles changeaient avec le curseur) ; seule l'étendue suit.
        s.posterize_lightness = 1.0;
        let (_, by_hue_colours) = posterize(&image, 2, &s);
        let mut a: Vec<[u8; 3]> = swatches.iter().map(Swatch::working).collect();
        let mut b: Vec<[u8; 3]> = by_hue_colours.iter().map(Swatch::working).collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn grey_levels_split_lightness_evenly() {
        // « N&B » : du noir au blanc à pas égaux, la plus sombre en noir.
        let sw = |l: f32| Swatch {
            oklab: [l, 0.05, 0.0],
            share: 0.3,
        };
        assert_eq!(grey_levels(&[sw(0.8), sw(0.2)]), vec![1.0, 0.0]);
        assert_eq!(
            grey_levels(&[sw(0.5), sw(0.9), sw(0.1)]),
            vec![0.5, 1.0, 0.0]
        );
        assert_eq!(grey_levels(&[sw(0.3)]), vec![0.5]);
        assert!(grey_levels(&[]).is_empty());
    }

    #[test]
    fn masses_absorb_specks_and_smooth_edges() {
        // Idée du 24/11/2026 : deux masses (le corps orange sur le fond bleu), sans les
        // petites taches bleues dans l'orange ni orange dans le bleu.
        let s = PaletteSettings::default();
        let (blue, orange) = ([20u8, 40, 90], [210u8, 100, 40]);
        let (w, h) = (100u32, 80u32);
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                // L'orange à droite, piqué de taches bleues ; le bleu piqué d'orange.
                let right = x >= 50;
                let speck = (x % 9 == 4) && (y % 7 == 3) && !(45..55).contains(&x);
                let c = if right != speck { orange } else { blue };
                data.extend_from_slice(&c);
            }
        }
        let image = Bitmap {
            width: w,
            height: h,
            data,
        };
        let (poster, swatches) = posterize(&image, 2, &s);
        let specks = |b: &Bitmap| {
            let left = b.pixel(4, 3).unwrap();
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|&(x, y)| (x < 50) != (b.pixel(x, y).unwrap() == left))
                .count()
        };
        assert!(specks(&poster) > 50, "piquée avant");
        let (clean, shares) = masses(&poster, &swatches, 0.01, 0.0);
        assert_eq!(specks(&clean), 0, "deux masses nettes");
        assert_eq!(shares.len(), 2);
        assert!((shares[0].share - 0.5).abs() < 0.01, "{shares:?}");
        // Sans aire minimale, le lissage seul retire aussi les taches isolées.
        let (smoothed, _) = masses(&poster, &swatches, 0.0, 0.02);
        assert_eq!(specks(&smoothed), 0);
        // Rien à faire : telle quelle.
        let (same, _) = masses(&poster, &swatches, 0.0, 0.0);
        assert_eq!(same.data, poster.data);
    }

    #[test]
    fn bytes_round_trip_and_reject_other_versions() {
        let image = bands(&[([200, 40, 40], 70), ([40, 60, 200], 30)]);
        let mut p = extract(&image, &PaletteSettings::default());
        assert_eq!(Palette::from_bytes(&p.to_bytes()), Some(p.clone()));
        // Avec sa palette perçue, rangée avec elle.
        p.perceived = Some(Box::new(extract_perceived(
            &image,
            &PaletteSettings::default(),
        )));
        assert!(p.perceived.as_ref().is_some_and(|v| **v != p));
        assert_eq!(Palette::from_bytes(&p.to_bytes()), Some(p.clone()));
        let mut bytes = p.to_bytes();
        bytes[0] ^= 0xff;
        assert_eq!(Palette::from_bytes(&bytes), None);
        assert_eq!(Palette::from_bytes(&bytes[..3]), None);
    }

    #[test]
    fn hue_places_red_near_zero_and_grey_has_no_chroma() {
        let red = Swatch {
            oklab: srgb_to_oklab([255, 0, 0]),
            share: 1.0,
        };
        let (h, c) = red.hue_chroma();
        assert!(h < 40.0 || h > 340.0, "{h}");
        assert!(c > 0.2);
        let grey = Swatch {
            oklab: srgb_to_oklab([128, 128, 128]),
            share: 1.0,
        };
        assert!(grey.hue_chroma().1 < 1e-3);
    }
}
