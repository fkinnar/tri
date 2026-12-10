//! Envoi d'images vers une destination : plugins d'envoi (idée de l'utilisateur, « après
//! la V1 », avancée au 19/10/2026 pour éprouver l'architecture des plugins).
//!
//! Un trait ([`Sender`]) et une liste ([`senders`]) : chaque plugin est écrit en Rust et
//! compilé avec `tri`, comme décidé pour les plugins (pas de `libloading` tant qu'aucun
//! plugin externe n'existe). Son action porte l'identifiant `plugin.<nom>.send`, dans
//! l'espace de noms réservé aux plugins. Le premier : **AirDrop** (macOS) ; puis
//! **Photos** (macOS, 10/12/2026). Ce qui n'est pas un JPEG passe d'abord par l'export
//! (même code que l'export sur disque) : un plugin ne reçoit que des fichiers prêts. Voir
//! `doc/en/send.md`.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::export::Format;

/// Un plugin d'envoi.
pub trait Sender: Send + Sync {
    /// Nom court, dans l'identifiant de son action (`plugin.<nom>.send`).
    fn id(&self) -> &'static str;
    /// Identifiant de son action dans l'interface (`plugin.<id>.send`).
    fn action(&self) -> &'static str;
    /// Nom affiché.
    fn name(&self) -> String;
    /// Vrai si l'envoi est possible sur cette machine (AirDrop : macOS seulement).
    fn available(&self) -> bool;
    /// Envoie `files`. Peut ouvrir une fenêtre du système (AirDrop : choix du
    /// destinataire) et rendre la main avant la fin de l'envoi.
    fn send(&self, files: &[PathBuf]) -> Result<(), String>;
    /// Vrai si `path` part tel quel ; sinon il est d'abord exporté avec le préréglage des
    /// envois, au format `format`. Par défaut : un fichier déjà à ce format, pas un
    /// développement (retour du 30/11/2026 : un RAF envoyé tel quel était illisible ;
    /// 10/12/2026 : envoi en HEIC, un JPEG est converti).
    fn as_is(&self, path: &Path, format: Format) -> bool {
        is_already(path, format)
    }
}

/// Vrai pour un fichier déjà au format `format` (extension, sans tenir compte de la
/// casse), qui n'est pas un développement.
pub fn is_already(path: &Path, format: Format) -> bool {
    let extensions: &[&str] = match format {
        Format::Jpeg => &["jpg", "jpeg"],
        Format::Heic => &["heic", "heif"],
        Format::Tiff => &["tif", "tiff"],
        Format::Png => &["png"],
    };
    !crate::media::is_development(path)
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// AirDrop, par la feuille de partage de macOS (`NSSharingService`) : le système montre
/// les appareils à portée, l'utilisateur choisit, l'envoi se fait en fond. À appeler sur
/// le fil principal de l'application (celui de l'interface).
pub struct AirDrop;

impl Sender for AirDrop {
    fn id(&self) -> &'static str {
        "airdrop"
    }

    fn action(&self) -> &'static str {
        "plugin.airdrop.send"
    }

    fn name(&self) -> String {
        "AirDrop".into()
    }

    fn available(&self) -> bool {
        cfg!(target_os = "macos")
    }

    fn send(&self, files: &[PathBuf]) -> Result<(), String> {
        if files.is_empty() {
            return Err(crate::t!("send-nothing"));
        }
        airdrop(files)
    }
}

#[cfg(target_os = "macos")]
fn airdrop(files: &[PathBuf]) -> Result<(), String> {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSSharingService, NSSharingServiceNameSendViaAirDrop};
    use objc2_foundation::{NSArray, NSString, NSURL};
    // La feuille de partage est de l'interface AppKit : fil principal obligatoire.
    if MainThreadMarker::new().is_none() {
        return Err(crate::t!("send-main-thread"));
    }
    let urls: Vec<Retained<NSURL>> = files
        .iter()
        .map(|file| {
            let absolute = std::path::absolute(file).unwrap_or_else(|_| file.clone());
            NSURL::fileURLWithPath(&NSString::from_str(&absolute.to_string_lossy()))
        })
        .collect();
    let items = NSArray::from_retained_slice(&urls);
    // SAFETY : `NSArray<NSURL>` et `NSArray` (d'objets quelconques) sont le même objet
    // Objective-C ; le paramètre générique n'existe que côté Rust. Les éléments (NSURL)
    // sont des objets que la feuille de partage accepte (NSPasteboardWriting).
    let items: &NSArray = unsafe { &*(Retained::as_ptr(&items) as *const NSArray) };
    // SAFETY : constante du système, initialisée par AppKit.
    let name = unsafe { NSSharingServiceNameSendViaAirDrop };
    let service = NSSharingService::sharingServiceNamed(name)
        .ok_or_else(|| crate::t!("send-unavailable", name = "AirDrop"))?;
    // SAFETY : `items` est un tableau de NSURL (voir plus haut).
    unsafe {
        if !service.canPerformWithItems(Some(items)) {
            return Err(crate::t!("send-refused", name = "AirDrop"));
        }
        service.performWithItems(items);
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn airdrop(_files: &[PathBuf]) -> Result<(), String> {
    Err(crate::t!("send-unavailable", name = "AirDrop"))
}

/// Photos (macOS, demandé le 10/12/2026) : les fichiers sont ouverts avec l'application
/// Photos (`open -b com.apple.Photos`), qui les importe dans la photothèque ouverte. Pas
/// de PhotoKit ici (autorisation d'accès à la photothèque, #543) : Photos fait l'import
/// lui-même, comme un glisser-déposer. Il copie les fichiers dans sa photothèque (réglage
/// par défaut de Photos « Copier les éléments dans la photothèque »).
pub struct Photos;

/// Identifiant de l'application Photos.
const PHOTOS_BUNDLE: &str = "com.apple.Photos";

impl Sender for Photos {
    fn id(&self) -> &'static str {
        "photos"
    }

    fn action(&self) -> &'static str {
        "plugin.photos.send"
    }

    fn name(&self) -> String {
        "Photos".into()
    }

    fn available(&self) -> bool {
        cfg!(target_os = "macos") && Path::new("/System/Applications/Photos.app").is_dir()
    }

    fn send(&self, files: &[PathBuf]) -> Result<(), String> {
        if files.is_empty() {
            return Err(crate::t!("send-nothing"));
        }
        if !self.available() {
            return Err(crate::t!("send-unavailable", name = self.name()));
        }
        let status = photos_command(files).status().map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(crate::t!("send-refused", name = self.name()))
        }
    }
}

