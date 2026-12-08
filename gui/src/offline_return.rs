//! Boîte « Notes posées hors ligne » (#640, étape 3) : au retour du disque d'un dossier
//! disponible hors ligne, les photos notées pendant son absence ([`tri::journal`]),
//! fusionnées avec ce qui est sur le disque. Tout appliquer, choisir (une case par photo ;
//! un champ changé des deux côtés : la valeur à garder), abandonner, ou plus tard. La
//! boîte ne fait que demander : l'écriture est celle du moteur ([`tri::journal::write`]).

use std::path::PathBuf;

use eframe::egui::{self, vec2};
use tri::journal::Return;
use tri::reconcile::Field;
use tri::xmp::Notes;

/// Ce que la boîte demande à l'application.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Écrire ces notes ; les photos de `dropped` sortent du journal sans rien écrire.
    Apply {
        /// Photos et notes à écrire.
        write: Vec<(PathBuf, Notes)>,
        /// Photos décochées : abandonnées.
        dropped: Vec<PathBuf>,
    },
    /// Tout abandonner : ces photos sortent du journal.
    Drop(Vec<PathBuf>),
    /// Plus tard : le journal reste, la boîte reviendra.
    Later,
}

/// Une photo de la boîte.
struct Item {
    ret: Return,
    /// Gardée (case cochée).
    take: bool,
    /// Champs en conflit : garder la valeur posée hors ligne (sinon, celle du disque).
    offline_wins: bool,
}

impl Item {
    /// Ce qui sera écrit.
    fn result(&self) -> Notes {
        let mut notes = self.ret.merged.clone();
        if self.offline_wins {
            for &field in &self.ret.conflicts {
                field.copy(&self.ret.pending.after, &mut notes);
            }
        }
        notes
    }
}

/// La boîte ouverte.
pub struct OfflineReturn {
    /// Dossier revenu.
    pub(crate) folder: PathBuf,
    items: Vec<Item>,
    /// « Abandonner » cliqué une fois : la confirmation est demandée.
    dropping: bool,
}

/// Les notes, en court : étoiles, drapeau, couleurs (ce qui est posé).
fn summary(notes: &Notes) -> String {
    let mut parts = vec![crate::app::field_text(Field::Stars, notes)];
    if notes.flag != tri::xmp::Flag::None {
        parts.push(crate::app::field_text(Field::Flag, notes));
    }
    if !notes.colors.is_empty() {
        parts.push(crate::app::field_text(Field::Colors, notes));
    }
    parts.join(" · ")
}

