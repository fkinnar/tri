//! Rendu par un logiciel de développement (idée de l'utilisateur, 19/10/2026) : voir dans
//! `tri` l'image telle qu'on l'a développée ailleurs, darktable d'abord.
//!
//! Plugins compilés avec `tri` (un trait, une liste, comme les autres plugins), qui pilotent
//! un **programme externe** en processus séparé : `darktable-cli` produit l'image avec tout
//! l'historique de développement du sidecar XMP. Le programme externe ne peut pas faire
//! tomber `tri`, et sa licence reste la sienne. RawTherapee (`rawtherapee-cli`, profils
//! `.pp3`) et ART suivraient le même modèle. Voir `doc/en/develop.md`.
//!
//! Rien n'est écrit chez l'utilisateur : `darktable-cli` reçoit sa propre configuration
//! (dans le cache de `tri`) et une bibliothèque en mémoire, le sidecar n'est que lu.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Logiciel de développement dont `tri` sait afficher le rendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Engine {
    /// darktable (`darktable-cli`, historique du sidecar `IMAGE.RAF.xmp`).
    Darktable,
    /// RapidRAW (`rapidraw export`, réglages du sidecar `IMAGE.RAF.rrdata`).
    RapidRaw,
    /// RawTherapee (`rawtherapee-cli`, profil `IMAGE.RAF.pp3` ; 31/10/2026).
    RawTherapee,
    /// ART, dérivé de RawTherapee (`ART-cli`, profil `IMAGE.RAF.arp` ; 31/10/2026).
    Art,
    /// greycard (`greycard export`, sidecar `IMAGE.RAF.gcd` ; #624, 05/12/2026).
    Greycard,
}

impl Engine {
    /// Tous les logiciels, dans l'ordre des listes.
    pub const ALL: [Engine; 5] = [
        Engine::Darktable,
        Engine::RapidRaw,
        Engine::RawTherapee,
        Engine::Art,
        Engine::Greycard,
    ];

    /// Identifiant (configuration, `--level`, clés de cache).
    pub fn id(self) -> &'static str {
        match self {
            Engine::Darktable => "darktable",
            Engine::RapidRaw => "rapidraw",
            Engine::RawTherapee => "rawtherapee",
            Engine::Art => "art",
            Engine::Greycard => "greycard",
        }
    }

    /// Nom affiché (« Darktable » avec une majuscule : choix de l'utilisateur, 26/10/2026).
    pub fn name(self) -> &'static str {
        match self {
            Engine::Darktable => "Darktable",
            Engine::RapidRaw => "RapidRAW",
            Engine::RawTherapee => "RawTherapee",
            Engine::Art => "ART",
            // Avec une majuscule, comme les autres (choix de l'utilisateur, 05/12/2026).
            Engine::Greycard => "Greycard",
        }
    }

    /// Sigle, pour la liste repliée du filtre quand plusieurs logiciels sont cochés.
    pub fn short(self) -> &'static str {
        match self {
            Engine::Darktable => "DT",
            Engine::RapidRaw => "RR",
            Engine::RawTherapee => "RT",
            Engine::Art => "ART",
            Engine::Greycard => "GC",
        }
    }

    /// Extension du profil de RawTherapee / ART (`"pp3"`, `"arp"`), pour eux seuls.
    pub fn profile_extension(self) -> Option<&'static str> {
        match self {
            Engine::RawTherapee => Some("pp3"),
            Engine::Art => Some("arp"),
            Engine::Darktable | Engine::RapidRaw | Engine::Greycard => None,
        }
    }

    /// Vrai si les notes d'un développement de ce logiciel vivent dans son propre sidecar
    /// (RapidRAW, RawTherapee, ART) plutôt que dans un XMP partagé avec la photo.
    pub fn notes_in_own_sidecar(self) -> bool {
        // greycard : dans le XMP de la photo, qu'il relit (#624).
        !matches!(self, Engine::Darktable | Engine::Greycard)
    }

    /// Vrai si chaque développement de ce logiciel a son propre sidecar (`IMG.RAF.xmp` et
    /// `IMG_01.RAF.xmp`, `IMG.RAF.rrdata` et ses copies virtuelles) : deux développements
    /// d'une photo au même contenu donnent alors le même rendu
    /// ([`crate::preview::key`]). Greycard range l'original et ses versions dans un seul
    /// `.gcd` : le sidecar seul ne les distingue pas.
    pub fn sidecar_per_development(self) -> bool {
        !matches!(self, Engine::Greycard)
    }

    /// Logiciel d'identifiant `id`.
    pub fn from_id(id: &str) -> Option<Engine> {
        Engine::ALL.into_iter().find(|e| e.id() == id)
    }

    /// Sidecar de `image` qui porte un vrai développement de ce logiciel, s'il existe. Pour
    /// un développement ([`crate::developments`]) : son sidecar, s'il est de ce logiciel.
    pub fn sidecar(self, image: &Path) -> Option<PathBuf> {
        if let Some(development) = crate::developments::get(image) {
            return (development.engine == self).then_some(development.sidecar);
        }
        // Une photo qui a des développements de ce logiciel : son sidecar est le leur
        // (une image à part dans la grille), elle-même reste le rendu neutre (LibRaw).
        if crate::developments::has(image, self) {
            return None;
        }
        match self {
            Engine::Darktable => darktable_sidecar(image),
            Engine::RapidRaw => rapidraw_sidecar(image),
            Engine::RawTherapee => profile_sidecar(image, "pp3"),
            Engine::Art => profile_sidecar(image, "arp"),
            Engine::Greycard => greycard_sidecar(image),
        }
    }
}

/// Logiciel préféré pour le rendu développé d'une image (`[develop] default`) : `"auto"`
/// (le développement le plus récent), ou un logiciel, gardé tant qu'il a développé
/// l'image (choix de l'utilisateur, 26/10/2026 : on utilise darktable mais on essaie
/// RapidRAW, sans que le plus récent passe devant).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preference {
    /// Le sidecar modifié en dernier.
    #[default]
    Auto,
    /// Ce logiciel s'il a développé l'image, sinon un autre qui l'a fait.
    Engine(Engine),
}

impl Preference {
    /// Identifiant dans la configuration (`"auto"`, `"darktable"`…).
    pub fn id(self) -> &'static str {
        match self {
            Preference::Auto => "auto",
            Preference::Engine(e) => e.id(),
        }
    }
}

impl<'de> serde::Deserialize<'de> for Preference {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        match text.trim() {
            "auto" => Ok(Preference::Auto),
            id => Engine::from_id(id).map(Preference::Engine).ok_or_else(|| {
                serde::de::Error::custom(crate::t!("develop-unknown-engine", value = id))
            }),
        }
    }
}

/// Logiciel dont le rendu développé de `image` s'affiche, parmi ceux de `available`
/// (installés) : celui de `preference` s'il a développé l'image, sinon le développement
/// le plus récent. `None` : aucun développement (l'image garde le rendu LibRaw).
pub fn resolve(image: &Path, preference: Preference, available: &[Engine]) -> Option<Engine> {
    let developed: Vec<(Engine, u128)> = available
        .iter()
        .filter_map(|&e| {
            let sidecar = e.sidecar(image)?;
            let (_, modified) = crate::cache::stamp(&sidecar)?;
            Some((e, modified))
        })
        .collect();
    if let Preference::Engine(wanted) = preference
        && developed.iter().any(|(e, _)| *e == wanted)
    {
        return Some(wanted);
    }
    developed
        .into_iter()
        .max_by_key(|(_, t)| *t)
        .map(|(e, _)| e)
}

/// Filtre « développées » (idée de l'utilisateur, 27/10/2026) : les images qu'un des
/// logiciels cochés a développées ; aucun coché, les images sans développement (montrées
/// dans leur rendu LibRaw).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevelopedRule {
    /// Logiciels cochés ; vide : aucun développement.
    pub engines: Vec<Engine>,
}

impl DevelopedRule {
    /// Les logiciels cochés parmi `available` (installés, comme pour l'affichage).
    pub fn wanted(&self, available: &[Engine]) -> Vec<Engine> {
        available
            .iter()
            .copied()
            .filter(|e| self.engines.contains(e))
            .collect()
    }

    /// Vrai si `image` vérifie le filtre : un développement d'un logiciel coché, ou,
    /// aucun coché, aucun développement des logiciels de `available`.
    pub fn accepts(&self, image: &Path, available: &[Engine]) -> bool {
        let developed_by = |e: Engine| is_developed_in(image, e);
        if self.engines.is_empty() {
            return !available.iter().any(|&e| developed_by(e));
        }
        self.wanted(available).iter().any(|&e| developed_by(e))
    }

    /// Logiciel du développement à montrer pour `image` : le plus récent des logiciels
    /// cochés ; `None` : rendu LibRaw.
    pub fn engine_for(&self, image: &Path, available: &[Engine]) -> Option<Engine> {
        resolve(image, Preference::Auto, &self.wanted(available))
    }
}

/// Filtre sur les développements : un [`DevelopedRule`] appliqué avec les logiciels
/// installés. Lit les sidecars. Un JPEG peut avoir des développements (darktable en
/// développe : retour du 14/11/2026, le filtre ne gardait que les RAW et la ligne du
/// résumé en comptait un de plus) ; « aucun développement » (aucun logiciel coché) reste
/// réservé aux RAW, qu'on développe.
#[derive(Clone, Copy, Debug)]
pub struct DevelopedFilter<'a> {
    /// Les logiciels cochés.
    pub rule: &'a DevelopedRule,
    /// Logiciels installés.
    pub available: &'a [Engine],
}

impl crate::filter::Filter for DevelopedFilter<'_> {
    fn apply(&self, groups: crate::filter::Groups) -> crate::filter::Groups {
        crate::filter::retain(groups, |f| {
            (f.kind == crate::media::MediaKind::Raw || !self.rule.engines.is_empty())
                && self.rule.accepts(&f.path, self.available)
        })
    }
}

/// Un logiciel de développement prêt à rendre (plugin : darktable, puis RapidRAW,
/// RawTherapee…). Le programme externe tourne dans un processus à part.
pub trait Developer: Send + Sync + std::fmt::Debug {
    /// Le logiciel.
    fn engine(&self) -> Engine;

    /// Développe `image` d'après son `sidecar`, dans `out` (JPEG), le côté long ramené à
    /// `side` ; `cancel` arrête le programme. Le sidecar n'est jamais écrit.
    fn render(
        &self,
        image: &Path,
        sidecar: &Path,
        out: &Path,
        side: u32,
        cancel: &AtomicBool,
    ) -> Result<(), DevelopError>;

    /// Commande qui ouvre le dossier `dir` dans l'interface du logiciel, si elle existe
    /// (darktable : oui ; RapidRAW n'ouvre qu'une image).
    fn open_folder(&self, _dir: &Path) -> Option<Command> {
        None
    }

    /// Vrai si le logiciel ne peut pas recevoir un dossier maintenant : déjà ouvert, sans
    /// moyen de le passer à l'instance ouverte (une seconde instance plante).
    fn open_blocked(&self) -> bool {
        false
    }
}

/// Un logiciel de développement trouvé sur la machine (4/11/2026, demandé par
/// l'utilisateur : savoir ce que `tri` a trouvé, et où, sans le deviner ; une AppImage
/// restée après une désinstallation le gardait « installé »). Montré sous le réglage du
/// logiciel dans la fenêtre de réglages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Le logiciel.
    pub engine: Engine,
    /// Où il a été trouvé : son programme, ou la commande Flatpak.
    pub location: String,
    /// Le fichier trouvé (programme ou AppImage), à écrire dans le réglage pour passer en
    /// manuel ; `None` pour un Flatpak (réglage `"flatpak"`).
    pub path: Option<PathBuf>,
}

impl Found {
    fn of(engine: Engine, cli: &Cli) -> Found {
        Found {
            engine,
            location: cli.to_string(),
            path: (cli.program != Path::new("flatpak")).then(|| cli.program.clone()),
        }
    }
}

/// Les logiciels de développement trouvés sur la machine, et la préférence.
#[derive(Clone, Debug, Default)]
pub struct Developers {
    tools: Vec<Arc<dyn Developer>>,
    /// Où chaque logiciel a été trouvé ([`Developers::found`]).
    found: Vec<Found>,
    /// Logiciel préféré (`[develop] default`).
    pub preference: Preference,
    /// Dossier des fichiers de travail (rendus temporaires), dans le cache de `tri`.
    pub work_dir: PathBuf,
}

impl Developers {
    /// Aucun logiciel (rendus développés désactivés).
    pub fn none() -> Developers {
        Developers::default()
    }

    /// Les logiciels trouvés d'après `settings`, leurs fichiers de travail sous `work_dir`
    /// (dans le cache de `tri` : jamais la configuration de l'utilisateur).
    pub fn find(settings: &DevelopSettings, work_dir: &Path, high_quality: bool) -> Developers {
        crate::process::set_background_nice(settings.nice);
        let mut found = Vec::new();
        let mut tools: Vec<Arc<dyn Developer>> = Vec::new();
        let mut keep = |engine: Engine, cli: &Cli, tool: Arc<dyn Developer>| {
            found.push(Found::of(engine, cli));
            tools.push(tool);
        };
        if let Some(cli) = find_darktable(&settings.darktable) {
            let tool = Arc::new(Darktable {
                cli: cli.clone(),
                config_dir: work_dir.join("darktable"),
                high_quality,
                resources: settings.darktable_resources.clone(),
            });
            keep(Engine::Darktable, &cli, tool);
        }
        if let Some(cli) = find_rapidraw(&settings.rapidraw) {
            let tool = Arc::new(RapidRaw {
                cli: cli.clone(),
                work_dir: work_dir.join("rapidraw"),
            });
            keep(Engine::RapidRaw, &cli, tool);
        }
        if let Some(cli) = find_greycard(&settings.greycard) {
            let tool = Arc::new(Greycard {
                cli: cli.clone(),
                work_dir: work_dir.join("greycard"),
            });
            keep(Engine::Greycard, &cli, tool);
        }
        for (engine, setting) in [
            (Engine::RawTherapee, &settings.rawtherapee),
            (Engine::Art, &settings.art),
        ] {
            if let Some(cli) = find_profile_cli(engine, setting) {
                let tool = Arc::new(ProfileTool {
                    engine,
                    cli: cli.clone(),
                    work_dir: work_dir.join(engine.id()),
                });
                keep(engine, &cli, tool);
            }
        }
        Developers {
            tools,
            found,
            preference: settings.default,
            work_dir: work_dir.to_path_buf(),
        }
    }

    /// Logiciels trouvés sur la machine et où, dans l'ordre de [`Engine::ALL`] : pour
    /// information dans la fenêtre de réglages.
    pub fn found(&self) -> Vec<Found> {
        let mut found = self.found.clone();
        found.sort_by_key(|f| f.engine);
        found
    }

    /// Ajoute un logiciel (tests, logiciels choisis).
    pub fn with(mut self, tool: Arc<dyn Developer>) -> Developers {
        self.found.push(Found {
            engine: tool.engine(),
            location: String::new(),
            path: None,
        });
        self.tools.push(tool);
        self
    }

    /// Logiciels installés, dans l'ordre de [`Engine::ALL`].
    pub fn engines(&self) -> Vec<Engine> {
        let mut engines: Vec<Engine> = self.tools.iter().map(|t| t.engine()).collect();
        engines.sort();
        engines
    }

    /// Vrai si aucun logiciel n'est installé.
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    /// Le logiciel `engine`, s'il est installé.
    pub fn get(&self, engine: Engine) -> Option<&Arc<dyn Developer>> {
        self.tools.iter().find(|t| t.engine() == engine)
    }

    /// Logiciels installés qui savent ouvrir un dossier ([`Developer::open_folder`]).
    pub fn folder_openers(&self) -> Vec<Engine> {
        let probe = Path::new(".");
        let mut engines: Vec<Engine> = self
            .tools
            .iter()
            .filter(|t| t.open_folder(probe).is_some())
            .map(|t| t.engine())
            .collect();
        engines.sort();
        engines
    }

    /// Vrai si `engine` ne peut pas recevoir un dossier maintenant
    /// ([`Developer::open_blocked`]).
    pub fn open_blocked(&self, engine: Engine) -> bool {
        self.get(engine).is_some_and(|t| t.open_blocked())
    }

    /// Commande qui ouvre `dir` dans `engine`, s'il est installé et le sait.
    pub fn open_folder(&self, engine: Engine, dir: &Path) -> Option<Command> {
        self.get(engine)?.open_folder(dir)
    }

    /// Logiciel du rendu développé de `image` (voir [`resolve`]).
    pub fn resolve(&self, image: &Path) -> Option<Engine> {
        resolve(image, self.preference, &self.engines())
    }
}

/// [`Developers`] partagés entre l'interface et le moteur qui calcule les rendus
/// développés, remplaçables à chaud (05/11/2026 : un logiciel réglé ou désactivé dans la
/// fenêtre de réglages compte tout de suite, sans relancer `tri`).
#[derive(Clone, Debug, Default)]
pub struct SharedDevelopers(Arc<std::sync::RwLock<Developers>>);

impl From<Developers> for SharedDevelopers {
    fn from(developers: Developers) -> Self {
        SharedDevelopers(Arc::new(std::sync::RwLock::new(developers)))
    }
}

impl SharedDevelopers {
    /// Copie des logiciels du moment.
    pub fn current(&self) -> Developers {
        self.0.read().map(|d| d.clone()).unwrap_or_default()
    }

    /// Remplace les logiciels (les rendus déjà lancés finissent avec les anciens).
    pub fn replace(&self, developers: Developers) {
        if let Ok(mut d) = self.0.write() {
            *d = developers;
        }
    }
}

/// Réglages (section `[develop]` du fichier de configuration).
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DevelopSettings {
    /// `darktable-cli` : `"auto"` (cherché dans le `PATH`, aux emplacements habituels,
    /// puis sous Linux en AppImage et en Flatpak), un chemin (`darktable-cli` ou une
    /// AppImage de darktable), `"flatpak"` (celui du Flatpak `org.darktable.Darktable`),
    /// ou `""` (pas de rendu darktable).
    pub darktable: String,
    /// Rendu darktable en haute qualité (`--hq`) : un peu plus fidèle, un peu plus lent.
    pub high_quality: bool,
    /// Exports darktable en haute qualité (`--hq`, défaut) : toute la chaîne en pleine
    /// définition, réduite à la fin. Sans : darktable réduit tôt, et une version n'est
    /// rendue qu'à la taille utile ; bien moins de mémoire (10/12/2026 : 3 Go pour une
    /// version Web d'un RAF de 26 Mpx, darktable tué par le système).
    pub export_high_quality: bool,
    /// Mémoire que darktable s'accorde (`resourcelevel` de sa configuration) : `mini`,
    /// `notebook`, `small` (défaut), `default`, `large`, `unrestricted`, ou `""` (son
    /// propre défaut). En dessous de `default`, darktable découpe l'image en tuiles : même
    /// résultat, plus lent, moins de mémoire (darktable ne sait rien des autres
    /// programmes ouverts : avec son défaut, il se faisait tuer, 10/12/2026).
    pub darktable_resources: String,
    /// Priorité des rendus et exports par un logiciel de développement : 0 normale,
    /// jusqu'à 19 la plus basse (`nice` sous Linux et macOS, avec la priorité
    /// d'entrées-sorties la plus basse sous Linux ; Windows : en dessous de la normale).
    /// 05/12/2026 : sur une petite machine, un développement en fond figeait tout.
    pub nice: i32,
    /// RapidRAW (≥ 1.6, commande `export`) : `"auto"` (cherché dans le `PATH`, aux
    /// emplacements habituels, puis sous Linux en AppImage et en Flatpak), un chemin
    /// (l'exécutable de RapidRAW ou son AppImage), `"flatpak"`, ou `""` (pas de rendu
    /// RapidRAW).
    pub rapidraw: String,
    /// `rawtherapee-cli` (31/10/2026) : `"auto"` (cherché dans le `PATH`, aux emplacements
    /// habituels, puis sous Linux en AppImage et en Flatpak), un chemin, `"flatpak"`
    /// (`com.rawtherapee.RawTherapee`), ou `""` (pas de rendu RawTherapee).
    pub rawtherapee: String,
    /// `ART-cli` (31/10/2026) : `"auto"` (`PATH`, emplacements habituels, AppImage sous
    /// Linux), un chemin, ou `""` (pas de rendu ART).
    pub art: String,
    /// greycard (#624, 05/12/2026 : `greycard export`) : `"auto"` (cherché dans le
    /// `PATH`, `~/.local/bin`, `greycard.app` sous macOS, son installation Windows, puis
    /// sous Linux en AppImage), un chemin (`greycard` ou son AppImage), ou `""`.
    pub greycard: String,
    /// Logiciel préféré quand une image a été développée dans plusieurs : `"auto"` (le
    /// développement le plus récent) ou un logiciel (`"darktable"`).
    pub default: Preference,
}

