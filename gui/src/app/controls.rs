//! Contrôles de l'interface en blocs réutilisables (proposition du 07/11/2026, idée de
//! l'utilisateur) : chaque case, liste ou curseur du panneau de droite est dessiné par
//! une seule fonction, [`TriApp::control`], qui l'affiche *et* applique ce qu'on y
//! change. Le panneau l'appelle à sa place ; la palette de commandes l'appelle sous la
//! ligne de l'action correspondante ([`Control::of_action`]) : on y voit l'état (case
//! cochée, choix de la liste, curseur) et on le change sans quitter la palette. Changer
//! un contrôle ici le change partout.
//!
//! Le pointage au clavier du panneau (`side_begin` / `side_end`) ne vaut que dans le
//! panneau : dans la palette, le contrôle est hors de sa liste ([`Host::Palette`]).

use super::*;

/// Un contrôle de l'interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Control {
    /// Fichiers montrés : cases RAW et JPEG (une des deux reste cochée).
    FileKinds,
    /// Un filtre sur le contenu, sa case et, allumé, ses réglages (curseur de sévérité
    /// du flou, curseurs de l'exposition, logiciels des développées) :
    /// `FilterBlurry`, `FilterWellExposed` ou `FilterDeveloped`.
    Filter(Action),
    /// Ordre : la clé (liste) et le sens (flèche).
    Sort,
    /// Rendu affiché (liste).
    Render,
    /// Version montrée (liste, #647).
    Version,
    /// Empiler automatiquement (case) ; en grille, piles actives, leurs réglages dessous
    /// (similarité, « Tout déplier », « Réglages fins… »).
    Stacks,
    /// Passer en revue les développements (case, grisée en JPEG boîtier).
    ReviewDevelopments,
    /// Autoriser les actions sur les fichiers (case, écrite dans la configuration).
    FileActions,
    /// Taille des vignettes (curseur de la barre du bas ; `+` / `-` en grille).
    GridSize,
}

/// Où le contrôle est dessiné.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Host {
    /// Le panneau de droite : pointable au clavier.
    Panel,
    /// Une ligne de la palette de commandes : à la souris.
    Palette,
}

impl Control {
    /// Le contrôle qui montre l'état de `action` (palette) ; `None` : une action sans
    /// contrôle (navigation, notes…).
    pub(super) fn of_action(action: Action) -> Option<Control> {
        Some(match action {
            Action::FilterKind(_) | Action::FilterCycle => Control::FileKinds,
            Action::FilterBlurry | Action::FilterWellExposed | Action::FilterDeveloped => {
                Control::Filter(action)
            }
            Action::SortNext | Action::SortReverse | Action::SortBy(_) => Control::Sort,
            Action::ToggleSource | Action::GridRenderNext | Action::Render(_) => Control::Render,
            Action::ShownVersionNext | Action::ShownVersion(_) => Control::Version,
            Action::StackMode | Action::GroupingWindow | Action::StacksAll => Control::Stacks,
            Action::ReviewDevelopments => Control::ReviewDevelopments,
            Action::FileActionsAllow => Control::FileActions,
            _ => return None,
        })
    }

    /// Les contrôles qui ont leur propre ligne dans la palette (pas d'action à eux) :
    /// identifiant, pour [`crate::palette::Item::Control`].
    pub(super) fn id(self) -> Option<&'static str> {
        match self {
            Control::GridSize => Some("grid.size"),
            _ => None,
        }
    }

    /// Le contrôle de l'identifiant `id` ([`Control::id`]).
    pub(super) fn from_id(id: &str) -> Option<Control> {
        [Control::GridSize].into_iter().find(|c| c.id() == Some(id))
    }
}

