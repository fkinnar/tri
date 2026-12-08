//! Boîte « Modifications hors ligne » (#640, étape 3) : au retour du disque d'un dossier
//! disponible hors ligne, les photos notées ou dont les versions ont changé pendant son
//! absence ([`tri::journal`]), fusionnées avec ce qui est sur le disque. Tout appliquer,
//! choisir (une case par photo ; changé des deux côtés : la valeur à garder), abandonner,
//! ou plus tard. La boîte ne fait que demander : l'écriture est celle du moteur
//! ([`tri::journal::write_all`]).

use std::path::PathBuf;

use eframe::egui::{self, vec2};
use tri::journal::Return;
use tri::reconcile::Field;
use tri::xmp::Notes;

/// Ce que la boîte demande à l'application.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Écrire ces notes et ces versions ; les photos de `dropped` sortent du journal sans
    /// rien écrire.
    Apply {
        /// Photos et notes à écrire.
        write: Vec<(PathBuf, Notes)>,
        /// Photos et versions (liste brute `tri:Versions`) à écrire.
        versions: Vec<(PathBuf, Vec<String>)>,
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
    /// En conflit (notes ou versions).
    fn conflict(&self) -> bool {
        !self.ret.conflicts.is_empty() || self.ret.versions_conflict
    }

    /// Les versions qui seront écrites, s'il y en a.
    fn versions_result(&self) -> Option<Vec<String>> {
        let (_, after) = self.ret.pending.versions.as_ref()?;
        if self.ret.versions_conflict {
            return self.offline_wins.then(|| after.clone());
        }
        self.ret.versions_merged.clone()
    }

    /// Les versions que montre la colonne « écrit » : celles écrites, sinon celles du
    /// disque.
    fn versions_shown(&self) -> Option<&[String]> {
        self.ret.pending.versions.as_ref()?;
        if self.ret.versions_conflict && self.offline_wins {
            return self
                .ret
                .pending
                .versions
                .as_ref()
                .map(|(_, a)| a.as_slice());
        }
        self.ret
            .versions_merged
            .as_deref()
            .or(self.ret.versions_disk.as_deref())
    }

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

/// Les notes, en court : étoiles, drapeau, couleurs (ce qui est posé) ; et le nombre de
/// versions, si elles ont changé (`versions`).
fn summary(notes: &Notes, versions: Option<&[String]>) -> String {
    let mut parts = vec![crate::app::field_text(Field::Stars, notes)];
    if notes.flag != tri::xmp::Flag::None {
        parts.push(crate::app::field_text(Field::Flag, notes));
    }
    if !notes.colors.is_empty() {
        parts.push(crate::app::field_text(Field::Colors, notes));
    }
    if let Some(items) = versions {
        let n = tri::versions::Versions::from_items(items).list.len();
        parts.push(t!("offline-return-versions", n = n));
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
                let conflicts = self.items.iter().filter(|i| i.conflict()).count();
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
                                    let conflict = item.conflict();
                                    let offline_versions = item
                                        .ret
                                        .pending
                                        .versions
                                        .as_ref()
                                        .map(|(_, a)| a.as_slice());
                                    let disk_versions = item
                                        .ret
                                        .pending
                                        .versions
                                        .as_ref()
                                        .and(item.ret.versions_disk.as_deref());
                                    let offline =
                                        summary(&item.ret.pending.after, offline_versions);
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
                                                .selectable_label(
                                                    !item.offline_wins,
                                                    summary(disk, disk_versions),
                                                )
                                                .clicked()
                                            {
                                                item.offline_wins = false;
                                            }
                                            ui.strong(summary(
                                                &item.result(),
                                                item.versions_shown(),
                                            ));
                                        }
                                        (Some(disk), None) => {
                                            ui.label(offline);
                                            ui.weak(summary(disk, disk_versions));
                                            ui.label(summary(
                                                &item.result(),
                                                item.versions_shown(),
                                            ));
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
        let mut versions = Vec::new();
        let mut dropped = Vec::new();
        for item in &self.items {
            if item.ret.error.is_some() {
                continue;
            }
            if !item.take {
                dropped.push(item.ret.pending.path.clone());
                continue;
            }
            // Seulement ce qui a changé hors ligne ; rien d'autre à écrire : la photo sort
            // du journal quand même (écrite, ou rien n'était à faire).
            let notes = item.ret.pending.notes_changed().then(|| item.result());
            let lists = item.versions_result();
            if notes.is_none() && lists.is_none() {
                dropped.push(item.ret.pending.path.clone());
            }
            if let Some(notes) = notes {
                write.push((item.ret.pending.path.clone(), notes));
            }
            if let Some(lists) = lists {
                versions.push((item.ret.pending.path.clone(), lists));
            }
        }
        Request::Apply {
            write,
            versions,
            dropped,
        }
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
                versions: None,
            },
            disk: Some(notes(disk)),
            merged: notes(if conflict { disk } else { stars_offline }),
            conflicts: if conflict {
                vec![Field::Stars]
            } else {
                Vec::new()
            },
            error: None,
            versions_disk: None,
            versions_merged: None,
            versions_conflict: false,
        }
    }

    #[test]
    fn a_conflict_keeps_the_disk_unless_chosen_and_unticked_photos_are_dropped() {
        let mut dialog = OfflineReturn::new("/nas".into(), vec![ret(3, 0, false), ret(4, 5, true)]);
        let Request::Apply { write, dropped, .. } = dialog.apply() else {
            panic!()
        };
        assert_eq!(write[0].1.stars, 3);
        assert_eq!(write[1].1.stars, 5, "rien d'écrasé par défaut");
        assert!(dropped.is_empty());
        dialog.items[1].offline_wins = true;
        dialog.items[0].take = false;
        let Request::Apply { write, dropped, .. } = dialog.apply() else {
            panic!()
        };
        assert_eq!(write, [(PathBuf::from("/nas/4.jpg"), write[0].1.clone())]);
        assert_eq!(write[0].1.stars, 4, "la valeur posée hors ligne, choisie");
        assert_eq!(dropped, [PathBuf::from("/nas/3.jpg")]);
    }

    #[test]
    fn versions_in_conflict_keep_the_disk_unless_chosen_and_unchanged_notes_are_not_written() {
        let mut changed = ret(0, 0, false);
        let (before, after) = (vec!["a".to_string()], vec!["a".to_string(), "b".into()]);
        changed.pending.versions = Some((before, after.clone()));
        changed.versions_disk = Some(vec!["c".into()]);
        changed.versions_conflict = true;
        let mut dialog = OfflineReturn::new("/nas".into(), vec![changed]);
        let Request::Apply {
            write,
            versions,
            dropped,
        } = dialog.apply()
        else {
            panic!()
        };
        assert!(write.is_empty(), "notes pas changées : rien à écrire");
        assert!(versions.is_empty(), "le disque gardé par défaut");
        assert_eq!(dropped.len(), 1, "rien à faire : sortie du journal");
        dialog.items[0].offline_wins = true;
        let Request::Apply { versions, .. } = dialog.apply() else {
            panic!()
        };
        assert_eq!(versions, [(PathBuf::from("/nas/0.jpg"), after)]);
    }
}