impl DevelopSettings {
    /// Le réglage du logiciel `engine` : `"auto"`, un chemin, `"flatpak"`, ou `""`
    /// (désactivé).
    pub fn location(&self, engine: Engine) -> &str {
        match engine {
            Engine::Darktable => &self.darktable,
            Engine::RapidRaw => &self.rapidraw,
            Engine::RawTherapee => &self.rawtherapee,
            Engine::Art => &self.art,
            Engine::Greycard => &self.greycard,
        }
    }

    /// Les logiciels que `new` désactive (réglage vidé), par rapport à ces réglages-ci
    /// (#659 : on propose alors de supprimer leurs sidecars ; jamais parce qu'un logiciel
    /// n'est pas trouvé, il peut manquer sur cette machine seulement).
    pub fn disabled_by(&self, new: &DevelopSettings) -> Vec<Engine> {
        Engine::ALL
            .into_iter()
            .filter(|&e| !self.location(e).trim().is_empty() && new.location(e).trim().is_empty())
            .collect()
    }
}

impl Default for DevelopSettings {
    fn default() -> Self {
        Self {
            darktable: "auto".into(),
            high_quality: false,
            export_high_quality: true,
            darktable_resources: "small".into(),
            nice: 10,
            rapidraw: "auto".into(),
            rawtherapee: "auto".into(),
            art: "auto".into(),
            greycard: "auto".into(),
            default: Preference::Auto,
        }
    }
}

/// Emplacements habituels de `darktable-cli`, selon le système.
fn darktable_defaults(os: &str) -> Vec<PathBuf> {
    match os {
        "macos" => vec![PathBuf::from(
            "/Applications/darktable.app/Contents/MacOS/darktable-cli",
        )],
        "windows" => vec![PathBuf::from(
            r"C:\Program Files\darktable\bin\darktable-cli.exe",
        )],
        // Le lanceur Flatpak exporté (`/var/lib/flatpak/exports/bin/…`) ouvre l'interface
        // de darktable, pas `darktable-cli` : le Flatpak passe par `flatpak()`.
        _ => vec![
            PathBuf::from("/usr/bin/darktable-cli"),
            PathBuf::from("/usr/local/bin/darktable-cli"),
        ],
    }
}

/// Comment lancer `darktable-cli` : un programme, et des arguments à mettre devant les
/// nôtres (Flatpak : `flatpak run --command=darktable-cli org.darktable.Darktable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cli {
    /// Programme lancé.
    pub program: PathBuf,
    /// Arguments placés avant ceux de `tri`.
    pub args: Vec<String>,
}

impl Cli {
    /// `darktable-cli` installé normalement (paquet, `.app`, installeur).
    pub fn native(path: PathBuf) -> Cli {
        Cli {
            program: path,
            args: Vec::new(),
        }
    }

    /// La commande, prête à recevoir les arguments de `tri`.
    pub fn command(&self) -> Command {
        let mut cmd = crate::process::command(&self.program);
        cmd.args(&self.args);
        cmd
    }

    /// Comme [`Cli::command`], et pour un Flatpak l'accès aux dossiers dont le rendu a
    /// besoin, le temps de ce lancement (`flatpak run --filesystem=…`) : `read` en
    /// lecture seule (la photo, son sidecar), `write` en écriture (la sortie). Retour du
    /// 05/12/2026 : RapidRAW en Flatpak ne voit un dossier ouvert dans son interface que
    /// par le portail de documents (`/run/user/…/doc/…`), pas sous son vrai chemin :
    /// « Source path does not exist ». Rien ne change pour un programme installé
    /// normalement.
    pub fn command_with_access(&self, read: &[&Path], write: &[&Path]) -> Command {
        let mut cmd = crate::process::command(&self.program);
        match self.args.split_first() {
            Some((run, rest)) if self.program == Path::new("flatpak") && run == "run" => {
                cmd.arg(run);
                cmd.args(filesystem_args(read, write));
                cmd.args(rest);
            }
            _ => {
                cmd.args(&self.args);
            }
        }
        // Un rendu ou un export : en priorité basse (`[develop] nice`, 05/12/2026).
        crate::process::background(&mut cmd);
        cmd
    }
}

/// Les options `--filesystem=` de `flatpak run` pour `read` (`:ro`) et `write` : chemins
/// absolus, sans doublon, un dossier en écriture n'étant pas répété en lecture.
fn filesystem_args(read: &[&Path], write: &[&Path]) -> Vec<String> {
    let absolute = |p: &&Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut writable: Vec<PathBuf> = Vec::new();
    for p in write.iter().map(absolute) {
        if !writable.contains(&p) {
            writable.push(p);
        }
    }
    let mut readable: Vec<PathBuf> = Vec::new();
    for p in read.iter().map(absolute) {
        if !writable.contains(&p) && !readable.contains(&p) {
            readable.push(p);
        }
    }
    writable
        .iter()
        .map(|p| format!("--filesystem={}", p.display()))
        .chain(
            readable
                .iter()
                .map(|p| format!("--filesystem={}:ro", p.display())),
        )
        .collect()
}

/// Le dossier de `path` (lui-même s'il n'a pas de parent).
fn dir_of(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(path)
}

/// La commande telle qu'on la taperait : le programme, puis ses arguments.
impl std::fmt::Display for Cli {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.program.display())?;
        for arg in &self.args {
            write!(f, " {arg}")?;
        }
        Ok(())
    }
}

/// Identifiant Flatpak de darktable (Flathub).
pub const FLATPAK_APP: &str = "org.darktable.Darktable";

/// darktable en Flatpak (installation système ou utilisateur), s'il est installé : le
/// Gestionnaire de logiciels de Linux Mint l'installe ainsi (constaté le 19/10/2026), sans
/// `darktable-cli` dans le `PATH`.
fn flatpak() -> Option<Cli> {
    flatpak_app(FLATPAK_APP, Some("darktable-cli"))
}

/// L'application Flatpak `app`, si elle est installée, lancée telle quelle ou par sa
/// commande `command`.
fn flatpak_app(app: &str, command: Option<&str>) -> Option<Cli> {
    let installed = crate::process::command("flatpak")
        .args(["info", app])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    let mut args = vec!["run".to_string()];
    if let Some(command) = command {
        args.push(format!("--command={command}"));
    }
    args.push(app.into());
    installed.then(|| Cli {
        program: PathBuf::from("flatpak"),
        args,
    })
}

/// `darktable-cli` selon le réglage `setting` (voir [`DevelopSettings::darktable`]) :
/// `None` s'il est désactivé ou introuvable.
pub fn find_darktable(setting: &str) -> Option<Cli> {
    let setting = setting.trim();
    match setting {
        "" => return None,
        "flatpak" => return flatpak(),
        "auto" => {}
        path => {
            let path = crate::settings::expand_home(path);
            return path.is_file().then(|| cli_for(path));
        }
    }
    let exe = if cfg!(windows) {
        "darktable-cli.exe"
    } else {
        "darktable-cli"
    };
    let native = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|dir| dir.join(exe))
        .chain(darktable_defaults(std::env::consts::OS))
        .find(|p| p.is_file())
        .map(Cli::native);
    if native.is_some() || !cfg!(target_os = "linux") {
        return native;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    appimage(home.as_deref(), "darktable")
        .map(cli_for)
        .or_else(flatpak)
}

/// L'interface de darktable, d'après `darktable-cli` : le programme `darktable` à côté
/// (paquet, installeur Windows), l'AppImage sans commande (elle lance l'interface par
/// défaut), ou le Flatpak sans `--command`. `None` si le programme manque. Sous macOS,
/// l'application par `open -a darktable.app` : le système passe le dossier à l'instance
/// déjà ouverte (darktable le reçoit, `_osx_openfile_callback`) ; lancer le programme du
/// `.app` en démarrait une seconde, qui plantait.
pub fn darktable_gui(cli: &Cli) -> Option<Cli> {
    darktable_gui_on(cli, std::env::consts::OS)
}

/// [`darktable_gui`] pour le système `os`.
fn darktable_gui_on(cli: &Cli, os: &str) -> Option<Cli> {
    if cli.program == Path::new("flatpak") {
        let args = cli
            .args
            .iter()
            .filter(|a| !a.starts_with("--command="))
            .cloned()
            .collect();
        return Some(Cli {
            program: cli.program.clone(),
            args,
        });
    }
    if is_appimage(&cli.program) {
        return Some(Cli::native(cli.program.clone()));
    }
    let exe = if cli
        .program
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    {
        "darktable.exe"
    } else {
        "darktable"
    };
    let gui = cli.program.with_file_name(exe);
    if !gui.is_file() {
        return None;
    }
    // …/darktable.app/Contents/MacOS/darktable : l'application elle-même.
    let bundle = gui
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .filter(|app| app.extension().is_some_and(|e| e == "app"));
    match bundle {
        Some(app) if os == "macos" => Some(Cli {
            program: PathBuf::from("open"),
            args: vec!["-a".into(), app.to_string_lossy().into_owned()],
        }),
        _ => Some(Cli::native(gui)),
    }
}

/// Un exécutable donné : AppImage de darktable (le binaire `darktable-cli` qu'elle
/// contient est choisi par son nom en premier argument, documenté par darktable :
/// « invocation per OS »), sinon `darktable-cli` lui-même.
fn cli_for(path: PathBuf) -> Cli {
    if is_appimage(&path) {
        Cli {
            program: path,
            args: vec!["darktable-cli".into()],
        }
    } else {
        Cli::native(path)
    }
}

fn is_appimage(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("appimage"))
}

/// AppImage dont le nom contient `name` (« darktable »…) aux emplacements habituels
/// (`~/AppImages` de Gear Lever ou AppImageLauncher, `~/Applications`, `~/.local/bin`,
/// `~/bin`, téléchargements, `/opt`) : la plus récente. Constaté le 19/10/2026 sur la
/// machine Linux Mint de l'utilisateur (`~/AppImages/darktable.appimage`), format que
/// darktable propose lui-même pour Linux.
fn appimage(home: Option<&Path>, name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = [
        "AppImages",
        "Applications",
        ".local/bin",
        "bin",
        "Downloads",
        "Téléchargements",
    ]
    .iter()
    .filter_map(|d| home.map(|h| h.join(d)))
    .collect();
    dirs.push(PathBuf::from("/opt"));
    dirs.iter()
        .flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten())
        .map(|e| e.path())
        .filter(|p| {
            is_appimage(p)
                && p.is_file()
                && p.file_name()
                    .is_some_and(|n| appimage_name_matches(&n.to_string_lossy(), name))
        })
        .max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

/// Le nom de fichier `file` d'une AppImage désigne-t-il le logiciel `name` ? `art` est
/// contenu dans « d**art**able » : pour ART, le nom doit commencer par `art` suivi d'un
/// séparateur (`ART_1.26.10_release.AppImage`, `ART.AppImage`).
fn appimage_name_matches(file: &str, name: &str) -> bool {
    let file = file.to_lowercase();
    if name == "art" {
        let rest = file.strip_prefix("art").unwrap_or("");
        return !rest.is_empty() && !rest.starts_with(|c: char| c.is_ascii_alphanumeric());
    }
    file.contains(name)
}

/// La commande `cli` (« rawtherapee-cli », « ART-cli ») d'une AppImage, extraite une fois
/// dans `dir` (dossier nommé d'après l'AppImage, sa taille et sa date : une nouvelle
/// version est extraite à son tour) : `squashfs-root/usr/bin/<cli>`, et le dossier des
/// bibliothèques embarquées à mettre dans `LD_LIBRARY_PATH`. Les AppImage récentes de
/// RawTherapee et d'ART ne lancent que l'interface (`--cli` des anciennes n'existe
/// plus ; `./RawTherapee.AppImage --appimage-extract` puis le binaire extrait, méthode du
/// forum pixls.us, 2023).
pub fn appimage_cli(appimage: &Path, cli: &str, dir: &Path) -> std::io::Result<(PathBuf, PathBuf)> {
    let meta = std::fs::metadata(appimage)?;
    let modified = meta
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let stem = appimage
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let target = dir.join(format!("{stem}-{}-{modified}", meta.len()));
    let root = target.join("squashfs-root");
    let bin = root.join("usr").join("bin").join(cli);
    let lib = root.join("usr").join("lib");
    if bin.is_file() {
        return Ok((bin, lib));
    }
    // Reprise d'une extraction interrompue : on repart de zéro.
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&target)?;
    let status = crate::process::command(appimage)
        .arg("--appimage-extract")
        .current_dir(&target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if !status.success() {
        return Err(std::io::Error::other(format!(
            "{} --appimage-extract : {status}",
            appimage.display()
        )));
    }
    if bin.is_file() {
        Ok((bin, lib))
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{cli} absent de {}", appimage.display()),
        ))
    }
}

/// Sidecar de greycard de `image` (à côté ou dans `.greycard/`, [`crate::gcd::find`]),
/// seulement s'il décrit un vrai développement ([`crate::gcd::is_development`]) : greycard
/// en écrit un dès qu'on note une photo.
pub fn greycard_sidecar(image: &Path) -> Option<PathBuf> {
    crate::gcd::find(image).filter(|s| crate::gcd::file_is_development(s))
}

/// Emplacements habituels de la ligne de commande de greycard, selon le système
/// (`packaging/` de greycard, lu le 05/12/2026) : le `.app` (dans `/Applications` ou
/// `~/Applications`), `~/.local/bin` (installation par son archive), l'installation par
/// utilisateur de Windows (`%LOCALAPPDATA%\Programs\greycard`).
fn greycard_defaults(os: &str, home: Option<&Path>, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    let app = "greycard.app/Contents/MacOS/greycard";
    match os {
        "macos" => {
            let mut v = vec![Path::new("/Applications").join(app)];
            if let Some(h) = home {
                v.push(h.join("Applications").join(app));
                v.push(h.join(".local/bin/greycard"));
            }
            v.push(PathBuf::from("/opt/homebrew/bin/greycard"));
            v
        }
        "windows" => local_app_data
            .map(|d| vec![d.join(r"Programs\greycard\greycard.exe")])
            .unwrap_or_default(),
        _ => {
            let mut v: Vec<PathBuf> = home
                .map(|h| h.join(".local/bin/greycard"))
                .into_iter()
                .collect();
            v.extend(["/usr/local/bin/greycard", "/usr/bin/greycard"].map(PathBuf::from));
            v
        }
    }
}

/// greycard selon le réglage `setting` (voir [`DevelopSettings::greycard`]) : `None`
/// s'il est désactivé ou introuvable. La ligne de commande est `greycard` ; son AppImage
/// la donne par `--cli` en premier argument.
pub fn find_greycard(setting: &str) -> Option<Cli> {
    let for_path = |path: PathBuf| {
        if is_appimage(&path) {
            Cli {
                program: path,
                args: vec!["--cli".into()],
            }
        } else {
            Cli::native(path)
        }
    };
    match setting.trim() {
        "" => return None,
        "auto" => {}
        path => {
            let path = crate::settings::expand_home(path);
            return path.is_file().then(|| for_path(path));
        }
    }
    let name = if cfg!(windows) {
        "greycard.exe"
    } else {
        "greycard"
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let native = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|dir| dir.join(name))
        .chain(greycard_defaults(
            std::env::consts::OS,
            home.as_deref(),
            local.as_deref(),
        ))
        .find(|p| p.is_file())
        .map(Cli::native);
    if native.is_some() || !cfg!(target_os = "linux") {
        return native;
    }
    appimage(home.as_deref(), "greycard").map(for_path)
}

/// greycard (#624, 05/12/2026) : `greycard export <photo> <sortie.jpg> --long-edge N`
/// applique le sidecar `.gcd` de la photo.
///
/// greycard **écrit l'export dans le `.gcd`** (`last_export`), et peut tourner en même
/// temps que `tri` : le rendu se fait sur une copie de travail (un lien vers la photo et
/// une copie de son `.gcd`, [`Greycard::stage`]), jamais sur les fichiers de
/// l'utilisateur. Ses réglages (format, espace, accentuation de l'export) sont isolés
/// (`XDG_CONFIG_HOME`, `XDG_STATE_HOME` dans le cache de `tri`) : les valeurs par défaut,
/// JPEG sRGB ; ses profils, looks et modèles (`XDG_DATA_HOME`, `XDG_CACHE_HOME`) restent
/// les siens, pour un rendu identique au sien.
#[derive(Debug)]
pub struct Greycard {
    /// La ligne de commande de greycard ([`find_greycard`]).
    pub cli: Cli,
    /// Fichiers de travail (copies, export temporaire, messages), dans le cache de `tri`.
    pub work_dir: PathBuf,
}

impl Greycard {
    /// Prépare dans `dir` la copie de travail de la photo `photo` et de son sidecar
    /// `sidecar` : un lien vers la photo (symbolique, sinon physique, sinon une copie) et
    /// `<nom>.gcd` à côté. Renvoie le chemin de la photo dans `dir`.
    fn stage(dir: &Path, photo: &Path, sidecar: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let name = photo
            .file_name()
            .ok_or_else(|| std::io::Error::other("photo sans nom"))?;
        let staged = dir.join(name);
        let _ = std::fs::remove_file(&staged);
        let absolute = std::path::absolute(photo)?;
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&absolute, &staged);
        #[cfg(not(unix))]
        let linked = std::fs::hard_link(&absolute, &staged);
        if linked.is_err() {
            std::fs::copy(&absolute, &staged)?;
        }
        let mut gcd = name.to_os_string();
        gcd.push(".");
        gcd.push(crate::gcd::EXTENSION);
        std::fs::copy(sidecar, dir.join(gcd))?;
        Ok(staged)
    }

    /// La commande `greycard export` de `photo` vers `out` (format selon l'extension :
    /// JPEG, ou TIFF 16 bits pour un export), le côté long à `side` (sinon pleine taille),
    /// réglages isolés dans `config`.
    fn export_command(
        &self,
        photo: &Path,
        out: &Path,
        side: Option<u32>,
        config: &Path,
    ) -> Command {
        let mut command = self
            .cli
            .command_with_access(&[dir_of(photo)], &[dir_of(out), config]);
        command.arg("export").arg(photo).arg(out);
        if let Some(side) = side {
            command.args(["--long-edge", &side.to_string()]);
        }
        command
            .args(["--on-exists", "overwrite"])
            .env("XDG_CONFIG_HOME", config.join("config"))
            .env("XDG_STATE_HOME", config.join("state"));
        command
    }
}

