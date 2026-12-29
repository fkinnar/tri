//! Synchronisation des notes et des développements de deux copies d'un dossier (#750).
//!
//! Les mêmes photos dans deux dossiers (un dossier local et un dossier monté, par
//! exemple), notées ou développées d'un côté : on envoie ce travail à l'autre copie, ou
//! on l'en reprend, sans recopier les photos. Trois façons ([`Mode`]) : fusionner, ou
//! désigner le dossier qui fait foi. Deux choses, indépendantes ([`What`]) :
//!
//! - les **notes** (étoiles, drapeau, couleurs), écrites comme une note posée dans
//!   `tri` : le reste des sidecars n'est pas touché ;
//! - les **développements** (darktable et ses clones, RapidRAW et ses copies virtuelles,
//!   RawTherapee, ART, greycard) : le sidecar du logiciel copié en face, où les notes
//!   restent celles d'en face. Jamais fusionnés, jamais supprimés.
//!
//! Les photos se retrouvent par leur nom dans le dossier, de même taille (sauf les images
//! où `tri` inscrit les notes, que cela fait grossir). La fusion a
//! besoin de ce que les deux copies avaient en commun la dernière fois : gardé par
//! dossier ([`crate::store::SYNC`]), pour chaque dossier d'en face. Voir
//! `doc/en/sync_notes.md`.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::folder::Folder;
use crate::reconcile::Field;
use crate::xmp::{Color, Convention, Flag, Notes};

/// Réglages de la synchronisation (section `[sync]` du fichier de configuration).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SyncSettings {
    /// Copies de secours gardées (les sidecars d'avant chaque synchronisation) ; 0 :
    /// aucune copie.
    pub backups: usize,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self { backups: 10 }
    }
}

/// Façon de synchroniser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Champ par champ : ce qui n'a changé que d'un côté passe de l'autre ; changé des
    /// deux côtés : un désaccord, laissé tel quel.
    Merge,
    /// Ce dossier fait foi : ses notes remplacent celles d'en face.
    Here,
    /// L'autre dossier fait foi : ses notes remplacent celles d'ici.
    There,
}

impl Mode {
    /// Tous les modes, dans l'ordre des boîtes.
    pub const ALL: [Mode; 3] = [Mode::Merge, Mode::Here, Mode::There];

    /// Identifiant (ligne de commande).
    pub fn id(self) -> &'static str {
        match self {
            Mode::Merge => "merge",
            Mode::Here => "here",
            Mode::There => "there",
        }
    }

    /// Le mode d'identifiant `id`.
    pub fn from_id(id: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.id() == id)
    }
}

/// Ce qu'on synchronise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct What {
    /// Les notes (étoiles, drapeau, couleurs).
    pub notes: bool,
    /// Les développements (sidecars des logiciels de développement).
    pub developments: bool,
}

impl Default for What {
    fn default() -> Self {
        Self {
            notes: true,
            developments: false,
        }
    }
}

impl What {
    /// Depuis une liste (`notes,developments`, ligne de commande) ; `None` : mot inconnu
    /// ou liste vide.
    pub fn from_list(list: &str) -> Option<What> {
        let mut what = What {
            notes: false,
            developments: false,
        };
        for word in list.split(',').map(str::trim) {
            match word {
                "notes" => what.notes = true,
                "developments" => what.developments = true,
                _ => return None,
            }
        }
        (what.notes || what.developments).then_some(what)
    }
}

/// Un développement à copier : le sidecar `name`, vers ce dossier ou vers celui d'en face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevChange {
    /// Nom du sidecar dans le dossier (`IMG_01.RAF.xmp`).
    pub name: String,
    /// Copié vers ce dossier ; sinon vers celui d'en face.
    pub to_here: bool,
    /// Un fichier de ce nom existe déjà à l'arrivée : remplacé (ses notes gardées).
    pub replaces: bool,
    /// Le développement remplacé semble plus récent que celui qu'on copie
    /// ([`more_recent`]) : un indice d'erreur de sens, signalé, jamais un refus.
    pub older: bool,
}

/// État d'un sidecar de développement entre les deux copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DevState {
    OnlyHere,
    OnlyThere,
    /// Le même développement des deux côtés (aux notes près).
    Same,
    Different,
}

