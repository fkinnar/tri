//! Démonstration en ligne de commande du moteur.
//!
//!   tri <dossier> [--raw|--flat] [--depth N]
//!       liste les images du dossier, filtrées par nature ;
//!   tri <dossier> --previews [--raw|--flat] [--depth N] [--side N] [--thumb N]
//!                            [--workers N] [--mixed] [--cache DOSSIER]
//!       calcule vignettes et aperçus standard en tâche de fond, avec progression
//!       (`--mixed` : sans attendre la fin des vignettes pour les aperçus) ;
//!   tri [<dossier>] --clear-cache [<niveau>] [--depth N] [--cache DOSSIER]
//!       vide le cache (un niveau, ou tout) ; avec un dossier, seulement ses images (et
//!       celles de ses sous-dossiers jusqu'à `--depth`), pour les faire recalculer ;
//!       niveaux : thumbnail, embedded, standard, embedded-full, full, exposure,
//!       sharpness, similarity, developed ;
//!   tri --cache-usage [--cache DOSSIER]
//!       affiche la taille du cache par niveau ;
//!   tri --purge [--dry-run]
//!       fait le ménage selon `[purge]` (historique des déchargements, cache et données
//!       de tri des dossiers disparus ou pas ouverts depuis longtemps), voir `tri::purge` ;
//!   tri --check-update
//!       recherche une version plus récente sur la page Releases (sur demande) ;
//!   tri <dossier> --exposure [--raw|--flat] [--depth N]
//!       exposition de chaque image (données du capteur pour un RAW) : marge avant
//!       saturation, pixels saturés et bouchés, voir `tri::exposure` ;
//!   tri <dossier> --metadata [--raw|--flat] [--depth N]
//!       métadonnées de prise de vue de chaque image, voir `tri::metadata` ;
//!   tri --offload <carte> [--session <AAAA-MM-JJ[_HHMM]>] [--to <racine>] [--folder <nom>] [--backup <racine>] [--raw-only] [--dry-run] [--previews] [--delete-copied [--delete-left]] [--eject] [--forget]
//!       décharge une carte : copie vérifiée des images vers <racine>/<nom> (défauts :
//!       `[offload] destination`, nom proposé AAAA/AAAA-MM-JJ), sans les fichiers déjà
//!       déchargés ; `--raw-only` laisse les JPEG sur la carte ; `--previews` calcule
//!       ensuite vignettes et aperçus ; `--delete-copied` supprime de la carte les
//!       fichiers copiés et vérifiés (`--delete-left` : aussi les JPEG laissés par
//!       `--raw-only`), `--eject` éjecte la carte ; `--session` ne décharge qu'une
//!       séance (coupée aux changements de jour et aux longues pauses, `[offload]
//!       split_days`, `split_pause_minutes`), dont le nom nomme le dossier ; `--dry-run`
//!       liste les séances de la carte ; `--forget` oublie que la carte a été déchargée
//!       (historique seulement, les copies restent) ;
//!   tri <dossier> --convert-xmp darktable|adobe [--dry-run] [--raw|--flat] [--depth N]
//!       recopie les notes (étoiles, couleurs, accepté / rejeté) dans les sidecars de
//!       l'autre convention (`--dry-run` : sans rien écrire), voir `tri::xmp::convert` ;
//!   tri <dossier> --embed-notes [--dry-run] [--raw|--flat] [--depth N]
//!       inscrit les notes dans les images elles-mêmes (JPEG, PNG, WebP, TIFF, HEIC ; les RAW
//!       sont passés), voir `tri::embedded` ;
//!   tri <dossier> --import-notes [--dry-run] [--raw|--flat] [--depth N]
//!       recopie dans les sidecars les notes inscrites dans les images (changées dans un
//!       autre logiciel), voir `tri::embedded` ;
//!   tri <dossier> --sync-notes <dossier> [--trust here|there] [--dry-run] [--depth N]
//!       synchronise les notes de deux copies d'un dossier : fusion champ par champ, ou
//!       `--trust` pour dire laquelle fait foi, voir `tri::sync_notes` ;
//!   tri <dossier> --conflicts [--raw|--flat] [--depth N]
//!       liste les images dont les sources de notes (sidecars, image) se contredisent, et
//!       les fusions faites, voir `tri::reconcile` ;
//!   tri <image>... [--stars N] [--color <couleur>[,…]|+<couleur>,-<couleur>…|none] [--flag accept|reject|none] [--dry-run]
//!       note les images (liste lue sur l'entrée standard s'il n'y en a pas) : leur paire
//!       RAW+JPEG et leurs développements principaux suivent, comme dans l'interface ;
//!       sidecars des logiciels installés (`[sidecars]`), voir `tri::notes` ;
//!   tri --rename <image> <nom> [--dry-run]
//!       renomme l'image (extension gardée), sa paire RAW+JPEG et ses sidecars ;
//!   tri --delete <image>... [--permanent] [--dry-run]
//!       met les images, leurs paires et leurs sidecars à la corbeille (`--permanent` :
//!       suppression définitive) ;
//!   tri --copy|--move <image>... --to <dossier> [--no-cache] [--dry-run]
//!       copie ou déplace les images, leurs paires et leurs sidecars (copies vérifiées ;
//!       entre deux volumes, originaux supprimés seulement après) ; leurs aperçus déjà
//!       calculés suivent (`[files] carry_cache`, sauf `--no-cache`) ;
//!   tri --reveal <image>
//!       montre l'image dans le gestionnaire de fichiers ;
//!   tri --edit <image>...
//!       ouvre les images dans l'éditeur externe (`[files] editor`), voir `tri::files` ;
//!   tri --export <profil> <image>... [--to <dossier>] [--name <gabarit>] [--libraw|--embedded] [--passthrough] [--dry-run]
//!       exporte les images développées par darktable avec un profil d'export
//!       (`[export.profiles.<profil>]`) ; dossier : `--to`, sinon celui du profil ; sans
//!       darktable (ou `--libraw`) : rendu de base par LibRaw ; `--embedded` : le JPEG
//!       boîtier ; `--passthrough` : JPEG sans recompression si possible ; voir
//!       `tri::export`.
//!
//! `tri --help` (ou `-h`) explique chaque commande, d'après `tri::commands`.
//!
//! Toutes les commandes lisent le fichier de configuration (`--config FICHIER`, sinon
//! l'emplacement par défaut, voir `tri::settings`) ; les options ci-dessus l'emportent sur
//! lui.

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tri::cache::{Cache, Level};
use tri::filter::{Filter, KindFilter, ungrouped};
use tri::media::{MediaKind, scan};
use tri::scheduler::{CachedPreviews, Event, Progress, RawPreviews, Scheduler};
use tri::settings::{self, Auto, EngineSettings};
use tri::t;
use tri::update::Status;
use tri::xmp::{self, Convention};

/// Mode d'emploi court, dans la langue choisie (`tri::commands`, issue n° 441).
fn usage() -> String {
    tri::commands::usage()
}

type AnyResult<T> = Result<T, Box<dyn std::error::Error>>;

/// Action sur des fichiers (`tri::files`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum FileAction {
    Rename,
    Delete,
    Reveal,
    Edit,
    Copy,
    Move,
    Export,
    Adjust,
    Iptc,
}

#[derive(Default)]
struct Args {
    dir: Option<PathBuf>,
    /// Arguments sans option après le premier (images d'une action sur fichiers).
    rest: Vec<String>,
    file_action: Option<FileAction>,
    /// Profil de `--export`.
    export_profile: Option<String>,
    /// Jeu de `--iptc` (#277).
    iptc_set: Option<String>,
    /// `--libraw` : export sans darktable, même s'il est installé.
    libraw: bool,
    /// `--embedded` : exporter le JPEG boîtier.
    embedded: bool,
    /// `--passthrough` : JPEG sans recompression si possible.
    passthrough: bool,
    permanent: bool,
    /// `--no-cache` : copier / déplacer sans reprendre les aperçus déjà calculés (#508).
    no_cache: bool,
    kind: KindFilter,
    depth: Option<usize>,
    previews: bool,
    clear: Option<Option<Level>>,
    usage: bool,
    /// `--purge` : le ménage (#604).
    purge: bool,
    check_update: bool,
    /// `--help`, `-h` : l'aide complète.
    help: bool,
    side: Option<u32>,
    thumb: Option<u32>,
    workers: Option<usize>,
    mixed: bool,
    cache: Option<PathBuf>,
    config: Option<PathBuf>,
    convert: Option<Convention>,
    /// `--embed-notes`.
    embed_notes: bool,
    /// `--import-notes`.
    import_notes: bool,
    /// `--sync-notes <dossier>` : l'autre copie du dossier.
    sync_notes: Option<PathBuf>,
    /// `--trust here|there` : la copie qui fait foi (sinon : fusion).
    trust: Option<tri::sync_notes::Mode>,
    /// `--what notes,developments` : ce que `--sync-notes` synchronise (sinon : les notes).
    sync_what: Option<tri::sync_notes::What>,
    /// `--conflicts`.
    conflicts: bool,
    /// `--sidecars <format|all>` : créer les sidecars manquants des photos notées.
    sidecars: Option<Vec<&'static dyn tri::sidecars::Format>>,
    /// `--rewrite` : réécrire aussi les notes des sidecars existants.
    rewrite: bool,
    /// `--remove-sidecars <logiciel>` : supprimer les sidecars d'un logiciel (#659).
    remove_sidecars: Option<tri::develop::Engine>,
    /// `--developments` : avec `--remove-sidecars`, ses développements aussi.
    developments: bool,
    dry_run: bool,
    exposure: bool,
    metadata: bool,
    sharpness: bool,
    groups: bool,
    /// Palettes de couleurs (`--colours`), de la source `--source` (#492).
    palette: bool,
    palette_source: Option<tri::palette::SourceKind>,
    /// « Contient ces couleurs » (`--find "#rrggbb,#rrggbb"`, #492), et
    /// `--hierarchical`.
    colours: Vec<[u8; 3]>,
    hierarchical: bool,
    /// `--mean` : la couleur moyenne de chaque image comparée à la première couleur.
    mean: bool,
    /// `--posterize K` : chaque image en K couleurs (vue par palette, #492), écrite dans
    /// `--to`.
    posterize: Option<usize>,
    /// `--perceived` : en couleurs perçues, les palettes, `--find` et `--posterize`.
    perceived: bool,
    /// Calculs choisis (`--compute previews,colours-raw…`, #555), et `--recreate`.
    compute: Vec<tri::compute::Kind>,
    recreate: bool,
    threshold: Option<f32>,
    offload: Option<PathBuf>,
    to: Option<PathBuf>,
    folder: Option<String>,
    /// `--backup <racine>` : sauvegarde du déchargement (#735).
    backup: Option<PathBuf>,
    /// `--session AAAA-MM-JJ` : décharger une seule séance de la carte (#507).
    session: Option<String>,
    /// Gabarit des noms d'export (`--name`), à la place de celui du préréglage.
    name: Option<String>,
    raw_only: bool,
    /// `--forget` : oublier que la carte a été déchargée (#602).
    forget: bool,
    eject: bool,
    delete_copied: bool,
    delete_left: bool,
    /// `--cache-here` (vrai) / `--cache-user` (faux) : cache gardé dans le dossier.
    keep_cache: Option<bool>,
    /// `--reset` : ce qu'on efface du dossier (issue n° 411).
    reset: Option<tri::reset::Parts>,
    /// `--adjust` : réglages de la référence (première image).
    adjust: AdjustArgs,
    /// `--stars`, `--color`, `--flag` : notes à poser (issue n° 275).
    notes: NotesArgs,
}

/// Notes à poser en ligne de commande (issue n° 275) ; `None` : inchangée.
#[derive(Default)]
struct NotesArgs {
    stars: Option<u8>,
    colors: Option<ColorEdit>,
    flag: Option<xmp::Flag>,
}

impl NotesArgs {
    /// Vrai si une note est demandée.
    fn any(&self) -> bool {
        self.stars.is_some() || self.colors.is_some() || self.flag.is_some()
    }

    /// Pose les notes demandées sur `notes` ; `multiple` : plusieurs couleurs par photo
    /// (`[xmp] multiple_colors`).
    fn apply(&self, notes: &mut xmp::Notes, multiple: bool) {
        if let Some(stars) = self.stars {
            notes.set_stars(stars);
        }
        match &self.colors {
            Some(ColorEdit::Set(colors)) => notes.colors = colors.clone(),
            Some(ColorEdit::Change { add, remove }) => {
                notes.colors.retain(|c| !remove.contains(c));
                if !add.is_empty() {
                    if !multiple {
                        // Une seule couleur : l'ajoutée remplace, comme au clavier.
                        notes.colors.clear();
                    }
                    notes.colors.extend(add.iter().copied());
                }
                notes.colors = xmp::Color::ALL
                    .into_iter()
                    .filter(|c| notes.colors.contains(c))
                    .collect();
            }
            None => {}
        }
        if let Some(flag) = self.flag {
            notes.flag = flag;
        }
    }
}

