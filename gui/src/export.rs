//! Boîte « Exporter » (19/10/2026) : choix du profil d'export et du dossier, puis export
//! en fond, progression dans la barre d'état. Le travail est fait par le moteur
//! ([`tri::export`], darktable) ; ici, seulement le choix et le suivi.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

use eframe::egui::{self, Key, Modifiers, Pos2};
use tri::develop::{Darktable, DevelopError, Engine, RapidRaw};
use tri::export::{Format, Profile, Report};

/// Image exportée : on exporte ce qu'on regarde (idée de l'utilisateur, 19/10/2026).
/// Vaut pour les photos ; un développement est toujours rendu par son logiciel, s'il est
/// là ([`tri::export::Renderers`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Render {
    /// Développée par ce logiciel (darktable d'après son `.xmp`, RapidRAW d'après son
    /// `.rrdata`).
    Developed(Engine),
    /// Rendu de base par LibRaw (« rendu RAW »).
    LibRaw,
    /// JPEG boîtier (aperçu embarqué du RAW).
    Embedded,
}

impl Render {
    /// Ce qu'on regarde : en plein écran, la source affichée ; en grille (`None`), le
    /// développé. `engine` : le logiciel du rendu développé, parmi ceux trouvés ; sans
    /// logiciel, LibRaw.
    pub fn of(viewing: Option<crate::view::Source>, engine: Option<Engine>) -> Render {
        use crate::view::Source;
        match viewing {
            Some(Source::Raw) => Render::LibRaw,
            Some(Source::Embedded) => Render::Embedded,
            Some(Source::Developed) | None => engine.map_or(Render::LibRaw, Render::Developed),
        }
    }
}

/// Exporte-t-on des images déjà développées (JPEG boîtier, JPEG, TIFF…) plutôt que des
/// rendus de RAW ? Décide des profils proposés ([`tri::export::AppliesTo`]).
pub fn exports_flat(render: Render, images: &[PathBuf]) -> bool {
    export_kind(render, images) == tri::export::Kind::Flat
}

/// Ce que contient l'export de `images` vu en `render` : RAW, images déjà développées, ou
/// les deux (paires RAW + JPEG comprises, voir [`tri::export::Batch`]).
pub fn export_kind(render: Render, images: &[PathBuf]) -> tri::export::Kind {
    let embedded = render == Render::Embedded;
    tri::export::Batch::new(images, embedded).kind(embedded)
}

/// Profil proposé : `preferred` (le dernier choisi, ou celui d'une version), sinon celui
/// des réglages pour ce type d'export (`default_raw`, `default_flat`), sinon le premier ;
/// sa place dans `profiles`.
fn proposed(
    profiles: &[Profile],
    preferred: Option<&str>,
    settings: &tri::export::ExportSettings,
    kind: tri::export::Kind,
) -> usize {
    let default = if kind == tri::export::Kind::Flat {
        &settings.default_flat
    } else {
        &settings.default_raw
    };
    preferred
        .and_then(|id| profiles.iter().position(|p| p.id == id))
        .or_else(|| profiles.iter().position(|p| p.id == *default))
        .unwrap_or(0)
}

/// Boîte ouverte.
pub struct ExportDialog {
    /// Images à exporter (paires déjà réduites à leur RAW, voir [`tri::export::sources`]).
    images: Vec<PathBuf>,
    profiles: Vec<Profile>,
    /// Profil choisi.
    choice: usize,
    /// Dossier, en cours de saisie : celui du profil (voir [`Profile::folder`]), suivi
    /// tant qu'on ne l'a pas modifié à la main.
    input: String,
    /// Dossier modifié à la main : il ne suit plus le profil choisi.
    edited: bool,
    /// Dernier dossier de chaque préréglage (identifiant → chemin tel que tapé ou choisi),
    /// gardé d'une session à l'autre (retour du 14/11/2026).
    folders: std::collections::BTreeMap<String, String>,
    /// Gabarit des noms (#485), en cours de saisie : celui du profil, suivi tant qu'on ne
    /// l'a pas modifié à la main.
    name: String,
    /// Gabarit de nom modifié à la main.
    name_edited: bool,
    /// Dernier gabarit de nom de chaque préréglage, gardé comme les dossiers.
    names: std::collections::BTreeMap<String, String>,
    /// JPEG sans recompression (case de la boîte) et le profil dont elle vient : elle
    /// reprend la valeur du profil quand on en change (voir [`Profile::passthrough`]).
    passthrough: (bool, usize),
    /// Accentuation de sortie (case de la boîte, retour du 30/12/2026) : décochée, rien
    /// de cet export n'est accentué, versions comprises (déjà fait dans le logiciel de
    /// développement). Gardée d'un export à l'autre.
    sharpen: bool,
    field: crate::path_field::PathField,
    at: Pos2,
    /// Première image : le champ prend le focus.
    fresh: bool,
    /// Un logiciel de développement trouvé ; sinon export par LibRaw (rendu de base), voir
    /// [`tri::export::export_libraw`].
    developer: bool,
    /// Image exportée : selon ce qu'on regarde, modifiable ici (voir [`Render::of`]).
    render: Render,
    /// Version exportée (recadrage), sinon l'image entière.
    cut: Option<tri::export::Cut>,
    /// Ce qui part, pour le dire sous le titre.
    batch: tri::export::Batch,
    /// Identifiant de la liste des profils (image précédente) : focus au départ, Entrée y
    /// exporte.
    combo: Option<egui::Id>,
    /// Images qui ont des versions : la case « Exporter les versions » (retour du
    /// 16/11/2026).
    versions: Option<VersionsChoice>,
    /// Métadonnées des fichiers écrits (liste de la boîte, retour du 25/11/2026) et le
    /// profil dont elles viennent : elles reprennent la valeur du profil quand on en
    /// change (voir [`Profile::metadata`]).
    metadata: (String, usize),
    /// Jeux de métadonnées de création proposés : (identifiant, nom affiché).
    sets: Vec<(String, String)>,
}

/// Case « Exporter les versions » de la boîte, quand des images en ont.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct VersionsChoice {
    /// Nombre de versions.
    count: usize,
    /// Nombre d'images qui en ont.
    images: usize,
    /// Exporter les versions plutôt que les images.
    on: bool,
    /// Le préréglage, le dossier et le nom de la boîte pour toutes les versions (sinon
    /// ceux de chaque version, la boîte pour celles qui n'en ont pas).
    forced: bool,
    /// Les images entières aussi, avec le préréglage de la boîte (retour du 16/11/2026).
    original: bool,
}