impl TriApp {
    /// Dessine `control` dans `ui` et applique aussitôt ce qui y change (comme le clavier :
    /// les mêmes actions). Dans la palette, hors du pointage au clavier du panneau.
    pub(super) fn control(&mut self, ui: &mut Ui, control: Control, host: Host) {
        let detached = std::mem::replace(&mut self.side_detached, host == Host::Palette);
        match control {
            Control::FileKinds => self.file_kinds_control(ui),
            Control::Filter(action) => self.filter_control(ui, action),
            Control::Sort => self.sort_control(ui),
            Control::Render => self.render_control(ui),
            Control::Version => self.version_control(ui),
            Control::Stacks => {
                let mut stacking = self.stacking;
                // Empreintes en calcul : grisée, la bulle dit où on en est (22/11/2026).
                let unusable = self.action_unusable(Action::StackMode);
                let tip = match &unusable {
                    Some(why) => why.clone(),
                    None => format!(
                        "{}\n{}",
                        t!("panel-grid-stacks-tip"),
                        self.action_tip(Action::StackMode)
                    ),
                };
                let changed = ui
                    .add_enabled_ui(unusable.is_none(), |ui| {
                        self.side_checkbox(ui, &mut stacking, t!("panel-grid-stacks-on"))
                    })
                    .inner
                    .on_hover_text(&tip)
                    .on_disabled_hover_text(&tip)
                    .changed();
                if changed {
                    let ctx = ui.ctx().clone();
                    self.perform(&ctx, Action::StackMode);
                }
                // En grille, piles actives : leurs réglages dessous (la similarité…).
                if self.mode == Mode::Grid && self.stacking {
                    self.stacks_settings(ui);
                }
            }
            Control::ReviewDevelopments => {
                // Source « JPEG boîtier » : pas de développement à voir, grisée (retour du
                // 05/11/2026 : le JPEG à un seul endroit, la source).
                let jpeg = self.jpeg_source();
                ui.add_enabled_ui(!jpeg, |ui| {
                    let mut review = self.review_developments;
                    if self
                        .side_checkbox(ui, &mut review, t!("panel-view-review"))
                        .on_hover_text(self.review_tip())
                        .changed()
                    {
                        self.set_review_developments(review);
                    }
                });
            }
            Control::GridSize => {
                let (item, key) = self.side_begin(false);
                if let Some(SideKey::Left | SideKey::Right) = key {
                    let g = self.gui.grid;
                    self.grid_cell = grid::step_cell(
                        self.grid_cell,
                        key == Some(SideKey::Right),
                        g.cell_min,
                        g.cell_max,
                    );
                    self.reveal = Some(Reveal::Minimal);
                }
                let width = panel_slider_width(ui);
                let slider = self.grid_size_slider(ui, width);
                self.side_end(ui, item, slider.rect, slider.drag_started());
            }
            Control::FileActions => {
                let mut allowed = self.settings.files.allow_actions;
                if self
                    .side_checkbox(ui, &mut allowed, t!("panel-grid-files-allow"))
                    .on_hover_text(t!("panel-grid-files-tip"))
                    .changed()
                {
                    self.set_file_actions(allowed);
                }
            }
        }
        self.side_detached = detached;
    }

    /// Les contrôles qui ont leur ligne dans la palette, ici : la taille des vignettes en
    /// grille (retour du 07/11/2026 : sous « Zoom : palier supérieur », elle ne se
    /// comprenait pas).
    pub(super) fn palette_controls(&self) -> Vec<crate::palette::ControlRef> {
        let mut list = Vec::new();
        if self.mode == Mode::Grid {
            list.push(crate::palette::ControlRef {
                id: "grid.size",
                title: t!("grid-size"),
                texts: vec![crate::actions::keywords(
                    crate::palette::CONTROL_KEYWORDS[0],
                )],
            });
        }
        list
    }

    /// Les contrôles à montrer pour `action` dans la palette : le sien, s'il est utile
    /// ici (le filtre « développées » n'existe qu'avec un logiciel de développement).
    pub(super) fn palette_control(&self, action: Action) -> Option<Control> {
        let control = Control::of_action(action)?;
        match control {
            Control::Filter(a) => self
                .content_toggles()
                .iter()
                .any(|(t, _, _)| *t == a)
                .then_some(control),
            Control::ReviewDevelopments if self.developers.is_empty() => None,
            _ => Some(control),
        }
    }

