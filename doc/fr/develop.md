# Module `tri::develop` : rendu par un logiciel de développement

Idée de l'utilisateur (19/10/2026) : voir dans `tri` ses photos **telles qu'on les a
développées** ailleurs, darktable d'abord. Le rendu est **demandé** : `Maj+B` ou le
bouton (diaphragme) du bandeau sous l'image. Ensuite, `b` passe du JPEG boîtier au rendu
RAW, puis au **développé**, et revient au boîtier ; tant que l'image n'a pas été
développée, `b` ne propose que boîtier et RAW et ne lance jamais darktable (retour de
l'utilisateur, 19/10/2026 : en tri, le rendu de base suffit presque toujours, inutile
d'attendre 10 s pour rien).

## Un plugin compilé qui pilote un programme externe

Comme les autres plugins (superpositions, envoi), le code est en Rust et compilé avec
`tri` ; il appelle `darktable-cli` en **processus séparé** : darktable ne peut pas faire
tomber `tri`, et sa licence reste la sienne. RawTherapee (`rawtherapee-cli`, profils
`.pp3`) et ART suivraient le même modèle.

**Plusieurs logiciels** (26/10/2026, pour RapidRAW et les suivants) : chaque logiciel
est un `Engine` (identifiant, nom, sidecar qui porte son développement) et un plugin du
trait `Developer` (`render`) ; `Developers` est la liste de ceux trouvés sur la machine
(`Developers::find`, fichiers de travail sous `<cache>/develop`), cherchés au
lancement d'après l'existence des fichiers (rien n'est retenu d'un lancement à l'autre),
et à nouveau quand `[develop]` change dans la fenêtre de réglages (05/11/2026) : le
moteur les tient dans un `SharedDevelopers` remplaçable à chaud.
`Developers::found` dit où chacun l'a été (04/11/2026 : `Found::location`, la commande
`Cli` telle qu'on la taperait, et `Found::path`, le fichier), montré dans la fenêtre de
réglages ; un logiciel réglé à `""` n'est pas cherché, tout se passe comme s'il manquait. Une image peut avoir
été développée dans plusieurs : `resolve` choisit celui du réglage `[develop] default`
(liste déroulante dans la fenêtre de réglages : « auto » et les logiciels installés)
s'il a développé l'image, sinon le développement le plus récent (`"auto"`, défaut). Choix
de l'utilisateur : quelqu'un qui travaille dans darktable et essaie un autre logiciel
règle `default = "darktable"`, sans que le plus récent passe devant.

- `find_darktable(réglage)` : `[develop] darktable` = `"auto"` (le `PATH`, puis les
  emplacements habituels : `/Applications/darktable.app/…` sur macOS, `/usr/bin` sous
  Linux, `Program Files` sous Windows), un chemin, ou `""` (jamais). Sous Linux, s'il
  n'est pas trouvé : une **AppImage** de darktable (`*darktable*.appimage` dans
  `~/AppImages`, `~/Applications`, `~/.local/bin`, `~/bin`, les téléchargements, `/opt` ;
  la plus récente), lancée avec `darktable-cli` en premier argument : l'AppImage exécute
  alors ce binaire au lieu de l'interface (documenté par darktable, « invocation per
  OS »). C'est l'installation de l'utilisateur sous Mint (`~/AppImages/darktable.appimage`,
  19/10/2026) : **vérifié par lui** le jour même, rendu et export fonctionnent. Un chemin d'AppImage est aussi accepté dans le réglage. Sinon, le
  **Flatpak** `org.darktable.Darktable` (installation système ou
  utilisateur, `flatpak info`), lancé par `flatpak run --command=darktable-cli
  org.darktable.Darktable` (`Cli` : programme et arguments placés devant ceux de `tri`) ;
  `"flatpak"` le choisit d'office. Constaté le 19/10/2026 sur Linux Mint : le Gestionnaire
  de logiciels installe darktable en Flatpak, sans `darktable-cli` dans le `PATH` (et son
  lanceur exporté ouvre l'interface, pas `darktable-cli`). Le Flatpak reçoit à chaque
  lancement l'accès dont le rendu a besoin (`Cli::command_with_access`, 05/12/2026 :
  `flatpak run --filesystem=<dossier de la photo>:ro --filesystem=<sortie>`) : RapidRAW en
  Flatpak, sans accès au dossier personnel, ne voit un dossier ouvert dans son interface
  que par le portail de documents (`/run/user/…/doc/…`) et répondait « Source path does
  not exist ». Même chose pour darktable, RawTherapee, ART et les exports.
