//! Formats de sidecars de notes (31/10/2026, demandé par l'utilisateur) : les notes
//! d'une photo vont dans **tous les sidecars que l'on connaît** pour elle, chaque logiciel
//! lisant le sien. Un format = un `trait` ([`Format`]) et une liste ([`formats`]) : le XMP
//! ([`crate::xmp`], lu par darktable, Lightroom, Capture One, digiKam…) et le `.rrdata` de
//! RapidRAW ([`crate::rrdata`]) ; un prochain logiciel à sidecar propre (RawTherapee,
//! `.pp3`) s'ajoute ici, avec sa section de réglages. Voir `doc/en/sidecars.md`.
//!
//! Un sidecar **existant** est toujours écrit. Un sidecar **manquant** est créé selon la
//! section `[sidecars.<logiciel>]` ([`Create`]) : jamais, toujours, ou (`auto`) quand le
//! logiciel est installé ou que le dossier en contient déjà. Le XMP est toujours créé
//! (convention `[xmp] sidecar`). À la demande, [`crate::notes::NoteBook::generate`] crée
//! ceux d'un logiciel pour des images choisies (`tri --sidecars`).

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::develop::Engine;
use crate::xmp::{Convention, Notes, SidecarIndex};

/// Un format de sidecar de notes.
pub trait Format: Send + Sync {
    /// Identifiant (`"xmp"`, `"rrdata"`), nom de la ligne de commande.
    fn id(&self) -> &'static str;
    /// Logiciel qui le lit, s'il n'y en a qu'un (le XMP est partagé par plusieurs).
    fn engine(&self) -> Option<Engine>;
    /// Vrai si `sidecar` est de ce format (d'après son nom).
    fn owns(&self, sidecar: &Path) -> bool;
    /// Sidecar existant de ce format pour la photo `image`, d'après l'index du dossier.
    fn existing(&self, image: &Path, index: &SidecarIndex) -> Option<PathBuf>;
    /// Où créer le sidecar de `image` quand il manque.
    fn new_path(&self, image: &Path, convention: Convention) -> PathBuf;
    /// Sidecars existants de ce format pour `image` : [`Format::existing`], ou tous pour un
    /// format qui peut en avoir plusieurs (le XMP, sous ses deux noms).
    fn existing_all(&self, image: &Path, index: &SidecarIndex) -> Vec<PathBuf> {
        self.existing(image, index).into_iter().collect()
    }
    /// Sidecars que la convention `convention` attend pour `image` (le XMP « les deux » :
    /// deux) ; un manquant est créé à la demande ([`crate::notes::NoteBook::generate`]).
    fn wanted(&self, image: &Path, convention: Convention) -> Vec<PathBuf> {
        vec![self.new_path(image, convention)]
    }
    /// Les notes du sidecar `sidecar`.
    fn read(&self, sidecar: &Path) -> Result<Notes, String>;
    /// Écrit `notes` dans le sidecar existant `sidecar`, le reste gardé ; vrai si le
    /// fichier a changé.
    fn write(&self, sidecar: &Path, notes: &Notes) -> Result<bool, String>;
    /// Crée le sidecar `sidecar` avec `notes` (rien d'autre dedans).
    fn create(&self, sidecar: &Path, notes: &Notes) -> Result<(), String>;
}

/// Les sidecars XMP (`IMG.RAF.xmp` ou `IMG.xmp`).
pub struct Xmp;