    /// Cases RAW et JPEG (retour du 28/10/2026 : en tête de la section des filtres, sans
    /// titre). Le type tourne en boucle, comme au clavier : autant de crans que
    /// nécessaire.
    fn file_kinds_control(&mut self, ui: &mut Ui) {
        if self.pairs_view() {
            self.pair_kinds_control(ui);
            return;
        }
        let (raw, jpeg) = match self.filter {
            KindFilter::All => (true, true),
            KindFilter::RawOnly => (true, false),
            KindFilter::FlatOnly => (false, true),
        };
        let mut cycles = 0;
        ui.horizontal(|ui| {
            for (is_raw, on, name, tip) in [
                (true, raw, "RAW", t!("filter-bar-raw-tip")),
                (false, jpeg, "JPEG", t!("filter-bar-flat-tip")),
            ] {
                let tip = format!("{tip}\n{}", self.action_tip(Action::FilterCycle));
                let mut checked = on;
                let alone = on && raw != jpeg;
                let (item, key) = self.side_begin(false);
                let mut response = ui
                    .add_enabled(!alone, egui::Checkbox::new(&mut checked, name))
                    .on_hover_text(&tip)
                    .on_disabled_hover_text(&tip);
                if key == Some(SideKey::Activate) && !alone {
                    checked = !checked;
                    response.mark_changed();
                }
                self.side_end(ui, item, response.rect, response.changed());
                if response.changed() {
                    let (raw, jpeg) = if is_raw {
                        (checked, jpeg)
                    } else {
                        (raw, checked)
                    };
                    let kind = match (raw, jpeg) {
                        (true, false) => KindFilter::RawOnly,
                        (false, true) => KindFilter::FlatOnly,
                        _ => KindFilter::All,
                    };
                    let order = [KindFilter::All, KindFilter::RawOnly, KindFilter::FlatOnly];
                    let from = order.iter().position(|&k| k == self.filter).unwrap_or(0);
                    let to = order.iter().position(|&k| k == kind).unwrap_or(0);
                    cycles = (to + 3 - from) % 3;
                }
            }
        });
        let ctx = ui.ctx().clone();
        for _ in 0..cycles {
            self.perform(&ctx, Action::FilterCycle);
        }
    }

    /// Cases d'un dossier regroupé (#392, décidé le 09/11/2026) : RAW seuls, paires
    /// RAW+JPEG, JPEG seuls ; combinables, une au moins cochée (la dernière est grisée).
    fn pair_kinds_control(&mut self, ui: &mut Ui) {
        use tri::pairs::PairKind;
        let kinds = self.pair_kinds;
        let checked_count = [kinds.raw, kinds.pairs, kinds.jpeg]
            .iter()
            .filter(|&&on| on)
            .count();
        let mut changed = None;
        ui.horizontal(|ui| {
            for (kind, on, name, tip) in [
                (
                    PairKind::Raw,
                    kinds.raw,
                    t!("pairs-filter-raw"),
                    t!("pairs-filter-raw-tip"),
                ),
                (
                    PairKind::Pair,
                    kinds.pairs,
                    t!("pairs-filter-pairs"),
                    t!("pairs-filter-pairs-tip"),
                ),
                (
                    PairKind::Jpeg,
                    kinds.jpeg,
                    t!("pairs-filter-jpeg"),
                    t!("pairs-filter-jpeg-tip"),
                ),
            ] {
                let tip = format!("{tip}\n{}", self.action_tip(Action::FilterCycle));
                let mut checked = on;
                let alone = on && checked_count == 1;
                let (item, key) = self.side_begin(false);
                let mut response = ui
                    .add_enabled(!alone, egui::Checkbox::new(&mut checked, name))
                    .on_hover_text(&tip)
                    .on_disabled_hover_text(&tip);
                if key == Some(SideKey::Activate) && !alone {
                    checked = !checked;
                    response.mark_changed();
                }
                self.side_end(ui, item, response.rect, response.changed());
                if response.changed() {
                    changed = Some(kinds.with(kind, checked));
                }
            }
        });
        if let Some(kinds) = changed {
            self.pair_kinds = kinds;
            self.apply_filter();
        }
    }

