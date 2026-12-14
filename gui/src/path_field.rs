//! Champ de saisie d'un chemin de dossier existant, avec complétion par Tab comme dans un
//! terminal (demandé le 18/10/2026 : partout où l'on tape un chemin existant). La
//! recherche des dossiers est dans le moteur ([`tri::files::complete_dir`]). Un bouton
//! « Parcourir… » ouvre aussi la fenêtre de choix de dossier du système (`native_dialog`,
//! 04/11/2026, demandé par l'utilisateur pour tous les champs de chemin).
//!
//! Un seul contrôle pour tous les champs de chemin (12/12/2026, retour de l'utilisateur) :
//! sous le champ qui a le clavier, une liste — les destinations récentes que l'appelant
//! fournit, tant qu'on n'a rien tapé, sinon les dossiers qui commencent comme le texte,
//! proposés pendant la frappe. Les flèches haut / bas y choisissent (le texte suit),
//! un clic aussi.

use eframe::egui::{self, Key, Modifiers, Response, Ui};

/// État d'un champ (à garder d'une image à l'autre).
#[derive(Default)]
pub struct PathField {
    /// Dossiers proposés par le dernier Tab (plusieurs possibles), à la place des
    /// propositions pendant la frappe.
    candidates: Vec<String>,
    /// Curseur à replacer en fin de saisie (après une complétion, ou un texte remplacé
    /// par l'appelant).
    cursor_to_end: bool,
    /// Dossier choisi par « Parcourir… » depuis le dernier [`PathField::take_browsed`].
    browsed: bool,
    /// Sous-dossiers du dernier dossier lu pour les propositions (son chemin tapé, ses
    /// sous-dossiers) : un seul accès disque par dossier, pas un par touche (NAS).
    listing: Option<(String, Vec<String>)>,
    /// Chemins récents fournis par l'appelant (destinations de « Copier / déplacer
    /// vers… »), montrés tant que rien n'est tapé.
    recents: Vec<String>,
    /// Quelque chose a été tapé (ou complété) : la liste propose des dossiers, plus les
    /// récents.
    typed: bool,
    /// Ligne de la liste choisie aux flèches, et la liste figée pendant ce choix (le texte
    /// suit la ligne : les propositions de ce nouveau texte ne la remplacent pas).
    pick: Option<(usize, Vec<String>)>,
    /// Texte d'avant le choix aux flèches, rendu en remontant au-dessus de la liste.
    before_pick: String,
    /// Rectangle de la liste à l'image précédente : la souris dessus, elle reste montrée
    /// (le clic qui la vise ôte d'abord le clavier au champ).
    list_rect: Option<egui::Rect>,
    /// Fenêtre de choix de dossier du système (« Parcourir… »).
    picker: crate::native_dialog::Picker,
}

impl PathField {
    /// Champ dont la liste montre d'abord les chemins `recents` (affichés tels quels).
    pub fn with_recents(recents: Vec<String>) -> Self {
        PathField {
            recents,
            ..PathField::default()
        }
    }