/// `--stars` : 0 à 5.
fn parse_stars(text: &str) -> AnyResult<u8> {
    match text.trim().parse::<u8>() {
        Ok(n) if n <= 5 => Ok(n),
        _ => Err(t!("cli-rate-bad-stars", value = text).into()),
    }
}

/// Ce que `--color` fait des couleurs de la photo.
#[derive(Clone, Debug, PartialEq)]
enum ColorEdit {
    /// Celles-ci à la place des siennes (vide : aucune), rangées, sans doublon.
    Set(Vec<xmp::Color>),
    /// Ajouter (`+blue`) et retirer (`-red`), en gardant les autres : relancer la
    /// commande ne change rien (pas de bascule comme au clavier).
    Change {
        add: Vec<xmp::Color>,
        remove: Vec<xmp::Color>,
    },
}

impl ColorEdit {
    /// Nombre de couleurs que la photo recevra au plus de cette commande.
    fn added(&self) -> usize {
        match self {
            ColorEdit::Set(colors) => colors.len(),
            ColorEdit::Change { add, .. } => add.len(),
        }
    }
}

/// `--color` : `none` ; des couleurs séparées par des virgules (`red,blue`), qui
/// remplacent celles de la photo ; ou des ajouts et retraits (`+blue,-red`). Les deux
/// formes ne se mélangent pas.
fn parse_colors(text: &str) -> AnyResult<ColorEdit> {
    if text.trim().eq_ignore_ascii_case("none") {
        return Ok(ColorEdit::Set(Vec::new()));
    }
    let (mut set, mut add, mut remove) = (Vec::new(), Vec::new(), Vec::new());
    for part in text.split(',') {
        let part = part.trim();
        let (list, name) = if let Some(name) = part.strip_prefix('+') {
            (&mut add, name)
        } else if let Some(name) = part.strip_prefix('-') {
            (&mut remove, name)
        } else {
            (&mut set, part)
        };
        match xmp::Color::from_id(name) {
            Some(color) if !list.contains(&color) => list.push(color),
            Some(_) => {}
            None => return Err(t!("cli-rate-bad-color", value = part).into()),
        }
    }
    let changes = !add.is_empty() || !remove.is_empty();
    if !set.is_empty() && changes || add.iter().any(|c| remove.contains(c)) {
        return Err(t!("cli-rate-mixed-colors", value = text.trim()).into());
    }
    Ok(if changes {
        ColorEdit::Change { add, remove }
    } else {
        ColorEdit::Set(
            xmp::Color::ALL
                .into_iter()
                .filter(|c| set.contains(c))
                .collect(),
        )
    })
}

/// `--flag` : `accept`, `reject` ou `none`.
fn parse_flag(text: &str) -> AnyResult<xmp::Flag> {
    match text.trim().to_ascii_lowercase().as_str() {
        "accept" | "accepted" => Ok(xmp::Flag::Accepted),
        "reject" | "rejected" => Ok(xmp::Flag::Rejected),
        "none" => Ok(xmp::Flag::None),
        _ => Err(t!("cli-rate-bad-flag", value = text).into()),
    }
}

/// Réglages de `--adjust` (issue n° 137), pour la référence.
#[derive(Default)]
struct AdjustArgs {
    /// `--ev` : correction d'exposition (`auto` : exposition automatique).
    ev: f32,
    auto_ev: bool,
    /// `--kelvin K[,teinte]|préréglage` : balance de la correction en kelvins.
    kelvin: Option<String>,
    /// `--neutral auto|x,y,w,h` : balance neutralisée (monde gris, ou zone en fractions).
    neutral: Option<Option<tri::adjust::Zone>>,
    /// `--creative-ev`, `--warmth`, `--tint` : décalage créatif.
    creative_ev: f32,
    warmth: f32,
    tint: f32,
    /// `--contrast`, `--saturation` : style, en pour cent.
    contrast: f32,
    saturation: f32,
    /// `--mono <préréglage|r,v,b>`.
    mono: Option<tri::adjust::Mixer>,
}

/// `--mono` : un préréglage (`neutral`, `red`, `orange`, `yellow`, `green`, `blue`) ou trois
/// pourcentages `r,v,b`.
fn parse_mixer(text: &str) -> AnyResult<tri::adjust::Mixer> {
    if let Some(mixer) = tri::adjust::Mixer::preset(text) {
        return Ok(mixer);
    }
    let parts: Vec<f32> = text
        .split(',')
        .map(|p| p.trim().parse::<f32>())
        .collect::<Result<_, _>>()?;
    match parts.as_slice() {
        [red, green, blue] => Ok(tri::adjust::Mixer {
            red: red / 100.0,
            green: green / 100.0,
            blue: blue / 100.0,
            normalise: false,
        }),
        _ => Err(usage().into()),
    }
}

/// `--kelvin` : `K[,teinte]` ou un préréglage de `[adjust]` (`daylight`, `cloudy`…).
fn parse_kelvin(text: &str, settings: &tri::adjust::AdjustSettings) -> AnyResult<(f32, f32)> {
    if let Some((_, k)) = settings
        .white_balance_presets()
        .into_iter()
        .find(|(id, _)| *id == text)
    {
        return Ok((k, 0.0));
    }
    let parts: Vec<f32> = text
        .split(',')
        .map(|p| p.trim().parse::<f32>())
        .collect::<Result<_, _>>()?;
    match parts.as_slice() {
        [k] => Ok((*k, 0.0)),
        [k, tint] => Ok((*k, *tint)),
        _ => Err(usage().into()),
    }
}

/// `--neutral` : `auto` (toute l'image) ou une zone `x,y,w,h` en fractions de l'image.
fn parse_zone(text: &str) -> AnyResult<Option<tri::adjust::Zone>> {
    if text == "auto" {
        return Ok(None);
    }
    let parts: Vec<f32> = text
        .split(',')
        .map(|p| p.trim().parse::<f32>())
        .collect::<Result<_, _>>()?;
    match parts.as_slice() {
        [x, y, w, h] => Ok(Some(tri::adjust::Zone {
            x: *x,
            y: *y,
            w: *w,
            h: *h,
        })),
        _ => Err(usage().into()),
    }
}

fn parse_level(name: &str) -> Option<Level> {
    match name {
        "thumbnail" => Some(Level::Thumbnail),
        "embedded" => Some(Level::Embedded),
        "standard" => Some(Level::Standard),
        "embedded-full" => Some(Level::EmbeddedFull),
        "full" => Some(Level::Full),
        "exposure" => Some(Level::Exposure),
        "sharpness" => Some(Level::Sharpness),
        "similarity" => Some(Level::Similarity),
        // `developed` : darktable, comme avant les autres logiciels ; sinon
        // `developed-<logiciel>`.
        "developed" => Some(Level::Developed(tri::develop::Engine::Darktable)),
        name => name
            .strip_prefix("developed-")
            .and_then(tri::develop::Engine::from_id)
            .map(Level::Developed),
    }
}

fn parse() -> AnyResult<Args> {
    let mut args = Args::default();
    let mut it = std::env::args().skip(1).peekable();
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or_else(usage);
        match arg.as_str() {
            "--raw" => args.kind = KindFilter::RawOnly,
            "--flat" => args.kind = KindFilter::FlatOnly,
            "--depth" => args.depth = Some(value()?.parse()?),
            "--previews" => args.previews = true,
            "--side" => args.side = Some(value()?.parse()?),
            "--thumb" => args.thumb = Some(value()?.parse()?),
            "--config" => args.config = Some(value()?.into()),
            "--workers" => args.workers = Some(value()?.parse()?),
            "--mixed" => args.mixed = true,
            "--cache" => args.cache = Some(value()?.into()),
            "--cache-usage" => args.usage = true,
            "--purge" => args.purge = true,
            "--cache-here" => args.keep_cache = Some(true),
            "--cache-user" => args.keep_cache = Some(false),
            "--reset" => args.reset = Some(tri::reset::Parts::parse(&value()?).ok_or_else(usage)?),
            "--check-update" => args.check_update = true,
            "--help" | "-h" => args.help = true,
            "--convert-xmp" => {
                args.convert = Some(match value()?.as_str() {
                    "darktable" => Convention::Darktable,
                    "adobe" => Convention::Adobe,
                    other => {
                        let message = t!("cli-unknown-convention", value = other);
                        return Err(format!("{message}\n{}", usage()).into());
                    }
                })
            }
            "--dry-run" => args.dry_run = true,
            "--embed-notes" => args.embed_notes = true,
            "--import-notes" => args.import_notes = true,
            "--conflicts" => args.conflicts = true,
            "--sync-notes" => args.sync_notes = Some(PathBuf::from(value()?)),
            "--trust" => {
                let value = value()?;
                args.trust = Some(
                    tri::sync_notes::Mode::from_id(&value)
                        .filter(|m| *m != tri::sync_notes::Mode::Merge)
                        .ok_or_else(usage)?,
                )
            }
            "--what" => {
                args.sync_what =
                    Some(tri::sync_notes::What::from_list(&value()?).ok_or_else(usage)?)
            }
            "--rewrite" => args.rewrite = true,
            "--developments" => args.developments = true,
            "--remove-sidecars" => {
                let wanted = value()?;
                match tri::develop::Engine::from_id(&wanted) {
                    Some(engine) => args.remove_sidecars = Some(engine),
                    None => {
                        let message = t!("cli-unknown-software", value = wanted);
                        return Err(format!("{message}\n{}", usage()).into());
                    }
                }
            }
            "--sidecars" => {
                let wanted = value()?;
                args.sidecars = Some(if wanted == "all" {
                    tri::sidecars::formats().to_vec()
                } else {
                    match tri::sidecars::by_id(&wanted) {
                        Some(format) => vec![format],
                        None => {
                            let message = t!("cli-unknown-sidecar", value = wanted);
                            return Err(format!("{message}\n{}", usage()).into());
                        }
                    }
                });
            }
            "--rename" => args.file_action = Some(FileAction::Rename),
            "--delete" => args.file_action = Some(FileAction::Delete),
            "--reveal" => args.file_action = Some(FileAction::Reveal),
            "--edit" => args.file_action = Some(FileAction::Edit),
            "--copy" => args.file_action = Some(FileAction::Copy),
            "--move" => args.file_action = Some(FileAction::Move),
            "--libraw" => args.libraw = true,
            "--embedded" => args.embedded = true,
            "--passthrough" => args.passthrough = true,
            "--export" => {
                args.file_action = Some(FileAction::Export);
                args.export_profile = Some(value()?);
            }
            "--iptc" => {
                args.file_action = Some(FileAction::Iptc);
                args.iptc_set = Some(value()?);
            }
            "--adjust" => args.file_action = Some(FileAction::Adjust),
            "--ev" => match value()?.as_str() {
                "auto" => args.adjust.auto_ev = true,
                v => args.adjust.ev = v.parse()?,
            },
            "--kelvin" => args.adjust.kelvin = Some(value()?),
            "--neutral" => args.adjust.neutral = Some(parse_zone(&value()?)?),
            "--creative-ev" => args.adjust.creative_ev = value()?.parse()?,
            "--warmth" => args.adjust.warmth = value()?.parse()?,
            "--tint" => args.adjust.tint = value()?.parse()?,
            "--contrast" => args.adjust.contrast = value()?.parse::<f32>()? / 100.0,
            "--saturation" => args.adjust.saturation = value()?.parse::<f32>()? / 100.0,
            "--mono" => args.adjust.mono = Some(parse_mixer(&value()?)?),
            "--stars" => args.notes.stars = Some(parse_stars(&value()?)?),
            "--color" => args.notes.colors = Some(parse_colors(&value()?)?),
            "--flag" => args.notes.flag = Some(parse_flag(&value()?)?),
            "--permanent" => args.permanent = true,
            "--no-cache" => args.no_cache = true,
            "--exposure" => args.exposure = true,
            "--metadata" => args.metadata = true,
            "--sharpness" => args.sharpness = true,
            "--groups" => args.groups = true,
            "--colours" => args.palette = true,
            "--find" => {
                let text = value()?;
                for part in text.split(',').filter(|p| !p.trim().is_empty()) {
                    let rgb = tri::palette::parse_hex(part.trim())
                        .ok_or_else(|| t!("cli-colours-bad", colour = part.trim()))?;
                    args.colours.push(rgb);
                }
            }
            "--hierarchical" => args.hierarchical = true,
            "--mean" => args.mean = true,
            "--posterize" => args.posterize = Some(value()?.parse()?),
            "--perceived" => args.perceived = true,
            "--compute" => {
                let text = value()?;
                for part in text.split(',').filter(|p| !p.trim().is_empty()) {
                    let kind = tri::compute::Kind::parse(part)
                        .ok_or_else(|| t!("cli-compute-bad-kind", kind = part.trim()))?;
                    args.compute.push(kind);
                }
            }
            "--recreate" => args.recreate = true,
            "--source" => {
                let text = value()?;
                args.palette_source = Some(
                    tri::palette::SourceKind::parse(&text)
                        .ok_or_else(|| t!("cli-palette-bad-source", source = text))?,
                );
            }
            "--threshold" => args.threshold = Some(value()?.parse()?),
            "--offload" => args.offload = Some(value()?.into()),
            "--to" => args.to = Some(value()?.into()),
            "--folder" => args.folder = Some(value()?),
            "--backup" => args.backup = Some(value()?.into()),
            "--session" => args.session = Some(value()?),
            "--name" => args.name = Some(value()?),
            "--raw-only" => args.raw_only = true,
            "--eject" => args.eject = true,
            "--forget" => args.forget = true,
            "--delete-copied" => args.delete_copied = true,
            "--delete-left" => args.delete_left = true,
            "--clear-cache" => {
                let level = it.peek().and_then(|n| parse_level(n));
                if level.is_some() {
                    it.next();
                }
                args.clear = Some(level);
            }
            other if other.starts_with("--") => {
                return Err(
                    format!("{}\n{}", t!("cli-unknown-option", option = other), usage()).into(),
                );
            }
            dir if args.dir.is_none() => args.dir = Some(dir.into()),
            other => args.rest.push(other.into()),
        }
    }
    if args.file_action.is_none()
        && !args.notes.any()
        && let Some(other) = args.rest.first()
    {
        return Err(format!(
            "{}\n{}",
            t!("cli-extra-argument", argument = other),
            usage()
        )
        .into());
    }
    Ok(args)
}