impl Greycard {
    /// Rend `image` (une photo ou son développement Greycard, réglages de `sidecar`) par
    /// `greycard export` dans le fichier `name` d'un dossier de travail, côté long `side`
    /// (sinon pleine taille), puis passe le fichier écrit à `take` avant de tout effacer.
    fn export_to<T>(
        &self,
        image: &Path,
        sidecar: &Path,
        name: &str,
        side: Option<u32>,
        cancel: &AtomicBool,
        take: impl FnOnce(&Path) -> Result<T, DevelopError>,
    ) -> Result<T, DevelopError> {
        // Un seul rendu de développement à la fois ([`DEVELOP`]) : rendus et exports.
        let Some(_turn) = develop_turn(cancel) else {
            return Err(DevelopError::Cancelled);
        };
        let engine = Engine::Greycard;
        let failed = |e: &dyn std::fmt::Display| DevelopError::Failed(engine, e.to_string());
        let id = format!("{}-{:?}", std::process::id(), std::thread::current().id());
        let stage = self.work_dir.join(format!("stage-{id}"));
        let config = std::path::absolute(&self.work_dir)
            .map_err(|e| failed(&e))?
            .join("settings");
        std::fs::create_dir_all(&config).map_err(|e| failed(&e))?;
        let development = crate::developments::get(image);
        let photo = development
            .as_ref()
            .map_or_else(|| image.to_path_buf(), |d| d.photo.clone());
        // Une version (05/12/2026) : choisie par un nom propre, posé sur la copie de travail.
        let version = development.and_then(|d| match d.copy {
            crate::developments::Copy::Virtual(id) => Some(id),
            _ => None,
        });
        let result = (|| {
            let staged = Greycard::stage(&stage, &photo, sidecar).map_err(|e| failed(&e))?;
            let version_name = match &version {
                Some(id) => {
                    let mut gcd = staged.clone().into_os_string();
                    gcd.push(".");
                    gcd.push(crate::gcd::EXTENSION);
                    let text = std::fs::read_to_string(&gcd).map_err(|e| failed(&e))?;
                    let (text, name) = crate::gcd::select_version(&text, id)
                        .ok_or_else(|| failed(&crate::t!("develop-greycard-no-version")))?;
                    std::fs::write(&gcd, text).map_err(|e| failed(&e))?;
                    Some(name)
                }
                None => None,
            };
            let export = stage.join(name);
            let log = stage.join("render.log");
            let messages = std::fs::File::create(&log).map_err(|e| failed(&e))?;
            let mut command = self.export_command(&staged, &export, side, &config);
            if let Some(name) = &version_name {
                command.args(["--version-name", name]);
            }
            command
                .stdin(Stdio::null())
                .stdout(messages.try_clone().map_err(|e| failed(&e))?)
                .stderr(messages);
            let child = crate::process::spawn(&mut command).map_err(|e| {
                tool_failed(
                    engine,
                    Some(image),
                    &command,
                    None,
                    &e.to_string(),
                    "greycard",
                )
            })?;
            let status = wait(child, engine, cancel)?;
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            // 2 : écrit, mais il manquait quelque chose que la retouche nomme (profil,
            // look, modèle) : gardé, et noté dans le journal.
            match status.code() {
                Some(0) if export.is_file() => {}
                Some(2) if export.is_file() => {
                    crate::log::warning(
                        "develop",
                        &format!("greycard : {}", error_line(&text).unwrap_or("2")),
                        &format!("image: {}\ncommand: {command:?}\n{text}", image.display()),
                    );
                }
                _ => {
                    return Err(tool_failed(
                        engine,
                        Some(image),
                        &command,
                        Some(status),
                        &text,
                        "greycard",
                    ));
                }
            }
            take(&export)
        })();
        let _ = std::fs::remove_dir_all(&stage);
        result
    }

    /// Pour un export (05/12/2026) : `image` rendue par Greycard en **TIFF 16 bits** pleine
    /// taille, dans l'espace de ses réglages d'export par défaut (sRGB, profil ICC joint),
    /// passé à `take` (lu, puis effacé avec le dossier de travail).
    pub fn render_tiff<T>(
        &self,
        image: &Path,
        sidecar: &Path,
        cancel: &AtomicBool,
        take: impl FnOnce(&Path) -> Result<T, DevelopError>,
    ) -> Result<T, DevelopError> {
        self.export_to(image, sidecar, "export.tif", None, cancel, take)
    }
}

impl Developer for Greycard {
    fn engine(&self) -> Engine {
        Engine::Greycard
    }

    fn render(
        &self,
        image: &Path,
        sidecar: &Path,
        out: &Path,
        side: u32,
        cancel: &AtomicBool,
    ) -> Result<(), DevelopError> {
        self.export_to(image, sidecar, "render.jpg", Some(side), cancel, |export| {
            shrink(export, out, side)
                .map_err(|e| DevelopError::Failed(Engine::Greycard, e.to_string()))
        })
    }
}

/// Identifiant Flatpak de RapidRAW (Flathub).
pub const RAPIDRAW_FLATPAK: &str = "io.github.CyberTimon.RapidRAW";

/// Emplacements habituels de RapidRAW, selon le système.
fn rapidraw_defaults(os: &str) -> Vec<PathBuf> {
    match os {
        "macos" => vec![PathBuf::from(
            "/Applications/RapidRAW.app/Contents/MacOS/RapidRAW",
        )],
        "windows" => vec![PathBuf::from(r"C:\Program Files\RapidRAW\RapidRAW.exe")],
        _ => ["/usr/bin", "/usr/local/bin"]
            .iter()
            .flat_map(|d| ["rapidraw", "RapidRAW"].map(|n| Path::new(d).join(n)))
            .collect(),
    }
}

/// RapidRAW selon le réglage `setting` (voir [`DevelopSettings::rapidraw`]) : `None`
/// s'il est désactivé ou introuvable. Son exécutable fait aussi la commande `export`
/// (depuis la version 1.6), AppImage et Flatpak compris.
pub fn find_rapidraw(setting: &str) -> Option<Cli> {
    match setting.trim() {
        "" => return None,
        "flatpak" => return flatpak_app(RAPIDRAW_FLATPAK, None),
        "auto" => {}
        path => {
            let path = crate::settings::expand_home(path);
            return path.is_file().then(|| Cli::native(path));
        }
    }
    let names: &[&str] = if cfg!(windows) {
        &["RapidRAW.exe", "rapidraw.exe"]
    } else {
        &["rapidraw", "RapidRAW"]
    };
    let native = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .chain(rapidraw_defaults(std::env::consts::OS))
        .find(|p| p.is_file())
        .map(Cli::native);
    if native.is_some() || !cfg!(target_os = "linux") {
        return native;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    appimage(home.as_deref(), "rapidraw")
        .map(Cli::native)
        .or_else(|| flatpak_app(RAPIDRAW_FLATPAK, None))
}

/// Sidecars de la photo de `image` gardés tels quels pendant un rendu par un logiciel
/// externe ([`SidecarGuard::protect`]) : ceux qui ont changé sont remis à l'identique,
/// contenu et date, quand le garde disparaît. Retour du 22/11/2026 : changer de rendu
/// faisait apparaître un conflit de notes (`.rrdata` réécrit au moment du rendu). Un
/// rendu ne change jamais les fichiers de l'utilisateur.
pub struct SidecarGuard {
    kept: Vec<(PathBuf, Vec<u8>, Option<std::time::SystemTime>)>,
}

/// Taille au-delà de laquelle un fichier n'est pas un sidecar à garder (8 Mo).
const SIDECAR_MAX: u64 = 8 << 20;

impl SidecarGuard {
    /// Garde les sidecars de la photo de `image` (un développement : sa photo) : les
    /// fichiers de son dossier nommés `IMAGE.EXT.*` ou `IMAGE.xmp`, petits.
    pub fn protect(image: &Path) -> SidecarGuard {
        let photo = crate::developments::get(image).map_or(image.to_path_buf(), |d| d.photo);
        let (Some(dir), Some(name), Some(stem)) =
            (photo.parent(), photo.file_name(), photo.file_stem())
        else {
            return SidecarGuard { kept: Vec::new() };
        };
        let (name, stem) = (name.to_string_lossy(), stem.to_string_lossy());
        let prefix = format!("{name}.");
        let adobe = format!("{stem}.xmp");
        let kept = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                n.starts_with(&prefix) || n.eq_ignore_ascii_case(&adobe)
            })
            .filter_map(|e| {
                let meta = e.metadata().ok()?;
                (meta.is_file() && meta.len() <= SIDECAR_MAX).then_some(())?;
                let bytes = std::fs::read(e.path()).ok()?;
                Some((e.path(), bytes, meta.modified().ok()))
            })
            .collect();
        SidecarGuard { kept }
    }
}

impl Drop for SidecarGuard {
    fn drop(&mut self) {
        for (path, bytes, modified) in &self.kept {
            if std::fs::read(path).is_ok_and(|now| now == *bytes) {
                continue;
            }
            crate::log::warning(
                "develop",
                &format!("sidecar changed by a render, put back: {}", path.display()),
                "",
            );
            if std::fs::write(path, bytes).is_ok()
                && let Some(modified) = modified
                && let Ok(file) = std::fs::File::options().write(true).open(path)
            {
                let _ = file.set_modified(*modified);
            }
        }
    }
}

/// Sidecar RapidRAW de `image` (`IMAGE.RAF.rrdata`, à côté de l'image), s'il existe :
/// RapidRAW l'écrit dès qu'on règle l'image. Ses copies virtuelles
/// (`IMAGE.RAF.<id>.rrdata`) ne sont pas lues.
pub fn rapidraw_sidecar(image: &Path) -> Option<PathBuf> {
    let mut name = image.file_name()?.to_os_string();
    name.push(".rrdata");
    let sidecar = image.with_file_name(name);
    // Un `.rrdata` qui ne porte qu'une note (écrit par `tri`, voir `sidecars`) n'est pas un
    // développement : rien à rendre (31/10/2026, retour de l'utilisateur : « Développer
    // avec RapidRAW » donnait un rendu orphelin, hors de la pile).
    (crate::cache::stamp(&sidecar).is_some() && crate::rrdata::file_is_development(&sidecar))
        .then_some(sidecar)
}

/// Profil de RawTherapee ou d'ART de `image` (`IMAGE.RAF.pp3` / `.arp`, à côté de
/// l'image), s'il existe et développe l'image : un profil réduit aux notes (image notée
/// dans leur explorateur, ou par `tri`) n'en est pas un (31/10/2026).
pub fn profile_sidecar(image: &Path, extension: &str) -> Option<PathBuf> {
    let sidecar = crate::pp3::path(image, extension);
    (crate::cache::stamp(&sidecar).is_some() && crate::pp3::file_is_development(&sidecar))
        .then_some(sidecar)
}

/// Identifiant Flatpak de RawTherapee (Flathub).
pub const RAWTHERAPEE_FLATPAK: &str = "com.rawtherapee.RawTherapee";

/// Noms de la ligne de commande de RawTherapee / ART, et de leur interface.
fn profile_cli_names(engine: Engine) -> (&'static str, &'static str) {
    match engine {
        Engine::RawTherapee => ("rawtherapee-cli", "rawtherapee"),
        Engine::Art => ("ART-cli", "ART"),
        Engine::Darktable | Engine::RapidRaw | Engine::Greycard => ("", ""),
    }
}

/// Emplacements habituels de `rawtherapee-cli` / `ART-cli`, selon le système.
fn profile_cli_defaults(engine: Engine, os: &str) -> Vec<PathBuf> {
    let (cli, app) = profile_cli_names(engine);
    match os {
        "macos" => vec![PathBuf::from(format!(
            "/Applications/{app}.app/Contents/MacOS/{cli}"
        ))],
        "windows" => {
            // RawTherapee s'installe dans un dossier versionné (`RawTherapee\5.11\`).
            let root = PathBuf::from(format!(r"C:\Program Files\{app}"));
            let mut found: Vec<PathBuf> = std::fs::read_dir(&root)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path().join(format!("{cli}.exe")))
                .collect();
            found.push(root.join(format!("{cli}.exe")));
            found
        }
        _ => ["/usr/bin", "/usr/local/bin"]
            .iter()
            .map(|d| Path::new(d).join(cli))
            .collect(),
    }
}

/// `rawtherapee-cli` / `ART-cli` selon le réglage `setting` (voir
/// [`DevelopSettings::rawtherapee`]) : `None` s'il est désactivé ou introuvable. Une
/// AppImage (format de distribution officiel d'ART) fait aussi la ligne de commande,
/// lancée avec le nom de la commande en premier argument.
pub fn find_profile_cli(engine: Engine, setting: &str) -> Option<Cli> {
    let (cli, _) = profile_cli_names(engine);
    let flatpak = || {
        (engine == Engine::RawTherapee)
            .then(|| flatpak_app(RAWTHERAPEE_FLATPAK, Some(cli)))
            .flatten()
    };
    match setting.trim() {
        "" => return None,
        "flatpak" => return flatpak(),
        "auto" => {}
        path => {
            let path = crate::settings::expand_home(path);
            return path.is_file().then(|| {
                if is_appimage(&path) {
                    Cli {
                        program: path,
                        args: vec![cli.into()],
                    }
                } else {
                    Cli::native(path)
                }
            });
        }
    }
    let name = if cfg!(windows) {
        format!("{cli}.exe")
    } else {
        cli.to_string()
    };
    let native = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|dir| dir.join(&name))
        .chain(profile_cli_defaults(engine, std::env::consts::OS))
        .find(|p| p.is_file())
        .map(Cli::native);
    if native.is_some() || !cfg!(target_os = "linux") {
        return native;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    appimage(home.as_deref(), engine.id())
        .map(|path| Cli {
            program: path,
            args: vec![cli.into()],
        })
        .or_else(flatpak)
}

/// Vrai si `image` est développée dans `engine` : un développement, son logiciel ; une
/// photo, ses développements enregistrés (qui portent son sidecar : `Engine::sidecar` ne
/// le lui rend plus, et le filtre ne gardait que le développement, orphelin dans la
/// grille ; 31/10/2026), ou un sidecar à elle qui soit un vrai développement (pas des
/// notes seules). Même règle pour le filtre « développées » et « Développer avec »
/// (décidé le 31/10/2026 : tous les logiciels grisés sans développement, darktable
/// compris ; seul le rendu LibRaw est toujours là, « c'est moi qui développe »).
pub fn is_developed_in(image: &Path, engine: Engine) -> bool {
    match crate::developments::get(image) {
        Some(d) => d.engine == engine,
        None => crate::developments::has(image, engine) || engine.sidecar(image).is_some(),
    }
}

/// Sidecar darktable de `image` (`IMAGE.RAF.xmp`), s'il décrit un développement
/// ([`crate::developments::is_darktable`] : un historique non vide). Revu le 31/10/2026 :
/// une image importée dans darktable sans retouche (ou seulement notée) n'est plus
/// « développée », la règle est la même partout.
pub fn darktable_sidecar(image: &Path) -> Option<PathBuf> {
    use std::sync::{Mutex, OnceLock};
    type Memo = std::collections::HashMap<PathBuf, ((u64, u128), bool)>;
    static MEMO: OnceLock<Mutex<Memo>> = OnceLock::new();
    let sidecar = darktable_sidecar_path(image)?;
    // Relu seulement s'il a changé : demandé à chaque image affichée (NAS : un accès
    // réseau à chaque fois, 29/10/2026).
    let now = crate::cache::stamp(&sidecar)?;
    let memo = MEMO.get_or_init(Default::default);
    if let Some((known, developed)) = memo.lock().ok().and_then(|m| m.get(&sidecar).copied())
        && known == now
    {
        return developed.then_some(sidecar);
    }
    // Pendant le dessin de la grille : lu en fond, pas encore développé en attendant.
    if crate::cache::deferring() {
        let image = image.to_path_buf();
        crate::cache::defer_job(
            format!("darktable:{}", sidecar.display()),
            &sidecar,
            move || {
                darktable_sidecar(&image);
            },
        );
        return None;
    }
    // La même règle que les piles (`developments::is_darktable`, 31/10/2026).
    crate::io_watch::access("sidecar darktable", &sidecar);
    let developed = std::fs::read_to_string(&sidecar)
        .is_ok_and(|text| crate::developments::is_darktable(&text));
    if let Ok(mut m) = memo.lock() {
        m.insert(sidecar.clone(), (now, developed));
    }
    developed.then_some(sidecar)
}

/// Chemin du sidecar darktable de `image` (`IMAGE.RAF.xmp`), qu'il existe ou non.
pub fn darktable_sidecar_path(image: &Path) -> Option<PathBuf> {
    let mut name = image.file_name()?.to_os_string();
    name.push(".xmp");
    Some(image.with_file_name(name))
}

/// Modules darktable qui changent la taille de l'image autrement qu'un recadrage simple
/// (redressement et perspective, ancien recadrage, pixels pivotés ou mis à l'échelle de
/// certains capteurs) : avec l'un d'eux actif, la taille du développé reste inconnue.
const RESIZING: [&str; 4] = ["ashift", "clipping", "rotatepixels", "scalepixels"];

/// Taille du développé darktable décrit par le sidecar `xmp` (son contenu), pour une
/// image de `size` pixels (orientation EXIF appliquée), à pleine résolution : le cadre du
/// module `crop` (le dernier de l'historique actif, avant `history_end`), dans
/// l'orientation du module `flip`. `None` si un module de [`RESIZING`] est actif ou si un
/// paramètre est illisible : rien plutôt qu'une taille fausse (demandé le 20/10/2026).
pub fn developed_size(xmp: &str, size: (u32, u32)) -> Option<(u32, u32)> {
    let end = crate::developments::history_end(xmp)?;
    // Dernier état de chaque module (instance principale), dans l'ordre de l'historique.
    let mut last: std::collections::HashMap<String, (u32, bool, String)> =
        std::collections::HashMap::new();
    let mut reader = quick_xml::Reader::from_str(xmp);
    loop {
        let event = reader.read_event().ok()?;
        let element = match &event {
            quick_xml::events::Event::Start(e) | quick_xml::events::Event::Empty(e) => e,
            quick_xml::events::Event::Eof => break,
            _ => continue,
        };
        if element.name().as_ref() != "rdf:li" {
            continue;
        }
        let mut entry: (Option<u32>, Option<String>, bool, String, u32) =
            (None, None, false, String::new(), 0);
        for attr in element.attributes().flatten() {
            let value = attr
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()?
                .into_owned();
            match attr.key.as_ref() {
                "darktable:num" => entry.0 = value.parse().ok(),
                "darktable:operation" => entry.1 = Some(value),
                "darktable:enabled" => entry.2 = value == "1",
                "darktable:params" => entry.3 = value,
                "darktable:multi_priority" => entry.4 = value.parse().unwrap_or(0),
                _ => {}
            }
        }
        let (Some(num), Some(operation)) = (entry.0, entry.1) else {
            continue;
        };
        if num >= end || entry.4 != 0 {
            continue;
        }
        if last.get(&operation).is_none_or(|(n, ..)| *n <= num) {
            last.insert(operation, (num, entry.2, entry.3));
        }
    }
    let active = |op: &str| last.get(op).filter(|(_, on, _)| *on).map(|(.., p)| p);
    if RESIZING.iter().any(|op| active(op).is_some()) {
        return None;
    }
    // `flip` : -1 (ou absent, ou éteint) = orientation EXIF ; sinon une orientation de
    // darktable, échange largeur / hauteur si le bit 4 est mis, sur le capteur (paysage).
    let (w, h) = match active("flip").map(|p| floats(p, 1).map(|v| v[0].to_bits() as i32)) {
        Some(Some(o)) if o >= 0 => {
            let (long, short) = (size.0.max(size.1), size.0.min(size.1));
            if o & 4 != 0 {
                (short, long)
            } else {
                (long, short)
            }
        }
        Some(None) => return None,
        _ => size,
    };
    // `crop` : bords gauche, haut, droit, bas en fractions de l'image.
    let Some(params) = active("crop") else {
        return Some((w, h));
    };
    let v = floats(params, 4)?;
    let (cw, ch) = (v[2] - v[0], v[3] - v[1]);
    if !(cw > 0.0 && cw <= 1.0 && ch > 0.0 && ch <= 1.0) {
        return None;
    }
    Some((
        (w as f32 * cw).round() as u32,
        (h as f32 * ch).round() as u32,
    ))
}