/// Un sidecar de développement d'une photo présente des deux côtés.
#[derive(Clone, Debug)]
struct DevFile {
    /// Nom dans le dossier.
    name: String,
    /// La photo : indice dans `pairs`.
    photo: usize,
    /// Porte un développement principal : ses notes sont celles de la photo.
    main: bool,
    state: DevState,
    /// Un fichier de ce nom existe des deux côtés.
    both_exist: bool,
    /// Différents : celui d'ici est le plus récent (`Some(true)`), celui d'en face
    /// (`Some(false)`), ou on ne sait pas.
    newer_here: Option<bool>,
}

/// Une photo dont les notes changent : `notes` écrites ici, en face, ou des deux côtés
/// (fusion de champs différents).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Nom de la photo dans le dossier.
    pub name: String,
    /// Les notes après synchronisation.
    pub notes: Notes,
    /// À écrire dans ce dossier.
    pub here: bool,
    /// À écrire dans le dossier d'en face.
    pub there: bool,
}

/// Une photo laissée telle quelle : ses deux copies ne s'accordent pas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    /// Nom de la photo dans le dossier.
    pub name: String,
    /// Ses notes ici.
    pub here: Notes,
    /// Ses notes en face.
    pub there: Notes,
}

/// Ce qu'une synchronisation ferait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Photos présentes des deux côtés.
    pub matched: usize,
    /// Photos dont les notes changent.
    pub changes: Vec<Change>,
    /// Photos en désaccord (fusion : même champ changé des deux côtés ; ou sources d'une
    /// copie qui se contredisent déjà, voir [`crate::reconcile`]), laissées telles quelles.
    pub clashes: Vec<Clash>,
    /// Photos d'ici absentes en face.
    pub only_here: Vec<String>,
    /// Photos d'en face absentes ici.
    pub only_there: Vec<String>,
    /// Photos de même nom mais de taille différente : pas le même fichier, laissées.
    pub different: Vec<String>,
    /// Développements à copier.
    pub developments: Vec<DevChange>,
    /// Développements différents des deux côtés (fusion) : laissés, à trancher par un
    /// dossier qui fait foi.
    pub dev_clashes: Vec<String>,
    /// Développements absents du dossier qui fait foi : laissés (rien n'est supprimé).
    pub dev_left: Vec<String>,
    /// Développements identiques des deux côtés, aux notes près : rien à faire. Dit aussi
    /// que la comparaison a eu lieu (retour du 29/12/2026 : sans rien à copier, le bilan
    /// ne disait rien des développements).
    pub dev_same: usize,
}

impl Plan {
    /// Photos à écrire ici.
    pub fn here(&self) -> usize {
        self.changes.iter().filter(|c| c.here).count()
    }

    /// Photos à écrire en face.
    pub fn there(&self) -> usize {
        self.changes.iter().filter(|c| c.there).count()
    }

    /// Développements à copier ici.
    pub fn dev_here(&self) -> usize {
        self.developments.iter().filter(|d| d.to_here).count()
    }

    /// Développements à copier en face.
    pub fn dev_there(&self) -> usize {
        self.developments.iter().filter(|d| !d.to_here).count()
    }

    /// Vrai s'il n'y a rien à écrire.
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.developments.is_empty()
    }

    /// Noms des développements à copier par-dessus un plus récent ([`DevChange::older`]).
    pub fn dev_older(&self) -> Vec<&str> {
        self.developments
            .iter()
            .filter(|d| d.older)
            .map(|d| d.name.as_str())
            .collect()
    }
}

/// Bilan d'une synchronisation faite.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Photos écrites ici.
    pub here: usize,
    /// Photos écrites en face.
    pub there: usize,
    /// Développements copiés ici.
    pub dev_here: usize,
    /// Développements copiés en face.
    pub dev_there: usize,
    /// Écritures ratées : nom de la photo et erreur.
    pub errors: Vec<(String, String)>,
    /// Dossier où les sidecars d'avant ont été copiés, s'il y en avait.
    pub backup: Option<PathBuf>,
    /// Arrêtée avant la fin.
    pub stopped: bool,
}

/// Notes telles que gardées dans la mémoire commune.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    #[serde(default, skip_serializing_if = "is_zero")]
    stars: u8,
    /// -1 rejeté, 0 rien, 1 accepté.
    #[serde(default, skip_serializing_if = "is_none")]
    flag: i8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    colors: Vec<Color>,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

