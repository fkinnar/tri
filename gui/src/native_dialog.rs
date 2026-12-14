//! Fenêtre de choix de fichier ou de dossier du système (`rfd`), sans figer l'interface.
//!
//! Sous Linux, la fenêtre vient du portail XDG : un autre processus, qu'on attend. Attendue
//! sur le fil de l'interface, celle-ci ne répond plus au compositeur, qui propose de
//! fermer le programme « qui ne répond pas » (Hyprland, 14/12/2026, retour de
//! l'utilisateur). Elle est donc attendue sur un fil à part, et le choix repris à une image
//! suivante ([`Picker::take`]). Sur macOS et Windows, la fenêtre du système est modale et
//! fait tourner elle-même la boucle d'événements : elle reste ouverte sur le fil de
//! l'interface, comme avant.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

/// Vrai là où la fenêtre du système s'attend sur un fil à part (Linux, BSD).
const OFF_THREAD: bool = cfg!(all(unix, not(target_os = "macos")));

/// Ce qu'on choisit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Un dossier.
    Folder,
    /// Un fichier.
    File,
}

/// Une fenêtre de choix du système, ouverte ou non (à garder d'une image à l'autre).
#[derive(Default)]
pub struct Picker {
    /// Le choix attendu, tant que la fenêtre est ouverte.
    waiting: Option<Receiver<Option<PathBuf>>>,
}

impl Picker {
    /// Ouvre la fenêtre du système dans le dossier `start`. Sans effet si elle est déjà
    /// ouverte (un second clic sur « Parcourir… »).
    pub fn open(&mut self, ctx: &egui::Context, kind: Kind, start: PathBuf) {
        self.open_with(ctx, OFF_THREAD, move || {
            let dialog = rfd::FileDialog::new().set_directory(start);
            match kind {
                Kind::Folder => dialog.pick_folder(),
                Kind::File => dialog.pick_file(),
            }
        });
    }

    /// Comme [`Picker::open`], avec le choix fait par `choose`, sur un fil à part si
    /// `off_thread` (l'interface est alors redessinée quand il arrive).
    fn open_with(
        &mut self,
        ctx: &egui::Context,
        off_thread: bool,
        choose: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    ) {
        if self.waiting.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.waiting = Some(rx);
        if off_thread {
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                // Récepteur lâché (boîte fermée entre-temps) : le choix n'intéresse plus.
                let _ = tx.send(choose());
                ctx.request_repaint();
            });
        } else {
            let _ = tx.send(choose());
        }
    }

    /// Le chemin choisi, une fois, dès qu'il est connu ; rien tant que la fenêtre est
    /// ouverte, ni si elle a été annulée.
    pub fn take(&mut self) -> Option<PathBuf> {
        match self.waiting.as_ref()?.try_recv() {
            Ok(choice) => {
                self.waiting = None;
                choice
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.waiting = None;
                None
            }
        }
    }

    /// Vrai tant que la fenêtre du système est ouverte.
    #[cfg(test)]
    fn is_open(&self) -> bool {
        self.waiting.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Attend le choix d'un fil à part (au plus quelques secondes).
    fn wait(picker: &mut Picker) -> Option<PathBuf> {
        let start = Instant::now();
        while picker.is_open() && start.elapsed() < Duration::from_secs(5) {
            if let Some(path) = picker.take() {
                return Some(path);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        None
    }

    #[test]
    fn a_choice_on_the_interface_thread_is_there_at_once() {
        let ctx = egui::Context::default();
        let mut picker = Picker::default();
        picker.open_with(&ctx, false, || Some(PathBuf::from("/photos")));
        assert_eq!(picker.take(), Some(PathBuf::from("/photos")));
        assert!(!picker.is_open());
        assert_eq!(picker.take(), None, "une seule fois");
    }

    #[test]
    fn a_choice_awaited_elsewhere_never_blocks_the_interface() {
        let ctx = egui::Context::default();
        let mut picker = Picker::default();
        let (release, held) = channel::<()>();
        picker.open_with(&ctx, true, move || {
            let _ = held.recv();
            Some(PathBuf::from("/photos"))
        });
        // La fenêtre est ouverte : `open_with` est déjà revenu, rien à prendre.
        assert!(picker.is_open());
        assert_eq!(picker.take(), None);
        // Un second clic n'ouvre pas une seconde fenêtre.
        picker.open_with(&ctx, true, || Some(PathBuf::from("/autre")));
        release.send(()).unwrap();
        assert_eq!(wait(&mut picker), Some(PathBuf::from("/photos")));
        assert!(!picker.is_open());
    }

    #[test]
    fn a_cancelled_window_gives_nothing_and_can_be_opened_again() {
        let ctx = egui::Context::default();
        let mut picker = Picker::default();
        picker.open_with(&ctx, true, || None);
        assert_eq!(wait(&mut picker), None);
        assert!(!picker.is_open(), "refermée");
        picker.open_with(&ctx, false, || Some(PathBuf::from("/photos")));
        assert_eq!(picker.take(), Some(PathBuf::from("/photos")));
    }
}