/// Les `n` premiers nombres 32 bits (petit-boutiste) des paramètres d'un module, écrits en
/// hexadécimal par darktable. Paramètres compressés (`gz…`, gros modules) : `None`.
fn floats(params: &str, n: usize) -> Option<Vec<f32>> {
    let bytes = params.as_bytes();
    if bytes.len() < n * 8 || params.starts_with("gz") {
        return None;
    }
    (0..n)
        .map(|i| {
            let hex = std::str::from_utf8(&bytes[i * 8..i * 8 + 8]).ok()?;
            let word = u32::from_str_radix(hex, 16).ok()?;
            Some(f32::from_bits(word.swap_bytes()))
        })
        .collect()
}

/// Empreinte d'un sidecar (taille, date) : dans la clé de cache, pour qu'un développement
/// modifié dans darktable refasse le rendu.
pub fn stamp(sidecar: &Path) -> String {
    match crate::cache::lookup_stamp(sidecar) {
        Some(Some((len, modified))) => format!("{len}:{modified}"),
        Some(None) => "absent".into(),
        // Relevé demandé en fond (fil de l'interface) : rien à lire pour l'instant.
        None => PENDING.into(),
    }
}

/// Empreintes de rendu gardées par l'index pour des sidecars hors ligne (#640).
static OFFLINE_RENDERS: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, String>>,
> = std::sync::LazyLock::new(Default::default);

/// Retient l'empreinte de rendu ([`render_stamp`]) de sidecars hors ligne, gardée par
/// l'index (#640) : la clé de cache de leur rendu développé se calcule sans eux.
pub fn seed_render_stamps(known: impl IntoIterator<Item = (PathBuf, String)>) {
    if let Ok(mut seeded) = OFFLINE_RENDERS.lock() {
        seeded.extend(known);
    }
}

/// Empreinte d'un sidecar pas encore relevé ([`stamp`]).
const PENDING: &str = "pending";

/// Vrai si l'empreinte du développement décrit par `sidecar` ([`render_stamp`]) est
/// connue : sinon, son relevé est en cours en fond, et la clé de cache de son rendu n'est
/// pas encore la bonne.
pub fn render_stamp_known(sidecar: &Path) -> bool {
    render_stamp(sidecar) != PENDING
}

/// Empreintes de rendu déjà calculées ([`render_stamp`]) : par sidecar, son relevé
/// (taille et date) et l'empreinte.
static RENDER_STAMPS: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, (String, String)>>,
> = std::sync::LazyLock::new(Default::default);

/// Dernière empreinte de rendu calculée pour `sidecar` ([`render_stamp`]), sans rien
/// relire : celle d'avant, quand le sidecar vient de changer (la surveillance s'en sert
/// pour dire si le développement a changé, ou seulement une note : [`crate::watch`]).
pub fn known_render_stamp(sidecar: &Path) -> Option<String> {
    RENDER_STAMPS
        .lock()
        .ok()?
        .get(sidecar)
        .map(|(_, fingerprint)| fingerprint.clone())
}

/// Empreinte du **développement** décrit par un sidecar, pour la clé de cache du rendu
/// développé : sous `xmp`, seulement les champs de darktable (`darktable:…`), sans ceux
/// qui ne décrivent pas le développement ([`NOT_DEVELOPMENT`] : couleurs, dates) ; autre format (`.rrdata`), tout le contenu. Avant (revue du
/// 28/10/2026), la taille et la date du fichier : noter une image dans `tri`, qui écrit
/// dans le même `IMAGE.RAF.xmp` (convention darktable), refaisait le rendu (~10 s).
/// Mémorisée par fichier, taille et date : le sidecar n'est relu que s'il a changé.
pub fn render_stamp(sidecar: &Path) -> String {
    let quick = stamp(sidecar);
    if quick == PENDING {
        return quick;
    }
    // Sidecar hors ligne (#640) : l'empreinte que l'index a gardée.
    if quick == "absent"
        && let Some(known) = OFFLINE_RENDERS
            .lock()
            .ok()
            .and_then(|m| m.get(sidecar).cloned())
    {
        return known;
    }
    let memo = &RENDER_STAMPS;
    if let Some((known, fingerprint)) = memo.lock().ok().and_then(|m| m.get(sidecar).cloned())
        && known == quick
    {
        return fingerprint;
    }
    // Pendant le dessin de la grille : lu en fond.
    if crate::cache::deferring() {
        let path = sidecar.to_path_buf();
        crate::cache::defer_job(
            format!("render:{}", path.display()),
            &path.clone(),
            move || {
                render_stamp(&path);
            },
        );
        return PENDING.into();
    }
    crate::io_watch::access("sidecar de rendu", sidecar);
    let Ok(bytes) = std::fs::read(sidecar) else {
        return "absent".into();
    };
    let extension = |e: &str| {
        sidecar
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case(e))
    };
    let content = if extension("xmp") {
        String::from_utf8(bytes.clone())
            .ok()
            .and_then(|text| darktable_content(&text))
            .unwrap_or(bytes)
    } else if extension("pp3") || extension("arp") {
        // Profil de RawTherapee / ART : sans `[General]` (les notes, écrites par `tri`).
        String::from_utf8(bytes.clone())
            .ok()
            .map(|text| crate::pp3::development_content(&text).into_bytes())
            .unwrap_or(bytes)
    } else if extension("gcd") {
        // Greycard : ce qui est développé seulement (`current`), pas les notes ni les
        // exports qu'il y range (retour du 05/12/2026).
        String::from_utf8(bytes.clone())
            .ok()
            .and_then(|text| crate::gcd::development_content(&text))
            .map(String::into_bytes)
            .unwrap_or(bytes)
    } else if extension("rrdata") {
        // RapidRAW : les réglages seuls (`adjustments`) ; la note, le drapeau et les
        // étiquettes que `tri` y écrit ne refont pas le rendu (retour du 31/10/2026 :
        // noter vingt images relançait vingt développements en fond).
        String::from_utf8(bytes.clone())
            .ok()
            .and_then(|text| crate::rrdata::adjustments(&text).ok())
            .map(|adjustments| adjustments.to_string().into_bytes())
            .unwrap_or(bytes)
    } else {
        bytes
    };
    let fingerprint = blake3::hash(&content).to_hex()[..16].to_string();
    if let Ok(mut m) = memo.lock() {
        m.insert(sidecar.to_path_buf(), (quick, fingerprint.clone()));
    }
    fingerprint
}

/// Champs de darktable qui ne décrivent pas le développement : les couleurs (écrites par
/// `tri` avec les notes) et les dates d'import, de modification, d'export et
/// d'impression. Retour du 24/11/2026 : la séance importée dans darktable sur une autre
/// machine (sans rien développer), puis une image exportée, et toute la séance se
/// redéveloppait, darktable ayant réécrit chaque sidecar avec sa date d'import.
const NOT_DEVELOPMENT: [&str; 5] = [
    "darktable:colorlabels",
    "darktable:import_timestamp",
    "darktable:change_timestamp",
    "darktable:export_timestamp",
    "darktable:print_timestamp",
];