/// Export des versions demandé par la boîte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersionsExport {
    /// Le préréglage, le dossier et le nom de la boîte pour toutes les versions.
    pub forced: bool,
    /// Les images entières aussi, avec le préréglage de la boîte.
    pub original: bool,
}

/// Résultat d'une image de la boîte.
pub enum Outcome {
    /// Boîte toujours ouverte.
    Open,
    /// Annulée.
    Cancelled,
    /// Export demandé ; `folder` : celui du profil, ou un autre pour cette fois ;
    /// `remember` : le dossier à retenir pour ce préréglage (vide : l'oublier) ;
    /// `remember_name` : de même pour le gabarit de nom, déjà dans `profile.file_name`
    /// (#485). `images` : dans l'ordre de la grille (compteur `{n}`).
    Start {
        images: Vec<PathBuf>,
        profile: Box<Profile>,
        folder: String,
        remember: String,
        remember_name: String,
        render: Render,
        cut: Option<tri::export::Cut>,
        /// Exporter les versions des images plutôt qu'elles (`Some`), voir
        /// [`VersionsExport`].
        versions: Option<VersionsExport>,
        /// Accentuation de sortie gardée (`false` : rien n'est accentué, versions
        /// comprises ; déjà retirée de `profile`).
        sharpen: bool,
    },
}

/// Identifiant du champ du dossier.
pub fn destination_field_id() -> egui::Id {
    egui::Id::unique("export_destination")
}

/// Identifiant du champ du nom des fichiers (#485).
pub fn name_field_id() -> egui::Id {
    egui::Id::unique("export_file_name")
}

/// Nom affiché d'un profil : le sien, sinon le nom traduit des profils fournis, sinon
/// l'identifiant.
pub fn profile_name(p: &Profile) -> String {
    if !p.name.trim().is_empty() {
        return p.name.clone();
    }
    match p.id.as_str() {
        "edit" => t!("export-profile-edit"),
        "asis" => t!("export-profile-asis"),
        "web" => t!("export-profile-web"),
        "share" => t!("export-profile-share"),
        id => id.to_string(),
    }
}

/// Résumé d'un profil : « TIFF 16 bits · ProPhoto (linéaire) · pleine définition ».
pub fn profile_summary(p: &Profile) -> String {
    // Copie telle quelle (sans recompression, espace d'origine, pleine taille) : la
    // qualité est celle du fichier d'origine, pas celle du profil (retour du 19/10/2026).
    let as_is = p.is_as_is();
    let format = match p.format {
        Format::Jpeg if as_is => "JPEG".to_string(),
        Format::Jpeg => t!("export-format-jpeg", quality = p.quality),
        Format::Tiff => t!("export-format-tiff", bits = p.bits),
        Format::Png => t!("export-format-png", bits = p.bits),
        Format::Heic => t!("export-format-heic", quality = p.quality),
    };
    let color = match p.color.trim() {
        "" => t!("export-color-image"),
        "srgb" => "sRGB".into(),
        "adobergb" => "Adobe RGB".into(),
        "rec709" => t!("export-color-linear", name = "Rec709"),
        "rec2020" => t!("export-color-linear", name = "Rec2020"),
        "prophoto" => t!("export-color-linear", name = "ProPhoto"),
        "display-p3" => "Display P3".into(),
        file => Path::new(file)
            .file_name()
            .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned()),
    };
    let size = match p.max_side {
        0 => t!("export-size-full"),
        side => t!("export-size-max", side = side),
    };
    let sharpen = match p.sharpen {
        tri::export::Sharpen::None => String::new(),
        tri::export::Sharpen::Screen => format!(" · {}", t!("export-sharpen-screen")),
        tri::export::Sharpen::Print => format!(" · {}", t!("export-sharpen-print")),
    };
    format!("{format} · {color} · {size}{sharpen}")
}

impl ExportDialog {
    /// Boîte pour `images`, profil `preferred` proposé (identifiant ; voir [`proposed`]),
    /// avec son dossier ; `render` : l'image exportée (voir [`Render::of`]).
    pub fn new(
        images: &[PathBuf],
        settings: &tri::export::ExportSettings,
        preferred: Option<&str>,
        developer: bool,
        render: Render,
        at: Pos2,
    ) -> ExportDialog {
        // RAW, images déjà développées, JPEG de paires (exportés aussi, retour du
        // 19/10/2026) ; seulement les profils qui s'appliquent à tout (`applies_to`).
        let embedded = render == Render::Embedded;
        let batch = tri::export::Batch::new(images, embedded);
        let kind = batch.kind(embedded);
        let profiles: Vec<Profile> = settings
            .profiles
            .0
            .iter()
            .filter(|p| kind.allows(p))
            .cloned()
            .collect();
        let choice = proposed(&profiles, preferred, settings, kind);
        // Dans l'ordre reçu (celui de la grille) : le compteur `{n}` des noms le suit.
        let kept: std::collections::HashSet<&PathBuf> =
            batch.raws.iter().chain(&batch.flats).collect();
        let mut seen = std::collections::HashSet::new();
        let images: Vec<PathBuf> = images
            .iter()
            .filter(|p| kept.contains(p) && seen.insert(*p))
            .cloned()
            .collect();
        ExportDialog {
            choice,
            input: profiles
                .get(choice)
                .map(|p| tri::export::folder_template(&p.folder))
                .unwrap_or_default(),
            edited: false,
            folders: Default::default(),
            name: profiles
                .get(choice)
                .map(|p| tri::export::name_template(&p.file_name).to_string())
                .unwrap_or_default(),
            name_edited: false,
            names: Default::default(),
            passthrough: (profiles.get(choice).is_some_and(|p| p.passthrough), choice),
            sharpen: true,
            developer,
            render,
            cut: None,
            batch,
            combo: None,
            versions: None,
            images,
            profiles,
            field: Default::default(),
            at,
            fresh: true,
            metadata: (String::new(), usize::MAX),
            sets: Vec::new(),
        }
    }

