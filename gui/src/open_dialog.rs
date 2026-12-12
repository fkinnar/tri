//! Boîte « Ouvrir un dossier » (`Cmd+O`, `:o` dans la palette ; idée du 12/12/2026, sous
//! Omarchy : ouvrir un dossier tout au clavier, sans passer par le panneau des dossiers).
//! On tape le chemin : les dossiers qui commencent ainsi sont proposés pendant la frappe,
//! Tab complète, « Parcourir… » ouvre la fenêtre du système ([`PathField`]).

use std::path::PathBuf;

use eframe::egui;

use crate::path_field::PathField;

/// Ce que la boîte demande à l'application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Ouvrir ce dossier (il existe).
    Open(PathBuf),
    /// Fermée.
    Close,
}

/// La boîte ouverte.
pub struct OpenDialog {
    /// Le chemin tapé.
    pub(crate) text: String,
    field: PathField,
    /// Le chemin validé n'est pas un dossier.
    pub(crate) error: Option<String>,
}

impl OpenDialog {
    /// Ouvre la boîte, le champ prérempli de `start` (le dossier ouvert) terminé par un
    /// séparateur : ses sous-dossiers sont proposés d'emblée.
    pub fn new(start: Option<&std::path::Path>) -> Self {
        let sep = std::path::MAIN_SEPARATOR;
        let text = start
            .map(|d| {
                let d = d.to_string_lossy().into_owned();
                if d.ends_with(['/', sep]) {
                    d
                } else {
                    format!("{d}{sep}")
                }
            })
            .unwrap_or_default();
        let mut field = PathField::default();
        // Curseur en fin du dossier prérempli : on tape la suite.
        field.replaced();
        OpenDialog {
            text,
            field,
            error: None,
        }
    }

    /// Le dossier à ouvrir pour le texte validé, ou le message d'erreur.
    pub(crate) fn validate(&self) -> Result<PathBuf, String> {
        let typed = self.text.trim();
        // Sans le séparateur final (le dossier ouvert, son cache, son historique : le même
        // chemin que depuis le panneau).
        let dir: PathBuf = tri::settings::expand_home(typed).components().collect();
        if !typed.is_empty() && dir.is_dir() {
            Ok(dir)
        } else {
            Err(t!("open-folder-not-a-folder", path = typed))
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<Request> {
        let mut go = false;
        let mut cancel = false;
        let id = egui::Id::unique("open_dialog_path");
        let modal = crate::app::modal_at("open_dialog", crate::app::CENTRED)
            .title(t!("open-folder-title"))
            .show(ctx, |ui| {
                let field = self.field.show(ui, id, &mut self.text, 420.0);
                if field.changed() {
                    self.error = None;
                }
                go = (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || self.field.take_browsed();
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    go |= ui.button(t!("open-folder-ok")).clicked();
                    cancel = ui.button(t!("cancel")).clicked();
                });
            });
        // Le clavier au champ dès l'ouverture (et après une erreur).
        if !go && !ctx.memory(|m| m.has_focus(id)) && ctx.memory(|m| m.focused().is_none()) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if go {
            match self.validate() {
                Ok(dir) => return Some(Request::Open(dir)),
                Err(error) => {
                    self.error = Some(error);
                    ctx.memory_mut(|m| m.request_focus(id));
                }
            }
        }
        (cancel || modal.should_close()).then_some(Request::Close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_starts_in_the_open_folder_and_only_a_folder_is_opened() {
        crate::i18n::ensure();
        let dir = tempfile::tempdir().unwrap();
        let sep = std::path::MAIN_SEPARATOR;
        let mut dialog = OpenDialog::new(Some(dir.path()));
        assert_eq!(dialog.text, format!("{}{sep}", dir.path().display()));
        assert_eq!(dialog.validate(), Ok(dir.path().to_path_buf()));
        dialog.text = dir.path().join("absent").to_string_lossy().into_owned();
        assert!(dialog.validate().is_err());
        std::fs::write(dir.path().join("photo.jpg"), b"").unwrap();
        dialog.text = dir.path().join("photo.jpg").to_string_lossy().into_owned();
        assert!(
            dialog.validate().is_err(),
            "un fichier n'est pas un dossier"
        );
        assert_eq!(OpenDialog::new(None).text, "");
    }
}