/// Champs de darktable d'un sidecar XMP, à la suite (attributs, éléments et leur texte),
/// sans `darktable:colorlabels` (écrit par `tri` avec les notes). `None` : XML illisible.
fn darktable_content(xmp: &str) -> Option<Vec<u8>> {
    use quick_xml::events::Event;
    let ours = |name: &str| name.starts_with("darktable:") && !NOT_DEVELOPMENT.contains(&name);
    let mut reader = quick_xml::Reader::from_str(xmp);
    let mut out = Vec::new();
    // Profondeur dans un élément de darktable (`darktable:history`…) : tout son contenu
    // compte, attributs des `rdf:li` compris.
    let mut inside = 0usize;
    loop {
        let (element, start) = match reader.read_event().ok()? {
            Event::Start(e) => (e, true),
            Event::Empty(e) => (e, false),
            Event::End(_) => {
                if inside > 0 {
                    inside -= 1;
                    out.push(b'>');
                }
                continue;
            }
            Event::Text(t) => {
                if inside > 0 {
                    out.extend_from_slice(t[..].as_bytes());
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        let counted = inside > 0 || ours(element.name().as_ref());
        if counted {
            out.extend_from_slice(element.name().as_ref().as_bytes());
            out.push(b'<');
        }
        for attr in element.attributes().flatten() {
            if counted || ours(attr.key.as_ref()) {
                out.extend_from_slice(attr.key.as_ref().as_bytes());
                out.push(b'=');
                out.extend_from_slice(attr.value.as_bytes());
                out.push(b';');
            }
        }
        if start && counted {
            inside += 1;
        }
    }
    Some(out)
}

/// Erreur d'un rendu.
#[derive(Debug)]
pub enum DevelopError {
    /// Pas de développement darktable pour cette image (sidecar absent ou sans historique).
    NotDeveloped,
    /// Logiciel introuvable ou désactivé.
    Unavailable(Engine),
    /// Rendu annulé (l'image n'est plus affichée).
    Cancelled,
    /// Échec du logiciel (dernière ligne de son message d'erreur, ou la raison).
    Failed(Engine, String),
    /// Échec hors de darktable (export par LibRaw ou du JPEG boîtier), message tel quel.
    Other(String),
}

impl std::fmt::Display for DevelopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DevelopError::NotDeveloped => write!(f, "{}", crate::t!("develop-none")),
            DevelopError::Unavailable(engine) => write!(
                f,
                "{}",
                crate::t!(
                    "develop-unavailable",
                    engine = engine.name(),
                    id = engine.id()
                )
            ),
            DevelopError::Cancelled => write!(f, "annulé"),
            DevelopError::Failed(engine, e) => write!(
                f,
                "{}",
                crate::t!("develop-failed", engine = engine.name(), error = e.as_str())
            ),
            DevelopError::Other(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for DevelopError {}

/// La ligne de commande de `command`, pour le journal (programme et arguments entre
/// guillemets s'ils contiennent une espace).
pub(crate) fn command_line(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|a| {
            let a = a.to_string_lossy();
            if a.contains(' ') || a.is_empty() {
                format!("\"{a}\"")
            } else {
                a.into_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Ligne d'erreur d'une sortie de logiciel : la première qui contient « ERROR », sinon
/// la dernière non vide. Retour du 22/11/2026 : l'AppImage de darktable finit par des
/// avertissements sans conséquence (« Failed to load module… libgvfsdbus.so ») ; la vraie
/// raison (« ERROR: can't acquire database lock ») était plus haut.
pub(crate) fn error_line(output: &str) -> Option<&str> {
    let mut lines = output.lines().map(str::trim).filter(|l| !l.is_empty());
    let all: Vec<&str> = lines.by_ref().collect();
    all.iter()
        .find(|l| l.contains("ERROR"))
        .or(all.last())
        .copied()
}

/// **Un seul rendu par un logiciel de développement à la fois**, tous logiciels confondus.
/// D'abord pour darktable (retour du 22/11/2026 : tous partagent le dossier de
/// configuration de `tri`, dont darktable verrouille la base, « database is locked ») ;
/// puis pour tous (retour du 05/12/2026 : deux exports Greycard en même temps, la grille et
/// le développement du dossier, chacun avec ses modèles, figeaient une petite machine et le
/// système tuait un processus). Les rendus, et les exports.
static DEVELOP: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Attend le tour des logiciels de développement ([`DEVELOP`]) ; `None` si `cancel` est
/// levé avant.
pub(crate) fn develop_turn(cancel: &AtomicBool) -> Option<std::sync::MutexGuard<'static, ()>> {
    loop {
        match DEVELOP.try_lock() {
            Ok(guard) => return Some(guard),
            Err(std::sync::TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {}
        }
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Un logiciel de développement a échoué (issue n° 398) : tout le détail au journal
/// (image, commande, code de sortie, messages complets) ; l'erreur ne garde que la ligne
/// d'erreur des messages ([`error_line`]), sinon `fallback` (le nom de l'outil).
pub(crate) fn tool_failed(
    engine: Engine,
    image: Option<&Path>,
    command: &Command,
    status: Option<std::process::ExitStatus>,
    output: &str,
    fallback: &str,
) -> DevelopError {
    let last = match status {
        Some(status) if killed_by_system(status) => killed_message(),
        _ => error_line(output).unwrap_or(fallback).to_string(),
    };
    let mut detail = String::new();
    if let Some(image) = image {
        detail.push_str(&format!("image: {}\n", image.display()));
    }
    detail.push_str(&format!("command: {}\n", command_line(command)));
    match status {
        Some(status) => detail.push_str(&format!("exit: {status}\n")),
        None => detail.push_str("exit: (did not start)\n"),
    }
    if output.trim().is_empty() {
        detail.push_str("output: (empty)");
    } else {
        detail.push_str("output:\n");
        detail.push_str(output.trim_end());
    }
    crate::log::error(
        "develop",
        &format!("{} failed: {last}", engine.name()),
        &detail,
    );
    DevelopError::Failed(engine, last)
}

/// darktable, prêt à développer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Darktable {
    /// `darktable-cli` ([`find_darktable`]).
    pub cli: Cli,
    /// Configuration propre à `tri` (dans son cache) : jamais celle de l'utilisateur.
    pub config_dir: PathBuf,
    /// Haute qualité (`--hq`).
    pub high_quality: bool,
    /// Mémoire que darktable s'accorde (`[develop] darktable_resources`), `""` : son
    /// défaut.
    pub resources: String,
}

/// Valeurs de `resourcelevel` connues de darktable (≥ 4.0), de la moins gourmande à la
/// plus gourmande.
pub const DARKTABLE_RESOURCES: [&str; 6] = [
    "mini",
    "notebook",
    "small",
    "default",
    "large",
    "unrestricted",
];

impl Darktable {
    /// `--conf resourcelevel=…` pour `darktable-cli`, ou rien (valeur vide ou inconnue :
    /// le défaut de darktable).
    pub fn resource_conf(&self) -> Option<String> {
        let level = self.resources.trim();
        DARKTABLE_RESOURCES
            .contains(&level)
            .then(|| format!("resourcelevel={level}"))
    }
}

/// Le système a-t-il arrêté le programme ? Sous Unix, `SIGKILL` : ce qu'envoie le noyau
/// quand la mémoire manque (10/12/2026, Linux Mint : darktable-cli tué, « signal: 9 »).
pub(crate) fn killed_by_system(status: std::process::ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal() == Some(9)
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        false
    }
}

/// L'explication montrée quand le système a arrêté un logiciel ([`killed_by_system`]) ;
/// le nom du logiciel la précède dans l'erreur.
pub(crate) fn killed_message() -> String {
    crate::t!("develop-killed")
}

impl Developer for Darktable {
    fn engine(&self) -> Engine {
        Engine::Darktable
    }

    /// L'interface de darktable sur `dir` : la table lumineuse s'ouvre avec ce dossier
    /// comme collection (importé au besoin) ; une instance déjà ouverte le reçoit, par
    /// D-Bus sous Linux, par le système sous macOS (`open -a`, voir [`darktable_gui`]).
    /// Avec la configuration de l'utilisateur, pas celle de `tri`.
    fn open_folder(&self, dir: &Path) -> Option<Command> {
        let mut command = darktable_gui(&self.cli)?.command();
        command.arg(dir);
        Some(command)
    }

    /// Sous Windows seulement (ni D-Bus ni `open -a`) : darktable déjà ouvert. Sous
    /// macOS, le lancer directement alors le faisait planter (28/10/2026) ; `open -a`
    /// passe le dossier à l'instance ouverte. Les rendus de `tri` passent par
    /// `darktable-cli`, qui ne compte pas.
    fn open_blocked(&self) -> bool {
        cfg!(windows) && crate::process::running("darktable")
    }

    /// Bibliothèque en mémoire, sidecars jamais écrits.
    fn render(
        &self,
        image: &Path,
        sidecar: &Path,
        out: &Path,
        side: u32,
        cancel: &AtomicBool,
    ) -> Result<(), DevelopError> {
        render_darktable(self, image, sidecar, out, side, cancel)
    }
}

fn render_darktable(
    dt: &Darktable,
    image: &Path,
    sidecar: &Path,
    out: &Path,
    side: u32,
    cancel: &AtomicBool,
) -> Result<(), DevelopError> {
    // Un seul rendu de développement à la fois ([`DEVELOP`]).
    let Some(_turn) = develop_turn(cancel) else {
        return Err(DevelopError::Cancelled);
    };
    std::fs::create_dir_all(&dt.config_dir)
        .map_err(|e| DevelopError::Failed(Engine::Darktable, e.to_string()))?;
    let _ = std::fs::remove_file(out);
    // Ce que darktable écrit sur sa sortie standard : gardé dans un fichier (un tube
    // plein le bloquerait), joint au message s'il échoue (il y écrit certaines erreurs).
    let stdout_path = dt.config_dir.join(format!(
        "cli-{}-{:?}.log",
        std::process::id(),
        std::thread::current().id()
    ));
    let stdout = std::fs::File::create(&stdout_path)
        .map_err(|e| DevelopError::Failed(Engine::Darktable, e.to_string()))?;
    let result = run_darktable(dt, image, sidecar, out, side, cancel, stdout, &stdout_path);
    let _ = std::fs::remove_file(&stdout_path);
    result
}

/// Lance darktable-cli (voir [`render_darktable`]), sa sortie standard dans `stdout`
/// (`stdout_path`).
#[allow(clippy::too_many_arguments)]
fn run_darktable(
    dt: &Darktable,
    image: &Path,
    sidecar: &Path,
    out: &Path,
    side: u32,
    cancel: &AtomicBool,
    stdout: std::fs::File,
    stdout_path: &Path,
) -> Result<(), DevelopError> {
    let side = side.to_string();
    let source = crate::media::source(image);
    let mut command = dt.cli.command_with_access(
        &[dir_of(&source), dir_of(sidecar)],
        &[dir_of(out), &dt.config_dir],
    );
    command
        // Clone darktable : l'image d'origine, avec le sidecar du clone.
        .arg(source.as_ref())
        .arg(sidecar)
        .arg(out)
        .args(["--width", &side, "--height", &side])
        .args(["--hq", if dt.high_quality { "true" } else { "false" }])
        .arg("--core")
        .arg("--configdir")
        .arg(&dt.config_dir)
        .args(["--library", ":memory:"])
        // Jamais de sidecar écrit, quelle que soit la configuration de darktable.
        .args(["--conf", "write_sidecar_files=never"]);
    if let Some(conf) = dt.resource_conf() {
        command.args(["--conf", &conf]);
    }
    command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::piped());
    let mut child = crate::process::spawn(&mut command).map_err(|e| {
        tool_failed(
            Engine::Darktable,
            Some(image),
            &command,
            None,
            &e.to_string(),
            "darktable-cli",
        )
    })?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DevelopError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() && out.is_file() {
                    return Ok(());
                }
                let mut message = std::fs::read_to_string(stdout_path).unwrap_or_default();
                if let Some(mut err) = child.stderr.take() {
                    use std::io::Read;
                    let _ = err.read_to_string(&mut message);
                }
                if status.success() {
                    message.push_str("\n(no output file written)");
                }
                // L'explication de `tri`, en dernière ligne (celle que montre l'erreur) :
                // retour du 16/11/2026, un darktable 4.6 ne connaissait pas AgX (5.x).
                if let Some(hint) = darktable_hint(&dt.cli, sidecar) {
                    message.push_str(&format!("\ntri: {hint}"));
                }
                return Err(tool_failed(
                    Engine::Darktable,
                    Some(image),
                    &command,
                    Some(status),
                    &message,
                    "darktable-cli",
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(DevelopError::Failed(Engine::Darktable, e.to_string())),
        }
    }
}

// --- Diagnostic d'un échec de darktable (retour du 16/11/2026) ------------------------
//
// Un sidecar développé avec un darktable plus récent (module AgX de la 5.x) échouait sous
// Mint avec le darktable 4.6 du système, sans un mot. Plutôt qu'une table des versions
// d'apparition des modules (à tenir à jour), on demande au darktable installé : chaque
// module est un fichier `lib<module>.so` (`.dll`) de son dossier de plugins.

/// Pourquoi darktable `cli` a pu échouer sur `sidecar` : les modules du développement
/// qu'il ne connaît pas (un darktable plus ancien que celui qui a développé), s'il y en
/// a et si son dossier de plugins est trouvé.
fn darktable_hint(cli: &Cli, sidecar: &Path) -> Option<String> {
    let text = std::fs::read_to_string(sidecar).ok()?;
    let plugins = darktable_plugins(cli)?;
    let unknown = unknown_modules(&plugins, &sidecar_operations(&text));
    if unknown.is_empty() {
        return None;
    }
    let version = darktable_version(cli).unwrap_or_else(|| "?".to_string());
    Some(crate::t!(
        "develop-darktable-unknown-modules",
        version = version.as_str(),
        modules = unknown.join(", ").as_str()
    ))
}

/// Les modules (`darktable:operation`) de l'historique d'un sidecar darktable, sans
/// doublon, dans l'ordre (attribut ou élément).
fn sidecar_operations(xmp: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (open, close) in [
        ("darktable:operation=\"", "\""),
        ("<darktable:operation>", "</darktable:operation>"),
    ] {
        let mut rest = xmp;
        while let Some(at) = rest.find(open) {
            rest = &rest[at + open.len()..];
            let Some(end) = rest.find(close) else { break };
            let name = rest[..end].trim();
            if !name.is_empty() && !found.iter().any(|f| f == name) {
                found.push(name.to_string());
            }
            rest = &rest[end..];
        }
    }
    found
}

/// Les modules de `operations` sans fichier dans le dossier de plugins `plugins`.
fn unknown_modules(plugins: &Path, operations: &[String]) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(plugins) else {
        return Vec::new();
    };
    let known: std::collections::HashSet<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let stem = name.split('.').next()?.to_string();
            Some(stem.strip_prefix("lib").unwrap_or(&stem).to_string())
        })
        .collect();
    // Dossier vide ou illisible : rien n'est sûr, rien n'est dit.
    if known.is_empty() {
        return Vec::new();
    }
    operations
        .iter()
        .filter(|op| !known.contains(op.as_str()))
        .cloned()
        .collect()
}

/// Dossier des modules d'un darktable installé normalement (pas Flatpak) : à côté du
/// programme (`Contents/Resources/lib/darktable/plugins` sur macOS,
/// `/usr/lib/<arch>/darktable/plugins` d'un paquet Linux, `lib/darktable/plugins`).
fn darktable_plugins(cli: &Cli) -> Option<PathBuf> {
    if !cli.args.is_empty() {
        return None;
    }
    let program = std::fs::canonicalize(&cli.program).ok()?;
    let prefix = program.parent()?.parent()?;
    let mut candidates = vec![
        prefix.join("Resources/lib/darktable/plugins"),
        prefix.join("lib/darktable/plugins"),
        prefix.join("lib64/darktable/plugins"),
    ];
    if let Ok(entries) = std::fs::read_dir(prefix.join("lib")) {
        candidates.extend(
            entries
                .flatten()
                .map(|e| e.path().join("darktable/plugins")),
        );
    }
    candidates.into_iter().find(|p| p.is_dir())
}

/// Version de darktable `cli` (« 5.6.2 »), demandée une fois par programme.
fn darktable_version(cli: &Cli) -> Option<String> {
    use std::sync::{Mutex, OnceLock};
    static KNOWN: OnceLock<Mutex<std::collections::HashMap<String, Option<String>>>> =
        OnceLock::new();
    let key = cli.to_string();
    let known = KNOWN.get_or_init(Default::default);
    if let Some(v) = known.lock().ok()?.get(&key) {
        return v.clone();
    }
    let output = cli
        .command()
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok();
    let version = output.and_then(|o| parse_darktable_version(&String::from_utf8_lossy(&o.stdout)));
    known.lock().ok()?.insert(key, version.clone());
    version
}

/// Version lue dans la sortie de `darktable-cli --version` : le premier mot qui commence
/// par un chiffre sur la première ligne qui parle de darktable.
fn parse_darktable_version(text: &str) -> Option<String> {
    text.lines()
        .find(|l| l.to_lowercase().contains("darktable"))?
        .split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| w.trim_end_matches([',', '.']).to_string())
}

/// RapidRAW, prêt à développer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RapidRaw {
    /// Exécutable de RapidRAW ([`find_rapidraw`]).
    pub cli: Cli,
    /// Fichiers de travail (export temporaire, messages), dans le cache de `tri`.
    pub work_dir: PathBuf,
}

impl Developer for RapidRaw {
    fn engine(&self) -> Engine {
        Engine::RapidRaw
    }

    /// `rapidraw export` (RapidRAW ≥ 1.6, sans interface) applique de lui-même le
    /// sidecar `.rrdata` posé à côté de l'image ; il exporte à pleine taille, réduit
    /// ensuite à `side`. Interface de RapidRAW ouverte, il a rendu une image toute noire
    /// sans signaler d'erreur (essai du 26/10/2026) : refusée, avec un message clair.
    fn render(
        &self,
        image: &Path,
        _sidecar: &Path,
        out: &Path,
        side: u32,
        cancel: &AtomicBool,
    ) -> Result<(), DevelopError> {
        // Un seul rendu de développement à la fois ([`DEVELOP`]).
        let Some(_turn) = develop_turn(cancel) else {
            return Err(DevelopError::Cancelled);
        };
        let failed =
            |e: &dyn std::fmt::Display| DevelopError::Failed(Engine::RapidRaw, e.to_string());
        std::fs::create_dir_all(&self.work_dir).map_err(|e| failed(&e))?;
        let id = format!("{}-{:?}", std::process::id(), std::thread::current().id());
        let export = self.work_dir.join(format!("export-{id}.jpg"));
        let log = self.work_dir.join(format!("export-{id}.log"));
        let _ = std::fs::remove_file(&export);
        // Messages dans un fichier plutôt qu'un tube : un programme bavard ne bloque pas.
        let messages = std::fs::File::create(&log).map_err(|e| failed(&e))?;
        // Une copie virtuelle : RapidRAW n'exporte que la photo ; ses réglages à elle lui
        // sont passés (`--adjustments`, vu dans son code le 30/10/2026).
        let development = crate::developments::get(image);
        let photo = development.as_ref().map_or(image, |d| d.photo.as_path());
        let adjustments = match &development {
            Some(d) if d.copy != crate::developments::Copy::Main => {
                let text = std::fs::read_to_string(&d.sidecar).map_err(|e| failed(&e))?;
                let json = crate::rrdata::adjustments(&text).map_err(|e| failed(&e))?;
                let file = self.work_dir.join(format!("adjustments-{id}.json"));
                std::fs::write(&file, json.to_string()).map_err(|e| failed(&e))?;
                Some(file)
            }
            _ => None,
        };
        let mut command = self
            .cli
            .command_with_access(&[dir_of(photo)], &[&self.work_dir]);
        command.arg("export").arg(photo);
        if let Some(file) = &adjustments {
            command.arg("--adjustments").arg(file);
        }
        command
            .arg("--output")
            .arg(&export)
            .args(["--format", "jpeg", "--quality", "95"])
            .stdin(Stdio::null())
            .stdout(messages.try_clone().map_err(|e| failed(&e))?)
            .stderr(messages);
        let child = crate::process::spawn(&mut command).map_err(|e| {
            tool_failed(
                Engine::RapidRaw,
                Some(image),
                &command,
                None,
                &e.to_string(),
                "rapidraw export",
            )
        })?;
        let status = wait(child, Engine::RapidRaw, cancel);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = std::fs::remove_file(&log);
        let result = match status {
            Ok(status) if status.success() && export.is_file() => {
                shrink(&export, out, side).map_err(|e| failed(&e))
            }
            Ok(_) if text.contains("already running") => {
                Err(failed(&crate::t!("develop-rapidraw-open")))
            }
            Ok(status) => Err(tool_failed(
                Engine::RapidRaw,
                Some(image),
                &command,
                Some(status),
                &text,
                "rapidraw export",
            )),
            Err(e) => Err(e),
        };
        let _ = std::fs::remove_file(&export);
        if let Some(file) = adjustments {
            let _ = std::fs::remove_file(file);
        }
        result
    }
}

/// RawTherapee ou ART (31/10/2026) : `rawtherapee-cli` / `ART-cli -o <dossier> -p <profil>
/// -j95 -Y -c <image>` applique le profil (`.pp3` / `.arp`) à l'image et écrit
/// `<dossier>/<nom>.jpg` ; pas d'option de taille, `tri` réduit ensuite à `side`.
#[derive(Debug)]
pub struct ProfileTool {
    /// RawTherapee ou ART.
    pub engine: Engine,
    /// Sa ligne de commande ([`find_profile_cli`]).
    pub cli: Cli,
    /// Fichiers de travail (export temporaire, messages), dans le cache de `tri`.
    pub work_dir: PathBuf,
}

impl ProfileTool {
    /// Rendu complet de `image` avec le profil `sidecar`, en **TIFF 16 bits** à pleine
    /// résolution dans `export_dir` (l'export, 07/11/2026 : un développement RawTherapee ou
    /// ART partait sans son développement). L'espace couleur est celui du profil (son
    /// ICC est intégré au TIFF). Renvoie le fichier écrit.
    pub fn render_tiff(
        &self,
        image: &Path,
        sidecar: &Path,
        export_dir: &Path,
        cancel: &AtomicBool,
    ) -> Result<PathBuf, DevelopError> {
        self.run(image, sidecar, export_dir, &["-t", "-b16"], "tif", cancel)
    }

    /// `rawtherapee-cli` / `ART-cli -o <export_dir> -p <sidecar> <format> -Y -c <photo>` :
    /// le fichier produit, d'extension `ext` (le logiciel le nomme lui-même).
    fn run(
        &self,
        image: &Path,
        sidecar: &Path,
        export_dir: &Path,
        format: &[&str],
        ext: &str,
        cancel: &AtomicBool,
    ) -> Result<PathBuf, DevelopError> {
        // Un seul rendu de développement à la fois ([`DEVELOP`]) : les rendus et les
        // exports passent tous ici.
        let Some(_turn) = develop_turn(cancel) else {
            return Err(DevelopError::Cancelled);
        };
        let engine = self.engine;
        let failed = |e: &dyn std::fmt::Display| DevelopError::Failed(engine, e.to_string());
        // Un développement (`IMG@rt.RAF`, chemin propre, jamais sur le disque) : le
        // logiciel reçoit la photo (vérifié sur RawTherapee 5.13 le 31/10/2026 : le lot
        // rendait l'entrée du développement et échouait).
        let photo =
            crate::developments::get(image).map_or_else(|| image.to_path_buf(), |d| d.photo);
        std::fs::create_dir_all(export_dir).map_err(|e| failed(&e))?;
        let log = export_dir.with_extension("log");
        let messages = std::fs::File::create(&log).map_err(|e| failed(&e))?;
        // Une AppImage (le nom de la commande en argument, [`find_profile_cli`]) : son
        // binaire extrait, avec ses bibliothèques.
        let mut command = if is_appimage(&self.cli.program) {
            let name = self.cli.args.first().cloned().unwrap_or_default();
            let (bin, lib) =
                appimage_cli(&self.cli.program, &name, &self.work_dir.join("appimage"))
                    .map_err(|e| failed(&e))?;
            let mut command = crate::process::command(&bin);
            crate::process::background(&mut command);
            let path = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
            let mut paths = vec![lib];
            paths.extend(std::env::split_paths(&path));
            if let Ok(joined) = std::env::join_paths(paths) {
                command.env("LD_LIBRARY_PATH", joined);
            }
            command
        } else {
            self.cli
                .command_with_access(&[dir_of(&photo), dir_of(sidecar)], &[export_dir])
        };
        command
            .arg("-o")
            .arg(export_dir)
            .arg("-p")
            .arg(sidecar)
            .args(format)
            .args(["-Y", "-c"])
            .arg(&photo)
            .stdin(Stdio::null())
            .stdout(messages.try_clone().map_err(|e| failed(&e))?)
            .stderr(messages);
        let tool = profile_cli_names(engine).0;
        let child = crate::process::spawn(&mut command)
            .map_err(|e| tool_failed(engine, Some(image), &command, None, &e.to_string(), tool))?;
        let status = wait(child, engine, cancel);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = std::fs::remove_file(&log);
        let produced = std::fs::read_dir(export_dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    e.eq_ignore_ascii_case(ext) || (ext == "tif" && e.eq_ignore_ascii_case("tiff"))
                })
            });
        match (status, produced) {
            (Ok(status), Some(file)) if status.success() => Ok(file),
            (Ok(status), produced) => {
                let mut text = text;
                if status.success() && produced.is_none() {
                    text.push_str("\n(no output file written)");
                }
                Err(tool_failed(
                    engine,
                    Some(image),
                    &command,
                    Some(status),
                    &text,
                    tool,
                ))
            }
            (Err(e), _) => Err(e),
        }
    }
}

impl Developer for ProfileTool {
    fn engine(&self) -> Engine {
        self.engine
    }

    fn render(
        &self,
        image: &Path,
        sidecar: &Path,
        out: &Path,
        side: u32,
        cancel: &AtomicBool,
    ) -> Result<(), DevelopError> {
        let engine = self.engine;
        let failed = |e: &dyn std::fmt::Display| DevelopError::Failed(engine, e.to_string());
        let id = format!("{}-{:?}", std::process::id(), std::thread::current().id());
        // Un dossier de sortie par rendu : le logiciel nomme lui-même le fichier
        // (`<nom sans extension>.jpg`).
        let export_dir = self.work_dir.join(format!("export-{id}"));
        let result = self
            .run(image, sidecar, &export_dir, &["-j95"], "jpg", cancel)
            .and_then(|export| shrink(&export, out, side).map_err(|e| failed(&e)));
        let _ = std::fs::remove_dir_all(&export_dir);
        result
    }

    /// `rawtherapee <dossier>` / `ART <dossier>` : l'interface à côté de la ligne de
    /// commande (même dossier, nom sans `-cli`), si elle est là ; une AppImage ou un
    /// Flatpak ouvre l'interface par le programme lui-même.
    fn open_folder(&self, dir: &Path) -> Option<Command> {
        let (_, app) = profile_cli_names(self.engine);
        if self.cli.args.is_empty() {
            let name = if cfg!(windows) {
                format!("{app}.exe")
            } else {
                app.to_string()
            };
            let gui = self.cli.program.with_file_name(name);
            if !gui.is_file() {
                return None;
            }
            let mut command = crate::process::command(&gui);
            command.arg(dir);
            return Some(command);
        }
        let mut command = crate::process::command(&self.cli.program);
        command.args(
            self.cli
                .args
                .iter()
                .filter(|a| !a.starts_with("--command=") && !a.ends_with("-cli")),
        );
        command.arg(dir);
        Some(command)
    }
}

/// Attend la fin de `child` ; `cancel` l'arrête.
pub(crate) fn wait(
    mut child: std::process::Child,
    engine: Engine,
    cancel: &AtomicBool,
) -> Result<std::process::ExitStatus, DevelopError> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DevelopError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(DevelopError::Failed(engine, e.to_string())),
        }
    }
}

/// Qualité JPEG des aperçus développés réduits par `tri` ([`shrink`]) : celle du cache
/// (`[cache] jpeg_quality`), posée par le scheduler avant chaque rendu
/// ([`set_preview_quality`]). Revue du 14/12/2026 : la valeur par défaut était écrite en
/// dur, le réglage ignoré pour ces aperçus.
static PREVIEW_QUALITY: std::sync::atomic::AtomicU8 =
    std::sync::atomic::AtomicU8::new(crate::cache::DEFAULT_JPEG_QUALITY);

/// Règle la qualité JPEG des aperçus développés réduits par `tri` (celle du cache).
pub fn set_preview_quality(quality: u8) {
    PREVIEW_QUALITY.store(quality.clamp(1, 100), Ordering::Relaxed);
}