    /// Affiche la boîte. Flèches haut / bas sur la liste : préréglage ; Tab : contrôle
    /// suivant ; Entrée : exporter.
    pub fn show(&mut self, ctx: &egui::Context) -> Outcome {
        let n = self.images.len();
        let id = destination_field_id();
        // Flèches haut / bas : changent de préréglage quand la liste a le clavier, et
        // seulement là (retour du 20/10/2026 : depuis le dossier, elles changeaient le
        // préréglage, et depuis la liste, elles passaient au dossier). Tab passe d'un
        // contrôle à l'autre.
        let on_combo = self.combo.is_some_and(|id| ctx.memory(|m| m.has_focus(id)));
        let (up, down) = if on_combo {
            ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                )
            })
        } else {
            (false, false)
        };
        // Entrée sur la liste des profils : exporter (sans ouvrir la liste).
        let enter_on_combo =
            on_combo && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let last = self.profiles.len().saturating_sub(1);
        if up {
            self.choice = self.choice.saturating_sub(1);
        }
        if down {
            self.choice = (self.choice + 1).min(last);
        }
        let (mut confirm, mut cancel) = (false, false);
        let modal = crate::app::modal_at("export_dialog", self.at)
            .title(match &self.cut {
                Some(cut) => t!("export-title-version", name = cut.name.as_str()),
                None => t!("export-title", n = n),
            })
            .show(ctx, |ui| {
                ui.add_space(6.0);
                // Ce qui part (retour du 19/10/2026 : on ne savait pas quelle image).
                ui.weak(self.contents());
                ui.add_space(4.0);
                ui.label(t!("export-profile"));
                // Liste déroulante (retour du 19/10/2026 : avec beaucoup de profils, une
                // liste rendait la boîte trop haute) ; flèches haut / bas sans l'ouvrir.
                let style = ui.style().clone();
                let label = |p: &Profile, selected: bool| {
                    // Le nom, puis les réglages en petit et en gris (moins d'attraction).
                    let body = egui::TextStyle::Body.resolve(&style);
                    let small = egui::FontId::proportional(body.size * 0.85);
                    let strong = if selected {
                        style.visuals.selection.stroke.color
                    } else {
                        style.visuals.text_color()
                    };
                    let weak = strong.gamma_multiply(0.6);
                    let mut text = egui::text::LayoutJob::default();
                    text.append(
                        &profile_name(p),
                        0.0,
                        egui::TextFormat::simple(body, strong),
                    );
                    text.append(
                        &profile_summary(p),
                        10.0,
                        egui::TextFormat {
                            valign: egui::Align::Center,
                            ..egui::TextFormat::simple(small, weak)
                        },
                    );
                    text
                };
                let current = self
                    .profiles
                    .get(self.choice)
                    .map(|p| label(p, false))
                    .unwrap_or_default();
                let combo = egui::ComboBox::from_id_salt("export_profile")
                    .selected_text(current)
                    .width(420.0)
                    .show_ui(ui, |ui| {
                        for (i, p) in self.profiles.iter().enumerate() {
                            let selected = self.choice == i;
                            if ui.selectable_label(selected, label(p, selected)).clicked() {
                                self.choice = i;
                            }
                        }
                    })
                    .response
                    .on_hover_text(t!("export-profile-tip"));
                // Au départ, le clavier est à la liste des profils (flèches haut / bas ;
                // Tab : le dossier), retour du 19/10/2026 : rien ne le disait.
                if std::mem::take(&mut self.fresh) {
                    combo.request_focus();
                }
                self.combo = Some(combo.id);
                // Les flèches restent à la liste : egui ne s'en sert pas pour déplacer le
                // clavier vers le contrôle voisin.
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        combo.id,
                        egui::EventFilter {
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
                // Le dossier suit le profil, tant qu'on ne l'a pas modifié.
                if !self.edited
                    && let Some(wanted) = self.profiles.get(self.choice).map(|p| self.shown(p))
                    && self.input != wanted
                {
                    self.input = wanted;
                    self.field.replaced();
                }
                if !self.name_edited
                    && let Some(wanted) = self.profiles.get(self.choice).map(|p| self.shown_name(p))
                {
                    self.name = wanted;
                }
                ui.add_space(6.0);
                ui.label(t!("export-destination"));
                // Le gabarit tel quel (#480) : des images de plusieurs dossiers n'ont pas le
                // même dossier réel ; ses champs au survol.
                let field = self
                    .field
                    .show(ui, id, &mut self.input, 420.0)
                    .on_hover_text(t!("export-folder-tip"));
                let folder_error = tri::export::check_folder(&self.input).err();
                if let Some(e) = &folder_error {
                    ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                }
                if field.changed() {
                    self.edited = true;
                }
                let mut enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                // Le nom des fichiers, un gabarit tel quel comme le dossier (#485).
                ui.add_space(6.0);
                ui.label(t!("export-name"));
                let name = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.name)
                            .id(name_field_id())
                            .desired_width(420.0),
                    )
                    .on_hover_text(t!("export-name-tip"));
                if let Err(e) = tri::export::check_name(&self.name) {
                    ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                }
                if name.changed() {
                    self.name_edited = true;
                }
                enter |= name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                // Tout est dans le champ : plus de ligne « Destination » dessous (retour du
                // 14/11/2026 : on ne savait plus où ça allait).
                ui.add_space(6.0);
                // L'image exportée est celle qu'on regarde (retour du 19/10/2026 : pas de
                // choix dans la boîte, Ctrl+E sur l'image voulue) ; dite ci-dessous.
                if !self.developer && self.render == Render::LibRaw {
                    ui.weak(t!("export-no-developer"));
                }
                // RapidRAW et Greycard rendent en sRGB : un autre espace est une conversion
                // depuis sRGB.
                if let Render::Developed(e @ (Engine::RapidRaw | Engine::Greycard)) = self.render
                    && let Some(p) = self.profiles.get(self.choice)
                    && !matches!(p.color.as_str(), "" | "srgb")
                {
                    ui.weak(t!(
                        "export-rapidraw-srgb",
                        engine = e.name(),
                        color = p.color.as_str()
                    ));
                }
                // Sans darktable : ce que LibRaw et le JPEG boîtier ne savent pas faire
                // (RapidRAW passe par les mêmes conversions que LibRaw).
                let local = match self.render {
                    Render::Developed(Engine::Darktable) => None,
                    Render::Developed(_) | Render::LibRaw => Some(tri::export::Local::LibRaw),
                    Render::Embedded => Some(tri::export::Local::Embedded),
                };
                let unsupported = local
                    .zip(self.profiles.get(self.choice))
                    .and_then(|(local, p)| tri::export::libraw_check(p, local).err());
                // Sans recompression : JPEG, depuis un JPEG (boîtier, ou image plate).
                if self.passthrough.1 != self.choice {
                    let profile = self.profiles.get(self.choice);
                    self.passthrough = (profile.is_some_and(|p| p.passthrough), self.choice);
                }
                let jpeg = self
                    .profiles
                    .get(self.choice)
                    .is_some_and(|p| p.format == tri::export::Format::Jpeg);
                let versions_on = self.versions.is_some_and(|v| v.on);
                if jpeg && local.is_some() && !versions_on {
                    ui.checkbox(&mut self.passthrough.0, t!("export-passthrough"))
                        .on_hover_text(t!("export-passthrough-tip"));
                }
                // Les versions plutôt que les images (retour du 16/11/2026) ; le préréglage
                // de la boîte pour toutes, en option.
                if let Some(v) = &mut self.versions {
                    ui.checkbox(&mut v.on, t!("export-versions", n = v.count))
                        .on_hover_text(t!("export-versions-tip"));
                    if v.on {
                        ui.indent("export_versions_forced", |ui| {
                            ui.checkbox(&mut v.forced, t!("export-versions-forced"))
                                .on_hover_text(t!("export-versions-forced-tip"));
                            ui.checkbox(&mut v.original, t!("export-versions-original"))
                                .on_hover_text(t!("export-versions-original-tip"));
                        });
                    }
                }
                // Accentuation de sortie : la case n'existe que si quelque chose serait
                // accentué (le préréglage choisi, ou ceux des versions).
                if self.sharpens() {
                    ui.checkbox(&mut self.sharpen, t!("export-sharpen"))
                        .on_hover_text(t!("export-sharpen-tip"));
                }
                self.metadata_choice(ui);
                if let Some(reason) = &unsupported {
                    ui.colored_label(ui.visuals().error_fg_color, reason);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ok = n > 0
                        && !self.profiles.is_empty()
                        && unsupported.is_none()
                        && tri::export::check_folder(&self.input).is_ok()
                        && tri::export::check_name(&self.name).is_ok();
                    confirm = ui
                        .add_enabled(ok, egui::Button::new(t!("export-button")))
                        .clicked()
                        || ((enter || enter_on_combo) && ok);
                    cancel = ui.button(t!("cancel")).clicked();
                });
            });
        if confirm {
            let profile = &self.profiles[self.choice];
            let typed = self.input.trim().to_string();
            // Le gabarit du préréglage tel quel : rien à retenir ; un autre : retenu pour
            // ce préréglage.
            let default = tri::export::folder_template(&profile.folder);
            let remember = if typed == default {
                String::new()
            } else {
                typed.clone()
            };
            let folder = typed;
            // Le gabarit de nom de même (#485), et c'est lui qui part dans le profil.
            let name = tri::export::name_template(&self.name).to_string();
            let remember_name = if name == tri::export::name_template(&profile.file_name) {
                String::new()
            } else {
                name.clone()
            };
            let sharpen = self.sharpen || !self.sharpens();
            return Outcome::Start {
                images: std::mem::take(&mut self.images),
                profile: Box::new(tri::export::Profile {
                    passthrough: self.passthrough.0,
                    file_name: name,
                    metadata: self.metadata.0.clone(),
                    sharpen: if sharpen {
                        profile.sharpen
                    } else {
                        tri::export::Sharpen::None
                    },
                    ..profile.clone()
                }),
                sharpen,
                folder,
                remember,
                remember_name,
                render: self.render,
                cut: self.cut.clone(),
                versions: self.versions.filter(|v| v.on).map(|v| VersionsExport {
                    forced: v.forced,
                    original: v.original,
                }),
            };
        }
        if cancel || modal.should_close() {
            Outcome::Cancelled
        } else {
            Outcome::Open
        }
    }

    /// Les jeux de métadonnées de création à proposer, (identifiant, nom affiché).
    pub fn with_metadata_sets(mut self, sets: Vec<(String, String)>) -> ExportDialog {
        self.sets = sets;
        self
    }

    /// Liste « Métadonnées » (retour du 25/11/2026) : telles que le rendu les écrit, un jeu
    /// de métadonnées de création ajouté, ou toutes retirées ; celle du préréglage
    /// d'abord.
    fn metadata_choice(&mut self, ui: &mut egui::Ui) {
        if self.metadata.1 != self.choice {
            let from_profile = self.profiles.get(self.choice).map(|p| p.metadata.clone());
            self.metadata = (from_profile.unwrap_or_default(), self.choice);
        }
        let keep = t!("export-metadata-keep");
        let strip = t!("export-metadata-strip");
        let current = &self.metadata.0;
        let shown = if current.is_empty() {
            keep.clone()
        } else if current == tri::export::STRIP {
            strip.clone()
        } else {
            self.sets
                .iter()
                .find(|(id, _)| id == current)
                .map_or_else(|| current.clone(), |(_, name)| name.clone())
        };
        ui.horizontal(|ui| {
            ui.label(t!("export-metadata"));
            egui::ComboBox::from_id_salt("export_metadata")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    let value = &mut self.metadata.0;
                    ui.selectable_value(value, String::new(), keep)
                        .on_hover_text(t!("export-metadata-keep-tip"));
                    for (id, name) in &self.sets {
                        ui.selectable_value(value, id.clone(), name)
                            .on_hover_text(t!("export-metadata-set-tip"));
                    }
                    ui.selectable_value(value, tri::export::STRIP.to_string(), strip)
                        .on_hover_text(t!("export-metadata-strip-tip"));
                });
        });
    }

    /// Ce qui part, en clair : « 1 RAW, développé par darktable · 1 JPEG de l'appareil
    /// (nom suivi de -camera) ».
    fn contents(&self) -> String {
        if let Some(v) = self.versions.filter(|v| v.on) {
            let versions = t!("export-contents-versions", n = v.count, images = v.images);
            return if v.original {
                format!(
                    "{versions} · {}",
                    t!("export-contents-whole", n = self.images.len())
                )
            } else {
                versions
            };
        }
        let b = &self.batch;
        let mut parts = Vec::new();
        // Le développement d'une image plate (un JPEG développé dans darktable) est rendu
        // par son logiciel avec les RAW, mais n'en est pas un.
        let flat_developments = b
            .raws
            .iter()
            .filter(|p| tri::media::kind_of(p) != Some(tri::media::MediaKind::Raw))
            .count();
        let n = b.raws.len() - flat_developments;
        if n > 0 {
            parts.push(match self.render {
                Render::Embedded => t!("export-contents-embedded", n = n),
                Render::LibRaw => t!("export-contents-libraw", n = n),
                Render::Developed(e) => t!("export-contents-developed", n = n, engine = e.name()),
            });
        }
        if flat_developments > 0 {
            parts.push(t!("export-contents-developments", n = flat_developments));
        }
        let alone = b.flats.len() - b.paired.len();
        if alone > 0 {
            parts.push(t!("export-contents-flat", n = alone));
        }
        if !b.paired.is_empty() {
            parts.push(t!("export-contents-paired", n = b.paired.len()));
        }
        if let Some(cut) = self.cut.as_ref().filter(|c| !c.tiles.is_one()) {
            parts.push(t!("export-contents-tiles", n = cut.tiles.count()));
        }
        parts.join(" · ")
    }

    /// Des images ont des versions (`count` en tout, sur `images` images) : la case
    /// « Exporter les versions » est proposée, décochée.
    pub fn with_versions(mut self, count: usize, images: usize) -> ExportDialog {
        self.versions = (count > 0 && self.cut.is_none()).then_some(VersionsChoice {
            count,
            images,
            on: false,
            forced: false,
            original: false,
        });
        self
    }

    /// Tests : coche « Exporter les versions » (et `forced`) ; faux si la case n'est pas
    /// proposée.
    #[cfg(test)]
    pub fn check_versions(&mut self, forced: bool, original: bool) -> bool {
        match &mut self.versions {
            Some(v) => {
                v.on = true;
                v.forced = forced;
                v.original = original;
                true
            }
            None => false,
        }
    }

    /// Exporter la version `cut` (recadrage) plutôt que l'image entière.
    pub fn with_cut(mut self, cut: tri::export::Cut) -> ExportDialog {
        self.cut = Some(cut);
        // Une version recadrée n'est jamais « telle quelle » : pas de JPEG tel quel. Le
        // profil choisi est retrouvé par son identifiant dans la liste réduite.
        let id = self.profiles.get(self.choice).map(|p| p.id.clone());
        self.profiles.retain(|p| !p.is_as_is());
        // « JPEG tel quel » retiré : le premier profil JPEG (Web par défaut), plus naturel
        // pour un recadrage qu'un TIFF de retouche.
        self.choice = id
            .and_then(|id| self.profiles.iter().position(|p| p.id == id))
            .or_else(|| {
                self.profiles
                    .iter()
                    .position(|p| p.format == tri::export::Format::Jpeg)
            })
            .unwrap_or(0);
        if let Some(p) = self.profiles.get(self.choice) {
            self.input = self.shown(p);
            self.name = self.shown_name(p);
            self.passthrough = (p.passthrough, self.choice);
        }
        self
    }

    /// Les derniers dossiers des préréglages (identifiant → dossier), gardés d'une session
    /// à l'autre : le champ montre celui du préréglage choisi.
    pub fn with_folders(mut self, folders: std::collections::BTreeMap<String, String>) -> Self {
        self.folders = folders;
        if let Some(p) = self.profiles.get(self.choice) {
            self.input = self.shown(p);
        }
        // Curseur au bout : d'un long chemin, on voit le dossier final.
        self.field.replaced();
        self
    }

    /// La case « Accentuation de sortie » telle qu'on l'a laissée au dernier export.
    pub fn with_sharpen(mut self, sharpen: bool) -> Self {
        self.sharpen = sharpen;
        self
    }

    /// Quelque chose de cet export serait accentué : le préréglage choisi accentue, ou
    /// les versions partent (chacune avec son préréglage, qui peut accentuer).
    fn sharpens(&self) -> bool {
        self.versions.is_some_and(|v| v.on)
            || self
                .profiles
                .get(self.choice)
                .is_some_and(|p| p.sharpen != tri::export::Sharpen::None)
    }

    /// Coche ou décoche l'accentuation de sortie, comme un clic ; `false` si la case
    /// n'est pas proposée.
    #[cfg(test)]
    pub fn check_sharpen(&mut self, on: bool) -> bool {
        let offered = self.sharpens();
        if offered {
            self.sharpen = on;
        }
        offered
    }

    /// La case de l'accentuation de sortie.
    #[cfg(test)]
    pub fn sharpen(&self) -> bool {
        self.sharpen
    }

    /// Choisit le préréglage `id`, comme dans la liste.
    #[cfg(test)]
    pub fn choose(&mut self, id: &str) {
        self.choice = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .expect("préréglage proposé");
    }

    /// Les derniers gabarits de nom des préréglages (identifiant → gabarit), gardés comme
    /// les dossiers (#485).
    pub fn with_names(mut self, names: std::collections::BTreeMap<String, String>) -> Self {
        self.names = names;
        if let Some(p) = self.profiles.get(self.choice) {
            self.name = self.shown_name(p);
        }
        self
    }

    /// Gabarit de nom montré pour le préréglage `p` : le dernier retenu, sinon le sien.
    fn shown_name(&self, p: &Profile) -> String {
        self.names
            .get(&p.id)
            .cloned()
            .unwrap_or_else(|| tri::export::name_template(&p.file_name).to_string())
    }

    /// Gabarit de nom dans le champ (tests).
    #[cfg(test)]
    pub fn name_input(&self) -> &str {
        &self.name
    }

    /// Gabarit de nom tapé dans le champ (tests).
    #[cfg(test)]
    pub fn type_name(&mut self, name: &str) {
        self.name = name.to_string();
        self.name_edited = true;
    }

    /// Gabarit montré pour le préréglage `p` : le dernier retenu, sinon le sien (forme
    /// explicite, `{source}/export`).
    fn shown(&self, p: &Profile) -> String {
        self.folders
            .get(&p.id)
            .cloned()
            .unwrap_or_else(|| tri::export::folder_template(&p.folder))
    }

    /// Dossier dans le champ (tests).
    #[cfg(test)]
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Dossier tapé dans le champ (tests).
    #[cfg(test)]
    pub fn type_folder(&mut self, folder: &str) {
        self.input = folder.to_string();
        self.edited = true;
    }

    #[cfg(test)]
    /// Profil choisi (retenu pour la prochaine boîte).
    pub fn choice(&self) -> usize {
        self.choice
    }

    /// Image exportée choisie.
    #[cfg(test)]
    pub fn render(&self) -> Render {
        self.render
    }

    /// Les images à exporter.
    #[cfg(test)]
    pub fn images(&self) -> &[PathBuf] {
        &self.images
    }

    /// « JPEG tel quel » proposé.
    #[cfg(test)]
    pub fn lists_as_is(&self) -> bool {
        self.profiles.iter().any(Profile::is_as_is)
    }

    /// Case « sans recompression ».
    #[cfg(test)]
    pub fn passthrough(&self) -> bool {
        self.passthrough.0
    }
}