impl Format for Xmp {
    fn id(&self) -> &'static str {
        "xmp"
    }
    fn engine(&self) -> Option<Engine> {
        None
    }
    fn owns(&self, sidecar: &Path) -> bool {
        sidecar
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("xmp"))
    }
    fn existing(&self, image: &Path, index: &SidecarIndex) -> Option<PathBuf> {
        index.existing_sidecar(image)
    }
    fn new_path(&self, image: &Path, convention: Convention) -> PathBuf {
        convention.sidecar(image)
    }
    fn existing_all(&self, image: &Path, index: &SidecarIndex) -> Vec<PathBuf> {
        index.sidecars(image)
    }
    fn wanted(&self, image: &Path, convention: Convention) -> Vec<PathBuf> {
        convention.sidecars(image)
    }
    fn read(&self, sidecar: &Path) -> Result<Notes, String> {
        crate::xmp::read_sidecar(sidecar).map_err(|e| e.to_string())
    }
    fn write(&self, sidecar: &Path, notes: &Notes) -> Result<bool, String> {
        crate::xmp::write_sidecar(sidecar, notes).map_err(|e| e.to_string())
    }
    fn create(&self, sidecar: &Path, notes: &Notes) -> Result<(), String> {
        crate::xmp::write_sidecar(sidecar, notes)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Les sidecars de RapidRAW (`IMG.RAF.rrdata`).
pub struct Rrdata;

impl Format for Rrdata {
    fn id(&self) -> &'static str {
        "rrdata"
    }
    fn engine(&self) -> Option<Engine> {
        Some(Engine::RapidRaw)
    }
    fn owns(&self, sidecar: &Path) -> bool {
        sidecar
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rrdata"))
    }
    fn existing(&self, image: &Path, index: &SidecarIndex) -> Option<PathBuf> {
        index.setting_file(image, ".rrdata")
    }
    fn new_path(&self, image: &Path, _convention: Convention) -> PathBuf {
        crate::rrdata::path(image)
    }
    fn read(&self, sidecar: &Path) -> Result<Notes, String> {
        crate::rrdata::read(sidecar).map_err(|e| e.to_string())
    }
    fn write(&self, sidecar: &Path, notes: &Notes) -> Result<bool, String> {
        crate::rrdata::write(sidecar, notes).map_err(|e| e.to_string())
    }
    fn create(&self, sidecar: &Path, notes: &Notes) -> Result<(), String> {
        crate::rrdata::create(sidecar, notes).map_err(|e| e.to_string())
    }
}

/// Profil de RawTherapee (`.pp3`) ou d'ART (`.arp`), même format (31/10/2026) : les notes
/// dans `[General]` (`Rank`, `ColorLabel`, `InTrash`), voir [`crate::pp3`].
pub struct Profile {
    engine: Engine,
    extension: &'static str,
}

/// Le profil de RawTherapee.
pub static PP3: Profile = Profile {
    engine: Engine::RawTherapee,
    extension: "pp3",
};

/// Le profil d'ART.
pub static ARP: Profile = Profile {
    engine: Engine::Art,
    extension: "arp",
};

impl Format for Profile {
    fn id(&self) -> &'static str {
        self.extension
    }
    fn engine(&self) -> Option<Engine> {
        Some(self.engine)
    }
    fn owns(&self, sidecar: &Path) -> bool {
        sidecar
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(self.extension))
    }
    fn existing(&self, image: &Path, index: &SidecarIndex) -> Option<PathBuf> {
        index.setting_file(image, &format!(".{}", self.extension))
    }
    fn new_path(&self, image: &Path, _convention: Convention) -> PathBuf {
        crate::pp3::path(image, self.extension)
    }
    fn read(&self, sidecar: &Path) -> Result<Notes, String> {
        crate::pp3::read(sidecar).map_err(|e| e.to_string())
    }
    fn write(&self, sidecar: &Path, notes: &Notes) -> Result<bool, String> {
        crate::pp3::write(sidecar, notes).map_err(|e| e.to_string())
    }
    fn create(&self, sidecar: &Path, notes: &Notes) -> Result<(), String> {
        crate::pp3::create(sidecar, notes).map_err(|e| e.to_string())
    }
}

/// Les sidecars de Greycard (`IMG.RAF.gcd`, à côté ou dans `.greycard/` ; #624) : la note y
/// est écrite selon sa recette ([`crate::gcd::write`]), Greycard ne relisant pas un XMP
/// dont il a déjà l'empreinte (retour du 05/12/2026).
pub struct Gcd;

impl Format for Gcd {
    fn id(&self) -> &'static str {
        crate::gcd::EXTENSION
    }
    fn engine(&self) -> Option<Engine> {
        Some(Engine::Greycard)
    }
    fn owns(&self, sidecar: &Path) -> bool {
        sidecar
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(crate::gcd::EXTENSION))
    }
    fn existing(&self, image: &Path, index: &SidecarIndex) -> Option<PathBuf> {
        // D'après l'index du dossier (rien de lu de plus sans Greycard), puis le plus récent
        // des deux emplacements.
        index
            .setting_file(image, ".gcd")
            .and_then(|_| crate::gcd::find(image))
    }
    fn new_path(&self, image: &Path, _convention: Convention) -> PathBuf {
        let [beside, _] = crate::gcd::paths(image);
        beside
    }
    fn read(&self, sidecar: &Path) -> Result<Notes, String> {
        crate::gcd::read(sidecar).map_err(|e| e.to_string())
    }
    fn write(&self, sidecar: &Path, notes: &Notes) -> Result<bool, String> {
        crate::gcd::write(sidecar, notes).map_err(|e| e.to_string())
    }
    fn create(&self, sidecar: &Path, notes: &Notes) -> Result<(), String> {
        crate::gcd::create(sidecar, notes).map_err(|e| e.to_string())
    }
}