    /// Un filtre sur le contenu : sa case, son icône (celle de la barre du haut) et son
    /// nom ; allumé, ses réglages dessous (retour du 27/10/2026 : cachés quand ils ne
    /// servent pas).
    fn filter_control(&mut self, ui: &mut Ui, action: Action) {
        let Some((_, on, enabled)) = self
            .content_toggles()
            .into_iter()
            .find(|(a, _, _)| *a == action)
        else {
            return;
        };
        let name = match action {
            Action::FilterBlurry => t!("panel-filter-sharp"),
            Action::FilterWellExposed => t!("panel-filter-exposed"),
            _ => t!("panel-filter-developed"),
        };
        let size = self.gui.grid.marks + 4.0;
        // Grisé : pourquoi (analyse en cours…), sinon l'action.
        let tip = match self.action_unusable(action).filter(|_| !enabled) {
            Some(why) => format!("{}\n{why}", self.action_tip(action)),
            None => self.action_tip(action),
        };
        let (item, key) = self.side_begin(false);
        let row = ui.horizontal(|ui| {
            if !enabled {
                ui.disable();
            }
            let mut checked = on;
            // La bulle de la case sert aussi de nom (accessibilité, tests) : la même, grisée
            // ou non ; le libellé dit pourquoi elle est grisée.
            let check = ui.checkbox(&mut checked, "").on_hover_text(&tip);
            let (rect, icon) = marks::clickable(ui, size, &tip);
            let color = if on {
                marks::accent_mark(ui.ctx())
            } else {
                ui.visuals().weak_text_color()
            };
            filter_icon(ui.painter(), rect, action, color);
            let label = ui
                .add(egui::Label::new(name).sense(Sense::click()))
                .on_hover_text(&tip)
                .on_disabled_hover_text(&tip);
            check.changed() || icon.clicked() || label.clicked()
        });
        self.side_end(ui, item, row.response.rect, row.inner);
        if on && self.filter_has_settings(action) {
            ui.indent(action.id(), |ui| {
                let width = panel_slider_width(ui);
                match action {
                    Action::FilterBlurry => {
                        let (item, key) = self.side_begin(false);
                        let slider = self.blur_slider(ui, width, key);
                        self.side_end(ui, item, slider.rect, slider.drag_started());
                        slider_ends(ui, width);
                    }
                    Action::FilterWellExposed => {
                        for side in [tri::exposure::Clip::Over, tri::exposure::Clip::Under] {
                            let (item, key) = self.side_begin(false);
                            let slider = self.clip_slider(ui, side, width, key);
                            self.side_end(ui, item, slider.rect, slider.drag_started());
                        }
                        slider_ends(ui, width);
                    }
                    _ => self.developed_checkboxes(ui),
                }
            });
        }
        if enabled && (row.inner || key == Some(SideKey::Activate)) {
            let ctx = ui.ctx().clone();
            self.perform(&ctx, action);
        }
    }

    /// Ordre : la clé (← / → la précédente / suivante, Espace la suivante, au clavier du
    /// panneau), puis le sens.
    fn sort_control(&mut self, ui: &mut Ui) {
        let size = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
        let mut key = self.order.key;
        let mut reverse = false;
        ui.horizontal(|ui| {
            let (item, pressed) = self.side_begin(false);
            // « Proximité » seulement pendant une recherche (grisée sinon, à sa place).
            let searching = self.palette_searching();
            let keys: Vec<tri::sort::SortKey> = tri::sort::SortKey::ALL
                .into_iter()
                .filter(|&k| searching || k != tri::sort::SortKey::Proximity)
                .collect();
            let at = keys.iter().position(|&k| k == key).unwrap_or(0);
            match pressed {
                Some(SideKey::Left) => key = keys[at.saturating_sub(1)],
                Some(SideKey::Right) => key = keys[(at + 1).min(keys.len() - 1)],
                Some(SideKey::Activate) => key = keys[(at + 1) % keys.len()],
                None => {}
            }
            let combo = egui::ComboBox::from_id_salt("sort")
                .selected_text(sort_name(key))
                .show_ui(ui, |ui| {
                    for k in tri::sort::SortKey::ALL {
                        let usable = searching || k != tri::sort::SortKey::Proximity;
                        ui.add_enabled_ui(usable, |ui| {
                            ui.selectable_value(&mut key, k, sort_name(k))
                                .on_disabled_hover_text(t!("sort-proximity-none"));
                        });
                    }
                })
                .response
                .on_hover_text(self.action_tip(Action::SortNext));
            self.side_end(ui, item, combo.rect, combo.clicked());
            let (item, pressed) = self.side_begin(false);
            let (rect, response) =
                marks::clickable(ui, size, &self.action_tip(Action::SortReverse));
            self.side_end(ui, item, rect, response.clicked());
            let color = ui.style().interact(&response).fg_stroke.color;
            marks::sort_arrow(
                ui.painter(),
                rect.shrink(size * 0.1),
                self.order.descending,
                color,
            );
            reverse = response.clicked() || pressed == Some(SideKey::Activate);
        });
        if key != self.order.key {
            self.set_order(tri::sort::Order { key, ..self.order });
        }
        if reverse {
            let ctx = ui.ctx().clone();
            self.perform(&ctx, Action::SortReverse);
        }
    }

