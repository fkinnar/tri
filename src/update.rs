//! Recherche d'une nouvelle version (21/10/2026), **sur demande seulement** : aucune
//! requête au démarrage, aucune notification. Un build personnel (compilé depuis les
//! sources) le dit, et compte plutôt les commits de `main` à récupérer (22/10/2026). La liste des versions publiées est lue sur
//! l'API publique des Releases GitHub (sans compte), par `curl` (présent sur macOS, Linux
//! et Windows 10+) : pas de pile TLS à embarquer ni de dépendance de plus. Voir
//! `doc/en/update.md`.

use std::cmp::Ordering;
use std::fmt;

use serde::Deserialize;

use crate::i18n::Language;

/// Section `[update]` du fichier de configuration.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UpdateSettings {
    /// Adresse de la liste des versions (API des Releases GitHub).
    pub url: String,
    /// Comparaison d'un build personnel avec la branche publiée (API GitHub « compare »),
    /// `{commit}` remplacé par le commit compilé.
    pub compare_url: String,
    /// Délai maximal de la requête (secondes).
    pub timeout_s: u64,
    /// Formulaire de signalement d'un problème (issue n° 7) : version et système y sont
    /// ajoutés en paramètres, qui préremplissent les champs du même nom.
    pub issue_url: String,
    /// Boutons « Télécharger » de l'aide : formats de paquet, dans l'ordre où ils sont
    /// proposés (plusieurs pour ce système : une boîte de choix).
    pub formats: Vec<String>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        UpdateSettings {
            url: "https://api.github.com/repos/fkinnar/tri/releases".into(),
            compare_url: "https://api.github.com/repos/fkinnar/tri/compare/{commit}...main".into(),
            timeout_s: 10,
            issue_url: "https://github.com/fkinnar/tri/issues/new?template=bug.yml".into(),
            formats: ["dmg", "msi", "AppImage", "deb", "tar.gz", "zip"]
                .map(String::from)
                .to_vec(),
        }
    }
}

/// Une version publiée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// Numéro (« 1.0.0-beta.1 », sans le « v » du tag).
    pub version: String,
    /// Page de la version (téléchargements).
    pub url: String,
    /// Notes de la version (Markdown).
    pub notes: String,
    /// Fichiers publiés (paquets de chaque système).
    pub assets: Vec<Asset>,
}

/// Un fichier d'une version publiée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    /// Nom (« tri-1.0.0-alpha.7-macos-arm64.dmg »).
    pub name: String,
    /// Adresse de téléchargement.
    pub url: String,
}

/// Tag de la Release des builds de nuit (remplacée chaque nuit par la CI).
pub const NIGHTLY_TAG: &str = "nightly";

/// Ce qu'on télécharge (boutons de l'aide, retour du 28/10/2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// Le build de nuit : le dernier état de `main`, testé par la CI mais pas publié.
    Nightly,
    /// La dernière version publiée (alpha, bêta ou finale).
    Release,
}

/// Ce qu'on peut télécharger d'une version pour ce système : ses paquets, dans l'ordre
/// des formats préférés, et sa page (quand aucun paquet ne convient).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    /// Version (« 1.0.0-alpha.7 », « nightly »).
    pub version: String,
    /// Page de la version.
    pub page: String,
    /// Paquets de ce système, avec leur format (« AppImage », « tar.gz »…).
    pub files: Vec<(String, Asset)>,
}

/// Stade de la version `version` : « alpha », « beta », ou « final » (sans préversion),
/// pour nommer le bouton « dernière alpha ».
pub fn stage(version: &str) -> &'static str {
    let pre = version.split_once('-').map_or("", |(_, pre)| pre);
    if pre.starts_with("alpha") {
        "alpha"
    } else if pre.starts_with("beta") {
        "beta"
    } else {
        "final"
    }
}

/// Plateforme de ce binaire telle qu'elle apparaît dans le nom des paquets de la CI
/// (`macos-arm64`, `windows-x64`, `linux-x86_64`).
pub fn platform() -> String {
    platform_of(std::env::consts::OS, std::env::consts::ARCH)
}

fn platform_of(os: &str, arch: &str) -> String {
    let arch = match (os, arch) {
        ("macos", "aarch64") => "arm64",
        ("windows", "x86_64") => "x64",
        (_, arch) => arch,
    };
    format!("{os}-{arch}")
}

