# Module `tri::cache`

Cache persistant sur disque des images calculées : vignettes, aperçus standard, rendus 1:1.
Le principe et les choix (trois niveaux, half_size, emplacement central) sont décrits dans
`CLAUDE.md`, section « Aperçus et cache ». Ce module ne fait que **stocker et retrouver** ; il
ne calcule rien. La file de travail qui le remplit en tâche de fond viendra par-dessus.

## Organisation sur disque

```
<racine>/
└── v5/                      version du format (FORMAT_VERSION)
    ├── thumbnail/
    │   ├── 8c41…07/         un dossier de photos (début du hash de son chemin)
    │   │   ├── .source      ce dossier de photos, en clair
    │   │   └── 3f9a…e1.jpg  une entrée = un JPEG qualité 90
    │   └── …
    ├── embedded/            aperçus tirés du JPEG du boîtier (RAW seulement)
    ├── standard/
    ├── embedded-full/       JPEG embarqué à sa taille d'origine (1:1 du JPEG boîtier)
    ├── full/
    └── exposure/            analyses d'exposition (.bin, ~14 Ko : histogrammes, masque)
```

- **Un fichier par entrée**, sans base de données ni index : l'état du cache *est* le contenu
  du dossier. Rien à reconstruire, rien à corrompre au-delà d'un fichier.
- **Un sous-dossier par dossier de photos** (23/10/2026, format `v2`) : son nom est le
  début (16 caractères) du hash du chemin du dossier des photos. Vider le cache d'un
  dossier (`clear_folder`, `tri <dossier> --clear-cache`) supprime ce sous-dossier dans
  chaque niveau, sans devoir recalculer les clés : elles dépendent des réglages, et la
  taille de l'aperçu standard de l'écran, que la ligne de commande ne connaît pas.
  Avant, les sous-dossiers étaient les 2 premiers caractères du hash de l'entrée.
