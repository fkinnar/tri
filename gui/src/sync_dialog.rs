//! Boîte « Synchroniser les notes » (#750, idée de l'utilisateur du 28/12/2026) : les
//! mêmes photos dans deux dossiers (le portable et le NAS), notées d'un côté ; on envoie
//! les notes en face, ou on les en reprend, sans recopier les photos. On désigne l'autre
//! copie (retenue pour la fois suivante), on choisit de fusionner ou de dire qui fait foi,
//! le bilan s'affiche avant d'écrire. Le travail est dans le moteur
//! ([`tri::sync_notes`]), en fond : lire 2800 sidecars sur un NAS prend du temps.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use eframe::egui;
use tri::sync_notes::{Mode, Plan, Report, Sync, What};

use crate::path_field::PathField;

/// Ce que la boîte demande à l'application.
pub enum Request {
    /// Synchronisation faite : son bilan, et les photos d'ici laissées en désaccord.
    Done(Report, Vec<PathBuf>),
    /// Fermée.
    Close,
}

/// Ce dont le moteur a besoin, donné à l'ouverture.
#[derive(Clone)]
pub struct Context {
    /// Le dossier ouvert.
    pub here: PathBuf,
    /// Niveaux parcourus (sous-dossiers affichés).
    pub depth: usize,
    /// Réglages du moteur (convention des sidecars, écriture dans les images, copies de
    /// secours).
    pub settings: tri::settings::EngineSettings,
    /// Logiciels de développement installés (sidecars créés).
    pub installed: Vec<tri::develop::Engine>,
    /// Dossier de données.
    pub data: Option<PathBuf>,
}

/// Un travail en fond et son résultat.
struct Job<T> {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<T>>,
    /// Pour enchaîner un autre travail à la fin de celui-ci.
    ctx: egui::Context,
}

