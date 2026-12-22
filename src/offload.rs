//! Déchargement d'une carte (ou de tout volume) vers un dossier local : copie vérifiée
//! des images, sans les fichiers déjà déchargés, avant de trier dans le même outil.
//!
//! Étapes : [`plan`] (inventaire de la carte, fichiers déjà déchargés d'après
//! l'historique), [`suggest_folder`] (nom de dossier proposé), [`run`] (copie, hash
//! BLAKE3 pendant la copie puis relecture de la copie, date d'origine conservée, écriture
//! atomique), puis éventuellement [`delete_sources`] (seulement les fichiers copiés *et*
//! vérifiés). Sans interface : la ligne de commande s'en sert telle quelle. Voir
//! `doc/en/offload.md`.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::media::{self, MediaFile, MediaKind};

/// Réglages du déchargement (section `[offload]` du fichier de configuration).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OffloadSettings {
    /// Dossier racine des déchargements (`~` accepté) ; le nom du dossier de la séance
    /// est ajouté dessous.
    pub destination: String,
    /// Relire chaque copie et comparer son empreinte à celle de l'original.
    pub verify: bool,
    /// Ignorer les fichiers déjà déchargés **n'importe où** (historique global). Oui par
    /// défaut depuis le 12/11/2026 (demande de l'utilisateur : ne pas redécharger ce qu'on
    /// a déjà repris), avec une case dans la boîte : décochée, les doublons se jugent sur
    /// le dossier de destination seul, et une même carte peut être déchargée à deux
    /// endroits (retour du 17/10/2026).
    pub skip_known: bool,
    /// Fichier de l'historique (`~` accepté) ; vide : `offload-history.tsv` dans le
    /// dossier de données (`settings::data_dir`).
    pub history: String,
    /// Ne copier que les RAW (les JPEG du boîtier restent sur la carte).
    pub raw_only: bool,
    /// À la fin : ouvrir le dossier de la séance (interface).
    pub open_after: bool,
    /// À la fin : éjecter la carte.
    pub eject_after: bool,
    /// À la fin : supprimer de la carte les fichiers copiés et vérifiés. Dans l'interface,
    /// la case n'est proposée (et cochée) que si ce réglage est activé.
    pub delete_after: bool,
    /// Avec `raw_only` et `delete_after` : supprimer aussi les images laissées sur la
    /// carte (les JPEG du boîtier, non copiés).
    pub delete_left: bool,
    /// Calculer aperçus et analyses de chaque photo dès qu'elle est copiée (et vérifiée),
    /// pendant la suite de la copie (issue n° 40) : la séance est prête plus tôt.
    pub previews: bool,
    /// Heure (0 à 23) où commence un jour de prise de vue, pour ranger une carte en
    /// séances (#507) : une photo prise avant compte pour la veille (une soirée qui finit
    /// après minuit reste une séance).
    pub day_cut: u32,
    /// Couper la carte en séances à chaque changement de jour (#600) : une coupure
    /// proposée parmi d'autres ; non : les jours ne coupent rien.
    pub split_days: bool,
    /// Couper la carte là où la prise de vue s'est arrêtée au moins tant de minutes
    /// (#600 : le matin à Bruxelles, l'après-midi à Anvers) ; 0 : jamais.
    pub split_pause_minutes: u32,
    /// Nombre de séances au plus d'une carte (#600) : au-delà, seules les plus longues
    /// pauses coupent.
    pub max_sessions: usize,
    /// Copier aussi une sauvegarde de chaque fichier déchargé dans `backup_destination`
    /// (#735 : un NAS monté, un second disque), vérifiée comme la copie.
    pub backup: bool,
    /// Dossier racine des sauvegardes (`~` accepté), comme `destination` : le dossier de
    /// la séance est ajouté dessous. Il doit exister (un partage non monté : pas de
    /// déchargement avec sauvegarde).
    pub backup_destination: String,
}

impl Default for OffloadSettings {
    fn default() -> Self {
        Self {
            destination: "~/Pictures".into(),
            verify: true,
            skip_known: true,
            history: String::new(),
            raw_only: false,
            open_after: true,
            eject_after: true,
            delete_after: false,
            delete_left: false,
            previews: true,
            day_cut: 4,
            split_days: true,
            split_pause_minutes: 120,
            max_sessions: 30,
            backup: false,
            backup_destination: String::new(),
        }
    }
}

/// Fichier de l'historique des déchargements : `settings.history`, sinon
/// `offload-history.tsv` dans le dossier de données `data` ; `None` sans l'un ni l'autre.
pub fn history_path(settings: &OffloadSettings, data: Option<&Path>) -> Option<PathBuf> {
    if !settings.history.trim().is_empty() {
        return Some(crate::settings::expand_home(settings.history.trim()));
    }
    Some(data?.join("offload-history.tsv"))
}

/// Archive de l'historique `history` (#604) : `offload-history-archive.tsv` à côté.
pub fn archive_path(history: &Path) -> PathBuf {
    let stem = history
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "offload-history".into());
    history.with_file_name(format!("{stem}-archive.tsv"))
}

/// Une image de la carte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Fichier sur la carte.
    pub source: PathBuf,
    /// Taille (octets).
    pub size: u64,
    /// Date de modification (prise de vue, sur une carte).
    pub modified: SystemTime,
    /// RAW ou image plate.
    pub kind: MediaKind,
    /// Déjà déchargé (d'après l'historique).
    pub known: bool,
}

impl Item {
    fn identity(&self) -> Identity {
        Identity {
            name: self
                .source
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            size: self.size,
            modified_ns: nanos(self.modified),
        }
    }
}

fn nanos(t: SystemTime) -> u128 {
    t.duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()
}

/// Ce qui identifie un fichier de carte d'un déchargement à l'autre : nom, taille, date.
/// (Les numéros de fichiers repartent à zéro : le nom seul ne suffit pas.)
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Identity {
    name: String,
    size: u64,
    modified_ns: u128,
}

/// Inventaire d'une carte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Dossier source (racine de la carte).
    pub source: PathBuf,
    /// Images trouvées (toute la profondeur), dans l'ordre de [`media::scan`].
    pub items: Vec<Item>,
    /// Fichiers qui ne sont pas des images (vidéos, fichiers du boîtier…), non copiés.
    pub ignored: usize,
}

impl Plan {
    /// Images à copier selon `settings` : sans celles déjà déchargées (`skip_known`),
    /// seulement les RAW (`raw_only`).
    pub fn to_copy<'a>(&'a self, settings: &'a OffloadSettings) -> impl Iterator<Item = &'a Item> {
        self.items
            .iter()
            .filter(|i| selected(i, settings) && !(settings.skip_known && i.known))
    }

    /// Octets à copier.
    pub fn bytes(&self, settings: &OffloadSettings) -> u64 {
        self.to_copy(settings).map(|i| i.size).sum()
    }

    /// Paires RAW+JPEG parmi les images à copier ([`crate::pairs::camera_jpegs`]) : la
    /// boîte propose de les regrouper dans la séance (#392).
    pub fn pairs(&self, settings: &OffloadSettings) -> usize {
        let files: Vec<media::MediaFile> = self
            .to_copy(settings)
            .map(|i| media::MediaFile {
                path: i.source.clone(),
                kind: i.kind,
            })
            .collect();
        crate::pairs::camera_jpegs(&files).len()
    }
}

/// Image retenue par les réglages (`raw_only`).
fn selected(item: &Item, settings: &OffloadSettings) -> bool {
    !settings.raw_only || item.kind == MediaKind::Raw
}

/// Historique des déchargements : un fichier texte dans le dossier de données
/// (`settings::data_dir`), une ligne par fichier copié (nom, taille, date, copie). Pas
/// dans le cache, qu'on peut vider sans rien perdre.
#[derive(Debug, Default)]
pub struct History {
    path: Option<PathBuf>,
    known: HashSet<Identity>,
}