/// Ce qu'un export doit produire (images, profil, dossier, version, accentuation).
pub struct Order {
    /// Images.
    pub images: Vec<PathBuf>,
    /// Profil.
    pub profile: Profile,
    /// Dossier (celui du profil, ou un autre pour cette fois).
    pub folder: String,
    /// Version (recadrage), sinon l'image entière.
    pub cut: Option<tri::export::Cut>,
    /// Paramètres de l'accentuation de sortie.
    pub sharpening: tri::export::Sharpening,
    /// Rendu LibRaw (`[render]`), le même qu'à l'écran.
    pub render: tri::raw::RenderOptions,
    /// Suffixe du JPEG d'une paire exporté avec son RAW.
    pub pair_suffix: String,
    /// Métadonnées de création (jeu de la clé `iptc` du profil, #277).
    pub iptc: Option<tri::iptc::IptcSet>,
    /// Export d'un envoi : le plugin (`airdrop`) qui reçoit les fichiers écrits.
    pub send: Option<&'static str>,
}

/// Export en cours, dans un fil à part (darktable : plusieurs secondes par image).
pub struct Job {
    pub done: Arc<AtomicUsize>,
    pub total: usize,
    pub dest: PathBuf,
    pub profile: String,
    /// Version exportée (recadrage), sinon l'image entière.
    pub version: Option<String>,
    /// Export d'un envoi : le plugin qui reçoit les fichiers écrits ([`Order::send`]).
    pub send: Option<&'static str>,
    cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<Result<Report, DevelopError>>>,
}