fn is_none(n: &i8) -> bool {
    *n == 0
}

impl Saved {
    fn of(notes: &Notes) -> Saved {
        Saved {
            stars: notes.stars,
            flag: match notes.flag {
                Flag::None => 0,
                Flag::Accepted => 1,
                Flag::Rejected => -1,
            },
            colors: notes.colors.clone(),
        }
    }

    fn notes(&self) -> Notes {
        Notes {
            stars: self.stars.min(5),
            flag: match self.flag {
                1 => Flag::Accepted,
                -1 => Flag::Rejected,
                _ => Flag::None,
            },
            colors: self.colors.clone(),
        }
    }
}

/// Mémoire d'un dossier ([`crate::store::SYNC`]) : le dernier dossier d'en face, et pour
/// chacun les notes communes à la dernière synchronisation, par photo.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Memory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    others: BTreeMap<String, BTreeMap<String, Saved>>,
}

/// Le dossier avec lequel `dir` a été synchronisé la dernière fois ; `data` : dossier de
/// données, pour le repli ([`crate::store`]).
pub fn last_other(data: Option<&Path>, dir: &Path) -> Option<PathBuf> {
    let memory: Memory = crate::store::read_json(data, dir, crate::store::SYNC);
    memory.last.map(PathBuf::from)
}

/// Nom d'une photo dans son dossier : chemin relatif, séparé par des `/`.
fn name_in(dir: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(dir).ok()?;
    let parts: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join("/"))
}

/// Deux copies d'un dossier, ouvertes pour synchroniser leurs notes.
pub struct Sync {
    /// Ce dossier.
    pub here: Folder,
    /// Le dossier d'en face.
    pub there: Folder,
    /// Dossier de données, pour le repli des données de tri.
    data: Option<PathBuf>,
    /// Photos présentes des deux côtés : nom, chemin ici, chemin en face.
    pairs: Vec<(String, PathBuf, PathBuf)>,
    /// Clones et copies virtuelles présents des deux côtés, de même : leurs notes sont à
    /// eux (celles d'un développement principal sont celles de la photo).
    clones: Vec<(String, PathBuf, PathBuf)>,
    /// Sidecars de développement des photos de `pairs` ; `None` : pas encore comparés
    /// ([`Sync::scan_developments`]).
    developments: Option<Vec<DevFile>>,
    only_here: Vec<String>,
    only_there: Vec<String>,
    different: Vec<String>,
    /// Notes communes à la dernière synchronisation.
    base: BTreeMap<String, Saved>,
}

impl Sync {
    /// Ouvre `here` et `there` sur `depth` niveaux et lit leurs notes. Erreur si l'un des
    /// deux n'est pas un dossier lisible, ou si c'est le même.
    pub fn open(
        here: &Path,
        there: &Path,
        depth: usize,
        convention: Convention,
        data: Option<&Path>,
    ) -> io::Result<Sync> {
        Sync::open_until(
            here,
            there,
            depth,
            convention,
            data,
            &AtomicBool::new(false),
        )
    }