    /// Dossiers qui commencent comme `text` (casse ignorée) : les sous-dossiers du dossier
    /// tapé, lus une fois par dossier.
    pub fn suggest(&mut self, text: &str) -> Vec<String> {
        let sep = std::path::MAIN_SEPARATOR;
        let parent = match text.rfind(['/', sep]) {
            Some(i) => &text[..=i],
            None => return Vec::new(),
        };
        if text[parent.len()..].starts_with('.') {
            // Dossiers cachés : sur Tab seulement.
            return Vec::new();
        }
        if self.listing.as_ref().is_none_or(|(p, _)| p != parent) {
            self.listing = Some((parent.to_string(), tri::files::complete_dir(parent)));
        }
        let wanted = text.to_lowercase();
        self.listing
            .as_ref()
            .map(|(_, all)| {
                all.iter()
                    .filter(|d| d.to_lowercase().starts_with(&wanted))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Le texte a été remplacé par l'appelant (destination récente…) : curseur en fin,
    /// propositions effacées.
    pub fn replaced(&mut self) {
        self.candidates.clear();
        self.pick = None;
        self.cursor_to_end = true;
    }

    /// Tab : un seul dossier possible, il est pris ; sinon le début commun, et la liste.
    pub fn complete(&mut self, text: &mut String) {
        let found = tri::files::complete_dir(text);
        self.pick = None;
        self.typed = true;
        match found.as_slice() {
            [] => {}
            [one] => {
                *text = one.clone();
                self.candidates.clear();
            }
            _ => {
                let common = tri::files::common_prefix(&found);
                if common.len() > text.len() {
                    *text = common;
                }
                self.candidates = found;
            }
        }
        self.cursor_to_end = true;
    }

    /// Vrai une fois si « Parcourir… » vient de remplir le champ : à valider comme une
    /// saisie terminée (le champ, lui, n'a pas perdu le focus).
    pub fn take_browsed(&mut self) -> bool {
        std::mem::take(&mut self.browsed)
    }

    /// La liste pour `text`, et vrai si ce sont les récents : figée pendant un choix aux
    /// flèches, sinon les récents tant que rien n'est tapé, sinon le dernier Tab, sinon
    /// les dossiers qui commencent comme `text`.
    pub(crate) fn list(&mut self, text: &str) -> (Vec<String>, bool) {
        if let Some((_, list)) = &self.pick {
            return (list.clone(), !self.typed && !self.recents.is_empty());
        }
        if !self.typed && !self.recents.is_empty() {
            return (self.recents.clone(), true);
        }
        if !self.candidates.is_empty() {
            return (self.candidates.clone(), false);
        }
        (self.suggest(text), false)
    }

    /// Flèche vers le bas (`down`) ou le haut dans la liste `list` : la ligne choisie
    /// remplace `text` ; au-dessus de la première, le texte d'avant revient.
    pub(crate) fn step(&mut self, text: &mut String, list: Vec<String>, down: bool) {
        let at = self.pick.as_ref().map(|(i, _)| *i);
        let next = match (at, down) {
            (None, true) if !list.is_empty() => Some(0),
            (None, _) => return,
            (Some(i), true) => Some((i + 1).min(list.len() - 1)),
            (Some(0), false) => None,
            (Some(i), false) => Some(i - 1),
        };
        if at.is_none() {
            self.before_pick = text.clone();
        }
        *text = match next {
            Some(i) => list[i].clone(),
            None => std::mem::take(&mut self.before_pick),
        };
        self.pick = next.map(|i| (i, list));
        self.cursor_to_end = true;
    }

    /// Le champ `id`, de largeur `width`, son bouton « Parcourir… », puis, s'il a le
    /// clavier, la liste (récents ou dossiers proposés, `[gui.dialogs] completions` au
    /// plus). Une ligne choisie (flèches, clic) remplace le texte ; la réponse du champ est
    /// alors marquée modifiée.
    pub fn show(&mut self, ui: &mut Ui, id: egui::Id, text: &mut String, width: f32) -> Response {
        let ctx = ui.ctx().clone();
        let focused = ctx.memory(|m| m.has_focus(id));
        let hovered = self
            .list_rect
            .is_some_and(|r| ctx.pointer_hover_pos().is_some_and(|p| r.contains(p)));
        let max = crate::app::dialog_settings(&ctx).completions;
        let mut stepped = false;
        if focused {
            // Tab pour compléter, pas pour passer à l'élément suivant.
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                self.complete(text);
            }
            let (up, down) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                )
            });
            if up || down {
                let (mut list, _) = self.list(text);
                list.truncate(max);
                let before = text.clone();
                self.step(text, list, down);
                stepped = *text != before;
            }
        }
        let (mut field, browse) = ui
            .horizontal(|ui| {
                let field = ui.add(
                    egui::TextEdit::singleline(text)
                        .id(id)
                        .lock_focus(true)
                        .desired_width(width),
                );
                (field, ui.button(t!("path-browse")))
            })
            .inner;
        if field.changed() {
            // Tapé : la liste repart du texte.
            self.typed = true;
            self.candidates.clear();
            self.pick = None;
        }
        if stepped {
            field.mark_changed();
        }
        if browse.clicked() {
            self.picker
                .open(&ctx, crate::native_dialog::Kind::Folder, start_dir(text));
        }
        // Le choix arrive à cette image, ou à une suivante (fenêtre attendue sur un fil à
        // part sous Linux : voir `native_dialog`).
        if let Some(dir) = self.picker.take() {
            *text = dir.to_string_lossy().into_owned();
            self.replaced();
            self.browsed = true;
            field.mark_changed();
        }
        if std::mem::take(&mut self.cursor_to_end) {
            let mut state = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
            let end = egui::text::CCursor::new(text.chars().count());
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(end)));
            state.store(&ctx, id);
        }
        self.list_rect = None;
        if !(focused || hovered) {
            return field;
        }
        let (list, recents) = self.list(text);
        if list.is_empty() {
            return field;
        }
        let picked_at = self.pick.as_ref().map(|(i, _)| *i);
        let mut clicked = None;
        let shown = ui.vertical(|ui| {
            if recents {
                ui.weak(t!("path-recent"));
            }
            for (i, path) in list.iter().take(max).enumerate() {
                // Un dossier proposé : le nom seul (le début est dans le champ), le chemin
                // entier au survol ; un récent : tel quel.
                let name = if recents {
                    path.clone()
                } else {
                    std::path::Path::new(path)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone())
                };
                if ui
                    .selectable_label(picked_at == Some(i), name)
                    .on_hover_text(path.as_str())
                    .clicked()
                {
                    clicked = Some(path.clone());
                }
            }
        });
        self.list_rect = Some(shown.response.rect);
        if let Some(path) = clicked {
            *text = path;
            self.replaced();
            self.typed = true;
            field.mark_changed();
            ctx.memory_mut(|m| m.request_focus(id));
        }
        field
    }
}

