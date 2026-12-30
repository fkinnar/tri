//! État d'affichage gardé d'un lancement à l'autre (retour du 17/10/2026 : le collimateur
//! masqué réapparaissait au lancement suivant) : ce qu'on affiche ou masque d'une touche
//! (collimateur, carte de netteté, zones, histogramme, panneaux, barres, avance
//! automatique). Le fichier de configuration donne la valeur du premier lancement ;
//! ensuite, l'état est repris de `gui-state.toml`, dans le dossier de données (à côté du
//! dernier dossier ouvert). `[gui] remember_display = false` : toujours les valeurs de la
//! configuration.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Nom du fichier, dans le dossier de données.
const FILE: &str = "gui-state.toml";

/// État d'affichage ; `None` : pas encore mémorisé (valeur de la configuration).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplayState {
    /// Collimateur de mise au point (`m`).
    pub focus_point: Option<bool>,
    /// Carte de netteté (`p`).
    pub peaking: Option<bool>,
    /// Zones brûlées et bouchées (`o`).
    pub clipping: Option<bool>,
    /// Histogramme (`i`).
    pub histogram: Option<bool>,
    /// Courbe du JPEG boîtier sur l'histogramme d'un RAW (`j` en grand), 28/10/2026.
    pub histogram_camera: Option<bool>,
    /// Dernier format de paquet téléchargé depuis l'aide (« AppImage »…), 28/10/2026.
    pub download_format: Option<String>,
    /// Dernier dossier d'export de chaque préréglage (identifiant → dossier), retour du
    /// 14/11/2026.
    pub export_folders: Option<std::collections::BTreeMap<String, String>>,
    /// Dernier gabarit de nom de chaque préréglage d'export (#485).
    pub export_names: Option<std::collections::BTreeMap<String, String>>,
    /// Accentuation de sortie des exports (case de la boîte, 30/12/2026).
    pub export_sharpen: Option<bool>,
    /// Panneau des dossiers (`Maj+D`).
    pub folder_panel: Option<bool>,
    /// Panneau des métadonnées (`Maj+M`).
    pub metadata_panel: Option<bool>,
    /// Barre de filtres (`Maj+F`).
    pub filter_bar: Option<bool>,
    /// Bandeau de notation (`Maj+N`).
    pub rating_bar: Option<bool>,
    /// Infos et notes sur l'image en mode concentration (`Ctrl+I`).
    pub image_info: Option<bool>,
    /// Ordre des images (`f s`, `f r`).
    pub sort: Option<tri::sort::Order>,
    /// Fond de la grille et du plein écran (`Ctrl+L`) ; absent : celui du thème.
    pub background: Option<crate::settings::Color>,
    /// Avance automatique après une note (`Maj+A`).
    pub auto_advance: Option<bool>,
    /// Après un changement de filtre, la première image (<core.filter.restart>).
    pub filter_restart: Option<bool>,
    /// Filtres verrouillés (<core.filter.lock>).
    pub filter_lock: Option<bool>,
    /// Plein écran : passer en revue les développements (case de la section « Vue »).
    pub review_developments: Option<bool>,
    /// En entrant dans une pile : couverture ou première image (bouton du mode pile).
    pub stack_enter: Option<crate::settings::StackEnter>,
    /// Infos sur les vignettes de la grille (`Maj+T`).
    pub grid_info: Option<bool>,
    /// Taille des vignettes de la grille (curseur, `+` / `-`, `*`).
    pub grid_cell: Option<f32>,
    /// Rendu des vignettes (barre des filtres, `f d`, #114).
    pub grid_render: Option<crate::grid_render::GridRender>,
    /// Version montrée des photos qui en ont (#647, `g v`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_version: Option<tri::versions::Shown>,
    /// Sections repliées du panneau de droite (« filters », « grid »…), 27/10/2026.
    pub panel_folded: Option<Vec<String>>,
    /// Source des palettes de couleurs (#492) ; absente : aucune (pas de calcul).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_source: Option<tri::palette::SourceKind>,
    /// « Comme la grille » des palettes ; absent : oui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette_follow_grid: Option<bool>,
    /// Fenêtre à la fermeture (issue n° 58), reprise au lancement suivant.
    pub window: Option<WindowState>,
}