/// Réglages du fichier, corrigés par les options de la ligne de commande.
fn settings(args: &Args) -> EngineSettings {
    let loaded = settings::load::<EngineSettings>(args.config.as_deref());
    // Journal de l'application (issue n° 398), partagé avec l'interface.
    if let Some(data) = loaded.settings.data_dir() {
        tri::log::init(data, loaded.settings.log.clone());
    }
    if let Some(warning) = &loaded.warning {
        eprintln!("{}", t!("warning-prefix", message = warning));
        tri::log::warning("settings", warning, "");
    }
    let mut s = loaded.settings;
    if let Some(side) = args.side {
        s.preview.standard = Auto::Fixed(side);
    }
    if let Some(thumb) = args.thumb {
        s.preview.thumbnail = thumb;
    }
    if let Some(w) = args.workers {
        s.scheduler.light_workers = Auto::Fixed(w);
    }
    if args.mixed {
        s.scheduler.thumbnails_first = false;
    }
    if let Some(dir) = &args.cache {
        s.cache.dir = Some(dir.clone());
    }
    s
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

/// Vide le cache des images de `dir` et de ses sous-dossiers jusqu'à `depth` (1 : le
/// dossier seul, comme [`scan`]).
fn clear_folders(cache: &Cache, dir: &Path, depth: usize, level: Option<Level>) -> AnyResult<()> {
    if !dir.is_dir() {
        return Err(t!("files-not-a-directory", path = dir.display().to_string()).into());
    }
    let mut folders = vec![(dir.to_path_buf(), 1)];
    let mut total = tri::cache::Usage::default();
    while let Some((folder, d)) = folders.pop() {
        let freed = cache.clear_folder(&folder, level)?;
        total.bytes += freed.bytes;
        total.entries += freed.entries;
        if d < depth {
            for entry in std::fs::read_dir(&folder)?.flatten() {
                if entry.file_type().is_ok_and(|t| t.is_dir()) {
                    folders.push((entry.path(), d + 1));
                }
            }
        }
    }
    println!(
        "{}",
        t!(
            "cli-cache-folder-cleared",
            folder = dir.display().to_string(),
            level = level.map_or(t!("cli-cache-all"), |l| format!("{l:?}")),
            entries = total.entries,
            mib = format!("{:.1}", mib(total.bytes))
        )
    );
    Ok(())
}

fn print_usage(cache: &Cache) -> AnyResult<()> {
    println!(
        "{}",
        t!("cli-cache", path = cache.root().display().to_string())
    );
    for level in Level::ALL {
        let u = cache.usage(level)?;
        let avg = if u.entries == 0 {
            0
        } else {
            u.bytes / u.entries as u64
        };
        println!(
            "  {:<13} {}",
            format!("{level:?}"),
            t!(
                "cli-cache-level",
                entries = format!("{:>6}", u.entries),
                mib = format!("{:>9.1}", mib(u.bytes)),
                average = format!("{:.0}", avg as f64 / 1024.0)
            )
        );
    }
    Ok(())
}

/// Calcule les aperçus du dossier en affichant la progression sur une ligne.
fn previews(
    settings: &EngineSettings,
    dir: &Path,
    files: Vec<tri::media::MediaFile>,
) -> AnyResult<()> {
    let work = start_previews(settings, dir)?;
    work.scheduler.set_folder(files.clone());
    follow_previews(settings, work, &files)
}

/// Calcul des aperçus lancé ([`start_previews`]), à suivre ([`follow_previews`]).
struct Previews {
    cache: tri::cache::Cache,
    scheduler: Scheduler,
    events: mpsc::Receiver<Event>,
    preview: tri::preview::Settings,
    config: tri::scheduler::Config,
    start: Instant,
}

/// Lance le calcul des aperçus du dossier `dir`, encore vide : les fichiers sont donnés
/// au scheduler ensuite (d'un coup, ou au fil d'un déchargement, issue n° 40).
fn start_previews(settings: &EngineSettings, dir: &Path) -> AnyResult<Previews> {
    let cache = settings.open_cache()?;
    // `[cache] location` : le cache du dossier à sa place avant de le remplir.
    let removable = match settings.cache.location {
        tri::cache::Location::Disk => tri::places::removable_roots(&settings.places),
        _ => Vec::new(),
    };
    match cache.apply(settings.cache.location, dir, &removable) {
        Ok(Some((root, _))) => println!(
            "{}",
            t!("cli-cache-here", place = root.display().to_string())
        ),
        Ok(None) => {}
        Err(e) => eprintln!("{}", t!("cli-cache-move-failed", error = e.to_string())),
    }
    // Pas d'écran : la taille « auto » prend sa valeur de repli. Démonstration et mesure :
    // tous les rendus RAW en fond.
    let preview = settings.preview(None);
    let config = settings.scheduler(RawPreviews::Background);
    let (tx, events) = mpsc::channel();
    let producer = CachedPreviews {
        cache: cache.clone(),
        settings: preview,
        // Rendus développés : dans l'interface seulement, à la demande.
        developers: tri::develop::Developers::none().into(),
    };
    let scheduler = Scheduler::new(producer, config, move |e| {
        let _ = tx.send(e);
    });
    Ok(Previews {
        cache,
        scheduler,
        events,
        preview,
        config,
        start: Instant::now(),
    })
}

/// Suit le calcul des aperçus de `files` (ceux donnés au scheduler) jusqu'au bout, en
/// affichant la progression sur une ligne, puis le bilan.
fn follow_previews(
    settings: &EngineSettings,
    work: Previews,
    files: &[tri::media::MediaFile],
) -> AnyResult<()> {
    let Previews {
        cache,
        scheduler: _scheduler,
        events: rx,
        preview,
        config,
        start,
    } = work;
    let n = files.len();
    let raws = files.iter().filter(|f| f.kind == MediaKind::Raw).count();
    println!(
        "{}",
        t!(
            "cli-previews-start",
            n = n,
            raws = raws,
            thumbnail = preview.sizes.thumbnail,
            standard = preview.sizes.standard,
            workers = config.light_workers,
            order = if config.thumbnails_first {
                "thumbnails"
            } else {
                "mixed"
            }
        )
    );
    println!(
        "{}",
        t!("cli-cache", path = cache.root().display().to_string())
    );

    let (mut thumbs, mut embedded, mut standards, mut exposures) = (
        Progress::default(),
        Progress::default(),
        Progress::default(),
        Progress::default(),
    );
    // Analyses en fond aussi : la commande ne se termine qu'une fois tout en cache.
    let (mut sharpnesses, mut similarities) = (Progress::default(), Progress::default());
    let analyses = |on: bool| if on { n } else { 0 };
    let (mut thumbs_done_at, mut embedded_done_at) = (None, None);
    let mut failures = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::Progress {
                level, progress, ..
            }) => match level {
                Level::Thumbnail => thumbs = progress,
                Level::Embedded => embedded = progress,
                Level::Exposure => exposures = progress,
                Level::Sharpness => sharpnesses = progress,
                Level::Similarity => similarities = progress,
                Level::Standard => standards = progress,
                _ => {}
            },
            Ok(Event::Failed {
                path, level, error, ..
            }) => failures.push(format!("{level:?} {} : {error}", path.display())),
            Ok(Event::Ready { .. } | Event::Dropped { .. } | Event::Missing { .. }) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        let finished = |p: Progress, total: usize| p.done == total && p.total == total;
        if thumbs_done_at.is_none() && finished(thumbs, n) {
            thumbs_done_at = Some(start.elapsed());
        }
        if embedded_done_at.is_none() && finished(embedded, raws) {
            embedded_done_at = Some(start.elapsed());
        }
        let count = |p: Progress| format!("{:>4}/{:<4}", p.done, p.total);
        print!(
            "\r  {}",
            t!(
                "cli-previews-progress",
                thumbnails = count(thumbs),
                embedded = count(embedded),
                histograms = count(exposures),
                previews = count(standards),
                percent = format!("{:>3.0}", standards.fraction() * 100.0),
                seconds = format!("{:>6.1}", start.elapsed().as_secs_f64())
            )
        );
        std::io::stdout().flush()?;
        if finished(thumbs, n)
            && finished(embedded, raws)
            && finished(standards, n)
            && finished(exposures, analyses(config.exposure.is_on()))
            && finished(sharpnesses, analyses(config.sharpness.is_on()))
            && finished(similarities, analyses(config.similarity.is_on()))
        {
            break;
        }
    }
    let total = start.elapsed();
    println!();
    if let Some(t) = thumbs_done_at {
        println!("{}", t!("cli-thumbnails-done", time = format!("{t:.2?}")));
    }
    if let Some(t) = embedded_done_at {
        println!("{}", t!("cli-embedded-done", time = format!("{t:.2?}")));
    }
    println!(
        "{}",
        t!(
            "cli-all-done",
            time = format!("{total:.2?}"),
            ms = format!("{:.0}", total.as_secs_f64() * 1000.0 / n.max(1) as f64)
        )
    );
    for f in &failures {
        eprintln!("{}", t!("cli-failure", error = f.to_string()));
    }
    let freed = settings.trim_cache(&cache)?;
    if freed.entries > 0 {
        println!(
            "{}",
            t!(
                "cli-trimmed",
                n = freed.entries,
                mb = format!("{:.0}", freed.bytes as f64 / 1e6)
            )
        );
    }
    print_usage(&cache)
}

/// Ménage (#604) : historique des déchargements, cache et données de tri des dossiers
/// disparus ; `dry_run` : seulement ce qui partirait.
fn purge(settings: &EngineSettings, dry_run: bool) -> AnyResult<()> {
    let cache = settings.open_cache()?;
    let data = settings.data_dir();
    let history = tri::offload::history_path(&settings.offload, data.as_deref());
    let report = tri::purge::run(
        &settings.purge,
        Some(&cache),
        data.as_deref(),
        history,
        std::time::SystemTime::now(),
        dry_run,
    );
    let key = if dry_run {
        "cli-purge-would"
    } else {
        "cli-purge-done"
    };
    println!(
        "{}",
        t!(
            key,
            history = report.history,
            mb = format!("{:.0}", report.cache.bytes as f64 / 1e6),
            entries = report.cache.entries,
            folders = report.folders
        )
    );
    for e in &report.errors {
        eprintln!("{e}");
    }
    if !dry_run && let Some(data) = &data {
        let _ = tri::purge::mark_done(data);
    }
    Ok(())
}