impl History {
    /// Historique lu dans `path` (vide si le fichier n'existe pas encore).
    pub fn open(path: impl Into<PathBuf>) -> io::Result<History> {
        let path = path.into();
        let mut known = HashSet::new();
        match fs::read_to_string(&path) {
            Ok(text) => {
                for line in text.lines() {
                    let mut f = line.split('\t');
                    if let (Some(name), Some(size), Some(modified)) = (f.next(), f.next(), f.next())
                        && let (Ok(size), Ok(modified_ns)) = (size.parse(), modified.parse())
                    {
                        known.insert(Identity {
                            name: name.to_string(),
                            size,
                            modified_ns,
                        });
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        Ok(History {
            path: Some(path),
            known,
        })
    }

    /// Historique des réglages : `settings.history`, sinon `offload-history.tsv` dans le
    /// dossier de données `data` (`EngineSettings::data_dir`).
    pub fn open_configured(settings: &OffloadSettings, data: Option<&Path>) -> io::Result<History> {
        let path = history_path(settings, data)
            .ok_or_else(|| io::Error::other(crate::t!("offload-no-data-dir")))?;
        History::open(path)
    }

    /// Historique en mémoire seulement (simulation, tests).
    pub fn in_memory() -> History {
        History::default()
    }

    /// Oublie les images `items` (#602 : une carte de test à réutiliser) : retire leurs
    /// lignes de l'historique (fichier réécrit d'un bloc ; les autres lignes, même
    /// illisibles, restent telles quelles). Les copies ne sont pas touchées. Renvoie le
    /// nombre d'images oubliées.
    pub fn forget<'a>(&mut self, items: impl IntoIterator<Item = &'a Item>) -> io::Result<usize> {
        let ids: HashSet<Identity> = items
            .into_iter()
            .map(Item::identity)
            .filter(|id| self.known.contains(id))
            .collect();
        if ids.is_empty() {
            return Ok(0);
        }
        if let Some(path) = &self.path {
            let text = match fs::read_to_string(path) {
                Ok(text) => text,
                Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
                Err(e) => return Err(e),
            };
            let kept: String = text
                .lines()
                .filter(|line| {
                    let mut f = line.split('\t');
                    let id = match (f.next(), f.next(), f.next()) {
                        (Some(name), Some(size), Some(modified)) => {
                            match (size.parse(), modified.parse()) {
                                (Ok(size), Ok(modified_ns)) => Some(Identity {
                                    name: name.to_string(),
                                    size,
                                    modified_ns,
                                }),
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    id.is_none_or(|id| !ids.contains(&id))
                })
                .flat_map(|line| [line, "\n"])
                .collect();
            let tmp = path.with_extension("tsv.tmp");
            fs::write(&tmp, kept)?;
            fs::rename(&tmp, path)?;
        }
        for id in &ids {
            self.known.remove(id);
        }
        Ok(ids.len())
    }

    /// Archive les entrées des photos prises avant `before` (#604 : une carte qui revient
    /// avec des photos de plus de quelques semaines est très peu probable) : retirées de
    /// l'historique (réécrit d'un bloc) et ajoutées au bout de l'archive voisine
    /// (`offload-history-archive.tsv`, même format, jamais relue). Les lignes illisibles
    /// restent. `dry_run` : rien n'est écrit. Renvoie le nombre d'entrées archivées.
    pub fn purge(&mut self, before: SystemTime, dry_run: bool) -> io::Result<usize> {
        let Some(path) = self.path.clone() else {
            return Ok(0);
        };
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e),
        };
        let limit = nanos(before);
        let (mut kept, mut old) = (String::new(), String::new());
        for line in text.lines() {
            let taken = line
                .split('\t')
                .nth(2)
                .and_then(|t| t.parse::<u128>().ok())
                .is_some_and(|t| t < limit);
            let into = if taken { &mut old } else { &mut kept };
            into.push_str(line);
            into.push('\n');
        }
        let n = old.lines().count();
        if n == 0 || dry_run {
            return Ok(n);
        }
        let mut archive = File::options()
            .create(true)
            .append(true)
            .open(archive_path(&path))?;
        archive.write_all(old.as_bytes())?;
        archive.sync_all()?;
        let tmp = path.with_extension("tsv.tmp");
        fs::write(&tmp, kept)?;
        fs::rename(&tmp, &path)?;
        *self = History::open(&path)?;
        Ok(n)
    }

    fn contains(&self, item: &Item) -> bool {
        self.known.contains(&item.identity())
    }

    fn record(&mut self, item: &Item, copy: &Path) -> io::Result<()> {
        let id = item.identity();
        if let Some(path) = &self.path {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            let mut file = File::options().create(true).append(true).open(path)?;
            writeln!(
                file,
                "{}\t{}\t{}\t{}",
                id.name,
                id.size,
                id.modified_ns,
                copy.display()
            )?;
        }
        self.known.insert(id);
        Ok(())
    }
}

/// Pourquoi une séance commence là (#600).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutReason {
    /// Un nouveau jour de prise de vue (`[offload] day_cut`).
    Day,
    /// La prise de vue s'est arrêtée tant de temps.
    Pause(Duration),
    /// Coupure posée à la main.
    Chosen,
    /// Photos regroupées à la main, qui ne se suivaient pas forcément (#600 : les
    /// portraits de deux personnes pris en alternance, un dossier chacune).
    Grouped,
}

/// Une coupure de la carte (#600) : une séance commence à la photo `first`. Repérée par
/// son fichier, pas par l'heure : une carte FAT date ses fichiers à 2 s près, les photos
/// d'une rafale ont souvent la même heure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    /// Un fichier de la première photo de la séance (sur la carte).
    pub first: PathBuf,
    /// Son heure de prise de vue.
    pub at: SystemTime,
    /// Pourquoi.
    pub reason: CutReason,
}

impl Cut {
    /// Coupure avant la photo `shot` de `plan`.
    pub fn before(plan: &Plan, shot: &Shot, reason: CutReason) -> Cut {
        Cut {
            first: plan.items[shot.items[0]].source.clone(),
            at: shot.time,
            reason,
        }
    }
}

/// Une photo de la carte : une image, ou une paire RAW+JPEG (même dossier, même nom),
/// jamais séparée d'une séance à l'autre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// Heure de prise de vue (la plus ancienne des images de la paire).
    pub time: SystemTime,
    /// Ses images, rangs dans [`Plan::items`].
    pub items: Vec<usize>,
}

/// Une séance d'une carte (#507, #600) : des photos prises d'affilée, entre deux
/// coupures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Jour « AAAA-MM-JJ » de sa première photo (heure locale, coupé à `day_cut`).
    pub day: String,
    /// Heure de prise de vue de sa première photo.
    pub start: SystemTime,
    /// Heure de prise de vue de sa dernière photo.
    pub end: SystemTime,
    /// Pourquoi elle commence là (`None` : la première de la carte).
    pub reason: Option<CutReason>,
    /// Ses images, rangs dans [`Plan::items`], dans l'ordre de prise de vue (une paire à
    /// la suite).
    pub items: Vec<usize>,
    /// Nom de dossier proposé, voir [`Session::folder`].
    folder: String,
}

impl Session {
    /// Nom de dossier proposé : le jour et `_` à compléter, comme [`suggest_folder`] ;
    /// avec l'heure de début quand d'autres séances de la carte sont du même jour
    /// (`2026-11-25_0900_`, `2026-11-25_1300_`, choix du 26/11/2026).
    pub fn folder(&self) -> String {
        self.folder.clone()
    }

    /// Nom court : le jour, et l'heure de début quand le jour en a plusieurs (le dossier
    /// proposé sans le `_` final). Ce que `--session` reconnaît.
    pub fn name(&self) -> &str {
        self.folder.trim_end_matches('_')
    }
}

/// Noms de dossier proposés (#600) : le jour, avec l'heure de début quand d'autres séances
/// sont du même jour ; deux séances qui commencent à la même minute (deux personnes
/// photographiées en alternance) : `-2`, `-3`… pour ne jamais copier deux séances dans le
/// même dossier.
fn name_sessions(sessions: &mut [Session]) {
    let mut taken: HashSet<String> = HashSet::new();
    for i in 0..sessions.len() {
        let shared = sessions
            .iter()
            .enumerate()
            .any(|(j, s)| j != i && s.day == sessions[i].day);
        let base = if shared {
            format!("{}_{}", sessions[i].day, clock(sessions[i].start))
        } else {
            sessions[i].day.clone()
        };
        let mut name = base.clone();
        let mut n = 2;
        while !taken.insert(name.clone()) {
            name = format!("{base}-{n}");
            n += 1;
        }
        sessions[i].folder = format!("{name}_");
    }
}

/// Heure locale « HHMM » de `t`.
fn clock(t: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(t)
        .format("%H%M")
        .to_string()
}

/// Jour de prise de vue de `t` (heure locale ; avant `day_cut` heures, la veille).
fn shooting_day(t: SystemTime, day_cut: u32) -> String {
    let local = chrono::DateTime::<chrono::Local>::from(t)
        - chrono::Duration::hours(i64::from(day_cut.min(23)));
    local.format("%Y-%m-%d").to_string()
}

impl Plan {
    /// Les photos de la carte dans l'ordre de prise de vue (à égalité, de la carte) ; une
    /// paire RAW+JPEG est une photo.
    pub fn shots(&self) -> Vec<Shot> {
        use std::collections::HashMap;
        let mut by_stem: HashMap<PathBuf, usize> = HashMap::new();
        let mut shots: Vec<Shot> = Vec::new();
        for (i, item) in self.items.iter().enumerate() {
            let stem = item.source.with_extension("");
            match by_stem.get(&stem) {
                Some(&s) => {
                    let shot = &mut shots[s];
                    shot.items.push(i);
                    shot.time = shot.time.min(item.modified);
                }
                None => {
                    by_stem.insert(stem, shots.len());
                    shots.push(Shot {
                        time: item.modified,
                        items: vec![i],
                    });
                }
            }
        }
        shots.sort_by_key(|s| (s.time, s.items[0]));
        shots
    }

    /// Coupures proposées (#600) : à chaque changement de jour (`split_days`, coupé à
    /// `day_cut`) et là où la prise de vue s'est arrêtée au moins `split_pause_minutes`.
    /// Au-delà de `max_sessions` séances, les jours d'abord, puis les plus longues pauses.
    pub fn proposed_cuts(&self, settings: &OffloadSettings) -> Vec<Cut> {
        let shots = self.shots();
        let pause = Duration::from_secs(u64::from(settings.split_pause_minutes) * 60);
        let mut cuts: Vec<Cut> = shots
            .windows(2)
            .filter_map(|w| {
                let (a, b) = (w[0].time, w[1].time);
                let gap = b.duration_since(a).unwrap_or_default();
                let reason = if settings.split_days
                    && shooting_day(a, settings.day_cut) != shooting_day(b, settings.day_cut)
                {
                    CutReason::Day
                } else if settings.split_pause_minutes > 0 && gap >= pause {
                    CutReason::Pause(gap)
                } else {
                    return None;
                };
                Some(Cut::before(self, &w[1], reason))
            })
            .collect();
        let max = settings.max_sessions.max(1) - 1;
        if cuts.len() > max {
            let rank = |c: &Cut| match c.reason {
                CutReason::Day => Duration::MAX,
                CutReason::Pause(d) => d,
                CutReason::Chosen | CutReason::Grouped => Duration::ZERO,
            };
            cuts.sort_by_key(|c| std::cmp::Reverse(rank(c)));
            cuts.truncate(max);
            cuts.sort_by_key(|c| c.at);
        }
        cuts
    }