    /// Comme [`Sync::open`], abandonné dès que `stop` passe à vrai (erreur `Interrupted`) :
    /// une comparaison annulée ne continue pas à lire les deux dossiers (retour du
    /// 29/12/2026 : sur un NAS, elle durait encore à la fermeture de l'application).
    pub fn open_until(
        here: &Path,
        there: &Path,
        depth: usize,
        convention: Convention,
        data: Option<&Path>,
        stop: &AtomicBool,
    ) -> io::Result<Sync> {
        let stopped = || io::Error::from(io::ErrorKind::Interrupted);
        let here = Folder::open_until(here, depth, convention, stop)?;
        let there = Folder::open_until(there, depth, convention, stop)?;
        if here.dir == there.dir {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                crate::t!("sync-same-folder"),
            ));
        }
        let named = |folder: &Folder, developments: bool| -> Vec<(String, PathBuf)> {
            folder
                .files
                .iter()
                .filter(|f| match crate::developments::get(&f.path) {
                    None => !developments,
                    Some(d) => developments && own_notes(&d),
                })
                .filter_map(|f| Some((name_in(&folder.dir, &f.path)?, f.path.clone())))
                .collect()
        };
        let photos = |folder: &Folder| named(folder, false);
        // Clones et copies des deux côtés : leurs notes suivent celles des photos. D'un
        // seul côté : l'affaire des développements.
        let mut clones_there: HashMap<String, PathBuf> = named(&there, true).into_iter().collect();
        let clones = named(&here, true)
            .into_iter()
            .filter_map(|(name, path)| {
                let other = clones_there.remove(&name)?;
                Some((name, path, other))
            })
            .collect();
        let mut there_by_name: HashMap<String, PathBuf> = photos(&there).into_iter().collect();
        let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
        // Même taille : le même fichier. Sauf pour une image où `tri` inscrit les notes
        // (JPEG, TIFF… : la copie notée a grossi), reconnue à son nom seul.
        let same = |a: &Path, b: &Path| {
            crate::embedded::supports(a) || (size(a).is_some() && size(a) == size(b))
        };
        let (mut pairs, mut only_here, mut different) = (Vec::new(), Vec::new(), Vec::new());
        for (name, path) in photos(&here) {
            // Une taille lue par photo, de chaque côté.
            if stop.load(Ordering::Relaxed) {
                return Err(stopped());
            }
            match there_by_name.remove(&name) {
                None => only_here.push(name),
                Some(other) if same(&path, &other) => {
                    pairs.push((name, path, other));
                }
                Some(_) => different.push(name),
            }
        }
        let mut only_there: Vec<String> = there_by_name.into_keys().collect();
        only_there.sort();
        let memory: Memory = crate::store::read_json(data, &here.dir, crate::store::SYNC);
        let base = memory
            .others
            .get(&*there.dir.to_string_lossy())
            .cloned()
            .unwrap_or_default();
        Ok(Sync {
            here,
            there,
            data: data.map(Path::to_path_buf),
            pairs,
            clones,
            developments: None,
            only_here,
            only_there,
            different,
            base,
        })
    }

    /// Les mêmes règles d'écriture qu'une note posée dans `tri`, pour les deux copies :
    /// sidecars créés (`[sidecars]`, d'après les logiciels `installed` et ceux dont le
    /// dossier a déjà des sidecars) et notes inscrites dans les images (`[xmp] embed`).
    pub fn configure(
        &mut self,
        settings: &crate::settings::EngineSettings,
        installed: &[crate::develop::Engine],
    ) {
        let outside = if settings.xmp.embed == crate::embedded::Auto::Internal {
            crate::places::outside_roots(&settings.places)
        } else {
            Vec::new()
        };
        for folder in [&mut self.here, &mut self.there] {
            let creates = settings
                .sidecars
                .creates(installed, |f| folder.notes.has_format(f));
            folder.notes.set_creates(creates);
            folder.notes.set_embed(settings.xmp.embed, outside.clone());
        }
    }

    /// Compare les développements des photos présentes des deux côtés : à faire avant un
    /// [`Sync::plan`] qui les demande (lit les sidecars des deux copies). `stop` :
    /// abandonner.
    pub fn scan_developments(&mut self, stop: &AtomicBool) {
        // Sidecars de développement d'un côté : nom → (photo, principal).
        let side = |here: bool| {
            let mut found: BTreeMap<String, (usize, bool)> = BTreeMap::new();
            for (i, pair) in self.pairs.iter().enumerate() {
                let (dir, photo) = match here {
                    true => (&self.here.dir, &pair.1),
                    false => (&self.there.dir, &pair.2),
                };
                for d in crate::developments::of(photo) {
                    let Some(name) = name_in(dir, &d.sidecar) else {
                        continue;
                    };
                    let main = d.copy == crate::developments::Copy::Main;
                    let entry = found.entry(name).or_insert((i, main));
                    entry.1 |= main;
                }
            }
            found
        };
        let here = side(true);
        let mut there = side(false);
        let scratch = Scratch::new();
        let mut files = Vec::new();
        let mut add = |name: String, photo: usize, main: bool, on: (bool, bool)| {
            let (a, b) = (
                in_dir(&self.here.dir, &name),
                in_dir(&self.there.dir, &name),
            );
            let state = match on {
                (true, false) => DevState::OnlyHere,
                (false, true) => DevState::OnlyThere,
                _ if same_but_notes(&a, &b, &scratch) => DevState::Same,
                _ => DevState::Different,
            };
            let both_exist = on == (true, true) || (a.exists() && b.exists());
            let newer_here = match state {
                DevState::Different => more_recent(&a, &b),
                _ => None,
            };
            files.push(DevFile {
                name,
                photo,
                main,
                state,
                both_exist,
                newer_here,
            });
        };
        for (name, (photo, main)) in here {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let other = there.remove(&name);
            add(
                name,
                photo,
                main || other.is_some_and(|o| o.1),
                (true, other.is_some()),
            );
        }
        for (name, (photo, main)) in there {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            add(name, photo, main, (false, true));
        }
        files.sort_by(|a, b| a.name.cmp(&b.name));
        self.developments = Some(files);
    }

    /// Vrai si les développements ont été comparés ([`Sync::scan_developments`]).
    pub fn has_developments(&self) -> bool {
        self.developments.is_some()
    }

    /// Ce que ferait une synchronisation de `what` en mode `mode`, sans rien écrire. Les
    /// développements : seulement s'ils ont été comparés ([`Sync::scan_developments`]).
    pub fn plan(&self, mode: Mode, what: What) -> Plan {
        let mut plan = Plan {
            matched: self.pairs.len(),
            only_here: self.only_here.clone(),
            only_there: self.only_there.clone(),
            different: self.different.clone(),
            ..Plan::default()
        };
        if what.developments {
            for file in self.developments.iter().flatten() {
                let copy = |to_here: bool| DevChange {
                    name: file.name.clone(),
                    to_here,
                    replaces: file.both_exist,
                    // Le plus récent est du côté où l'on écrit.
                    older: file.newer_here == Some(to_here),
                };
                match (file.state, mode) {
                    (DevState::Same, _) => plan.dev_same += 1,
                    (DevState::OnlyHere, Mode::Merge | Mode::Here) => {
                        plan.developments.push(copy(false))
                    }
                    (DevState::OnlyThere, Mode::Merge | Mode::There) => {
                        plan.developments.push(copy(true))
                    }
                    // Absent du dossier qui fait foi : laissé, rien n'est supprimé.
                    (DevState::OnlyHere | DevState::OnlyThere, _) => {
                        plan.dev_left.push(file.name.clone())
                    }
                    (DevState::Different, Mode::Here) => plan.developments.push(copy(false)),
                    (DevState::Different, Mode::There) => plan.developments.push(copy(true)),
                    // Jamais fusionnés : à trancher par un dossier qui fait foi.
                    (DevState::Different, Mode::Merge) => plan.dev_clashes.push(file.name.clone()),
                }
            }
        }
        if !what.notes {
            return plan;
        }
        for (name, here, there) in self.pairs.iter().chain(&self.clones) {
            let h = self.here.notes.notes(here);
            let t = self.there.notes.notes(there);
            // Sources d'une copie qui se contredisent : ses notes ne sont pas sûres.
            let unsure_here = self.here.notes.conflict(here).is_some();
            let unsure_there = self.there.notes.conflict(there).is_some();
            let clash = || Clash {
                name: name.clone(),
                here: h.clone(),
                there: t.clone(),
            };
            let change = |notes: &Notes, here: bool, there: bool| Change {
                name: name.clone(),
                notes: notes.clone(),
                here,
                there,
            };
            match mode {
                Mode::Here if unsure_here => plan.clashes.push(clash()),
                Mode::There if unsure_there => plan.clashes.push(clash()),
                // Celle qui fait foi tranche aussi un désaccord d'en face.
                Mode::Here if h != t || unsure_there => plan.changes.push(change(h, false, true)),
                Mode::There if h != t || unsure_here => plan.changes.push(change(t, true, false)),
                Mode::Here | Mode::There => {}
                Mode::Merge if unsure_here || unsure_there => plan.clashes.push(clash()),
                Mode::Merge if h == t => {}
                Mode::Merge => {
                    // Jamais synchronisée : comme si les deux étaient parties de rien.
                    // Une copie jamais notée reçoit ainsi les notes de l'autre.
                    let base = self.base.get(name).map(Saved::notes).unwrap_or_default();
                    let mut merged = h.clone();
                    let mut agreed = true;
                    for field in Field::ALL {
                        if field.same(h, t) {
                            continue;
                        }
                        if field.same(h, &base) {
                            field.copy(t, &mut merged);
                        } else if !field.same(t, &base) {
                            agreed = false;
                        }
                    }
                    if agreed {
                        plan.changes
                            .push(change(&merged, merged != *h, merged != *t));
                    } else {
                        plan.clashes.push(clash());
                    }
                }
            }
        }
        plan
    }

    /// Retient ce que les deux copies ont en commun maintenant (les photos aux notes
    /// égales et sûres des deux côtés), et le dossier d'en face : la base des fusions
    /// suivantes. Une photo en désaccord garde ce qui était retenu.
    pub fn remember(&mut self) -> io::Result<()> {
        for (name, here, there) in self.pairs.iter().chain(&self.clones) {
            let h = self.here.notes.notes(here);
            let sure = self.here.notes.conflict(here).is_none()
                && self.there.notes.conflict(there).is_none();
            if sure && h == self.there.notes.notes(there) {
                self.base.insert(name.clone(), Saved::of(h));
            }
        }
        let other = self.there.dir.to_string_lossy().into_owned();
        let base = self.base.clone();
        crate::store::update_json(
            self.data.as_deref(),
            &self.here.dir,
            crate::store::SYNC,
            |memory: &mut Memory| {
                memory.last = Some(other.clone());
                memory.others.insert(other, base);
            },
        )
    }

    /// Fait ce que `plan` annonce : les notes écrites comme une note posée dans `tri` (la
    /// paire RAW+JPEG suit, le reste des sidecars n'est pas touché), puis les
    /// développements copiés (les notes de l'arrivée gardées), après une copie des
    /// sidecars d'avant (`settings.backups`). `progress` : écritures faites, à faire ;
    /// `stop` : s'arrêter après celle en cours. Ce qui est commun est retenu à la fin
    /// ([`Sync::remember`]).
    pub fn apply(
        &mut self,
        plan: &Plan,
        settings: &SyncSettings,
        stop: &AtomicBool,
        progress: &dyn Fn(usize, usize),
    ) -> Report {
        let mut report = Report::default();
        let paths: HashMap<&str, (&PathBuf, &PathBuf)> = self
            .pairs
            .iter()
            .chain(&self.clones)
            .map(|(name, here, there)| (name.as_str(), (here, there)))
            .collect();
        let backup = (settings.backups > 0 && !plan.is_empty())
            .then(|| backup_dir(self.data.as_deref(), &self.here.dir));
        let total = plan.changes.len() + plan.developments.len();
        for (done, change) in plan.changes.iter().enumerate() {
            if stop.load(Ordering::Relaxed) {
                report.stopped = true;
                break;
            }
            progress(done, total);
            let Some(&(here, there)) = paths.get(change.name.as_str()) else {
                continue;
            };
            let sides = [
                (change.here, &mut self.here, here, "here"),
                (change.there, &mut self.there, there, "there"),
            ];
            for (wanted, folder, image, side) in sides {
                if !wanted {
                    continue;
                }
                if let Some(root) = &backup
                    && keep_sidecars(&root.join(side), &folder.dir, folder.notes.sidecars(image))
                {
                    report.backup = Some(root.clone());
                }
                match folder.notes.resolve(image, &change.notes) {
                    Ok(_) if side == "here" => report.here += 1,
                    Ok(_) => report.there += 1,
                    Err(e) => report.errors.push((change.name.clone(), e.to_string())),
                }
            }
        }
        // Les développements après les notes : une note écrite en face pourrait y créer
        // un sidecar à la place de celui qui arrive.
        let files: HashMap<&str, &DevFile> = self
            .developments
            .iter()
            .flatten()
            .map(|f| (f.name.as_str(), f))
            .collect();
        for (done, change) in plan.developments.iter().enumerate() {
            if report.stopped || stop.load(Ordering::Relaxed) {
                report.stopped = true;
                break;
            }
            progress(plan.changes.len() + done, total);
            let Some(file) = files.get(change.name.as_str()) else {
                continue;
            };
            let (from, to, side) = match change.to_here {
                true => (&self.there, &self.here, "here"),
                false => (&self.here, &self.there, "there"),
            };
            let (source, target) = (in_dir(&from.dir, &file.name), in_dir(&to.dir, &file.name));
            if let Some(root) = &backup
                && target.exists()
                && keep_sidecars(&root.join(side), &to.dir, std::slice::from_ref(&target))
            {
                report.backup = Some(root.clone());
            }
            // Les notes de l'arrivée restent : celles de son fichier, sinon (un
            // développement principal) celles de sa photo.
            let photo = self.pairs.get(file.photo).map(|p| match change.to_here {
                true => &p.1,
                false => &p.2,
            });
            let kept = match target.exists() {
                true => crate::sidecars::of(&target).read(&target).ok(),
                false => photo
                    .filter(|_| file.main)
                    .map(|photo| to.notes.notes(photo).clone()),
            };
            match copy_development(&source, &target, kept.as_ref()) {
                Ok(()) if change.to_here => report.dev_here += 1,
                Ok(()) => report.dev_there += 1,
                Err(e) => report.errors.push((change.name.clone(), e)),
            }
        }
        progress(total, total);
        if let Some(root) = &backup {
            prune_backups(root, settings.backups);
        }
        if let Err(e) = self.remember() {
            report
                .errors
                .push((crate::store::SYNC.to_string(), e.to_string()));
        }
        crate::log::info(
            "sync",
            &format!(
                "synchronised: ratings {} here, {} there; developments {} here, {} there; {} errors",
                report.here,
                report.there,
                report.dev_here,
                report.dev_there,
                report.errors.len()
            ),
            &format!(
                "{}\n{}",
                self.here.dir.to_string_lossy(),
                self.there.dir.to_string_lossy()
            ),
        );
        report
    }
}