/// Dossier où « Parcourir… » s'ouvre : le chemin tapé, ou son plus proche parent qui
/// existe, sinon le dossier personnel, sinon la racine.
pub fn start_dir(text: &str) -> std::path::PathBuf {
    let typed = (!text.trim().is_empty()).then(|| tri::settings::expand_home(text.trim()));
    typed
        .iter()
        .flat_map(|p| p.ancestors())
        .find(|p| !p.as_os_str().is_empty() && p.is_dir())
        .map(std::path::Path::to_path_buf)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .filter(|h| h.is_dir())
        })
        .unwrap_or_else(|| std::path::PathBuf::from(std::path::MAIN_SEPARATOR_STR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browse_opens_at_the_nearest_existing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let inside = dir.path().join("Photos");
        std::fs::create_dir(&inside).unwrap();
        let typed = inside.join("pas-encore").join("là");
        assert_eq!(start_dir(&typed.to_string_lossy()), inside);
        assert_eq!(start_dir(&inside.to_string_lossy()), inside);
        assert!(start_dir("").is_dir(), "dossier personnel ou racine");
    }

    #[test]
    fn tab_takes_a_single_folder_or_the_common_start() {
        let dir = tempfile::tempdir().unwrap();
        for d in ["Photos-2025", "Photos-2026", "Autre"] {
            std::fs::create_dir(dir.path().join(d)).unwrap();
        }
        let sep = std::path::MAIN_SEPARATOR;
        let base = format!("{}{sep}", dir.path().display());
        let mut field = PathField::default();
        let mut text = format!("{base}Au");
        field.complete(&mut text);
        assert_eq!(text, format!("{base}Autre{sep}"));
        let mut text = format!("{base}Ph");
        field.complete(&mut text);
        assert_eq!(text, format!("{base}Photos-202"), "début commun");
        assert_eq!(field.candidates.len(), 2, "et la liste");
    }

    #[test]
    fn a_live_field_suggests_folders_as_you_type_reading_each_folder_once() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["Photos-2025", "Photos-2026", "Autre", ".cache"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        std::fs::write(dir.path().join("photo.jpg"), b"").unwrap();
        let sep = std::path::MAIN_SEPARATOR;
        let base = format!("{}{sep}", dir.path().display());
        let mut field = PathField::default();
        assert_eq!(
            field.suggest(&base),
            [
                format!("{base}Autre{sep}"),
                format!("{base}Photos-2025{sep}"),
                format!("{base}Photos-2026{sep}")
            ],
            "les dossiers seulement, sans les cachés"
        );
        // Le dossier lu sert aux touches suivantes : un dossier créé entre-temps n'y est
        // pas (pas de nouvel accès disque).
        std::fs::create_dir(dir.path().join("Photos-2027")).unwrap();
        assert_eq!(
            field.suggest(&format!("{base}photos-2026")),
            [format!("{base}Photos-2026{sep}")],
            "casse ignorée"
        );
        assert_eq!(field.suggest(&format!("{base}ph")).len(), 2);
        assert!(field.suggest("sans-separateur").is_empty());
    }
    #[test]
    fn arrows_choose_in_the_list_and_the_text_follows() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["Autre", "Photos"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        let sep = std::path::MAIN_SEPARATOR;
        let base = format!("{}{sep}", dir.path().display());
        let mut field = PathField::default();
        let mut text = base.clone();
        let (list, recents) = field.list(&text);
        assert!(!recents);
        field.step(&mut text, list, true);
        assert_eq!(text, format!("{base}Autre{sep}"));
        // La liste reste celle du choix, pas les sous-dossiers de « Autre ».
        let (list, _) = field.list(&text);
        assert_eq!(list.len(), 2);
        field.step(&mut text, list.clone(), true);
        assert_eq!(text, format!("{base}Photos{sep}"));
        field.step(&mut text, list.clone(), true);
        assert_eq!(text, format!("{base}Photos{sep}"), "s'arrête en bas");
        field.step(&mut text, list.clone(), false);
        field.step(&mut text, list.clone(), false);
        assert_eq!(text, base, "au-dessus de la liste : le texte d'avant");
        // Rien encore tapé : les récents d'abord.
        let mut field = PathField::with_recents(vec!["~/Récent".into()]);
        let mut text = String::new();
        let (list, recents) = field.list(&text);
        assert!(recents);
        field.step(&mut text, list, true);
        assert_eq!(text, "~/Récent");
    }
}