    /// La carte coupée en séances aux coupures proposées (#507, #600), de la plus
    /// ancienne à la plus récente.
    pub fn sessions(&self, settings: &OffloadSettings) -> Vec<Session> {
        self.sessions_at(&self.proposed_cuts(settings), settings.day_cut)
    }

    /// La carte coupée en séances à `cuts` (dans n'importe quel ordre ; une coupure avant
    /// la première photo, en double ou sur un fichier absent ne fait rien) : une séance
    /// commence à chaque photo désignée. Une paire RAW+JPEG reste entière.
    pub fn sessions_at(&self, cuts: &[Cut], day_cut: u32) -> Vec<Session> {
        use std::collections::HashMap;
        let starts: HashMap<&Path, CutReason> =
            cuts.iter().map(|c| (c.first.as_path(), c.reason)).collect();
        let mut sessions: Vec<Session> = Vec::new();
        for shot in self.shots() {
            let reason = shot
                .items
                .iter()
                .find_map(|&i| starts.get(self.items[i].source.as_path()).copied());
            match sessions.last_mut() {
                Some(session) if reason.is_none() => {
                    session.end = shot.time;
                    session.items.extend(&shot.items);
                }
                _ => sessions.push(Session {
                    day: shooting_day(shot.time, day_cut),
                    start: shot.time,
                    end: shot.time,
                    reason: reason.filter(|_| !sessions.is_empty()),
                    items: shot.items.clone(),
                    folder: String::new(),
                }),
            }
        }
        name_sessions(&mut sessions);
        sessions
    }

    /// La carte en séances données une à une (#600 : photos regroupées à la main, qui ne
    /// se suivent pas forcément) : pour chacune, les fichiers de ses images (une image
    /// d'une paire suffit : la paire entière suit) et pourquoi elle commence là. Rangées
    /// par l'heure de leur première photo, leurs images dans l'ordre de prise de vue ; une
    /// séance vide disparaît, une image citée deux fois va dans la première, une image
    /// citée nulle part est laissée de côté.
    pub fn sessions_of(
        &self,
        parts: &[(Vec<PathBuf>, Option<CutReason>)],
        day_cut: u32,
    ) -> Vec<Session> {
        use std::collections::HashMap;
        let part_of: HashMap<&Path, usize> = parts
            .iter()
            .enumerate()
            .rev()
            .flat_map(|(k, (files, _))| files.iter().map(move |f| (f.as_path(), k)))
            .collect();
        let mut grouped: Vec<Vec<Shot>> = vec![Vec::new(); parts.len()];
        for shot in self.shots() {
            if let Some(k) = shot
                .items
                .iter()
                .filter_map(|&i| part_of.get(self.items[i].source.as_path()).copied())
                .min()
            {
                grouped[k].push(shot);
            }
        }
        let mut sessions: Vec<Session> = grouped
            .into_iter()
            .zip(parts)
            .filter(|(shots, _)| !shots.is_empty())
            .map(|(shots, (_, reason))| Session {
                day: shooting_day(shots[0].time, day_cut),
                start: shots[0].time,
                end: shots[shots.len() - 1].time,
                reason: *reason,
                items: shots.iter().flat_map(|s| s.items.iter().copied()).collect(),
                folder: String::new(),
            })
            .collect();
        sessions.sort_by_key(|s| (s.start, s.items[0]));
        if let Some(first) = sessions.first_mut() {
            first.reason = None;
        }
        name_sessions(&mut sessions);
        sessions
    }

    /// Le même inventaire restreint aux images que `keep` garde (séances ou photos
    /// choisies, #507) : copier, vérifier, supprimer de la carte ensuite ne touchent
    /// qu'elles.
    pub fn subset(&self, keep: impl Fn(&Item) -> bool) -> Plan {
        Plan {
            source: self.source.clone(),
            items: self.items.iter().filter(|i| keep(i)).cloned().collect(),
            ignored: self.ignored,
        }
    }
}

/// Inventaire de la carte `source` (toute la profondeur) ; marque les fichiers déjà
/// déchargés d'après `history`.
pub fn plan(source: &Path, history: &History) -> io::Result<Plan> {
    let files = media::scan(source, usize::MAX)?;
    // Dossiers cachés écartés comme par `media::scan` (données de tri `.tri` d'une carte
    // ouverte directement) : pas comptés parmi les fichiers ignorés.
    let all = walkdir::WalkDir::new(source)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !media::is_hidden_dir(e))
        .flatten()
        .filter(|e| e.file_type().is_file())
        .count();
    let mut items = Vec::with_capacity(files.len());
    for MediaFile { path, kind } in files {
        let meta = fs::metadata(&path)?;
        let mut item = Item {
            source: path,
            size: meta.len(),
            modified: meta.modified().unwrap_or(UNIX_EPOCH),
            kind,
            known: false,
        };
        item.known = history.contains(&item);
        items.push(item);
    }
    Ok(Plan {
        source: source.to_path_buf(),
        ignored: all.saturating_sub(items.len()),
        items,
    })
}

/// Nom de dossier de séance proposé : `AAAA-MM-JJ_`, d'après la date de prise de vue de
/// la plus récente image à copier (lue dans ses métadonnées, heure locale ; à défaut, sa
/// date de modification en UTC) ; s'il n'y a rien à copier (carte déjà déchargée), de la
/// plus récente de la carte. La plus récente (retour du 12/11/2026, sur une carte de
/// plusieurs séances : la plus ancienne datait le dossier d'une séance déjà reprise). Le `_` final invite à compléter (« _Self ») ; il est retiré
/// s'il reste seul ([`destination`]). L'année, si on la veut, va dans la racine
/// (`…/Sources/2026`, retour du 17/10/2026). `None` si la carte est vide.
pub fn suggest_folder(plan: &Plan, settings: &OffloadSettings) -> Option<String> {
    let newest = plan
        .to_copy(settings)
        .max_by_key(|i| i.modified)
        .or_else(|| plan.items.iter().max_by_key(|i| i.modified))?;
    let file = MediaFile {
        path: newest.source.clone(),
        kind: newest.kind,
    };
    let date = crate::metadata::read(&file)
        .ok()
        .and_then(|m| m.date)
        .and_then(|d| d.get(0..10).map(str::to_string))
        .unwrap_or_else(|| utc_date(newest.modified));
    Some(format!("{date}_"))
}

/// Images à copier déjà présentes dans `destination` (même nom, même taille) : (nombre,
/// octets). Indication rapide avant la copie (pas d'empreinte : la copie, elle, compare
/// les contenus et ignore les vrais doublons).
pub fn already_in(plan: &Plan, settings: &OffloadSettings, destination: &Path) -> (usize, u64) {
    plan.to_copy(settings)
        .filter(|item| {
            item.source.file_name().is_some_and(|name| {
                fs::metadata(destination.join(name)).is_ok_and(|m| m.len() == item.size)
            })
        })
        .fold((0, 0), |(n, bytes), item| (n + 1, bytes + item.size))
}

/// Vrai si la carte `card` a des images à copier qui ne sont pas déjà dans la séance
/// `session` (même nom, même taille, [`already_in`]) : une carte revenue sans être
/// retirée (remontée par le système après son éjection) n'a rien de nouveau, la boîte de
/// la carte suivante (issue n° 37) ne se rouvre pas pour elle. Carte illisible : vrai
/// (la boîte dira pourquoi).
pub fn has_news(
    card: &Path,
    session: &Path,
    settings: &OffloadSettings,
    history: &History,
) -> bool {
    let Ok(plan) = plan(card, history) else {
        return true;
    };
    let (present, _) = already_in(&plan, settings, session);
    plan.to_copy(settings).count() > present
}

/// Racine des déchargements : celle du dernier déchargement (fichier `offload-root` du
/// dossier de données `data`), sinon `[offload] destination`. Persistante d'un
/// déchargement à l'autre (retour du 17/10/2026).
pub fn root(settings: &OffloadSettings, data: Option<&Path>) -> String {
    data.and_then(|d| fs::read_to_string(d.join("offload-root")).ok())
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| settings.destination.clone())
}

/// Mémorise `root` comme racine des prochains déchargements (voir [`root`]).
pub fn remember_root(data: &Path, root: &str) -> io::Result<()> {
    fs::create_dir_all(data)?;
    fs::write(data.join("offload-root"), root.trim())
}

/// Racine des sauvegardes (#735), comme [`root`] : celle du dernier déchargement (fichier
/// `offload-backup-root` du dossier de données `data`), sinon
/// `[offload] backup_destination`.
pub fn backup_root(settings: &OffloadSettings, data: Option<&Path>) -> String {
    data.and_then(|d| fs::read_to_string(d.join("offload-backup-root")).ok())
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| settings.backup_destination.clone())
}

/// Mémorise `root` comme racine des prochaines sauvegardes (voir [`backup_root`]).
pub fn remember_backup_root(data: &Path, root: &str) -> io::Result<()> {
    fs::create_dir_all(data)?;
    fs::write(data.join("offload-backup-root"), root.trim())
}

/// La sauvegarde est-elle demandée ? Le choix du dernier déchargement fait depuis
/// l'interface (fichier `offload-backup-on` du dossier de données `data`), sinon
/// `[offload] backup`.
pub fn backup_on(settings: &OffloadSettings, data: Option<&Path>) -> bool {
    data.and_then(|d| fs::read_to_string(d.join("offload-backup-on")).ok())
        .map_or(settings.backup, |on| on.trim() == "1")
}

/// Mémorise le choix de sauvegarder ou non (voir [`backup_on`]).
pub fn remember_backup_on(data: &Path, on: bool) -> io::Result<()> {
    fs::create_dir_all(data)?;
    fs::write(data.join("offload-backup-on"), if on { "1" } else { "0" })
}

