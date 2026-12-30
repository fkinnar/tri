# Module `tri::watch` : surveillance du dossier ouvert

Demandée pour la V1 (18/10/2026, « un vrai confort ») : des images copiées dans le dossier
ouvert (export, déchargement par un autre outil, prise de vue connectée), retirées ou
modifiées, et des notes posées ailleurs (darktable…) apparaissent d'elles-mêmes, sans F5.

## Scrutation plutôt que notifications

`FolderWatch` relit la liste du dossier (images et sidecars XMP, avec taille et date de
modification ; le reste est ignoré) toutes les `[watch] interval_ms` (1000 ms par
défaut, 0 : pas de surveillance), dans un fil à part. Choix assumé plutôt que le crate
`notify` (FSEvents, inotify…) : aucune dépendance, et le même comportement sur un disque
local, une carte SD ou un partage réseau, où les notifications du système manquent
souvent. Même principe que la surveillance des volumes (`places::Monitor`). Coût : une
lecture du dossier par seconde (quelques millisecondes pour quelques milliers de
fichiers en local). Sur un partage lent, une lecture peut prendre des minutes (GVFS sous
Linux, un aller-retour réseau par fichier) : la suivante attend alors d'autant, pour ne
jamais passer plus de `[watch] max_share` % du temps à relire (10 % : une lecture de
3 s attend 27 s ; `Pace::wait_after`, 29/10/2026).

Dossier ouvert avec ses sous-dossiers (case du panneau, 20/10/2026) :
`FolderWatch::start_depth` / `Snapshot::of_depth` regardent les mêmes niveaux que la
grille, dossiers cachés écartés comme dans `media::scan`.

## Un signal par changement, une fois le dossier stable

Un changement n'est signalé que quand deux lectures successives sont identiques : une
copie de 500 fichiers en cours, ou un fichier dont la taille grandit, ne donne qu'un
signal, à la fin. Le signal (`Changes`) liste les images et les sidecars ajoutés,
retirés ou modifiés depuis le signal précédent. Un sidecar qui ajoute ou retire un
**développement** compte comme une image (la liste est à relire : une vignette de plus
ou de moins) : clone darktable, copie virtuelle RapidRAW, `.rrdata` principal ou profil
`.pp3` / `.arp` créé avec des réglages (`development_photo`) ; et un sidecar principal
**modifié** qui en devient un (`became_development`, 31/10/2026 : XMP réécrit par
darktable, puis `.rrdata` et profils RawTherapee / ART remplis après la note qui les a
créés ; sans ça, la pile ne les voyait qu'à la réouverture du dossier). Un sidecar réduit
aux notes reste un simple changement de sidecar.

`FolderWatch::sync()` reprend l'état actuel pour référence sans rien signaler : après un
changement fait par `tri` lui-même (note, renommage, corbeille, dossier relu), déjà pris
en compte. Le relevé est fait par le fil de la surveillance, tout de suite, et `sync()`
rend la main sans attendre (16/11/2026 : relevé sur place, chaque note posée sur un
montage iCloud figeait l'interface) ; un relevé commencé avant la demande est refait.

## Dans l'interface

- images changées : le dossier est relu, la sélection reste sur la même image ;
  message « dossier relu » dans la barre d'état ;
- sidecars seulement : `NoteBook::reload_sidecars` relit les notes des seules images
  concernées (`IMG.RAF.xmp` → `IMG.RAF`, `IMG.xmp` → `IMG.RAF` et `IMG.JPG`) et renvoie
  celles qui ont vraiment changé : rien quand c'est `tri` qui vient d'écrire. Le filtre
  sur les notes et les couvertures des piles sont alors revus. Dans l'interface, **hors
  de son fil** depuis le 25/11/2026 (le dernier accès disque connu qui y restait : un NAS
  ou iCloud froid figeait la fenêtre) : `plan_reload` choisit les images, sans disque ;
  `SidecarReload::read` lit dans un fil à part ; `apply_reload` applique, sauf aux images
  notées dans `tri` entre-temps (leur note, plus récente, l'emporte) ou d'un autre dossier
  ouvert depuis. Des sidecars arrivés pendant une relecture sont relus à sa suite.

La surveillance repart à chaque dossier ouvert, ou si l'intervalle change dans les
réglages. Son état de départ est relevé avec les notes, en fond (`folder::Loading`), puis
donné à `FolderWatch::start_from` : relevé au démarrage de la surveillance
(`start_depth`), c'était un accès disque par fichier dans le fil de l'interface
(issue n° 15).

## Au retour dans la fenêtre, et développements refaits (30/12/2026)

Retour de l'utilisateur : un développement affiné dans darktable, `tri` resté ouvert, ne
montrait son nouveau rendu qu'après avoir changé le rendu affiché de la grille. Deux
compléments :

- **Sidecar modifié ailleurs : le lot de la grille repart**
  (`TriApp::sidecars_changed_elsewhere`). Le rendu périmé était bien oublié, mais seul un
  changement de rendu ou de dossier relançait le lot qui le refait. Ce qui est à jour
  n'est pas refait.
- **`FolderWatch::check_now()`** : un relevé tout de suite, sans attendre l'intervalle ni
  l'espacement d'un disque lent ; le relevé qui confirme le changement (dossier stable)
  suit après un intervalle au plus. L'interface l'appelle quand la fenêtre **reprend le
  focus** : on revient souvent d'un logiciel qui vient d'écrire des sidecars, et sur un
  NAS le relevé suivant pouvait être à des dizaines de secondes.
- **`[gui.grid] develop_unfocused`** (vrai par défaut) : décoché, le lot de la grille
  attend que la fenêtre ait le focus (`TriApp::auto_develop`), pour laisser les
  ressources d'une petite machine au logiciel où l'on travaille ; un lot déjà lancé se
  termine.

## Développement changé ou note changée (17/12/2026)

`Changes::redeveloped` : parmi les sidecars modifiés, ceux dont le développement n'est
plus celui d'avant. Le fil de la surveillance relève l'empreinte de rendu connue
(`develop::known_render_stamp`) avant d'oublier les relevés, puis la recalcule
(`develop::render_stamp`, lecture du sidecar hors du fil de l'interface). Un sidecar
jamais rendu ni montré, ou supprimé, n'y est pas. L'interface s'en sert pour annoncer une
couverture refaite ailleurs (`doc/fr/developments.md`).
