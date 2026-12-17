# Module `tri::developments` : les développements d'une photo

Décidé le 30/10/2026 : tout ce qui **rend** une photo est un *développement*, au même
niveau : le développement principal de **darktable** (son XMP, quand il a été écrit par
darktable) et ses **clones** (`IMG_01.RAF.xmp` sans image `IMG_01.RAF`), le principal de
**RapidRAW** (`IMG.RAF.rrdata`) et ses **copies virtuelles** (`IMG.RAF.<id>.rrdata`),
**RawTherapee** (`IMG.RAF.pp3`) et **ART** (`IMG.RAF.arp`, 31/10/2026 : un développement
principal chacun, pas de clones ; chemins `IMG@rt.RAF`, `IMG@art.RAF`), **Greycard**
(`IMG.RAF.gcd`, 05/12/2026 : l'original s'il est retouché, `IMG@gc.RAF`, et chacune de
ses versions, `IMG@gc-<id>.RAF`, toutes dans le même `.gcd`, voir `gcd.md`). Le
rendu LibRaw neutre, c'est la photo elle-même ; le JPEG boîtier est son affichage initial,
pas un développement. Les « versions » gardent leur sens dans `tri` : les recadrages.

## Un développement est une image de la grille

Un développement n'a pas de fichier image : il a un **chemin propre**, jamais sur le
disque, dans le dossier de la photo et avec son extension : `IMG@dt.RAF`, `IMG@dt-01.RAF`
(clone 1), `IMG@rr.RAF`, `IMG@rr-c33b94.RAF`. Le reste de `tri` (cache, notes, interface,
exports) le traite comme une image :

- les **pixels** sont ceux de la photo (`media::source(path)` rend le fichier à lire) ;
- les **notes** : un clone et une copie virtuelle ont les leurs, là où leur logiciel les
  lit (le XMP du clone, le `.rrdata` de la copie) ; un **développement principal a celles
  de la photo** (c'est la photo dans son logiciel), écrites dans chaque sidecar : le
  `IMG.RAF.xmp` partagé avec darktable et le `IMG.RAF.rrdata` de RapidRAW
  (`NoteBook::shared`, issue n° 234 du 31/10/2026 : avec le `.rrdata` à part, RapidRAW ne
  voyait pas les notes posées sur la photo). `tri` n'écrit que ses champs et ne crée
  jamais lui-même un `IMG_NN.RAF.xmp` ;
- le **rendu** est celui de son sidecar (`Engine::sidecar` le résout ; une copie RapidRAW
  passe par `--adjustments`).

Une photo qui a des développements d'un logiciel **n'a plus de rendu « développé » à
elle** pour ce logiciel (`Engine::sidecar(photo)` rend `None`) : son sidecar est celui du
développement, qui a sa vignette ; la photo reste le JPEG boîtier et le rendu LibRaw. Une
photo sans développement garde le comportement d'avant (`Maj+B` la développe à la
demande, `b` fait le tour des rendus).

## Fonctions

- `find(photo, names, images, is_darktable, is_rapidraw)` : les développements d'une
  photo d'après les noms des fichiers de son dossier, dans l'ordre : principal darktable
  (si son XMP décrit un développement : `is_darktable` lit son début, un historique non
  vide, `darktable:history_end` > 0 en attribut ou en élément ; **la seule règle**, la
  même que le rendu et le filtre depuis le 31/10/2026 : un XMP seulement importé dans
  darktable ou écrit par `tri` pour les notes n'en est pas un), clones par numéro (de darktable aussi : un `IMG_01.RAF.xmp`
  orphelin écrit par un autre logiciel, digiKam par exemple, n'est pas un clone),
  principal RapidRAW (si son `.rrdata` a des réglages : `is_rapidraw`,
  `rrdata::file_is_development` ; sans, c'est un sidecar de notes, 31/10/2026, voir
  `sidecars.md`), copies par identifiant. Un XMP de Lightroom, Capture One ou digiKam,
  ou un `.rrdata` d'image seulement notée, ne déclenche donc rien.
- **Registre** (global, rempli par `media::scan`) : `set_for(photo, developments)`
  remplace les développements connus d'une photo (un clone supprimé n'est plus connu),
  `register` en ajoute un ; `get(path)` rend le développement d'un chemin propre, `of(photo)`
  ceux d'une photo dans l'ordre, `has(photo, engine)` dit si elle en a un de ce logiciel,
  `order(path)` le rang d'un développement (pour trier).
- `Development::path()`, `own_file()` (le fichier qu'on peut supprimer sans toucher à la
  photo : clone, copie virtuelle, ou `.rrdata` du principal RapidRAW ; jamais le XMP du
  principal darktable, partagé avec la photo), `notes_in_rrdata()`.