/// Logiciels absents ou désactivés (retour du 12/12/2026 : Greycard désinstallé, son
/// `.gcd` comptait encore dans la synchronisation des notes) : leurs sidecars propres ne
/// sont plus ni lus ni écrits pour les notes. `None` : pas encore connus, tout compte
/// (moteur seul, tests). Posé par l'interface et la ligne de commande, qui connaissent les
/// logiciels installés ([`set_inactive`]).
static INACTIVE: std::sync::RwLock<Option<Vec<Engine>>> = std::sync::RwLock::new(None);

/// Retient les logiciels inactifs `engines` ; renvoie l'ensemble d'avant s'il change
/// (`Some(None)` : ils n'étaient pas encore connus), `None` sinon.
pub fn set_inactive(mut engines: Vec<Engine>) -> Option<Option<Vec<Engine>>> {
    engines.sort_by_key(|e| e.id());
    let mut current = INACTIVE.write().unwrap_or_else(|e| e.into_inner());
    if current.as_ref() == Some(&engines) {
        return None;
    }
    Some(current.replace(engines))
}

/// Logiciels inactifs retenus ([`set_inactive`]) ; vide s'ils ne sont pas encore connus.
pub fn inactive() -> Vec<Engine> {
    INACTIVE
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// Formats qui portent les notes d'une photo : tous, sauf ceux des logiciels `inactive`.
pub fn note_formats(inactive: &[Engine]) -> impl Iterator<Item = &'static dyn Format> + '_ {
    formats()
        .iter()
        .copied()
        .filter(move |f| f.engine().is_none_or(|e| !inactive.contains(&e)))
}

/// Tous les formats, le XMP d'abord (celui que `tri` lit et écrit toujours).
pub fn formats() -> &'static [&'static dyn Format] {
    static ALL: [&dyn Format; 5] = [&Xmp, &Rrdata, &PP3, &ARP, &Gcd];
    &ALL
}

/// Le format d'identifiant `id` (`"rrdata"`), ou celui du logiciel d'identifiant `id`
/// (`"rapidraw"`, le nom de sa section des réglages et de la ligne de commande).
pub fn by_id(id: &str) -> Option<&'static dyn Format> {
    formats()
        .iter()
        .copied()
        .find(|f| f.id() == id || f.engine().is_some_and(|e| e.id() == id))
}

/// Le format du sidecar `sidecar` (d'après son nom) ; le XMP à défaut.
pub fn of(sidecar: &Path) -> &'static dyn Format {
    formats()
        .iter()
        .copied()
        .find(|f| f.owns(sidecar))
        .unwrap_or(&Xmp)
}

/// Quand créer le sidecar manquant d'un logiciel (`[sidecars.<logiciel>] create`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Create {
    /// Quand le logiciel est installé, ou que le dossier contient déjà de ses sidecars.
    #[default]
    Auto,
    /// Toujours.
    Always,
    /// Jamais (à la demande seulement, `tri --sidecars`).
    Never,
}

/// Réglages d'un format (`[sidecars.<logiciel>]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FormatSettings {
    /// Création du sidecar manquant quand on note.
    pub create: Create,
}

/// Section `[sidecars]` : une sous-section par logiciel à sidecar propre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SidecarSettings {
    /// Proposer de créer les sidecars manquants des logiciels actifs à l'ouverture d'un
    /// dossier (#659).
    pub ask_missing: bool,
    /// RapidRAW (`.rrdata`).
    pub rapidraw: FormatSettings,
    /// RawTherapee (`.pp3`, 31/10/2026).
    pub rawtherapee: FormatSettings,
    /// ART (`.arp`, 31/10/2026).
    pub art: FormatSettings,
    /// Greycard (`.gcd`, #624).
    pub greycard: FormatSettings,
}

impl Default for SidecarSettings {
    fn default() -> Self {
        SidecarSettings {
            ask_missing: true,
            rapidraw: FormatSettings::default(),
            rawtherapee: FormatSettings::default(),
            art: FormatSettings::default(),
            greycard: FormatSettings::default(),
        }
    }
}

impl SidecarSettings {
    /// Réglages du format `format` (le XMP n'en a pas : toujours créé).
    pub fn of(&self, format: &dyn Format) -> Option<FormatSettings> {
        match format.engine()? {
            Engine::RapidRaw => Some(self.rapidraw),
            Engine::RawTherapee => Some(self.rawtherapee),
            Engine::Art => Some(self.art),
            Engine::Greycard => Some(self.greycard),
            Engine::Darktable => None,
        }
    }

