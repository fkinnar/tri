# Disponible hors ligne (`tri::offline`, #640)

Loin de chez soi avec le portable, le NAS n'est pas monté, le disque externe pas branché.
Un dossier marqué **disponible hors ligne** se **parcourt** quand même : panneau des
dossiers, grille, plein écran, filtres sur les notes, et **noter** ou **modifier ses
versions** (écrit au retour du disque). Rien d'autre de ce qui demande le fichier
lui-même : rendu RAW, 100 %, analyses nouvelles, export, actions sur les fichiers.

Étapes 1 à 3 de #640 : parcours, dossier préparé avant de partir, notes et versions
modifiées hors ligne.

## Marquer un dossier

Clic droit sur un dossier ou un emplacement du panneau, **Préférences** : **Disponible hors
ligne** (coché à droite quand il l'est ; action `core.folders.offline`, sans touche par
défaut). Ses sous-dossiers suivent : un sous-dossier d'un dossier marqué le montre coché et
grisé. Un petit disque à côté
du nom montre où est la marque.

Les marques sont dans le fichier `offline` du dossier de données (`[data] dir`), un chemin
par ligne (`offline::marked`, `offline::set_marked`). Marquer un dossier au-dessus d'autres
marques les remplace ; marquer dans un dossier marqué n'ajoute rien.

## Préparé avant de partir (étape 2)

Cocher **Disponible hors ligne** prépare le dossier tout de suite, en fond (une ligne dans
la barre d'état, avec son bouton d'arrêt ; `compute_tasks::Target::Offline`) :

1. le dossier et ses sous-dossiers (`[index] walk_depth` niveaux) sont notés dans l'index,
   même ceux jamais ouverts, avec les notes et les versions lues dans leurs sidecars
   (`index::note_sort_data`) : ils se parcourent aussi hors ligne. Chaque dossier est noté
   dès qu'il est lu (un disque parti au milieu garde ce qui a été lu), et la barre d'état
   compte les dossiers lus jusqu'au début des aperçus. Les dossiers système des NAS
   (`@eaDir`…) sont écartés. Le dossier ouvert continue ses calculs pendant ce temps (pas
   de pause, au contraire des autres calculs choisis) ;
2. leurs vignettes et aperçus manquants sont calculés (`compute::Kind::Previews` : aperçu
   boîtier d'un RAW, aperçu standard d'une image plate) ; ce qui est déjà là est sauté ;
3. quand leur cache est gardé sur le disque lui-même (« Données de tri sur ce disque »,
   #378), il est copié dans le cache central (`Cache::copy_to_central`, pas les 1:1) :
   sinon il partirait avec le disque.

Quand le disque d'un dossier marqué revient, le dossier est préparé de nouveau (photos
ajoutées ailleurs entre-temps) : seul ce qui manque est calculé.

## Disque monté mais lent

Un dossier déjà vu dont le disque est là mais tarde (NAS en Wi-Fi, iCloud) : au-delà du
délai d'attente (`[gui.folders] open_wait_ms`), sa grille montre tout de suite la liste
de la **dernière visite**, tirée de l'index (`Folder::known` : photos, développements,
notes ; vignettes et aperçus du cache), avec un mot dans la barre d'état. Le parcours du
disque continue ; sa liste remplace celle de l'index **sur place** (photos ajoutées ou
parties depuis, sélection et vue gardées), puis le dossier est noté dans l'index comme
d'habitude. D'ici là, **rien ne s'écrit** sur la foi de l'index : notes, versions,
actions sur les fichiers et annulation sont refusées, la barre d'état dit pourquoi
(`TriApp::provisional`). Un dossier que l'index ne connaît pas s'ouvre comme avant.

## Absent, pas disparu

`offline::is_absent(dir)` : le dossier n'existe pas et son volume non plus
(`purge::gone` faux : disque débranché, partage pas monté), ou c'est un **point de montage
vide** (un partage NFS pas monté laisse son dossier vide). Un dossier supprimé d'un disque
présent a disparu, il n'est pas absent.

`offline::is_offline(marks, dir)` : couvert par une marque (`offline::covering`) et absent.

Le panneau des dossiers vérifie les marques **en fond** (`Tree::check_absent`, une
vérification à la fois ; retour du 08/12/2026) : un partage NFS monté en `hard`, réseau
coupé, fait attendre indéfiniment tout accès, et la fenêtre se figeait sur F5. Une
vérification ainsi bloquée ne bloque que son fil ; la section suit à l'arrivée de la
réponse. Sous Linux, monter un tel partage avec `soft,timeo=50,retrans=2` (et
`x-systemd.mount-timeout=10` avec un automontage) fait plutôt échouer les accès au bout de
quelques secondes.

## D'où viennent les choses