- `darktable_sidecar(image)` : `IMAGE.RAF.xmp`, **seulement s'il décrit un
  développement** (`developments::is_darktable` : un historique non vide,
  `darktable:history_end` > 0). Revu le 31/10/2026 : une image importée dans darktable
  sans retouche n'est plus « développée » (le filtre « développées » montrait des photos
  seulement notées), la règle est la même que pour les piles. Un sidecar écrit par `tri`
  seul (notes) n'en a pas non plus.
- `Engine::sidecar(image)` : pour un développement (`developments.md`), son sidecar s'il
  est de ce logiciel ; pour une photo qui a des développements de ce logiciel, **rien** :
  le sidecar est le leur (ils ont leur vignette), la photo reste le rendu neutre.
- `Darktable::render` : `darktable-cli image sidecar sortie --width --height --hq
  --core --configdir <cache>/darktable --library :memory: --conf
  write_sidecar_files=never --conf resourcelevel=small` (`[develop]
  darktable_resources`), annulable (le programme est arrêté). **Un seul
  `darktable-cli` à la fois** (`develop::darktable_turn`, export compris ; retour du
  22/11/2026) : tous partagent la configuration de `tri`, dont darktable verrouille la
  base ; un rendu de la grille et le développement d'un dossier lancés ensemble
  échouaient (« database is locked »). L'erreur retenue est la ligne « ERROR » de la
  sortie, pas la dernière (`develop::error_line` : l'AppImage finit par des
  avertissements sans conséquence). Un rendu en échec n'est plus redemandé à chaque image
  (journal du 16/11/2026 : relancé toutes les 16 ms) ; « Développer » ou d'autres
  logiciels le réessaient.

## RapidRAW (26/10/2026, #114)

L'export des développements RapidRAW passe par la même commande (TIFF 16 bits sRGB, puis
conversion ; `export_rapidraw`, voir `export.md`, « Par RapidRAW »).

RapidRAW (AGPL-3.0, appelé en processus séparé) a une commande sans interface depuis
la version 1.6 : `rapidraw export <image> --output <fichier> --format jpeg --quality 95`,
qui applique d'elle-même les réglages du sidecar **`IMAGE.RAF.rrdata`** posé à côté de
l'image (`rapidraw_sidecar`, s'il porte de vrais réglages : un sidecar qui ne contient
qu'une note, écrit par `tri`, n'est pas un développement et n'est pas rendu, 31/10/2026 ;
ses copies virtuelles `IMAGE.RAF.<id>.rrdata` ne sont pas lues). Elle exporte à pleine taille, sans option de taille : `tri` réduit ensuite
au côté de l'aperçu standard (`shrink`). **Interface de RapidRAW ouverte** : l'export
sans interface tourne quand même (il ne passe pas par l'instance unique), mais a rendu
une **image toute noire** sans erreur (essai du 26/10/2026). `shrink` refuse une image
dont aucun pixel ne dépasse 0 (le bruit du capteur suffit à dépasser 0 sur une vraie
photo) : rien n'entre dans le cache, et le message le dit en clair (« fermez-la puis
recommencez »). Si une version future renvoie le refus « already running », il est
traduit de même.

`find_rapidraw(réglage)` : `[develop] rapidraw` = `"auto"` (`rapidraw` / `RapidRAW`
dans le `PATH`, `/usr/bin` du paquet `.deb`, `RapidRAW.app` sur macOS, `Program Files`
sur Windows ; sous Linux, une AppImage `*rapidraw*`, puis le Flatpak
`io.github.CyberTimon.RapidRAW`), un chemin (l'exécutable ou l'AppImage, qui reçoit
`export` directement), `"flatpak"`, ou `""`. Messages du programme dans un fichier (pas
un tube : un programme bavard ne bloque pas). La vraie résolution du développé n'est
lue que pour darktable : pour RapidRAW, inconnue plutôt que fausse.

## greycard (05/12/2026, #624)

`greycard export <photo> <sortie.jpg> --long-edge <côté> --on-exists overwrite` applique le
`.gcd` de la photo ([gcd.md](gcd.md)). Deux précautions, lues dans son code :