/// Vrai si les notes de `development` sont à lui : un clone, une copie virtuelle. Celles
/// d'un développement principal, et d'une version greycard, sont celles de la photo.
fn own_notes(development: &crate::developments::Development) -> bool {
    development.copy != crate::developments::Copy::Main
        && development.engine != crate::develop::Engine::Greycard
}

/// Le fichier de nom `name` ([`name_in`]) dans `dir`.
fn in_dir(dir: &Path, name: &str) -> PathBuf {
    name.split('/')
        .fold(dir.to_path_buf(), |p, part| p.join(part))
}

/// Dossier temporaire d'une comparaison, effacé à la fin.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Scratch {
        use std::sync::atomic::AtomicUsize;
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        Scratch(std::env::temp_dir().join(format!("tri-sync-{}-{n}", std::process::id())))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Vrai si les sidecars `a` et `b` portent le même développement : identiques, ou `a`
/// avec les notes de `b` identique à `b` (essayé sur une copie dans `scratch`).
fn same_but_notes(a: &Path, b: &Path, scratch: &Scratch) -> bool {
    let (Ok(x), Ok(y)) = (std::fs::read(a), std::fs::read(b)) else {
        return false;
    };
    if x == y {
        return true;
    }
    let format = crate::sidecars::of(b);
    let (Ok(notes), Some(name)) = (format.read(b), b.file_name()) else {
        return false;
    };
    let copy = scratch.0.join(name);
    let same = std::fs::create_dir_all(&scratch.0).is_ok()
        && std::fs::write(&copy, &x).is_ok()
        && format.write(&copy, &notes).is_ok()
        && std::fs::read(&copy).is_ok_and(|z| z == y);
    crate::cache::forget_stamps([copy.as_path()]);
    let _ = std::fs::remove_file(&copy);
    same
}