impl<T: Send + 'static> Job<T> {
    fn start(
        ctx: &egui::Context,
        name: &str,
        work: impl FnOnce(&AtomicBool) -> T + Send + 'static,
    ) -> Job<T> {
        let stop = Arc::new(AtomicBool::new(false));
        let (s, ctx, kept) = (stop.clone(), ctx.clone(), ctx.clone());
        let handle = std::thread::Builder::new()
            .name(name.into())
            .spawn(move || {
                let result = work(&s);
                ctx.request_repaint();
                result
            })
            .ok();
        Job {
            stop,
            handle,
            ctx: kept,
        }
    }

    /// Fini : son résultat (`None` aussi si le fil n'a pas pu partir ou a planté).
    fn finished(&mut self) -> Option<Option<T>> {
        if !self.handle.as_ref().is_none_or(|h| h.is_finished()) {
            return None;
        }
        Some(self.handle.take().and_then(|h| h.join().ok()))
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Où en est la boîte.
enum State {
    /// L'autre copie à désigner.
    Choose,
    /// Les deux copies en cours de lecture.
    Comparing(Job<Result<Sync, String>>),
    /// Lues : ce que la synchronisation ferait (`sync` : rendue au fil qui écrit).
    Ready(Box<Sync>, Plan),
    /// Écriture en cours : photos faites, à faire.
    Applying(Job<(Report, Vec<PathBuf>)>, Arc<AtomicUsize>, usize),
}

/// La boîte ouverte.
pub struct SyncDialog {
    context: Context,
    /// Le chemin de l'autre copie, tapé.
    pub(crate) text: String,
    field: PathField,
    /// Façon de synchroniser.
    pub(crate) mode: Mode,
    /// Ce qu'on synchronise : notes, développements.
    pub(crate) what: What,
    state: State,
    /// Le chemin validé n'est pas un dossier, ou la lecture a échoué.
    pub(crate) error: Option<String>,
}

impl SyncDialog {
    /// Ouvre la boîte ; l'autre copie retenue la dernière fois est reprise et lue
    /// aussitôt.
    pub fn new(ctx: &egui::Context, context: Context) -> Self {
        let last = tri::sync_notes::last_other(context.data.as_deref(), &context.here)
            .filter(|p| p.is_dir());
        let mut field = PathField::default();
        field.replaced();
        let mut dialog = SyncDialog {
            text: last
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            context,
            field,
            mode: Mode::Merge,
            what: What::default(),
            state: State::Choose,
            error: None,
        };
        if last.is_some() {
            dialog.compare(ctx);
        }
        dialog
    }

    /// L'autre copie pour le texte tapé, ou le message d'erreur.
    pub(crate) fn validate(&self) -> Result<PathBuf, String> {
        let typed = self.text.trim();
        let dir: PathBuf = tri::settings::expand_home(typed).components().collect();
        if typed.is_empty() || !dir.is_dir() {
            return Err(t!("open-folder-not-a-folder", path = typed));
        }
        if dir == self.context.here {
            return Err(t!("sync-notes-same"));
        }
        Ok(dir)
    }

    /// Lit les deux copies en fond.
    pub(crate) fn compare(&mut self, ctx: &egui::Context) {
        let there = match self.validate() {
            Ok(there) => there,
            Err(error) => {
                self.error = Some(error);
                self.state = State::Choose;
                return;
            }
        };
        self.error = None;
        let c = self.context.clone();
        let developments = self.what.developments;
        self.state = State::Comparing(Job::start(ctx, "tri-sync-read", move |stop| {
            // Interruptible : une comparaison annulée ne lit pas les deux dossiers jusqu'au
            // bout (sur un NAS, elle durait encore à la fermeture de l'application).
            let mut sync = Sync::open_until(
                &c.here,
                &there,
                c.depth,
                c.settings.xmp.sidecar,
                c.data.as_deref(),
                stop,
            )
            .map_err(|e| e.to_string())?;
            sync.configure(&c.settings, &c.installed);
            // Ce qui est déjà égal des deux côtés : la base des fusions suivantes.
            let _ = sync.remember();
            if developments {
                sync.scan_developments(stop);
            }
            Ok(sync)
        }));
    }

    /// Le bilan affiché, une fois les copies lues.
    pub(crate) fn plan(&self) -> Option<&Plan> {
        match &self.state {
            State::Ready(_, plan) => Some(plan),
            _ => None,
        }
    }

    /// Change de façon de synchroniser : le bilan suit, sans relire.
    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        if let State::Ready(sync, plan) = &mut self.state {
            *plan = sync.plan(mode, self.what);
        }
    }

    /// Change ce qu'on synchronise : le bilan suit. Les développements demandés pour la
    /// première fois sont d'abord comparés, en fond.
    pub(crate) fn set_what(&mut self, ctx: &egui::Context, what: What) {
        self.what = what;
        let scan = what.developments
            && matches!(&self.state, State::Ready(sync, _) if !sync.has_developments());
        if !scan {
            if let State::Ready(sync, plan) = &mut self.state {
                *plan = sync.plan(self.mode, what);
            }
            return;
        }
        let State::Ready(mut sync, _) = std::mem::replace(&mut self.state, State::Choose) else {
            return;
        };
        self.state = State::Comparing(Job::start(ctx, "tri-sync-read", move |stop| {
            sync.scan_developments(stop);
            Ok(*sync)
        }));
    }

    /// Écrit ce que le bilan annonce, en fond.
    pub(crate) fn apply(&mut self, ctx: &egui::Context) {
        let State::Ready(..) = &self.state else {
            return;
        };
        let State::Ready(mut sync, plan) = std::mem::replace(&mut self.state, State::Choose) else {
            return;
        };
        let done = Arc::new(AtomicUsize::new(0));
        let total = plan.changes.len() + plan.developments.len();
        let (d, repaint, settings) = (done.clone(), ctx.clone(), self.context.settings.sync);
        self.state = State::Applying(
            Job::start(ctx, "tri-sync-write", move |stop| {
                let report = sync.apply(&plan, &settings, stop, &|n, _| {
                    d.store(n, Ordering::Relaxed);
                    repaint.request_repaint();
                });
                let clashes = plan
                    .clashes
                    .iter()
                    .map(|c| join(&sync.here.dir, &c.name))
                    .collect();
                (report, clashes)
            }),
            done,
            total,
        );
    }

    /// Fait avancer les travaux en fond ; rend le bilan d'une synchronisation finie.
    pub(crate) fn poll(&mut self) -> Option<Request> {
        match &mut self.state {
            State::Comparing(job) => {
                let result = job.finished()?;
                let ctx = job.ctx.clone();
                match result {
                    // Développements cochés pendant la lecture (29/12/2026 : ils n'étaient
                    // alors jamais comparés, et le bilan ne parlait que des notes) : la
                    // comparaison manquante d'abord.
                    Some(Ok(mut sync)) if self.what.developments && !sync.has_developments() => {
                        self.state =
                            State::Comparing(Job::start(&ctx, "tri-sync-read", move |stop| {
                                sync.scan_developments(stop);
                                Ok(sync)
                            }));
                    }
                    Some(Ok(sync)) => {
                        let plan = sync.plan(self.mode, self.what);
                        self.state = State::Ready(Box::new(sync), plan);
                    }
                    other => {
                        self.error = Some(match other {
                            Some(Err(error)) => error,
                            _ => t!("sync-notes-failed"),
                        });
                        self.state = State::Choose;
                    }
                }
                None
            }
            State::Applying(job, ..) => {
                let (report, clashes) = job.finished()?.unwrap_or_default();
                Some(Request::Done(report, clashes))
            }
            _ => None,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<Request> {
        if let Some(request) = self.poll() {
            return Some(request);
        }
        let (mut compare, mut go, mut cancel) = (false, false, false);
        let mut mode = self.mode;
        let mut what = self.what;
        let id = egui::Id::unique("sync_notes_path");
        let applying = matches!(self.state, State::Applying(..));
        let mut dialog = crate::app::modal_at("sync_notes_dialog", crate::app::CENTRED)
            .title(t!("sync-notes-title"));
        if applying {
            dialog = dialog.busy();
        }
        let modal = dialog.show(ctx, |ui| {
            ui.add_enabled_ui(!applying, |ui| {
                ui.label(t!("sync-notes-other"));
                let field = self.field.show(ui, id, &mut self.text, 460.0);
                if field.changed() {
                    self.error = None;
                    self.state = State::Choose;
                }
                compare = (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || self.field.take_browsed();
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut what.notes, t!("sync-notes-what-notes"));
                    ui.checkbox(&mut what.developments, t!("sync-notes-what-developments"))
                        .on_hover_text(t!("sync-notes-what-developments-tip"));
                });
                ui.add_space(6.0);
                for (choice, label, tip) in [
                    (Mode::Merge, "sync-notes-merge", "sync-notes-merge-tip"),
                    (Mode::Here, "sync-notes-here", "sync-notes-here-tip"),
                    (Mode::There, "sync-notes-there", "sync-notes-there-tip"),
                ] {
                    ui.radio_value(&mut mode, choice, t!(label))
                        .on_hover_text(t!(tip));
                }
            });
            ui.add_space(6.0);
            match &self.state {
                State::Choose => {}
                State::Comparing(_) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.weak(t!("sync-notes-reading"));
                    });
                }
                State::Ready(_, plan) => summary(ui, plan, self.what),
                State::Applying(_, done, total) => {
                    let done = done.load(Ordering::Relaxed);
                    ui.add(
                        egui::ProgressBar::new(done as f32 / (*total).max(1) as f32).text(t!(
                            "sync-notes-writing",
                            done = done,
                            total = *total
                        )),
                    );
                }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let ready = self.plan().is_some_and(|p| !p.is_empty());
                if matches!(self.state, State::Choose) {
                    compare |= ui.button(t!("sync-notes-compare")).clicked();
                } else {
                    go = ui
                        .add_enabled(ready, egui::Button::new(t!("sync-notes-go")))
                        .clicked();
                }
                cancel = ui.button(t!("cancel")).clicked();
            });
        });
        if matches!(self.state, State::Comparing(_) | State::Applying(..)) {
            ctx.request_repaint_after(crate::app::poll_interval(ctx));
        }
        // Le clavier au champ tant qu'il reste à désigner l'autre copie.
        if matches!(self.state, State::Choose)
            && !compare
            && !ctx.memory(|m| m.has_focus(id))
            && ctx.memory(|m| m.focused().is_none())
        {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if mode != self.mode {
            self.set_mode(mode);
        }
        if what != self.what {
            self.set_what(ctx, what);
        }
        if compare && !applying {
            self.compare(ctx);
        }
        if go {
            self.apply(ctx);
        }
        // Une écriture lancée s'arrête après la photo en cours ; son bilan arrive ensuite.
        if cancel && let State::Applying(job, ..) = &self.state {
            job.stop.store(true, Ordering::Relaxed);
            return None;
        }
        (cancel || (!applying && modal.should_close())).then_some(Request::Close)
    }
}