    /// Identifiants des formats à créer quand on note : le XMP, et chaque format selon
    /// son réglage, `installed` (logiciels présents sur la machine) et `in_folder`
    /// (le dossier en contient déjà).
    pub fn creates(
        &self,
        installed: &[Engine],
        in_folder: impl Fn(&dyn Format) -> bool,
    ) -> Vec<&'static str> {
        formats()
            .iter()
            .copied()
            .filter(|f| match self.of(*f) {
                None => true,
                Some(s) => match s.create {
                    Create::Always => true,
                    Create::Never => false,
                    Create::Auto => {
                        f.engine().is_some_and(|e| installed.contains(&e)) || in_folder(*f)
                    }
                },
            })
            .map(|f| f.id())
            .collect()
    }
}

/// Le format propre au logiciel `engine` (`.rrdata`, `.pp3`, `.arp`) ; `None` pour
/// darktable (le XMP, partagé).
pub fn of_engine(engine: Engine) -> Option<&'static dyn Format> {
    formats()
        .iter()
        .copied()
        .find(|f| f.engine() == Some(engine))
}

/// Les sidecars d'un logiciel pour des photos (#659, 05/12/2026), pour les supprimer
/// quand on ne s'en sert plus ([`EngineSidecars::plan`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EngineSidecars {
    /// Sidecars de **notes seules** (sans réglages) dont tout ce qu'ils disent est aussi
    /// dans le XMP de la photo : les supprimer ne perd rien.
    pub notes: Vec<PathBuf>,
    /// Sidecars de notes seules qui disent quelque chose que le XMP n'a pas (notés dans
    /// le logiciel, jamais relus par `tri`) : **gardés**, jamais proposés.
    pub kept: Vec<PathBuf>,
    /// Les développements du logiciel (réglages, clones, copies virtuelles), supprimés
    /// seulement sur demande ([`EngineSidecars::plan`] avec `developments`).
    pub developments: Vec<crate::developments::Development>,
}

impl EngineSidecars {
    /// Les sidecars de `engine` pour les photos `photos` (des fichiers image, pas des
    /// chemins de développement). Les développements sont ceux vus au parcours du
    /// dossier ([`crate::developments::of`]) ; le sidecar de notes de chaque photo est
    /// cherché à côté d'elle et comparé à son XMP. darktable n'a pas de sidecar de notes
    /// à lui (son XMP principal est celui de la photo, jamais supprimé).
    pub fn find(engine: Engine, photos: &[PathBuf]) -> EngineSidecars {
        let mut found = EngineSidecars::default();
        let format = of_engine(engine);
        let mut indexes: std::collections::HashMap<PathBuf, SidecarIndex> =
            std::collections::HashMap::new();
        for photo in photos {
            found.developments.extend(
                crate::developments::of(photo)
                    .into_iter()
                    .filter(|d| d.engine == engine),
            );
            let Some(format) = format else {
                continue;
            };
            let sidecar = format.new_path(photo, Convention::Darktable);
            if !sidecar.is_file()
                || found.developments.iter().any(|d| d.sidecar == sidecar)
                || is_development(engine, &sidecar)
            {
                continue;
            }
            let dir = photo.parent().unwrap_or(Path::new(".")).to_path_buf();
            let index = indexes
                .entry(dir.clone())
                .or_insert_with(|| SidecarIndex::new(&dir));
            let xmp = Xmp
                .existing(photo, index)
                .and_then(|x| Xmp.read(&x).ok())
                .unwrap_or_default();
            match format.read(&sidecar) {
                Ok(own) if says_nothing_more(&own, &xmp) => found.notes.push(sidecar),
                _ => found.kept.push(sidecar),
            }
        }
        found
    }