/// Les paquets de `track` parmi `releases` pour `platform`, aux formats de `formats`
/// (dans cet ordre : le premier est proposé d'abord). `None` : rien de publié.
pub fn pick_download(
    releases: &[Release],
    track: Track,
    platform: &str,
    formats: &[String],
) -> Option<Download> {
    let release = match track {
        Track::Nightly => releases.iter().find(|r| r.version == NIGHTLY_TAG)?,
        Track::Release => releases
            .iter()
            .filter_map(|r| Version::parse(&r.version).map(|v| (v, r)))
            .max_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, r)| r)?,
    };
    let files = formats
        .iter()
        .filter_map(|format| {
            release
                .assets
                .iter()
                .find(|a| {
                    a.name.contains(&format!("-{platform}"))
                        && a.name
                            .to_lowercase()
                            .ends_with(&format!(".{}", format.to_lowercase()))
                })
                .map(|a| (format.clone(), a.clone()))
        })
        .collect();
    Some(Download {
        version: release.version.clone(),
        page: release.url.clone(),
        files,
    })
}

/// Cherche le fichier de `track` pour ce système (liste des versions par `curl`).
pub fn download(track: Track, settings: &UpdateSettings) -> Result<Download, UpdateError> {
    let releases = fetch(settings)?;
    pick_download(&releases, track, &platform(), &settings.formats).ok_or(UpdateError::Nothing)
}

/// Marque, dans les notes d'une Release, le début de la partie française (22/10/2026) :
/// la CI écrit l'anglais (`CHANGELOG.md`), puis cette marque (invisible sur GitHub) et le
/// français (`CHANGELOG.fr.md`) replié dans un `<details>`.
pub const FRENCH_NOTES: &str = "<!-- tri:fr -->";

impl Release {
    /// Notes dans la langue voulue : la partie française après [`FRENCH_NOTES`], sinon
    /// l'anglaise avant. Notes sans marque (versions plus anciennes) : telles quelles.
    pub fn notes_in(&self, language: Language) -> &str {
        let Some((english, french)) = self.notes.split_once(FRENCH_NOTES) else {
            return self.notes.trim();
        };
        match language {
            Language::En => english.trim(),
            Language::Fr => {
                let french = french.trim();
                let french = french
                    .strip_prefix("<details>")
                    .map(|rest| rest.split_once("</summary>").map_or(rest, |(_, r)| r))
                    .unwrap_or(french);
                french.trim().trim_end_matches("</details>").trim()
            }
        }
    }
}

/// Nom du système, tel que le propose le formulaire de signalement (`macOS`, `Linux`,
/// `Windows`), sinon celui de Rust.
pub fn system_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macOS",
        "linux" => "Linux",
        "windows" => "Windows",
        other => other,
    }
}

/// Version et système en une ligne, à coller dans un signalement :
/// `tri 1.0.0-alpha.4 (abc1234), macOS aarch64`.
pub fn report_line(build: &Build) -> String {
    format!(
        "tri {}, {} {}",
        build.label(),
        system_name(),
        std::env::consts::ARCH
    )
}

/// Adresse du formulaire de signalement, préremplie : version (avec le commit d'un build
/// de nuit ou personnel), système et architecture.
pub fn issue_url(build: &Build, settings: &UpdateSettings) -> String {
    let separator = if settings.issue_url.contains('?') {
        '&'
    } else {
        '?'
    };
    format!(
        "{}{separator}version={}&system={}&system-details={}",
        settings.issue_url,
        encode(&build.label()),
        encode(system_name()),
        encode(std::env::consts::ARCH)
    )
}

/// Longueur maximale, une fois encodées, des lignes du journal jointes au formulaire : les
/// adresses trop longues sont refusées (GitHub, navigateurs ; ~8 000 caractères au total).
pub const MAX_LOGS_PARAM: usize = 6000;

/// Paramètre `&logs=…` du formulaire de signalement (champ « Journal » du modèle) : les
/// lignes du journal choisies, encodées ; trop longues, les plus anciennes sont retirées
/// (la fin, la plus récente, compte le plus). Vide : rien.
pub fn logs_param(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }
    let mut start = 0;
    loop {
        let encoded = encode(&text[start..]);
        if encoded.len() <= MAX_LOGS_PARAM {
            return format!("&logs={encoded}");
        }
        // Une ligne de moins au début (ou un caractère, sur une ligne démesurée).
        let rest = &text[start..];
        start += rest
            .find('\n')
            .map(|i| i + 1)
            .unwrap_or_else(|| rest.chars().next().map_or(rest.len(), char::len_utf8));
    }
}

