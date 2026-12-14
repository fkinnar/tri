# Module `tri::files` — actions sur les fichiers

Renommer, supprimer (corbeille), afficher dans le gestionnaire de fichiers, ouvrir dans un
éditeur externe (premier lot demandé le 17/10/2026). Tout le travail est dans le moteur :
l'interface (`gui/src/files.rs`) ne fait que la saisie et la confirmation, et la ligne de
commande offre les mêmes actions.

## Principe : une image ne voyage jamais seule

- Ses **sidecars XMP** la suivent toujours : sans eux, ses notes seraient perdues, ou
  attribuées plus tard à une autre image du même nom.
- Ses **clones** et les **réglages des logiciels de développement** la suivent aussi
  (29/10/2026 : un clone darktable restait derrière l'image déplacée) : clones darktable
  `IMG_01.RAF.xmp`, `IMG_02.RAF.xmp`… (un sidecar d'une vraie image `IMG_01.RAF` reste à
  elle), RawTherapee `IMG.RAF.pp3`, ART `IMG.RAF.arp`, Capture One
  `CaptureOne/Settings…/IMG.RAF.cos` (copié ou déplacé dans le même sous-dossier de la
  destination, renommé à sa place). `xmp::SidecarIndex::companions` les rassemble ; les
  notes, elles, ne lisent que les sidecars de l'image. Les copies virtuelles de Lightroom
  ne vivent que dans son catalogue : rien à faire suivre. RapidRAW `IMG.RAF.rrdata` suit
  aussi (30/10/2026), avec ses copies virtuelles `IMG.RAF.<id>.rrdata`.
- Un **clone darktable** affiché dans la grille (voir `media.md`) ne se sépare jamais de
  son image (choix de l'utilisateur, 30/10/2026 : « tri ne peut pas scinder les
  versions ») : le copier, le déplacer ou le renommer agit sur l'original, et tous ses
  clones suivent (`Mer_01.RAF.xmp` après avoir renommé `IMG_01.RAF` en « Mer »).
- **Double suppression** (décidée le 30/10/2026, voir `developments.md`) : supprimer un
  **développement** (chemin propre, `developments::get`) ne touche pas la photo. Un clone
  darktable, une copie virtuelle ou le développement principal RapidRAW perdent leur
  fichier (`Development::own_file`, corbeille) ; le développement principal darktable
  partage `IMG.RAF.xmp` avec la photo : le XMP est **réécrit sans l'historique**
  (`xmp::strip_darktable`, `developments::Rewrite`), les notes restent, et la photo
  redevient une image sans développement. Supprimer la **photo** (Ctrl+Suppr, `dd` ;
  depuis un développement, `media::source`) emporte tout : paire, sidecars, clones et
  copies. La photo et son développement principal demandés ensemble : rien à réécrire, le
  XMP part avec elle.
- L'autre image de sa **paire RAW+JPEG** (même nom à l'extension près, sans tenir compte de
  la casse) la suit aussi, par défaut (`[files] pairs = true`), comme pour les notes : on
  rejette une photo, pas un fichier. Les boîtes **Supprimer** et **Copier / déplacer
  vers…** ont une case « avec l'autre fichier de la paire » quand la sélection en
  entraîne d'autres (`adds_pairs`, 21/10/2026 : supprimer tous les JPEG d'une séance
  RAW+JPEG emportait les RAW) ; la décocher met à jour la liste.
- Un sidecar **partagé** (`IMAGE.xmp`, convention Adobe, commun au RAF et au JPG) n'est
  touché que si toutes les images qui l'utilisent le sont. Sans les paires, renommer le RAF
  seul **copie** ce sidecar sous le nouveau nom (les deux images gardent leurs notes) ;
  supprimer le RAF seul le laisse en place.

## Préparer, puis agir

Chaque action se prépare d'abord, pour montrer avant d'agir la liste des fichiers touchés,
et pour que les erreurs prévisibles arrivent avant la première modification.