    /// Comme [`EngineSidecars::find`], pour les photos de dossiers entiers et plusieurs
    /// logiciels d'un coup (un seul parcours) : chaque (dossier, profondeur) parcouru
    /// comme [`crate::media::scan`] (1 : le dossier seul), ses développements notés au
    /// passage. Un résultat par logiciel de `engines`, dans l'ordre. `stop` interrompt
    /// (erreur `Interrupted`) ; `progress` reçoit (dossiers faits, total). Un dossier
    /// illisible est passé.
    pub fn find_in(
        engines: &[Engine],
        dirs: &[(PathBuf, usize)],
        stop: &std::sync::atomic::AtomicBool,
        progress: &dyn Fn(usize, usize),
    ) -> std::io::Result<Vec<(Engine, EngineSidecars)>> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let mut all: Vec<(Engine, EngineSidecars)> = engines
            .iter()
            .map(|&e| (e, EngineSidecars::default()))
            .collect();
        for (i, (dir, depth)) in dirs.iter().enumerate() {
            let files = match crate::media::scan_counting(
                dir,
                *depth,
                std::time::Duration::MAX,
                stop,
                &AtomicUsize::new(0),
            ) {
                Ok(files) => files,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => return Err(e),
                Err(_) => Vec::new(),
            };
            if stop.load(Ordering::Relaxed) {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let photos: Vec<PathBuf> = files
                .into_iter()
                .map(|f| f.path)
                .filter(|p| !crate::media::is_development(p))
                .collect();
            for (engine, into) in &mut all {
                into.merge(EngineSidecars::find(*engine, &photos));
            }
            progress(i + 1, dirs.len());
        }
        Ok(all)
    }

    /// Ajoute `other`, sans doublon (dossiers parcourus qui se recouvrent).
    fn merge(&mut self, other: EngineSidecars) {
        for path in other.notes {
            if !self.notes.contains(&path) {
                self.notes.push(path);
            }
        }
        for path in other.kept {
            if !self.kept.contains(&path) {
                self.kept.push(path);
            }
        }
        for d in other.developments {
            if !self.developments.iter().any(|k| k.sidecar == d.sidecar) {
                self.developments.push(d);
            }
        }
    }

    /// Ce qu'on supprimerait : les sidecars de notes seules, et si `developments` les
    /// développements aussi (leur fichier propre à la corbeille, ou le XMP du
    /// développement principal darktable réécrit sans l'historique, notes gardées,
    /// [`crate::developments::Removal`]). Le XMP d'une photo ne part jamais.
    pub fn plan(&self, developments: bool) -> crate::files::DeletePlan {
        let mut plan = crate::files::DeletePlan::default();
        plan.group.sidecars = self.notes.clone();
        if developments {
            for d in &self.developments {
                match d.removal() {
                    crate::developments::Removal::File(file) => {
                        if !plan.group.sidecars.iter().any(|f| f == file) {
                            plan.group.sidecars.push(file.to_path_buf());
                        }
                    }
                    crate::developments::Removal::Keep => {}
                    crate::developments::Removal::Strip(_) => {
                        if let Ok(rewrite) = crate::developments::Rewrite::strip(d) {
                            plan.stripped.push(rewrite);
                        }
                    }
                }
            }
        }
        plan
    }

    /// Vrai s'il n'y a rien à supprimer, même en comptant les développements.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.developments.is_empty()
    }
}