/// Écart de dates de fichier en dessous duquel on ne dit pas lequel est le plus récent :
/// la précision de certains systèmes de fichiers (2 s en FAT / exFAT).
const SAME_TIME: std::time::Duration = std::time::Duration::from_secs(2);

/// Date du dernier changement que darktable écrit dans son sidecar
/// (`darktable:change_timestamp`, en microsecondes) : celle du développement, qu'une
/// note réécrite par `tri` ne change pas.
fn darktable_change(sidecar: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(sidecar).ok()?;
    let rest = text.split_once("darktable:change_timestamp=\"")?.1;
    rest.split_once('"')?.0.parse().ok()
}

/// Lequel des sidecars `a` et `b` est le plus récent : `Some(true)` pour `a`. D'après la
/// date que darktable y écrit s'ils l'ont tous les deux, sinon d'après la date des
/// fichiers ; `None` si on ne peut pas le dire. **Un indice seulement** (29/12/2026) : une
/// note synchronisée réécrit le fichier d'en face et le rajeunit.
fn more_recent(a: &Path, b: &Path) -> Option<bool> {
    if let (Some(x), Some(y)) = (darktable_change(a), darktable_change(b)) {
        return (x != y).then_some(x > y);
    }
    let time = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let (x, y) = (time(a)?, time(b)?);
    match x.duration_since(y) {
        Ok(d) => (d > SAME_TIME).then_some(true),
        Err(e) => (e.duration() > SAME_TIME).then_some(false),
    }
}