| Fonction | Rôle |
|---|---|
| `adds_pairs(images) -> bool` | les paires ajoutent-elles des fichiers (l'autre image pas choisie) ? |
| `group(images, pairs) -> Group` | images (paires comprises), sidecars, clones et réglages à elles seules (`sidecars`), sidecars partagés laissés (`shared`) |
| `plan_rename(image, new_stem, settings) -> Result<Rename>` | nouveaux chemins (`moves`) et copies de sidecars partagés (`copies`) ; refuse un nom vide, avec `/` ou `\`, `.` / `..` (`InvalidName`) ou déjà pris (`Exists`) ; changer seulement la casse est permis |
| `rename(&Rename)` | exécute ; jamais d'écrasement (revérifié juste avant chaque fichier) ; sur une erreur, ce qui a été renommé est remis en place et les copies effacées |
| `plan_delete(images, settings) -> DeletePlan` | fichiers à supprimer (`group`) et XMP darktable à réécrire sans leur développement (`stripped`) |
| `delete_plan(&DeletePlan, trash, progression) -> Deleted` | réécritures puis suppressions ; `Deleted` : fichiers mis à la corbeille et sidecars réécrits (`history::Step::Developments`) |
| `delete(&Group, trash)` | corbeille (crate [`trash`](https://crates.io/crates/trash)) ou suppression définitive |
| `reveal(path)` | gestionnaire de fichiers, fichier sélectionné |
| `open_dir(dir)` | le dossier lui-même ouvert dans le gestionnaire de fichiers (`open`, `explorer`, `xdg-open` ; `open_dir_command` testée sans rien lancer) : « Ouvrir dans Nemo / le Finder » du clic droit d'un dossier, `core.folders.open_in_manager` (05/12/2026) |
| `editor_command(editor, files)` / `open_with(editor, files)` | éditeur externe (commande construite à part, pour être testée sans rien lancer) ; programmes lancés sans entrée ni sorties (leurs traces ne vont pas dans le terminal de `tri`) |

Le renommage garde l'extension : on saisit le nom sans elle. `IMG.RAF`, `IMG.JPG`,
`IMG.RAF.xmp`, `IMG.xmp` deviennent `NOUVEAU.RAF`, `NOUVEAU.JPG`, `NOUVEAU.RAF.xmp`,
`NOUVEAU.xmp` : chaque nom perd ses premiers caractères (l'ancien nom) au profit du
nouveau, ce qui couvre les deux conventions de sidecar.

Le cache des aperçus est indexé par chemin : une image renommée est recalculée ; les
entrées de l'ancien nom deviennent orphelines (les 1:1 sont limités en taille, le reste
s'efface avec `tri --clear-cache`).

## Par système

| | Afficher | Corbeille | Application par défaut |
|---|---|---|---|
| macOS | `open -R` | Finder (via `trash` : « Remettre » fonctionne) | `open` |
| Linux | `org.freedesktop.FileManager1.ShowItems` par `gdbus` (Nautilus, Nemo, Dolphin…), sinon `xdg-open` du dossier | spécification freedesktop | `xdg-open` |
| Windows (non testé) | `explorer /select,` | corbeille du système | `cmd /C start` |

Les programmes lancés ne sont pas attendus ; un fil récupère leur fin (pas de processus
zombie).

## Réglages (`[files]`)

| Clé | Défaut | Rôle |
|---|---|---|
| `pairs` | `true` | la paire RAW+JPEG suit |
| `trash` | `true` | corbeille ; `false` : suppression définitive |
| `editor` | `[]` | programme puis arguments, `{files}` remplacé par les fichiers (ajoutés à la fin sinon) ; vide : application par défaut |
| `allow_actions` | `false` | l'interface peut renommer, copier, déplacer et supprimer images et dossiers |

Exemples d'éditeur : `["darktable"]`, `["/Applications/darktable.app"]` (macOS : une
application `.app` est ouverte par `open -a`, ses arguments après `--args`),
`["gimp", "{files}"]` ; `{file}` vaut `{files}`.

**Dans la fenêtre de réglages** (04/11/2026, idée de l'utilisateur : une liste TOML à
taper n'était pas pour tout le monde) : « Application du système » (liste vide ; dessous,
pour information, celle que le système choisit pour un RAW et une image plate du dossier
ouvert, `files::default_app` : `NSWorkspace` sous macOS, `xdg-mime` et le `Name=` du
lanceur `.desktop` sous Linux, rien sous Windows pour l'instant) ou « Autre application » :
un programme (Parcourir…, ouvert dans le dossier des applications) et ses arguments sur
une ligne (`split_args` / `join_args`, guillemets pour un argument avec espaces),
`{files}` par défaut ; « Programme introuvable » si ni le chemin ni le `PATH` ne le
connaissent.

**Actions interdites par défaut** (choix de l'utilisateur, 30/10/2026). Un logiciel de
développement (darktable, Lightroom, Capture One…) range les images dans sa
bibliothèque ou son catalogue et les attend à leur place : les renommer, les déplacer ou
les supprimer depuis `tri` les lui fait perdre. Sans `allow_actions`, l'interface grise
ces actions (bulle : comment les autoriser) et un raccourci le dit dans la barre d'état ;
une case « Actions sur les fichiers » du panneau de droite (Grille) les autorise et
l'écrit dans la configuration. Autorisées, les boîtes qui renomment, déplacent ou
suppriment le rappellent (copier ne casse rien). Le choix est le même pour tout, images
et dossiers, sans regarder les sidecars (une détection d'après les XMP a été écartée :
`tri` en écrit lui-même pour les notes, la règle devenait confuse). Pas concernés : créer
un dossier, le déchargement d'une carte, la ligne de commande (une commande tapée est
un choix explicite).

## Ligne de commande

```sh
tri --rename <image> <nom> [--dry-run]
tri --delete <image>... [--permanent] [--dry-run]
tri --reveal <image>
tri --edit <image>...
```

## Tests

Unitaires (`src/files.rs`) : groupe d'une paire avec ses deux sidecars, sidecar partagé
gardé sans les paires, noms invalides, commande de l'éditeur (`{files}`, ajout en fin,
application par défaut), URI encodée. Intégration (`tests/files.rs`), sur des fichiers
temporaires : renommage d'une paire et de ses sidecars avec les notes relues, nom pris
refusé sans rien changer, sidecar partagé copié, changement de casse seul, suppression
(définitive) de la paire et de ses sidecars sans toucher au reste. Le test de la vraie
corbeille est `#[ignore]` : il met un fichier dans la corbeille de l'utilisateur.

## Copier / déplacer vers un dossier (18/10/2026)

`plan_transfer(images, dossier, mode, réglages)` prépare, `transfer(plan, progression)`
exécute. Comme pour le renommage, la **paire** (`[files] pairs`) et les **sidecars XMP**
suivent, sous le même nom ; un sidecar partagé avec une image qui reste (`IMAGE.xmp`
d'une paire dont une seule image part) est **copié**, jamais déplacé : les deux images
gardent leurs notes.

- **Jamais d'écrasement** : un nom déjà présent dans la destination fait échouer le plan,
  avant toute écriture. Destination absente, ou dossier d'origine : refusées aussi.
- **Copie vérifiée** : écrite sous un nom temporaire (`.NOM.tri-tmp`), relue et comparée à
  l'original (BLAKE3, comme le déchargement), **date de modification gardée** (elle
  départage les deux conventions de sidecars, voir `xmp.md`), puis renommée.
- **Déplacement** : simple renommage sur le même volume ; vers un autre volume (disque,
  carte, NAS : `CrossesDevices`), copies vérifiées de **tous** les fichiers, puis
  suppression des originaux, jamais avant.
- **En cas d'erreur**, ce qui a été fait est défait (copies supprimées, renommages remis
  en place).