/// Encodage d'un paramètre d'adresse (RFC 3986 : seuls lettres, chiffres et `-._~`
/// restent tels quels).
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Ce binaire, tel que compilé (`build.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build {
    /// Numéro de version (`Cargo.toml`).
    pub version: String,
    /// Commit compilé, si les sources venaient d'un dépôt git.
    pub commit: Option<String>,
    /// Provenance : version publiée, build de nuit ou build personnel.
    pub channel: Channel,
    /// Branche compilée (build personnel sur une branche).
    pub branch: Option<String>,
    /// Date du commit compilé, « AAAA-MM-JJ ».
    pub date: Option<String>,
}

/// Provenance d'un binaire (`TRI_BUILD_CHANNEL` à la compilation, voir `build.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Version publiée (paquet de la page Releases, compilé par la CI sur un tag).
    Release,
    /// Build de nuit (CI, chaque nuit où `main` a changé ; release « nightly »).
    Nightly,
    /// Compilé depuis les sources.
    Personal,
}

impl Channel {
    /// Depuis la valeur de `TRI_BUILD_CHANNEL` (absente ou inconnue : build personnel).
    pub fn parse(text: Option<&str>) -> Channel {
        match text {
            Some("release") => Channel::Release,
            Some("nightly") => Channel::Nightly,
            _ => Channel::Personal,
        }
    }
}

impl Build {
    /// Le binaire en cours.
    pub fn current() -> Build {
        Build {
            version: env!("CARGO_PKG_VERSION").into(),
            commit: option_env!("TRI_COMMIT").map(str::to_string),
            channel: Channel::parse(option_env!("TRI_CHANNEL")),
            branch: option_env!("TRI_BRANCH").map(str::to_string),
            date: option_env!("TRI_COMMIT_DATE").map(str::to_string),
        }
    }

    /// Texte court et discret, à côté du logo (10/12/2026, pour distinguer deux `tri`
    /// lancés sur la même machine) : « 1.0.0-beta.3 » (version publiée), « nightly ·
    /// 2026-12-10 », « feat/x · 1a2b3c4 » (build personnel : sa branche et son commit).
    pub fn short(&self) -> String {
        let commit = self.short_commit().unwrap_or("?");
        match self.channel {
            Channel::Release => self.version.clone(),
            Channel::Nightly => match &self.date {
                Some(date) => format!("nightly · {date}"),
                None => format!("nightly · {commit}"),
            },
            Channel::Personal => match &self.branch {
                Some(branch) => format!("{branch} · {commit}"),
                None => format!("{} · {commit}", self.version),
            },
        }
    }

    /// Commit abrégé (7 caractères, comme git).
    pub fn short_commit(&self) -> Option<&str> {
        self.commit.as_deref().map(|c| &c[..c.len().min(7)])
    }

    /// « 1.0.0-beta.1 » ; « 1.0.0-beta.1 nightly 1a2b3c4 » pour un build de nuit,
    /// « 1.0.0-beta.1 (1a2b3c4) » pour un build personnel.
    pub fn label(&self) -> String {
        let commit = self.short_commit().unwrap_or("?");
        match self.channel {
            Channel::Release => self.version.clone(),
            Channel::Nightly => format!("{} nightly {commit}", self.version),
            Channel::Personal => format!("{} ({commit})", self.version),
        }
    }
}

/// Réponse de la recherche.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Version distribuée, la dernière publiée.
    Latest,
    /// Version distribuée, une plus récente est publiée.
    Newer(Release),
    /// Build de nuit ou personnel : nombre de commits de `main` absents de ce build
    /// (0 = à jour), `None` si on ne peut pas savoir (commit inconnu, ou absent de
    /// GitHub : commits locaux pas encore poussés).
    Build {
        /// Commits de `main` absents de ce build.
        behind: Option<u64>,
    },
}

