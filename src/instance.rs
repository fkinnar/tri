//! Une instance de `tri` par dossier de données (10/12/2026, idée de l'utilisateur) : deux
//! `tri` ouverts sur la même machine partagent par défaut leur configuration et leur
//! dossier de données (index SQLite, état de la fenêtre, favoris, journal). Rien ne
//! l'interdit, mais l'index se bloque quand les deux écrivent (« database is locked ») et
//! le dernier qui enregistre l'emporte ailleurs : le second le sait et le dit.
//!
//! Un **verrou du système** sur `tri.lock` du dossier de données (`File::try_lock`), tenu
//! tant que l'instance tourne : libéré par le système à la fermeture comme à un plantage,
//! jamais de verrou fantôme à nettoyer. Voir `doc/en/instance.md`.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

/// Nom du fichier verrou, dans le dossier de données.
pub const LOCK_FILE: &str = "tri.lock";

/// Ce que dit le dossier de données au lancement.
#[derive(Debug)]
pub enum Claim {
    /// Seule instance sur ce dossier : le verrou est tenu tant que la valeur vit.
    Alone(File),
    /// Une autre instance l'utilise déjà.
    Shared,
    /// Verrou impossible (dossier en lecture seule, système sans verrous…) : on ne sait
    /// pas, rien n'est dit.
    Unknown,
}

impl Claim {
    /// Vrai si une autre instance utilise déjà ce dossier de données.
    pub fn is_shared(&self) -> bool {
        matches!(self, Claim::Shared)
    }
}

/// Prend le dossier de données `dir` pour cette instance (le crée au besoin).
pub fn claim(dir: &Path) -> Claim {
    if std::fs::create_dir_all(dir).is_err() {
        return Claim::Unknown;
    }
    let Ok(file) = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(LOCK_FILE))
    else {
        return Claim::Unknown;
    };
    match file.try_lock() {
        Ok(()) => Claim::Alone(file),
        Err(TryLockError::WouldBlock) => Claim::Shared,
        Err(TryLockError::Error(_)) => Claim::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_instance_on_the_same_data_sees_it_and_the_first_one_frees_it() {
        let dir = tempfile::tempdir().unwrap();
        let first = claim(dir.path());
        assert!(matches!(first, Claim::Alone(_)), "{first:?}");
        assert!(claim(dir.path()).is_shared(), "le second le voit");
        // Un autre dossier de données : chacun le sien, rien à dire.
        let other = tempfile::tempdir().unwrap();
        assert!(!claim(other.path()).is_shared());
        // Le premier fermé (ou planté) : libre, sans rien à nettoyer.
        drop(first);
        assert!(matches!(claim(dir.path()), Claim::Alone(_)));
    }
}