/// Déchargement d'une carte, avec progression et bilan ; puis aperçus si demandé.
fn offload(settings: &EngineSettings, args: &Args, card: &std::path::Path) -> AnyResult<()> {
    use tri::offload::{self, History};
    let mut chosen = settings.offload.clone();
    chosen.raw_only |= args.raw_only;
    let s = &chosen;
    let mut history = if args.dry_run {
        History::open_configured(s, settings.data_dir().as_deref())
            .unwrap_or_else(|_| History::in_memory())
    } else {
        History::open_configured(s, settings.data_dir().as_deref())?
    };
    let plan = offload::plan(card, &history)?;
    // Oublier la carte (#602) : retirée de l'historique, rien d'autre (`--dry-run` : compte).
    if args.forget {
        let n = if args.dry_run {
            plan.items.iter().filter(|i| i.known).count()
        } else {
            history.forget(&plan.items)?
        };
        println!("{}", t!("cli-offload-forgot", n = n));
        return Ok(());
    }
    // Séances de la carte (#507) : listées à l'essai, ou une seule déchargée.
    let sessions = plan.sessions(s);
    if args.dry_run && sessions.len() > 1 {
        for session in &sessions {
            println!(
                "{}",
                t!(
                    "cli-offload-session",
                    day = session.name().to_string(),
                    n = session.items.len()
                )
            );
        }
    }
    let (plan, session_folder) = match &args.session {
        Some(day) => {
            let session = sessions
                .iter()
                .find(|x| x.name() == day.as_str())
                .or_else(|| {
                    // Le jour seul, s'il n'a qu'une séance.
                    let mut of_day = sessions.iter().filter(|x| x.day == *day);
                    of_day.next().filter(|_| of_day.next().is_none())
                })
                .ok_or_else(|| t!("cli-offload-no-session", day = day.clone()))?;
            let chosen: std::collections::HashSet<&std::path::Path> = session
                .items
                .iter()
                .map(|&i| plan.items[i].source.as_path())
                .collect();
            (
                plan.subset(|i| chosen.contains(i.source.as_path())),
                Some(session.folder()),
            )
        }
        None => (plan, None),
    };
    let root = args.to.clone().unwrap_or_else(|| {
        settings::expand_home(&offload::root(s, settings.data_dir().as_deref()))
    });
    let folder = match (&args.folder, session_folder) {
        (Some(f), _) => f.clone(),
        (None, Some(f)) => f,
        (None, None) => offload::suggest_folder(&plan, s).unwrap_or_default(),
    };
    let known = plan.items.iter().filter(|i| i.known).count();
    println!(
        "{}",
        t!(
            "cli-offload-plan",
            card = card.display().to_string(),
            n = plan.items.len(),
            known = known,
            ignored = plan.ignored,
            mb = tri::i18n::decimal(plan.bytes(s) as f64 / 1e6, 1)
        )
    );
    if plan.to_copy(s).next().is_none() {
        println!("{}", t!("cli-nothing-to-copy"));
        return Ok(());
    }
    let dest = offload::destination(&root, &folder)?;
    if !args.dry_run
        && let Some(data) = settings.data_dir()
    {
        let _ = offload::remember_root(&data, &root.to_string_lossy());
    }
    println!(
        "{}",
        t!("cli-destination", path = dest.display().to_string())
    );
    // Sauvegarde (#735) : `--backup <racine>`, sinon celle des réglages si elle est
    // activée. Sa racine doit exister (partage non monté : rien n'est déchargé).
    let backup_root = args.backup.clone().or_else(|| {
        s.backup.then(|| {
            settings::expand_home(&offload::backup_root(s, settings.data_dir().as_deref()))
        })
    });
    let backup = match &backup_root {
        Some(root) => Some(offload::backup_destination(root, &folder)?),
        None => None,
    };
    if let Some(backup) = &backup {
        println!(
            "{}",
            t!("cli-offload-backup", path = backup.display().to_string())
        );
    }
    let (there, _) = offload::already_in(&plan, s, &dest);
    if there > 0 {
        println!("{}", t!("cli-already-there", n = there));
    }
    if args.dry_run {
        for item in plan.to_copy(s) {
            println!("{}\t{}", t!("cli-to-copy"), item.source.display());
        }
        return Ok(());
    }
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // La sauvegarde se fait en tâche de fond, derrière les copies ; son avancement ne
    // s'affiche qu'une fois les copies finies (une seule ligne à la fois).
    let waiting = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saver = backup.as_ref().map(|_| {
        let shown = waiting.clone();
        offload::Backup::start(
            plan.to_copy(s).count(),
            plan.bytes(s),
            s.verify,
            cancel.clone(),
            // Interrompu avant la fin : l'interface reprend la sauvegarde à son prochain
            // lancement, à partir des copies.
            settings
                .data_dir()
                .as_deref()
                .map(offload::Pending::in_data),
            move |p| {
                if shown.load(std::sync::atomic::Ordering::Relaxed) {
                    print!(
                        "\r  {}",
                        t!(
                            "cli-offload-backup-progress",
                            done = p.files_done,
                            total = p.files_total
                        )
                    );
                    let _ = std::io::stdout().flush();
                }
            },
        )
    });
    // Aperçus pendant la copie (issue n° 40) : chaque photo copiée rejoint le calcul.
    let work = match args.previews {
        true => Some(start_previews(settings, &dest)?),
        false => None,
    };
    if let Some(work) = &work {
        work.scheduler.set_folder(Vec::new());
    }
    let mut copies = Vec::new();
    let mut report = offload::run(
        &plan,
        &dest,
        saver.as_ref().zip(backup.as_deref()),
        s,
        &mut history,
        &cancel,
        |p| {
            print!(
                "\r  {}",
                t!(
                    "cli-offload-progress",
                    done = p.files_done,
                    total = p.files_total,
                    mb = format!("{:.0}", p.bytes_done as f64 / 1e6),
                    total_mb = format!("{:.0}", p.bytes_total as f64 / 1e6)
                )
            );
            let _ = std::io::stdout().flush();
        },
        |_, copy| {
            if let (Some(work), Some(kind)) = (&work, tri::media::kind_of(copy)) {
                let file = tri::media::MediaFile {
                    path: copy.to_path_buf(),
                    kind,
                };
                work.scheduler.add_files(vec![file.clone()]);
                copies.push(file);
            }
        },
        // Destination pleine : pas de question en ligne de commande, on s'arrête en le
        // disant (le reste est sur la carte).
        |full| {
            println!();
            eprintln!(
                "{}",
                t!(
                    "cli-offload-out-of-space",
                    path = full.destination.display().to_string(),
                    left = full.left,
                    mb = format!("{:.0}", full.needed as f64 / 1e6),
                    free = full
                        .free
                        .map_or("?".to_string(), |f| format!("{:.0}", f as f64 / 1e6))
                )
            );
            false
        },
    );
    println!();
    // Les sauvegardes encore en file : attendues ici, avant le bilan et toute
    // suppression de la carte.
    if let Some(saver) = saver {
        waiting.store(true, std::sync::atomic::Ordering::Relaxed);
        report.absorb_backup(saver.finish());
        println!();
    }
    for (file, error) in &report.errors {
        eprintln!("{}\t{} : {error}", t!("cli-error"), file.display());
    }
    println!(
        "{}",
        t!(
            "cli-offload-done",
            copied = report.copied.len(),
            verified = if s.verify { "yes" } else { "no" },
            skipped = report.skipped.len(),
            left = report.left.len(),
            errors = report.errors.len(),
            time = format!("{:.1?}", report.elapsed)
        )
    );
    if report.backup.is_some() {
        println!(
            "{}",
            t!("cli-offload-backed-up", n = report.backed_up.len())
        );
    }
    // En ligne de commande, rien ne se fait sur la carte sans option explicite.
    // Ni après un déchargement arrêté (faute de place, interrompu) : la carte garde tout
    // (revue du 14/12/2026 : l'interface s'en gardait, pas la ligne de commande).
    if args.delete_copied && (report.cancelled || report.out_of_space) {
        eprintln!("{}", t!("cli-offload-nothing-deleted"));
    } else if args.delete_copied {
        let mut candidates: Vec<&PathBuf> = report
            .copied
            .iter()
            .chain(&report.already_there)
            .map(|(source, _)| source)
            .collect();
        let mut failed = offload::delete_sources(&report);
        if args.delete_left {
            // Seulement les JPEG dont le RAW est copié : les autres restent, sans erreur.
            candidates.extend(&report.left);
            failed.extend(offload::delete_left(&report));
        }
        let deleted = candidates.iter().filter(|file| !file.exists()).count();
        println!("{}", t!("cli-deleted", n = deleted));
        for (file, e) in &failed {
            eprintln!("{}\t{} : {e}", t!("cli-not-deleted"), file.display());
        }
    }
    // Arrêté faute de place : la carte garde ce qui reste à copier, on ne l'éjecte pas.
    if args.eject && !report.out_of_space {
        match tri::places::eject(card, &settings.places) {
            Ok(()) => println!("{}", t!("cli-ejected")),
            Err(e) => eprintln!("{}", t!("cli-eject-failed", error = e)),
        }
    }
    if let Some(work) = work {
        follow_previews(settings, work, &copies)?;
    }
    if report.out_of_space {
        Err(t!("cli-offload-stopped-full").into())
    } else if report.errors.is_empty() {
        Ok(())
    } else {
        Err(t!("cli-some-not-copied").into())
    }
}

/// Exposition de chaque image : marge avant saturation (IL), pixels saturés et bouchés
/// (canal le plus touché), durée du calcul.
fn exposure(settings: &EngineSettings, files: &[tri::media::MediaFile]) -> AnyResult<()> {
    let s = &settings.exposure;
    println!("{}", t!("cli-exposure-header"));
    for file in files {
        let start = Instant::now();
        let result = match file.kind {
            MediaKind::Raw => {
                tri::exposure::Exposure::from_raw(&file.path, s).map_err(|e| e.to_string())
            }
            MediaKind::Flat => tri::flat::decode_deep(&file.path)
                .map(|b| tri::exposure::Exposure::from_deep(&b, s))
                .map_err(|e| e.to_string()),
        };
        let name = file.path.file_name().unwrap_or_default().to_string_lossy();
        match result {
            Ok(e) => {
                let source = match e.source {
                    tri::exposure::Source::Raw { bits, black, white } => {
                        t!(
                            "cli-exposure-raw-source",
                            bits = bits,
                            black = black,
                            white = white
                        )
                    }
                    tri::exposure::Source::Flat { bits } => format!("{bits} bits"),
                };
                println!(
                    "{name}\t{source}\t{:.2}\t{:.3} %\t{:.3} %\t{:.0} ms",
                    e.headroom_ev(),
                    e.over_fraction() * 100.0,
                    e.under_fraction() * 100.0,
                    start.elapsed().as_secs_f64() * 1000.0
                );
            }
            Err(e) => eprintln!("{name}\t{}", t!("cli-error-detail", error = e)),
        }
    }
    Ok(())
}

