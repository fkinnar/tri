//! Interface graphique de tri.
//!
//! ```text
//! tri-gui [<dossier>|<image>] [--focus] [--cache <dossier du cache>] [--config <fichier>]
//!         [--label <texte>]
//! ```
//!
//! Sans dossier, l'interface s'ouvre sur le panneau des dossiers ; une image s'ouvre en
//! plein écran, dans son dossier (#250), en mode concentration si `[gui] image_focus`
//! (défaut) ; `--focus` force le mode concentration dans tous les cas (`tri` en
//! visionneuse par défaut, 31/10/2026).
//!
//! Réglages : fichier de configuration (`--config`, sinon l'emplacement par défaut, voir
//! `tri::settings` et `doc/config.example.toml`) ; `--cache` l'emporte sur lui.
//!
//! Variables de développement : `TRI_GUI_SCREENSHOT=<fichier.png>` (capture de la fenêtre
//! une fois les vignettes prêtes, puis fermeture), `TRI_GUI_SELECT=<n>` (image
//! sélectionnée au démarrage) et `TRI_GUI_ACTIONS=<id>,<id>...` (actions exécutées au
//! démarrage, ex. `core.app.help`).

// Windows, en release : application graphique, sans fenêtre de console derrière elle
// (paquet .msi, 21/10/2026). En debug, la console garde les messages.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// Texte traduit (voir `tri::t!`), catalogues de l'interface compris : ils sont ajoutés à
/// la première utilisation (tests unitaires compris, sans passer par `main`).
macro_rules! t {
    ($($arg:tt)*) => {{
        $crate::i18n::ensure();
        tri::t!($($arg)*)
    }};
}

mod actions;
mod adjust_view;
mod app;
mod bg_read;
mod cache_panel;
mod categories;
mod cheatsheet;
mod compare;
mod compute_tasks;
mod crash;
mod crop;
mod dates_dialog;
mod develop_batch;
mod display;
mod export;
mod files;
mod fine_slider;
mod fonts;
mod grid;
mod grid_read;
mod grid_render;
mod histogram;
mod i18n;
mod iptc_dialog;
mod loader;
mod locate_dialog;
mod log_view;
mod markdown;
mod marks;
mod menu_groups;
mod meta;
mod native_dialog;
mod note_writes;
mod offline_return;
mod offload;
mod offload_picker;
mod open_dialog;
mod pairs_dialog;
mod palette;
mod palette_view;
mod path_field;
mod position_bar;
mod rename_batch;
mod reset_dialog;
mod settings;
mod settings_window;
mod stacks;
mod state;
mod sync_dialog;
mod textures;
mod trace;
mod versions_compare;
mod view;

use std::path::PathBuf;

fn main() -> eframe::Result {
    trace::trace(|| "démarrage".into());
    let mut args = std::env::args_os().skip(1);
    let (mut dir, mut cache, mut config, mut focus) = (None, None, None, false);
    let mut label: Option<String> = None;
    while let Some(arg) = args.next() {
        if arg == "--focus" {
            focus = true;
        } else if arg == "--cache" {
            cache = args.next().map(PathBuf::from);
        } else if arg == "--config" {
            config = args.next().map(PathBuf::from);
        } else if arg == "--label" {
            // Distinguer deux `tri` lancés sur la même machine (10/12/2026) : titre de
            // la fenêtre et pastille colorée à côté du logo.
            label = args
                .next()
                .map(|l| l.to_string_lossy().trim().to_string())
                .filter(|l| !l.is_empty());
        } else {
            dir = Some(PathBuf::from(arg));
        }
    }
    // Langue du système pour les messages de lecture de la configuration, puis celle
    // qu'elle choisit.
    i18n::init(tri::i18n::LanguageSetting::Auto);
    let loaded = tri::settings::load::<settings::AppSettings>(config.as_deref());
    i18n::init(loaded.settings.i18n.language);
    trace::trace(|| "configuration lue".into());
    if let Some(warning) = &loaded.warning {
        eprintln!("{}", tri::t!("warning-prefix", message = warning));
    }
    let loaded_warning = loaded.warning.clone();
    let mut settings = loaded.settings;
    // Journal des plantages, dans le dossier de données (voir `crash.rs`).
    // Repli de la mémoire des notes pour les dossiers en lecture seule (issue n° 368).
    tri::reconcile::set_data_dir(settings.engine().data_dir());
    tri::places::set_cloud_folders(&settings.engine().places);
    tri::xmp::set_rules(settings.engine().xmp.rules());
    tri::media::set_check_threads(settings.gui.folders.sidecar_check_threads);
    // Journal de l'application (issue n° 398), avec les plantages (voir `crash.rs`).
    if let Some(data) = settings.engine().data_dir() {
        tri::log::init(data, settings.engine().log.clone());
    }
    crash::install();
    if let Some(warning) = &loaded_warning {
        tri::log::warning("settings", warning, "");
    }
    // Un autre `tri` sur le même dossier de données (10/12/2026) : on continue, en le
    // disant ; le verrou vit avec l'application.
    let instance = settings
        .engine()
        .data_dir()
        .map(|data| tri::instance::claim(&data));
    if let Some(data) = settings.engine().data_dir()
        && instance
            .as_ref()
            .is_some_and(tri::instance::Claim::is_shared)
    {
        tri::log::warning(
            "instance",
            &tri::t!("instance-shared", dir = data.display().to_string()),
            "",
        );
    }
    if cache.is_some() {
        settings.cache.dir = cache;
    }
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(app::window_title(label.as_deref()))
        // Wayland : relie la fenêtre au fichier `tri.desktop` (icône, nom).
        .with_app_id("tri")
        .with_icon(app::window_icon())
        .with_inner_size(settings.gui.window);
    // Fenêtre du lancement précédent (issue n° 58) : taille, position, agrandie.
    if settings.gui.remember_display
        && let Some(data) = settings.engine().data_dir()
        && let Some(window) = state::load(&data).window
    {
        viewport = state::restore_window(viewport, &window);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    trace::trace(|| "ouverture de la fenêtre".into());
    eframe::run_native(
        "tri",
        options,
        Box::new(move |cc| {
            trace::trace(|| "fenêtre ouverte".into());
            // Une erreur de la carte graphique (mémoire pleine, 07/11/2026) : consignée et
            // dite, sans arrêter le programme comme le gestionnaire de wgpu par défaut.
            if let Some(render) = &cc.wgpu_render_state {
                render.device.on_uncaptured_error(std::sync::Arc::new(
                    move |e: eframe::wgpu::Error| {
                        crash::gpu_error(&e.to_string());
                    },
                ));
            }
            settings.gui.theme.apply(&cc.egui_ctx, &settings.gui.colors);
            // Les flèches des noms de touches, d'une police du système (06/11/2026).
            fonts::install(
                &cc.egui_ctx,
                &settings.gui.arrow_font,
                settings.gui.arrow_font_scale,
            );
            // Fichier de la fenêtre de réglages : celui lu, sinon celui demandé ou
            // l'emplacement par défaut (créé au premier changement).
            let path = loaded.path.or(config).or_else(tri::settings::default_path);
            Ok(Box::new(
                app::TriApp::new(dir, settings, loaded.warning)
                    .with_config(path)
                    .with_focus(focus)
                    .with_label(label)
                    .with_instance(instance),
            ))
        }),
    )
}