impl OfflineReturn {
    /// Ouvre la boîte sur `folder`, revenu, et ses photos notées hors ligne.
    pub fn new(folder: PathBuf, returns: Vec<Return>) -> Self {
        let items = returns
            .into_iter()
            .map(|ret| Item {
                take: ret.error.is_none(),
                // Un conflit : par défaut, rien d'écrasé (la valeur du disque).
                offline_wins: false,
                ret,
            })
            .collect();
        OfflineReturn {
            folder,
            items,
            dropping: false,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<Request> {
        let name = crate::app::folder_name(&self.folder);
        let mut request = None;
        let modal = crate::app::modal_at("offline_return", crate::app::CENTRED)
            .title(t!("offline-return-title"))
            .show(ctx, |ui| {
                ui.label(t!(
                    "offline-return-text",
                    n = self.items.len(),
                    name = name.as_str()
                ));
                let conflicts = self
                    .items
                    .iter()
                    .filter(|i| !i.ret.conflicts.is_empty())
                    .count();
                if conflicts > 0 {
                    ui.weak(t!("offline-return-conflicts", n = conflicts));
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        egui::Grid::new("offline_return_items")
                            .num_columns(4)
                            .striped(true)
                            .spacing(vec2(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.label("");
                                ui.weak(t!("offline-return-col-offline"));
                                ui.weak(t!("offline-return-col-disk"));
                                ui.weak(t!("offline-return-col-result"));
                                ui.end_row();
                                for item in &mut self.items {
                                    let file = item
                                        .ret
                                        .pending
                                        .path
                                        .file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    ui.add_enabled(
                                        item.ret.error.is_none(),
                                        egui::Checkbox::new(&mut item.take, file),
                                    );
                                    let conflict = !item.ret.conflicts.is_empty();
                                    let offline = summary(&item.ret.pending.after);
                                    match (&item.ret.disk, &item.ret.error) {
                                        (_, Some(error)) => {
                                            ui.label(offline);
                                            ui.colored_label(
                                                ui.visuals().error_fg_color,
                                                error.as_str(),
                                            );
                                            ui.label("");
                                        }
                                        (Some(disk), None) if conflict => {
                                            // Changée des deux côtés : la valeur à garder se
                                            // choisit d'un clic.
                                            if ui
                                                .selectable_label(item.offline_wins, offline)
                                                .clicked()
                                            {
                                                item.offline_wins = true;
                                            }
                                            if ui
                                                .selectable_label(!item.offline_wins, summary(disk))
                                                .clicked()
                                            {
                                                item.offline_wins = false;
                                            }
                                            ui.strong(summary(&item.result()));
                                        }
                                        (Some(disk), None) => {
                                            ui.label(offline);
                                            ui.weak(summary(disk));
                                            ui.label(summary(&item.result()));
                                        }
                                        (None, None) => {
                                            ui.label(offline);
                                            ui.label("");
                                            ui.label("");
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let drop = if self.dropping {
                        t!("offline-return-drop-confirm")
                    } else {
                        t!("offline-return-drop")
                    };
                    if ui.button(drop).clicked() {
                        if self.dropping {
                            request = Some(Request::Drop(
                                self.items
                                    .iter()
                                    .map(|i| i.ret.pending.path.clone())
                                    .collect(),
                            ));
                        } else {
                            self.dropping = true;
                        }
                    }
                    if ui.button(t!("offline-return-later")).clicked() {
                        request = Some(Request::Later);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let any = self.items.iter().any(|i| i.take);
                        if ui
                            .add_enabled(any, egui::Button::new(t!("offline-return-apply")))
                            .clicked()
                        {
                            request = Some(self.apply());
                        }
                    });
                });
            });
        if request.is_none() && modal.should_close() {
            return Some(Request::Later);
        }
        request
    }

    /// Les photos cochées à écrire, les décochées (lisibles) abandonnées ; une photo
    /// illisible reste dans le journal.
    fn apply(&self) -> Request {
        let mut write = Vec::new();
        let mut dropped = Vec::new();
        for item in &self.items {
            if item.ret.error.is_some() {
                continue;
            }
            if item.take {
                write.push((item.ret.pending.path.clone(), item.result()));
            } else {
                dropped.push(item.ret.pending.path.clone());
            }
        }
        Request::Apply { write, dropped }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tri::journal::Pending;

    fn ret(stars_offline: u8, disk: u8, conflict: bool) -> Return {
        let notes = |s| Notes {
            stars: s,
            ..Default::default()
        };
        Return {
            pending: Pending {
                path: PathBuf::from(format!("/nas/{stars_offline}.jpg")),
                before: Notes::default(),
                after: notes(stars_offline),
                at: 1,
            },
            disk: Some(notes(disk)),
            merged: notes(if conflict { disk } else { stars_offline }),
            conflicts: if conflict {
                vec![Field::Stars]
            } else {
                Vec::new()
            },
            error: None,
        }
    }

    #[test]
    fn a_conflict_keeps_the_disk_unless_chosen_and_unticked_photos_are_dropped() {
        let mut dialog = OfflineReturn::new("/nas".into(), vec![ret(3, 0, false), ret(4, 5, true)]);
        let Request::Apply { write, dropped } = dialog.apply() else {
            panic!()
        };
        assert_eq!(write[0].1.stars, 3);
        assert_eq!(write[1].1.stars, 5, "rien d'écrasé par défaut");
        assert!(dropped.is_empty());
        dialog.items[1].offline_wins = true;
        dialog.items[0].take = false;
        let Request::Apply { write, dropped } = dialog.apply() else {
            panic!()
        };
        assert_eq!(write, [(PathBuf::from("/nas/4.jpg"), write[0].1.clone())]);
        assert_eq!(write[0].1.stars, 4, "la valeur posée hors ligne, choisie");
        assert_eq!(dropped, [PathBuf::from("/nas/3.jpg")]);
    }
}