/// Dossier de sauvegarde d'une séance : `root` / `folder`, comme [`destination`]. Erreur
/// si `root` n'existe pas : une racine de sauvegarde n'est jamais créée (décidé le
/// 21/12/2026 : un partage non monté ne doit pas devenir un dossier local qui se remplit
/// à sa place), seul le dossier de la séance l'est, dessous.
pub fn backup_destination(root: &Path, folder: &str) -> io::Result<PathBuf> {
    if root.as_os_str().is_empty() || !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            crate::t!("offload-backup-missing", path = root.display().to_string()),
        ));
    }
    destination(root, folder)
}

/// Date UTC « AAAA-MM-JJ » (calendrier grégorien, sans dépendance de dates).
fn utc_date(t: SystemTime) -> String {
    let days = (t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400) as i64;
    // Algorithme de H. Hinnant (days_from_civil inversé).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Dossier de destination : `root` / `folder`, sans `_` ni espaces en fin de nom (un
/// suffixe proposé mais laissé vide) ; vide : `root` lui-même. Erreur si `folder` est
/// absolu ou remonte (`..`) : on ne copie que sous la racine.
pub fn destination(root: &Path, folder: &str) -> io::Result<PathBuf> {
    let folder = folder.trim().trim_end_matches(['_', ' ', '-']);
    // Sans dossier de séance : dans la racine même (#281 : « décharger ici » dans un
    // dossier qu'on vient de créer).
    if folder.is_empty() {
        return Ok(root.to_path_buf());
    }
    let relative = Path::new(folder);
    let invalid = relative.is_absolute()
        || relative
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)));
    if invalid {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("nom de dossier invalide : « {folder} »"),
        ));
    }
    Ok(root.join(relative))
}

/// Avancement d'un déchargement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Fichiers traités (copiés, ignorés ou en erreur).
    pub files_done: usize,
    /// Fichiers à traiter (sans ceux laissés sur la carte, `raw_only`).
    pub files_total: usize,
    /// Octets traités : copiés, ou comptés d'un coup pour un fichier passé (déjà
    /// déchargé, copie identique présente) ou en erreur, pour que la barre suive les
    /// fichiers (#101).
    pub bytes_done: u64,
    /// Octets de tous les fichiers à traiter (ceux passés compris).
    pub bytes_total: u64,
    /// Fichier en cours.
    pub current: Option<PathBuf>,
    /// Ce qui se fait (#470 : une copie vers une clé USB restée à 0 % ; dire où elle en
    /// est permet de savoir si c'est lent ou bloqué, et où).
    pub phase: Phase,
    /// La sauvegarde du fichier est en cours (#735), sa copie étant faite.
    pub backup: bool,
}

/// Étape en cours d'un déchargement ([`Progress::phase`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// Avant la copie : dossier de séance, cache gardé sur le disque de destination.
    #[default]
    Preparing,
    /// Copie d'un fichier (lecture sur la carte, écriture).
    Writing,
    /// Écriture forcée sur le disque (`sync_all`) : longue sur une clé lente.
    Syncing,
    /// Relecture de la copie pour la vérifier.
    Verifying,
}

/// Bilan d'un déchargement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Dossier de destination.
    pub destination: PathBuf,
    /// Copies réussies (et vérifiées si demandé) : (original, copie).
    pub copied: Vec<(PathBuf, PathBuf)>,
    /// Ignorés : déjà déchargés (historique), ou copie identique déjà présente.
    pub skipped: Vec<PathBuf>,
    /// Parmi les ignorés, ceux dont une copie **identique** (empreinte comparée) est dans
    /// la destination : (original, copie). Supprimables de la carte comme les copiés ;
    /// pas ceux que seul l'historique global connaît (vérifiés nulle part).
    pub already_there: Vec<(PathBuf, PathBuf)>,
    /// Laissés sur la carte par choix (`raw_only` : les images plates).
    pub left: Vec<PathBuf>,
    /// Échecs : (original, message).
    pub errors: Vec<(PathBuf, String)>,
    /// Interrompu à la demande.
    pub cancelled: bool,
    /// Arrêté faute de place dans la destination, à la demande de l'utilisateur
    /// ([`OutOfSpace`]) : les fichiers restants sont sur la carte, ni copiés ni en erreur.
    pub out_of_space: bool,
    /// Copies relues et comparées pendant ce déchargement (`[offload] verify`) : sinon
    /// [`delete_sources`] compare lui-même les contenus avant de supprimer.
    pub verified: bool,
    /// Dossier de sauvegarde (#735), si une sauvegarde était demandée.
    pub backup: Option<PathBuf>,
    /// Sauvegardes faites (et vérifiées si demandé), ou déjà là à l'identique :
    /// (original, sauvegarde). Avec une sauvegarde demandée, seuls ces originaux sont
    /// supprimables de la carte.
    pub backed_up: Vec<(PathBuf, PathBuf)>,
    /// Durée.
    pub elapsed: Duration,
}

impl Report {
    /// Sauvegarde de l'original `source`, si elle est faite ; `None` aussi sans
    /// sauvegarde demandée.
    pub fn backup_of(&self, source: &Path) -> Option<&Path> {
        self.backed_up
            .iter()
            .find(|(s, _)| s == source)
            .map(|(_, b)| b.as_path())
    }

    /// Vrai si l'original `source` peut manquer de sauvegarde : aucune n'était demandée,
    /// ou la sienne est faite.
    /// Verse au bilan celui de la sauvegarde ([`Backup::finish`]) : ce qui est sauvegardé,
    /// ses erreurs, son interruption. Sans cela, rien n'est tenu pour sauvegardé.
    pub fn absorb_backup(&mut self, saved: Saved) {
        self.backed_up.extend(saved.backed_up);
        self.errors.extend(saved.errors);
        self.cancelled |= saved.cancelled;
    }

    fn backup_safe(&self, source: &Path) -> bool {
        self.backup.is_none() || self.backup_of(source).is_some()
    }

    /// Ajoute le bilan `other` d'une autre séance de la même carte (#507 : un dossier par
    /// séance, copiées l'une après l'autre) : listes mises bout à bout, durées additionnées ;
    /// la destination devient la sienne (la dernière séance, la plus récente).
    pub fn absorb(&mut self, other: Report) {
        self.destination = other.destination;
        self.backup = other.backup.or(self.backup.take());
        self.backed_up.extend(other.backed_up);
        self.copied.extend(other.copied);
        self.skipped.extend(other.skipped);
        self.already_there.extend(other.already_there);
        self.left.extend(other.left);
        self.errors.extend(other.errors);
        self.cancelled |= other.cancelled;
        self.out_of_space |= other.out_of_space;
        self.elapsed += other.elapsed;
    }
}

/// La destination est pleine (issue du 12/11/2026 : le déchargement échouait sans rien
/// dire, chaque fichier suivant en erreur) : [`run`] s'arrête sur le fichier qui n'a pas
/// tenu et demande quoi faire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutOfSpace {
    /// Dossier de destination.
    pub destination: PathBuf,
    /// Fichier qui n'a pas pu être copié (réessayé en premier).
    pub file: PathBuf,
    /// Fichiers déjà copiés (ou trouvés identiques) pendant ce déchargement.
    pub copied: usize,
    /// Fichiers restant à copier, celui-ci compris.
    pub left: usize,
    /// Octets restant à copier, celui-ci compris (sans ceux déjà déchargés à ignorer).
    pub needed: u64,
    /// Place libre dans la destination (`None` : inconnue).
    pub free: Option<u64>,
}

/// Vrai si `e` dit que la destination est pleine (disque plein ou quota dépassé).
pub fn is_out_of_space(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    )
}

/// Place libre (octets) pour un utilisateur ordinaire sur le disque de `path`, ou du
/// premier dossier existant au-dessus (une destination pas encore créée).
pub fn free_space(path: &Path) -> io::Result<u64> {
    let existing = path
        .ancestors()
        .find(|p| p.exists())
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    free_space_of(existing)
}

