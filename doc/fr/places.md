# Module `tri::places`

Emplacements proposés pour choisir un dossier, et arborescence des dossiers, **sans
interface** : l'interface graphique ne fait que dessiner les lignes de [`Tree::rows`] ; un
TUI ou un autre affichage pourra faire de même.

## Emplacements (`places()`)

| Nature | macOS | Linux et autres Unix | Windows |
|---|---|---|---|
| `Volume` | `/Volumes/*` | `/media/<USER>/*`, `/run/media/<USER>/*`, `/mnt/*` | lettres de lecteur `C:\`… |
| `Home` | `$HOME` | `$HOME` | `%USERPROFILE%` |
| `Root` | `/` | `/` | — |

Pourquoi pas seulement le dossier personnel : une carte SD est montée dans `/Volumes`
(macOS) ou `/media/<utilisateur>` (Linux), pas dans `~` (retour du 17/10/2026). La racine
donne l'arborescence complète. Les liens symboliques de `/Volumes` sont écartés
(`Macintosh HD` pointe vers `/`). Sous Linux, seuls les vrais points de montage
(`/proc/mounts`, `mounted_only`) sont des volumes : le dossier de montage d'un disque
éjecté peut rester dans `/media` (16/11/2026 : « disk » restait dans le panneau). L'OS et l'environnement sont injectés dans les fonctions
internes (`volume_dirs`, `home_dir`) pour être testés sur toutes les plateformes, comme
`settings::default_path`.

## Emplacements masqués (`PlaceSettings`, section `[places]`)

- `hide_backups` (défaut : vrai) : les volumes de sauvegarde **Time Machine** sont
  masqués, reconnus à leur **contenu** et pas à leur nom (choisi par chacun) :
  `backup_manifest.plist` à la racine (disque APFS), `Backups.backupdb` (disque HFS,
  volume des instantanés locaux `com.apple.TimeMachine.localsnapshots`). Vérifié sur la
  machine de développement (17/10/2026) : « TimeMachine » et les instantanés disparaissent,
  « Backup » (un disque ordinaire) et « Work » restent ;
- `exclude` : motifs comparés au **nom** (`"Backup"`) ou au **chemin** (`"/mnt/*"`), sans
  tenir compte de la casse, avec `*` et `?` (petite fonction `wildcard`, sans dépendance) ;
  s'applique à tous les emplacements (on peut masquer la racine) ;
- `places_filtered(&filtre)` ; `Tree::new(filtre, cachés)` garde le filtre pour
  `refresh`.

## Surveillance des volumes (`Monitor`)

Un disque ou une carte branchés apparaissent d'eux-mêmes (demandé le 17/10/2026) :
`Monitor::start(réglages, on_change)` relit la liste des emplacements toutes les
`[places] watch_ms` (2000 ms ; 0 : pas de surveillance) dans un fil d'exécution à part, et
appelle `on_change` seulement quand elle change. L'interface y répond par
`Tree::set_places` (ce qui était déplié le reste).

- **Pourquoi relire plutôt qu'écouter le système** : les notifications de montage
  diffèrent sur macOS, Linux et Windows et demandent une dépendance ; relire `/Volumes`
  coûte quelques appels système, pour au plus deux secondes de retard.
- **Pourquoi un fil à part** : un volume réseau qui ne répond plus peut bloquer une
  lecture plusieurs secondes ; c'est alors le fil qui attend, pas l'interface.
- La liste de départ est lue **avant** de lancer le fil : un volume branché juste après
  l'appel est bien signalé (course trouvée par le test).
- Arrêt à la destruction (`Drop`) : le fil est réveillé (`unpark`) et attendu, sans
  attendre la fin de l'intervalle.
- `Monitor::with_source(intervalle, source, on_change)` surveille une liste quelconque
  (tests : un dossier temporaire où l'on « branche » un volume).
- Vérifié sur macOS (17/10/2026) avec une image disque montée par `hdiutil attach` :
  apparition en moins de 2 s, disparition au `detach`.

## Supports pas montés (`unmounted_devices`, `mount`, #113)

Un système qui ne monte plus rien de lui-même (retour du 26/10/2026, Linux Mint : la
carte n'apparaissait que dans « Périphériques » du gestionnaire de fichiers) : sous
Linux, `places()` ajoute les supports branchés mais pas montés, lus par `lsblk -J -b -l`
(`parse_lsblk`) : partitions, ou disques sans partition, avec un système de fichiers
(ni swap, ni LUKS, ni LVM…), sur un support amovible (`RM`) ou branché à chaud
(`HOTPLUG` : les lecteurs de cartes USB se disent souvent fixes). Les anciennes versions
de `lsblk` écrivent booléens et nombres en texte, lus aussi. Ils deviennent des
emplacements `PlaceKind::Device` dont le chemin est celui du périphérique
(`/dev/sdb1`), nommés par leur volume, sinon par leur taille (« Support de 31,9 Go »).
macOS et Windows montent tout d'eux-mêmes : rien à ajouter.

`mount(device)` monte comme le gestionnaire de fichiers, sans mot de passe pour un
support amovible : `udisksctl mount -b` (Linux ; dossier lu dans sa réponse, « Mounted
/dev/sdb1 at /media/moi/X-T4 », sinon dans `/proc/mounts`), `diskutil mount` (macOS).
`eject` d'un support pas monté coupe son alimentation (`udisksctl power-off`).
Un support éjecté par `tri` qui reste listé (un lecteur de cartes intégré refuse de
couper l'alimentation : la carte est seulement démontée) est retenu pour la session
(`EJECTED`) : il disparaît du panneau et n'est jamais remonté d'office, jusqu'à ce qu'il
ne soit plus listé par `lsblk` (carte retirée ; remise, elle réapparaît). Retour du
07/12/2026 : il restait affiché, avec une icône d'éjection sans effet.
`[places] auto_mount` (activé par défaut, choix de l'utilisateur le 26/10/2026) : le `Monitor` monte de lui-même un
support **qui arrive** (un support démonté exprès ensuite reste démonté).

## Éjection (`eject(volume)`)

Avec l'outil du système (demandé le 17/10/2026) : `diskutil eject` (macOS) ; sous Linux,
`gio mount -e` (l'outil de l'environnement de bureau, comme le gestionnaire de fichiers),
sinon `udisksctl unmount` puis `power-off` sur le périphérique lu dans `/proc/mounts`
(`device_of`, espaces écrits `\040`) ; Windows (issue n° 192 : le verbe « Éjecter » de
l'explorateur lancé par PowerShell échouait sans rien dire) : l'API du système, méthode
de Microsoft (KB 165721) — ouvrir `\\.\E:`, le verrouiller (refusé tant qu'un fichier y
est ouvert, réessayé pendant `[places] eject_lock_ms`, 5 s, puis « volume en cours
d'utilisation » avec la raison), le démonter, autoriser le retrait, éjecter le support ;
un disque dont le support ne s'éjecte pas (disque dur USB) passe ensuite par le verbe
« Éjecter » (**à vérifier sous Windows**). Bloquant (de 0,4 s à quelques secondes) : l'interface l'appelle
dans un fil à part. En cas de refus (disque interne, fichier ouvert), le message du
système est renvoyé tel quel ; refusé parce qu'**occupé** (« target is busy »,
`DeviceBusy`, « dissented »…), réessayé `[places] eject_retries` fois (5) à
`eject_retry_ms` d'intervalle (1 s) : le 14/11/2026, tri lui-même tenait une clé où il
venait de déplacer un dossier (rendus en cours) ; l'interface ferme aussi le dossier
ouvert et arrête le lot de développements s'ils sont dessus. Un disque USB « fixe » (disque dur externe) s'éjecte comme
une carte, comme dans le Finder. Vérifié sur macOS avec une image disque : éjectée en
0,36 s ; volume absent : « diskutil : Failed to find disk ».

Les lignes d'emplacement de `Tree::rows` portent leur nature (`Row::kind`) et
`Row::ejectable` : seuls les volumes non **fixés** proposent l'éjection. `[places] fixed`
(mêmes motifs qu'`exclude`) désigne les disques externes toujours branchés (travail,
sauvegarde) ; `PlaceSettings::ejectable`, et `Tree::can_eject` à vérifier avant `eject`
(l'interface le fait au moment de confirmer).

## Déconnexion d'un partage (`disconnect(share)`, 25/11/2026)

Comme dans le Finder, une icône d'éjection à côté d'un partage réseau monté le
déconnecte, sans confirmation (rien n'est perdu : on se reconnecte) : `diskutil unmount`
(macOS) ; `gio mount -u` (Linux, montage GVFS), sinon `umount` (montage NFS ou CIFS de
l'utilisateur ; un montage de `/etc/fstab` réservé à l'administrateur est refusé, message
du système affiché) ; `net use <lettre> /delete` (Windows). `Tree::can_disconnect` : un
emplacement réseau, sauf iCloud Drive (`is_cloud_drive`). L'interface passe par le même
fil que l'éjection : dossier ouvert dessus fermé d'abord, résultat dans la barre d'état.

## Dossiers personnels et réseau (20/10/2026)

- **Dossiers habituels**, comme la barre latérale du Finder : Bureau, Documents,
  Téléchargements, Images, après le dossier personnel (`user_dirs`). Sous Linux, ceux de
  `~/.config/user-dirs.dirs` (`xdg-user-dirs` : « Bureau », « Images » sous Mint en
  français, chemin absolu permis) ; sinon les noms anglais. Absents : omis.
- **iCloud Drive** (`cloud_drives`, 20/11/2026 : caché dans `~/Library`, introuvable
  autrement), dans la section Réseau (choix de l'utilisateur) :
  `~/Library/Mobile Documents/com~apple~CloudDocs` sur macOS, `~/iCloudDrive` sous
  Windows, rien sous Linux. Absent : omis. Comme un partage, hors des disques internes.
- **Partages réseau** (`PlaceKind::Network`) : points de montage d'un système de fichiers
  réseau (SMB, AFP, NFS, WebDAV, SSHFS, rclone…), lus dans la sortie de `mount` (macOS)
  ou `/proc/mounts` (Linux) ; un partage monté dans `/Volumes` ou `/media` change de
  section, les autres (`/etc/fstab`, `~/nas`) s'ajoutent. Un montage automatique
  (`x-systemd.automount`) pas encore touché n'est qu'un `autofs` dans `/proc/mounts` : il
  compte comme partage quand `/etc/fstab` lui donne un système de fichiers réseau (sinon,
  au premier lancement, il tombait dans les périphériques). Sous Linux aussi les montages
  **GVFS** du gestionnaire de fichiers (`/run/user/<uid>/gvfs` : `smb-share:server=nas,
  share=photo` devient « photo (nas) ») ; un téléphone (`mtp`) ou un appareil photo
  (`gphoto2`) y est un volume. Pas d'éjection proposée pour un partage. Sous Windows,
  un lecteur réseau (lettre attribuée à un partage, `GetDriveTypeW` = `DRIVE_REMOTE`) va
  dans « Réseau » (28/10/2026).
- **Partages mémorisés** (28/10/2026, [servers.md](servers.md)) : `Tree::set_servers`
  ajoute ceux qui ne sont pas déjà là, à chaque relecture des emplacements ; sous
  Windows, leur chemin UNC (`\\nas\photo`, `PlaceKind::Network`) ; ailleurs, tant qu'ils
  ne sont pas montés, une ligne `PlaceKind::Server` (chemin = adresse `smb://`), grisée,
  qu'un clic rejoint, comme un support pas monté.