/// Palette de couleurs de chaque image (#492), tirée de la source `kind`, calculée et
/// rangée dans le cache comme dans l'interface : chaque couleur `#rrggbb` et sa part. Les
/// rendus finis : seulement ceux déjà faits par l'interface (pas de logiciel lancé ici).
/// Avec `query` (« contient ces couleurs ») : ensuite, les images qui les contiennent
/// toutes, celles qui répondent le mieux d'abord, avec leur coût et la part de chaque
/// couleur.
fn palettes(
    settings: &EngineSettings,
    files: &[tri::media::MediaFile],
    kind: tri::palette::SourceKind,
    query: Option<&tri::palette::ColourQuery>,
    posterize: Option<(usize, PathBuf, bool)>,
    perceived: bool,
) -> AnyResult<()> {
    let mut found: Vec<(String, tri::palette::Palette)> = Vec::new();
    use tri::scheduler::Producer;
    let cache = settings.open_cache()?;
    let preview = settings.preview(None);
    let producer = CachedPreviews {
        cache: cache.clone(),
        settings: preview,
        developers: tri::develop::Developers::none().into(),
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    println!("{}", t!("cli-palette-header", source = kind.id()));
    let mut done = 0;
    for file in files {
        let name = file.path.file_name().unwrap_or_default().to_string_lossy();
        let Some(source) = kind.source_for(file) else {
            continue;
        };
        let start = Instant::now();
        let level = tri::cache::Level::Palette(source);
        let read = producer
            .produce(file, level, &cancel)
            .map_err(|e| format!("{e:?}"))
            .and_then(|()| {
                tri::preview::palette(&cache, file, source, &preview).ok_or_else(|| "?".to_string())
            });
        // En couleurs perçues : la palette perçue rangée avec elle.
        let read = read.map(|p| p.view(perceived).clone());
        match read {
            Ok(p) => {
                // Vue par palette (#492) : l'image d'où vient la palette, en K couleurs,
                // écrite en sRGB (`NOM-pK.jpg`).
                if let Some((k, to, perceived)) = &posterize
                    && let Ok(key) =
                        tri::preview::key(file, tri::preview::palette_input(source), &preview)
                    && let Some(image) = cache.get(&key)
                {
                    let (out, swatches) =
                        tri::palette::posterize_with(&image, *k, &settings.palette, *perceived);
                    let srgb: std::collections::HashMap<[u8; 3], [u8; 3]> =
                        swatches.iter().map(|s| (s.working(), s.srgb())).collect();
                    let mut out = out;
                    for px in out.data.as_chunks_mut::<3>().0 {
                        if let Some(c) = srgb.get(px) {
                            *px = *c;
                        }
                    }
                    let stem = file.path.file_stem().unwrap_or_default().to_string_lossy();
                    let suffix = if *perceived { "v" } else { "" };
                    let path = to.join(format!("{stem}-p{k}{suffix}.jpg"));
                    let bytes = tri::jpeg::encode(&out, 92, tri::jpeg::Chroma::Full)?;
                    std::fs::create_dir_all(to)?;
                    std::fs::write(&path, bytes)?;
                }
                if query.is_some() {
                    found.push((name.to_string(), p.clone()));
                }
                let colours: Vec<String> = p
                    .swatches
                    .iter()
                    .map(|s| {
                        let [r, g, b] = s.srgb();
                        format!("#{r:02x}{g:02x}{b:02x} {:.0} %", s.share * 100.0)
                    })
                    .collect();
                println!(
                    "{name}\t{}\t{:.0} ms",
                    colours.join("  "),
                    start.elapsed().as_secs_f64() * 1000.0
                );
                done += 1;
            }
            Err(e) => eprintln!("{name}\t{}", t!("cli-error-detail", error = e)),
        }
    }
    println!("{}", t!("cli-palette-summary", n = done));
    if let Some(q) = query {
        let s = &settings.palette;
        let mut ranked: Vec<(f32, String, Vec<f32>)> = found
            .into_iter()
            .filter_map(|(name, p)| {
                let cost = p.colours_cost(q, s, s.colour_coverage)?;
                let shares = q
                    .colours
                    .iter()
                    .map(|&c| p.share_near(c, q.radius, s))
                    .collect();
                Some((cost, name, shares))
            })
            .collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{}", t!("cli-colours-header", n = ranked.len()));
        for (cost, name, shares) in ranked {
            let shares: Vec<String> = shares
                .iter()
                .map(|s| format!("{:.1} %", s * 100.0))
                .collect();
            println!("{name}\t{cost:.3}\t{}", shares.join("  "));
        }
    }
    Ok(())
}

/// Calculs choisis sur le dossier `dir` (#555), l'un après l'autre : ce qui est en cache
/// est sauté, sauf avec `recreate` (effacé d'abord). Rendus des logiciels de
/// développement : ceux des logiciels installés.
fn compute(
    settings: &EngineSettings,
    dir: &Path,
    files: &[tri::media::MediaFile],
    kinds: &[tri::compute::Kind],
    recreate: bool,
) -> AnyResult<()> {
    let cache = settings.open_cache()?;
    let producer = CachedPreviews {
        cache: cache.clone(),
        settings: settings.preview(None),
        developers: tri::develop::Developers::find(
            &settings.develop,
            &cache.root().join("develop"),
            settings.develop.high_quality,
        )
        .into(),
    };
    // Palettes notées dans l'index de recherche de tous les dossiers (#561).
    let index = kinds
        .iter()
        .any(|k| matches!(k, tri::compute::Kind::Palette(_)));
    if index && let Some(data) = settings.data_dir() {
        let db = data.join("index.sqlite");
        if let Err(e) = tri::index::start(
            &db,
            cache.clone(),
            producer.settings,
            settings.index.clone(),
        ) {
            eprintln!("{}", t!("cli-error-detail", error = e.to_string()));
        }
    }
    let cancel = std::sync::atomic::AtomicBool::new(false);
    for &kind in kinds {
        if recreate {
            tri::compute::clear(&cache, dir, kind)?;
        }
        let start = Instant::now();
        let id = kind.id();
        let step = |done: usize, total: usize| {
            eprint!("\r{id} : {done}/{total}");
        };
        let s = tri::compute::run(files, kind, &producer, &cancel, &step);
        eprintln!();
        println!(
            "{}",
            t!(
                "cli-compute-summary",
                kind = id.as_str(),
                computed = s.computed,
                cached = s.cached,
                failed = s.failed,
                seconds = format!("{:.1}", start.elapsed().as_secs_f64())
            )
        );
        if let Some(e) = s.error {
            eprintln!("{}", t!("cli-error-detail", error = e));
        }
    }
    tri::index::flush(Duration::from_secs(60));
    Ok(())
}

/// Score de netteté de chaque image, rapporté à la médiane du dossier ; les photos jugées
/// floues sont signalées (voir `tri::sharpness`).
fn sharpness(settings: &EngineSettings, files: &[tri::media::MediaFile]) -> AnyResult<()> {
    let preview = settings.preview(None);
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut scores = Vec::new();
    for file in files {
        let start = Instant::now();
        let name = file.path.file_name().unwrap_or_default().to_string_lossy();
        match tri::preview::compute_sharpness(file, &preview, &cancel) {
            Ok(s) => scores.push((name.into_owned(), s.value, start.elapsed())),
            Err(e) => eprintln!("{name}\t{}", t!("cli-error-detail", error = e.to_string())),
        }
    }
    let ordered: Vec<(PathBuf, Option<f32>)> = scores
        .iter()
        .map(|(name, value, _)| (PathBuf::from(name), Some(*value)))
        .collect();
    // Piles d'images semblables (comme dans l'interface) : la netteté s'y juge.
    let by_name: std::collections::HashMap<String, &tri::media::MediaFile> = files
        .iter()
        .map(|f| {
            (
                f.path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                f,
            )
        })
        .collect();
    let signatures: Vec<Option<tri::similarity::Signature>> = scores
        .iter()
        .map(|(name, _, _)| tri::preview::compute_signature(by_name[name], &preview, &cancel).ok())
        .collect();
    let refs: Vec<Option<&tri::similarity::Signature>> =
        signatures.iter().map(Option::as_ref).collect();
    let sim = &settings.similarity;
    let links = tri::similarity::distances(&refs, sim.shape_weight);
    let groups = if settings.analysis().stacks.is_on() {
        tri::similarity::group(&links, settings.sharpness.group_threshold, sim.max_gap_s)
    } else {
        Vec::new()
    };
    let judgements = tri::sharpness::judge_in_groups(&ordered, &groups, &settings.sharpness);
    let ratio = |r: Option<f32>| r.map_or("-".to_string(), |r| format!("{r:.2}"));
    println!("{}", t!("cli-sharpness-header"));
    for (name, value, elapsed) in &scores {
        let j = judgements[&PathBuf::from(name)];
        println!(
            "{name}\t{:.1}\t{}\t{}\t{}\t{}\t{:.0} ms",
            value,
            ratio(j.folder_ratio),
            ratio(j.neighbour_ratio),
            ratio(j.group_ratio),
            if j.blurry {
                t!("cli-sharpness-blurry")
            } else {
                String::new()
            },
            elapsed.as_secs_f64() * 1000.0
        );
    }
    let median = tri::sharpness::median(scores.iter().map(|s| s.1)).unwrap_or(0.0);
    let s = &settings.sharpness;
    println!(
        "{}",
        t!(
            "cli-sharpness-summary",
            n = scores.len(),
            median = format!("{median:.1}"),
            blurry = judgements.values().filter(|j| j.blurry).count(),
            ratio = format!("{}", s.blur_ratio),
            neighbours = s.neighbours,
            neighbour_ratio = format!("{}", s.neighbour_ratio)
        )
    );
    Ok(())
}

/// Regroupement des images semblables : distance et écart de temps entre voisines, puis
/// les groupes au seuil `threshold` (sinon le centre calculé d'après le dossier,
/// `similarity::suggested_threshold`), pour le calibrer
/// (voir `tri::similarity`).
fn similarity_groups(
    settings: &EngineSettings,
    files: &[tri::media::MediaFile],
    threshold: Option<f32>,
) -> AnyResult<()> {
    let preview = settings.preview(None);
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let s = &settings.similarity;
    let start = Instant::now();
    let signatures: Vec<Option<tri::similarity::Signature>> = files
        .iter()
        .map(|f| tri::preview::compute_signature(f, &preview, &cancel).ok())
        .collect();
    let elapsed = start.elapsed();
    let refs: Vec<Option<&tri::similarity::Signature>> =
        signatures.iter().map(Option::as_ref).collect();
    let links = tri::similarity::distances(&refs, s.shape_weight);
    // Centre calculé sur le contenu seul ; les pauses ne font que couper davantage.
    let paused = tri::similarity::with_pauses(&links, s.pause_weight);
    let name = |i: usize| {
        files[i]
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    println!("{}", t!("cli-groups-header"));
    for (i, (link, with_pause)) in links.iter().zip(&paused).enumerate() {
        let (d, gap, p) = match (link, with_pause) {
            (Some(l), Some(p)) => (
                format!("{:.3}", l.distance),
                l.gap_s.map_or("-".into(), |g| format!("{g:.0}")),
                format!("{:.3}", p.distance),
            ),
            _ => ("-".into(), "-".into(), "-".into()),
        };
        println!("{}	{}	{d}	{gap}	{p}", name(i), name(i + 1));
    }
    let threshold = threshold.unwrap_or_else(|| tri::similarity::suggested_threshold(&links, s));
    let groups = tri::similarity::group(&paused, threshold, s.max_gap_s);
    for g in &groups {
        let names: Vec<String> = g.clone().map(name).collect();
        println!("[{}] {}", g.len(), names.join(" "));
    }
    println!(
        "{}",
        t!(
            "cli-groups-summary",
            n = files.len(),
            groups = groups.len(),
            threshold = format!("{threshold}"),
            ms = format!(
                "{:.0}",
                elapsed.as_secs_f64() * 1000.0 / files.len().max(1) as f64
            )
        )
    );
    Ok(())
}

/// Conversion des sidecars vers la convention `target`, avec bilan.
fn convert_xmp(
    files: &[tri::media::MediaFile],
    target: Convention,
    dry_run: bool,
) -> AnyResult<()> {
    let report = xmp::convert(files.iter().map(|f| f.path.as_path()), target, dry_run);
    let mode = if dry_run { "dry-run" } else { "write" };
    for path in &report.written {
        println!("{}\t{}", t!("cli-xmp-written", mode = mode), path.display());
    }
    for image in &report.conflicts {
        println!(
            "{}",
            t!("cli-xmp-conflict", image = image.display().to_string())
        );
    }
    for (image, error) in &report.errors {
        eprintln!("{}\t{} : {error}", t!("cli-error"), image.display());
    }
    println!(
        "{}",
        t!(
            "cli-xmp-summary",
            n = files.len(),
            written = report.written.len(),
            mode = mode,
            unchanged = report.unchanged,
            conflicts = report.conflicts.len(),
            errors = report.errors.len()
        )
    );
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(t!("cli-xmp-some-failed").into())
    }
}

/// `--embed-notes` : inscrit les notes dans les images elles-mêmes ; `--import-notes`
/// (`import`) : les recopie des images dans les sidecars (voir `tri::embedded`). Les RAW
/// et autres formats sans notes sont passés.
fn embed_notes(
    settings: &EngineSettings,
    files: &[tri::media::MediaFile],
    dry_run: bool,
    import: bool,
) -> AnyResult<()> {
    note_engines(settings)?;
    let mut book = tri::notes::NoteBook::load_files(files, settings.xmp.sidecar);
    let images: Vec<PathBuf> = files
        .iter()
        .map(|f| f.path.clone())
        .filter(|p| tri::embedded::supports(p) && tri::developments::get(p).is_none())
        .collect();
    let report = if import {
        book.import(&images, dry_run)
    } else {
        book.embed(&images, dry_run)
    };
    let prefix = if import { "cli-import" } else { "cli-embed" };
    let mode = if dry_run { "dry-run" } else { "write" };
    let mut errors = 0;
    let mut written = 0;
    for (image, result) in &report {
        match result {
            Ok(true) => {
                written += 1;
                println!(
                    "{}\t{}",
                    t!(&format!("{prefix}-written"), mode = mode),
                    image.display()
                );
            }
            Ok(false) => {}
            Err(error) => {
                errors += 1;
                eprintln!("{}\t{} : {error}", t!("cli-error"), image.display());
            }
        }
    }
    println!(
        "{}",
        t!(
            &format!("{prefix}-summary"),
            n = images.len(),
            written = written,
            mode = mode,
            unchanged = report.len() - written - errors,
            skipped = files.len() - images.len(),
            errors = errors
        )
    );
    if errors == 0 {
        Ok(())
    } else {
        Err(t!(&format!("{prefix}-some-failed")).into())
    }
}

/// Logiciels de développement installés et actifs ; ceux qui ne le sont pas sont retenus
/// comme inactifs : leurs sidecars ne comptent pas dans les notes (12/12/2026, Greycard
/// désinstallé ; [`tri::sidecars::set_inactive`]). À appeler avant de lire des notes.
fn note_engines(settings: &EngineSettings) -> AnyResult<Vec<tri::develop::Engine>> {
    let cache = settings.open_cache()?;
    let installed = tri::develop::Developers::find(
        &settings.develop,
        &cache.root().join("develop"),
        settings.develop.high_quality,
    )
    .engines();
    tri::sidecars::set_inactive(
        tri::develop::Engine::ALL
            .into_iter()
            .filter(|e| !installed.contains(e))
            .collect(),
    );
    Ok(installed)
}

/// `--sync-notes` : synchronise les notes de `dir` et de `other`, deux copies du même
/// dossier (voir `tri::sync_notes`) ; `--dry-run` : annonce seulement.
fn sync_notes(settings: &EngineSettings, dir: &Path, other: &Path, args: &Args) -> AnyResult<()> {
    use tri::sync_notes::{Mode, Sync};
    let installed = note_engines(settings)?;
    let data = settings.data_dir();
    let mut sync = Sync::open(
        dir,
        other,
        args.depth.unwrap_or(1),
        settings.xmp.sidecar,
        data.as_deref(),
    )?;
    sync.configure(settings, &installed);
    let what = args.sync_what.unwrap_or_default();
    if what.developments {
        sync.scan_developments(&std::sync::atomic::AtomicBool::new(false));
    }
    let plan = sync.plan(args.trust.unwrap_or(Mode::Merge), what);
    for change in &plan.changes {
        let side = match (change.here, change.there) {
            (true, true) => "cli-sync-both",
            (true, false) => "cli-sync-here",
            _ => "cli-sync-there",
        };
        println!("{}\t{}", t!(side), change.name);
    }
    for clash in &plan.clashes {
        println!("{}\t{}", t!("cli-sync-clash"), clash.name);
    }
    for d in &plan.developments {
        let side = match d.to_here {
            true => "cli-sync-dev-here",
            false => "cli-sync-dev-there",
        };
        println!("{}\t{}", t!(side), d.name);
        if d.older {
            println!("{}\t{}", t!("cli-sync-dev-older"), d.name);
        }
    }
    for name in &plan.dev_clashes {
        println!("{}\t{name}", t!("cli-sync-dev-clash"));
    }
    for name in &plan.dev_left {
        println!("{}\t{name}", t!("cli-sync-dev-left"));
    }
    for name in plan.only_here.iter().chain(&plan.only_there) {
        println!("{}\t{name}", t!("cli-sync-missing"));
    }
    for name in &plan.different {
        println!("{}\t{name}", t!("cli-sync-different"));
    }
    println!(
        "{}",
        t!(
            "cli-sync-summary",
            matched = plan.matched,
            here = plan.here(),
            there = plan.there(),
            clashes = plan.clashes.len(),
            missing = plan.only_here.len() + plan.only_there.len() + plan.different.len()
        )
    );
    if what.developments {
        println!(
            "{}",
            t!(
                "cli-sync-dev-summary",
                here = plan.dev_here(),
                there = plan.dev_there(),
                clashes = plan.dev_clashes.len(),
                left = plan.dev_left.len(),
                same = plan.dev_same
            )
        );
    }
    if args.dry_run {
        return Ok(());
    }
    let report = sync.apply(
        &plan,
        &settings.sync,
        &std::sync::atomic::AtomicBool::new(false),
        &|_, _| {},
    );
    for (name, error) in &report.errors {
        eprintln!("{}\t{name} : {error}", t!("cli-error"));
    }
    if let Some(backup) = &report.backup {
        println!(
            "{}",
            t!("cli-sync-backup", path = backup.display().to_string())
        );
    }
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(t!("cli-sync-some-failed").into())
    }
}