/// Copie le sidecar de développement `source` en `target`, puis y remet les notes `kept`
/// (celles de l'arrivée), s'il y en a.
fn copy_development(source: &Path, target: &Path, kept: Option<&Notes>) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::copy(source, target).map_err(|e| e.to_string())?;
    crate::cache::forget_stamps([target]);
    if let Some(notes) = kept {
        crate::sidecars::of(target).write(target, notes)?;
    }
    Ok(())
}

/// Dossier des copies de secours.
const BACKUPS: &str = "sync-backup";

/// Dossier de la copie de secours de cette synchronisation : dans le dossier de données
/// (jamais sur le disque d'en face), sinon dans le `.tri/` de `here`.
fn backup_dir(data: Option<&Path>, here: &Path) -> PathBuf {
    let root = match data {
        Some(data) => data.join(BACKUPS),
        None => crate::store::own_dir(here).join(BACKUPS),
    };
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let mut dir = root.join(&stamp);
    let mut n = 1;
    while dir.exists() {
        n += 1;
        dir = root.join(format!("{stamp}_{n}"));
    }
    dir
}

/// Copie les `sidecars` d'une photo de `dir` sous `into`, à leur place dans le dossier.
/// Vrai si au moins un a été copié.
fn keep_sidecars(into: &Path, dir: &Path, sidecars: &[PathBuf]) -> bool {
    let mut kept = false;
    for sidecar in sidecars {
        let Some(name) = name_in(dir, sidecar) else {
            continue;
        };
        let to = into.join(name);
        if let Some(parent) = to.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        kept |= std::fs::copy(sidecar, &to).is_ok();
    }
    kept
}