## Sous-dossiers (`subfolders(dir, hidden)`)

Triés par nom sans tenir compte de la casse ; dossiers cachés (`.xxx`) seulement si
`hidden` ; liens vers des dossiers suivis ; erreur si `dir` est illisible.

## Arborescence (`Tree`)

- **disques cloud** (`on_cloud`, 08/12/2026) : iCloud Drive, `~/Library/CloudStorage`,
  OneDrive, Dropbox, Google Drive, montages rclone, et les dossiers de `[places] cloud` ;
  le cache n'y est jamais gardé (voir [cache.md](cache.md)) ;
- rien n'est parcouru d'avance : un dossier est lu quand on le **déplie** (`expand`,
  `toggle`), puis gardé ; instantané même sur un NAS ;
- **lectures en fond** (16/11/2026 : un montage iCloud sous Linux figeait la fenêtre,
  « ne répond pas », jusqu'à la fermeture) : avec `Tree::new`, sous-dossiers d'un dossier
  déplié, dossiers relus (`reload`) et favoris présents sont lus dans des fils, attendus
  `[places] read_wait_ms` (150 ms : un disque local répond avant, comme sur place) ; au-delà,
  la ligne porte `Row::loading` (l'interface montre une roue), la liste d'avant reste
  affichée pendant une relecture, et `poll()` reprend les résultats (`set_wake` : appelé à
  leur arrivée, pour redessiner). Une lecture dépassée par une plus récente du même dossier
  est ignorée. `Tree::with_places` (tests) lit sur place ; `set_reader` remplace le lecteur
  (faux disque lent), `settle_for` attend les lectures en cours ;
- `rows()` : lignes visibles à plat (`Row { path, name, depth, expanded, error, loading,
  kind, ejectable, favorite, section }`), dans l'ordre d'affichage ; un dossier illisible
  déplié porte son erreur ;
- **sections** (demandé le 20/10/2026 : trié, et passer le moins possible par la
  racine) : `Section::Devices` (supports amovibles, montés ou non, #113), `Drives`
  (disques fixés, `[places] fixed` ; `PlaceSettings::section`), `Network` (partages réseau),
  `Offline` (dossiers disponibles hors ligne dont le disque n'est pas là,
  `PlaceKind::Offline`, #640 : voir [offline.md](offline.md)), `Personal` (dossier personnel et ses dossiers habituels), `Favorites`, puis seulement
  `System` (la racine, repliée tant qu'on ne l'ouvre pas) ; `PlaceKind::section`, et `Row::section` sur chaque ligne (les
  sous-dossiers prennent celle de leur emplacement) : l'interface dessine un titre et un
  trait à chaque changement de section ;
- **sections repliées** (27/10/2026) : `set_folded(section, bool)`, `is_folded` ; les
  lignes d'une section repliée quittent `rows()` (le curseur clavier les saute), son titre
  reste (`sections()` : les sections qui ont des lignes, repliées comprises) ;
  `Section::key()` donne un identifiant stable, pour retenir le repli ;
- `reveal(path)` : déplie les dossiers parents de `path` sous l'emplacement le plus précis
  qui le contient (un volume avant la racine), pour montrer le dossier ouvert ;
- `refresh()` : relit les emplacements (carte insérée) et les dossiers dépliés ;
  `reload()` : seulement les dossiers ;
- un même dossier présent sous deux emplacements (`/Volumes/SD` sous « Volumes » et sous
  la racine) est déplié aux deux endroits (état rangé par chemin).

## Recherche de dossiers (19/10/2026)

`/` ou Ctrl+F dans le panneau des dossiers. `parse_dir_query(texte, courant, home)` lit
d'où part la recherche : `~/…` du dossier personnel, `/…` de la racine ou du plus long
chemin existant tapé en tête (`/Volumes/Work/dehors`), sinon du dossier pointé ; le reste
est le motif, cherché en flou (`tri::fuzzy`) sur le chemin relatif. `walk_dirs` parcourt
en largeur (les plus proches d'abord), borné en profondeur (`[gui.folders]
search_depth`), sans dossiers cachés ni sauvegardes Time Machine, annulable.
`DirSearch` le fait en fond : résultats au fil de l'eau (`take`), `search_results` au
plus, arrêt quand on la lâche (nouvelle lettre). `home()` : le dossier personnel.

## Favoris (18/10/2026)

Dossiers choisis par l'utilisateur, montrés en tête de l'arborescence (avant les
volumes), rangés dans le dossier de données (`[data] dir`), fichier `favorites`, un
chemin par ligne, dans l'ordre d'ajout :

- `favorites(data)` : la liste, absents compris : un favori sur une carte ou un disque
  débranché revient quand le volume est remonté ;
- `set_favorite(data, dir, on)` : ajoute (à la fin) ou retire, renvoie la liste ;
- `rename_favorites(data, from, to)` : après un renommage, les favoris qui sont `from` ou
  dedans suivent ;
- **Nom d'un favori** (22/10/2026 : plusieurs dossiers « Sources » à des endroits
  différents) : sur sa ligne du fichier, après une tabulation (un fichier sans nom reste
  lu tel quel) ; `name_favorite(data, dir, nom)` (vide : le nom du dossier revient),
  `favorite_names(data)`, gardé quand on ajoute ou retire un autre favori et quand le
  dossier est renommé ; `Tree::set_favorite_names` l'affiche dans la section des
  favoris seulement (ailleurs, le dossier garde son nom) ;
- **Dépliage à part** (22/10/2026) : dans la section des favoris, un dossier se déplie
  indépendamment du même dossier dans l'arborescence (l'état déplié est rangé par
  (favoris ou non, dossier) ; les sous-dossiers lus restent partagés) ; une interface
  déplie une ligne par son rang, `Tree::toggle_row` ;
- `Tree::set_favorites(liste)` : lignes de profondeur 0 de nature
  `PlaceKind::Favorite` ; l'existence des dossiers est vérifiée là, et à chaque
  `set_places` / `refresh`, pas à chaque dessin (NAS lent) ; `Row::favorite` marque
  aussi le dossier là où il paraît dans l'arborescence.

Pas encore : réordonner les favoris (ordre d'ajout), suivre un renommage *défait*
(`u`) ou fait hors de `tri` (le favori disparaît alors de la liste, jusqu'à ce que le
dossier revienne).

## Curseur clavier (18/10/2026)

`Tree` garde une ligne pointée au clavier (panneau des dossiers façon tmux, voir
`gui.md`) : `cursor` (rang dans `rows`), `cursor_path`, `set_cursor`, `point_at`,
`move_cursor`, `cursor_to_end`, `cursor_right` (déplie ; déjà déplié : premier
sous-dossier), `cursor_left` (replie ; déjà replié : dossier parent). Le curseur retient
son rang et son dossier : un dossier peut paraître sous deux emplacements (le rang
départage), et des lignes peuvent paraître au-dessus (le dossier retrouve la ligne). Dans
le moteur, pour un futur TUI.