- **`v5/`** : changer le format (ou l'algorithme de clé) se fait en incrémentant
  `FORMAT_VERSION`. Les anciennes entrées deviennent invisibles ; les formats précédents
  listés dans `OLD_FORMATS` (`v1/` à `v4/`) sont supprimés en fond à l'ouverture du cache.
  `v3` (24/10/2026) : clé sans le dossier, fichier `.source` (voir plus bas). `v4`
  (25/10/2026) : date de modification au quart d'heure près (voir la clé). `v5`
  (19/11/2026) : date de modification à 2 s près (voir la clé).

## Cache sur le disque des photos (24/10/2026, issue n° 55)

Trois places possibles pour le cache d'une photo :

- **chez l'utilisateur** (ci-dessus) : photos qui ne bougent pas ;
- **à la racine d'un disque amovible** : un disque de transfert, branché sur plusieurs
  ordinateurs ;
- **dans un dossier** : un dossier qu'on déplace.

Les deux derniers sont un même mécanisme, l'interrupteur « garder les données de tri
ici » de [store.md](store.md) (11/11/2026, issue n° 378 : le cache et les données des
dossiers ensemble, tout ou rien) : sa racine garde le cache de toutes les photos en
dessous, sous-dossiers compris, dans `.tri/cache` (`disk_dir(racine)` ; `.tri-cache`
avant, renommé à l'ouverture), avec la même organisation
(`.tri/cache/v5/<niveau>/<dossier>/`), mais le dossier est repéré par son chemin
**relatif** à la racine (écrit avec des `/` sur tous les systèmes). Monté ailleurs
(`/Volumes/T7` sur un Mac, `/media/u/T7` sous Linux), le disque retrouve son cache.
`Cache::disk_of(dossier)` est la racine de l'interrupteur (`store::holder` : le
`.tri/keep` le plus proche en remontant, gardé en mémoire par dossier, oublié à chaque
changement).

**Jamais sur un disque cloud** (retour du 08/12/2026) : iCloud Drive, Google Drive,
OneDrive, Dropbox, les montages rclone et les dossiers de `[places] cloud`
(`places::on_cloud`) se synchronisent fichier par fichier, et des milliers de petits
fichiers de cache sont leur pire cas. Là, l'interrupteur ne garde que les données de tri
dans `.tri/` ; `disk_of` donne `None` et le cache reste central (`use_disk` ne fait que
poser l'interrupteur). Un `.tri/cache` resté d'avant sur un tel disque revient dans le
cache central à l'ouverture de son dossier (`Cache::leave_cloud`).

- `use_disk(racine)` : pose l'interrupteur (`store::keep` : les données des dossiers
  passent dans leur `.tri/`) et **déplace** dans `.tri/cache` les entrées déjà calculées
  (cache central, ou cache plus haut) : rien n'est recalculé ;
- `release_disk(racine)` : l'inverse, les entrées vont où leurs photos les attendent
  désormais (cache plus haut, sinon chez l'utilisateur), l'interrupteur est retiré
  (`store::release` : les données repartent dans le dossier de données) ;
- `copy_to_central(dossier)` (#640) : **copie** dans le cache central les entrées gardées
  sur un disque pour les photos de `dossier` et de ses sous-dossiers (pas les 1:1, celles
  déjà copiées sautées), pour qu'un dossier disponible hors ligne se voie encore quand son
  disque n'est pas là (voir [offline.md](offline.md)) ;
- `disk_usage(racine)` / `clear_disk(racine)` (10/11/2026) : place de tout ce que garde
  `.tri/cache`, et son vidage (entrées de photos disparues comprises) ; l'interrupteur
  demeure, le cache reste gardé là, les données des dossiers ne sont pas touchées ;
- `relocate(de, vers)` : après le déplacement ou le renommage d'un dossier, ses entrées
  le suivent (un cache dans le dossier même est parti avec lui) ;
- `apply(location, dossier, amovibles)` : le réglage `[cache] location` (`user`, `disk`,
  `folder`) appliqué à un dossier ouvert dont le cache est encore chez l'utilisateur ;
  un choix déjà fait est respecté (`wanted_root`, `places::removable_roots`).

Le fichier `.source` de chaque dossier d'entrées (chemin absolu au centre, relatif sur un
disque) permet ces déplacements sans connaître les réglages. Vers un autre disque, copie
puis suppression ; une entrée déjà présente à l'arrivée est gardée. Les niveaux 1:1 d'un
`.tri/cache` ne sont pas limités par `zoom_max_mb`, et `--cache-usage` ne compte que le
cache central. Disques FAT32 : la date de modification y est en heure locale, décalée
par un changement d'heure ou de fuseau ; la clé n'en dépend plus depuis `v4` (voir la clé).

### Emplacement par défaut : `default_dir()`

| Système | Dossier |
|---|---|
| Linux / Unix | `$XDG_CACHE_HOME/tri` si la variable est un chemin absolu, sinon `~/.cache/tri` |
| macOS | `~/Library/Caches/tri` |
| Windows | `%LOCALAPPDATA%\tri` |

Le cache n'est **jamais écrit à côté des photos** : cartes SD, disques en lecture seule, NAS.
Ces dossiers sont ceux que les systèmes prévoient pour des données recalculables : exclus des
sauvegardes Time Machine sous macOS, nettoyables par l'utilisateur.

## Les clés : `Key::new(source, level, params)`

Une clé est un hash **BLAKE3** (256 bits, en hexadécimal) de :

1. la version du format ;
2. le **nom** du fichier source (depuis `v3` ; le dossier, lui, choisit le rangement : le
   cache peut ainsi changer de place sans rien recalculer) ;
3. sa **taille** et sa **date de modification** (nanosecondes), réduite au reste de sa
   division par 15 minutes (depuis `v4`, issue n° 74) : un disque FAT32 note ses dates
   en heure locale, et le passage à l'heure d'hiver les décalait toutes d'une heure, donc
   tout le cache d'une clé USB était recalculé. Changements d'heure et fuseaux décalent
   toujours d'un multiple de 15 minutes ; une vraie modification change la taille, ou la
   date d'autre chose. Ce reste n'est gardé qu'**à 2 secondes près** (depuis `v5`) :
   FAT32 note les dates à 2 s près (exFAT au centième), et un dossier emporté avec son
   cache sur une clé FAT32 perdait ses fractions de seconde, donc tout son cache. Linux et
   macOS tronquent à la tranche de 2 s, Windows arrondit à la suivante : une entrée
   absente est aussi cherchée sous la clé de la tranche précédente ;
4. le **niveau** (`Thumbnail`, `Embedded`, `Standard`, `EmbeddedFull`, `Full`) ;
5. les **paramètres** de calcul, une chaîne libre fournie par l'appelant (ex.
   `"half=1;side=2560"`).

Conséquences :

- **fichier modifié** (retouché, réécrit) ⇒ nouvelle clé ⇒ recalcul automatique ;
  taille et date sont relevées **une fois** par fichier puis retenues (`cache::stamp`,
  29/10/2026 : sur un NAS, chaque relevé attendait derrière les RAW lus par le moteur,
  et l'interface en faisait des milliers, jusqu'à 37 s figée) ; la surveillance du
  dossier oublie les relevés des fichiers changés (`forget_stamps`), l'ouverture d'un
  dossier ceux de ses fichiers (`forget_stamps_under`). Même chose pour les sidecars des
  logiciels de développement (`develop::stamp`, `darktable_sidecar`). Pendant le dessin
  de la grille, les relevés manquants sont **différés** (`defer_stamps`, `lookup_stamp`) :
  faits par un fil à part **par disque** (`disk_of` : point de montage de `/proc/mounts`
  sous Linux, chaque partage GVFS à part, `/Volumes/<nom>` sur macOS, lettre de lecteur
  sous Windows ; retour du 09/12/2026 : avec un seul fil, un NAS figé bloquait les relevés
  de tous les dossiers, plus aucune vignette, même locale), l'interface redessinée à leur
  arrivée (`on_stamps_read`) ; la
  vignette arrive une image plus tard au lieu de figer la page (encore 0,4 à 3 s à chaque
  page sur un NAS). Les lectures des sidecars de darktable (développement ou non,
  empreinte du rendu) aussi (`deferring`, `defer_job`) : un niveau de vignette calculé
  pendant qu'une lecture était différée n'est pas retenu (`deferred_misses`). Les
  actions, elles, gardent des relevés exacts ;
- **réglages changés** (taille d'aperçu, balance des blancs…) ⇒ idem, à condition que
  l'appelant les inclue dans `params` ;
- **dossier déplacé ou renommé** ⇒ le cache n'est plus retrouvé, sauf s'il le suit
  (`relocate` : renommage et déplacement depuis `tri`, case « Emporter le cache ») ou
  s'il est dans le dossier (`.tri/cache`) ; vérifier le contenu imposerait de relire
  chaque RAW de ~30 Mo ;
- l'ancienne entrée n'est **pas supprimée** : elle reste jusqu'au vidage ou à l'éviction.

Chaque champ est préfixé par sa longueur avant d'être hashé : (`ab`, `c`) et (`a`, `bc`) ne
peuvent pas produire la même clé.

Pourquoi BLAKE3 plutôt que le `DefaultHasher` de la bibliothèque standard : ce dernier ne
garantit pas un résultat identique d'une version de Rust à l'autre, ce qui invaliderait le
cache à chaque mise à jour du compilateur. Un test unitaire (`key_hash_is_stable`) fige une
valeur de référence pour détecter tout changement accidentel.

### Petites copies pour la grille (11/11/2026)

Une vignette en rendu RAW (`Standard`) ou développé (`Developed`) relisait tout l'aperçu
(2560 px) pour le réduire, ~30 ms chacune : au lancement, la grille se remplissait une à
une. La première réduction est désormais gardée à côté de l'entrée (`preview::grid_key` :
la clé de l'entrée avec `;grid=<côté>`, donc une entrée changée change sa copie aussi), au
même niveau : vidée et comptée avec elle. Les lancements suivants lisent la petite copie
(~1 ms).

## API de `Cache`

| Méthode | Rôle |
|---|---|
| `Cache::open(root)` | Ouvre un cache dans `root`, en créant les dossiers si besoin |
| `Cache::open_default()` | Idem à `default_dir()` |
| `with_quality(q)` | Même cache, qualité JPEG `q` (1 à 100, défaut `DEFAULT_JPEG_QUALITY` = 90) pour les entrées écrites désormais ; hors de la clé, voir [settings.md](settings.md#réglages-et-cache) |
| `contains(&key)` | L'entrée existe-t-elle ? (sans la décoder) |
| `get(&key) -> Option<Bitmap>` | Lit et décode l'entrée |
| `get_bytes(&key)` / `put_bytes(&key, &bytes)` | Entrée binaire d'une analyse (`Level::Exposure`, `Level::Sharpness`, fichier `.bin`), même écriture atomique ; `Level::is_image` distingue les deux sortes |
| `quality()` | La qualité JPEG du cache ; les aperçus développés que `tri` réduit lui-même (RapidRAW, Greycard, profils) l'utilisent aussi (`develop::set_preview_quality`, revue du 14/12/2026 : ils ignoraient `[cache] jpeg_quality`) |
| `put(&key, &bitmap)` | Écrit l'entrée (JPEG à la qualité du cache, via [`jpeg`](jpeg.md) : 4:4:4 pour le 1:1, 4:2:0 ailleurs), en écrasant l'ancienne |
| `remove(&key)` | Supprime une entrée (sans erreur si absente) |
| `clear(Some(level))` / `clear(None)` | Vide un niveau / tout le cache |
| `clear_folder(dossier, niveau)` | Vide les entrées des images de `dossier` (pas de ses sous-dossiers), un niveau ou tous, quels que soient les réglages avec lesquels elles ont été calculées ; renvoie ce qui a été libéré |
| `usage(level) -> Usage` | Octets et nombre d'entrées d'un niveau |
| `evict(level, max_bytes) -> Usage` (branché le 17/10/2026 : `EngineSettings::trim_cache` limite chaque niveau 1:1 à `[cache] zoom_max_mb`, au démarrage de l'interface dans un fil à part et à la fin de `tri --previews` ; jusque-là, les 1:1 s'accumulaient sans limite) | Supprime les entrées les moins récemment utilisées jusqu'à `max_bytes`, renvoie ce qui a été libéré |

### Robustesse

- **Écriture atomique** : `put` écrit dans un fichier temporaire du même dossier
  (`<hash>.jpg.<pid>-<n>.tmp`), le synchronise sur disque, puis le renomme. Un lecteur voit
  l'ancienne entrée ou la nouvelle, jamais une moitié, même si le programme est tué en
  pleine écriture. Les temporaires orphelins sont ignorés par `usage` et `evict`.
- **Auto-réparation** : une entrée illisible (JPEG tronqué, disque abîmé) est supprimée par
  `get`, qui renvoie `None` : l'appelant la recalcule comme une entrée absente.
- **Partage** : `Cache` ne garde aucun état en mémoire (juste le chemin). Il est `Clone`,
  utilisable depuis plusieurs threads, et même plusieurs processus, sur le même dossier.
- **Dernier usage** : pour un 1:1 (seuls niveaux évincés), `get` remet à jour la date de
  modification du fichier. `evict` s'en sert comme date de dernier usage, ce qui évite
  d'avoir à tenir un index. Pas ailleurs (issue n° 74) : une écriture par lecture
  ralentissait tout sur une clé USB.

## Tailles et performances

JPEG qualité 90 : quelques dizaines de Ko pour une vignette de 400 px, de l'ordre de 0,5 à
1 Mo pour un aperçu de 2560 px, 10 à 15 Mo pour un 1:1 de 26 Mpx. Ces chiffres sont
indicatifs et seront mesurés quand la file de travail remplira le cache.