/// Les logiciels d'un export ([`tri::export::Renderers`]) : chaque développement par le
/// sien, les photos selon `render`.
pub struct Tools {
    /// darktable, configuration à part de celle des rendus développés.
    pub darktable: Option<Darktable>,
    /// RapidRAW, fichiers de travail à part de ceux des rendus.
    pub rapidraw: Option<RapidRaw>,
    /// RawTherapee et ART (07/11/2026 : leurs développements partaient comme leur photo).
    pub profile_tools: Vec<tri::develop::ProfileTool>,
    /// Greycard, fichiers de travail à part de ceux des rendus (05/12/2026).
    pub greycard: Option<tri::develop::Greycard>,
    /// L'image exportée pour les photos (ce qu'on regarde).
    pub render: Render,
}

impl Job {
    /// Lance l'export avec `tools` ; `ctx` est redessiné à chaque fichier écrit.
    pub fn start(tools: Tools, order: Order, ctx: &egui::Context) -> Job {
        let Order {
            images,
            profile,
            folder,
            cut,
            sharpening,
            render,
            pair_suffix,
            iptc,
            send,
        } = order;
        // Dossier montré : celui de la première image (relatif : un par dossier d'images).
        let dest = images
            .first()
            .map(|first| tri::export::folder_for(&folder, first))
            .unwrap_or_default();
        let done = Arc::new(AtomicUsize::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let total = images.len();
        let name = profile_name(&profile);
        let version = cut.as_ref().map(|c| c.name.clone());
        let handle = {
            let (done, cancel, ctx) = (done.clone(), cancel.clone(), ctx.clone());
            std::thread::spawn(move || {
                let progress = |n: usize, _: usize, _: &Path| {
                    done.store(n, Ordering::Relaxed);
                    ctx.request_repaint();
                };
                // Le compteur `{n}` des noms suit l'ordre de la grille (#485).
                let req = tri::export::Request::new(&profile, &folder)
                    .order(&images)
                    .cut(cut.as_ref())
                    .sharpening(sharpening)
                    .render(render)
                    .iptc(iptc.as_ref());
                use tri::export::{Local, Renderer, Renderers};
                let local = match tools.render {
                    Render::Embedded => Local::Embedded,
                    _ => Local::LibRaw,
                };
                let tool = |engine: Engine| tools.profile_tools.iter().find(|t| t.engine == engine);
                let photos = match (tools.render, &tools.darktable, &tools.rapidraw) {
                    (Render::Developed(Engine::Darktable), Some(dt), _) => Renderer::Darktable(dt),
                    (Render::Developed(Engine::RapidRaw), _, Some(rr)) => Renderer::RapidRaw(rr),
                    (Render::Developed(e @ (Engine::RawTherapee | Engine::Art)), _, _)
                        if tool(e).is_some() =>
                    {
                        Renderer::Profile(tool(e).expect("vérifié"))
                    }
                    _ => Renderer::Local(local),
                };
                let embedded = matches!(photos, Renderer::Local(Local::Embedded));
                let batch = tri::export::Batch::new(&images, embedded);
                let renderers = tools.profile_tools.iter().fold(
                    Renderers::new(photos)
                        .darktable(tools.darktable.as_ref())
                        .rapidraw(tools.rapidraw.as_ref())
                        .greycard(tools.greycard.as_ref()),
                    |r, t| r.profile_tool(Some(t)),
                );
                let result =
                    tri::export::run(&batch, renderers, &req, &pair_suffix, &cancel, progress);
                ctx.request_repaint();
                result
            })
        };
        Job {
            done,
            total,
            dest,
            profile: name,
            version,
            send,
            cancel,
            handle: Some(handle),
        }
    }

    /// L'export fini, pour le rapport d'export ([`tri::export_log`]).
    pub fn entry(&self, result: &Result<Report, DevelopError>) -> tri::export_log::Entry {
        let entry = tri::export_log::Entry::now(&self.profile, self.version.as_deref(), self.total);
        match result {
            Ok(report) => entry.with_report(report),
            Err(DevelopError::Cancelled) => tri::export_log::Entry {
                stopped: Some(tri::export_log::Stop::Cancelled),
                ..entry
            },
            Err(e) => tri::export_log::Entry {
                stopped: Some(tri::export_log::Stop::Failed(e.to_string())),
                ..entry
            },
        }
    }

    /// Arrête darktable (les fichiers déjà écrits restent).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Résultat, une fois fini.
    pub fn finished(&mut self) -> Option<Result<Report, DevelopError>> {
        if !self.handle.as_ref()?.is_finished() {
            return None;
        }
        let handle = self.handle.take()?;
        Some(handle.join().unwrap_or_else(|_| {
            Err(DevelopError::Failed(
                tri::develop::Engine::Darktable,
                "export".into(),
            ))
        }))
    }
}

/// Ce que demande le rapport d'export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportAction {
    /// Montrer ce fichier (et donc son dossier) dans le gestionnaire de fichiers.
    Reveal(PathBuf),
    /// Effacer le journal.
    Clear,
    /// Fermer le rapport.
    Close,
}