/// Crée les sidecars manquants des formats `formats` pour les photos notées de dossiers
/// entiers (#659 : un logiciel réactivé, ses sidecars dans les dossiers que `tri`
/// connaît) : chaque (dossier, profondeur) parcouru comme [`crate::media::scan`], ses
/// notes lues ([`crate::notes::NoteBook::load_files`]), puis
/// [`crate::notes::NoteBook::generate`] (simulation si `dry_run`). `stop` interrompt
/// (erreur `Interrupted`) ; `progress` reçoit (dossiers faits, total). Un dossier
/// illisible est passé.
pub fn generate_in(
    formats: &[&'static dyn Format],
    dirs: &[(PathBuf, usize)],
    convention: Convention,
    dry_run: bool,
    stop: &std::sync::atomic::AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> std::io::Result<crate::notes::Generated> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mut all = crate::notes::Generated::default();
    for (i, (dir, depth)) in dirs.iter().enumerate() {
        let files = match crate::media::scan_counting(
            dir,
            *depth,
            std::time::Duration::MAX,
            stop,
            &AtomicUsize::new(0),
        ) {
            Ok(files) => files,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => return Err(e),
            Err(_) => Vec::new(),
        };
        if stop.load(Ordering::Relaxed) {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let images: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
        let mut book = crate::notes::NoteBook::load_files(&files, convention);
        let done = book.generate(&images, formats, dry_run, false);
        for path in done.created {
            if !all.created.contains(&path) {
                all.created.push(path);
            }
        }
        all.unchanged += done.unchanged;
        all.skipped += done.skipped;
        all.errors.extend(done.errors);
        progress(i + 1, dirs.len());
    }
    Ok(all)
}

/// Vérification rapide avant de proposer une purge (#659, retour du 05/12/2026 : griser
/// l'entrée du menu quand il n'y a rien) : `Some(true)` dès qu'un sidecar d'un logiciel
/// est vu sous `dir` (`.rrdata`, `.pp3`, `.arp`, ou un XMP de darktable), `Some(false)`
/// s'il n'y en a aucun, `None` si `deadline` passe avant de le savoir (dossier lent,
/// beaucoup de sous-dossiers). Les noms seuls, sauf le début d'un XMP ; `depth` comme
/// [`crate::media::scan`] ; les dossiers cachés (`.tri`) sont passés.
pub fn probe(dir: &Path, depth: usize, deadline: std::time::Instant) -> Option<bool> {
    if depth == 0 {
        return Some(false);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        if std::time::Instant::now() > deadline {
            return None;
        }
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            subdirs.push(path);
        } else if [".rrdata", ".pp3", ".arp"]
            .iter()
            .any(|x| name.ends_with(x))
            || (name.ends_with(".xmp") && crate::developments::file_is_darktable(&path))
        {
            return Some(true);
        }
    }
    for sub in subdirs {
        match probe(&sub, depth - 1, deadline) {
            Some(false) => {}
            other => return other,
        }
    }
    Some(false)
}

/// Le sidecar `sidecar` de `engine` porte des réglages (un développement).
fn is_development(engine: Engine, sidecar: &Path) -> bool {
    match engine {
        Engine::RapidRaw => crate::rrdata::file_is_development(sidecar),
        Engine::RawTherapee | Engine::Art => crate::pp3::file_is_development(sidecar),
        Engine::Greycard => crate::gcd::file_is_development(sidecar),
        Engine::Darktable => true,
    }
}

/// Vrai si les notes `own` d'un sidecar ne disent rien que `xmp` n'ait déjà : ses étoiles
/// (s'il en a), son drapeau (s'il en a) et ses couleurs (`.rrdata` et `.pp3` n'en gardent
/// qu'une) sont dans le XMP.
fn says_nothing_more(own: &Notes, xmp: &Notes) -> bool {
    (own.stars == 0 || own.stars == xmp.stars)
        && (own.flag == crate::xmp::Flag::None || own.flag == xmp.flag)
        && own.colors.iter().all(|c| xmp.colors.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_software_s_sidecars_are_told_apart_and_planned_for_removal() {
        // #659 : désactiver un logiciel propose de supprimer ses sidecars de notes
        // seules ; ses développements seulement sur demande ; jamais le XMP, ni un
        // sidecar de notes qui dit plus que le XMP.
        let dir = tempfile::tempdir().unwrap();
        let p = |n: &str| dir.path().join(n);
        // Des images d'après leur nom seulement (le parcours ne les décode pas).
        for name in ["same.jpg", "more.jpg", "dev.jpg", "none.jpg", "dt.jpg"] {
            std::fs::write(p(name), b"jpeg").unwrap();
        }
        let red = Notes {
            stars: 3,
            flag: crate::xmp::Flag::None,
            colors: vec![crate::xmp::Color::Red, crate::xmp::Color::Blue],
        };
        for name in ["same.jpg", "more.jpg", "dev.jpg", "none.jpg"] {
            Xmp.create(&Convention::Darktable.sidecar(&p(name)), &red)
                .unwrap();
        }
        // Les mêmes notes (une seule couleur dans le .rrdata) : supprimable.
        let one = Notes {
            colors: vec![crate::xmp::Color::Red],
            ..red.clone()
        };
        Rrdata.create(&p("same.jpg.rrdata"), &one).unwrap();
        // Des étoiles que le XMP n'a pas : gardé.
        let other = Notes {
            stars: 5,
            ..one.clone()
        };
        Rrdata.create(&p("more.jpg.rrdata"), &other).unwrap();
        // Un développement RapidRAW et une copie virtuelle.
        std::fs::write(
            p("dev.jpg.rrdata"),
            r#"{"rating": 3, "adjustments": {"exposure": 0.5}}"#,
        )
        .unwrap();
        std::fs::write(
            p("dev.jpg.c33b94.rrdata"),
            r#"{"rating": 3, "adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        // Un développement darktable et son clone.
        let darktable = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="1" xmp:Rating="2"/></rdf:RDF></x:xmpmeta>"#;
        std::fs::write(p("dt.jpg.xmp"), darktable).unwrap();
        std::fs::write(p("dt_01.jpg.xmp"), darktable).unwrap();
        // Les développements, comme au parcours du dossier.
        crate::media::scan(dir.path(), 1).unwrap();
        let photos: Vec<PathBuf> = ["same.jpg", "more.jpg", "dev.jpg", "none.jpg", "dt.jpg"]
            .iter()
            .map(|n| p(n))
            .collect();

        let rapidraw = EngineSidecars::find(Engine::RapidRaw, &photos);
        assert_eq!(rapidraw.notes, [p("same.jpg.rrdata")]);
        assert_eq!(rapidraw.kept, [p("more.jpg.rrdata")]);
        let mut developments: Vec<PathBuf> = rapidraw
            .developments
            .iter()
            .map(|d| d.sidecar.clone())
            .collect();
        developments.sort();
        assert_eq!(
            developments,
            [p("dev.jpg.c33b94.rrdata"), p("dev.jpg.rrdata")]
        );
        // Sans les développements : les notes seules.
        let plan = rapidraw.plan(false);
        assert_eq!(plan.group.sidecars, [p("same.jpg.rrdata")]);
        assert!(plan.group.images.is_empty() && plan.stripped.is_empty());
        // Avec : leurs fichiers aussi, jamais un XMP.
        let plan = rapidraw.plan(true);
        assert_eq!(plan.count(), 3);
        assert!(plan.group.files().all(|f| !Xmp.owns(f)), "{plan:?}");

        // darktable : pas de sidecar de notes à lui ; le principal réécrit sans
        // l'historique (notes gardées), le clone supprimé.
        let dt = EngineSidecars::find(Engine::Darktable, &photos);
        assert!(dt.notes.is_empty() && dt.kept.is_empty());
        assert_eq!(dt.developments.len(), 2);
        assert_eq!(dt.plan(false).count(), 0);
        let plan = dt.plan(true);
        assert_eq!(plan.group.sidecars, [p("dt_01.jpg.xmp")]);
        assert_eq!(plan.stripped.len(), 1);
        assert_eq!(plan.stripped[0].sidecar, p("dt.jpg.xmp"));

        // Supprimer (définitivement ici, la corbeille n'est pas touchée par les tests) :
        // le reste est là.
        crate::files::delete_plan(&rapidraw.plan(false), false, |_, _| {}).unwrap();
        assert!(!p("same.jpg.rrdata").exists());
        for kept in ["more.jpg.rrdata", "dev.jpg.rrdata", "same.jpg.xmp"] {
            assert!(p(kept).exists(), "{kept}");
        }
        assert!(EngineSidecars::find(Engine::Art, &photos).is_empty());
        // Des dossiers entiers, sous-dossiers compris (#659 : on purge un logiciel partout).
        let sub = p("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("s.jpg"), b"jpeg").unwrap();
        Xmp.create(&Convention::Darktable.sidecar(&sub.join("s.jpg")), &red)
            .unwrap();
        Rrdata.create(&sub.join("s.jpg.rrdata"), &one).unwrap();
        let stop = std::sync::atomic::AtomicBool::new(false);
        let rapidraw = |depth: usize, stop: &std::sync::atomic::AtomicBool| {
            EngineSidecars::find_in(
                &[Engine::RapidRaw, Engine::Art],
                &[(dir.path().into(), depth)],
                stop,
                &|_, _| {},
            )
        };
        let only_here = rapidraw(1, &stop).unwrap();
        assert_eq!(only_here[0].0, Engine::RapidRaw);
        assert!(
            only_here[0].1.notes.is_empty(),
            "le dossier seul : déjà purgé"
        );
        assert!(only_here[1].1.is_empty(), "ART : rien");
        let steps = std::sync::Mutex::new(Vec::new());
        let below = EngineSidecars::find_in(
            &[Engine::RapidRaw],
            &[(dir.path().into(), 2)],
            &stop,
            &|done, total| steps.lock().unwrap().push((done, total)),
        )
        .unwrap();
        assert_eq!(below[0].1.notes, [sub.join("s.jpg.rrdata")]);
        assert_eq!(below[0].1.kept, [p("more.jpg.rrdata")]);
        assert_eq!(*steps.lock().unwrap(), [(1, 1)]);
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(rapidraw(2, &stop).is_err(), "interrompu");
    }

    #[test]
    fn missing_sidecars_are_created_in_whole_folders() {
        // #659 : un logiciel réactivé, ses sidecars créés pour les photos notées des
        // dossiers connus, sous-dossiers selon la profondeur.
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        let rated = Notes {
            stars: 4,
            ..Notes::default()
        };
        for d in [dir.path(), sub.as_path()] {
            std::fs::write(d.join("a.jpg"), b"jpeg").unwrap();
            Xmp.create(&d.join("a.jpg.xmp"), &rated).unwrap();
            std::fs::write(d.join("b.jpg"), b"jpeg").unwrap();
        }
        let stop = std::sync::atomic::AtomicBool::new(false);
        let run = |depth: usize, dry_run: bool| {
            generate_in(
                &[&Rrdata],
                &[(dir.path().into(), depth)],
                Convention::Darktable,
                dry_run,
                &stop,
                &|_, _| {},
            )
            .unwrap()
        };
        let preview = run(2, true);
        assert_eq!(preview.created.len(), 2, "les deux photos notées");
        assert!(!dir.path().join("a.jpg.rrdata").exists(), "simulation");
        let done = run(1, false);
        assert_eq!(done.created, [dir.path().join("a.jpg.rrdata")]);
        assert_eq!(crate::rrdata::read(&done.created[0]).unwrap().stars, 4);
        assert!(
            !dir.path().join("b.jpg.rrdata").exists(),
            "sans note : rien"
        );
        assert!(!sub.join("a.jpg.rrdata").exists(), "le dossier seul");
        assert_eq!(
            run(2, true).created.len(),
            1,
            "il reste celui du sous-dossier"
        );
    }

    #[test]
    fn a_quick_probe_says_whether_there_is_anything_to_purge() {
        let dir = tempfile::tempdir().unwrap();
        let later = std::time::Instant::now() + std::time::Duration::from_secs(10);
        std::fs::write(dir.path().join("a.jpg"), b"jpeg").unwrap();
        Xmp.create(&dir.path().join("a.jpg.xmp"), &Notes::default())
            .unwrap();
        assert_eq!(
            probe(dir.path(), usize::MAX, later),
            Some(false),
            "XMP de tri"
        );
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("b.jpg.pp3"), "[General]\nRank=2\n").unwrap();
        assert_eq!(probe(dir.path(), 1, later), Some(false), "le dossier seul");
        assert_eq!(
            probe(dir.path(), 2, later),
            Some(true),
            "sous-dossier compris"
        );
        // Plus le temps : on ne sait pas.
        let past = std::time::Instant::now() - std::time::Duration::from_secs(1);
        assert_eq!(probe(dir.path(), 2, past), None);
    }

    #[test]
    fn formats_are_told_from_the_sidecar_name_and_created_by_policy() {
        assert_eq!(of(Path::new("/p/IMG.RAF.xmp")).id(), "xmp");
        assert_eq!(of(Path::new("/p/IMG.RAF.rrdata")).id(), "rrdata");
        assert_eq!(of(Path::new("/p/IMG.RAF.RRDATA")).id(), "rrdata");
        assert_eq!(by_id("rapidraw").map(|f| f.id()), Some("rrdata"));
        assert_eq!(by_id("rrdata").map(|f| f.id()), Some("rrdata"));
        assert_eq!(by_id("xmp").map(|f| f.id()), Some("xmp"));
        assert!(by_id("lightroom").is_none());
        // RawTherapee et ART (31/10/2026) : même module, deux formats.
        assert_eq!(by_id("pp3").map(|f| f.id()), Some("pp3"));
        assert_eq!(by_id("rawtherapee").map(|f| f.id()), Some("pp3"));
        assert_eq!(by_id("art").map(|f| f.id()), Some("arp"));
        assert_eq!(of(Path::new("/p/IMG.RAF.arp")).engine(), Some(Engine::Art));
        let auto = SidecarSettings::default();
        assert_eq!(
            auto.creates(&[], |_| false),
            ["xmp"],
            "rien d'installé, rien dans le dossier"
        );
        assert_eq!(
            auto.creates(&[Engine::RapidRaw], |_| false),
            ["xmp", "rrdata"]
        );
        assert_eq!(auto.creates(&[], |f| f.id() == "rrdata"), ["xmp", "rrdata"]);
        let never = SidecarSettings {
            rapidraw: FormatSettings {
                create: Create::Never,
            },
            ..SidecarSettings::default()
        };
        assert_eq!(
            never.creates(&[Engine::RapidRaw], |f| f.id() == "rrdata"),
            ["xmp"]
        );
        // RawTherapee / ART (31/10/2026) : leur profil suit la même politique.
        assert_eq!(
            auto.creates(&[Engine::Art], |_| false),
            ["xmp", "arp"],
            "ART installé"
        );
        assert_eq!(
            auto.creates(&[], |f| f.id() == "pp3"),
            ["xmp", "pp3"],
            "le dossier a des .pp3"
        );
        let always = SidecarSettings {
            rapidraw: FormatSettings {
                create: Create::Always,
            },
            ..SidecarSettings::default()
        };
        assert_eq!(always.creates(&[], |_| false), ["xmp", "rrdata"]);
    }
}