- **Une copie de travail** (`Greycard::stage`) : greycard écrit l'export dans le `.gcd`
  (`last_export`) et peut tourner en même temps que `tri`. Le rendu se fait donc sur un
  lien vers la photo (symbolique, sinon physique, sinon une copie) et une copie de son
  `.gcd`, dans le cache de `tri` : les fichiers de l'utilisateur ne sont jamais touchés,
  et rien ne risque d'écraser une retouche faite pendant le rendu. greycard trouve le
  `.gcd` à côté du chemin donné, sans suivre le lien ni vérifier l'identité de la photo.
- **Ses réglages isolés** : `XDG_CONFIG_HOME` et `XDG_STATE_HOME` dans le cache de `tri`
  (greycard les suit sur tous les systèmes) : son réglage d'export (format, espace,
  accentuation) ne change pas le rendu, ce sont ses valeurs par défaut (JPEG sRGB). Ses
  profils, looks et modèles (`XDG_DATA_HOME`, `XDG_CACHE_HOME`) restent les siens, pour un
  rendu identique au sien.

Code de sortie 0 : écrit ; 2 : écrit, mais il manquait quelque chose que la retouche nomme
(un look, un modèle) : gardé, noté dans le journal ; 1 : échec. `find_greycard(réglage)` :
`[develop] greycard` = `"auto"` (`greycard` dans le `PATH`, `greycard.app` dans
`/Applications` ou `~/Applications`, `~/.local/bin`, `%LOCALAPPDATA%\Programs\greycard`
sous Windows, puis son AppImage sous Linux, lancée avec `--cli`), un chemin, ou `""`.
Développer avec greycard : `r g`. Pas encore : l'export par greycard et ses versions en
vignettes à part (prochaines étapes de #624).

## Rien n'est écrit chez l'utilisateur

Configuration propre à `tri` (dans son cache), bibliothèque en mémoire : ni la
configuration ni la bibliothèque de darktable ne sont touchées, et darktable peut rester
ouvert (pas de verrou). `write_sidecar_files=never` : le sidecar n'est jamais réécrit,
quelle que soit la configuration ; un test le vérifie sur un vrai rendu (sur une copie).

**Sidecars gardés pendant un rendu** (retour du 22/11/2026) : chaque rendu par un
logiciel externe passe par `SidecarGuard::protect` (planificateur), qui garde les
sidecars de la photo (`IMAGE.RAF.*`, `IMAGE.xmp`) et remet à l'identique, contenu et
date, ceux que l'outil aurait changés (un `.rrdata` réécrit faisait apparaître un
conflit de notes en changeant de rendu) ; noté dans `tri.log`.

## Ouvrir un dossier dans le logiciel (28/10/2026)