- **Supprimer un développement** (décidé le 30/10/2026) : `removal()` dit ce que ça
  touche, `Removal::File` (le fichier propre, corbeille) ou `Removal::Strip` (principal
  darktable : son XMP réécrit **sans l'historique**, `xmp::strip_darktable`, tout ce que
  darktable y écrit sauf `colorlabels`, une note ; les notes restent et la photo n'a plus
  de développement). `Rewrite::strip(development)` prépare la réécriture (contenu avant et
  après, rien d'écrit), `apply()` / `revert()` l'écrivent ou la défont, en relisant le
  fichier juste avant : modifié entre-temps, rien n'est écrit (`false`). Côté darktable, sa
  bibliothèque garde l'historique tant qu'il ne relit pas le XMP (option « rechercher les
  XMP mis à jour au démarrage »). Le plan complet est dans `files.md` (`plan_delete`,
  `delete_plan`), l'annulation dans `history.md` (`Step::Developments`).
- `Development::rank(siblings)` : sa place pour l'étiquette, `Rank::Main`,
  `Rank::Clone(n)` (le numéro du fichier) ou `Rank::Copy(n)` (le rang de la copie virtuelle
  parmi celles de la photo, la première = 1 : l'identifiant ne dit rien).
- `latest(developments)` : le plus récent d'après la date de son sidecar.
- `preferred(data, dossiers)`, `prefer(data, development, on)` : le développement préféré
  d'une photo (couverture de sa pile), un par photo, retenu par nom dans les données du
  dossier (`choices.json`, voir [store.md](store.md)).

## Logiciels actifs seulement

`ActiveEngines` (filtre, même trait que les autres) retire les développements des
logiciels absents ou désactivés ; l'interface l'applique à la base de sa liste (retour
du 07/11/2026 : sans logiciel, ou darktable décoché, ses développements restaient en
grille, badge et pile compris). Le registre (`set_for`) les connaît toujours, et les
sidecars ne bougent pas : réactiver le logiciel les retrouve. Le filtre est côté
interface, pas dans le parcours du dossier : le registre est commun au programme, la
ligne de commande les garde tous.

## Ordre dans la liste

`media::compare` range un développement **avec sa photo**, juste après elle et avant
l'autre fichier de la paire : `IMG.RAF`, `IMG@dt.RAF`, `IMG@rr.RAF`, `IMG.JPG`, dans l'ordre
du registre (pas celui des noms propres : `IMG@dt-01` passerait avant `IMG@dt`, `IMG@dt`
après `IMG2`). Les tris par date (`sort`) donnent au développement la clé de sa photo.

## Dans l'interface

Voir `gui.md`, « Piles de développements » : une photo est une pile de ses développements,
repliée par défaut (couverture selon le rendu des vignettes du dossier, 31/10/2026 : la
photo en JPEG boîtier, le préféré ou le plus récent en « Couverture », le développement
principal d'un logiciel ; et « N dév. »), dépliable (`Maj+V`) ; `Maj+W` / `Maj+Q`
passent de l'un à l'autre, `Ctrl+Maj+V` replie toutes les piles, une pastille sur chaque
vignette dépliée replie à la souris (Alt+clic : en gardant ce développement en
couverture, 31/10/2026) ; en plein écran un développement montre son rendu, `b` montre
le JPEG boîtier à sa place (avant / après) ; `c` sur la photo (31/10/2026) la compare
côte à côte avec ses développements (voir « Comparaison côte à côte »).

En plein écran, ← / → vont **de photo en photo**, chacune sur son développement de
couverture, c'est-à-dire dans le rendu de la grille (04/11/2026, `Stacks::photo_range`,
`photo_cover`), en mode pile comme hors du mode pile ; les autres développements restent
à `Maj+W` / `Maj+Q`. La case « Passer en revue les développements » de la section Vue
(`[gui.view] review_developments`, décochée par défaut, retenue) fait passer ← / → par
chaque développement (hors du mode pile aussi, développements repliés compris,
05/11/2026 ; grisée, sans effet, quand la source est le JPEG boîtier : pour passer les
développements en revue, on affiche le RAW ou le développé), et masque la liste du développement de chaque photo, placée
sous elle sans titre (le rendu de la grille : la changer en plein écran change aussi la
grille). Au bout des développements d'une photo d'une rafale, la photo suivante de la
rafale (#285). La décocher sur un autre développement que la couverture, ou sur la
photo elle-même, ramène sur la couverture, là où ← / → reviennent ensuite (retour du
04/12/2026, `set_review_developments`).

## Export

Un développement est exporté par **son logiciel** (`Ctrl+E`, 31/10/2026 : les copies
RapidRAW par RapidRAW, les clones par darktable, quoi qu'on regarde), sous le nom que ce
logiciel donne à ses exports (`IMG_01`, `IMG_VC01`) ; voir `export.md`, « On exporte ce
qu'on regarde » et « Par RapidRAW ».

## Dans la barre d'état et en fond

La barre d'état compte les photos et, à part, leurs développements (« 12 images (10 RAW,
3 dév.) », 31/10/2026) ; les vignettes des développements se calculent en fond quel que
soit `[gui.grid] develop` (voir `gui.md`).

## Couverture dont le développement a changé (17/12/2026)

Idée de l'utilisateur : cloner dans darktable puis retoucher l'original par mégarde change
l'image du développement choisi comme couverture. Deux lectures possibles (on s'est trompé
de version, ou on a cloné pour garder une sauvegarde), impossibles à départager : la
couverture **reste** le développement choisi, mais `tri` le dit.

- La surveillance signale les sidecars dont le **développement** a changé, pas seulement
  une note (`watch::Changes::redeveloped`, d'après l'empreinte de rendu connue avant :
  `develop::known_render_stamp`).
- Ceux qui sont la couverture choisie de leur photo (`dev_preferred`) sont annoncés dans
  une boîte (`TriApp::covers_redeveloped`, `cover_changed_dialog`) : la vignette du
  développement (le nouveau rendu dès qu'il est fait), son nom, OK, et « Ne plus
  afficher », qui écrit `[gui] cover_changed_notice = false`.
- Une couverture automatique (le développement le plus récent, sans choix) n'est pas
  annoncée : elle suit déjà les changements. Taille de la vignette :
  `[gui.dialogs] picture_side` (aussi celle de la référence des palettes).