/// Ne garde que les `keep` copies de secours les plus récentes (leurs noms sont des dates).
fn prune_backups(newest: &Path, keep: usize) {
    let Some(root) = newest.parent() else { return };
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    let extra = dirs.len().saturating_sub(keep);
    for old in dirs.into_iter().take(extra) {
        let _ = std::fs::remove_dir_all(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(stars: u8, flag: Flag, colors: &[Color]) -> Notes {
        Notes {
            stars,
            flag,
            colors: colors.to_vec(),
        }
    }

    #[test]
    fn saved_notes_round_trip() {
        for n in [
            Notes::default(),
            notes(3, Flag::Accepted, &[Color::Purple]),
            notes(0, Flag::Rejected, &[Color::Red, Color::Blue]),
        ] {
            let saved = Saved::of(&n);
            let json = serde_json::to_string(&saved).unwrap();
            let back: Saved = serde_json::from_str(&json).unwrap();
            assert_eq!(back.notes(), n, "{json}");
        }
        // Rien à dire : rien d'écrit.
        assert_eq!(serde_json::to_string(&Saved::default()).unwrap(), "{}");
    }

    #[test]
    fn modes_have_ids() {
        for mode in Mode::ALL {
            assert_eq!(Mode::from_id(mode.id()), Some(mode));
        }
        assert_eq!(Mode::from_id("both"), None);
    }

    #[test]
    fn a_name_in_a_folder_uses_slashes() {
        let dir = Path::new("/photos/session");
        assert_eq!(
            name_in(dir, &dir.join("day1").join("A.RAF")).as_deref(),
            Some("day1/A.RAF")
        );
        assert_eq!(name_in(dir, Path::new("/elsewhere/A.RAF")), None);
    }

    #[test]
    fn old_backups_are_pruned() {
        let root = tempfile::tempdir().unwrap();
        for name in [
            "2026-01-01_10-00-00",
            "2026-01-02_10-00-00",
            "2026-01-03_10-00-00",
        ] {
            std::fs::create_dir(root.path().join(name)).unwrap();
        }
        prune_backups(&root.path().join("2026-01-03_10-00-00"), 2);
        let mut left: Vec<String> = std::fs::read_dir(root.path())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["2026-01-02_10-00-00", "2026-01-03_10-00-00"]);
    }
}
