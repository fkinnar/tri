# Module `tri::scheduler`

File de travail en tâche de fond qui remplit le cache pour un dossier.

- **Workers** : un seul worker *lourd* pour les rendus LibRaw (aperçus standard et 1:1 des
  RAW), plus `Config::light_workers` workers *légers* (par défaut la moitié des cœurs) pour
  les vignettes et les images plates.
- **Niveaux de fond par type de fichier** : vignette, **aperçu boîtier** (JPEG embarqué,
  RAW seulement) et aperçu standard ; le 1:1 n'est calculé qu'à la demande. L'aperçu
  boîtier est léger (worker léger), l'aperçu standard d'un RAW lourd (LibRaw).
- **Priorités**, recalculées à chaque prise de tâche (`priority`) :
  1. image affichée : ce qui s'affiche ajusté (aperçu boîtier, rendu RAW ~0,5 s), puis son
     analyse d'exposition (histogramme, ~0,4 s), puis son 1:1 (100 % RAW ~4,5 s) ;
  2. voisines n+1 puis n-1 : ajusté, analyse, puis 1:1 (préchargement) ;
  3. vignettes, dans l'ordre du dossier ;
  4. autres aperçus boîtier, puis autres **analyses d'exposition** (avant les rendus RAW de
     fond : elles alimentent les badges de la grille), puis autres aperçus standard, par
     distance (en avant d'abord).

  **Palettes de couleurs** (`Level::Palette(source)`, #492, 21/11/2026) : pour tout le
  dossier seulement quand une source est choisie (`Config::palette`,
  `Scheduler::set_palette` ; aucune par défaut), après tout le reste (classe
  `PALETTE_BACKGROUND`, on les demande pour chercher, pas pour trier). Celle du JPEG
  boîtier passe par les workers légers (la vignette) ; celle des données brutes d'un RAW
  et celle d'un rendu fini par le **worker lourd** : elles font d'abord le rendu RAW ou
  le rendu du logiciel s'il manque. Changer de source abandonne les palettes de l'autre
  encore en attente. Voir [palette.md](palette.md).

  **Score de netteté** (`Level::Sharpness`, 17/10/2026) : calculé en fond pour tout le
  dossier (`[analysis] sharpness`), par les **workers légers** (JPEG boîtier réduit,
  ~120 ms), même classe de priorité que l'analyse d'exposition ; progression
  « netteté ». Voir [sharpness.md](sharpness.md).

  **Analyse d'exposition** (`Level::Exposure`, 17/10/2026) : calculée en fond pour tout le
  dossier (`[analysis] exposure`, défaut `"background"`), RAW comme images plates ; celle d'un RAW
  passe par le **worker lourd** (décompression LibRaw, déjà parallélisée en interne,
  voir [exposure.md](exposure.md)), celle d'une image plate par les workers légers.
  Comme les rendus de fond, elle attend la fin des vignettes et des aperçus boîtier.
  Mesuré sur 24 RAF : histogrammes terminés ~10 s après les aperçus boîtier
  (~0,45 s par image). Piste non faite : le rendu RAW décompresse aussi le fichier, il
  pourrait produire l'analyse au passage.

  **Analyses en fond, à la demande ou retirées** (`[analysis]`, #564) : exposition,
  netteté, empreintes des piles et palettes, chacune `"background"` (tout le dossier en
  fond), `"on-demand"` ou `"off"` (`scheduler::Analysis`). « À la demande », ses tâches
  du dossier sont bien mises en file, mais **seulement lues dans le cache** : le balayeur
  livre celles qui y sont (`Event::Ready`) et signale les autres (`Event::Missing`, comptées
  dans l'avancement) ; aucun worker ne les prend. Une demande (`Scheduler::request`, l'image
  affichée) est toujours calculée. Retirée : aucune tâche. Les anciennes clés
  (`[scheduler] exposure`, `[sharpness] background`, `[similarity] background`) à `false`
  valent `"on-demand"`. Changées dans la fenêtre de réglages : `Scheduler::set_analyses`,
  puis le dossier est relu.

  Le rendu ajusté passe devant le 1:1 pour que l'aspect RAW apparaisse vite ; le 1:1 de
  l'image affichée passe devant le préchargement des voisines pour que la netteté de
  l'image regardée arrive au plus tôt. Une priorité ne vaut que pour les tâches *en
  attente* : une tâche lancée ne s'interrompt pas (le dématriçage X-Trans moins encore),
  d'où l'importance de l'ordre d'envoi des demandes (voir [gui.md](gui.md)).
- **API** : `set_folder(files) -> génération`, `add_files(files)` (à la suite du dossier,
  sans rien interrompre : déchargement, issue n° 40), `set_focus(index)`, `set_shown(images)`,
  `request(index, level)`, `set_paused(bool)`, `progress(level)`, `wait_idle(timeout)`.
  `Drop` annule et arrête les threads.
- **Images affichées** (17/10/2026) : un groupe, l'image principale en tête.
  `set_focus(n)` = l'image et ses voisines (n, n+1, n-1 : plein écran) ; `set_shown`
  donne un groupe quelconque (comparaison côte à côte : toutes les images comparées,
  l'active d'abord). Les priorités « image affichée » et les demandes valent pour tout le
  groupe, dans son ordre ; ce qui sort du groupe est abandonné (`Dropped`).
- **Demandes hors travail de fond** (`request`) : 1:1 (`Full`, `EmbeddedFull`) et rendus
  RAW (`Standard`) des images affichées : l'image **et ses voisines** (préchargement quand
  on navigue zoomé), ou les images comparées. Elles ne comptent pas dans la progression (`on_demand`). Priorité : les
  1:1 d'abord (image affichée, puis suivante, puis précédente). Changer d'image abandonne
  celles qui ne sont plus voisines, annule un 1:1 en cours pour une image éloignée, et le
  **signale par `Event::Dropped`** : l'interface sait ainsi qu'elle doit redemander si l'on
  revient. (Sans ce signal, un 1:1 abandonné n'était jamais redemandé : bug corrigé le
  16/10/2026.) Une demande déjà en cache donne simplement un `Ready`.
- **`Config::raw_previews`** : `Background` (défaut : rendus RAW de tout le dossier en
  fond, après vignettes et aperçus boîtier) ou `OnDemand` (aucun rendu RAW en fond ; utilisé
  par l'interface). Les aperçus des images plates sont toujours calculés en fond.
- **Événements** : `Ready`, `Failed`, `Progress`, tous avec la génération du dossier.
  Une **panique** du producteur (décodeur tiers sur un fichier abîmé) est rattrapée
  (`catch_unwind`) et devient un `Failed` de cette tâche, journalisée : le fil mourait,
  la tâche restait « en cours » à jamais, et avec « vignettes d'abord » plus rien ne se
  calculait en fond jusqu'à la fermeture (revue du 14/12/2026).
  Garanties du callback :
  - appelé **hors du verrou** d'état : il peut rappeler le scheduler ;
  - **jamais deux fois en même temps**, et **dans l'ordre** où les événements se sont
    produits. Les workers déposent leurs événements dans une file commune (`outbox`), sous
    le verrou ; un seul thread à la fois la vide (`deliver`). Sans cela, deux workers
    livrant en parallèle pouvaient faire arriver « 6/6 » avant « 5/6 » : la progression
    reculait (bug trouvé par les tests, voir plus bas) ;
  - `set_folder` purge les événements non livrés de l'ancien dossier. Seul un événement en
    cours de livraison peut encore arriver, et l'interface ignore ceux d'une autre
    génération. Une tâche de fond en cours pour une image qui reste dans la nouvelle
    liste (dossier refiltré) continue à sa nouvelle place, dans la nouvelle génération ;
    les autres sont annulées (issue n° 73 : chaque refiltrage abandonnait l'analyse en
    cours).
- **`wait_idle`** ne rend la main qu'une fois **tous les événements livrés** : rien en
  attente, rien en cours, file d'événements vide, aucun callback en cours. Un callback qui
  panique ne bloque pas `wait_idle` (garde `Drop`).
- **Annulation** : un nouveau dossier annule tout ; changer d'image annule un 1:1 en cours
  pour une autre image (effectif seulement entre deux étapes LibRaw, voir `raw.md`).
- **`Producer`** : trait du calcul ; `CachedPreviews { cache, settings }` est la vraie
  implémentation, et un faux producteur permettra de tester l'ordonnancement sans LibRaw.

## Politique « le plus rapide d'abord »

`Config::thumbnails_first` (par défaut `true`) : les aperçus boîtier *de fond* attendent la
fin des vignettes, et les aperçus standard *de fond* (rendus RAW) attendent la fin des
vignettes **et** des aperçus boîtier. L'image affichée et ses voisines n+1/n-1 passent
toujours. Ainsi la grille, puis tout le dossier en plein écran, sont disponibles au plus vite,
avant de lancer les rendus LibRaw qui occupent tous les cœurs. Chaque tâche terminée réveille les workers, pour qu'ils reprennent les aperçus
dès que la dernière vignette est faite.

## Fond en attente (#555)

`set_background_paused` : le travail de fond (classes à partir des aperçus boîtier de
fond) attend ; l'image affichée, ses voisines et les vignettes passent toujours. Un calcul
demandé sur un dossier ([compute.md](compute.md)) passe ainsi d'abord.

## Ce qui est déjà en cache passe tout de suite (issue n° 428)

Un fil de plus, le **balayeur** (`tri-cache`), ne calcule rien : il prend les tâches en
attente qu'il n'a pas encore vérifiées, dans l'ordre des priorités mais **sans** le
blocage « vignettes d'abord », et regarde si le cache a déjà leur entrée
(`Producer::is_done`, une lecture de métadonnées). La tâche **reste dans la file** pendant
la vérification : un worker qui choisit à ce moment voit l'ordre des priorités intact, et
peut la prendre (le balayeur n'en fait alors rien). Une première version la retirait le
temps de vérifier, et faussait l'ordre (27 échecs sur 150 passages des tests d'ordre). Si
l'entrée est en cache, la tâche est livrée aussitôt (`Ready`, progression) ; sinon, elle est
marquée vérifiée (`State::checked`, vidé au changement de dossier), et les workers la
calculent à leur tour.

Pourquoi : après un changement de clé du cache (la gestion des couleurs, #423, a mis
`cs=1` dans la clé des niveaux d'images), la première ouverture d'un dossier connu
recalculait toutes ses vignettes et aperçus boîtier. Ses empreintes de regroupement, sa
netteté et ses expositions, toujours en cache (leurs clés n'avaient pas changé), attendaient
derrière : les piles se formaient pas à pas (dossier TEST, 570 RAW). Mesuré le 12/11/2026
sur 27 RAW, vignettes et aperçus boîtier retirés du cache : empreintes, netteté et
expositions livrées entre **0,16 et 0,4 s** au lieu de 2,7 s, vignettes inchangées (~0,9 à 1,2 s). Bonus :
un 1:1 déjà en cache est livré pendant que le worker lourd rend autre chose.

## Ce qu'on sait déjà dans le cache, d'une liste à l'autre (#621)

Chaque refiltrage donne une nouvelle liste au moteur (`set_folder`), qui revérifiait le
cache de chaque photo et de chaque niveau (vidéo du 27/11/2026 : cocher puis décocher un
filtre dans « Toutes les photos » relançait la vérification de 6 737 photos d'un NAS,
vignettes revenues une à une, PC à la peine). Le moteur retient maintenant, par photo et
niveau, ce qu'il a su prêt (`State::known`), avec le relevé (taille, date) du fichier à ce
moment ; à la liste suivante, ces tâches sont redites prêtes aussitôt (`Ready` et
progression), sans disque. Garde-fous :

- le relevé doit être celui que retient encore `cache::stamp` (`cache::known_stamp`, sans
  disque) : un fichier changé (surveillance, notes écrites dans l'image, ouverture du
  dossier) est oublié, donc revérifié ;
- tout retrait du cache depuis (vidage, recalcul, entrée abîmée, éviction, déplacement :
  `cache::removals`) fait tout oublier ;
- seulement les niveaux qui ne dépendent que du fichier (`rememberable`) : pas les
  développés ni leurs palettes (sidecar), pas les 1:1 (évincés par taille).

**Et ce qu'on sait absent** (retour du 28/11/2026 : « Toutes les photos » avec un NAS en
mode léger, chaque filtre revérifiait les analyses absentes de milliers de photos, les
progressions repartaient) : une analyse seulement lue dans le cache (à la demande, mode
léger) trouvée absente est retenue avec le relevé du fichier (`State::known_missing`) ; à
la liste suivante, redite absente aussitôt (`Missing` et progression), tant qu'elle n'est
que lue (passée en fond, elle est à calculer). Oubliée pour une photo calculée depuis par
le planificateur, et en entier par `Scheduler::forget_missing`, que l'interface appelle à
la fin d'un calcul lancé à la main (écrit hors du planificateur).

## Mesures

Dossier réel : 472 images (236 RAF X-T4 + 236 JPEG du boîtier), Mac Apple Silicon à
8 cœurs, build release, cache vide. Commande :
`tri <dossier> --previews --cache <dossier vide> [--workers N] [--mixed]`.

| Politique | Workers légers | Vignettes (grille complète) | Total |
|---|---|---|---|
| mélangé, avant optimisation de `fit` | 4 | 91 s | 210 s |
| mélangé | 2 | 59 s | 206 s |
| mélangé | 4 | 39 s | **173 s** |
| mélangé | 8 | 36 s | 237 s |
| vignettes d'abord | 4 | 29 s | 227 s |
| vignettes d'abord | 8 | **19 s** | 252 s |

Après passage à libjpeg-turbo (feature `turbojpeg`), plusieurs mesures par configuration
pour estimer la variance (machine plus ou moins chaude) :

| Politique | Workers légers | Vignettes | Total |
|---|---|---|---|
| vignettes d'abord (défaut) | 4 | **14–19 s** | **179–183 s** |
| vignettes d'abord | 8 | 12 s | 190 s |
| mélangé | 4 | 27–38 s | 187–209 s |

Avec un décodage plus rapide, « vignettes d'abord » gagne sur les deux plans : c'est le
défaut, l'autre politique reste disponible (`Config::thumbnails_first`, `--mixed`). Le
total est dominé par les 236 aperçus RAW du worker lourd (~0,5 s chacun).

Second passage (tout en cache) : ~10 ms.

### Pourquoi l'aperçu boîtier (16/10/2026)

Les rendus RAW ne peuvent pas aller plus vite : la décompression d'un RAF X-T4 occupe déjà
tous les cœurs (LibRaw la parallélise), et rien ne se gagne ailleurs :

| Essai | Résultat |
|---|---|
| aperçus à 1280 px au lieu de 2560 | 139 s au lieu de 176 s (−21 %), cache 4× plus léger |
| 1 / 2 / 4 / 8 rendus `half_size` en parallèle | 600 / 573 / 1 046 / 1 440 ms par RAF |

D'où l'aperçu boîtier : le JPEG embarqué (4416×2944 sur X-T4) réduit à la taille standard.
Mesuré sur le dossier de test : **vignettes à 14 s, tout le dossier consultable en plein
écran à 35 s**, rendus RAW terminés à 180 s (total inchangé). Coût : un niveau de cache de
plus (197 Mo pour 236 RAF à 2560 px). Piste : ~0,25 s par aperçu boîtier, surtout la
réduction Lanczos3 de 4416 à 2560 px ; un filtre plus simple serait à mesurer. Taille du cache : 13 Mo de vignettes (28 Kio en
moyenne), 397 Mo d'aperçus standard à 2560 px (861 Kio en moyenne).

Lecture :

- **la concurrence avec LibRaw domine**. Une vignette coûte 140 à 250 ms seule, mais plus de
  300 ms par worker pendant qu'un rendu LibRaw occupe tous les cœurs. D'où le gain de la
  politique « vignettes d'abord » sur la grille ;
- elle allonge en revanche le total : le worker lourd ne fait rien pendant la phase des
  vignettes, et on perd le recouvrement entre les deux phases ;
- plus de workers légers n'aide que si LibRaw ne tourne pas en même temps.

## Tests

Tests unitaires : priorités, routage lourd/léger, fraction de progression.

Tests d'intégration (`tests/scheduler.rs`), avec un **faux producteur** qui enregistre les
tâches, simule durées, échecs, entrées déjà en cache, et mesure la concurrence par type de
worker :

- chaque fichier traité une fois par niveau, progression complète, pas de 1:1 sans demande ;
- événements dans l'ordre, progression strictement croissante (35 fichiers, 4 workers) ;
- entrées en cache signalées sans recalcul ; échecs signalés et comptés ; une panique du
  producteur devient un échec, le travail continue ;
- ordre exact du worker lourd autour de l'image affichée (5, 6, 4, 7, 3, 8, 2, 9, 1, 0) ;
- rendus RAW jamais simultanés, tâches légères en parallèle ;
- 1:1 à la demande, annulé quand l'image affichée s'éloigne (< 2 s), signalé par
  `Dropped`, puis abouti pour la nouvelle ; 1:1 des voisines préchargés et gardés d'un pas
  à l'autre ; chaque abandon de demande signalé ;
- nouveau dossier : l'ancien est abandonné, aucun de ses résultats sous la nouvelle
  génération ;
- « vignettes d'abord » : avant la dernière vignette, seuls l'image affichée et ses voisines
  ont un aperçu ; tout finit par être calculé ;
- aperçus boîtier pour les RAW seulement (progression = nombre de RAW) ; rendus RAW de fond
  jamais avant la fin des aperçus boîtier ; l'aperçu boîtier de l'image affichée passe avant
  toutes les vignettes ;
- pause / reprise ; image affichée hors limites ignorée ; arrêt rapide à la destruction ;
- balayeur (#428) : empreintes et netteté en cache livrées avant la plupart des vignettes à
  recalculer, sans rien recalculer ; 1:1 en cache livré sans attendre le rendu en cours ;
- avec `TRI_TEST_RAW` : vrai producteur sur un RAW et un JPEG, tailles et orientation des
  entrées, second passage servi par le cache (0,66 s puis ~40 µs).

Ces tests ont révélé deux courses, corrigées : `wait_idle` pouvait rendre la main avant la
livraison des derniers événements, et des événements de progression pouvaient arriver dans
le désordre. Pour s'assurer qu'aucune ne revient, le fichier de tests a été relancé
300 à 500 fois de suite, sans échec.