/// `--conflicts` : images dont les sources de notes se contredisent (chaque source et ses
/// notes), et fusions faites à la lecture (voir `tri::reconcile`).
fn conflicts(settings: &EngineSettings, files: &[tri::media::MediaFile]) -> AnyResult<()> {
    note_engines(settings)?;
    let mut book = tri::notes::NoteBook::load_files(files, settings.xmp.sidecar);
    for (image, from) in book.take_merged() {
        println!(
            "{}\t{}\t{}",
            t!("cli-merged"),
            image.display(),
            from.join(", ")
        );
    }
    let conflicts: Vec<PathBuf> = book.conflicts().iter().map(|p| p.to_path_buf()).collect();
    for image in &conflicts {
        let Some(conflict) = book.conflict(image) else {
            continue;
        };
        let fields: Vec<String> = conflict.fields.iter().map(|f| field_name(*f)).collect();
        println!(
            "{}\t{}\t{}",
            t!("cli-conflict"),
            image.display(),
            fields.join(", ")
        );
        if let Some(before) = &conflict.before {
            println!("\t{}\t{}", t!("cli-conflict-before"), notes_text(before));
        }
        for (source, notes) in &conflict.sources {
            println!("\t{source}\t{}", notes_text(notes));
        }
    }
    println!(
        "{}",
        t!(
            "cli-conflicts-summary",
            n = files.len(),
            conflicts = conflicts.len()
        )
    );
    Ok(())
}

/// Nom d'un champ des notes.
fn field_name(field: tri::reconcile::Field) -> String {
    match field {
        tri::reconcile::Field::Stars => t!("cli-field-stars"),
        tri::reconcile::Field::Flag => t!("cli-field-flag"),
        tri::reconcile::Field::Colors => t!("cli-field-colors"),
    }
}

/// Notes en une ligne : étoiles, drapeau, couleurs.
fn notes_text(notes: &tri::xmp::Notes) -> String {
    let mut parts = vec![format!("{}★", notes.stars)];
    match notes.flag {
        tri::xmp::Flag::Accepted => parts.push(t!("cli-flag-accepted")),
        tri::xmp::Flag::Rejected => parts.push(t!("cli-flag-rejected")),
        tri::xmp::Flag::None => {}
    }
    parts.extend(notes.colors.iter().map(|c| c.id().to_string()));
    parts.join(" ")
}

/// `--sidecars <format|all>` : crée les sidecars manquants des photos notées, pour
/// garder leurs notes dans un logiciel (voir `tri::sidecars`).
fn generate_sidecars(
    settings: &EngineSettings,
    files: &[tri::media::MediaFile],
    formats: &[&'static dyn tri::sidecars::Format],
    dry_run: bool,
    rewrite: bool,
) -> AnyResult<()> {
    note_engines(settings)?;
    let mut book = tri::notes::NoteBook::load_files(files, settings.xmp.sidecar);
    let images: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
    let report = book.generate(&images, formats, dry_run, rewrite);
    let mode = if dry_run { "dry-run" } else { "write" };
    for path in &report.created {
        println!("{}\t{}", t!("cli-xmp-written", mode = mode), path.display());
    }
    for path in &report.rewritten {
        println!(
            "{}\t{}",
            t!("cli-sidecar-rewritten", mode = mode),
            path.display()
        );
    }
    for (image, error) in &report.errors {
        eprintln!("{}\t{} : {error}", t!("cli-error"), image.display());
    }
    println!(
        "{}",
        t!(
            "cli-sidecars-summary",
            n = images.len(),
            created = report.created.len(),
            rewritten = report.rewritten.len(),
            mode = mode,
            unchanged = report.unchanged,
            skipped = report.skipped,
            errors = report.errors.len()
        )
    );
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(t!("cli-xmp-some-failed").into())
    }
}

/// `--remove-sidecars <logiciel>` (#659) : supprime les sidecars de notes seules d'un
/// logiciel dont on ne se sert plus, et ses développements avec `--developments` ; jamais
/// le XMP d'une photo, ni un sidecar de notes qui dit plus que lui (`tri::sidecars::
/// EngineSidecars`). À la corbeille selon `[files] trash`.
fn remove_sidecars(
    settings: &EngineSettings,
    files: &[tri::media::MediaFile],
    engine: tri::develop::Engine,
    developments: bool,
    dry_run: bool,
) -> AnyResult<()> {
    let photos: Vec<PathBuf> = files
        .iter()
        .map(|f| f.path.clone())
        .filter(|p| !tri::media::is_development(p))
        .collect();
    let found = tri::sidecars::EngineSidecars::find(engine, &photos);
    let plan = found.plan(developments);
    let mode = if dry_run { "dry-run" } else { "write" };
    for path in plan.group.files() {
        println!(
            "{}\t{}",
            t!("cli-sidecar-removed", mode = mode),
            path.display()
        );
    }
    for rewrite in &plan.stripped {
        println!(
            "{}\t{}",
            t!("cli-sidecar-stripped", mode = mode),
            rewrite.sidecar.display()
        );
    }
    for path in &found.kept {
        println!("{}\t{}", t!("cli-sidecar-kept"), path.display());
    }
    println!(
        "{}",
        t!(
            "cli-remove-sidecars-summary",
            removed = plan.count(),
            mode = mode,
            kept = found.kept.len(),
            developments = if developments {
                0
            } else {
                found.developments.len()
            }
        )
    );
    if !dry_run {
        tri::files::delete_plan(&plan, settings.files.trash, |_, _| {})?;
    }
    Ok(())
}

/// `--stars`, `--color`, `--flag` (issue n° 275) : note les images données (ou lues sur
/// l'entrée standard, une par ligne), comme l'interface : la paire RAW+JPEG et les
/// développements principaux suivent, les sidecars créés sont ceux des logiciels
/// installés (`[sidecars]`), une image en conflit de notes est refusée. Une ligne par
/// image notée, erreurs sur la sortie d'erreur.
fn rate(settings: &EngineSettings, args: &Args) -> AnyResult<()> {
    let mut given: Vec<PathBuf> = args
        .dir
        .iter()
        .cloned()
        .chain(args.rest.iter().map(PathBuf::from))
        .collect();
    if given.is_empty() {
        let stdin = std::io::stdin();
        if stdin.is_terminal() {
            return Err(usage().into());
        }
        for line in stdin.lines() {
            let line = line?;
            if !line.trim().is_empty() {
                given.push(line.trim().into());
            }
        }
    }
    let multiple = settings.xmp.multiple_colors;
    if let Some(colors) = &args.notes.colors
        && colors.added() > 1
        && !multiple
    {
        return Err(t!("cli-rate-one-color").into());
    }
    // Chemins absolus : le dossier de chaque image, pour y trouver sa paire.
    let mut images = Vec::new();
    let mut errors = 0;
    for path in given {
        let path = std::path::absolute(&path).unwrap_or(path);
        if path.is_file() && tri::media::kind_of(&path).is_some() {
            images.push(path);
        } else {
            errors += 1;
            eprintln!(
                "{}\t{} : {}",
                t!("cli-error"),
                path.display(),
                t!("cli-rate-not-an-image")
            );
        }
    }
    let mut dirs: Vec<PathBuf> = images
        .iter()
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect();
    dirs.sort();
    dirs.dedup();
    let mut files = Vec::new();
    for dir in &dirs {
        files.extend(scan(dir, 1)?);
    }
    // Les mêmes sidecars que l'interface : ceux des logiciels installés et du dossier,
    // et les notes inscrites dans les images selon `[xmp] embed`.
    let installed = note_engines(settings)?;
    let mut book = tri::notes::NoteBook::load_files(&files, settings.xmp.sidecar);
    let creates = settings
        .sidecars
        .creates(&installed, |f| book.has_format(f));
    book.set_creates(creates);
    let outside = if settings.xmp.embed == tri::embedded::Auto::Internal {
        tri::places::outside_roots(&settings.places)
    } else {
        Vec::new()
    };
    book.set_embed(settings.xmp.embed, outside);

    // Chemins affichés relatifs au dossier courant quand ils y sont.
    let cwd = std::env::current_dir().unwrap_or_default();
    let shown = |p: &Path| p.strip_prefix(&cwd).unwrap_or(p).display().to_string();
    let mode = if args.dry_run { "dry-run" } else { "write" };
    let mut rated = 0;
    let mut unchanged = 0;
    // Une paire, une photo et ses développements principaux : notés une seule fois.
    let mut done: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    for image in &images {
        if done.contains(image) {
            continue;
        }
        let shared = book.shared(image);
        done.extend(shared.iter().cloned());
        let changed: Vec<PathBuf> = if args.dry_run {
            if book.conflict(image).is_some() {
                errors += 1;
                eprintln!(
                    "{}\t{} : {}",
                    t!("cli-error"),
                    shown(image),
                    t!("notes-conflict")
                );
                continue;
            }
            let mut notes = book.notes(image).clone();
            args.notes.apply(&mut notes, multiple);
            shared
                .into_iter()
                .filter(|p| *book.notes(p) != notes || book.sidecars(p).is_empty())
                .collect()
        } else {
            match book.edit(image, |n| args.notes.apply(n, multiple)) {
                Ok(changed) => changed,
                Err(e) => {
                    errors += 1;
                    eprintln!("{}\t{e}", t!("cli-error"));
                    continue;
                }
            }
        };
        if changed.is_empty() {
            unchanged += 1;
        }
        for path in &changed {
            rated += 1;
            let sidecars: Vec<String> = book.sidecars(path).iter().map(|s| shown(s)).collect();
            println!(
                "{}\t{}\t{}",
                t!("cli-rate-written", mode = mode),
                shown(path),
                sidecars.join(", ")
            );
        }
    }
    println!(
        "{}",
        t!(
            "cli-rate-summary",
            rated = rated,
            mode = mode,
            unchanged = unchanged,
            errors = errors
        )
    );
    if errors == 0 {
        Ok(())
    } else {
        Err(t!("cli-rate-some-failed").into())
    }
}