    /// Rendu affiché (#114, un seul pour la grille et le plein écran depuis le
    /// 06/11/2026) : JPEG boîtier, la couverture, chaque logiciel installé, le rendu RAW ;
    /// sous le filtre « Développées », ses logiciels seulement ([`TriApp::render_choices`]).
    fn render_control(&mut self, ui: &mut Ui) {
        // Ce qui est montré, parmi ce que le filtre « Développées » permet (retour du
        // 12/12/2026 : la liste gardait un logiciel que le filtre écartait).
        let shown = self.shown_render();
        let mut render = shown;
        let choices = self.render_choices();
        let weak = ui.visuals().weak_text_color();
        let tip = self.render_tip();
        self.side_combo(
            ui,
            "grid_render",
            &mut render,
            &choices,
            |c| c.label(weak),
            Some(tip),
        );
        if render != shown {
            self.set_grid_render(render);
            // Plein écran : l'image dans le nouveau rendu.
            if self.mode != Mode::Grid {
                self.request_zoom();
            }
        }
    }

    /// Liste « Version montrée » (#647), sous le rendu affiché, sans sous-titre à elle
    /// (ses choix se suffisent) : l'image entière, la version par défaut, la dernière.
    fn version_control(&mut self, ui: &mut Ui) {
        use tri::versions::Shown;
        // Le choix commun (grille, arrivée sur une photo) : des boutons, un seul allumé
        // (retour du 04/12/2026 : dans la liste de la photo, il faisait deux sélections
        // dans une même liste), partout le même contrôle (sans fond à lui : essayé le
        // 04/12/2026, il gênait).
        let tip = format!(
            "{}\n{}",
            self.keymap.with_keys(&t!("panel-version-shown-tip")),
            self.action_tip(Action::ShownVersionNext)
        );
        self.subheading(ui, t!("panel-version-shown"))
            .on_hover_text(&tip);
        // Plein écran : la photo et ses versions (lues en fond).
        let photo = (self.mode == Mode::View)
            .then(|| self.files.get(self.selected).map(|f| f.path.clone()))
            .flatten();
        if let Some(path) = &photo {
            self.grid_versions(path);
        }
        let versions = photo
            .as_ref()
            .and_then(|p| self.versions.get(p))
            .filter(|v| !v.list.is_empty())
            .cloned();
        // Le bouton allumé dit ce qui est à l'écran (retour du 04/12/2026) : celui du
        // choix commun tant qu'on montre ce qu'il prévoit, sinon ce qu'est la version
        // choisie pour cette photo, « Autre » si ce n'est ni l'image entière, ni la version
        // par défaut, ni la dernière.
        let lit = self.version_lit(photo.as_deref(), versions.as_ref());
        // « Autre » n'a de sens que s'il y a une version qui n'est ni la version par
        // défaut, ni la dernière (retour du 04/12/2026 : grisé sinon).
        let others = versions.as_ref().is_some_and(|v| {
            let (default, latest) = (
                v.pick(tri::versions::Shown::Default),
                v.pick(tri::versions::Shown::Latest),
            );
            (0..v.list.len()).any(|i| Some(i) != default && Some(i) != latest)
        });
        let mut chosen = None;
        let mut other = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // Tous de la même largeur, celle du plus long libellé (retour du
            // 04/12/2026).
            let font = egui::TextStyle::Button.resolve(ui.style());
            let width = [
                "version-shown-original-short",
                "version-shown-default-short",
                "version-shown-latest-short",
                "version-shown-other",
            ]
            .into_iter()
            .map(|id| {
                ui.fonts_mut(|f| f.layout_no_wrap(t!(id), font.clone(), Color32::WHITE))
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max)
                + 2.0 * ui.spacing().button_padding.x;
            let size = egui::vec2(width, 0.0);
            for c in Shown::ALL {
                let (short, long) = match c {
                    Shown::Original => ("version-shown-original-short", "version-shown-original"),
                    Shown::Default => ("version-shown-default-short", "version-shown-default"),
                    Shown::Latest => ("version-shown-latest-short", "version-shown-latest"),
                };
                // Une photo sans versions (plein écran) : seule l'image entière existe.
                let usable = c == Shown::Original || photo.is_none() || versions.is_some();
                let button = ui
                    .add_enabled(
                        usable,
                        egui::Button::selectable(lit == Some(c), t!(short)).min_size(size),
                    )
                    .on_hover_text(format!("{}\n{tip}", t!(long)))
                    .on_disabled_hover_text(t!("version-shown-none"));
                if button.clicked() {
                    chosen = Some(c);
                }
            }
            // « Autre » : allumé quand la version à l'écran n'est aucune des trois ;
            // un clic ouvre la liste de la photo. Pas en grille (retour du
            // 04/12/2026 : il n'y sert à rien) ; grisé s'il n'y a pas d'autre version.
            if self.mode != Mode::View {
                return;
            }
            let button = ui
                .add_enabled(
                    others,
                    egui::Button::selectable(lit.is_none(), t!("version-shown-other"))
                        .min_size(size),
                )
                .on_hover_text(t!("version-shown-other-tip"))
                .on_disabled_hover_text(t!("version-shown-other-tip"));
            if button.clicked() {
                other = true;
            }
        });
        if let Some(c) = chosen {
            // Le même choix recliqué sur une photo où l'on a changé de version : on y
            // revient.
            if c == self.version_choice {
                self.version_arrived = None;
                self.version_shown = None;
                self.arrive_version();
                self.request_zoom();
            }
            self.set_version_choice(c);
            // L'image du plein écran est peut-être déjà dessinée : une de plus, tout de suite.
            ui.ctx().request_repaint();
        }
        if other {
            self.open_versions_list = true;
        }
        // Plein écran, une photo qui a des versions : dessous, sa liste (la version à
        // l'écran, une seule sélection).
        if versions.is_some()
            && let Some(path) = &photo
        {
            self.photo_versions_control(ui, path);
        }
    }

    /// Bouton de « Version montrée » allumé : celui du choix commun tant qu'on montre ce
    /// qu'il prévoit pour `photo` (ou en grille), sinon ce qu'est la version à l'écran ;
    /// `None` : « Autre », ni l'image entière, ni la version par défaut, ni la dernière.
    pub(super) fn version_lit(
        &self,
        photo: Option<&Path>,
        versions: Option<&tri::versions::Versions>,
    ) -> Option<tri::versions::Shown> {
        use tri::versions::{DefaultVersion, Shown};
        // En grille : le choix commun.
        let Some(path) = photo else {
            return Some(self.version_choice);
        };
        // Une photo sans versions : l'image entière, seule possible (retour du 04/12/2026).
        let Some(v) = versions else {
            return Some(Shown::Original);
        };
        let shown = self
            .version_shown
            .as_ref()
            .filter(|(p, _)| p == path)
            .map(|(_, i)| *i);
        // Ce que montre chaque bouton : « Défaut » seulement si une version par défaut est
        // choisie (l'image entière comprise, quand c'est elle qu'on a choisie) ; sans
        // version par défaut, l'image entière est « Entière ».
        let shows = |c: Shown| match c {
            Shown::Original => shown.is_none(),
            Shown::Default => match v.default_choice() {
                DefaultVersion::Unset => false,
                DefaultVersion::Original => shown.is_none(),
                DefaultVersion::Version(i) => shown == Some(i),
            },
            Shown::Latest => shown.is_some() && shown == v.list.len().checked_sub(1),
        };
        if shows(self.version_choice) {
            return Some(self.version_choice);
        }
        // L'image entière choisie comme défaut : « Défaut » avant « Entière ».
        [Shown::Default, Shown::Latest, Shown::Original]
            .into_iter()
            .find(|&c| shows(c))
    }

    /// La liste des versions de la photo du plein écran, dans le panneau sous le choix
    /// commun (retour du 04/12/2026 : plus dans le bandeau du bas). Fermée : la version à
    /// l'écran, et son signet plein si c'est la version par défaut. Ouverte : l'original et
    /// chaque version, un signet devant chacune (plein pour la version par défaut,
    /// cliquable), puis modifier / supprimer celle à l'écran.
    fn photo_versions_control(&mut self, ui: &mut Ui, path: &Path) {
        let Some(versions) = self.versions.get(path) else {
            return;
        };
        let names: Vec<String> = versions.list.iter().map(|v| v.name.clone()).collect();
        let default = versions.default_choice();
        // Le signet plein de la ligne `i` (`None` : l'original).
        let is_default = move |i: Option<usize>| match (i, default) {
            (None, tri::versions::DefaultVersion::Original) => true,
            (Some(i), tri::versions::DefaultVersion::Version(j)) => i == j,
            _ => false,
        };
        let shown = self
            .version_shown
            .as_ref()
            .filter(|(p, _)| p == path)
            .map(|(_, i)| *i);
        let current = shown
            .and_then(|i| names.get(i).cloned())
            .unwrap_or_else(|| t!("versions-original"));
        let mark = ui.spacing().interact_size.y * 0.8;
        let (accent, weak) = (
            Color32::from(self.gui.colors.accent),
            ui.visuals().weak_text_color(),
        );
        let mark_tip = self.keymap.with_keys(&t!("versions-default-tip"));
        let tip = format!(
            "{}\n{}",
            self.keymap.with_keys(&t!("panel-version-shown-tip")),
            self.action_tip(Action::ShownVersionNext)
        );
        let mut action: Option<VersionAction> = None;
        ui.horizontal(|ui| {
            // Le nom seul (retour du 04/12/2026 : « Versions : » redisait la section).
            let list = egui::ComboBox::from_id_salt("versions")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    let original = t!("versions-original");
                    let rows = std::iter::once((None, original.as_str()))
                        .chain(names.iter().enumerate().map(|(i, n)| (Some(i), n.as_str())));
                    for (i, name) in rows {
                        ui.horizontal(|ui| {
                            let on = is_default(i);
                            let (rect, response) = marks::clickable_named(
                                ui,
                                mark,
                                &t!("versions-default"),
                                &mark_tip,
                            );
                            let color = if on { accent } else { weak };
                            marks::cover_mark(ui.painter(), rect, on, color);
                            if response.clicked() {
                                action = Some(VersionAction::Default(i));
                            }
                            let width = ui.available_width();
                            let button =
                                egui::Button::selectable(shown == i, (name, egui::Atom::grow()))
                                    .min_size(egui::vec2(width, 0.0));
                            if ui.add(button).clicked() {
                                action = Some(VersionAction::Show(i));
                            }
                        });
                    }
                    if let Some(i) = shown {
                        ui.separator();
                        if ui.selectable_label(false, t!("versions-edit")).clicked() {
                            action = Some(VersionAction::Edit(i));
                        }
                        if ui.selectable_label(false, t!("versions-delete")).clicked() {
                            action = Some(VersionAction::Delete(i));
                        }
                    }
                })
                .response
                .on_hover_text(tip);
            // « Autre » : la liste s'ouvre (même identifiant que celui de `ComboBox`).
            if std::mem::take(&mut self.open_versions_list) {
                egui::Popup::open_id(ui.ctx(), list.id.with("popup"));
            }
            // La version à l'écran est celle par défaut : son signet, plein, à côté.
            if is_default(shown) {
                let (rect, hover) = ui.allocate_exact_size(egui::vec2(mark, mark), Sense::hover());
                marks::cover_mark(ui.painter(), rect, true, accent);
                let text = t!("versions-is-default");
                hover.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &text));
                hover.on_hover_text(&text);
            }
        });
        if let Some(action) = action {
            self.version_action(path, action);
        }
    }

    /// Bulle du rendu affiché (son sous-titre et sa liste).
    pub(super) fn render_tip(&self) -> String {
        format!(
            "{}\n{}\n{}",
            t!("panel-render-tip"),
            self.action_tip(Action::ToggleSource),
            self.action_tip(Action::GridRenderNext)
        )
    }
}