#[cfg(unix)]
fn free_space_of(path: &Path) -> io::Result<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY : chemin terminé par un zéro, structure de sortie de la bonne taille.
    if unsafe { libc::statvfs(c.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY : remplie par `statvfs`, qui a réussi.
    let stat = unsafe { stat.assume_init() };
    #[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
    Ok(u64::from(stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
}

#[cfg(windows)]
fn free_space_of(path: &Path) -> io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0u64;
    // SAFETY : chemin UTF-16 terminé par un zéro ; seule la place libre est demandée.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(free)
}

/// Copie les images de `plan` dans `destination` (créé au besoin), à plat (les
/// sous-dossiers de la carte, `DCIM/100_FUJI`…, ne sont pas reproduits). Un nom déjà pris
/// par un *autre* fichier reçoit un suffixe (`DSCF0001-2.RAF`) ; une copie identique déjà
/// présente est ignorée. `cancel` interrompt entre deux fichiers (la copie en cours est
/// abandonnée et effacée). `copied` reçoit (fichier de la carte, copie) dès que la copie est faite (et
/// vérifiée), ou trouvée identique dans la destination : de quoi calculer ses aperçus
/// pendant la suite de la copie.
///
/// Destination pleine : `full` est appelé (il peut attendre la réponse de
/// l'utilisateur) ; `true` réessaie le même fichier (de la place a été faite), `false`
/// arrête là ([`Report::out_of_space`]).
///
/// `backup` (#735) : la sauvegarde ([`Backup`]) et le dossier où elle écrit aussi chaque
/// fichier, à partir de sa copie (la carte n'est lue qu'une fois), vérifié de la même
/// façon. Elle se fait **en tâche de fond** (retour du 21/12/2026 : un NAS lent ne doit
/// pas ralentir le déchargement) : `run` rend la main dès que les copies sont faites,
/// [`Backup::finish`] attend la fin des sauvegardes, à verser au bilan
/// ([`Report::absorb_backup`]) avant toute suppression de la carte. Un fichier déjà dans
/// la destination y est sauvegardé aussi (une sauvegarde manquée se rattrape en
/// redéchargeant la carte) ; pas ceux que seul l'historique global connaît. La racine des
/// sauvegardes doit exister ([`backup_destination`]).
#[allow(clippy::too_many_arguments)]
pub fn run(
    plan: &Plan,
    destination: &Path,
    backup: Option<(&Backup, &Path)>,
    settings: &OffloadSettings,
    history: &mut History,
    cancel: &AtomicBool,
    mut progress: impl FnMut(&Progress),
    mut copied: impl FnMut(&Path, &Path),
    mut full: impl FnMut(&OutOfSpace) -> bool,
) -> Report {
    let start = std::time::Instant::now();
    let mut report = Report {
        destination: destination.to_path_buf(),
        verified: settings.verify,
        backup: backup.map(|(_, dir)| dir.to_path_buf()),
        ..Report::default()
    };
    // Les images laissées sur la carte (`raw_only`) ne comptent pas dans l'avancement.
    let (todo, left): (Vec<&Item>, Vec<&Item>) =
        plan.items.iter().partition(|i| selected(i, settings));
    report.left = left.into_iter().map(|i| i.source.clone()).collect();
    let mut p = Progress {
        files_total: todo.len(),
        bytes_total: todo.iter().map(|i| i.size).sum::<u64>(),
        ..Progress::default()
    };
    // Octets des fichiers déjà traités : la barre repart de là après chaque fichier,
    // quelle qu'en soit l'issue.
    let mut processed = 0;
    if let Err(e) = fs::create_dir_all(destination) {
        report
            .errors
            .push((destination.to_path_buf(), e.to_string()));
        report.elapsed = start.elapsed();
        return report;
    }
    if let Some((_, dir)) = backup {
        let made = if dir == destination {
            Err(io::Error::other(crate::t!("offload-backup-same")))
        } else {
            fs::create_dir_all(dir)
        };
        if let Err(e) = made {
            report.errors.push((dir.to_path_buf(), e.to_string()));
            report.elapsed = start.elapsed();
            return report;
        }
    }
    let to_copy = |i: &&&Item| !(settings.skip_known && i.known);
    for (at, item) in todo.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            report.cancelled = true;
            break;
        }
        p.current = Some(item.source.clone());
        p.phase = Phase::Writing;
        progress(&p);
        if settings.skip_known && item.known {
            report.skipped.push(item.source.clone());
        } else {
            let rest = todo[at..].iter().filter(to_copy);
            let rest = (rest.clone().count(), rest.map(|i| i.size).sum::<u64>());
            let done = report.copied.len() + report.already_there.len();
            let outcome = copy_or_ask(
                item,
                destination,
                settings.verify,
                cancel,
                &mut p,
                &mut progress,
                &mut full,
                processed,
                done,
                rest,
            );
            let Some(outcome) = outcome else {
                report.out_of_space = true;
                break;
            };
            let copy = match outcome {
                Ok(Outcome::Copied(copy)) => {
                    if let Err(e) = history.record(item, &copy) {
                        report
                            .errors
                            .push((item.source.clone(), format!("historique : {e}")));
                    }
                    copied(&item.source, &copy);
                    report.copied.push((item.source.clone(), copy.clone()));
                    Some(copy)
                }
                Ok(Outcome::AlreadyThere(copy)) => {
                    let _ = history.record(item, &copy);
                    copied(&item.source, &copy);
                    report.skipped.push(item.source.clone());
                    report
                        .already_there
                        .push((item.source.clone(), copy.clone()));
                    Some(copy)
                }
                Err(e) if cancel.load(Ordering::Relaxed) => {
                    let _ = e;
                    report.cancelled = true;
                    break;
                }
                Err(e) => {
                    report.errors.push((item.source.clone(), e.to_string()));
                    None
                }
            };
            // Sa sauvegarde, à partir de la copie (vérifiée) : la carte n'est pas relue,
            // et la copie suivante n'attend pas.
            if let (Some((worker, dir)), Some(copy)) = (backup, copy) {
                worker.queue(item, &copy, dir);
            }
        }
        p.files_done += 1;
        processed += item.size;
        p.bytes_done = processed;
    }
    p.current = None;
    progress(&p);
    report.elapsed = start.elapsed();
    report
}

/// Une sauvegarde à faire : le fichier de la carte, sa copie, le dossier de sauvegarde.
struct Job {
    item: Item,
    copy: PathBuf,
    dir: PathBuf,
}

/// Sauvegardes restant à faire, gardées d'un lancement à l'autre (retour du 21/12/2026 :
/// quitter avant la fin d'une longue sauvegarde, et qu'elle reprenne seule à partir des
/// copies locales, sans la carte). Un journal dans le dossier de données
/// (`offload-backup-pending.tsv`) : une ligne `+` par sauvegarde demandée, une ligne `-`
/// par sauvegarde faite ; ce qui reste est à reprendre ([`resume`]).
#[derive(Clone, Debug)]
pub struct Pending(PathBuf);

impl Pending {
    /// Le journal du dossier de données `data`.
    pub fn in_data(data: &Path) -> Pending {
        Pending(data.join("offload-backup-pending.tsv"))
    }

    fn note(&self, sign: char, copy: &Path, dir: &Path) {
        // Chemins non UTF-8 ou à tabulation : pas de reprise pour eux, rien de plus.
        let (Some(copy), Some(dir)) = (copy.to_str(), dir.to_str()) else {
            return;
        };
        if copy.contains(['\t', '\n']) || dir.contains(['\t', '\n']) {
            return;
        }
        if let Some(parent) = self.0.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.0)
        {
            let _ = file.write_all(format!("{sign}\t{copy}\t{dir}\n").as_bytes());
        }
    }

    /// Ce qui reste à sauvegarder : (copie locale, dossier de sauvegarde), dans l'ordre
    /// des demandes. Le journal est réécrit sans ce qui est fait.
    pub fn load(&self) -> Vec<(PathBuf, PathBuf)> {
        let Ok(text) = fs::read_to_string(&self.0) else {
            return Vec::new();
        };
        let mut left: Vec<(PathBuf, PathBuf)> = Vec::new();
        for line in text.lines() {
            let mut parts = line.splitn(3, '\t');
            let (Some(sign), Some(copy), Some(dir)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let entry = (PathBuf::from(copy), PathBuf::from(dir));
            left.retain(|e| *e != entry);
            if sign == "+" {
                left.push(entry);
            }
        }
        if left.is_empty() {
            let _ = fs::remove_file(&self.0);
        } else {
            let lines: String = left
                .iter()
                .map(|(copy, dir)| format!("+\t{}\t{}\n", copy.display(), dir.display()))
                .collect();
            let _ = crate::store::write_atomic(&self.0, lines.as_bytes());
        }
        left
    }
}

/// Reprise des sauvegardes restées en attente ([`resume`]).
pub struct Resumed {
    /// La sauvegarde relancée, s'il y a quelque chose à faire maintenant.
    pub backup: Option<Backup>,
    /// Fichiers qu'elle va sauvegarder.
    pub files: usize,
    /// Fichiers qui attendent encore : leur dossier de sauvegarde n'est pas là (partage
    /// non monté) ; repris à un prochain lancement.
    pub waiting: usize,
    /// Premier dossier de sauvegarde repris (pour le nommer).
    pub folder: Option<PathBuf>,
}

/// Reprend les sauvegardes de `pending` à partir des copies locales. Une copie qui
/// n'existe plus dans son dossier (photo supprimée depuis) est oubliée ; un dossier de
/// sauvegarde dont la racine manque attend, et n'est jamais créé à sa place.
pub fn resume(
    pending: &Pending,
    verify: bool,
    cancel: Arc<AtomicBool>,
    progress: impl FnMut(&Progress) + Send + 'static,
) -> Resumed {
    let mut jobs = Vec::new();
    let mut waiting = 0;
    for (copy, dir) in pending.load() {
        let Ok(meta) = fs::metadata(&copy) else {
            // Son dossier est là sans elle : supprimée ou déplacée, plus rien à faire.
            // Dossier absent (disque non branché ?) : elle attend.
            if copy.parent().is_some_and(Path::is_dir) {
                pending.note('-', &copy, &dir);
            }
            continue;
        };
        if !dir.parent().is_some_and(Path::is_dir) || fs::create_dir_all(&dir).is_err() {
            waiting += 1;
            continue;
        }
        jobs.push(Job {
            item: Item {
                source: copy.clone(),
                size: meta.len(),
                modified: meta.modified().unwrap_or(UNIX_EPOCH),
                kind: crate::media::kind_of(&copy).unwrap_or(MediaKind::Flat),
                known: false,
            },
            copy,
            dir,
        });
    }
    let files = jobs.len();
    let folder = jobs.first().map(|j| j.dir.clone());
    let backup = (files > 0).then(|| {
        let bytes = jobs.iter().map(|j| j.item.size).sum();
        let backup = Backup::start(
            files,
            bytes,
            verify,
            cancel,
            Some(pending.clone()),
            progress,
        );
        for job in jobs {
            let _ = backup.jobs.send(job);
        }
        backup
    });
    Resumed {
        backup,
        files,
        waiting,
        folder,
    }
}