/// `--rename`, `--delete`, `--reveal`, `--edit` : voir `tri::files`.
fn file_action(settings: &EngineSettings, args: &Args, action: FileAction) -> AnyResult<()> {
    let s = &settings.files;
    let first = args.dir.clone().ok_or_else(usage)?;
    match action {
        FileAction::Rename => {
            let [name] = args.rest.as_slice() else {
                return Err(usage().into());
            };
            let plan = tri::files::plan_rename(&first, name, s)?;
            for (from, to) in &plan.moves {
                println!("{} → {}", from.display(), to.display());
            }
            for (from, to) in &plan.copies {
                println!(
                    "{} → {} {}",
                    from.display(),
                    to.display(),
                    t!("cli-rename-shared-copy")
                );
            }
            if !args.dry_run {
                tri::files::rename(&plan)?;
            }
        }
        FileAction::Delete => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            let plan = tri::files::plan_delete(&images, s);
            let trash = s.trash && !args.permanent;
            for rewrite in &plan.stripped {
                println!(
                    "{} {}",
                    t!("cli-delete-stripped"),
                    rewrite.sidecar.display()
                );
            }
            for file in plan.group.files() {
                let what = if trash {
                    t!("cli-delete-trash")
                } else {
                    t!("cli-delete-permanent")
                };
                println!("{what} {}", file.display());
            }
            for file in &plan.group.shared {
                println!("{} {}", t!("cli-delete-kept"), file.display());
            }
            if !args.dry_run {
                tri::files::delete_plan(&plan, trash, |_, _| {})?;
            }
        }
        FileAction::Copy | FileAction::Move => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            let dest = args.to.clone().ok_or_else(usage)?;
            let mode = if action == FileAction::Copy {
                tri::files::TransferMode::Copy
            } else {
                tri::files::TransferMode::Move
            };
            // Les aperçus déjà calculés suivent les images (#508).
            let carry = |files: &[(PathBuf, PathBuf)]| -> AnyResult<()> {
                if s.carry_cache && !args.no_cache {
                    let cache = settings.open_cache()?;
                    let copy = mode == tri::files::TransferMode::Copy;
                    tri::preview::carry(&cache, &settings.preview(None), files, copy);
                }
                Ok(())
            };
            // Un dossier seul : copié ou déplacé en entier, sous-dossiers compris.
            if let [dir] = images.as_slice()
                && dir.is_dir()
            {
                let plan = tri::files::plan_transfer_dir(dir, &dest, mode)?;
                println!("{} → {}", plan.from.display(), plan.to.display());
                if !args.dry_run {
                    tri::files::transfer_dir(&plan, |done, total| {
                        eprint!("\r{done}/{total}");
                    })?;
                    eprintln!();
                    carry(&plan.files)?;
                }
                return Ok(());
            }
            let plan = tri::files::plan_transfer(&images, &dest, mode, s)?;
            for (from, to) in &plan.files {
                println!("{} → {}", from.display(), to.display());
            }
            for (from, to) in &plan.shared {
                println!(
                    "{} → {} {}",
                    from.display(),
                    to.display(),
                    t!("cli-rename-shared-copy")
                );
            }
            if !args.dry_run {
                tri::files::transfer(&plan, |done, total| {
                    eprint!("\r{done}/{total}");
                })?;
                eprintln!();
                let files: Vec<_> = plan.files.iter().chain(&plan.shared).cloned().collect();
                carry(&files)?;
            }
        }
        FileAction::Iptc => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            iptc(settings, args, &images)?;
        }
        FileAction::Export => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            export(settings, args, &images)?;
        }
        FileAction::Adjust => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            adjust(settings, args, &images)?;
        }
        FileAction::Reveal => tri::files::reveal(&first)?,
        FileAction::Edit => {
            let images: Vec<PathBuf> = std::iter::once(first)
                .chain(args.rest.iter().map(PathBuf::from))
                .collect();
            tri::files::open_with(&s.editor, &images)?;
        }
    }
    if args.dry_run {
        println!("{}", t!("cli-dry-run"));
    }
    Ok(())
}

/// Côté long des images de mesure de `--adjust` : une petite image suffit.
const ADJUST_MEASURE_SIDE: u32 = 800;

/// `--adjust` (issue n° 137) : la première image est la référence, réglée par les
/// options ; les suivantes reçoivent ses réglages (corrections harmonisées, décalage
/// créatif et noir et blanc copiés). Écrit `<nom>-adjusted.jpg` dans `--to` et affiche le
/// rapport de chaque image. RAW : rendu LibRaw (exposition sur les données du capteur),
/// ou JPEG boîtier avec `--embedded` (approximation).
fn adjust(settings: &EngineSettings, args: &Args, images: &[PathBuf]) -> AnyResult<()> {
    use tri::adjust::{Adjust, Gains, Layers, Modes};
    let to = args.to.as_ref().ok_or_else(usage)?;
    let preview = settings.preview(None);
    let level = if args.embedded {
        Level::Embedded
    } else {
        Level::Standard
    };
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let files: Vec<tri::media::MediaFile> = images
        .iter()
        .map(|path| {
            tri::media::kind_of(path)
                .map(|kind| tri::media::MediaFile {
                    path: path.clone(),
                    kind,
                })
                .ok_or_else(|| t!("cli-adjust-not-an-image", path = path.display().to_string()))
        })
        .collect::<Result<_, _>>()?;
    // Courbe de l'image : celle de l'espace de travail, pour toutes (`tri::colour`).
    let transfer = |file: &tri::media::MediaFile| {
        tri::adjust::transfer_of(file.kind == tri::media::MediaKind::Raw, level)
    };
    // Un rendu LibRaw : l'exposition peut s'y faire sur les données du capteur.
    let rendered = |file: &tri::media::MediaFile| {
        file.kind == tri::media::MediaKind::Raw && level == Level::Standard
    };
    let base = |file: &tri::media::MediaFile| -> AnyResult<tri::adjust::Base> {
        Ok(tri::adjust::Base {
            bitmap: tri::preview::compute(file, level, &preview, &cancel)?.fit(ADJUST_MEASURE_SIDE),
            transfer: transfer(file),
        })
    };
    let a = &args.adjust;
    let reference_base = base(&files[0])?;
    let mut reference = Layers {
        correction: Adjust {
            exposure: a.ev,
            gains: Gains::NONE,
            ..Adjust::default()
        },
        creative: Some(Adjust {
            exposure: a.creative_ev,
            gains: Gains::from_warmth_tint(a.warmth, a.tint),
            contrast: a.contrast,
            saturation: a.saturation,
        })
        .filter(|c| !c.is_none()),
        mono: a.mono,
    };
    let shot = |file: &tri::media::MediaFile| tri::adjust::shot_white(&file.path, file.kind);
    match a.neutral {
        // `auto` : sur les pixels presque neutres ; une zone : sa moyenne.
        Some(None) => {
            reference.correction.gains =
                tri::adjust::auto_balance(&reference_base, &settings.adjust);
        }
        Some(zone) => {
            reference.correction.gains = tri::adjust::neutral(
                tri::adjust::measure(&reference_base.bitmap, reference_base.transfer, zone).cast,
            );
        }
        None => {}
    }
    if let Some(spec) = &a.kelvin {
        let (kelvin, tint) = parse_kelvin(spec, &settings.adjust)?;
        reference.correction.gains = tri::adjust::kelvin::gains(shot(&files[0]), kelvin, tint);
    }
    if a.auto_ev {
        reference.correction.exposure = tri::adjust::auto_exposure(
            &reference_base,
            reference.correction.gains,
            &settings.adjust,
        );
    }
    std::fs::create_dir_all(to)?;
    for (i, file) in files.iter().enumerate() {
        let layers = if i == 0 {
            reference
        } else {
            tri::adjust::apply_to(
                &reference,
                &reference_base,
                &Layers::default(),
                &base(file)?,
                Modes::default(),
            )
        };
        // Un RAW rendu par LibRaw : l'exposition sur les données du capteur, le reste sur
        // l'image ; sinon tout sur l'image.
        let total = layers.total();
        let in_libraw = rendered(file);
        let mut render = preview;
        let mut rest = total;
        if in_libraw {
            render.render.exposure = total.exposure;
            rest.exposure = render.render.exposure_rest();
        }
        let mut bitmap = tri::preview::compute(file, level, &render, &cancel)?;
        tri::adjust::apply_bitmap(&mut bitmap, transfer(file), rest, layers.mono);
        let stem = file
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let out = to.join(format!("{stem}-adjusted.jpg"));
        let jpeg = tri::jpeg::encode(&bitmap, 92, tri::jpeg::Chroma::Full)?;
        // L'image est dans l'espace de travail : son profil l'accompagne (`tri::colour`).
        let jpeg = tri::jpeg::with_icc(&jpeg, tri::colour::working_icc()).unwrap_or(jpeg);
        std::fs::write(&out, jpeg)?;
        let r = tri::adjust::report(&layers, shot(file));
        println!(
            "{}",
            t!(
                "cli-adjust-report",
                image = file.path.display().to_string(),
                exposure = format!("{:+.2}", r.exposure),
                correction = format!("{:+.2}", r.correction_exposure),
                creative = format!("{:+.2}", r.creative_exposure),
                kelvin = format!("{:.0}", r.kelvin.0),
                tint = format!("{:+.0}", r.kelvin.1),
                mixer = r.mixer.map_or_else(
                    || "-".to_string(),
                    |m| format!("{:.0}/{:.0}/{:.0}", m[0], m[1], m[2])
                ),
                out = out.display().to_string()
            )
        );
    }
    Ok(())
}

/// `--export` : voir `tri::export`.
fn export(settings: &EngineSettings, args: &Args, images: &[PathBuf]) -> AnyResult<()> {
    let id = args.export_profile.as_deref().unwrap_or_default();
    let profiles = &settings.export.profiles;
    let Some(profile) = profiles.get(id) else {
        let known: Vec<&str> = profiles.0.iter().map(|p| p.id.as_str()).collect();
        return Err(t!(
            "cli-export-unknown-profile",
            profile = id,
            known = known.join(", ")
        )
        .into());
    };
    profile.check()?;
    // Images rangées : RAW, images déjà développées (le JPEG d'une paire aussi, sauf
    // `--embedded`) ; le profil doit s'appliquer à tout (`applies_to`).
    let batch = tri::export::Batch::new(images, args.embedded);
    let kind = batch.kind(args.embedded);
    if !kind.allows(profile) {
        let key = if profile.applies_to == tri::export::AppliesTo::Flat {
            "cli-export-as-is-raw"
        } else {
            "cli-export-raw-only"
        };
        return Err(t!(key, profile = id).into());
    }
    let mut profile = profile.clone();
    if args.passthrough {
        profile.passthrough = true;
    }
    let profile = &profile;
    // `--to`, sinon le dossier du profil (relatif : à côté de chaque image).
    let folder = match &args.to {
        Some(to) => to.display().to_string(),
        None => profile.folder.clone(),
    };
    let sources: Vec<&PathBuf> = batch.raws.iter().chain(&batch.flats).collect();
    let dest = sources
        .first()
        .map(|first| tri::export::folder_for(&folder, first))
        .unwrap_or_default();
    let summary = format!(
        "{} {} bits, {}, {}",
        profile.format.extension(),
        profile.bits,
        if profile.color.is_empty() {
            "-"
        } else {
            profile.color.as_str()
        },
        profile.max_side
    );
    println!(
        "{}",
        t!(
            "cli-export-plan",
            profile = id,
            summary = summary,
            dest = dest.display().to_string()
        )
    );
    for image in &sources {
        println!("  {}", image.display());
    }
    if args.dry_run {
        return Ok(());
    }
    // `--name`, sinon le gabarit du préréglage ; le compteur `{n}` suit l'ordre donné.
    let name = args
        .name
        .clone()
        .unwrap_or_else(|| profile.file_name.clone());
    tri::export::check_name(&name).map_err(|e| format!("--name : {e}"))?;
    let order: Vec<PathBuf> = images.to_vec();
    let request = tri::export::Request::new(profile, &folder)
        .name(&name)
        .order(&order)
        .sharpening(settings.export.sharpening)
        .render(settings.render.options())
        .iptc(
            settings
                .iptc
                .set(&profile.metadata)
                .filter(|_| !profile.metadata.is_empty() && profile.metadata != tri::export::STRIP)
                .map(|(_, set)| set),
        );
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let progress = |done: usize, total: usize, path: &std::path::Path| {
        eprintln!("{done}/{total} {}", path.display());
    };
    // Les photos par darktable s'il est là (sauf `--libraw` / `--embedded`), sinon rendu
    // de base par LibRaw ; chaque développement par son logiciel (`Renderers`).
    let developers = !args.libraw && !args.embedded;
    let darktable = developers
        .then(|| tri::develop::find_darktable(&settings.develop.darktable))
        .flatten()
        .map(|cli| -> AnyResult<tri::develop::Darktable> {
            Ok(tri::develop::Darktable {
                cli,
                config_dir: settings.open_cache()?.root().join("darktable-export"),
                high_quality: settings.develop.export_high_quality,
                resources: settings.develop.darktable_resources.clone(),
            })
        })
        .transpose()?;
    let rapidraw = developers
        .then(|| tri::develop::find_rapidraw(&settings.develop.rapidraw))
        .flatten()
        .map(|cli| -> AnyResult<tri::develop::RapidRaw> {
            Ok(tri::develop::RapidRaw {
                cli,
                work_dir: settings.open_cache()?.root().join("rapidraw-export"),
            })
        })
        .transpose()?;
    // Greycard, pour ses développements (05/12/2026).
    let greycard = developers
        .then(|| tri::develop::find_greycard(&settings.develop.greycard))
        .flatten()
        .map(|cli| -> AnyResult<tri::develop::Greycard> {
            Ok(tri::develop::Greycard {
                cli,
                work_dir: settings.open_cache()?.root().join("greycard-export"),
            })
        })
        .transpose()?;
    // RawTherapee et ART, pour leurs développements (07/11/2026 : ils partaient comme leur
    // photo).
    let profile_tools = [
        (
            tri::develop::Engine::RawTherapee,
            &settings.develop.rawtherapee,
        ),
        (tri::develop::Engine::Art, &settings.develop.art),
    ]
    .into_iter()
    .filter(|_| developers)
    .filter_map(|(engine, setting)| {
        let cli = tri::develop::find_profile_cli(engine, setting)?;
        let work_dir = settings
            .open_cache()
            .ok()?
            .root()
            .join(format!("{}-export", engine.id()));
        Some(tri::develop::ProfileTool {
            engine,
            cli,
            work_dir,
        })
    })
    .collect::<Vec<_>>();
    let photos = match &darktable {
        Some(dt) => tri::export::Renderer::Darktable(dt),
        None => {
            if !args.embedded && !batch.raws.is_empty() {
                eprintln!("{}", t!("cli-export-libraw"));
            }
            tri::export::Renderer::Local(if args.embedded {
                tri::export::Local::Embedded
            } else {
                tri::export::Local::LibRaw
            })
        }
    };
    let renderers = profile_tools.iter().fold(
        tri::export::Renderers::new(photos)
            .darktable(darktable.as_ref())
            .rapidraw(rapidraw.as_ref())
            .greycard(greycard.as_ref()),
        |r, tool| r.profile_tool(Some(tool)),
    );
    let report = tri::export::run(
        &batch,
        renderers,
        &request,
        &settings.export.camera_suffix,
        &cancel,
        progress,
    )?;
    for (image, error) in &report.errors {
        eprintln!("{} : {error}", image.display());
    }
    println!("{}", t!("cli-export-done", n = report.written.len()));
    if report.passthrough > 0 {
        println!("{}", t!("cli-export-passthrough", n = report.passthrough));
    }
    if report.failed > 0 {
        return Err(t!("cli-export-failed", failed = report.failed).into());
    }
    Ok(())
}