| Quoi | D'où |
|---|---|
| Sous-dossiers (panneau) | l'index : dossiers des photos connues et dossiers vus (`Index::subdirs`) |
| Photos d'un dossier | l'index (`Folder::offline`), sur la profondeur de la case « Sous-dossiers » |
| Notes (étoiles, drapeau, couleurs) | l'index (`Index::notes_in`, notées quand le dossier était là) |
| Développements (clones darktable, copies RapidRAW, versions Greycard…) et leurs notes | l'index (`Index::developments_in`, notés au parcours) ; l'empreinte de leur rendu aussi (`develop::seed_render_stamps`) : leur aperçu développé en cache se retrouve |
| Versions (`tri:Versions`) | l'index (`Index::versions_in`, notées à chaque lecture ou écriture du sidecar) ; lues et écrites hors ligne par `journal::offline_versions` et `journal::record_offline_versions` |
| Vignettes, aperçus, analyses | le cache : leurs clés prennent la taille et la date connues de l'index (`cache::seed_stamps`), le fichier n'est jamais lu |

L'index note chaque dossier ouvert (voir [index.md](index.md)) : un dossier doit avoir été
ouvert une fois, disque présent, pour se parcourir hors ligne. Un dossier ouvert pendant
que son disque est absent n'est jamais écrit dans l'index (rien n'est oublié) :
`index::seen` passe un dossier dont aucune photo n'a pu être lue.

## Dans l'interface

- **Panneau des dossiers** : une section « Hors ligne » liste les dossiers marqués dont le
  disque n'est pas là, le nom estompé (il suit le thème), la raison au survol. Leurs
  sous-dossiers viennent de l'index.
- **Grille** : la vignette n'est **jamais estompée** (elle se juge comme les autres) ; un
  fin cadre la distingue, son survol dit pourquoi. De même dans « Toutes les photos » pour
  les photos d'un dossier marqué.
- **Plein écran** : l'aperçu que le cache a gardé, « hors ligne » dans la barre d'état.
- **Panneau EXIF** : « Hors ligne : son disque n'est pas là… » au lieu d'une erreur de
  lecture.
- **Notes** (étoiles, drapeau, couleurs ; la paire RAW+JPEG suit) : affichées tout de
  suite, gardées dans un journal jusqu'au retour du disque (voir plus bas), pas dans
  l'historique d'annulation.
- **Versions** (nouvelle, modifiée, supprimée, par défaut ; annulables comme d'habitude) :
  sur l'aperçu que le cache a gardé, gardées dans le même journal.
- **Refusé** (`Action::needs_files`) : actions sur les fichiers (renommer, déplacer,
  copier, supprimer, montrer, éditeur externe), export (versions comprises), envoi,
  développements, calculs. Leurs boutons sont grisés, la raison au survol ; au clavier, la
  barre d'état dit pourquoi.
- **Retour du disque** (surveillance des volumes, ou F5) : le dossier ouvert se relit sur
  le disque (`TriApp::follow_offline`) ; le départ du disque fait l'inverse.

## Notes et versions modifiées hors ligne (étape 3, `tri::journal`)

Une note sur une photo hors ligne va dans un journal du dossier de données
(`offline-notes.json`) : pour chaque photo, ses notes **d'avant** (celles connues à la
première note hors ligne) et **d'après** (la dernière posée). Elles s'affichent par-dessus
celles de l'index (grille, « Toutes les photos ») et survivent à un redémarrage.

Ses **versions** aussi : la liste `tri:Versions` d'avant et d'après, dans la même entrée.
Lire ou écrire cette liste (`xmp::read_list_of`, `xmp::write_list`) passe par le journal
tant que la photo est hors ligne : tout le reste de `tri` (recadrage, version par
défaut, annulation) ne voit pas la différence. Le développement darktable principal
partage la liste de sa photo (`journal::versions_key`).

Quand le disque d'un dossier marqué revient (ou au lancement, le disque déjà là), une
boîte **Modifications hors ligne** liste ses photos : notes et nombre de versions posés
hors ligne, sur le disque maintenant, et ce qui sera écrit. Chaque photo est fusionnée **champ par
champ** (`journal::merge`, comme pour [les sources des notes](notes.md)) : un champ changé
d'un seul côté est adopté ; changé des deux côtés différemment (noté ailleurs entre-temps,
dans darktable…), c'est un conflit, la valeur du disque gardée sauf si l'on clique celle
d'hors ligne. Les versions se jugent en bloc : la liste du disque inchangée depuis le
départ, celle d'hors ligne est écrite ; changée ailleurs aussi, c'est un conflit, de même
tranché d'un clic. Une case par photo (décochée : abandonnée) ; **Appliquer** écrit en
fond (`journal::write_all` : notes comme une note posée dans tri, puis versions), **Abandonner** (confirmé par un second
clic) vide le journal de ces photos, **Plus tard** garde tout pour la prochaine fois. Une
photo illisible, ou dont les propres sources se contredisent, reste dans le journal.

## Ménage du cache

Le ménage automatique (`purge::run`, [purge.md](purge.md)) ne touche jamais aux entrées du
cache d'un dossier marqué, même pas ouvert depuis longtemps. Vider le cache à la main, si.