/// Le chemin de la photo `name` (séparée par des `/`) dans `dir`.
fn join(dir: &Path, name: &str) -> PathBuf {
    name.split('/')
        .fold(dir.to_path_buf(), |p, part| p.join(part))
}

/// Ce que la synchronisation ferait, en quelques lignes.
fn summary(ui: &mut egui::Ui, plan: &Plan, what: What) {
    ui.label(t!("sync-notes-matched", n = plan.matched));
    if plan.is_empty() {
        ui.weak(t!("sync-notes-nothing"));
    }
    if plan.here() > 0 {
        ui.label(t!("sync-notes-write-here", n = plan.here()));
    }
    if plan.there() > 0 {
        ui.label(t!("sync-notes-write-there", n = plan.there()));
    }
    if what.developments {
        // Toujours dite : sans elle, rien ne montrait que les développements avaient été
        // comparés quand il n'y en avait aucun à copier.
        ui.weak(t!("sync-notes-dev-same", n = plan.dev_same))
            .on_hover_text(t!("sync-notes-dev-same-tip"));
        if plan.dev_here() > 0 {
            ui.label(t!("sync-notes-dev-here", n = plan.dev_here()));
        }
        if plan.dev_there() > 0 {
            ui.label(t!("sync-notes-dev-there", n = plan.dev_there()));
        }
        // Un indice d'erreur de sens (29/12/2026) : signalé, sans rien empêcher.
        let older = plan.dev_older();
        if !older.is_empty() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                t!("sync-notes-dev-older", n = older.len()),
            )
            .on_hover_text(t!("sync-notes-dev-older-tip", names = older.join(", ")));
        }
        if !plan.dev_clashes.is_empty() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                t!("sync-notes-dev-clashes", n = plan.dev_clashes.len()),
            )
            .on_hover_text(t!("sync-notes-dev-clashes-tip"));
        }
        if !plan.dev_left.is_empty() {
            ui.weak(t!("sync-notes-dev-left", n = plan.dev_left.len()))
                .on_hover_text(t!("sync-notes-dev-left-tip"));
        }
    }
    if !plan.clashes.is_empty() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            t!("sync-notes-clashes", n = plan.clashes.len()),
        )
        .on_hover_text(t!("sync-notes-clashes-tip"));
    }
    let unmatched = plan.only_here.len() + plan.only_there.len() + plan.different.len();
    if unmatched > 0 {
        ui.weak(t!("sync-notes-unmatched", n = unmatched))
            .on_hover_text(t!(
                "sync-notes-unmatched-tip",
                here = plan.only_here.len(),
                there = plan.only_there.len(),
                different = plan.different.len()
            ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_name_is_joined_to_its_folder() {
        let dir = Path::new("photos");
        assert_eq!(join(dir, "A.RAF"), dir.join("A.RAF"));
        assert_eq!(join(dir, "day1/A.RAF"), dir.join("day1").join("A.RAF"));
    }
}