/// `--iptc <jeu> <image>…` : pose les métadonnées de création du jeu (#277) ; un dossier :
/// toutes ses images.
fn iptc(settings: &EngineSettings, args: &Args, images: &[PathBuf]) -> AnyResult<()> {
    let id = args.iptc_set.clone().unwrap_or_default();
    let (id, set) = settings
        .iptc
        .set(&id)
        .ok_or_else(|| t!("cli-iptc-unknown", id = id.clone()))?;
    if set.is_empty() {
        return Err(t!("cli-iptc-empty", id = id.to_string()).into());
    }
    let mut files = Vec::new();
    for image in images {
        if image.is_dir() {
            files.extend(tri::media::scan(image, 1)?.into_iter().map(|f| f.path));
        } else {
            files.push(image.clone());
        }
    }
    let convention = settings.xmp.sidecar;
    let (mut changed, mut failed) = (0, 0);
    for file in &files {
        match tri::iptc::stamp(file, set, convention, args.dry_run) {
            Ok(true) => {
                changed += 1;
                println!("{}", file.display());
            }
            Ok(false) => {}
            Err(e) => {
                failed += 1;
                eprintln!("{} : {e}", file.display());
            }
        }
    }
    println!("{}", t!("cli-iptc-done", n = changed, total = files.len()));
    if failed > 0 {
        return Err(t!("cli-some-not-done", n = failed).into());
    }
    Ok(())
}

fn run() -> AnyResult<()> {
    // Langue du système pour les arguments et la lecture de la configuration, puis celle
    // qu'elle choisit.
    tri::i18n::set_language(tri::i18n::Language::system());
    let args = parse()?;
    let settings = settings(&args);
    tri::i18n::set_language(settings.i18n.language.resolve());
    tri::reconcile::set_data_dir(settings.data_dir());
    tri::places::set_cloud_folders(&settings.places);
    tri::xmp::set_rules(settings.xmp.rules());

    if args.help {
        print!("{}", tri::commands::help());
        return Ok(());
    }
    if let Some(level) = args.clear {
        let cache = settings.open_cache()?;
        if let Some(dir) = &args.dir {
            return clear_folders(&cache, dir, args.depth.unwrap_or(1), level);
        }
        cache.clear(level)?;
        println!(
            "{}",
            t!(
                "cli-cache-cleared",
                level = level.map_or(t!("cli-cache-all"), |l| format!("{l:?}"))
            )
        );
        return print_usage(&cache);
    }
    if args.usage {
        return print_usage(&settings.open_cache()?);
    }
    if args.purge {
        return purge(&settings, args.dry_run);
    }
    if let Some(on) = args.keep_cache {
        let dir = args.dir.as_ref().ok_or_else(usage)?;
        let cache = settings.open_cache()?;
        let moved = if on {
            cache.use_disk(dir)?
        } else {
            cache.release_disk(dir)?
        };
        let place = dir.display().to_string();
        if on {
            println!("{}", t!("cli-cache-here", place = place));
        } else {
            println!("{}", t!("cli-cache-released", place = place));
        }
        println!("{}", t!("cli-cache-moved", n = moved.entries));
        return Ok(());
    }
    if let Some(parts) = args.reset {
        let dir = std::path::absolute(args.dir.as_ref().ok_or_else(usage)?)?;
        let cache = settings.open_cache()?;
        let data = settings.data_dir();
        let folders = tri::reset::folders(&dir, args.depth.unwrap_or(1));
        let convention = settings.xmp.sidecar;
        if args.dry_run {
            let s = tri::reset::survey(Some(&cache), data.as_deref(), &folders, convention);
            if parts.cache {
                println!("{}", t!("cli-reset-cache", n = s.cache.entries));
            }
            if parts.data {
                println!("{}", t!("cli-reset-data", n = s.data));
            }
            if parts.notes {
                println!("{}", t!("cli-reset-notes", n = s.notes));
            }
            if parts.versions {
                println!("{}", t!("cli-reset-versions", n = s.versions.1));
            }
            if s.conflicts > 0 && parts.notes {
                println!("{}", t!("cli-reset-conflicts", n = s.conflicts));
            }
            return Ok(());
        }
        let done = tri::reset::run(Some(&cache), data.as_deref(), &folders, parts, convention);
        if parts.cache {
            println!("{}", t!("cli-reset-cache", n = done.freed.entries));
        }
        if parts.data {
            println!("{}", t!("cli-reset-data", n = done.data));
        }
        if parts.notes {
            println!("{}", t!("cli-reset-notes", n = done.notes.len()));
        }
        if parts.versions {
            let n: usize = done.versions.iter().map(|(_, v)| v.len()).sum();
            println!("{}", t!("cli-reset-versions", n = n));
        }
        for (image, why) in &done.skipped {
            eprintln!("{}: {why}", image.display());
        }
        return Ok(());
    }
    if args.check_update {
        let build = tri::update::Build::current();
        match tri::update::check(&build, &settings.update)? {
            Status::Newer(release) => println!(
                "{}",
                t!(
                    "cli-update-available",
                    version = release.version,
                    url = release.url
                )
            ),
            Status::Latest => println!("{}", t!("cli-update-latest", version = build.version)),
            Status::Build { behind } => {
                for line in tri::update::build_text(&build, behind) {
                    println!("{line}");
                }
            }
        }
        return Ok(());
    }

    if let Some(card) = &args.offload {
        return offload(&settings, &args, card);
    }
    if args.notes.any() {
        if args.file_action.is_some() {
            return Err(usage().into());
        }
        return rate(&settings, &args);
    }
    if let Some(action) = args.file_action {
        return file_action(&settings, &args, action);
    }
    let dir = args.dir.clone().ok_or_else(usage)?;
    if let Some(other) = &args.sync_notes {
        return sync_notes(&settings, &dir, other, &args);
    }
    let groups = args
        .kind
        .apply(ungrouped(scan(&dir, args.depth.unwrap_or(1))?));
    if args.metadata {
        for file in groups.into_iter().flatten() {
            let start = Instant::now();
            let name = file.path.file_name().unwrap_or_default().to_string_lossy();
            match tri::metadata::read(&file) {
                Ok(m) => {
                    println!(
                        "== {name} ({:.0} ms)",
                        start.elapsed().as_secs_f64() * 1000.0
                    );
                    for row in m.rows() {
                        println!("  {:<11} {}", row.label, row.text());
                    }
                }
                Err(e) => eprintln!("== {name} : {e}"),
            }
        }
        return Ok(());
    }
    if args.exposure {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return exposure(&settings, &files);
    }
    if args.sharpness {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return sharpness(&settings, &files);
    }
    if args.groups {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return similarity_groups(&settings, &files, args.threshold);
    }
    if !args.compute.is_empty() {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return compute(&settings, &dir, &files, &args.compute, args.recreate);
    }
    if args.palette {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        let query = (!args.colours.is_empty()).then(|| tri::palette::ColourQuery {
            colours: args
                .colours
                .iter()
                .map(|&c| tri::palette::srgb_to_oklab(c))
                .collect(),
            radius: args.threshold.unwrap_or(settings.palette.colour_radius),
            hierarchy: args
                .hierarchical
                .then_some(settings.palette.colour_hierarchy),
            proximity: settings.palette.colour_proximity,
            widen: settings.palette.colour_widen,
            mean: args.mean.then_some(settings.palette.mean_lightness),
        });
        let posterize = args.posterize.map(|k| {
            (
                k,
                args.to.clone().unwrap_or_else(|| ".".into()),
                args.perceived,
            )
        });
        return palettes(
            &settings,
            &files,
            args.palette_source.unwrap_or_default(),
            query.as_ref(),
            posterize,
            args.perceived,
        );
    }
    if let Some(target) = args.convert {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return convert_xmp(&files, target, args.dry_run);
    }
    if args.embed_notes {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return embed_notes(&settings, &files, args.dry_run, false);
    }
    if args.conflicts {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return conflicts(&settings, &files);
    }
    if args.import_notes {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return embed_notes(&settings, &files, args.dry_run, true);
    }
    if let Some(engine) = args.remove_sidecars {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return remove_sidecars(&settings, &files, engine, args.developments, args.dry_run);
    }
    if let Some(formats) = &args.sidecars {
        let files: Vec<_> = groups.into_iter().flatten().collect();
        return generate_sidecars(&settings, &files, formats, args.dry_run, args.rewrite);
    }
    if args.previews {
        return previews(&settings, &dir, groups.into_iter().flatten().collect());
    }
    for (index, group) in groups.iter().enumerate() {
        println!("===== {}", t!("cli-group", index = index, n = group.len()));
        for file in group {
            println!("{:?}\t{}", file.kind, file.path.display());
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        exit(1);
    }
}

#[cfg(test)]
mod tests {
    /// Chaque option lue par [`super::parse`] est décrite par `tri::commands` (issue
    /// n° 441) : l'aide ne peut pas oublier une option ajoutée.
    #[test]
    fn every_parsed_option_is_in_the_help() {
        // Fins de ligne normalisées : `\r\n` dans une copie de travail Windows.
        let source = include_str!("main.rs").replace("\r\n", "\n");
        let parse = &source[source.find("fn parse()").unwrap()..];
        let parse = &parse[..parse.find("\n}\n").unwrap()];
        let mut documented: Vec<&str> = tri::commands::COMMANDS
            .iter()
            .flat_map(|c| tri::commands::syntax_options(c.syntax))
            .chain(tri::commands::COMMON.iter().copied())
            .collect();
        documented.extend(["--help", "-h"]);
        let mut missing = Vec::new();
        for (i, _) in parse.match_indices("\"-") {
            let rest = &parse[i + 1..];
            let option = &rest[..rest.find('"').unwrap()];
            if option.len() > 2 && !documented.contains(&option) {
                missing.push(option.to_string());
            }
        }
        assert!(missing.is_empty(), "options sans aide : {missing:?}");
    }
}
