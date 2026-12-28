//! Moteur de `tri`, visionneuse RAW pour le tri de photos.
//!
//! - [`media`] : parcours de dossier, classification RAW / image plate ;
//! - [`adjust`] : réglages de visualisation (exposition, balance, noir et blanc), harmonisation ;
//! - [`bitmap`] : type d'image RGB8 commun ;
//! - [`cache`] : cache persistant des vignettes et aperçus ;
//! - [`colour`] : gestion des couleurs (espace de travail, profils des sources) ;
//! - [`flat`] : décodage des images plates (JPEG, PNG, TIFF, WebP, HEIF) ;
//! - [`jpeg`] : décodage / encodage JPEG rapides (libjpeg-turbo, repli pur Rust) ;
//! - [`exposure`] : histogrammes sur les vraies données, pixels saturés / bouchés, masque ;
//! - [`filter`] : filtres sur la liste des images à afficher ;
//! - [`folder`] : dossier ouvert (images, notes, liste filtrée) ;
//! - [`raw`] : lecture et développement des RAW via LibRaw ;
//! - [`preview`] : calcul des vignettes, aperçus et rendus 1:1 ;
//! - [`scheduler`] : file de travail en tâche de fond, priorités, progression ;
//! - [`compute`] : calculs choisis sur un dossier (aperçus, histogrammes, palettes…) ;
//! - [`settings`] : fichier de configuration (TOML), emplacement et lecture ;
//! - [`xmp`] : notes de tri (étoiles, couleurs, accepté / rejeté) dans les sidecars XMP ;
//! - [`metadata`] : métadonnées de prise de vue (LibRaw, EXIF), lignes à afficher ;
//! - [`notes`] : notes d'un dossier en mémoire, modification, filtres sur les notes ;
//! - [`offload`] : déchargement d'une carte vers un dossier local (copie vérifiée) ;
//! - [`offline`] : dossiers disponibles hors ligne (lus dans l'index quand leur disque manque) ;
//! - [`journal`] : notes posées hors ligne, rejouées au retour du disque ;
//! - [`log`] : journal de l'application (`tri.log`), erreurs avec leur détail ;
//! - [`places`] : emplacements (volumes montés, dossier personnel, racine) et sous-dossiers.
//!
//! Le moteur ne dépend d'aucune bibliothèque d'affichage. Voir `doc/en/README.md`.

#![warn(missing_docs)]

pub mod adjust;
pub mod bitmap;
pub mod cache;
pub mod colour;
pub mod commands;
pub mod compute;
pub mod config_edit;
pub mod develop;
pub mod developments;
pub mod embedded;
pub mod export;
pub mod export_log;
pub mod exposure;
pub mod files;
pub mod filter;
pub mod flat;
pub mod folder;
pub mod fuzzy;
pub mod gcd;
pub mod history;
pub mod i18n;
pub mod index;
pub mod instance;
pub mod io_watch;
pub mod iptc;
pub mod journal;
pub mod jpeg;
#[cfg(target_os = "linux")]
mod keyring;
pub mod light;
pub mod locate;
pub mod log;
pub mod media;
pub mod metadata;
pub mod naming;
pub mod neighbourhood;
pub mod notes;
pub mod offline;
pub mod offload;
pub mod overlay;
pub mod pairs;
pub mod palette;
pub mod places;
pub mod pp3;
pub mod preview;
pub mod process;
pub mod purge;
pub mod raw;
pub mod reconcile;
pub mod remote;
pub mod reset;
pub mod roots;
pub mod rrdata;
pub mod scheduler;
pub mod selection;
pub mod send;
pub mod servers;
pub mod settings;
pub mod sharpness;
pub mod sidecars;
pub mod similarity;
pub mod sort;
pub mod store;
pub mod strip;
pub mod sync_notes;
pub mod update;
pub mod versions;
pub mod watch;
pub mod xmp;