/// Bilan d'une sauvegarde ([`Backup::finish`]).
#[derive(Debug, Default)]
pub struct Saved {
    /// (fichier de la carte, sa sauvegarde), vérifiée comme la copie.
    pub backed_up: Vec<(PathBuf, PathBuf)>,
    /// (fichier de la carte, erreur) : sauvegardes manquées.
    pub errors: Vec<(PathBuf, String)>,
    /// Interrompue avant la fin.
    pub cancelled: bool,
}

/// Sauvegarde en tâche de fond d'un déchargement (#735) : un fil qui copie dans le
/// dossier de sauvegarde chaque fichier que [`run`] vient de copier, pendant que `run`
/// passe au suivant. Sert à plusieurs `run` de suite (carte de plusieurs séances).
pub struct Backup {
    jobs: mpsc::Sender<Job>,
    worker: std::thread::JoinHandle<Saved>,
    pending: Option<Pending>,
}

impl Backup {
    /// Lance le fil. `files` et `bytes` : ce qui est attendu (l'avancement en part) ;
    /// `progress` est appelé depuis le fil, avec [`Progress::backup`] vrai. `cancel`
    /// arrête la sauvegarde au fichier en cours (rien de partiel ne reste). Faute de
    /// place, elle s'arrête là, sans question : l'erreur est au bilan. `pending` : le
    /// journal où noter ce qui est demandé et ce qui est fait ([`Pending`]) ; ce qu'une
    /// interruption ou une erreur laisse est repris plus tard ([`resume`]).
    pub fn start(
        files: usize,
        bytes: u64,
        verify: bool,
        cancel: Arc<AtomicBool>,
        pending: Option<Pending>,
        mut progress: impl FnMut(&Progress) + Send + 'static,
    ) -> Backup {
        let journal = pending.clone();
        let (jobs, queue) = mpsc::channel::<Job>();
        let worker = std::thread::spawn(move || {
            let mut saved = Saved::default();
            let mut p = Progress {
                files_total: files,
                bytes_total: bytes,
                backup: true,
                ..Progress::default()
            };
            let mut processed = 0;
            for job in queue {
                if cancel.load(Ordering::Relaxed) {
                    saved.cancelled = true;
                    break;
                }
                p.current = Some(job.copy.clone());
                p.phase = Phase::Writing;
                progress(&p);
                let twin = Item {
                    source: job.copy.clone(),
                    ..job.item.clone()
                };
                let source = job.item.source;
                match copy_one(&twin, &job.dir, verify, &cancel, &mut p, &mut progress) {
                    Ok(Outcome::Copied(to) | Outcome::AlreadyThere(to)) => {
                        if let Some(journal) = &journal {
                            journal.note('-', &job.copy, &job.dir);
                        }
                        saved.backed_up.push((source, to));
                    }
                    Err(_) if cancel.load(Ordering::Relaxed) => {
                        saved.cancelled = true;
                        break;
                    }
                    Err(e) => {
                        let full = is_out_of_space(&e);
                        saved.errors.push((
                            source,
                            crate::t!("offload-backup-failed", error = e.to_string()),
                        ));
                        if full {
                            break;
                        }
                    }
                }
                p.files_done += 1;
                processed += job.item.size;
                p.bytes_done = processed;
            }
            p.current = None;
            p.bytes_done = processed;
            progress(&p);
            saved
        });
        Backup {
            jobs,
            worker,
            pending,
        }
    }

    /// Ajoute la sauvegarde de `item`, à partir de sa copie `copy`, dans `dir`.
    fn queue(&self, item: &Item, copy: &Path, dir: &Path) {
        if let Some(pending) = &self.pending {
            pending.note('+', copy, dir);
        }
        // Fil arrêté (interruption, plus de place) : rien à faire de plus.
        let _ = self.jobs.send(Job {
            item: item.clone(),
            copy: copy.to_path_buf(),
            dir: dir.to_path_buf(),
        });
    }

    /// Attend la fin des sauvegardes en file, et rend leur bilan.
    pub fn finish(self) -> Saved {
        drop(self.jobs);
        self.worker.join().unwrap_or_else(|_| Saved {
            cancelled: true,
            ..Saved::default()
        })
    }
}

enum Outcome {
    Copied(PathBuf),
    AlreadyThere(PathBuf),
}

/// [`copy_one`] dans `dir` ; faute de place, `full` est interrogé : le même fichier est
/// réessayé, ou c'est fini (`None`). `restart` : octets où la barre repart, `done` et
/// `rest` (nombre, octets) : ce qui est fait et ce qui reste, pour la question.
#[allow(clippy::too_many_arguments)]
fn copy_or_ask(
    item: &Item,
    dir: &Path,
    verify: bool,
    cancel: &AtomicBool,
    p: &mut Progress,
    progress: &mut impl FnMut(&Progress),
    full: &mut impl FnMut(&OutOfSpace) -> bool,
    restart: u64,
    done: usize,
    rest: (usize, u64),
) -> Option<io::Result<Outcome>> {
    loop {
        match copy_one(item, dir, verify, cancel, p, progress) {
            Err(e) if is_out_of_space(&e) && !cancel.load(Ordering::Relaxed) => {
                p.bytes_done = restart;
                progress(p);
                let stop = OutOfSpace {
                    destination: dir.to_path_buf(),
                    file: item.source.clone(),
                    copied: done,
                    left: rest.0,
                    needed: rest.1,
                    free: free_space(dir).ok(),
                };
                if !full(&stop) {
                    return None;
                }
            }
            other => return Some(other),
        }
    }
}

/// Taille des lectures.
const CHUNK: usize = 1 << 20;

/// Empreinte BLAKE3 d'un fichier.
fn hash_file(path: &Path) -> io::Result<blake3::Hash> {
    let mut hasher = blake3::Hasher::new();
    let mut file = File::open(path)?;
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize())
}

fn copy_one(
    item: &Item,
    dir: &Path,
    verify: bool,
    cancel: &AtomicBool,
    p: &mut Progress,
    progress: &mut impl FnMut(&Progress),
) -> io::Result<Outcome> {
    let name = item
        .source
        .file_name()
        .ok_or_else(|| io::Error::other(crate::t!("offload-unnamed-file")))?;
    // Nom libre : le nom d'origine, ou un suffixe si un autre fichier l'occupe déjà.
    let mut target = dir.join(name);
    let mut n = 1;
    while target.exists() {
        if fs::metadata(&target)?.len() == item.size
            && hash_file(&target)? == hash_file(&item.source)?
        {
            return Ok(Outcome::AlreadyThere(target));
        }
        n += 1;
        let stem = Path::new(name)
            .file_stem()
            .unwrap_or(name)
            .to_string_lossy();
        let ext = Path::new(name)
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();
        target = dir.join(format!("{stem}-{n}{ext}"));
    }
    let tmp = dir.join(format!(
        ".{}.tri-tmp",
        target.file_name().unwrap().to_string_lossy()
    ));
    let result = (|| {
        #[cfg(test)]
        if tests::simulated_full() {
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        let mut input = File::open(&item.source)?;
        let mut output = File::create(&tmp)?;
        let mut hasher = blake3::Hasher::new();
        let mut buf = vec![0u8; CHUNK];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "interrompu"));
            }
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            output.write_all(&buf[..n])?;
            p.bytes_done += n as u64;
            progress(p);
        }
        p.phase = Phase::Syncing;
        progress(p);
        output.sync_all()?;
        output.set_modified(item.modified)?;
        drop(output);
        if verify {
            p.phase = Phase::Verifying;
            progress(p);
        }
        if verify && hash_file(&tmp)? != hasher.finalize() {
            return Err(io::Error::other(crate::t!("offload-verify-failed")));
        }
        fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map(|()| Outcome::Copied(target))
}

/// Supprime de la carte les images *laissées* par choix (`Report::left` : les JPEG avec
/// `raw_only`), qui n'ont pas été copiées. À ne faire que sur demande explicite
/// (`delete_left`). Renvoie les échecs.
///
/// Seulement celles dont le RAW (même dossier, même nom sans l'extension) a une copie
/// dans la destination, copiée pendant ce déchargement ou déjà là à l'identique : un JPEG
/// sans RAW, ou dont le RAW n'a pas pu être copié, reste sur la carte (revue du
/// 14/12/2026 : il n'existerait plus nulle part). Rien après un déchargement interrompu
/// ou arrêté faute de place.
pub fn delete_left(report: &Report) -> Vec<(PathBuf, String)> {
    if report.cancelled || report.out_of_space {
        return Vec::new();
    }
    let shot = |file: &Path| {
        Some((
            file.parent()?.to_path_buf(),
            file.file_stem()?.to_string_lossy().to_lowercase(),
        ))
    };
    let safe: HashSet<(PathBuf, String)> = report
        .copied
        .iter()
        .chain(&report.already_there)
        .filter(|(source, _)| report.backup_safe(source))
        .filter_map(|(source, _)| shot(source))
        .collect();
    report
        .left
        .iter()
        .filter(|file| shot(file).is_some_and(|s| safe.contains(&s)))
        .filter_map(|file| {
            fs::remove_file(file)
                .err()
                .map(|e| (file.clone(), e.to_string()))
        })
        .collect()
}