/// Ce que dit la recherche pour un build de nuit ou personnel : sa provenance, puis les
/// commits de `main` à récupérer (prochain build de nuit, ou `git pull`), à jour, ou
/// inconnu.
pub fn build_text(build: &Build, behind: Option<u64>) -> [String; 2] {
    let commit = build.short_commit().unwrap_or("?");
    let nightly = build.channel == Channel::Nightly;
    let first = if nightly {
        crate::t!("update-nightly", commit = commit)
    } else {
        crate::t!("update-build", commit = commit)
    };
    let second = match behind {
        Some(0) => crate::t!("update-build-current"),
        Some(n) if nightly => crate::t!("update-nightly-behind", count = n),
        Some(n) => crate::t!("update-build-behind", count = n),
        None => crate::t!("update-build-unknown"),
    };
    [first, second]
}

/// Erreur de la recherche.
#[derive(Debug)]
pub enum UpdateError {
    /// `curl` introuvable.
    NoCurl(std::io::Error),
    /// Requête échouée (réseau, délai, réponse HTTP) : message de `curl`.
    Request(String),
    /// Réponse illisible.
    Format(String),
    /// Rien de publié pour ce qu'on veut télécharger.
    Nothing,
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCurl(e) => write!(f, "{}", crate::t!("update-no-curl", error = e.to_string())),
            Self::Request(m) => write!(f, "{}", crate::t!("update-request-failed", error = m)),
            Self::Format(m) => write!(f, "{}", crate::t!("update-bad-answer", error = m)),
            Self::Nothing => write!(f, "{}", crate::t!("update-nothing-published")),
        }
    }
}

impl std::error::Error for UpdateError {}

/// Numéro de version au sens de SemVer : `majeur.mineur.correctif[-préversion]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    core: [u64; 3],
    pre: Vec<String>,
}

impl Version {
    /// Lit « 1.0.0-alpha.3 » (un « v » en tête est accepté) ; `None` si illisible.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim().trim_start_matches('v');
        let text = text.split('+').next()?; // métadonnées de build : ignorées
        let (core, pre) = match text.split_once('-') {
            Some((c, p)) => (c, p.split('.').map(str::to_string).collect()),
            None => (text, Vec::new()),
        };
        let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
        let core = [parts.next()??, parts.next()??, parts.next()??];
        parts.next().is_none().then_some(Version { core, pre })
    }
}

impl Ord for Version {
    /// Ordre SemVer : une préversion passe avant la version finale ; ses identifiants se
    /// comparent un à un, numériques en nombres, avant les textuels.
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&other.pre) {
                        let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                            (Ok(x), Ok(y)) => x.cmp(&y),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => a.cmp(b),
                        };
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Versions publiées, depuis la réponse JSON de l'API des Releases GitHub (brouillons
/// écartés, préversions gardées : `tri` est en alpha / bêta).
pub fn parse_releases(json: &str) -> Result<Vec<Release>, UpdateError> {
    #[derive(Deserialize)]
    struct Item {
        tag_name: String,
        html_url: String,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        assets: Vec<Item2>,
    }
    #[derive(Deserialize)]
    struct Item2 {
        name: String,
        browser_download_url: String,
    }
    let items: Vec<Item> =
        serde_json::from_str(json).map_err(|e| UpdateError::Format(e.to_string()))?;
    Ok(items
        .into_iter()
        .filter(|i| !i.draft)
        .map(|i| Release {
            version: i.tag_name.trim_start_matches('v').to_string(),
            url: i.html_url,
            notes: i.body.unwrap_or_default(),
            assets: i
                .assets
                .into_iter()
                .map(|a| Asset {
                    name: a.name,
                    url: a.browser_download_url,
                })
                .collect(),
        })
        .collect())
}

/// La plus récente des versions plus récentes que `current`, s'il y en a une.
pub fn newer<'a>(current: &str, releases: &'a [Release]) -> Option<&'a Release> {
    let current = Version::parse(current)?;
    releases
        .iter()
        .filter_map(|r| Version::parse(&r.version).map(|v| (v, r)))
        .filter(|(v, _)| *v > current)
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, r)| r)
}

/// Commits de la branche publiée absents du build, depuis la réponse de l'API
/// « compare » (`base...main`, base = le commit du build : `ahead_by`).
pub fn parse_compare(json: &str) -> Result<u64, UpdateError> {
    #[derive(Deserialize)]
    struct Compare {
        ahead_by: u64,
    }
    serde_json::from_str::<Compare>(json)
        .map(|c| c.ahead_by)
        .map_err(|e| UpdateError::Format(e.to_string()))
}