- Destinations récentes : `recent_destinations` / `remember_destination` (fichier
  `destinations` du dossier de données, `[files] recent` au plus, disparues omises).
  Complétion de la saisie : `complete_dir` (sous-dossiers, casse ignorée, cachés
  seulement après un « . ») et `common_prefix`.
- Ligne de commande : `tri --copy|--move <image>...|<dossier> --to <dossier> [--no-cache]
  [--dry-run]`.
- **Le cache suit** (#508, 25/11/2026) : les aperçus, rendus et analyses déjà calculés
  suivent les images copiées ou déplacées (une carte copiée à la main, une sélection
  rangée ailleurs) au lieu d'être recalculés. Le nom d'une entrée du cache vient du nom,
  de la taille et de la date du fichier et des réglages, pas de son dossier : une copie de
  `tri` (date gardée) retrouve les mêmes noms, et `preview::carry` recopie (ou déplace)
  les entrées dans le rangement du nouveau dossier (`Cache::carry`), dans le fil de la
  copie, avec les copies pour la grille. Un rendu développé ne suit que si son sidecar
  suit (son état entre dans la clé). Case « Emporter les aperçus déjà calculés » dans la
  boîte (valeur proposée : `[files] carry_cache`), `--no-cache` en ligne de commande. Un
  dossier déplacé garde sa case « Emporter le cache » (tout son rangement suit).
- Interface : `y` (copier, *yank* de vim) et `Ctrl+X` (déplacer, « couper » ; `x` supprime,
  comme dans vim), sur la sélection,
  et boutons du clic droit ; boîte avec champ (Tab complète ; destinations récentes dans la liste du champ, flèches haut / bas pour choisir, comme les dossiers proposés ;
  dossier absent créé s'il n'en manque qu'un niveau), bascule copier / déplacer,
  progression pendant la copie (dans un fil : la fenêtre reste vivante). « Continuer en
  arrière-plan » (25/10/2026, issue n° 72) referme la boîte : la copie continue, sa
  progression est dans la barre d'état (un clic rouvre la boîte), la fin y est annoncée
  et le dossier relu ; les autres boîtes (renommer, supprimer…) restent utilisables, et
  plusieurs copies peuvent tourner ainsi (`TriApp::background_transfers`).

## Copier / déplacer un dossier (20/10/2026)

`plan_transfer_dir(dossier, dest, mode)` prépare la copie ou le déplacement d'un dossier
entier, sous-dossiers compris (`DirTransfer` : fichiers, sous-dossiers à créer, cible
`dest/nom`) ; `transfer_dir(plan, progress)` l'exécute. Le cache de `tri` gardé dans
le dossier (`.tri/cache`, #55, #378) ne suit pas : il se recalcule, et ses fichiers
temporaires allaient et venaient pendant la copie (#157 : « No such file ») ; après un
déplacement vers un autre volume, celui resté dans la source est supprimé. Le reste de
`.tri/` (les données du dossier : filtres, curseurs, couvertures, mémoire des notes)
suit ; un `.tri/` qui ne gardait que le cache n'est pas recréé.

- **Refusés** : un dossier dans lui-même ou un de ses sous-dossiers (`IntoItself`), là
  où il est déjà (`SameFolder`), par-dessus un dossier du même nom (`Exists`).
- **Déplacement sur le même volume** : un seul renommage, instantané.
- **Autre volume, ou copie** : sous-dossiers créés, copies vérifiées de chaque fichier
  (comme pour les images) ; pour un déplacement, les originaux ne partent qu'ensuite, et
  les sous-dossiers vidés avec eux. Un fichier apparu entre-temps dans la source y reste,
  avec ses dossiers. Sur une erreur, ce qui a été écrit est retiré.
- **Annulable** (`history::Step::TransferDir`) : un déplacement revient à sa place ; une
  copie n'est retirée que telle qu'on l'a laissée (rien d'ajouté ni de modifié depuis).
- Interface : panneau des dossiers, `Ctrl+C` (classique) / `y` (vim) et `Ctrl+X`, ou
  clic droit « Déplacer vers… » / « Copier vers… » ; la même boîte que pour les images.
  **Glisser-déposer** : un dossier, ou des images de la grille (la sélection si l'image
  glissée en fait partie), lâchés sur un dossier du panneau ouvrent cette boîte, remplie,
  qui confirme toujours ; copier en tenant **Option (⌥)** sur macOS (comme le Finder ;
  Ctrl + clic y est le clic droit), **Ctrl** ailleurs (Nautilus, Explorateur). Ce qu'on
  glisse, et copier ou déplacer, s'écrit sous le pointeur. Les emplacements (volume,
  dossier personnel, racine) ne bougent pas.
- Boîte (retour du 20/10/2026) : titre sans verbe (« Dossier « Séance » vers… », « 3
  images vers… »), le choix Déplacer / Copier, et **Valider** : le verbe n'apparaît qu'une
  fois. Destinations récentes comparées en chemins (`~/Images/` complété par Tab et
  `~/Images` ne font plus deux lignes). **À faire** : proposer de **fusionner** quand la
  destination contient déjà un dossier du même nom (refusé pour l'instant).

## Corbeille et annulation (18/10/2026)

`delete` renvoie les fichiers mis à la corbeille (`Trashed` : emplacement d'origine, et
de quoi les retrouver), `untrash` les remet en place (voir `history.md`). Sur macOS, la
mise à la corbeille passe par `NSFileManager` (emplacement exact renvoyé) plutôt que par
le crate `trash`, qui ne le donne pas.

`delete_plan` réécrit d'abord les XMP (`Rewrite::apply` : relu juste avant, un sidecar
modifié entre la boîte et la confirmation, par darktable par exemple, arrête tout avec
`FileError::Changed` et remet ceux déjà réécrits), puis supprime les fichiers. La
progression compte les deux.

`delete_with_progress(&Group, corbeille, progression)` : la même, avec (faits, total)
après chaque fichier. L'interface la lance dans un fil à part, avec une barre dans la
boîte (24/10/2026, issue n° 43 : une centaine d'images à la corbeille figeait la
fenêtre). Sous Linux et Windows, les fichiers partent un par un, puis la corbeille est
lue une seule fois (indexée par emplacement d'origine) pour retrouver de quoi les en
ressortir.

## Dossiers (18/10/2026)

`create_dir(parent, nom)`, `rename_dir(dossier, nom)` (même parent ; la casse seule peut
changer), `dir_contents` (fichiers et sous-dossiers, pour la confirmation),
`delete_dir(dossier, corbeille)` (tout le contenu ; à la corbeille, de quoi l'en
ressortir). Noms vérifiés comme pour les images (`check_name`). Annulables (voir
`history.md`). Dans l'interface (`TriApp::after_folder_change`), le travail de fond suit :
dossier ouvert supprimé, il se ferme et ses calculs s'arrêtent ; sous-dossier supprimé avec
« Sous-dossiers » coché, ses images quittent la liste ; rendus darktable d'un dossier
supprimé, interrompus (25/10/2026).

## Plusieurs dossiers d'un coup (#606, 26/11/2026)

Demandé par l'utilisateur : supprimer ou déplacer plusieurs dossiers sans les reprendre un
à un. Le choix vit dans le moteur (`places::Tree` : `toggle_selected`, `select_range`,
`toggle_visual`, `clear_selection`, `acting`) ; l'interface ne fait que le dessiner.

- **Souris** : Cmd/Ctrl+clic ajoute ou retire un dossier (au premier, le dossier ouvert,
  surligné, entre aussi dans le choix, comme dans le Finder), Maj+clic choisit la plage depuis
  le dernier cliqué (sinon le dossier ouvert) ; ni l'un ni l'autre n'ouvre le dossier. Un clic simple ouvre le
  dossier et finit le choix. Les dossiers choisis ont le fond accent ; le dossier affiché dans la grille, un fond
  gris neutre (accent s'il est aussi choisi), pour ne pas les confondre.
- **La grille montre leur union** (retour du 28/11/2026) dès que deux dossiers sont
  choisis : un dossier virtuel, comme « Toutes les photos » (`folder::chosen_dir`,
  `Folder::union` : chacun lu comme un dossier ouvert, sous-dossiers selon la case, une
  photo vue deux fois gardée une fois ; un dossier illisible laissé de côté), titré
  « Dossiers choisis », sans surveillance ni mémorisation pour le prochain lancement ;
  « Montrer dans son dossier » y ouvre le vrai dossier d'une photo. Le choix réduit à un
  ou vidé (Échap) ramène au dossier d'avant ; ouvrir un autre dossier quitte l'union
  (`TriApp::sync_chosen_folders`, qui ne suit que les changements du choix).
- **Clavier** (le panneau a le clavier, leader puis `h`) : les mêmes actions que dans la
  grille, `core.select.toggle` (Espace) et `core.select.visual` (Maj+Espace : les
  déplacements choisissent la plage) ; `core.view.back` (Échap) vide d'abord le choix.
- **Sur quoi agir** (`Tree::acting`) : le choix s'il y en a un, sinon la ligne pointée ;
  jamais un emplacement (volume, dossier personnel, favori en tête), qui ne se choisit
  d'ailleurs pas ; un dossier dont un
  parent est aussi choisi part avec lui. Clic droit ou glisser sur un dossier choisi :
  tout le choix ; sur un autre : lui seul.
- **Supprimer** : une confirmation avec les noms et le contenu total, `delete_dirs` (à la
  corbeille d'un coup : un seul pas à défaire, `Step::Trash`).
- **Copier / déplacer vers…** et glisser-déposer : une boîte (« 2 dossiers vers… »), un
  plan par dossier (`plan_transfer_dir`), exécutés l'un après l'autre avec une seule
  progression ; un seul pas à défaire (`Step::Many`, défait dans l'ordre inverse). Les
  favoris, les données de tri et l'index suivent toujours chaque dossier déplacé ; le cache
  seulement si « Emporter le cache » est cochée (revue du 14/12/2026 : décochée, les
  données de tri et l'index restaient aussi derrière).

## Renommage par lot (#439, 14/11/2026)

Plusieurs photos sélectionnées (marquées), `F2` ou « Renommer » dans la boîte du clic
droit ouvre le renommage par lot : un **gabarit** de champs entre accolades
(`tri::naming`), le **premier numéro**, et la liste en direct « ancien devient
nouveau ». Décidé avec l'utilisateur :

- champs : `{date}` (prise de vue, `2026-11-14`), `{time}` (`153012`), `{name}` (nom
  d'origine), `{n}` compteur (`{n:3}` = `001`), `{folder}` (nom du dossier en entier,
  `2026-11-14_Bleu_Jaune`), `{folder_short}` (sans la date en tête : `Bleu_Jaune` ;
  séparés le 15/11/2026 à la demande de l'utilisateur, `{folder}` perdait la date), `{camera}` (modèle de l'appareil) ; dans
  une valeur, `/`, `\` et `:` deviennent `-`, les blancs `_`. Les champs sous le gabarit
  sont des boutons qui l'y ajoutent au bout. `{date}`, `{time}` et `{camera}` sont lus
  dans les fichiers en fond à l'ouverture de la boîte (`naming::Fields::read`, ~10 ms par
  RAW) ;
- le compteur suit **l'ordre de la grille** (trier par date de prise de vue d'abord pour
  une numérotation chronologique) ;
- une photo compte une fois : sa paire RAW+JPEG, ses sidecars et ses clones darktable
  suivent comme pour un renommage simple (`files::photos`, `files::plan_batch` bâti sur
  `plan_rename`) ;
- **conflits refusés et montrés** : un nom déjà pris, donné à deux photos (comparé sans la
  casse) ou un champ sans valeur (pas de date de prise de vue) est écrit en rouge sur sa
  ligne, et « Renommer » reste grisé ; rien n'est écrasé, rien renommé à moitié ;
- un seul pas d'historique (« 3 photos renommées »), annulé d'un coup ; les marques
  suivent les nouveaux noms ;
- le gabarit proposé la première fois est `[files] rename_template`
  (`{date}_{folder_short}_{n:3}`), puis le dernier utilisé dans la session.

Donner à une photo le nom actuel d'une autre (décaler une numérotation d'un cran) est
refusé comme tout nom pris : passer par un gabarit intermédiaire.
