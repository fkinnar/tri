# Disponible hors ligne (`tri::offline`, #640)

Loin de chez soi avec le portable, le NAS n'est pas monté, le disque externe pas branché.
Un dossier marqué **disponible hors ligne** se **parcourt** quand même : panneau des
dossiers, grille, plein écran, filtres sur les notes. Rien de ce qui demande le fichier
lui-même : rendu RAW, 100 %, analyses nouvelles, notes, actions sur les fichiers.

Étapes 1 et 2 de #640 : parcours en lecture seule, et dossier préparé avant de partir. À
venir : un journal des modifications faites hors ligne, écrites au retour du disque.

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
   même ceux jamais ouverts : ils se parcourent aussi hors ligne. Chaque dossier est noté
   dès qu'il est lu (un disque parti au milieu garde ce qui a été lu), et la barre d'état
   compte les dossiers lus jusqu'au début des aperçus ;
2. leurs vignettes et aperçus manquants sont calculés (`compute::Kind::Previews` : aperçu
   boîtier d'un RAW, aperçu standard d'une image plate) ; ce qui est déjà là est sauté ;
3. quand leur cache est gardé sur le disque lui-même (« Données de tri sur ce disque »,
   #378), il est copié dans le cache central (`Cache::copy_to_central`, pas les 1:1) :
   sinon il partirait avec le disque.

Quand le disque d'un dossier marqué revient, le dossier est préparé de nouveau (photos
ajoutées ailleurs entre-temps) : seul ce qui manque est calculé.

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
- **Refusé** (`Action::needs_files`) : notes, versions, actions sur les fichiers
  (renommer, déplacer, copier, supprimer, montrer, éditeur externe), export, envoi,
  développements, calculs. Leurs boutons sont grisés, la raison au survol ; au clavier, la
  barre d'état dit pourquoi.
- **Retour du disque** (surveillance des volumes, ou F5) : le dossier ouvert se relit sur
  le disque (`TriApp::follow_offline`) ; le départ du disque fait l'inverse.

## Ménage du cache

Le ménage automatique (`purge::run`, [purge.md](purge.md)) ne touche jamais aux entrées du
cache d'un dossier marqué, même pas ouvert depuis longtemps. Vider le cache à la main, si.