/// Requête GET par `curl` : code HTTP (0 pour un `file://`) et corps.
fn get(url: &str, settings: &UpdateSettings) -> Result<(u32, String), UpdateError> {
    let mut command = crate::process::command("curl");
    command.args([
        "--silent",
        "--show-error",
        "--location",
        "--max-time",
        &settings.timeout_s.to_string(),
        "--header",
        "Accept: application/vnd.github+json",
        "--user-agent",
        concat!("tri/", env!("CARGO_PKG_VERSION")),
        "--write-out",
        "\n%{http_code}",
        url,
    ]);
    let output = command.output().map_err(UpdateError::NoCurl)?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(UpdateError::Request(message));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
    Ok((code.trim().parse().unwrap_or(0), body.to_string()))
}

/// Erreur pour un code HTTP d'échec.
fn http_error(code: u32) -> UpdateError {
    UpdateError::Request(format!("HTTP {code}"))
}

/// Lit la liste des versions publiées (`curl`, délai `settings.timeout_s`).
pub fn fetch(settings: &UpdateSettings) -> Result<Vec<Release>, UpdateError> {
    match get(&settings.url, settings)? {
        (code, _) if code >= 400 => Err(http_error(code)),
        (_, body) => parse_releases(&body),
    }
}

/// Recherche une mise à jour de `build` : version publiée plus récente, ou, pour un
/// build personnel, commits de `main` à récupérer (`git pull`).
pub fn check(build: &Build, settings: &UpdateSettings) -> Result<Status, UpdateError> {
    if build.channel != Channel::Release {
        let Some(commit) = &build.commit else {
            return Ok(Status::Build { behind: None });
        };
        let url = settings.compare_url.replace("{commit}", commit);
        return match get(&url, settings)? {
            // Commit absent de GitHub (pas encore poussé, ou d'un autre dépôt).
            (404 | 422, _) => Ok(Status::Build { behind: None }),
            (code, _) if code >= 400 => Err(http_error(code)),
            (_, body) => parse_compare(&body).map(|n| Status::Build { behind: Some(n) }),
        };
    }
    let releases = fetch(settings)?;
    Ok(match newer(&build.version, &releases) {
        Some(release) => Status::Newer(release.clone()),
        None => Status::Latest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_lines_are_encoded_and_cut_from_the_oldest() {
        assert_eq!(logs_param("  "), "");
        assert_eq!(logs_param("a b\nc"), "&logs=a%20b%0Ac");
        let long: String = (0..2000).map(|n| format!("line {n}\n")).collect();
        let param = logs_param(&long);
        assert!(param.len() <= MAX_LOGS_PARAM + "&logs=".len());
        assert!(param.contains("line%201999"), "the newest lines are kept");
        assert!(!param.contains("line%200%0A"), "the oldest are dropped");
    }

    #[test]
    fn the_short_text_says_version_nightly_date_or_branch() {
        let build = |channel, branch: Option<&str>, date: Option<&str>| Build {
            version: "1.0.0-beta.3".into(),
            commit: Some("abc1234def".into()),
            channel,
            branch: branch.map(str::to_string),
            date: date.map(str::to_string),
        };
        assert_eq!(build(Channel::Release, None, None).short(), "1.0.0-beta.3");
        assert_eq!(
            build(Channel::Nightly, None, Some("2026-12-10")).short(),
            "nightly · 2026-12-10"
        );
        assert_eq!(
            build(Channel::Personal, Some("feat/x"), None).short(),
            "feat/x · abc1234"
        );
        // Sans branche (tête détachée) : la version.
        assert_eq!(
            build(Channel::Personal, None, None).short(),
            "1.0.0-beta.3 · abc1234"
        );
        // Ce binaire, compilé depuis ce dépôt : sa date de commit.
        assert!(Build::current().date.is_some_and(|d| d.len() == 10));
    }

    #[test]
    fn the_issue_form_is_prefilled_with_version_and_system() {
        let build = Build {
            version: "1.0.0-alpha.4".into(),
            commit: Some("abc1234def".into()),
            channel: Channel::Personal,
            branch: None,
            date: None,
        };
        let url = issue_url(&build, &UpdateSettings::default());
        assert!(url.starts_with("https://github.com/fkinnar/tri/issues/new?template=bug.yml&"));
        assert!(
            url.contains("&version=1.0.0-alpha.4%20%28abc1234%29&"),
            "{url}"
        );
        assert!(url.contains(&format!("&system={}&", system_name())));
        assert!(report_line(&build).starts_with("tri 1.0.0-alpha.4 (abc1234), "));
        let settings = UpdateSettings {
            issue_url: "https://example.org/new".into(),
            ..UpdateSettings::default()
        };
        assert!(issue_url(&build, &settings).starts_with("https://example.org/new?version="));
    }

    #[test]
    fn the_download_is_the_package_of_this_system() {
        let json = r#"[
          {"tag_name": "nightly", "html_url": "https://g/nightly", "draft": false, "assets": [
            {"name": "tri-1.0.0-alpha.7-nightly-20261028-9190669-linux-x86_64.AppImage",
             "browser_download_url": "https://g/n.AppImage"},
            {"name": "tri-1.0.0-alpha.7-nightly-20261028-9190669-linux-x86_64.tar.gz",
             "browser_download_url": "https://g/n.tar.gz"},
            {"name": "tri-1.0.0-alpha.7-nightly-20261028-9190669-macos-arm64.dmg",
             "browser_download_url": "https://g/n.dmg"}]},
          {"tag_name": "v1.0.0-alpha.7", "html_url": "https://g/a7", "assets": [
            {"name": "tri-1.0.0-alpha.7-linux-x86_64.tar.gz",
             "browser_download_url": "https://g/a7.tar.gz"},
            {"name": "tri-1.0.0-alpha.7-windows-x64.zip", "browser_download_url": "https://g/a7.zip"},
            {"name": "tri-1.0.0-alpha.7-windows-x64.msi", "browser_download_url": "https://g/a7.msi"}]},
          {"tag_name": "v1.0.0-alpha.6", "html_url": "https://g/a6", "assets": []}
        ]"#;
        let releases = parse_releases(json).unwrap();
        let formats = UpdateSettings::default().formats;
        let pick = |track, platform: &str| pick_download(&releases, track, platform, &formats);
        let names = |d: Download| d.files.into_iter().map(|(f, _)| f).collect::<Vec<_>>();
        // Nuit sous Linux : l'AppImage puis l'archive, au choix ; sous macOS, le .dmg.
        assert_eq!(
            names(pick(Track::Nightly, "linux-x86_64").unwrap()),
            ["AppImage", "tar.gz"]
        );
        let mac = pick(Track::Nightly, "macos-arm64").unwrap();
        assert_eq!(mac.files[0].1.url, "https://g/n.dmg");
        // Dernière version (alpha.7, pas alpha.6 ni la nuit) : le .msi avant le .zip.
        let a = pick(Track::Release, "windows-x64").unwrap();
        assert_eq!(a.version, "1.0.0-alpha.7");
        assert_eq!(names(a), ["msi", "zip"]);
        // Aucun paquet pour ce système : la page seule.
        let none = pick(Track::Release, "macos-arm64").unwrap();
        assert_eq!((none.files.len(), none.page.as_str()), (0, "https://g/a7"));
        assert_eq!(
            pick_download(&[], Track::Nightly, "linux-x86_64", &formats),
            None
        );
    }

    #[test]
    fn the_platform_is_spelled_like_the_packages() {
        assert_eq!(platform_of("macos", "aarch64"), "macos-arm64");
        assert_eq!(platform_of("windows", "x86_64"), "windows-x64");
        assert_eq!(platform_of("linux", "x86_64"), "linux-x86_64");
        assert_eq!(stage("1.0.0-alpha.7"), "alpha");
        assert_eq!(stage("1.0.0-beta.1"), "beta");
        assert_eq!(stage("1.0.0"), "final");
    }

    #[test]
    fn release_notes_follow_the_language() {
        let release = |notes: &str| Release {
            version: "1.0.0".into(),
            url: String::new(),
            notes: notes.into(),
            assets: Vec::new(),
        };
        let both = release(
            "- **Crop**: fixed\n\n<!-- tri:fr -->\n<details><summary>Français</summary>\n\n- **Recadrage** : corrigé\n\n</details>\n",
        );
        assert_eq!(both.notes_in(Language::En), "- **Crop**: fixed");
        assert_eq!(both.notes_in(Language::Fr), "- **Recadrage** : corrigé");
        let old = release("\n- **Notes** : seulement en français\n");
        assert_eq!(
            old.notes_in(Language::En),
            "- **Notes** : seulement en français"
        );
    }

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn versions_follow_semver_precedence() {
        let ordered = [
            "1.0.0-alpha.2",
            "1.0.0-alpha.3",
            "1.0.0-alpha.10",
            "1.0.0-beta",
            "1.0.0-beta.1",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.1.0",
            "2.0.0",
        ];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(v("v1.0.0-alpha.3"), v("1.0.0-alpha.3"));
        assert_eq!(v("1.0.0+build.5"), v("1.0.0"));
        for bad in ["", "1.0", "1.0.x", "1.0.0.0", "latest"] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn the_newest_release_above_the_current_version_is_offered() {
        let json = r#"[
            {"tag_name": "v1.0.0-beta.1", "html_url": "https://x/b1", "body": "Bêta", "draft": false},
            {"tag_name": "v1.0.0-beta.2", "html_url": "https://x/b2", "body": null, "draft": true},
            {"tag_name": "v1.0.0-alpha.3", "html_url": "https://x/a3", "draft": false},
            {"tag_name": "nightly", "html_url": "https://x/n", "draft": false}
        ]"#;
        let releases = parse_releases(json).unwrap();
        assert_eq!(releases.len(), 3, "brouillon écarté");
        let found = newer("1.0.0-alpha.3", &releases).unwrap();
        assert_eq!(found.version, "1.0.0-beta.1");
        assert_eq!(found.url, "https://x/b1");
        assert_eq!(found.notes, "Bêta");
        assert!(
            newer("1.0.0-beta.1", &releases).is_none(),
            "déjà la dernière"
        );
        assert!(
            newer("1.0.0", &releases).is_none(),
            "finale après les préversions"
        );
        assert!(parse_releases("{oops").is_err());
    }

    #[test]
    fn a_personal_build_counts_the_commits_to_pull() {
        let dir = tempfile::tempdir().unwrap();
        let compare = dir.path().join("compare.json");
        std::fs::write(
            &compare,
            r#"{"status": "behind", "ahead_by": 3, "behind_by": 0}"#,
        )
        .unwrap();
        let url = format!(
            "file://{}",
            compare.display().to_string().replace('\\', "/")
        );
        let url = if url.starts_with("file:///") {
            url
        } else {
            url.replacen("file://", "file:///", 1)
        };
        let settings = UpdateSettings {
            url: "file:///nowhere".into(),
            compare_url: url.replace("compare.json", "{commit}"),
            timeout_s: 5,
            ..UpdateSettings::default()
        };
        // Le fichier porte le nom du « commit » : l'adresse est bien construite.
        std::fs::rename(&compare, dir.path().join("abc1234def")).unwrap();
        let mut build = Build {
            version: "1.0.0-alpha.3".into(),
            commit: Some("abc1234def".into()),
            channel: Channel::Personal,
            branch: None,
            date: None,
        };
        assert_eq!(build.label(), "1.0.0-alpha.3 (abc1234)");
        assert_eq!(
            check(&build, &settings).unwrap(),
            Status::Build { behind: Some(3) }
        );
        build.channel = Channel::Nightly;
        assert_eq!(build.label(), "1.0.0-alpha.3 nightly abc1234");
        assert_eq!(
            check(&build, &settings).unwrap(),
            Status::Build { behind: Some(3) },
            "un build de nuit se compare aussi à main"
        );
        build.commit = None;
        assert_eq!(
            check(&build, &settings).unwrap(),
            Status::Build { behind: None },
            "sans commit, pas de requête"
        );
        build.channel = Channel::Release;
        assert_eq!(build.label(), "1.0.0-alpha.3");
        assert!(
            check(&build, &settings).is_err(),
            "liste des versions introuvable"
        );
        assert!(parse_compare("{}").is_err());
        assert_eq!(Channel::parse(Some("nightly")), Channel::Nightly);
        assert_eq!(Channel::parse(Some("release")), Channel::Release);
        assert_eq!(Channel::parse(None), Channel::Personal);
    }
}