/// Taille, position et agrandissement de la fenêtre (points d'egui).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    /// Taille de l'intérieur hors agrandissement (rendue en sortant de l'agrandissement).
    pub size: [f32; 2],
    /// Coin haut gauche du cadre ; absent quand le système ne le donne pas (Wayland).
    pub position: Option<[f32; 2]>,
    /// Agrandie (plein écran du bureau, pas le mode concentration).
    pub maximized: bool,
}

/// La fenêtre `window` du lancement précédent appliquée à `viewport` : taille (si
/// plausible), position (si connue), agrandie.
pub fn restore_window(
    viewport: eframe::egui::ViewportBuilder,
    window: &WindowState,
) -> eframe::egui::ViewportBuilder {
    let [w, h] = window.size;
    let mut viewport = viewport.with_maximized(window.maximized);
    if w >= 1.0 && h >= 1.0 {
        viewport = viewport.with_inner_size([w, h]);
    }
    if let Some(position) = window.position {
        viewport = viewport.with_position(position);
    }
    viewport
}

/// État lu dans le dossier de données `data` ; vide si absent ou illisible (on repart des
/// valeurs de la configuration, sans gêner le lancement).
pub fn load(data: &Path) -> DisplayState {
    std::fs::read_to_string(data.join(FILE))
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

/// Écrit l'état dans le dossier de données `data` (fichier temporaire puis renommage : un
/// arrêt brutal ne laisse pas un fichier à moitié écrit).
pub fn save(data: &Path, state: &DisplayState) -> io::Result<()> {
    std::fs::create_dir_all(data)?;
    let text = toml::to_string(state).map_err(io::Error::other)?;
    let tmp = data.join(format!(".{FILE}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, data.join(FILE))
}

/// Filtres et tri d'un dossier, retenus d'un lancement à l'autre (demandé le 30/10/2026 :
/// on trie en plusieurs passes, filtre changé entre deux ; `[gui] remember_folder_view`).
/// La recherche par nom n'en fait pas partie (un geste du moment).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderView {
    /// RAW et / ou JPEG.
    pub kind: tri::filter::KindFilter,
    /// Étoiles, couleurs, drapeaux.
    pub notes: tri::notes::NotesRule,
    /// Comparaison du filtre d'étoiles.
    pub stars_op: tri::notes::StarsOp,
    /// Les mieux notées de chaque dossier, aux étoiles et aux couleurs (28/11/2026).
    pub stars_top_per_folder: bool,
    pub colors_top_per_folder: bool,
    /// Netteté.
    pub blur: Option<tri::sharpness::BlurRule>,
    /// Bien exposées.
    pub well_exposed: bool,
    /// Développées.
    pub developed: bool,
    /// Filtres inversés.
    pub inverted: bool,
    /// Ordre des images ; `None` : celui retenu pour tous.
    pub order: Option<tri::sort::Order>,
    /// Rendu des vignettes (`f d`, 31/10/2026) ; `None` : celui de la configuration.
    pub render: Option<crate::grid_render::GridRender>,
    /// « Empiler automatiquement » (11/11/2026) ; `None` : celui de la configuration.
    pub stacking: Option<bool>,
    /// Logiciels cochés du filtre « développées » (identifiants, #414) ; `None` : tous les
    /// installés. Ceux qu'on n'a pas ici restent écrits pour l'ordinateur qui les a.
    pub developed_engines: Option<Vec<String>>,
    /// Case « Sous-dossiers » (#414) ; `None` : `[gui.folders] subfolders`.
    pub subfolders: Option<bool>,
    /// Cases RAW / RAW+JPEG / JPEG d'un dossier regroupé (#392) ; `None` : toutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair_kinds: Option<tri::pairs::PairKinds>,
    /// Image où l'on en était (#414), chemin relatif au dossier avec des « / » ; écrite en
    /// quittant le dossier, pas à chaque image.
    pub current: Option<String>,
    /// Images des piles dépliées (#414), chemins relatifs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub expanded: Vec<String>,
    /// Photos dont la pile de développements est dépliée (#414), chemins relatifs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dev_unfolded: Vec<String>,
}

impl FolderView {
    /// Sans ce qui bouge en parcourant (image courante, piles dépliées) : ce qu'on compare
    /// à chaque image pour savoir s'il faut écrire.
    pub fn settled(&self) -> FolderView {
        FolderView {
            current: None,
            expanded: Vec::new(),
            dev_unfolded: Vec::new(),
            ..self.clone()
        }
    }
}

/// `path` relatif à `dir`, avec des « / » (le même sur tous les systèmes).
pub fn relative(dir: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(dir).ok()?;
    let parts: Vec<String> = rest
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Chemin écrit par [`relative`], recollé sous `dir`.
pub fn absolute(dir: &Path, relative: &str) -> std::path::PathBuf {
    relative
        .split('/')
        .filter(|c| !c.is_empty())
        .fold(dir.to_path_buf(), |p, c| p.join(c))
}

/// Filtres et tri retenus pour `dir`, s'il y en a ; `data` : dossier de données, pour le
/// repli ([`tri::store`] : dans le `.tri/` du dossier si l'interrupteur « garder les
/// données de tri ici » le couvre).
pub fn folder_view(data: Option<&Path>, dir: &Path) -> Option<FolderView> {
    serde_json::from_slice(&tri::store::read(data, dir, tri::store::VIEW)?).ok()
}

/// Retient `view` pour `dir` ; les filtres par défaut et pas de tri à lui : oublié.
pub fn remember_folder_view(data: Option<&Path>, dir: &Path, view: &FolderView) -> io::Result<()> {
    let json = (*view != FolderView::default())
        .then(|| serde_json::to_vec(view))
        .transpose()
        .map_err(io::Error::other)?;
    tri::store::write(data, dir, tri::store::VIEW, json.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_round_trips_and_a_bad_file_gives_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(load(dir.path()), DisplayState::default(), "absent");
        let state = DisplayState {
            focus_point: Some(false),
            histogram: Some(true),
            window: Some(WindowState {
                size: [1200.0, 800.0],
                position: Some([40.0, 30.0]),
                maximized: true,
            }),
            ..DisplayState::default()
        };
        save(dir.path(), &state).unwrap();
        assert_eq!(load(dir.path()), state);
        std::fs::write(dir.path().join(FILE), "focus_point = 12").unwrap();
        assert_eq!(load(dir.path()), DisplayState::default(), "illisible");
    }

    #[test]
    fn the_window_comes_back_as_it_was() {
        // Issue n° 58 : taille, position, agrandie ; sans position (Wayland), seulement le
        // reste ; une taille absurde ignorée.
        let window = WindowState {
            size: [1200.0, 800.0],
            position: Some([40.0, 30.0]),
            maximized: true,
        };
        let v = restore_window(eframe::egui::ViewportBuilder::default(), &window);
        assert_eq!(v.inner_size, Some(eframe::egui::vec2(1200.0, 800.0)));
        assert_eq!(v.position, Some(eframe::egui::pos2(40.0, 30.0)));
        assert_eq!(v.maximized, Some(true));
        let wayland = WindowState {
            size: [0.0, 0.0],
            position: None,
            maximized: false,
        };
        let v = restore_window(eframe::egui::ViewportBuilder::default(), &wayland);
        assert_eq!((v.inner_size, v.position), (None, None));
        assert_eq!(v.maximized, Some(false));
    }

    #[test]
    fn a_folder_view_is_kept_per_folder_and_forgotten_when_empty() {
        let dir = tempfile::tempdir().unwrap();
        let data = Some(dir.path());
        let (a, b) = (Path::new("/photos/a"), Path::new("/photos/b"));
        let view = FolderView {
            notes: tri::notes::NotesRule {
                stars: Some(tri::notes::StarsRule::AtLeast(2)),
                ..Default::default()
            },
            order: Some(tri::sort::Order {
                key: tri::sort::SortKey::Captured,
                descending: true,
            }),
            render: Some(crate::grid_render::GridRender::Cover),
            ..Default::default()
        };
        remember_folder_view(data, a, &view).unwrap();
        assert_eq!(folder_view(data, a), Some(view));
        assert_eq!(folder_view(data, b), None, "par dossier");
        remember_folder_view(data, a, &FolderView::default()).unwrap();
        assert_eq!(folder_view(data, a), None, "rien à retenir : oublié");
    }
}