/// La commande qui confie `files` à Photos. Chemins absolus : ils commencent par `/`,
/// jamais lus comme une option de `open`.
fn photos_command(files: &[PathBuf]) -> Command {
    let mut command = Command::new("/usr/bin/open");
    command.arg("-b").arg(PHOTOS_BUNDLE);
    for file in files {
        command.arg(std::path::absolute(file).unwrap_or_else(|_| file.clone()));
    }
    command
}

/// Les plugins d'envoi, disponibles ou non sur cette machine.
pub fn senders() -> Vec<Box<dyn Sender>> {
    vec![Box::new(AirDrop), Box::new(Photos)]
}

/// Le plugin de nom `id`.
pub fn sender(id: &str) -> Option<Box<dyn Sender>> {
    senders().into_iter().find(|s| s.id() == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airdrop_is_listed_and_refuses_an_empty_list() {
        let airdrop = sender("airdrop").expect("listé");
        assert_eq!(airdrop.name(), "AirDrop");
        assert_eq!(airdrop.available(), cfg!(target_os = "macos"));
        assert!(airdrop.send(&[]).is_err());
        assert!(sender("pigeon").is_none());
    }

    #[test]
    fn each_sender_has_its_own_action_in_the_plugin_namespace() {
        let all = senders();
        for s in &all {
            assert_eq!(s.action(), format!("plugin.{}.send", s.id()));
        }
        let mut ids: Vec<_> = all.iter().map(|s| s.id()).collect();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
    }

    #[test]
    fn only_files_already_in_the_sending_format_leave_as_they_are() {
        for s in senders() {
            assert!(s.as_is(Path::new("/x/DSCF0001.JPG"), Format::Jpeg));
            assert!(s.as_is(Path::new("/x/a.jpeg"), Format::Jpeg));
            assert!(!s.as_is(Path::new("/x/DSCF0001.RAF"), Format::Jpeg));
            assert!(!s.as_is(Path::new("/x/a.tif"), Format::Jpeg));
            assert!(!s.as_is(Path::new("/x/a.png"), Format::Jpeg));
            // Envoi en HEIC : un HEIC d'iPhone part tel quel, un JPEG est converti.
            assert!(s.as_is(Path::new("/x/IMG_0001.HEIC"), Format::Heic));
            assert!(!s.as_is(Path::new("/x/DSCF0001.JPG"), Format::Heic));
        }
    }

    /// Photos : la commande seulement (jamais lancée par les tests, qui ne touchent pas à
    /// la vraie photothèque).
    #[test]
    fn photos_opens_the_files_with_the_photos_application() {
        let command = photos_command(&[PathBuf::from("/x/a.jpg"), PathBuf::from("-b.jpg")]);
        assert_eq!(command.get_program(), "/usr/bin/open");
        let args: Vec<_> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        // Chemins absolus (sous Windows, avec la lettre du lecteur courant).
        let absolute = |p: &str| {
            std::path::absolute(p)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        };
        assert_eq!(args[..2], ["-b", "com.apple.Photos"]);
        assert_eq!(args[2], absolute("/x/a.jpg"));
        assert_eq!(args[3], absolute("-b.jpg"));
        assert!(
            !args[3].starts_with('-'),
            "jamais lu comme une option : {args:?}"
        );
        let photos = sender("photos").expect("listé");
        assert_eq!(photos.name(), "Photos");
        assert!(photos.send(&[]).is_err());
        if !cfg!(target_os = "macos") {
            assert!(!photos.available());
        }
    }

    /// Hors du fil principal (les tests tournent dans des fils à part) : refusé
    /// proprement, sans ouvrir de fenêtre ni planter.
    #[test]
    #[cfg(target_os = "macos")]
    fn airdrop_refuses_outside_the_main_thread() {
        let err = AirDrop.send(&[PathBuf::from("/tmp/x.jpg")]).unwrap_err();
        assert_eq!(err, crate::t!("send-main-thread"));
    }
}