/// « il y a 3 min » : âge d'un export, en secondes.
fn ago(seconds: u64) -> String {
    let n = |unit: u64| seconds / unit;
    match seconds {
        0..60 => t!("export-report-now"),
        60..3_600 => t!("export-report-minutes", n = n(60)),
        3_600..86_400 => t!("export-report-hours", n = n(3_600)),
        86_400..2_592_000 => t!("export-report-days", n = n(86_400)),
        2_592_000..31_536_000 => t!("export-report-months", n = n(2_592_000)),
        _ => t!("export-report-years", n = n(31_536_000)),
    }
}

/// Rapport d'export (`Ctrl+Maj+E`, idée de l'utilisateur du 20/10/2026) : les exports
/// terminés, les plus récents en haut, dans une liste à hauteur limitée ; pour chacun, le
/// préréglage, ce qui a été écrit, et ses dossiers (un clic les montre dans le
/// gestionnaire de fichiers) ; les fichiers et les échecs se déplient. `now` : secondes
/// depuis 1970.
pub fn report_dialog(
    ctx: &egui::Context,
    entries: &[tri::export_log::Entry],
    now: u64,
) -> Option<ReportAction> {
    let mut action = None;
    let size = ctx.content_rect().size();
    let at = ctx.content_rect().center() - egui::vec2(280.0, size.y * 0.3);
    let modal = crate::app::modal_at("export_report", at)
        .title(t!("export-report-title"))
        .show(ctx, |ui| {
            ui.set_width(560.0);
            ui.add_space(4.0);
            if entries.is_empty() {
                ui.weak(t!("export-report-empty"));
            }
            egui::ScrollArea::vertical()
                .max_height(size.y * 0.55)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, entry) in entries.iter().enumerate().rev() {
                        if i + 1 < entries.len() {
                            ui.separator();
                        }
                        if let Some(a) = report_entry(ui, i, entry, now) {
                            action = Some(a);
                        }
                    }
                });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Effacer la liste : petit balai à droite, loin de Fermer (retour du
                // 20/10/2026).
                if !entries.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let size = ui.text_style_height(&egui::TextStyle::Body) + 6.0;
                        let label = t!("export-report-clear");
                        let (rect, response) = crate::marks::icon_button(ui, size, &label, &label);
                        let color = ui.style().interact(&response).fg_stroke.color;
                        crate::marks::broom(ui.painter(), rect.shrink(size * 0.18), color);
                        if response.clicked() {
                            action = Some(ReportAction::Clear);
                        }
                    });
                }
            });
        });
    if modal.should_close() {
        action = Some(ReportAction::Close);
    }
    action
}

