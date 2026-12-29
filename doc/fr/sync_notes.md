# Module `sync_notes` : synchroniser les notes et les développements de deux copies d'un dossier

`src/sync_notes.rs` (#750, idée de l'utilisateur du 28/12/2026).

Les mêmes photos existent dans deux dossiers : une copie locale sur le portable, une
autre sur le NAS, une troisième sur une autre machine. On note ou on développe dans l'une ; les
sidecars des autres sont en retard. Ce module envoie ce travail à une autre copie, ou
l'en reprend, **sans recopier les photos** et sans attendre une sauvegarde. C'est un premier
pas, déclenché à la main, vers la reprise d'un tri sur une autre machine (#736) : le NAS
sert de point de rencontre, les machines ne se parlent jamais.

## Ce qui est synchronisé

Deux choses, indépendantes : les notes, et les développements (plus bas).

**Les notes** : étoiles, drapeau (accepté / rejeté), couleurs. Elles sont écrites comme une note posée dans `tri`
(`NoteBook::resolve`) : seuls ces champs changent, tout le reste d'un sidecar est gardé
(historique darktable, mots-clés…), la paire RAW+JPEG suit, et les règles habituelles
s'appliquent aux deux copies (`Sync::configure` : sidecars créés selon `[sidecars]`,
notes inscrites dans les images selon `[xmp] embed`).

Les notes d'un **clone** ou d'une copie virtuelle présents des deux côtés suivent comme
celles d'une photo (ils ont leurs propres notes ; celles d'un développement principal
sont celles de la photo).

Pas encore : les couvertures de piles, les développements préférés. Deux cases dans la
boîte disent ce qu'on synchronise (`What`) : « Notes », « Développements ».

## Les développements

Seconde phase du travail, seconde case (étape 2, 28/12/2026). `tri` connaît déjà chaque
développement de chaque logiciel sous la même forme ([developments.md](developments.md)) :
un logiciel, une copie (principal, clone darktable, copie virtuelle RapidRAW, version
greycard) et un sidecar. Synchroniser un développement, c'est **copier ce sidecar** en
face, au même nom : aucun code propre à un logiciel, darktable et ses clones, RapidRAW,
RawTherapee, ART et greycard d'un coup.

- **Les notes d'en face restent.** Notes et développements sont deux choses : après la
  copie, les notes du fichier remplacé y sont remises (`Format::write`, comme une note
  posée dans `tri`). Un développement principal qui n'existait pas en face reçoit les
  notes de la photo d'en face ; un clone nouveau arrive tel quel (il n'y avait rien à
  garder). Le sidecar entier part avec le développement : mots-clés, versions de `tri`.
- **Le même, aux notes près** : deux sidecars identiques, ou identiques une fois les
  notes de l'un mises dans l'autre, portent le même développement ; rien à faire
  (`same_but_notes`, essayé sur une copie temporaire).
- **Jamais fusionnés.** Un historique ne se fusionne pas. En mode « Fusionner », un
  développement présent d'un seul côté est copié en face ; différent des deux côtés, il
  est laissé (`Plan::dev_clashes`), à trancher par un dossier qui fait foi. Pas de
  mémoire de « qui a changé » pour eux : rien n'est remplacé sans avoir désigné la
  référence.
- **Jamais supprimés.** Un développement absent du dossier qui fait foi reste en face,
  seulement signalé (`Plan::dev_left`).
- **Un plus récent remplacé est signalé** (garde-fou du 29/12/2026, `DevChange::older`,
  `Plan::dev_older`) : quand un dossier fait foi et que le développement d'en face semble
  plus récent, le bilan le dit en orange (noms au survol), sans rien empêcher. La date
  n'est qu'un indice : celle que darktable écrit dans son sidecar
  (`darktable:change_timestamp`, qu'une note réécrite par `tri` ne change pas) si les deux
  l'ont, sinon celle des fichiers, à 2 s près — et une note synchronisée rajeunit le
  fichier d'en face. Le remplacé reste dans la copie de secours.
- **Les identiques sont comptés** (`Plan::dev_same`, 29/12/2026) et toujours dits dans
  le bilan : sans rien à copier, rien ne montrait que la comparaison avait eu lieu.
- Seuls les développements des photos présentes des deux côtés comptent. Les sidecars
  remplacés sont mis de côté comme ceux des notes.

`Sync::scan_developments` lit et compare les sidecars des deux copies (à part : inutile
quand seules les notes sont demandées) ; `Sync::plan(mode, what)` en tire le bilan. À
l'écriture, les notes d'abord, les développements ensuite (une note écrite en face
pourrait y créer un sidecar à la place de celui qui arrive).

À savoir, hors de `tri` : sur la machine qui reçoit, darktable ne relit un `.xmp` modifié
que si son option « rechercher les XMP mis à jour au démarrage » est active, et un clone
nouveau n'y apparaît qu'en réimportant le dossier.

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
sync.scan_developments(&stop);              // si les développements sont demandés
let plan = sync.plan(Mode::Merge, what);    // rien n'est écrit
let report = sync.apply(&plan, &settings.sync, &stop, &|done, total| {});
```

`Plan` : photos des deux côtés (`matched`), à écrire (`changes`, `here()`, `there()`),
désaccords, photos sans correspondance. `Report` : photos écrites de chaque côté,
erreurs, dossier de la copie de secours, arrêt demandé. `apply` retient la base à la
fin, et consigne le bilan au journal.

`Sync::open_until(…, &stop)` est la même lecture, abandonnée dès que `stop` passe à vrai
(erreur `Interrupted`, par `Folder::open_until`) : la boîte s'en sert, pour qu'une
comparaison annulée ne lise pas les deux dossiers jusqu'au bout (29/12/2026 : sur un
NAS, elle durait encore de longues secondes, jusqu'à retarder la fermeture de
l'application).

## En ligne de commande

```
tri <dossier> --sync-notes <autre dossier> [--what notes,developments] [--trust here|there] [--dry-run] [--depth N]
```

Sans `--what` : les notes seules. Sans `--trust` : fusion. `--dry-run` annonce sans rien écrire (ni la base).

## Dans l'interface

« Synchroniser avec une autre copie » (palette, clic droit sur le dossier
ouvert > Dossier ; sans raccourci par défaut, `core.file.sync_notes`). La boîte
(`gui/src/sync_dialog.rs`) : le chemin de l'autre copie (complétion, « Parcourir… »,
repris de la dernière fois et alors lu aussitôt), les cases « Notes » et
« Développements », les trois façons, puis le bilan avant d'écrire. Lecture et écriture se font en fond (lire 2800 sidecars sur un NAS prend du
temps) ; changer de façon refait le bilan sans relire ; cocher « Développements » compare les sidecars la première fois. À la fin : le bilan dans la barre
d'état, les notes du dossier relues si elles ont changé, et les photos laissées en
désaccord **sélectionnées dans la grille**, pour les retrouver.
