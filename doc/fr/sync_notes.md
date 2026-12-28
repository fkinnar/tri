# Module `sync_notes` : synchroniser les notes de deux copies d'un dossier

`src/sync_notes.rs` (#750, idée de l'utilisateur du 28/12/2026).

Les mêmes photos existent dans deux dossiers : une copie locale sur le portable, une
autre sur le NAS, une troisième sur une autre machine. On note dans l'une ; les sidecars
des autres sont en retard. Ce module envoie les notes à une autre copie, ou les en
reprend, **sans recopier les photos** et sans attendre une sauvegarde. C'est un premier
pas, déclenché à la main, vers la reprise d'un tri sur une autre machine (#736) : le NAS
sert de point de rencontre, les machines ne se parlent jamais.

## Ce qui est synchronisé

**Les notes seulement** dans cette première version : étoiles, drapeau (accepté /
rejeté), couleurs. Elles sont écrites comme une note posée dans `tri`
(`NoteBook::resolve`) : seuls ces champs changent, tout le reste d'un sidecar est gardé
(historique darktable, mots-clés…), la paire RAW+JPEG suit, et les règles habituelles
s'appliquent aux deux copies (`Sync::configure` : sidecars créés selon `[sidecars]`,
notes inscrites dans les images selon `[xmp] embed`).

Pas encore : les développements (une seconde phase du travail, avec plusieurs sidecars
par photo), les couvertures de piles, les versions. L'extension prévue est une liste de
cases à cocher dans la boîte.

## Retrouver les photos

Par leur **nom dans le dossier** (chemin relatif, sous-dossiers compris quand ils sont
affichés), et de **même taille** : un fichier de même nom mais d'une autre taille n'est
pas la même photo, il est laissé (`Plan::different`). Exception : les images où `tri`
peut inscrire les notes (JPEG, TIFF, PNG, WebP, HEIC), que cela fait grossir d'un côté ;
elles sont reconnues à leur nom seul.

Une photo présente d'un seul côté (supprimée ou renommée en face) est **seulement
signalée** (`Plan::only_here`, `Plan::only_there`). Les développements (clones, qui ont
leur propre sidecar) sont passés.

## Trois façons (`Mode`)

- **Fusionner** (`Mode::Merge`) : champ par champ. Ce qui n'a changé que d'un côté
  depuis la dernière synchronisation passe de l'autre ; un même champ changé des deux
  côtés est un **désaccord** (`Plan::clashes`) : rien n'est écrit pour cette photo, d'un
  côté comme de l'autre.
- **Ce dossier fait foi** (`Mode::Here`) : ses notes remplacent celles d'en face, même
  vides.
- **L'autre dossier fait foi** (`Mode::There`) : l'inverse.

Les modes « fait foi » ne sont pas un confort : deux copies notées chacune de leur côté,
qui se rencontrent pour la première fois, n'ont rien en commun à quoi comparer, et chaque
différence serait un désaccord (2800 photos dans le cas d'origine, où l'on sait quelle
copie est la bonne).

Une photo dont les sources se contredisent déjà dans une copie
([reconcile.md](reconcile.md)) n'a pas de notes sûres : en fusion, c'est un désaccord ;
si c'est la copie qui fait foi, elle est laissée ; si c'est l'autre, celle qui fait foi
tranche.

## La base commune

La fusion a besoin de savoir ce que les deux copies avaient en commun la dernière fois.
`Sync::remember` le retient par dossier, dans `sync.json` des données de tri
([store.md](store.md)) : le dernier dossier d'en face (`last`, repris par la boîte) et,
pour chaque dossier d'en face (`others`), les notes communes par photo. Seules les photos
aux notes **égales et sûres des deux côtés** y entrent ; une photo en désaccord garde ce
qui était retenu.

Sans base (jamais synchronisées), la fusion fait comme si les deux copies étaient parties
de rien : une copie jamais notée reçoit les notes de l'autre, et seules les photos notées
différemment des deux côtés sont des désaccords.

Après un « fait foi », les deux copies ont une base ; les fusions suivantes passent sans
désaccord tant qu'un seul côté change.

## Rien de perdu

Avant d'écrire, les sidecars qui vont changer sont copiés dans le dossier de données,
`sync-backup/<date>/here|there/…`, à leur place dans le dossier (jamais sur le disque
d'en face ; sans dossier de données, dans le `.tri/` du dossier). `[sync] backups` copies
sont gardées (10 ; 0 : aucune), les plus anciennes effacées. Pour revenir en arrière :
recopier ces fichiers à leur place. Les notes inscrites dans les images n'y sont pas.

## API

```rust
let mut sync = Sync::open(here, there, depth, convention, data)?;
sync.configure(&settings, &installed);
let plan = sync.plan(Mode::Merge);          // rien n'est écrit
let report = sync.apply(&plan, &settings.sync, &stop, &|done, total| {});
```

`Plan` : photos des deux côtés (`matched`), à écrire (`changes`, `here()`, `there()`),
désaccords, photos sans correspondance. `Report` : photos écrites de chaque côté,
erreurs, dossier de la copie de secours, arrêt demandé. `apply` retient la base à la
fin, et consigne le bilan au journal.

## En ligne de commande

```
tri <dossier> --sync-notes <autre dossier> [--trust here|there] [--dry-run] [--depth N]
```

Sans `--trust` : fusion. `--dry-run` annonce sans rien écrire (ni la base).

## Dans l'interface

« Synchroniser les notes avec une autre copie » (palette, clic droit sur le dossier
ouvert > Notes ; sans raccourci par défaut, `core.file.sync_notes`). La boîte
(`gui/src/sync_dialog.rs`) : le chemin de l'autre copie (complétion, « Parcourir… »,
repris de la dernière fois et alors lu aussitôt), les trois façons, puis le bilan avant
d'écrire. Lecture et écriture se font en fond (lire 2800 sidecars sur un NAS prend du
temps) ; changer de façon refait le bilan sans relire. À la fin : le bilan dans la barre
d'état, les notes du dossier relues si elles ont changé, et les photos laissées en
désaccord **sélectionnées dans la grille**, pour les retrouver.