/// Un export du rapport ; `i` : son rang (identifiants des parties dépliables).
fn report_entry(
    ui: &mut egui::Ui,
    i: usize,
    entry: &tri::export_log::Entry,
    now: u64,
) -> Option<ReportAction> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.strong(&entry.preset);
        if let Some(version) = &entry.version {
            ui.label(t!("export-report-version", name = version.as_str()));
        }
        ui.weak(t!(
            "export-report-summary",
            written = entry.written.len(),
            total = entry.total
        ));
        if entry.passthrough > 0 {
            ui.weak(t!("export-report-passthrough", n = entry.passthrough));
        }
        ui.weak(ago(entry.age(now)));
    });
    match &entry.stopped {
        Some(tri::export_log::Stop::Cancelled) => {
            ui.weak(t!("export-cancelled"));
        }
        Some(tri::export_log::Stop::Failed(message)) => {
            ui.colored_label(ui.visuals().error_fg_color, message);
        }
        None => {}
    }
    for (dir, files) in entry.folders() {
        let first = files[0].clone();
        let link = ui
            .link(crate::files::tilde(&dir))
            .on_hover_text(crate::actions::Action::FileReveal.label());
        if link.clicked() {
            action = Some(ReportAction::Reveal(first));
        }
        egui::CollapsingHeader::new(t!("export-report-files", n = files.len()))
            .id_salt(("export_report_files", i, &dir))
            .show(ui, |ui| {
                for file in files {
                    let name = file
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    if ui
                        .link(name)
                        .on_hover_text(crate::actions::Action::FileReveal.label())
                        .clicked()
                    {
                        action = Some(ReportAction::Reveal(file.clone()));
                    }
                }
            });
    }
    if !entry.errors.is_empty() {
        let title = egui::RichText::new(t!("export-report-errors", n = entry.errors.len()))
            .color(ui.visuals().error_fg_color);
        egui::CollapsingHeader::new(title)
            .id_salt(("export_report_errors", i))
            .show(ui, |ui| {
                for (image, error) in &entry.errors {
                    let name = image
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    ui.label(format!("{name} : {error}"));
                }
            });
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::Source;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn what_is_exported_is_what_is_looked_at() {
        // Grille : darktable s'il est là, sinon LibRaw.
        let dt = Some(Engine::Darktable);
        assert_eq!(Render::of(None, dt), Render::Developed(Engine::Darktable));
        assert_eq!(Render::of(None, None), Render::LibRaw);
        // Plein écran : la source affichée.
        assert_eq!(Render::of(Some(Source::Embedded), dt), Render::Embedded);
        assert_eq!(Render::of(Some(Source::Raw), dt), Render::LibRaw);
        assert_eq!(
            Render::of(Some(Source::Developed), dt),
            Render::Developed(Engine::Darktable)
        );
        assert_eq!(
            Render::of(None, Some(Engine::RapidRaw)),
            Render::Developed(Engine::RapidRaw)
        );
        assert_eq!(Render::of(Some(Source::Developed), None), Render::LibRaw);
        // « JPEG tel quel » (`applies_to = "flat"`) : seulement pour des images développées.
        let raw = [PathBuf::from("a/DSCF1.RAF")];
        let jpeg = [PathBuf::from("a/DSCF1.JPG")];
        assert!(!exports_flat(Render::LibRaw, &raw));
        assert!(!exports_flat(Render::Developed(Engine::Darktable), &raw));
        assert!(exports_flat(Render::Embedded, &raw));
        assert!(exports_flat(Render::LibRaw, &jpeg));
        let settings = tri::export::ExportSettings::default();
        let dialog = |render, images: &[PathBuf]| {
            ExportDialog::new(images, &settings, None, true, render, Pos2::ZERO)
        };
        assert!(!dialog(Render::Developed(Engine::Darktable), &raw).lists_as_is());
        assert!(dialog(Render::Embedded, &raw).lists_as_is());
    }

    #[test]
    fn the_development_of_a_jpeg_is_a_render_not_a_copy() {
        // Retour du 29/12/2026 : un JPEG développé dans darktable partait tel quel, en
        // couleur. Son développement est un rendu : annoncé comme tel, sans « JPEG tel
        // quel ».
        crate::i18n::ensure();
        let photo = PathBuf::from("jpeg-developed/DSCF7.JPG");
        let development = tri::developments::Development {
            engine: Engine::Darktable,
            copy: tri::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: PathBuf::from("jpeg-developed/DSCF7.JPG.xmp"),
        };
        tri::developments::set_for(&photo, std::slice::from_ref(&development));
        let render = Render::Developed(Engine::Darktable);
        let images = [development.path()];
        assert!(!exports_flat(render, &images));
        let settings = tri::export::ExportSettings::default();
        let dialog = ExportDialog::new(&images, &settings, None, true, render, Pos2::ZERO);
        assert!(!dialog.lists_as_is());
        assert_eq!(dialog.contents(), t!("export-contents-developments", n = 1));
        // La photo elle-même reste une image déjà développée.
        let dialog = ExportDialog::new(
            std::slice::from_ref(&photo),
            &settings,
            None,
            true,
            render,
            Pos2::ZERO,
        );
        assert!(dialog.lists_as_is());
        tri::developments::set_for(&photo, &[]);
    }

    #[test]
    fn output_sharpening_can_be_switched_off_for_an_export() {
        // Retour du 30/12/2026 : accentuation déjà faite dans darktable ; une case la
        // coupe pour tout l'export. Elle n'existe que si quelque chose serait accentué.
        use tri::export::Sharpen;
        crate::i18n::ensure();
        let images = [PathBuf::from("a/DSCF1.RAF")];
        let settings = tri::export::ExportSettings::default();
        // Préréglage `id`, case cochée ou non : la case est-elle montrée, et ce qui part
        // (accentuation du préréglage envoyé, choix rendu).
        let start = |id: &str, on: bool| {
            let mut dialog =
                ExportDialog::new(&images, &settings, None, true, Render::LibRaw, Pos2::ZERO);
            dialog.choose(id);
            dialog.check_sharpen(on);
            type State = (ExportDialog, Option<(Sharpen, bool)>);
            let mut h = egui_kittest::Harness::builder()
                .with_size(egui::vec2(700.0, 500.0))
                .with_accessibility_check(false)
                .build_ui_state(
                    |ui, state: &mut State| {
                        if let Outcome::Start {
                            profile, sharpen, ..
                        } = state.0.show(ui.ctx())
                        {
                            state.1 = Some((profile.sharpen, sharpen));
                        }
                    },
                    (dialog, None),
                );
            h.run_steps(2);
            let shown = h.query_by_label(&t!("export-sharpen")).is_some();
            h.key_press(egui::Key::Enter);
            h.run_steps(2);
            (shown, h.state().1.expect("export demandé"))
        };
        // « Web » accentue pour l'écran : case proposée.
        assert_eq!(start("web", true), (true, (Sharpen::Screen, true)));
        // Décochée : le préréglage part sans accentuation, et le choix est rendu (les
        // versions le suivent).
        assert_eq!(start("web", false), (true, (Sharpen::None, false)));
        // « Retouche » n'accentue pas : pas de case, et rien à retenir de ce côté.
        assert_eq!(start("edit", true), (false, (Sharpen::None, true)));
    }

    #[test]
    fn arrows_change_the_preset_only_on_the_list() {
        crate::i18n::ensure();
        let images = [PathBuf::from("a/DSCF1.RAF")];
        let settings = tri::export::ExportSettings::default();
        let dialog = ExportDialog::new(&images, &settings, None, true, Render::LibRaw, Pos2::ZERO);
        let mut h = egui_kittest::Harness::builder()
            .with_size(egui::vec2(700.0, 500.0))
            .with_accessibility_check(false)
            .build_ui_state(
                |ui, d: &mut ExportDialog| {
                    d.show(ui.ctx());
                },
                dialog,
            );
        h.run_steps(3);
        let start = h.state().choice;
        assert!(h.state().profiles.len() > 1, "au moins deux préréglages");
        // Sur la liste : la flèche change de préréglage, la liste garde le clavier.
        let key = if start == 0 {
            Key::ArrowDown
        } else {
            Key::ArrowUp
        };
        h.key_press(key);
        h.run_steps(2);
        let moved = h.state().choice;
        assert_ne!(moved, start);
        let combo = h.state().combo;
        assert_eq!(
            h.ctx.memory(|m| m.focused()),
            combo,
            "clavier resté à la liste"
        );
        // Tab : le dossier ; les flèches n'y changent plus le préréglage.
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(destination_field_id()));
        h.key_press(Key::ArrowUp);
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(
            h.state().choice,
            moved,
            "préréglage inchangé depuis le dossier"
        );
    }

    #[test]
    fn metadata_follow_the_preset_and_can_be_changed_for_this_time() {
        // 25/11/2026 : une liste « Métadonnées » réglée sur celle du préréglage : telles
        // quelles, un jeu de création, ou toutes retirées.
        crate::i18n::ensure();
        let images = [PathBuf::from("a/DSCF1.RAF")];
        let mut settings = tri::export::ExportSettings::default();
        for p in &mut settings.profiles.0 {
            p.metadata = "mine".into();
        }
        let dialog = ExportDialog::new(&images, &settings, None, true, Render::LibRaw, Pos2::ZERO)
            .with_metadata_sets(vec![("mine".into(), "Mes métadonnées".into())]);
        // L'état : la boîte, et les métadonnées du préréglage parti.
        let mut h = egui_kittest::Harness::builder()
            .with_size(egui::vec2(700.0, 500.0))
            .with_accessibility_check(false)
            .build_ui_state(
                |ui, (d, sent): &mut (ExportDialog, Option<String>)| {
                    if let Outcome::Start { profile, .. } = d.show(ui.ctx()) {
                        *sent = Some(profile.metadata.clone());
                    }
                },
                (dialog, None),
            );
        h.run_steps(3);
        assert_eq!(h.state().0.metadata.0, "mine", "celui du préréglage");
        assert!(
            h.query_by_label(&t!("export-metadata")).is_some(),
            "la liste"
        );
        // Pour cette fois : toutes retirées ; le préréglage parti les emporte.
        h.state_mut().0.metadata.0 = tri::export::STRIP.into();
        h.run_steps(2);
        h.get_by_label(&t!("export-button")).click();
        h.run_steps(2);
        assert_eq!(h.state().1.as_deref(), Some(tri::export::STRIP));
    }
}