/// Le JPEG `from`, réduit au côté long `side`, écrit dans `to` (qualité du cache), avec
/// son profil ICC.
/// Une image toute noire (aucun pixel au-dessus de 0) est refusée : c'est ce que rend
/// RapidRAW quand son interface est ouverte, jamais une vraie photo (le bruit du capteur
/// suffit à dépasser 0).
fn shrink(from: &Path, to: &Path, side: u32) -> Result<(), String> {
    let bytes = std::fs::read(from).map_err(|e| e.to_string())?;
    let bitmap = crate::jpeg::decode(&bytes, side)
        .map_err(|e| e.to_string())?
        .fit(side);
    if bitmap.data.iter().all(|&v| v == 0) {
        return Err(crate::t!("develop-rapidraw-black"));
    }
    let jpeg = crate::jpeg::encode(
        &bitmap,
        PREVIEW_QUALITY.load(Ordering::Relaxed),
        crate::jpeg::Chroma::Half,
    )
    .map_err(|e| e.to_string())?;
    // Son profil le suit (celui du profil de sortie du développement, jamais imposé par
    // `tri`) : l'affichage le convertit à la lecture (`colour`).
    let jpeg = match crate::jpeg::icc_profile(&bytes) {
        Some(icc) => crate::jpeg::with_icc(&jpeg, &icc).unwrap_or(jpeg),
        None => jpeg,
    };
    std::fs::write(to, jpeg).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrunk_previews_use_the_quality_of_the_cache() {
        // Revue du 14/12/2026 : `[cache] jpeg_quality` était ignoré pour les aperçus
        // développés que `tri` réduit (qualité par défaut écrite en dur).
        let dir = tempfile::tempdir().unwrap();
        // Une image bruitée : la qualité change nettement la taille.
        let mut seed = 1u32;
        let data: Vec<u8> = (0..200 * 150 * 3)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) as u8
            })
            .collect();
        let bitmap = crate::bitmap::Bitmap {
            width: 200,
            height: 150,
            data,
        };
        let from = dir.path().join("export.jpg");
        let jpeg = crate::jpeg::encode(&bitmap, 98, crate::jpeg::Chroma::Full).unwrap();
        std::fs::write(&from, jpeg).unwrap();
        let size = |quality: u8| {
            set_preview_quality(quality);
            let to = dir.path().join(format!("{quality}.jpg"));
            shrink(&from, &to, 100).unwrap();
            std::fs::metadata(&to).unwrap().len()
        };
        let (low, high) = (size(30), size(95));
        set_preview_quality(crate::cache::DEFAULT_JPEG_QUALITY);
        assert!(low * 2 < high, "{low} / {high}");
    }

    #[test]
    fn darktable_memory_level_is_passed_only_when_darktable_knows_it() {
        let dt = |level: &str| Darktable {
            cli: Cli {
                program: "darktable-cli".into(),
                args: Vec::new(),
            },
            config_dir: PathBuf::new(),
            high_quality: false,
            resources: level.into(),
        };
        assert_eq!(
            dt(&DevelopSettings::default().darktable_resources).resource_conf(),
            Some("resourcelevel=small".into())
        );
        assert_eq!(
            dt(" large ").resource_conf(),
            Some("resourcelevel=large".into())
        );
        assert_eq!(dt("").resource_conf(), None, "son propre défaut");
        assert_eq!(dt("huge").resource_conf(), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_killed_by_the_system_is_told_in_plain_words() {
        let killed = std::process::Command::new("/bin/sh")
            .args(["-c", "kill -9 $$"])
            .status()
            .unwrap();
        assert!(killed_by_system(killed));
        let failed = std::process::Command::new("/bin/sh")
            .args(["-c", "exit 1"])
            .status()
            .unwrap();
        assert!(!killed_by_system(failed));
        let command = Command::new("darktable-cli");
        let error = tool_failed(
            Engine::Darktable,
            None,
            &command,
            Some(killed),
            "Failed to load module: libgvfsdbus.so",
            "darktable-cli",
        );
        assert!(
            matches!(&error, DevelopError::Failed(Engine::Darktable, m) if *m == killed_message()),
            "{error:?}"
        );
    }

    #[test]
    fn a_flatpak_gets_access_to_the_folders_of_its_render() {
        // Retour du 05/12/2026 : RapidRAW en Flatpak ne voyait pas le dossier de la photo
        // (« Source path does not exist »). `--filesystem=` le temps du lancement.
        let flatpak = Cli {
            program: PathBuf::from("flatpak"),
            args: vec!["run".into(), "io.github.CyberTimon.RapidRAW".into()],
        };
        let cmd = flatpak.command_with_access(
            &[Path::new("/p/séance"), Path::new("/c/work")],
            &[Path::new("/c/work")],
        );
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        // Chemins absolus (sous Windows, avec la lettre du lecteur).
        let abs = |p: &str| std::path::absolute(p).unwrap().display().to_string();
        assert_eq!(
            args,
            [
                "run".to_string(),
                format!("--filesystem={}", abs("/c/work")),
                format!("--filesystem={}:ro", abs("/p/séance")),
                "io.github.CyberTimon.RapidRAW".to_string()
            ]
        );
        // Un programme installé normalement : rien de plus.
        let native = Cli::native(PathBuf::from("/usr/bin/darktable-cli"));
        let cmd = native.command_with_access(&[Path::new("/p")], &[Path::new("/c")]);
        assert_eq!(cmd.get_args().count(), 0);
        assert_eq!(dir_of(Path::new("/p/a.RAF")), Path::new("/p"));
    }

    #[test]
    fn disabling_a_software_is_told_from_its_setting_emptied() {
        // #659 : seulement un réglage vidé, pas un logiciel introuvable.
        let old = DevelopSettings::default();
        let mut new = old.clone();
        assert!(old.disabled_by(&new).is_empty());
        new.rapidraw = String::new();
        new.art = "/opt/ART-cli".into();
        assert_eq!(old.disabled_by(&new), [Engine::RapidRaw]);
        assert!(
            new.disabled_by(&old).is_empty(),
            "réactivé : rien de désactivé"
        );
    }

    #[test]
    fn a_render_never_changes_the_sidecars() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        let rr = dir.path().join("DSCF0001.RAF.rrdata");
        let xmp = dir.path().join("DSCF0001.xmp");
        let other = dir.path().join("DSCF0002.RAF.rrdata");
        for (p, text) in [
            (&image, "raw"),
            (&rr, "jaune, vert"),
            (&xmp, "x"),
            (&other, "o"),
        ] {
            std::fs::write(p, text).unwrap();
        }
        let before = std::fs::metadata(&rr).unwrap().modified().unwrap();
        {
            let _guard = SidecarGuard::protect(&image);
            std::thread::sleep(std::time::Duration::from_millis(20));
            std::fs::write(&rr, "jaune").unwrap();
            std::fs::write(&other, "autre photo").unwrap();
        }
        assert_eq!(std::fs::read_to_string(&rr).unwrap(), "jaune, vert");
        assert_eq!(std::fs::metadata(&rr).unwrap().modified().unwrap(), before);
        assert_eq!(
            std::fs::read_to_string(&other).unwrap(),
            "autre photo",
            "pas la sienne"
        );
        assert_eq!(std::fs::read_to_string(&image).unwrap(), "raw");
    }

    #[test]
    fn the_darktable_interface_is_found_next_to_its_cli() {
        let dir = tempfile::tempdir().unwrap();
        let cli = dir.path().join("darktable-cli");
        std::fs::write(&cli, "").unwrap();
        assert_eq!(
            darktable_gui(&Cli::native(cli.clone())),
            None,
            "pas d'interface"
        );
        std::fs::write(dir.path().join("darktable"), "").unwrap();
        let gui = darktable_gui(&Cli::native(cli)).unwrap();
        assert_eq!(gui.program, dir.path().join("darktable"));
        // macOS : l'application par `open -a`, qui passe le dossier à l'instance ouverte.
        let macos = dir.path().join("darktable.app/Contents/MacOS");
        std::fs::create_dir_all(&macos).unwrap();
        for name in ["darktable-cli", "darktable"] {
            std::fs::write(macos.join(name), "").unwrap();
        }
        let app = Cli::native(macos.join("darktable-cli"));
        let gui = darktable_gui_on(&app, "macos").unwrap();
        let bundle = dir.path().join("darktable.app");
        assert_eq!(gui.program, PathBuf::from("open"));
        assert_eq!(gui.args, ["-a".to_string(), bundle.display().to_string()]);
        assert_eq!(
            darktable_gui_on(&app, "linux").unwrap().program,
            macos.join("darktable"),
            "hors de macOS, le programme"
        );
        // AppImage : elle-même, sans la commande `darktable-cli`.
        let image = PathBuf::from("/home/u/AppImages/darktable.appimage");
        let gui = darktable_gui(&cli_for(image.clone())).unwrap();
        assert_eq!((gui.program, gui.args), (image, Vec::<String>::new()));
        // Flatpak : l'application, sans `--command`.
        let flatpak = Cli {
            program: PathBuf::from("flatpak"),
            args: vec![
                "run".into(),
                "--command=darktable-cli".into(),
                FLATPAK_APP.into(),
            ],
        };
        assert_eq!(
            darktable_gui(&flatpak).unwrap().args,
            ["run".to_string(), FLATPAK_APP.into()]
        );
    }

    #[test]
    fn darktable_opens_a_folder_and_rapidraw_does_not() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["darktable-cli", "darktable", "rapidraw"] {
            std::fs::write(dir.path().join(name), "").unwrap();
        }
        let developers = Developers::none()
            .with(Arc::new(Darktable {
                cli: Cli::native(dir.path().join("darktable-cli")),
                config_dir: dir.path().join("config"),
                high_quality: false,
                resources: String::new(),
            }))
            .with(Arc::new(RapidRaw {
                cli: Cli::native(dir.path().join("rapidraw")),
                work_dir: dir.path().join("work"),
            }));
        assert_eq!(developers.folder_openers(), [Engine::Darktable]);
        let session = Path::new("/photos/2026-10-28_Jade");
        let command = developers.open_folder(Engine::Darktable, session).unwrap();
        assert_eq!(command.get_program(), dir.path().join("darktable"));
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(
            args,
            [session.as_os_str()],
            "la configuration de l'utilisateur"
        );
        assert!(developers.open_folder(Engine::RapidRaw, session).is_none());
    }

    /// Sidecar darktable minimal : `history_end`, puis les entrées `(num, opération,
    /// active, paramètres)`.
    fn sidecar(end: u32, entries: &[(u32, &str, bool, &str)]) -> String {
        let items: String = entries
            .iter()
            .map(|(num, op, on, params)| {
                format!(
                    r#"<rdf:li darktable:num="{num}" darktable:operation="{op}" darktable:enabled="{}" darktable:params="{params}" darktable:multi_priority="0"/>"#,
                    u8::from(*on)
                )
            })
            .collect();
        format!(
            r#"<rdf:Description darktable:history_end="{end}"><darktable:history><rdf:Seq>{items}</rdf:Seq></darktable:history></rdf:Description>"#
        )
    }

    #[test]
    fn the_developed_size_follows_the_darktable_crop() {
        // Paramètres relevés dans de vrais sidecars de l'utilisateur (darktable 5, crop v3).
        let tight = "8bd7213f08dd8b3e0000803fea56243f0000000000000000";
        let wide = "9d75823dbfa34b3d4af07f3fe8f77f3f0200000003000000";
        let auto = "ffffffff";
        let size = (6240, 4160);
        let xmp = sidecar(5, &[(0, "flip", true, auto), (1, "crop", true, tight)]);
        assert_eq!(developed_size(&xmp, size), Some((2295, 1534)));
        // Le dernier recadrage de l'historique actif ; ceux après history_end ne comptent pas.
        let xmp = sidecar(
            3,
            &[
                (1, "crop", true, tight),
                (2, "crop", true, wide),
                (3, "crop", true, tight),
            ],
        );
        assert_eq!(developed_size(&xmp, size), Some((5841, 3953)));
        // Recadrage éteint, ou pas de recadrage : l'image entière.
        let xmp = sidecar(3, &[(1, "crop", true, tight), (2, "crop", false, tight)]);
        assert_eq!(developed_size(&xmp, size), Some(size));
        assert_eq!(
            developed_size(&sidecar(1, &[(0, "exposure", true, "00")]), size),
            Some(size)
        );
        // Rotation choisie dans darktable (ici 90° : bit 4) : portrait.
        let xmp = sidecar(
            5,
            &[(0, "flip", true, "06000000"), (1, "crop", true, tight)],
        );
        assert_eq!(developed_size(&xmp, size), Some((1530, 2301)));
        // Redressement, perspective : taille inconnue plutôt que fausse.
        let xmp = sidecar(5, &[(0, "ashift", true, "00"), (1, "crop", true, tight)]);
        assert_eq!(developed_size(&xmp, size), None);
        // Paramètres compressés ou illisibles : inconnue aussi.
        let xmp = sidecar(5, &[(1, "crop", true, "gz12eJxj")]);
        assert_eq!(developed_size(&xmp, size), None);
    }

    /// Écrit un fichier et oublie son relevé, comme la surveillance du dossier quand un
    /// sidecar change ailleurs ([`crate::cache::forget_stamps`]).
    fn written(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> std::io::Result<()> {
        std::fs::write(path.as_ref(), contents)?;
        crate::cache::forget_stamps([path.as_ref()]);
        Ok(())
    }

    #[test]
    fn a_photo_with_developments_has_no_developed_render_of_its_own() {
        // Décidé le 30/10/2026 : le sidecar d'une photo appartient à son développement
        // (une image de la grille) ; la photo reste le rendu neutre.
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0002.RAF");
        written(&image, b"raw").unwrap();
        let sidecar = dir.path().join("DSCF0002.RAF.xmp");
        written(
            &sidecar,
            r#"<rdf:Description darktable:xmp_version="5" darktable:history_end="1"/>"#,
        )
        .unwrap();
        assert_eq!(Engine::Darktable.sidecar(&image), Some(sidecar.clone()));
        let development = crate::developments::Development {
            engine: Engine::Darktable,
            copy: crate::developments::Copy::Main,
            photo: image.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::set_for(&image, std::slice::from_ref(&development));
        assert_eq!(
            Engine::Darktable.sidecar(&image),
            None,
            "le sidecar est au développement"
        );
        assert_eq!(
            Engine::Darktable.sidecar(&development.path()),
            Some(sidecar)
        );
        assert_eq!(Engine::RapidRaw.sidecar(&development.path()), None);
        crate::developments::set_for(&image, &[]);
    }

    #[test]
    fn only_sidecars_written_by_darktable_or_with_a_history_count() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        written(&image, b"raw").unwrap();
        assert_eq!(darktable_sidecar(&image), None, "pas de sidecar");
        let sidecar = dir.path().join("DSCF0001.RAF.xmp");
        // Écrit par tri seul (notes) : pas de développement.
        written(&sidecar, r#"<x:xmpmeta xmp:Rating="3"/>"#).unwrap();
        assert_eq!(darktable_sidecar(&image), None);
        written(&sidecar, r#"<rdf:Description darktable:history_end="0"/>"#).unwrap();
        assert_eq!(darktable_sidecar(&image), None, "historique vide");
        // Importé dans darktable sans retouche (31/10/2026) : pas un développement.
        crate::cache::forget_stamps([sidecar.as_path()]);
        written(
            &sidecar,
            r#"<rdf:Description darktable:xmp_version="5" darktable:history_end="0"/>"#,
        )
        .unwrap();
        assert_eq!(darktable_sidecar(&image), None, "importé, non retouché");
        crate::cache::forget_stamps([sidecar.as_path()]);
        written(&sidecar, r#"<rdf:Description darktable:history_end="27"/>"#).unwrap();
        assert_eq!(darktable_sidecar(&image), Some(sidecar.clone()));
        written(&sidecar, "<darktable:history_end>4</darktable:history_end>").unwrap();
        assert_eq!(
            darktable_sidecar(&image),
            Some(sidecar.clone()),
            "en élément"
        );
        let before = stamp(&sidecar);
        std::thread::sleep(Duration::from_millis(10));
        written(&sidecar, r#"<rdf:Description darktable:history_end="28"/>"#).unwrap();
        assert_ne!(stamp(&sidecar), before, "modifié : autre empreinte");
    }

    #[test]
    fn rating_an_image_does_not_redo_its_darktable_render() {
        // Revue du 28/10/2026 : `tri` écrit les notes dans le sidecar de darktable ; seuls
        // les champs de darktable comptent pour le rendu, pas les notes ni les couleurs.
        let dir = tempfile::tempdir().unwrap();
        let sidecar = dir.path().join("DSCF0001.RAF.xmp");
        let xmp = |rating: u8, label: u8, exposure: &str| {
            format!(
                r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description
 xmp:Rating="{rating}" darktable:history_end="2" darktable:xmp_version="5">
 <darktable:colorlabels><rdf:Seq><rdf:li>{label}</rdf:li></rdf:Seq></darktable:colorlabels>
 <darktable:history><rdf:Seq>
  <rdf:li darktable:num="0" darktable:operation="exposure" darktable:params="{exposure}"/>
 </rdf:Seq></darktable:history></rdf:Description></rdf:RDF></x:xmpmeta>"#
            )
        };
        let write = |text: String| {
            written(&sidecar, text).unwrap();
            // Une autre date : la mémoire de l'empreinte ne doit pas suffire.
            std::thread::sleep(Duration::from_millis(10));
        };
        write(xmp(0, 0, "aa"));
        let developed = render_stamp(&sidecar);
        write(xmp(4, 2, "aa"));
        assert_eq!(
            render_stamp(&sidecar),
            developed,
            "étoiles et couleur : même rendu"
        );
        write(xmp(4, 2, "bb"));
        assert_ne!(
            render_stamp(&sidecar),
            developed,
            "exposition changée : autre rendu"
        );
        // Importée ou exportée dans darktable (retour du 24/11/2026) : ses dates, en
        // attributs ou en éléments, ne refont pas le rendu.
        write(xmp(4, 2, "bb"));
        let developed = render_stamp(&sidecar);
        write(xmp(4, 2, "bb").replace(
            "darktable:history_end=\"2\"",
            "darktable:history_end=\"2\" darktable:import_timestamp=\"63902551234567890\" \
             darktable:change_timestamp=\"63902551234567891\"",
        ));
        assert_eq!(render_stamp(&sidecar), developed, "importée : même rendu");
        write(xmp(4, 2, "bb").replace(
            "<darktable:history>",
            "<darktable:export_timestamp>63902559999999999</darktable:export_timestamp>\
             <darktable:print_timestamp>63902559999999998</darktable:print_timestamp>\
             <darktable:history>",
        ));
        assert_eq!(render_stamp(&sidecar), developed, "exportée : même rendu");
        // RapidRAW : les réglages seuls ; la note ne refait pas le rendu (31/10/2026).
        let rr = dir.path().join("DSCF0001.RAF.rrdata");
        written(&rr, r#"{"rating": 0, "adjustments": {"exposure": 1}}"#).unwrap();
        let before = render_stamp(&rr);
        std::thread::sleep(Duration::from_millis(10));
        written(
            &rr,
            r#"{"rating": 4, "flag": "pick", "adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        assert_eq!(render_stamp(&rr), before, "note posée : même rendu");
        std::thread::sleep(Duration::from_millis(10));
        written(&rr, r#"{"rating": 4, "adjustments": {"exposure": 2}}"#).unwrap();
        assert_ne!(render_stamp(&rr), before, "réglage changé : autre rendu");
    }

    #[test]
    fn the_developed_engine_follows_the_preference_then_the_latest() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        written(&image, b"raw").unwrap();
        let all = [Engine::Darktable];
        // Sans développement : rien (l'image garde le rendu LibRaw).
        assert_eq!(resolve(&image, Preference::Auto, &all), None);
        written(
            dir.path().join("DSCF0001.RAF.xmp"),
            r#"<rdf:Description darktable:history_end="3"/>"#,
        )
        .unwrap();
        assert_eq!(
            resolve(&image, Preference::Auto, &all),
            Some(Engine::Darktable)
        );
        assert_eq!(
            resolve(&image, Preference::Engine(Engine::Darktable), &all),
            Some(Engine::Darktable)
        );
        // Logiciel pas installé : son développement ne compte pas.
        assert_eq!(resolve(&image, Preference::Auto, &[]), None);
    }

    #[test]
    fn the_preference_is_read_from_the_configuration() {
        let read = |text: &str| crate::settings::parse::<DevelopSettings>(text).map(|s| s.default);
        assert_eq!(read("").unwrap(), Preference::Auto);
        assert_eq!(
            read("default = \"darktable\"").unwrap(),
            Preference::Engine(Engine::Darktable)
        );
        assert!(read("default = \"photoshop\"").is_err());
        assert_eq!(Preference::Engine(Engine::Darktable).id(), "darktable");
        assert_eq!(Engine::from_id("darktable"), Some(Engine::Darktable));
    }

    #[test]
    fn the_developed_filter_keeps_the_photo_with_its_registered_developments() {
        // 31/10/2026 : le développement enregistré porte le sidecar de la photo, et le
        // filtre ne gardait que lui ; la photo doit passer avec lui.
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("DSCF0001.RAF");
        let sidecar = dir.path().join("DSCF0001.RAF.xmp");
        written(&photo, b"raw").unwrap();
        written(&sidecar, r#"<rdf:Description darktable:history_end="2"/>"#).unwrap();
        let dev = crate::developments::Development {
            engine: Engine::Darktable,
            copy: crate::developments::Copy::Main,
            photo: photo.clone(),
            sidecar: sidecar.clone(),
        };
        crate::developments::set_for(&photo, std::slice::from_ref(&dev));
        let all = [Engine::Darktable, Engine::RapidRaw];
        let dt = DevelopedRule {
            engines: vec![Engine::Darktable],
        };
        assert!(dt.accepts(&photo, &all), "la photo, par son développement");
        assert!(dt.accepts(&dev.path(), &all), "le développement lui-même");
        let rr = DevelopedRule {
            engines: vec![Engine::RapidRaw],
        };
        assert!(!rr.accepts(&photo, &all));
        assert!(!rr.accepts(&dev.path(), &all));
        let none = DevelopedRule::default();
        assert!(
            !none.accepts(&photo, &all),
            "développée : pas « sans développement »"
        );
        crate::developments::set_for(&photo, &[]);
    }

    #[test]
    fn rapidraw_sidecars_and_executable() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        written(&image, b"raw").unwrap();
        assert_eq!(rapidraw_sidecar(&image), None);
        // Copie virtuelle seule : pas lue.
        written(dir.path().join("DSCF0001.RAF.a1b2.rrdata"), b"{}").unwrap();
        assert_eq!(rapidraw_sidecar(&image), None);
        let sidecar = dir.path().join("DSCF0001.RAF.rrdata");
        // Une note seule (sidecar écrit par `tri`) : pas un développement, rien à rendre.
        written(&sidecar, br#"{"rating": 3, "adjustments": null}"#).unwrap();
        assert_eq!(rapidraw_sidecar(&image), None, "note seule");
        written(
            &sidecar,
            br#"{"rating": 3, "adjustments": {"exposure": 0.5}}"#,
        )
        .unwrap();
        crate::cache::forget_stamps([sidecar.as_path()]);
        assert_eq!(rapidraw_sidecar(&image), Some(sidecar));
        assert_eq!(Engine::RapidRaw.sidecar(&image), rapidraw_sidecar(&image));
        assert_eq!(find_rapidraw(""), None, "désactivé");
        assert_eq!(find_rapidraw("/nulle/part/rapidraw"), None);
        let _ = find_rapidraw("auto"); // trouvé seulement s'il est installé
        let found = dir.path().join("RapidRAW.AppImage");
        written(&found, b"").unwrap();
        let cli = find_rapidraw(found.to_str().unwrap()).unwrap();
        assert!(
            cli.args.is_empty(),
            "l'AppImage reçoit `export` directement"
        );
    }

    #[test]
    fn with_two_developments_the_preference_wins_then_the_latest() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("DSCF0001.RAF");
        std::fs::write(&image, b"raw").unwrap();
        let both = [Engine::Darktable, Engine::RapidRaw];
        std::fs::write(
            dir.path().join("DSCF0001.RAF.xmp"),
            r#"<rdf:Description darktable:history_end="3"/>"#,
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(
            dir.path().join("DSCF0001.RAF.rrdata"),
            br#"{"adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        assert_eq!(
            resolve(&image, Preference::Auto, &both),
            Some(Engine::RapidRaw),
            "le plus récent"
        );
        assert_eq!(
            resolve(&image, Preference::Engine(Engine::Darktable), &both),
            Some(Engine::Darktable),
            "on travaille dans darktable, on essaie RapidRAW"
        );
        assert_eq!(
            resolve(
                &image,
                Preference::Engine(Engine::RapidRaw),
                &[Engine::Darktable]
            ),
            Some(Engine::Darktable),
            "RapidRAW pas installé"
        );
    }

    #[test]
    fn the_modules_of_a_darktable_history_are_read() {
        let xmp = r#"<rdf:li darktable:operation="rawprepare" darktable:enabled="1"/>
            <rdf:li darktable:operation="agx"/><rdf:li darktable:operation="agx"/>
            <rdf:li><darktable:operation>sigmoid</darktable:operation></rdf:li>"#;
        assert_eq!(sidecar_operations(xmp), ["rawprepare", "agx", "sigmoid"]);
        assert_eq!(
            parse_darktable_version("darktable 5.6.2\nCopyright (C) 2012-2026"),
            Some("5.6.2".into())
        );
        assert_eq!(
            parse_darktable_version("this is darktable-cli 4.6.1\n"),
            Some("4.6.1".into())
        );
        assert_eq!(parse_darktable_version("rien"), None);
    }

    /// Un faux darktable installé comme un paquet Linux : `bin/darktable-cli` (script qui
    /// dit sa version, sinon échoue sans un mot), et ses plugins `modules`.
    #[cfg(unix)]
    fn fake_darktable_package(dir: &Path, modules: &[&str]) -> Darktable {
        use std::os::unix::fs::PermissionsExt;
        let plugins = dir.join("usr/lib/x86_64-linux-gnu/darktable/plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        for m in modules {
            std::fs::write(plugins.join(format!("lib{m}.so")), "").unwrap();
        }
        std::fs::create_dir_all(dir.join("usr/bin")).unwrap();
        let script = dir.join("usr/bin/darktable-cli");
        std::fs::write(
            &script,
            "#!/bin/sh\n[ \"$1\" = --version ] && { echo 'this is darktable-cli 4.6.1'; exit 0; }\nexit 1\n",
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        Darktable {
            cli: Cli::native(script),
            config_dir: dir.join("config"),
            high_quality: false,
            resources: String::new(),
        }
    }

    #[test]
    #[cfg(unix)]
    fn a_darktable_too_old_for_the_development_is_explained() {
        // Retour du 16/11/2026 : sidecar développé en 5.6 (AgX), darktable 4.6 du système
        // sous Mint ; l'erreur était vide.
        let dir = tempfile::tempdir().unwrap();
        let dt = fake_darktable_package(dir.path(), &["rawprepare", "exposure"]);
        let image = dir.path().join("A.RAF");
        std::fs::write(&image, "").unwrap();
        let sidecar = dir.path().join("A.RAF.xmp");
        std::fs::write(
            &sidecar,
            r#"<rdf:li darktable:operation="rawprepare"/><rdf:li darktable:operation="agx"/>"#,
        )
        .unwrap();
        let out = dir.path().join("out.jpg");
        let cancel = AtomicBool::new(false);
        let error = render_darktable(&dt, &image, &sidecar, &out, 512, &cancel)
            .unwrap_err()
            .to_string();
        assert!(error.contains("agx"), "{error}");
        assert!(error.contains("4.6.1"), "{error}");
        assert!(
            !error.contains("exposure") && !error.contains("rawprepare"),
            "{error}"
        );
        // Les modules connus : rien à expliquer (l'échec a une autre cause).
        assert_eq!(darktable_hint(&dt.cli, &out), None, "sidecar absent");
        std::fs::write(&sidecar, r#"<rdf:li darktable:operation="exposure"/>"#).unwrap();
        assert_eq!(darktable_hint(&dt.cli, &sidecar), None);
        // Le fichier de la sortie standard ne reste pas.
        let left: Vec<_> = std::fs::read_dir(&dt.config_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    #[cfg(unix)]
    fn a_failed_render_is_made_once_a_working_darktable_is_there() {
        // Retour du 16/11/2026 : darktable 4.6 refusait les rendus ; l'AppImage 5.x
        // installée et choisie, tri les a refaits sans rien vider. Un échec ne laisse rien
        // dans le cache, et les logiciels remplacés servent au calcul suivant.
        use crate::scheduler::{CachedPreviews, Failure, Producer};
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let photos = dir.path().join("photos");
        std::fs::create_dir_all(&photos).unwrap();
        let image = photos.join("A.RAF");
        std::fs::write(&image, "raw").unwrap();
        std::fs::write(
            photos.join("A.RAF.xmp"),
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:darktable="http://darktable.sf.net/" darktable:xmp_version="5" darktable:history_end="1"><darktable:history><rdf:Seq><rdf:li darktable:operation="agx"/></rdf:Seq></darktable:history></rdf:Description></rdf:RDF></x:xmpmeta>"#,
        )
        .unwrap();
        let file = crate::media::MediaFile {
            path: image.clone(),
            kind: crate::media::MediaKind::Raw,
        };
        let work = dir.path().join("work");
        // Trop ancien : sans le module agx, échoue sans un mot.
        let old = fake_darktable_package(&dir.path().join("old"), &["rawprepare"]);
        let developers = SharedDevelopers::from(
            Developers {
                work_dir: work.clone(),
                ..Developers::none()
            }
            .with(Arc::new(old)),
        );
        let producer = CachedPreviews {
            cache: crate::cache::Cache::open(dir.path().join("cache")).unwrap(),
            settings: crate::preview::Settings::default(),
            developers: developers.clone(),
        };
        let level = crate::cache::Level::Developed(Engine::Darktable);
        let cancel = AtomicBool::new(false);
        match producer.produce(&file, level, &cancel) {
            Err(Failure::Error(e)) => assert!(e.contains("agx"), "{e}"),
            other => panic!("{other:?}"),
        }
        assert!(!producer.is_done(&file, level), "rien en cache");
        // Un darktable à jour (l'AppImage) : le même rendu, refait tel quel.
        let jpeg = dir.path().join("rendu.jpg");
        std::fs::write(&jpeg, b"\xff\xd8 rendu").unwrap();
        let script = dir.path().join("darktable-cli");
        std::fs::write(
            &script,
            format!("#!/bin/sh\ncp '{}' \"$3\"\n", jpeg.display()),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        developers.replace(
            Developers {
                work_dir: work,
                ..Developers::none()
            }
            .with(Arc::new(Darktable {
                cli: Cli::native(script),
                config_dir: dir.path().join("config"),
                high_quality: false,
                resources: String::new(),
            })),
        );
        producer.produce(&file, level, &cancel).unwrap();
        assert!(producer.is_done(&file, level), "en cache");
    }

    /// Un faux RapidRAW (script) : il copie `jpeg` vers `--output`, ou écrit `message` et
    /// échoue.
    #[cfg(unix)]
    fn fake_rapidraw(dir: &Path, jpeg: Option<&Path>, message: &str) -> RapidRaw {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("rapidraw");
        let body = match jpeg {
            Some(jpeg) => format!(
                "#!/bin/sh\n[ \"$1\" = export ] || exit 2\ncp '{}' \"$4\"\n",
                jpeg.display()
            ),
            None => format!("#!/bin/sh\necho '{message}' >&2\nexit 1\n"),
        };
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        RapidRaw {
            cli: Cli::native(script),
            work_dir: dir.join("work"),
        }
    }

    /// Un faux `rawtherapee-cli` / `ART-cli` (script) : il copie `jpeg` dans le dossier
    /// `-o` sous le nom que le vrai donnerait (`<nom sans extension>.jpg`).
    #[cfg(unix)]
    fn fake_profile_tool(dir: &Path, engine: Engine, jpeg: &Path) -> ProfileTool {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join(profile_cli_names(engine).0);
        // `-c` reçoit un fichier qui existe (la photo, jamais le chemin virtuel d'un
        // développement : 31/10/2026).
        let body = format!(
            "#!/bin/sh\n[ \"$1\" = -o ] || exit 2\n[ \"$3\" = -p ] || exit 3\n[ -f \"$4\" ] || exit 4\n[ \"$7\" = -c ] || exit 7\n[ -f \"$8\" ] || exit 8\ncp '{}' \"$2/photo.jpg\"\n",
            jpeg.display()
        );
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        ProfileTool {
            engine,
            cli: Cli::native(script),
            work_dir: dir.join("work"),
        }
    }

    #[test]
    #[cfg(unix)]
    fn rawtherapee_and_art_export_into_a_folder_then_tri_shrinks() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big.jpg");
        let bitmap = crate::bitmap::Bitmap {
            width: 400,
            height: 300,
            data: vec![128; 400 * 300 * 3],
        };
        let bytes = crate::jpeg::encode(&bitmap, 90, crate::jpeg::Chroma::Half).unwrap();
        std::fs::write(&big, bytes).unwrap();
        let image = dir.path().join("photo.RAF");
        written(&image, b"raw").unwrap();
        let cancel = AtomicBool::new(false);
        for engine in [Engine::RawTherapee, Engine::Art] {
            let profile = crate::pp3::path(&image, engine.profile_extension().unwrap());
            std::fs::write(&profile, "[Exposure]\nCompensation=1\n").unwrap();
            let out = dir.path().join(format!("{}.jpg", engine.id()));
            let tool = fake_profile_tool(dir.path(), engine, &big);
            tool.render(&image, &profile, &out, 100, &cancel).unwrap();
            assert_eq!(image::image_dimensions(&out).unwrap(), (100, 75));
            // L'entrée du développement (chemin virtuel) : rendue depuis la photo.
            let development = crate::developments::Development {
                engine,
                copy: crate::developments::Copy::Main,
                photo: image.clone(),
                sidecar: profile.clone(),
            };
            crate::developments::set_for(&image, std::slice::from_ref(&development));
            let virtual_out = dir.path().join(format!("{}-dev.jpg", engine.id()));
            tool.render(&development.path(), &profile, &virtual_out, 100, &cancel)
                .unwrap_or_else(|e| panic!("rendu du développement : {e}"));
            assert!(virtual_out.exists());
            crate::developments::set_for(&image, &[]);
            assert!(
                tool.open_folder(dir.path()).is_none(),
                "pas d'interface à côté du script"
            );
            // Le profil : un développement ; réduit aux notes, non.
            assert_eq!(engine.sidecar(&image), Some(profile.clone()));
            std::fs::write(&profile, "[General]\nRank=3\n").unwrap();
            crate::cache::forget_stamps([profile.as_path()]);
            assert_eq!(engine.sidecar(&image), None, "notes seules : rien à rendre");
        }
    }

    #[test]
    fn the_error_line_is_the_error_not_the_last_warning() {
        // Retour du 22/11/2026 : sortie de l'AppImage de darktable, base verrouillée.
        let output =
            "     0,0415 [init] database is locked, probably another process is already using it
     0,0416 ERROR: can't acquire database lock, aborting.
Gtk-Message: 12:13:52.185: Failed to load module \"xapp-gtk3-module\"
Failed to load module: /usr/lib/x86_64-linux-gnu/gio/modules/libgvfsdbus.so
";
        assert_eq!(
            error_line(output),
            Some("0,0416 ERROR: can't acquire database lock, aborting.")
        );
        assert_eq!(error_line("rien\n  dernier  \n\n"), Some("dernier"));
        assert_eq!(error_line("  \n"), None);
    }

    #[test]
    #[cfg(unix)]
    fn darktable_renders_take_turns() {
        // Retour du 22/11/2026 : deux darktable-cli ensemble (rendu de la grille,
        // développement du dossier) se disputaient la base de la configuration de tri ;
        // le second échouait. Le faux darktable échoue s'il n'est pas seul.
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let jpeg = dir.path().join("rendu.jpg");
        std::fs::write(&jpeg, b"\xff\xd8 rendu").unwrap();
        let lock = dir.path().join("lock");
        let script = dir.path().join("darktable-cli");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n[ -e '{lock}' ] && {{ echo 'ERROR: database is locked'; exit 1; }}\ntouch '{lock}'\nsleep 0.3\ncp '{jpeg}' \"$3\"\nrm '{lock}'\n",
                lock = lock.display(),
                jpeg = jpeg.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let dt = Darktable {
            cli: Cli::native(script),
            config_dir: dir.path().join("config"),
            high_quality: false,
            resources: String::new(),
        };
        let image = dir.path().join("DSCF0001.RAF");
        let sidecar = dir.path().join("DSCF0001.RAF.xmp");
        std::fs::write(&image, b"raw").unwrap();
        std::fs::write(&sidecar, b"xmp").unwrap();
        let results: Vec<Result<(), DevelopError>> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..2)
                .map(|i| {
                    let (dt, image, sidecar) = (&dt, &image, &sidecar);
                    let out = dir.path().join(format!("out{i}.jpg"));
                    s.spawn(move || {
                        render_darktable(dt, image, sidecar, &out, 100, &AtomicBool::new(false))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for r in results {
            r.unwrap();
        }
    }

    #[test]
    fn art_appimage_is_not_darktable() {
        assert!(appimage_name_matches("ART_1.26.10_release.AppImage", "art"));
        assert!(appimage_name_matches("ART.AppImage", "art"));
        assert!(appimage_name_matches("art-1.26.appimage", "art"));
        assert!(!appimage_name_matches("darktable.appimage", "art"));
        assert!(!appimage_name_matches("artisan.AppImage", "art"));
        assert!(appimage_name_matches("darktable-5.0.AppImage", "darktable"));
        assert!(appimage_name_matches(
            "RawTherapee_5.13_release.AppImage",
            "rawtherapee"
        ));
    }

    #[test]
    #[cfg(unix)]
    fn a_rawtherapee_appimage_is_extracted_once_then_its_cli_renders() {
        // 31/10/2026 : les AppImage récentes n'ont plus `--cli` ; `--appimage-extract` une
        // fois (dossier clé : nom, taille, date), puis `squashfs-root/usr/bin/rawtherapee-cli`.
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big.jpg");
        let bitmap = crate::bitmap::Bitmap {
            width: 400,
            height: 300,
            data: vec![128; 400 * 300 * 3],
        };
        let bytes = crate::jpeg::encode(&bitmap, 90, crate::jpeg::Chroma::Half).unwrap();
        std::fs::write(&big, bytes).unwrap();
        let executable = std::fs::Permissions::from_mode(0o755);
        // Une fausse AppImage : `--appimage-extract` dépose un faux `rawtherapee-cli` dans
        // `squashfs-root/usr/bin` du dossier courant et compte ses passages.
        let appimage = dir.path().join("RawTherapee_5.13_release.AppImage");
        let counter = dir.path().join("extractions");
        let cli_body = format!(
            "#!/bin/sh\n[ \"$1\" = -o ] || exit 2\n[ \"$3\" = -p ] || exit 3\ncp '{}' \"$2/photo.jpg\"\n",
            big.display()
        );
        std::fs::write(
            &appimage,
            format!(
                "#!/bin/sh\n[ \"$1\" = --appimage-extract ] || exit 9\nmkdir -p squashfs-root/usr/bin squashfs-root/usr/lib\nprintf '%b' '{}' > squashfs-root/usr/bin/rawtherapee-cli\nchmod 755 squashfs-root/usr/bin/rawtherapee-cli\necho x >> '{}'\n",
                cli_body.replace('\n', "\\n").replace('\'', "'\\''"),
                counter.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&appimage, executable).unwrap();
        let work = dir.path().join("work");
        let (bin, lib) =
            appimage_cli(&appimage, "rawtherapee-cli", &work.join("appimage")).unwrap();
        assert!(bin.ends_with("squashfs-root/usr/bin/rawtherapee-cli"));
        assert!(lib.ends_with("squashfs-root/usr/lib"));
        // Déjà extraite : pas de nouveau passage.
        appimage_cli(&appimage, "rawtherapee-cli", &work.join("appimage")).unwrap();
        assert_eq!(
            std::fs::read_to_string(&counter).unwrap().lines().count(),
            1
        );
        // Le rendu passe par le binaire extrait.
        let tool = ProfileTool {
            engine: Engine::RawTherapee,
            cli: Cli {
                program: appimage.clone(),
                args: vec!["rawtherapee-cli".into()],
            },
            work_dir: work.clone(),
        };
        let image = dir.path().join("photo.RAF");
        let profile = crate::pp3::path(&image, "pp3");
        std::fs::write(&profile, "[Exposure]\nCompensation=1\n").unwrap();
        let out = dir.path().join("out.jpg");
        tool.render(&image, &profile, &out, 100, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(image::image_dimensions(&out).unwrap(), (100, 75));
        assert_eq!(
            std::fs::read_to_string(&counter).unwrap().lines().count(),
            1
        );
        // Une commande absente de l'AppImage : erreur claire.
        let err = appimage_cli(&appimage, "ART-cli", &work.join("appimage")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    #[cfg(unix)]
    fn rapidraw_exports_then_tri_shrinks() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big.jpg");
        let bitmap = crate::bitmap::Bitmap {
            width: 400,
            height: 300,
            data: vec![128; 400 * 300 * 3],
        };
        let bytes = crate::jpeg::encode(&bitmap, 90, crate::jpeg::Chroma::Half).unwrap();
        std::fs::write(&big, bytes).unwrap();
        let out = dir.path().join("out.jpg");
        let cancel = AtomicBool::new(false);
        let image = dir.path().join("a.RAF");
        let rr = fake_rapidraw(dir.path(), Some(&big), "");
        rr.render(&image, &image, &out, 100, &cancel).unwrap();
        assert_eq!(image::image_dimensions(&out).unwrap(), (100, 75));
        // Image toute noire (interface de RapidRAW ouverte) : refusée, rien d'écrit.
        let black = dir.path().join("black.jpg");
        let bitmap = crate::bitmap::Bitmap {
            width: 40,
            height: 30,
            data: vec![0; 40 * 30 * 3],
        };
        let bytes = crate::jpeg::encode(&bitmap, 90, crate::jpeg::Chroma::Half).unwrap();
        std::fs::write(&black, bytes).unwrap();
        let dark = dir.path().join("dark.jpg");
        let rr = fake_rapidraw(dir.path(), Some(&black), "");
        let err = rr.render(&image, &image, &dark, 100, &cancel).unwrap_err();
        assert!(err.to_string().contains("RapidRAW"), "{err}");
        assert!(!dark.exists());
        // Interface de RapidRAW ouverte : la raison, en clair.
        let rr = fake_rapidraw(
            dir.path(),
            None,
            "Error: Headless export cannot be attached to an already running GUI instance.",
        );
        let err = rr.render(&image, &image, &out, 100, &cancel).unwrap_err();
        assert!(err.to_string().contains("RapidRAW"), "{err}");
        let rr = fake_rapidraw(dir.path(), None, "boum");
        let err = rr.render(&image, &image, &out, 100, &cancel).unwrap_err();
        assert!(err.to_string().contains("boum"), "{err}");
    }

    #[test]
    fn darktable_is_found_or_cleanly_absent() {
        assert_eq!(find_darktable(""), None, "désactivé");
        assert_eq!(find_darktable("/nulle/part/darktable-cli"), None);
        // « auto » : trouvé seulement s'il est installé ; jamais d'erreur.
        if let Some(cli) = find_darktable("auto") {
            assert!(cli.args.is_empty() == cli.program.is_file(), "{cli:?}");
        }
        // Flatpak : arguments devant ceux de tri.
        let flatpak = Cli {
            program: "flatpak".into(),
            args: vec![
                "run".into(),
                "--command=darktable-cli".into(),
                FLATPAK_APP.into(),
            ],
        };
        // AppImage : le binaire voulu en premier argument.
        let dir = tempfile::tempdir().unwrap();
        let apps = dir.path().join("AppImages");
        std::fs::create_dir(&apps).unwrap();
        assert_eq!(appimage(Some(dir.path()), "darktable"), None);
        std::fs::write(apps.join("autre.AppImage"), b"").unwrap();
        std::fs::write(apps.join("darktable.appimage"), b"").unwrap();
        let found = appimage(Some(dir.path()), "darktable").unwrap();
        assert_eq!(found, apps.join("darktable.appimage"));
        assert_eq!(cli_for(found).args, ["darktable-cli"]);
        assert!(
            cli_for(PathBuf::from("/usr/bin/darktable-cli"))
                .args
                .is_empty()
        );
        let cmd = flatpak.command();
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args, ["run", "--command=darktable-cli", FLATPAK_APP]);
    }

    #[test]
    fn the_software_found_says_where() {
        let dir = tempfile::tempdir().unwrap();
        let cli = dir.path().join("darktable-cli");
        std::fs::write(&cli, b"").unwrap();
        let mut settings = DevelopSettings {
            darktable: cli.to_string_lossy().into_owned(),
            rapidraw: String::new(),
            rawtherapee: String::new(),
            art: String::new(),
            greycard: String::new(),
            ..DevelopSettings::default()
        };
        let work = dir.path().join("work");
        let found = Developers::find(&settings, &work, false);
        assert_eq!(found.engines(), [Engine::Darktable]);
        let expected = Found {
            engine: Engine::Darktable,
            location: cli.display().to_string(),
            path: Some(cli.clone()),
        };
        assert_eq!(found.found(), [expected]);
        // Désactivé : pas cherché.
        settings.darktable = String::new();
        let none = Developers::find(&settings, &work, false);
        assert!(none.is_empty() && none.found().is_empty());
        // Un Flatpak : la commande telle qu'on la taperait, pas de fichier.
        let flatpak = Cli {
            program: "flatpak".into(),
            args: vec!["run".into(), FLATPAK_APP.into()],
        };
        assert_eq!(flatpak.to_string(), format!("flatpak run {FLATPAK_APP}"));
        assert_eq!(Found::of(Engine::Darktable, &flatpak).path, None);
    }

    #[test]
    fn one_development_render_at_a_time() {
        // Retour du 05/12/2026 : deux exports Greycard ensemble figeaient une petite
        // machine. Un tour à la fois, tous logiciels ; une attente annulée rend la main.
        let first = develop_turn(&AtomicBool::new(false)).unwrap();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let (c, (tx, rx)) = (cancel.clone(), std::sync::mpsc::channel());
        let waiting = std::thread::spawn(move || {
            let got = develop_turn(&c).is_some();
            tx.send(got).unwrap();
        });
        std::thread::sleep(Duration::from_millis(60));
        assert!(rx.try_recv().is_err(), "le second attend son tour");
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(false), "annulé");
        waiting.join().unwrap();
        drop(first);
        assert!(
            develop_turn(&AtomicBool::new(false)).is_some(),
            "libre ensuite"
        );
    }

    /// greycard trouvé sur la machine de l'utilisateur, et sous ses emplacements habituels.
    #[test]
    fn greycard_is_looked_for_where_it_installs() {
        let home = Path::new("/home/me");
        assert!(
            greycard_defaults("macos", Some(home), None).contains(&PathBuf::from(
                "/Applications/greycard.app/Contents/MacOS/greycard"
            ))
        );
        assert!(
            greycard_defaults("linux", Some(home), None)
                .contains(&home.join(".local/bin/greycard"))
        );
        let local = Path::new(r"C:\Users\me\AppData\Local");
        assert_eq!(
            greycard_defaults("windows", None, Some(local)),
            [local.join(r"Programs\greycard\greycard.exe")]
        );
        assert_eq!(find_greycard(""), None, "désactivé");
        // Son AppImage : la ligne de commande par `--cli`.
        let dir = tempfile::tempdir().unwrap();
        let appimage = dir.path().join("greycard-0.13.1-linux-x86_64.AppImage");
        std::fs::write(&appimage, b"x").unwrap();
        let cli = find_greycard(&appimage.to_string_lossy()).unwrap();
        assert_eq!(cli.args, ["--cli"]);
    }

    #[test]
    fn greycard_renders_on_a_working_copy_with_its_own_settings() {
        // La commande, sans rien lancer : la copie de travail, la taille, l'écrasement, les
        // réglages isolés ; jamais le dossier de l'utilisateur.
        let gc = Greycard {
            cli: Cli::native(PathBuf::from(
                "/Applications/greycard.app/Contents/MacOS/greycard",
            )),
            work_dir: PathBuf::from("/c/greycard"),
        };
        let cmd = gc.export_command(
            Path::new("/c/greycard/stage/IMG.RAF"),
            Path::new("/c/greycard/stage/render.jpg"),
            Some(800),
            Path::new("/c/greycard/settings"),
        );
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "export",
                "/c/greycard/stage/IMG.RAF",
                "/c/greycard/stage/render.jpg",
                "--long-edge",
                "800",
                "--on-exists",
                "overwrite"
            ]
        );
        let envs: Vec<(String, String)> = cmd
            .get_envs()
            .filter_map(|(k, v)| {
                Some((
                    k.to_string_lossy().into_owned(),
                    v?.to_string_lossy().into_owned(),
                ))
            })
            .collect();
        assert!(
            envs.contains(&(
                "XDG_CONFIG_HOME".into(),
                Path::new("/c/greycard/settings")
                    .join("config")
                    .display()
                    .to_string()
            ))
        );
        assert!(envs.iter().any(|(k, _)| k == "XDG_STATE_HOME"));
        assert!(
            !envs.iter().any(|(k, _)| k == "XDG_DATA_HOME"),
            "ses profils et looks restent les siens"
        );
        // La copie de travail : la photo liée, le sidecar copié à côté.
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("IMG.RAF");
        std::fs::write(&photo, b"raw").unwrap();
        let hidden = dir.path().join(".greycard");
        std::fs::create_dir(&hidden).unwrap();
        let sidecar = hidden.join("IMG.RAF.gcd");
        std::fs::write(&sidecar, b"{}").unwrap();
        let staged = Greycard::stage(&dir.path().join("stage"), &photo, &sidecar).unwrap();
        assert_eq!(std::fs::read(&staged).unwrap(), b"raw");
        assert_eq!(
            std::fs::read(staged.with_file_name("IMG.RAF.gcd")).unwrap(),
            b"{}"
        );
    }

    /// Rendu réel par greycard : seulement s'il est installé et `TRI_TEST_RAW` désigne un
    /// RAW, hors du dépôt ; sur une copie, avec un `.gcd` écrit ici (+1 IL puis -1 IL : la
    /// retouche est bien appliquée), le sidecar intact.
    #[test]
    #[ignore]
    fn greycard_renders_a_raw_with_its_edit() {
        let cli = find_greycard("auto").expect("greycard installé");
        let original = PathBuf::from(std::env::var("TRI_TEST_RAW").expect("RAW de test"));
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let [sidecar, _] = crate::gcd::paths(&raw);
        let gc = Greycard {
            cli,
            work_dir: dir.path().join("work"),
        };
        let mut means = Vec::new();
        for ev in [1.0, -1.0] {
            let gcd = format!(
                r#"{{"floors": {{"read": 10, "write": 10}}, "current": {{"light": {{"exposure": {ev}}}, "process": 1, "version": 10}}, "saved": 1}}"#
            );
            std::fs::write(&sidecar, &gcd).unwrap();
            assert_eq!(greycard_sidecar(&raw), Some(sidecar.clone()));
            let out = dir.path().join(format!("out{ev}.jpg"));
            Developer::render(&gc, &raw, &sidecar, &out, 800, &AtomicBool::new(false)).unwrap();
            assert_eq!(
                std::fs::read_to_string(&sidecar).unwrap(),
                gcd,
                "sidecar intact"
            );
            let img = image::open(&out).unwrap().to_luma8();
            assert_eq!(img.width().max(img.height()), 800);
            means.push(img.pixels().map(|p| p.0[0] as f64).sum::<f64>() / img.len() as f64);
        }
        assert!(
            means[0] > means[1] + 20.0,
            "+1 IL plus clair que -1 IL : {means:?}"
        );
        // Pour un export : TIFF 16 bits à pleine taille.
        let (w, h, deep) = gc
            .render_tiff(&raw, &sidecar, &AtomicBool::new(false), |tif| {
                let img = image::open(tif).unwrap();
                Ok((
                    img.width(),
                    img.height(),
                    img.color().bytes_per_pixel() >= 6,
                ))
            })
            .unwrap();
        assert!(w.max(h) > 2000 && deep, "{w}×{h} 16 bits : {deep}");
        // Rien de laissé dans le dossier de travail.
        let left: Vec<_> = std::fs::read_dir(dir.path().join("work"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, [std::ffi::OsString::from("settings")], "{left:?}");
    }

    /// Rendu réel d'une version (05/12/2026) : l'original à -1 IL, la version à +1 IL ;
    /// la version rendue est la plus claire.
    #[test]
    #[ignore]
    fn greycard_renders_a_version_with_its_own_edit() {
        let cli = find_greycard("auto").expect("greycard installé");
        let original = PathBuf::from(std::env::var("TRI_TEST_RAW").expect("RAW de test"));
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let [sidecar, _] = crate::gcd::paths(&raw);
        let gcd = r#"{"floors": {"read": 10, "write": 10}, "current": {"light": {"exposure": -1.0}, "process": 1, "version": 10}, "versions": [{"id": "0123456789abcdef", "name": "Bright", "made": 1796400000, "line": {"current": {"light": {"exposure": 1.0}, "process": 1, "version": 10}}}], "saved": 1}"#;
        std::fs::write(&sidecar, gcd).unwrap();
        let name = raw.file_name().unwrap().to_string_lossy().to_lowercase();
        let found = crate::developments::find(
            &raw,
            &[format!("{name}.gcd")],
            &|_| false,
            &|_| false,
            &|_| false,
            &|_| false,
            &|g| crate::gcd::file_lines(g),
        );
        assert_eq!(found.len(), 2);
        crate::developments::set_for(&raw, &found);
        let gc = Greycard {
            cli,
            work_dir: dir.path().join("work"),
        };
        let mean = |d: &crate::developments::Development, n: &str| {
            let out = dir.path().join(n);
            Developer::render(&gc, &d.path(), &sidecar, &out, 600, &AtomicBool::new(false))
                .unwrap();
            let img = image::open(&out).unwrap().to_luma8();
            img.pixels().map(|p| p.0[0] as f64).sum::<f64>() / img.len() as f64
        };
        let (main, version) = (mean(&found[0], "main.jpg"), mean(&found[1], "version.jpg"));
        assert!(version > main + 20.0, "version {version} / original {main}");
        assert_eq!(
            std::fs::read_to_string(&sidecar).unwrap(),
            gcd,
            "sidecar intact"
        );
        crate::developments::set_for(&raw, &[]);
    }

    /// Rendu réel : seulement si darktable est installé et `TRI_TEST_DARKTABLE_RAW` désigne
    /// un RAW développé (avec son sidecar), hors du dépôt.
    #[test]
    #[ignore]
    fn darktable_renders_a_developed_raw() {
        let cli = find_darktable("auto").expect("darktable-cli installé");
        let original = PathBuf::from(std::env::var("TRI_TEST_DARKTABLE_RAW").expect("RAW de test"));
        // Sur une copie : jamais les fichiers de l'utilisateur.
        let dir = tempfile::tempdir().unwrap();
        let raw = dir.path().join(original.file_name().unwrap());
        std::fs::copy(&original, &raw).unwrap();
        let mut name = original.file_name().unwrap().to_os_string();
        name.push(".xmp");
        std::fs::copy(original.with_file_name(&name), raw.with_file_name(&name)).unwrap();
        let sidecar = darktable_sidecar(&raw).expect("développé dans darktable");
        let before = std::fs::read(&sidecar).unwrap();
        let out = dir.path().join("out.jpg");
        let dt = Darktable {
            cli,
            config_dir: dir.path().join("cfg"),
            high_quality: false,
            resources: String::new(),
        };
        Developer::render(&dt, &raw, &sidecar, &out, 800, &AtomicBool::new(false)).unwrap();
        assert_eq!(std::fs::read(&sidecar).unwrap(), before, "sidecar intact");
        let (w, h) = image::image_dimensions(&out).unwrap();
        assert_eq!(w.max(h), 800);
    }

    #[test]
    fn the_developed_filter_keeps_what_the_checked_software_developed() {
        use crate::filter::{Filter, ungrouped};
        use crate::media::{MediaFile, MediaKind};
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str, kind| {
            let path = dir.path().join(name);
            std::fs::write(&path, b"x").unwrap();
            MediaFile { path, kind }
        };
        // a : darktable ; b : RapidRAW puis darktable ; c : un sidecar de notes seulement ;
        // d : JPEG ; e : JPEG développé dans darktable (14/11/2026).
        let a = file("a.RAF", MediaKind::Raw);
        let b = file("b.RAF", MediaKind::Raw);
        let c = file("c.RAF", MediaKind::Raw);
        let d = file("d.JPG", MediaKind::Flat);
        let e = file("e.JPG", MediaKind::Flat);
        std::fs::write(dir.path().join("e.JPG.xmp"), sidecar(2, &[])).unwrap();
        std::fs::write(dir.path().join("a.RAF.xmp"), sidecar(2, &[])).unwrap();
        std::fs::write(
            dir.path().join("b.RAF.rrdata"),
            br#"{"adjustments": {"exposure": 1}}"#,
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(dir.path().join("b.RAF.xmp"), sidecar(2, &[])).unwrap();
        std::fs::write(dir.path().join("c.RAF.xmp"), sidecar(0, &[])).unwrap();
        let all = ungrouped(vec![a.clone(), b.clone(), c.clone(), d, e.clone()]);
        let both = [Engine::Darktable, Engine::RapidRaw];
        let rule = |engines: &[Engine]| DevelopedRule {
            engines: engines.to_vec(),
        };
        let kept = |rule: &DevelopedRule, available: &[Engine]| -> Vec<MediaFile> {
            DevelopedFilter { rule, available }
                .apply(all.clone())
                .concat()
        };
        let dt_rr = rule(&both);
        assert_eq!(kept(&dt_rr, &both), [a.clone(), b.clone(), e.clone()]);
        assert_eq!(
            kept(&rule(&[Engine::Darktable]), &both),
            [a.clone(), b.clone(), e.clone()],
            "le JPEG développé aussi"
        );
        assert_eq!(
            kept(&rule(&[Engine::RapidRaw]), &both),
            std::slice::from_ref(&b)
        );
        // Aucun coché : les RAW sans développement (rendu LibRaw).
        assert_eq!(kept(&rule(&[]), &both), [c]);
        // Logiciel pas installé : ses développements ne comptent pas, comme à l'affichage.
        assert!(kept(&rule(&[Engine::RapidRaw]), &[Engine::Darktable]).is_empty());
        // Montré : le plus récent des cochés.
        assert_eq!(dt_rr.engine_for(&b.path, &both), Some(Engine::Darktable));
        assert_eq!(
            rule(&[Engine::RapidRaw]).engine_for(&b.path, &both),
            Some(Engine::RapidRaw)
        );
        assert_eq!(rule(&[]).engine_for(&a.path, &both), None);
    }
}