`Developer::open_folder` donne la commande qui ouvre un dossier dans l'interface du
logiciel ; `Developers::folder_openers` liste les logiciels installés qui le savent,
`Developers::open_folder` donne la commande (lancée par `files::launch`, sans
l'attendre).

- **darktable** : `darktable <dossier>` ouvre la table lumineuse avec ce dossier comme
  collection, importé au besoin. Une instance déjà ouverte le reçoit : par D-Bus sous
  Linux ; sous macOS, par `open -a darktable.app <dossier>` (le système le lui passe,
  `_osx_openfile_callback` de darktable). Lancer le programme du `.app` démarrait une
  seconde instance, qui plantait (retour du 28/10/2026). Sous Windows, rien de tel :
  darktable déjà ouvert (`process::running`, `tasklist`), l'entrée est grisée
  (`Developer::open_blocked`).
  Cette fois avec la configuration et la bibliothèque de l'utilisateur, pas celles de
  `tri` : c'est lui qui travaille. L'interface est trouvée d'après `darktable-cli`
  (`develop::darktable_gui`) : le programme `darktable` à côté (paquet, `.app`,
  installeur Windows), l'AppImage sans la commande `darktable-cli`, ou le Flatpak sans
  `--command`.
- **RapidRAW** : pas d'ouverture de dossier ; en argument, il n'ouvre qu'une image dans
  son éditeur (`launch_request.rs` de RapidRAW : un chemin = `OpenFile`, vérifié le
  28/10/2026).

## Un seul rendu à la fois (05/12/2026)

Un seul rendu par un logiciel de développement à la fois, **tous logiciels confondus**,
rendus et exports (`develop_turn`, d'abord pour darktable seul, qui verrouille sa base) :
deux exports Greycard lancés ensemble (la grille et le développement du dossier en fond),
chacun avec ses modèles, figeaient une petite machine jusqu'à ce que le système tue un
processus. Une attente s'abandonne si le rendu est annulé. Avec la priorité basse
(`[develop] nice`, voir `process.md`).

## Cache et calcul

Niveau `Level::Developed(engine)`, un par logiciel (dossier `developed` pour darktable,
inchangé : son cache reste valable) : le JPEG du logiciel, à la taille de l'aperçu standard,
rangé **tel quel** dans le cache. Sa clé comprend l'empreinte du **développement** décrit
par le sidecar (`develop::render_stamp` : les champs `darktable:…` sans
`darktable:colorlabels`, ou tout le `.rrdata`) : modifier le développement dans darktable
refait le rendu, noter l'image dans `tri` (qui écrit dans le même `IMAGE.RAF.xmp`) non.
Jusqu'au 28/10/2026, la taille et la date du fichier : chaque note refaisait le rendu.
Depuis le 24/11/2026, sans non plus les **dates** de darktable (`import_timestamp`,
`change_timestamp`, `export_timestamp`, `print_timestamp`, `NOT_DEVELOPMENT`) : importer la
séance dans darktable sur une autre machine, sans rien développer, puis exporter une
image, réécrivait chaque sidecar avec sa date d'import, et toute la séance se
redéveloppait. (Le changement d'empreinte refait une fois les développements déjà en
cache.) **Un rendu par contenu, pas par développement** (17/12/2026) : la clé du
rendu développé (et de sa palette) se calcule sur la photo, pas sur le développement qui
le porte (`preview::key`, `Engine::sidecar_per_development`). Un clone tout juste créé
dans darktable a le développement de son original (vérifié sur de vrais sidecars : même
historique, seules les notes diffèrent) : il reprend le rendu déjà fait. Retour de
l'utilisateur : cloner puis retoucher l'original annonçait deux développements à
refaire ; il n'y en a plus qu'un, et le clone garde l'image d'avant. Greycard fait
exception (l'original et ses versions dans un seul `.gcd`). Les rendus des clones faits
avant ce changement sont refaits une fois. Dans l'interface, un développé
déjà affiché dont le sidecar a changé (surveillance du dossier, ou au moment de `b` /
`Maj+B`) est oublié : `b` revient au rendu de base et `Maj+B` le refait (retour du
19/10/2026 : un recadrage modifié n'était pas vu). L'image chargée retient l'entrée
du cache d'où elle vient (`Big::key`, `Loaded::key`) : quand la clé du développement n'est
plus celle-là, elle est oubliée et la bonne relue, même si le nouveau rendu est déjà en
cache (`TriApp::developed_ready`, vérifié pour chaque image affichée ; retour du
17/12/2026 : un clone refait dans darktable montrait le premier développement jusqu'à
relancer `tri`, le nouveau rendu étant déjà en cache, rien ne le disait périmé). De
même pour sa vignette dans la grille (`texture_keys`, l'entrée lue par
`GridReader::read_key`) : l'ancienne reste montrée le temps de relire la nouvelle. Calcul **sur demande
explicite seulement** (`Maj+B`, image affichée ; une image déjà en cache reste dans la
rotation de `b`, même d'une séance à l'autre), par le worker lourd (darktable occupe toute la
machine), jamais tout le dossier en fond. Mesuré le 19/10/2026 (RAF X-T4, Mac Apple
Silicon) : 8 à 10 s par image, dont ~6 s de démarrage de darktable.

## Quand darktable échoue (16/11/2026)

Tout va au journal (#398) : commande, code de sortie, et les deux sorties de
`darktable-cli` (sa sortie standard aussi depuis le 16/11/2026 : il y écrit certaines
erreurs). Un sidecar développé avec un **darktable plus récent** échoue avec un plus
ancien (retour : AgX, darktable 5.x, refusé sans un mot par la 4.6 de Linux Mint 22). À
l'échec, `tri` relève les modules de l'historique (`darktable:operation`) et cherche
chacun dans le **dossier des plugins** du darktable installé (`lib<module>.so`, à côté du
programme : `Contents/Resources/lib/darktable/plugins` sur macOS,
`/usr/lib/<arch>/darktable/plugins` d'un paquet Linux) ; ceux qui manquent sont nommés
dans l'erreur, avec la version (`darktable-cli --version`) et le conseil d'installer un
darktable à jour. Pas de table des versions des modules à tenir à jour. Flatpak : plugins
non cherchés (rien n'est dit).

## Taille du développé (21/10/2026)

`developed_size(xmp, taille)` : la taille de l'image que darktable produirait à pleine
résolution, pour la résolution affichée en plein écran. Lue dans l'historique du
sidecar (`darktable:history`, entrées avant `darktable:history_end`, dernier état de
chaque module, instance principale) :

- **`crop`** : ses paramètres sont quatre flottants 32 bits petit-boutistes en
  hexadécimal, bords gauche, haut, droit et bas en fractions de l'image (vérifié sur de
  vrais sidecars de l'utilisateur, darktable 5, crop v3) ;
- **`flip`** : `-1` (`ffffffff`) suit l'orientation EXIF ; une autre valeur est une
  orientation de darktable, largeur et hauteur échangées si le bit 4 est mis ;
- **`ashift`**, **`clipping`**, **`rotatepixels`**, **`scalepixels`** actifs : taille
  inconnue (`None`), plutôt qu'une taille fausse ; de même pour des paramètres
  compressés (`gz…`).

## Comparer les développements en plein écran (26/10/2026, #114)

`b` fait le tour de tout ce qui existe pour l'image affichée : JPEG boîtier, rendu RAW,
puis **chacun de ses développements déjà rendus** (`view::Source::next`,
`TriApp::rendered_engines`), celui de son développement le plus récent d'abord (ou du
logiciel préféré), et retour au boîtier. Un développement pas encore rendu n'entre pas
dans le tour (`Maj+B`, `<leader>d` / `<leader>p` le rendent). L'étiquette dit lequel est
affiché (« Développé dans RapidRAW »).

## Dans l'interface

En attendant le rendu, le rendu RAW (ou le boîtier) avec « développement darktable en
cours… » ; sans développement pour l'image, la raison à la place. Pas de 1:1 développé :
on zoome dans le rendu. Le collimateur et les zones saturées / bouchées, placés sur le
capteur entier, sont masqués sur un développé (recadré). Sans darktable, la source n'est
pas proposée et `Maj+B` le dit.

**Tout un dossier en fond** (25/10/2026, issue n° 69) : `Ctrl+Maj+B` (le dossier ouvert)
ou le clic droit sur un dossier du panneau, « Développement », « Tout développer… ».
Chaque image qui a un sidecar darktable à historique est rendue l'une après l'autre
(`gui/src/develop_batch.rs`), par le même producteur que `Maj+B` (`CachedPreviews`,
niveau `Developed`) : un autre logiciel de rendu branché là servira de même. Déjà en
cache : passée. Un lot à la fois ; sa progression est une tâche de fond (« × » :
interrompre), le bilan (rendus, déjà faits, échecs) va dans la barre d'état ; ensuite,
`b` propose le développé de chaque image rendue.

**Rendus à refaire annoncés** (29/10/2026 : des photos retouchées dans darktable étaient
refaites sans rien dire) : le lot voit d'abord ce qui est déjà en cache
(`DevelopBatch::redone` → (faits, à refaire)) ; s'il reste des rendus à refaire, un
bandeau en haut de l'image l'annonce, « 12 développements modifiés à refaire (3/12) »
avec la barre de progression, puis « 12 développements refaits » à la fin ; chacun
s'efface de lui-même (`[gui.grid] develop_toast_ms`, 6 s ; 0 : jamais). La progression
reste dans la barre d'état.

**Redévelopper** (05/12/2026, retour de l'utilisateur) : un rendu en cache est refait de
lui-même quand son sidecar change ; pour le refaire sans que le sidecar ait changé (un
look, un profil ou le logiciel lui-même mis à jour, un rendu raté), « Redévelopper dans
<logiciel> » (une action par logiciel, `plugin.<logiciel>.redevelop`, sans raccourci :
palette) oublie le rendu de l'image affichée et de ses développements dans ce logiciel
(`preview::forget` : l'entrée et sa copie pour la grille), puis développe ; « Tout
redévelopper » (`<leader> r *`, `core.develop.redevelop_folder`, et au clic droit d'un
dossier, groupe Développement, « Tout redévelopper… ») fait de même pour tout le dossier,
en fond (`DevelopBatch::start_with`, `recreate`).

**Vérifier n'est pas développer** (20/11/2026 : sur iCloud, la vérification du cache,
lente, s'affichait « développement de … n/total », comme si tout était refait) : la
tâche de la barre d'état suit `DevelopBatch::phase`. D'abord « développements de … :
vérification du cache n/total » ; puis « développement de … k/m » pour les seuls rendus
à refaire ; rien du tout si tout était en cache.

**Quels logiciels** (05/12/2026, retour de l'utilisateur, qui en utilise plusieurs) :
quand plusieurs logiciels sont actifs, le lot compte ses rendus par logiciel
(`DevelopBatch::stale_by`, `Summary::rendered_by`) et retient celui du rendu en cours
(`DevelopBatch::current`) : « 3 développements modifiés à refaire : Darktable 2 ·
Greycard 1 (1/3) », « développement de … dans Greycard 2/3 », et le bilan les nomme
aussi. Avec un seul logiciel actif, les messages restent courts.

**Choisir le logiciel** (26/10/2026, choix de l'utilisateur ; raccourcis réglables) :
`Maj+B` et `<leader>r` développent l'image dans son logiciel (celui de son
développement, voir `[develop] default`), `<leader>d` dans darktable, `<leader>p` dans
RapidRAW (`Action::DevelopWith`, identifiants `plugin.darktable.develop`,
`plugin.rapidraw.develop` ; `core.develop.render` et `core.develop.folder` pour les
deux autres). Au clic droit sur une image, « Développer avec » : les logiciels
installés, **grisés tant que l'image n'y est pas développée** (`is_developed_in`,
même règle que le filtre « développées » ; décidé le 31/10/2026 : darktable rendrait
par défaut, mais sans développement il n'y a rien à voir), ou le rendu RAW (LibRaw),
toujours là. Le logiciel choisi passe devant celui du
développement pour cette image, le temps de la session (`develop_choice`). Au clic
droit sur un dossier, « Développement », « Tout développer… » ouvre une boîte : chaque image
dans le logiciel de son développement (sinon elle garde le rendu RAW), ou tout dans un
logiciel (les images qu'il a développées). `Ctrl+Maj+B` : chaque image dans le sien,
sans boîte.

À venir : `darktable-cli` sait traiter un dossier en un seul lancement (démarrage
amorti) — pour l'envoi de JPEG développés de l'« après-développement ».

## Les développements dans la grille (26/10/2026, #114)

Après le développement, on veut voir les images développées ; au déchargement et au tri,
le JPEG boîtier suffit. `[gui.grid] render` (`gui/src/grid_render.rs`, `GridRender`),
aussi dans la barre des filtres (liste à droite, `f d` pour le suivant), retenu d'une
session à l'autre : `embedded` (JPEG boîtier, défaut), `latest` (le développement le plus
récent de chaque image, `develop::resolve` sans préférence), `darktable` / `rapidraw`
(toujours ce logiciel), `libraw` (rendu RAW). La liste ne propose que les logiciels
installés. Une vignette n'a que **deux états** : JPEG boîtier, ou développée (pastille sous
la vignette au nom du logiciel, ou « LibRaw » ; « DEV » au début, retour du 26/10/2026 : ne
disait rien). Un RAW sans le développement voulu
montre son **rendu LibRaw** : dès que la grille montre les rendus, les rendus LibRaw passent
en fond pour tout le dossier (`Scheduler::set_raw_previews`, une tâche de fond de plus). Un
développement pas encore rendu : en fond, un lot comme `Ctrl+Maj+B` (`[gui.grid] develop =
"auto"`, bilan tu s'il n'y avait rien à rendre), ou à la demande seulement (`"manual"`) ;
LibRaw, puis la vignette, en attendant. Les rendus du lot, faits hors du moteur, sont
cherchés dans le cache au plus une fois par `render_poll_ms`. Le rendu, bien plus grand
qu'une vignette, est décodé réduit (`jpeg::decode` à la taille des vignettes). Les images
plates gardent leur vignette.
Entrée ou un double-clic ouvrent le plein écran sur ce que montre la vignette : son
développement (dans le même logiciel), ou le rendu RAW ; avec le JPEG boîtier dans la
grille, la source choisie au plein écran (`b`) reste.

## Filtrer les images développées (27/10/2026)

Idée de l'utilisateur : une **bobine de film** dans la barre des filtres (`f Maj+D`),
allumée elle filtre ; à côté apparaît alors une liste des logiciels installés, à
**cocher** : les images développées dans **l'un des logiciels cochés** ; **aucun coché**,
les images **sans développement** (montrées dans leur rendu LibRaw). Repliée, la liste
nomme le logiciel s'il est seul, les sigles s'ils sont plusieurs (« DT + RR »,
`Engine::short`), « LibRaw » si aucun n'est coché. Les cases cochées sont retenues d'une
session à l'autre (`gui-state.toml`, `developed_engines`) ; au premier lancement, tous
les logiciels installés. Un seul logiciel installé (#301, 05/11/2026) : pas de case à
lui, la case « Développées » le vise. Un logiciel sans aucun développement dans le
dossier est grisé dans la liste (05/11/2026, `TriApp::developed_in`). Un logiciel
désactivé dans les réglages (ou introuvable) **sort de la liste** et du filtre (#395,
09/11/2026), sans être oublié : réactivé, il revient coché. Quand plus aucun des
logiciels du filtre n'est actif (aucun du tout, ou aucun des cochés), le filtre
**s'éteint de lui-même** et le dit dans la barre d'état
(`TriApp::drop_inactive_developed`, aussi en rouvrant un dossier dont le filtre était
retenu allumé). Moteur : `develop::DevelopedRule` (logiciels cochés) et
`DevelopedFilter` (trait `Filter`), qui lisent les sidecars (`Engine::sidecar` :
historique darktable non vide, `.rrdata` de RapidRAW) ; une image plate n'a pas de
développement. Filtre sur le contenu : effacé par `f d`, inversible (`f i`).

**Rendu affiché sous le filtre** (12/12/2026, retour de l'utilisateur) : le filtre montre
d'office ses développements (son logiciel, la couverture s'il en a plusieurs, LibRaw
sans aucun coché), et la liste « Rendu affiché » le montre. Elle ne propose alors que le
JPEG boîtier, les logiciels du filtre (la couverture s'ils sont plusieurs) et le rendu
RAW : un autre logiciel n'aurait rien à montrer. Le choix fait dans cette liste vaut
pour ce filtre seulement (`TriApp::filter_render`) : changer les logiciels cochés, quitter
ou inverser le filtre rend le rendu habituel du dossier.

Sous le filtre, les vignettes montrent le développement des logiciels cochés, quel que
soit le rendu choisi pour la grille (retours du 27/10/2026) : le plus récent s'ils sont
plusieurs (`DevelopedRule::engine_for`), le rendu LibRaw si aucun n'est coché ; le plein
écran s'ouvre dessus. Inversé, le filtre laisse à la grille son rendu
(`TriApp::shown_render`).

## RawTherapee et ART (31/10/2026)

Même modèle que RapidRAW, un seul type pour les deux (`ProfileTool`, ART étant un dérivé
de RawTherapee) : `rawtherapee-cli` / `ART-cli -o <dossier> -p <profil> -j95 -Y -c
<image>` applique le profil (`IMAGE.RAF.pp3` / `.arp`, [pp3.md](pp3.md)) et écrit
`<dossier>/<nom>.jpg` (pas d'option de taille : `tri` réduit ensuite, `shrink`) ; un
dossier de sortie par rendu, dans le cache. Exécutables (`find_profile_cli`,
`[develop] rawtherapee` / `art`) : `PATH`, `/Applications/<App>.app/Contents/MacOS/…`,
`C:\Program Files\RawTherapee\<version>\`, et sous Linux une AppImage (`*rawtherapee*`,
`ART_*` / `ART.AppImage` : « art » seul est contenu dans « darktable ») ou le Flatpak
`com.rawtherapee.RawTherapee` (pas de Flatpak connu pour ART). **AppImage** : les
récentes ne lancent que l'interface (le `--cli` des anciennes n'existe plus, fil
pixls.us de 2023) ; `tri` l'extrait une fois (`appimage_cli` : `--appimage-extract` dans
`<cache>/develop/<logiciel>/appimage/<nom>-<taille>-<date>/`, une nouvelle version est
extraite à son tour) et lance `squashfs-root/usr/bin/rawtherapee-cli` / `ART-cli` avec
ses bibliothèques (`LD_LIBRARY_PATH`). **Vérifié par l'utilisateur** sur Linux Mint avec
l'AppImage de RawTherapee 5.13 (31/10/2026) : notes dans les deux sens et rendu.
« Ouvrir le dossier dans… » lance l'interface à côté de la ligne de commande
(`rawtherapee` / `ART <dossier>` ; une AppImage, elle-même).

Le profil n'est un développement (`Engine::sidecar`, `profile_sidecar`) que s'il a une
section autre que `[Version]` et `[General]` : un profil réduit aux notes (écrit par
leur explorateur ou par `tri`) ne se rend pas, et « Développer avec » le grise comme
tout logiciel sans développement. La clé de cache du rendu ignore `[General]` (`render_stamp`) : noter ne
refait pas le rendu. Pas de clones ni de copies virtuelles dans ces logiciels. Vérifié
sur les docs et pages de manuel, pas encore sur une installation réelle (testeurs).

## Autres logiciels de développement (recherche du 28/10/2026)

Ce que chaque logiciel permet depuis la ligne de commande : un rendu sans interface (ce
dont a besoin un plugin de rendu), l'ouverture d'un dossier (« Ouvrir dans… »), et
l'endroit où il range les retouches (pour savoir qu'une image a été développée).
D'après les docs et pages de manuel ; ce qui ne vient que de forums est signalé.

| Logiciel | Rendu sans interface | Ouvrir un dossier | Retouches | Linux |
|---|---|---|---|---|
| darktable | `darktable-cli` (intégré) | `darktable <dossier>` (intégré) | `photo.raw.xmp` | oui |
| RapidRAW | `rapidraw export` (intégré) | non : une image seulement | `photo.raw.rrdata` | oui |
| RawTherapee | `rawtherapee-cli` | `rawtherapee <dossier>` | `photo.raw.pp3` | oui |
| ART | `ART-cli` | `ART <dossier>` | `photo.raw.arp` | oui |
| vkdt | `vkdt-cli` (GPU) | non vérifié | `photo.raw.cfg` (forum) | oui |
| digiKam / showFoto | non | `showfoto <dossier>` | XMP | oui |
| Lightroom Classic | non | fichiers en argument → boîte d'import | catalogue, XMP `crs:` en option | non |
| Lightroom (cloud) | non | non | dans le nuage | non |
| Capture One | non (AppleScript sous macOS) | non (forum) | `CaptureOne/Settings…/*.cos` (sessions) | non |
| DxO PhotoLab / PureRAW | non | non | `photo.raw.dop` (forum) | non |
| ON1 Photo RAW | non | non | base, `.on1` en option | non |
| Photomator | non | non | sidecars dans Images / iCloud | non |
| Luminar Neo | non | non | catalogue | non |
| Exposure X7 | non | non | `.exposurex7` dans un sous-dossier | non |
| NX Studio | non | non | `NKSC_PARAM/*.nksc` | non |

- **RawTherapee et ART** sont les seuls candidats à un plugin comme darktable : rendu
  `rawtherapee-cli -o sortie.jpg -s -j92 -Y -c photo.raf` (`-s` : le sidecar ; `-c` en
  dernier), même chose pour `ART-cli` avec le `.arp`. Pas d'option de taille : il
  faudrait la donner par un profil (`-p`). Ouverture d'un dossier documentée ; le
  comportement avec une instance déjà ouverte n'est pas documenté (à essayer, vu
  darktable sous macOS). Décision de l'utilisateur : plus tard, pas urgent.
- **vkdt** : `vkdt-cli -g photo.raf.cfg --filename sortie --format o-jpg --width 2560
  --height 2560`, sur la carte graphique (Vulkan) ; Windows non mentionné.
- **Logiciels commerciaux** : aucun ne se pilote en ligne de commande pour un rendu.
  Au mieux, reconnaître leurs sidecars pour marquer « développé dans… », sans afficher
  leur rendu. Lightroom Classic accepte des fichiers en argument (boîte d'import, cassé
  quand il est déjà ouvert selon FastRawViewer) ; Capture One a un dictionnaire
  AppleScript, réputé incomplet.
- « Ouvrir dans… » reste donc à darktable (et un jour RawTherapee / ART).

Sources : [RawTherapee](https://rawpedia.rawtherapee.com/Command-Line_Options),
[ART](https://manpages.opensuse.org/Tumbleweed/ART/ART.1.en.html),
[vkdt](https://github.com/hanatos/vkdt),
[showFoto](https://dyn.manpages.debian.org/trixie/showfoto/showfoto.1.en.html),
[darktable](https://www.mankier.com/1/darktable),
[Lightroom Classic, XMP et ACR](https://helpx.adobe.com/au/lightroom-classic/desktop/organize-photos-in-lightroom-classic/create-xmp-acr-files.html),
[Lightroom Classic lancé par FastRawViewer](https://fastrawviewer.com/node/855),
[Capture One, AppleScript](https://support.captureone.com/hc/en-us/articles/360002681418),
[DxO (forum)](https://forum.dxo.com/t/automation-using-cli/36444),
[Exposure](https://support.exposure.software/hc/en-us/articles/360005225913-How-large-are-Exposure-s-sidecar-files),
[NX Studio](https://nikonimglib.com/nxstdo/onlinehelp/en/save_80.html),
[Photomator](https://support.pixelmator.com/faq-photomator/advanced-workflows/save-photomator-linked-files-to-an-alternate-location-on-mac).