/// Supprime de la carte les originaux dont une copie vérifiée est dans la destination :
/// copiés pendant ce déchargement, et déjà présents à l'identique (empreinte comparée,
/// carte déchargée une seconde fois au même endroit). Jamais les échecs, les images
/// laissées (`raw_only`), ni celles que seul l'historique global connaît. À ne proposer
/// qu'après confirmation. Renvoie les échecs (carte protégée en écriture…).
///
/// Copies faites sans vérification (`[offload] verify = false`, [`Report::verified`]) :
/// leur contenu est comparé ici à l'original avant de le supprimer (revue du
/// 14/12/2026 : seule la taille l'était, une copie abîmée de même longueur faisait
/// supprimer l'original). Rien après un déchargement interrompu ou arrêté faute de place.
pub fn delete_sources(report: &Report) -> Vec<(PathBuf, String)> {
    if report.cancelled || report.out_of_space {
        return Vec::new();
    }
    let copied = report.copied.iter().map(|pair| (pair, !report.verified));
    let there = report.already_there.iter().map(|pair| (pair, false));
    copied
        .chain(there)
        .filter_map(|((source, copy), compare)| {
            // Sauvegarde demandée (#735) : l'original reste tant que la sienne n'est pas
            // faite, et toujours là, de même taille.
            let saved = match (&report.backup, report.backup_of(source)) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(_), Some(backup)) => fs::metadata(source)
                    .and_then(|s| fs::metadata(backup).map(|b| s.len() == b.len()))
                    .unwrap_or(false),
            };
            if !saved {
                return Some((source.clone(), crate::t!("offload-backup-not-done")));
            }
            // Dernière sécurité : la copie doit toujours être là, de même taille.
            let same = fs::metadata(source)
                .and_then(|s| fs::metadata(copy).map(|c| s.len() == c.len()))
                .unwrap_or(false)
                && (!compare
                    || matches!((hash_file(source), hash_file(copy)), (Ok(a), Ok(b)) if a == b));
            if !same {
                return Some((source.clone(), crate::t!("offload-copy-missing")));
            }
            fs::remove_file(source)
                .err()
                .map(|e| (source.clone(), e.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_splits_into_sessions_by_day_with_the_night_cut() {
        // #507 : deux séances sur la carte ; la soirée qui finit après minuit (avant
        // `day_cut`) reste dans la sienne, la paire RAW+JPEG aussi.
        use chrono::TimeZone;
        let at = |d: u32, h: u32, m: u32| -> SystemTime {
            chrono::Local
                .with_ymd_and_hms(2026, 11, d, h, m, 0)
                .unwrap()
                .into()
        };
        let item = |name: &str, t: SystemTime| Item {
            source: PathBuf::from("/carte/DCIM").join(name),
            size: 1,
            modified: t,
            kind: media::kind_of(Path::new(name)).unwrap(),
            known: false,
        };
        let plan = Plan {
            source: PathBuf::from("/carte"),
            items: vec![
                item("DSCF0001.RAF", at(12, 10, 0)),
                item("DSCF0002.RAF", at(12, 23, 30)),
                item("DSCF0003.RAF", at(13, 1, 15)),
                item("DSCF0003.JPG", at(13, 1, 15)),
                item("DSCF0004.RAF", at(14, 9, 0)),
            ],
            ignored: 0,
        };
        // Les jours seuls (la journée du 12 a 13 h de pause : coupée sinon, #600).
        let settings = OffloadSettings {
            split_pause_minutes: 0,
            ..OffloadSettings::default()
        };
        let sessions = plan.sessions(&settings);
        let days: Vec<&str> = sessions.iter().map(|s| s.day.as_str()).collect();
        assert_eq!(days, ["2026-11-12", "2026-11-14"]);
        assert_eq!(
            sessions[0].items,
            [0, 1, 2, 3],
            "la nuit compte pour la veille"
        );
        assert_eq!(sessions[0].folder(), "2026-11-12_");
        // Coupure à minuit : trois séances.
        let midnight = OffloadSettings {
            day_cut: 0,
            ..settings.clone()
        };
        assert_eq!(plan.sessions(&midnight).len(), 3);
        // Sans les jours, ni pause assez longue : une seule séance.
        let whole = OffloadSettings {
            split_days: false,
            split_pause_minutes: 0,
            ..settings.clone()
        };
        assert_eq!(plan.sessions(&whole).len(), 1);
        // Restreint à une séance : seulement ses images.
        let chosen: HashSet<PathBuf> = sessions[1]
            .items
            .iter()
            .map(|&i| plan.items[i].source.clone())
            .collect();
        let one = plan.subset(|i| chosen.contains(&i.source));
        assert_eq!(one.items.len(), 1);
        assert_eq!(one.items[0].source.file_name().unwrap(), "DSCF0004.RAF");
    }

    /// Une carte de test : (nom, jour de novembre, heure, minute) par image.
    fn timed_card(images: &[(&str, u32, u32, u32)]) -> Plan {
        use chrono::TimeZone;
        Plan {
            source: PathBuf::from("/carte"),
            items: images
                .iter()
                .map(|&(name, d, h, m)| Item {
                    source: PathBuf::from("/carte/DCIM").join(name),
                    size: 1,
                    modified: chrono::Local
                        .with_ymd_and_hms(2026, 11, d, h, m, 0)
                        .unwrap()
                        .into(),
                    kind: media::kind_of(Path::new(name)).unwrap(),
                    known: false,
                })
                .collect(),
            ignored: 0,
        }
    }

    #[test]
    fn a_long_pause_cuts_a_day_in_two_named_by_their_start() {
        // #600 : le matin à Bruxelles, l'après-midi à Anvers.
        let plan = timed_card(&[
            ("DSCF0001.RAF", 25, 9, 0),
            ("DSCF0002.RAF", 25, 10, 30),
            ("DSCF0003.RAF", 25, 13, 0),
            ("DSCF0003.JPG", 25, 13, 0),
            ("DSCF0004.RAF", 25, 14, 0),
            ("DSCF0005.RAF", 26, 9, 0),
        ]);
        let settings = OffloadSettings::default();
        let cuts = plan.proposed_cuts(&settings);
        assert_eq!(cuts.len(), 2);
        assert_eq!(
            cuts[0].reason,
            CutReason::Pause(Duration::from_secs(150 * 60))
        );
        assert_eq!(cuts[1].reason, CutReason::Day);
        let sessions = plan.sessions(&settings);
        let folders: Vec<String> = sessions.iter().map(Session::folder).collect();
        assert_eq!(
            folders,
            ["2026-11-25_0900_", "2026-11-25_1300_", "2026-11-26_"],
            "l'heure seulement quand le jour a plusieurs séances"
        );
        assert_eq!(sessions[1].items, [2, 3, 4], "la paire reste entière");
        assert_eq!(
            sessions[1].reason,
            Some(CutReason::Pause(Duration::from_secs(150 * 60)))
        );
        assert_eq!(sessions[0].reason, None);
        assert_eq!(sessions[1].name(), "2026-11-25_1300");
        // Une pause plus courte que le réglage ne coupe pas.
        let long = OffloadSettings {
            split_pause_minutes: 180,
            ..settings.clone()
        };
        assert_eq!(plan.sessions(&long).len(), 2);
    }

    #[test]
    fn chosen_cuts_split_anywhere_but_never_a_pair() {
        let plan = timed_card(&[
            ("DSCF0002.RAF", 25, 9, 10),
            ("DSCF0001.RAF", 25, 9, 0),
            ("DSCF0002.JPG", 25, 9, 11),
            ("DSCF0003.RAF", 25, 9, 20),
        ]);
        let shots = plan.shots();
        assert_eq!(shots.len(), 3, "une paire est une photo");
        assert_eq!(shots[0].items, [1], "dans l'ordre de prise de vue");
        assert_eq!(shots[1].items, [0, 2]);
        let cut = |shot: &Shot| Cut::before(&plan, shot, CutReason::Chosen);
        // Coupure sur le JPEG de la paire : la paire entière passe à la suivante ; une
        // coupure avant la première photo ou en double ne fait rien.
        let on_jpeg = Cut {
            first: plan.items[2].source.clone(),
            ..cut(&shots[1])
        };
        let sessions = plan.sessions_at(
            &[cut(&shots[2]), on_jpeg, cut(&shots[0]), cut(&shots[1])],
            4,
        );
        let items: Vec<&[usize]> = sessions.iter().map(|s| s.items.as_slice()).collect();
        assert_eq!(items, [&[1][..], &[0, 2], &[3]]);
        assert_eq!(sessions[0].reason, None);
        assert_eq!(sessions[2].reason, Some(CutReason::Chosen));
        assert_eq!(sessions[1].folder(), "2026-11-25_0910_");
    }

    #[test]
    fn a_cut_inside_a_burst_of_the_same_second_falls_where_placed() {
        // Une carte FAT date à 2 s près : trois photos de la même seconde.
        let plan = timed_card(&[
            ("A.RAF", 25, 9, 0),
            ("B.RAF", 25, 9, 0),
            ("C.RAF", 25, 9, 0),
        ]);
        let shots = plan.shots();
        let sessions = plan.sessions_at(&[Cut::before(&plan, &shots[1], CutReason::Chosen)], 4);
        let items: Vec<&[usize]> = sessions.iter().map(|s| s.items.as_slice()).collect();
        assert_eq!(items, [&[0][..], &[1, 2]]);
    }

    #[test]
    fn photos_grouped_by_hand_make_their_own_sessions() {
        // #600 : les portraits de deux personnes pris en alternance, un dossier chacune.
        let plan = timed_card(&[
            ("A1.RAF", 25, 10, 0),
            ("B1.RAF", 25, 10, 0),
            ("B1.JPG", 25, 10, 0),
            ("A2.RAF", 25, 10, 1),
            ("B2.RAF", 25, 10, 2),
            ("C.RAF", 26, 9, 0),
        ]);
        let files = |names: &[&str]| -> Vec<PathBuf> {
            names
                .iter()
                .map(|n| PathBuf::from("/carte/DCIM").join(n))
                .collect()
        };
        let sessions = plan.sessions_of(
            &[
                (files(&["A1.RAF", "A2.RAF", "C.RAF"]), None),
                (files(&["B1.JPG", "B2.RAF"]), Some(CutReason::Grouped)),
                // Une séance vide disparaît ; C est déjà dans la première.
                (files(&["C.RAF"]), Some(CutReason::Chosen)),
                (Vec::new(), Some(CutReason::Chosen)),
            ],
            4,
        );
        let items: Vec<&[usize]> = sessions.iter().map(|s| s.items.as_slice()).collect();
        assert_eq!(
            items,
            [&[0, 3, 5][..], &[1, 2, 4]],
            "la paire suit son JPEG"
        );
        assert_eq!(sessions[0].reason, None);
        assert_eq!(sessions[1].reason, Some(CutReason::Grouped));
        // Le même jour, à la même minute : jamais le même dossier.
        let folders: Vec<String> = sessions.iter().map(Session::folder).collect();
        assert_eq!(folders, ["2026-11-25_1000_", "2026-11-25_1000-2_"]);
    }

    #[test]
    fn too_many_cuts_keep_the_days_then_the_longest_pauses() {
        let plan = timed_card(&[
            ("A.RAF", 25, 9, 0),
            ("B.RAF", 25, 12, 0),
            ("C.RAF", 25, 18, 0),
            ("D.RAF", 26, 9, 0),
        ]);
        let settings = OffloadSettings {
            max_sessions: 3,
            ..OffloadSettings::default()
        };
        let cuts = plan.proposed_cuts(&settings);
        let reasons: Vec<CutReason> = cuts.iter().map(|c| c.reason).collect();
        assert_eq!(
            reasons,
            [
                CutReason::Pause(Duration::from_secs(6 * 3600)),
                CutReason::Day
            ]
        );
    }

    #[test]
    fn a_forgotten_card_is_no_longer_known_and_other_lines_stay() {
        // #602 : oublier une carte de test, sans toucher au reste de l'historique.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("offload-history.tsv");
        let mut history = History::open(&path).unwrap();
        let plan = timed_card(&[("A.RAF", 25, 9, 0), ("B.RAF", 25, 9, 1)]);
        let other = timed_card(&[("Z.RAF", 20, 9, 0)]);
        for item in plan.items.iter().chain(&other.items) {
            history.record(item, Path::new("/copie")).unwrap();
        }
        fs::write(
            &path,
            fs::read_to_string(&path).unwrap() + "ligne étrange\n",
        )
        .unwrap();
        assert_eq!(history.forget(&plan.items[..1]).unwrap(), 1);
        assert!(!history.contains(&plan.items[0]) && history.contains(&plan.items[1]));
        // Relu du fichier : oubliée là aussi, le reste intact.
        let reread = History::open(&path).unwrap();
        assert!(!reread.contains(&plan.items[0]));
        assert!(reread.contains(&plan.items[1]) && reread.contains(&other.items[0]));
        assert!(fs::read_to_string(&path).unwrap().contains("ligne étrange"));
        // Rien à oublier : rien d'écrit.
        assert_eq!(history.forget(&plan.items[..1]).unwrap(), 0);
    }

    #[test]
    fn old_history_entries_go_to_the_archive() {
        // #604 : les entrées des photos plus anciennes que le réglage partent dans
        // l'archive ; les autres et les lignes illisibles restent.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("offload-history.tsv");
        let mut history = History::open(&path).unwrap();
        let old = timed_card(&[("A.RAF", 1, 9, 0)]);
        let new = timed_card(&[("B.RAF", 25, 9, 0)]);
        history
            .record(&old.items[0], Path::new("/copie/A.RAF"))
            .unwrap();
        history
            .record(&new.items[0], Path::new("/copie/B.RAF"))
            .unwrap();
        fs::write(
            &path,
            fs::read_to_string(&path).unwrap() + "ligne étrange\n",
        )
        .unwrap();
        let before = new.items[0].modified - Duration::from_secs(86400);
        assert_eq!(history.purge(before, true).unwrap(), 1, "à l'essai");
        assert!(history.contains(&old.items[0]), "rien touché à l'essai");
        assert_eq!(history.purge(before, false).unwrap(), 1);
        assert!(!history.contains(&old.items[0]) && history.contains(&new.items[0]));
        let archive = fs::read_to_string(archive_path(&path)).unwrap();
        assert!(archive.starts_with("A.RAF\t") && archive.contains("/copie/A.RAF"));
        let left = fs::read_to_string(&path).unwrap();
        assert!(
            left.contains("B.RAF") && left.contains("ligne étrange") && !left.contains("A.RAF")
        );
        // Une seconde fois : rien de plus, l'archive grandit sans rien perdre.
        assert_eq!(history.purge(before, false).unwrap(), 0);
        assert_eq!(fs::read_to_string(archive_path(&path)).unwrap(), archive);
    }

    thread_local! {
        /// Copies à faire échouer « disque plein » dans ce fil (tests de [`run`]).
        static FULL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// Vrai (et décompté) si la prochaine copie doit échouer faute de place.
    pub(super) fn simulated_full() -> bool {
        FULL.with(|f| {
            let n = f.get();
            f.set(n.saturating_sub(1));
            n > 0
        })
    }

    fn card(dir: &Path) -> Plan {
        let src = dir.join("carte");
        fs::create_dir_all(&src).unwrap();
        for (name, bytes) in [("A.RAF", 10), ("B.RAF", 20), ("C.RAF", 30)] {
            fs::write(src.join(name), vec![1u8; bytes]).unwrap();
        }
        plan(&src, &History::in_memory()).unwrap()
    }

    #[test]
    fn a_full_destination_asks_then_retries_the_same_file() {
        // 12/11/2026 : destination pleine, chaque fichier suivant échouait sans rien dire.
        // Ici, B ne tient pas deux fois : la question est posée deux fois, avec ce qui
        // reste (B et C), puis B est réessayé et tout est copié.
        let dir = tempfile::tempdir().unwrap();
        let plan = card(dir.path());
        let dest = dir.path().join("dest");
        let settings = OffloadSettings::default();
        let mut asked = Vec::new();
        let mut copies = 0;
        let report = run(
            &plan,
            &dest,
            None,
            &settings,
            &mut History::in_memory(),
            &AtomicBool::new(false),
            |_| {},
            |_, _| {
                copies += 1;
                if copies == 1 {
                    FULL.with(|f| f.set(2));
                }
            },
            |full| {
                asked.push((
                    full.file.file_name().unwrap().to_owned(),
                    full.copied,
                    full.left,
                    full.needed,
                ));
                assert!(full.free.is_some(), "place libre connue");
                true
            },
        );
        assert_eq!(asked.len(), 2);
        assert_eq!(asked[0], ("B.RAF".into(), 1, 2, 50));
        assert_eq!(report.copied.len(), 3, "tout copié après les essais");
        assert!(report.errors.is_empty() && !report.out_of_space);
    }

    #[test]
    fn the_progress_says_what_each_file_goes_through() {
        // #470 : une copie vers une clé USB restée à 0 % ; l'avancement dit l'étape
        // (copie, écriture sur le disque, vérification) de chaque fichier.
        let dir = tempfile::tempdir().unwrap();
        let plan = card(dir.path());
        let mut phases = Vec::new();
        run(
            &plan,
            &dir.path().join("dest"),
            None,
            &OffloadSettings::default(),
            &mut History::in_memory(),
            &AtomicBool::new(false),
            |p| {
                if phases.last() != Some(&p.phase) {
                    phases.push(p.phase);
                }
            },
            |_, _| {},
            |_| false,
        );
        let one = [Phase::Writing, Phase::Syncing, Phase::Verifying];
        assert_eq!(phases[..3], one, "{phases:?}");
        assert_eq!(phases.len(), 9, "trois fichiers : {phases:?}");
    }

    #[test]
    fn a_full_destination_can_be_given_up_and_leaves_the_rest_on_the_card() {
        let dir = tempfile::tempdir().unwrap();
        let plan = card(dir.path());
        let dest = dir.path().join("dest");
        let mut copies = 0;
        let report = run(
            &plan,
            &dest,
            None,
            &OffloadSettings::default(),
            &mut History::in_memory(),
            &AtomicBool::new(false),
            |_| {},
            |_, _| {
                copies += 1;
                FULL.with(|f| f.set(1));
            },
            |_| false,
        );
        assert!(report.out_of_space);
        assert_eq!(report.copied.len(), 1);
        assert!(report.errors.is_empty(), "ni erreur pour les autres");
        assert!(!report.cancelled);
        let left: Vec<_> = fs::read_dir(&dest)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, ["A.RAF"], "rien d'autre, pas de fichier temporaire");
    }

    #[test]
    fn free_space_is_read_up_to_an_existing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let free = free_space(&dir.path().join("pas/encore/créé")).unwrap();
        assert!(free > 0);
    }

    #[test]
    fn utc_dates() {
        let at = |secs: u64| utc_date(UNIX_EPOCH + Duration::from_secs(secs));
        assert_eq!(at(0), "1970-01-01");
        assert_eq!(at(951_782_400), "2000-02-29", "année bissextile");
        assert_eq!(at(1_792_108_800), "2026-10-16");
    }

    #[test]
    fn destinations_stay_under_the_root() {
        let root = Path::new("/photos");
        assert_eq!(
            destination(root, "2026/2026-10-16_Self").unwrap(),
            PathBuf::from("/photos/2026/2026-10-16_Self")
        );
        assert_eq!(
            destination(root, "2026/2026-10-16_").unwrap(),
            PathBuf::from("/photos/2026/2026-10-16"),
            "suffixe laissé vide"
        );
        for empty in ["", "  ", "_"] {
            assert_eq!(
                destination(root, empty).unwrap(),
                PathBuf::from("/photos"),
                "sans dossier de séance : la racine (#281)"
            );
        }
        for bad in ["../ailleurs", "/abs", "a/../../b"] {
            assert!(destination(root, bad).is_err(), "« {bad} »");
        }
    }
}
