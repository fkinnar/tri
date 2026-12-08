# Module `tri::versions` : recadrages d'une photo

Décidé le 19/10/2026 avec l'utilisateur, première pièce de l'« après-développement »
(voir `CLAUDE.md`). Une photo peut avoir plusieurs **versions** (story 9:16, publication
4:5…). Ce sont des **instructions** de recadrage, jamais des copies : corriger le
développement suffit, toutes les versions suivent à l'export.

**Un seul concept, « Version »** (07/11/2026, retour de l'utilisateur : recadrage et
version se confondaient) : une version est un cadre (recadrage, rapport) avec un
préréglage d'export **facultatif** ; un « recadrage seul » est une version sans
préréglage. L'interface dit « Version » partout (« Nouvelle version », « Préréglages de
version ») ; « recadrer » trouve encore l'action dans l'aide et la palette. Identifiants
`core.version.*` (`core.version.new`, `.next`, `.prev`, `.save`, `.ratio.*`…) ; les
anciens (`core.view.crop`, `core.view.version_next` / `_prev`, `core.crop.*`) restent
acceptés dans `[keys]` (`actions::renamed_id`). Noms internes du code (`crop.rs`,
`Action::Crop`) et clés TOML (`[versions.presets]`, `[gui.crop]`) inchangés.

## Décisions de l'utilisateur

- **On recadre ce qu'on voit** : le développé de darktable (par-dessus son éventuel
  recadrage), le rendu RAW de LibRaw, ou le JPEG boîtier (`Source`). L'usage de
  l'utilisateur : ne pas recadrer dans darktable, et recadrer dans `tri`.
- **Pas de redressement** (rotation fine) : c'est le travail de darktable. Il pourra venir
  plus tard, dans un autre outil, pour garder des interfaces simples, dédiées à une tâche.
- Une version a un **nom**, un **cadre**, un **rapport**, et en option un **profil
  d'export**. Celui-ci pré-remplit seulement la boîte d'export, qui reste modifiable.
- Grille : un **badge** (« 3 versions ») sur la vignette, pas une vignette par version,
  pour ne pas surcharger la grille. Depuis #647, la vignette peut montrer **une** version
  de la photo (la version par défaut ou la dernière, voir « Version montrée » plus bas).
- Recadrage : la photo en grand, le cadre réglable (libre ou à rapport fixe) et un **voile
  gris translucide** autour. Rapport et orientation se règlent **à la souris aussi**.
  Raccourcis selon le profil : flèches (classique), `hjkl` (vim).

## Données

- `Rect` : le cadre, en **proportions de l'image vue** (redressée), `[x, y, largeur,
  hauteur]` entre 0 et 1, arrondi à 1e-5 dans le fichier.
- `Ratio` : `Free`, `Original` (celui de l'image, éventuellement tourné d'un quart), ou
  `Fixed(w, h)`, où l'orientation est l'ordre (4:5 portrait, 5:4 paysage). Rapports proposés
  (`PRESETS`) : libre, original, 1:1, 5:4, 3:2, 16:9, 4:3. `rotated` change l'orientation.
- `Version` : `name`, `crop`, `ratio`, `source`, `profile` (facultatif), `tiles`
  (morceaux, voir plus bas ; écrit seulement s'il y en a plusieurs), `default` (version
  par défaut de la photo, #647 ; écrit seulement pour elle, une seule par photo :
  `Versions::set_default`).
- `Tiles` : le cadre coupé en `columns` × `rows` morceaux égaux ; `Frame` : le rapport d'un
  morceau et le dallage, la forme que la géométrie garde (un `Ratio` seul est un cadre d'un
  seul morceau).

## Géométrie, testée sans interface

L'interface ne fait que dessiner ; tout le calcul est ici.

- `Rect::fit(ratio, aspect)` : le plus grand cadre d'un rapport, centré.
- `Rect::with_ratio` : changer de forme (morceaux) autour du même centre, sans grandir
  au-delà de l'aire actuelle ni sortir de l'image.
- `Rect::largest_around` : changer de rapport ou d'orientation, au plus grand cadre qui
  tienne dans l'image, centré autant que possible sur le centre actuel (retour du
  28/11/2026 : à aire égale, chaque choix et chaque quart de tour rapetissaient le cadre).
- `Rect::drag(handle, dx, dy, ratio, aspect)` :
  - un angle garde l'angle opposé fixe ;
  - un côté garde le côté opposé fixe, et l'autre axe centré si le rapport est fixe ;
  - `Move` déplace le cadre ;
  - le cadre reste toujours dans l'image, avec des côtés d'au moins `MIN_SIDE`.
- `Rect::pixels` : le cadre en pixels d'une image donnée.

## Stockage

- **Sidecar partagé** (retour du 04/12/2026) : une photo et son développement darktable
  principal (`IMG.RAF` et `IMG@dt.RAF`) ont le même sidecar, `IMG.RAF.xmp`, donc la même
  liste. Chacun n'y voit que les siennes (`versions::read`) : le développement celles
  cadrées sur un rendu développé (`source = developed`), la photo les autres ; celles de
  l'autre sont réécrites telles quelles. Avant, les versions faites sur le développement
  apparaissaient aussi sur la photo, sur un rendu qu'elle n'a pas.
- Dans le sidecar XMP de la photo, liste `tri:Versions` (espace de noms `urn:tri:xmp:1.0`) :
  un `rdf:Seq` dont chaque élément est un **objet JSON** (`serde_json`). Exemple :

  ```xml
  <tri:Versions xmlns:tri="urn:tri:xmp:1.0">
   <rdf:Seq>
    <rdf:li>{"name":"Story","crop":[0.07813,0.0,0.84375,1.0],"ratio":"9:16","source":"developed","profile":"web"}</rdf:li>
   </rdf:Seq>
  </tri:Versions>
  ```

- Liste générique du module XMP (`xmp::ListField`, `read_list`, `apply_list`,
  `write_list`), **à part des notes** : le réécrivain des notes ne la connaît pas, donc il
  la recopie telle quelle. Écrire la liste ne change rien d'autre, octet pour octet.
  Seuls `&`, `<` et `>` sont échappés, pour que le JSON reste lisible.
- Vérifié le 19/10/2026 sur une copie du sidecar darktable de l'utilisateur : seul ajout,
  l'élément `tri:Versions`, et `darktable-cli` rend l'image normalement.
- Un **développement darktable** (`IMG@dt.RAF`, un clone `IMG@dt-01.RAF`) garde ses
  versions dans son propre sidecar darktable (`IMG.RAF.xmp`, `IMG_01.RAF.xmp`), à côté de
  ses notes. Jusqu'au 16/11/2026, elles allaient dans un fichier au nom du chemin interne du
  développement (`IMG@dt.RAF.xmp`, jamais destiné au disque) : un tel fichier est encore lu,
  et repris à la prochaine écriture (versions ajoutées, fichier supprimé ; des réglages
  différents y restent).
- Une version illisible (écrite par une version plus récente de `tri` ?) est gardée telle
  quelle (`Versions::unknown`).
- **Annulable** : `history::Step::Versions` garde la liste avant et après. Si le sidecar a
  été modifié ailleurs depuis, l'annulation est refusée et rien n'est écrasé.
- **Hors ligne** (#640) : une photo d'un dossier disponible hors ligne dont le disque est
  absent garde ses versions dans l'index ; les modifier passe par le journal hors ligne,
  écrit au retour du disque ([offline.md](offline.md)).

## Interface (`gui/src/crop.rs`)

- **`v`** (`core.version.new`, 07/11/2026 ; `c` avant, `r` au départ) : nouvelle version
  de l'image affichée (depuis la grille, ouvre le plein écran). On recadre ce qu'on voit,
  à l'échelle ajustée. **`Maj+V`** / **`Ctrl+Maj+V`** : version suivante / précédente
  (l'original, puis chaque version).
- **Voile** gris translucide autour du cadre, cadre blanc avec liseré sombre, huit
  **poignées** : angles et côtés à la souris, glisser dedans pour déplacer. La
  superposition choisie (`o`) se cale sur le cadre.
- **Barre** sous l'image, en parties titrées d'un libellé à l'accent, comme les autres barres (07/11/2026) : **Version**
  (préréglage) ; **Recadrage** (rapport dans une liste : libre, original, 1:1, 5:4, 3:2,
  16:9, 4:3 ; celui en cours montré dans l'orientation choisie, 4:5, les autres **dans le
  sens de l'image**, celui qu'un clic donne : 9:16 sur une photo verticale, 16:9 sur une
  horizontale (`Crop::natural`, `Crop::choose_ratio`, retour du 28/11/2026 ; un rapport
  tapé reste tel quel) ; un rapport à soi s'y tape,
  « Personnalisé » : `17:23`, `4/5`, `1.91:1`, `Ratio::parse_custom`, ramené à des entiers
  simplifiés ; puis l'orientation, une icône : le rectangle du cadre, debout ou couché,
  la bulle dit celle d'arrivée) ;
  **Export** (préréglage d'export facultatif) ; **Nom** (il suit le rapport tant qu'on ne
  l'a pas tapé) et, collée à lui, la disquette (enregistrer comme préréglage ; grisée
  sans nom) ; Enregistrer / Annuler à droite. Dans la liste des rapports, le champ du
  rapport personnalisé (« Personnalisé » en gris dedans) et un « + » qui l'ajoute à la
  liste, gardé dans la configuration (`[versions] ratios`). La barre des filtres, les
  filtres et l'histogramme du panneau de droite disparaissent pendant l'édition (rien à filtrer sur une
  image ; l'histogramme vaut pour l'image entière, le faire suivre le cadre demanderait
  un histogramme RAW recalculé sur la zone, plus tard).
- **Panneau de droite** (04/12/2026 : la barre du bas était pleine, le panneau vide
  pendant l'édition) : une section **Version** en tête, avec le **nom** (et le signet de la version par défaut,
  plein si elle l'est, un clic bascule ; gardé en modifiant celle qui l'était), le **rendu** (celui
  sur lequel la version est cadrée, un réglage comme les autres : une liste quand la photo
  en a plusieurs, JPEG boîtier ou LibRaw pour un RAW, le développement ou son JPEG
  boîtier « avant » pour un développement ; `TriApp::crop_render`, le cadre garde sa
  place relative), le **recadrage** et l'orientation, les **morceaux** et le préréglage
  d'**export** (`Crop::panel`). La barre du bas ne garde que le préréglage de version et la
  disquette, à droite contre Enregistrer / Supprimer / Annuler ; ce qui suit sur la barre décrit
  l'avant. Les raccourcis ne changent pas.
- **Échap** (ou Annuler) ramène là où la version a été commencée : la grille ou le plein
  écran (07/11/2026) ; enregistrée, elle est montrée en plein écran.
- **Chaque partie au clavier** (07/11/2026) : `v` / `Maj+V` préréglage de version
  suivant / précédent (comme `Tab` / `Maj+Tab`), `r` / `Maj+R` rapport suivant /
  précédent (ajoutés compris, `Crop::step_ratio`), `/` un rapport à soi (pavé numérique
  compris ; la liste s'ouvre sur son champ), `e` / `Maj+E` préréglage d'export suivant /
  précédent (« aucun » compris), `x` l'orientation, `o` / `Maj+O` les superpositions
  (calées sur le cadre), `n` (ou `F2`) le nom (Ctrl+Échap en sort sans quitter la
  version, comme sur les listes), `Ctrl+S` la disquette, `0` le cadre d'origine (l'image
  entière ; aussi Ctrl+clic sur « Original », `Crop::reset_frame`) ; avec `1`–`7`, `x`,
  `Tab` / `Maj+Tab`, Entrée, Échap.
- **Noms uniques** par image (issue n° 14, 22/10/2026) : le nom proposé (rapport ou
  préréglage) est déjà numéroté s'il est pris (« Story (2) », `Versions::new_name`) ; un
  nom tapé qui existe déjà, casse et espaces mis à part (`Versions::name_taken`), passe en
  rouge et Enregistrer est grisé (Entrée aussi : message). Une version reprise garde son
  nom (`Versions::without`). « Original » est **réservé** à l'image non recadrée de la
  liste des versions (retour du 23/10/2026 : deux « Original » indiscernables) : une
  version au rapport de l'image s'appelle d'abord « Version » (« Recadrage » avant le
  07/11/2026).
- **Clavier**, contexte « recadrage » (`Scope::Crop`, prioritaire tant que le cadre est
  affiché) :
  - flèches (classique) ou `hjkl` (vim) pour déplacer ;
  - avec Maj : côté droit (gauche / droite) et bas (haut / bas) ;
  - chiffres 1 à 7 (avec ou sans Maj, AZERTY) pour le rapport ;
  - `x` pour l'orientation, `o` / `Maj+O` pour les superpositions ;
  - Entrée pour enregistrer, Échap pour abandonner.

  Le pas du clavier : `[gui.crop] step`. Tout est réglable dans `[keys]`.
- **Versions** d'une image en plein écran : une liste « Versions : Original ▾ », sur la
  ligne des notes jusqu'au 04/12/2026, puis dans le panneau de droite sous le rendu
  affiché (« Une seule liste », plus bas ; issue n° 5, 22/10/2026 : sur une ligne à
  elles, elles apparaissaient selon l'image et changeaient sa taille) :
  - « Original » puis une entrée par version ;
  - pour la version montrée : Modifier (rouvre son cadre, sur l'image où elle a été faite)
    et Supprimer (annulable).
  - `n` fait défiler l'original puis chaque version.
  - Une version montrée n'affiche que son cadre, ajusté à la vue ; son nom suit la source
    dans l'étiquette. Les repères placés sur le capteur (collimateur, zones) y sont
    masqués.
- Le cadre d'une nouvelle version suit les proportions réelles de l'image affichée : tant
  qu'elles sont inconnues, rien n'est calculé, et l'enregistrement attend le premier
  dessin. Il n'y a plus de proportions supposées (3:2) : une version enregistrée trop tôt
  aurait eu un cadre faux.
- Réglages `[gui.crop]` : `step`, `shade`, `shade_opacity`, `line_width`, `handle_size`,
  `handle_grab`.

- **Grille** : badge dans la légende des vignettes qui ont des versions, à gauche du
  format (icône de recadrage dessinée et leur nombre ; en haut à gauche jusqu'au
  21/10/2026) ; un clic ouvre la **comparaison des versions** (#393, voir plus bas ;
  avant : le cadre rouvert pour une seule version, sinon le plein écran sur la première).
  Créer une version reste `v`. Versions lues dans les sidecars à la demande, puis
  gardées ; relues après une modification (enregistrement, annulation, surveillance du
  dossier).
- La barre du recadrage ne propose que les profils d'export qui s'appliquent à l'image
  recadrée (`applies_to`), et **jamais un profil « tel quel »**, quelle que soit l'image.
  Un recadrage change l'image, donc un profil qui ne change rien n'a pas de sens.
  Question de l'utilisateur (19/10/2026) : « tel quel » est déduit du profil
  (`Profile::is_as_is` : JPEG, sans recompression, espace d'origine, pleine taille, sans
  accentuation), pas d'un réglage. Un profil de l'utilisateur ainsi réglé est traité de
  même.
- Export d'une version sans profil : le profil choisi, sinon le premier profil JPEG (Web
  par défaut), plutôt qu'un TIFF de retouche.

## Version montrée et version par défaut (#647)

Décidé le 04/12/2026 avec l'utilisateur. Avant, en revenant sur une photo, on retombait
sur l'image entière, et retrouver au clavier la version qu'on venait de créer n'était pas
évident ; Maj+Entrée sur une version ne faisait rien. À l'usage, ne jamais voir les
versions dans la grille était bizarre.

- Une **source** dit *quel rendu* on regarde (JPEG boîtier, LibRaw, un développement) ;
  une **version** dit *quel cadre* on lui applique. Le plein écran les séparait déjà (`b`,
  Maj+V) ; la grille n'avait que la source. D'où une liste **« Version montrée »**, à côté
  du rendu affiché (sections « Grille » et « Vue » du panneau de droite,
  `<core.view.version>` : `g v`, réglage `[gui.grid] version`, retenu d'une session à
  l'autre) :
  - **Image entière** (comme avant, par défaut) ;
  - **Version par défaut** : celle choisie par `<core.stack.choose>` (Maj+Entrée) ;
  - **Dernière version** : la dernière créée (`Versions::pick`).
  Une photo sans la version voulue montre l'image entière.
- **Grille** : la vignette montre le cadre de cette version (découpé dans la vignette déjà
  en cache, sans autre rendu), l'icône des versions allumée et son nom dans la bulle.
- **Plein écran** : en arrivant sur une photo, la version voulue (`TriApp::arrive_version`,
  une fois par arrivée : Maj+V change ensuite la version à l'écran, et une version tout
  juste enregistrée ou venue de la comparaison reste). En « Dernière version », revenir
  sur la photo précédente ramène donc sur la version qu'on vient d'y créer.
- **Un seul endroit** (retours du 04/12/2026 : deux endroits parlaient de versions, le
  panneau et le bandeau du bas ; puis, réunis dans une liste, deux sélections à la fois) :
  sous le rendu affiché, « Version montrée » avec des **boutons**
  (Entière, Défaut, Dernière, et Autre en plein écran ; un seul allumé), le même contrôle en grille et en
  plein écran ; dessous, en plein écran et pour une photo qui a des versions, la liste de
  la photo, son nom seul (`photo_versions_control`) : l'original et chaque version, puis
  modifier / supprimer celle à l'écran. Le bouton allumé dit ce qui est à l'écran
  (`version_lit`) : celui du choix commun tant qu'on montre ce qu'il prévoit, sinon ce
  qu'est la version choisie pour la photo, **Autre** si ce n'est ni l'image entière, ni
  la version par défaut, ni la dernière ; un clic sur Autre ouvre la liste de la photo
  (absent en grille, où il ne servirait à rien ; grisé quand chaque version est la
  version par défaut ou la dernière), un clic sur le choix commun y revient. Toujours sous le rendu, pas à côté (un rendu daté de
  darktable ne laissait pas la place).
- **Signet** (04/12/2026, comme la couverture dans la liste « Rendu affiché ») : dans
  cette liste, plein devant la version par défaut (devant l'original s'il n'y en a pas),
  en creux devant les autres, cliquable pour la changer ; plein à côté de la liste quand
  la version montrée est celle par défaut.
- **L'image entière comme version par défaut** (04/12/2026) : Maj+Entrée sur l'original,
  ou son signet, la choisit ; c'est distinct de « pas de version par défaut » (un signet
  plein recliqué y revient). Écrite comme un élément à part de `tri:Versions`,
  `{"default":"original","for":"photo"}` (`"developed"` pour le développement qui
  partage le sidecar de sa photo), gardé tel quel par les versions plus anciennes de
  `tri` (`DefaultVersion`, `Versions::default_choice`). Le bouton allumé : « Défaut » si
  l'image entière est la version par défaut choisie, « Entière » s'il n'y en a pas ; une
  photo sans versions n'a que « Entière » (les autres boutons grisés).
- **Maj+Entrée** sur une version montrée : elle devient la **version par défaut** de sa
  photo (champ `default` du sidecar, annulable) ; sur l'image entière, plus de version par
  défaut, et la couverture de la pile suit comme avant (Maj+Entrée garde son rôle sur une
  photo ou un développement).
- **Une version impose son rendu** : elle est cadrée sur un rendu précis (un développement
  darktable recadré n'a pas les dimensions du RAW). Montrée, elle l'est sur ce rendu, quel
  que soit le rendu choisi (`TriApp::shown_version_source`, niveau
  `TriApp::version_level` en grille) ; choisir un autre rendu (`r`, la liste) montre
  l'image entière. Dans la grille, tant que ce rendu n'est pas dans le cache (LibRaw pas
  encore calculé, développement à faire), la vignette montre l'image entière, avec son
  badge.

## Comparaison des versions (#393)

Décidé le 09/11/2026 avec l'utilisateur, fait le 15/11/2026 (`gui/src/versions_compare.rs`
pour l'état, `TriApp::versions_compare_view` pour le dessin) :

- **Pas de versions dépliées dans la grille** : une version est un cadre pris dans la même
  image, pas une autre photo ; dépliées, elles rempliraient la grille de morceaux d'une
  même photo et brouilleraient les piles du tri. La grille garde le badge.
- Le badge, `<core.version.compare>` (`<leader> v v`, aussi depuis le plein écran, sur la
  version montrée) ou la palette ouvrent le **mode comparaison** avec un **volet par
  version**, recadré, dans **son propre rendu**, son étiquette donnant son préréglage
  d'export (ou « sans préréglage d'export ») ; les morceaux d'un carrousel ou
  d'une grille sont tracés. Ce que fait la comparaison reste : zoom et position liés (au
  même point relatif de chaque cadre), volet actif encadré, flèches, Échap qui ramène là
  d'où on l'a ouverte (grille ou plein écran, #379).
- **Original** (bouton du bandeau, `<core.version.original>` : `<leader> v o`) : l'image
  entière en premier volet, comme référence ; par défaut, toute la place aux versions.
  Depuis la grille ou le plein écran, la même touche ouvre la comparaison, l'original
  déjà montré (« Exporter tout » de même, depuis la palette : les versions de l'image).
- **Exporter** : `Ctrl+E`, la boîte d'export de la version active (son cadre, son
  préréglage) ; plusieurs versions marquées (Espace, Ctrl / Cmd + clic, cadre de la
  couleur des marques) partent ensemble, sans boîte, chacune avec son préréglage (le sien,
  sinon le dernier choisi, sinon celui des réglages ; jamais « tel quel »), dans le
  dossier et sous le nom retenus pour ce préréglage, l'une après l'autre dans la file
  d'export ; **Exporter tout** (bouton du bandeau, `<core.version.export_all>`) : toutes.
- **Supprimer** (16/11/2026) : `<core.file.delete>` supprime les versions marquées, sinon
  l'active (un seul pas d'annulation), **après confirmation** (partout où l'on supprime
  une version : comparaison, éditeur, liste du plein écran ; Entrée supprime, Échap
  garde) ; jamais l'image (l'original n'est pas une
  version). Dans l'éditeur d'une version existante, **Supprimer la version** (bouton ou la
  même touche, pas pendant qu'on tape le nom) la supprime et ramène là d'où on venait.
- **Filtre par rendu** (16/11/2026) : dans le panneau de droite, section **Versions**,
  une case par rendu sur lequel des versions ont été cadrées, avec leur nombre (« Rendu
  boîtier (2) ») ; décoché, ses volets s'en vont (et leurs marques). Le dernier rendu
  montré ne se décoche pas, sauf si l'original est montré ; cacher l'original fait
  revenir les rendus s'il n'en reste aucun.
- **Modifier** : `v` sur la version active ouvre son cadre ; quitter l'éditeur
  (enregistrer ou annuler) ramène à la comparaison, sur elle.
- Entrée ou double-clic : la version active en plein écran ; les notes vont à l'image ;
  Échap de là revient à la comparaison, sur cette version (16/11/2026).
- **Une version appartient à son rendu** (16/11/2026) : elle est cadrée sur le rendu
  regardé (JPEG boîtier, rendu RAW, un développement) et le garde. La comparaison montre
  chaque volet dans ce rendu, jamais dans un autre en attendant (un développement recadré
  ne cadrerait pas la même zone) : changer le rendu de la grille n'y change rien. Le volet
  « Original » prend le rendu de la version active. Un développement dont le logiciel
  manque : le volet le dit, et l'export le refuse au lieu d'exporter un autre rendu. Pour
  un autre rendu, recréer la version dessus.

## Export d'une version

- **Depuis la grille** (16/11/2026) : `Ctrl+E` sur des images qui ont des versions propose
  **Exporter les versions** dans la boîte : les versions partent à la place des images
  entières, chacune avec son préréglage, son dossier et son nom (celui de la boîte pour
  une version qui n'en a pas ; les images sans version ne partent pas). **Ce préréglage
  pour toutes les versions** leur applique plutôt le préréglage, le dossier et le nom de
  la boîte (s'il convient à la version : jamais « tel quel »). **Les images entières
  aussi** ajoute chaque image entière (toutes, celles sans version comprises), avec le
  préréglage, le dossier et le nom de la boîte.
- `Ctrl+E` sur une version montrée l'exporte, elle seule, sur l'image où elle a été
  recadrée (sa `source`) ; la boîte est titrée « Exporter la version « Story » » et
  pré-remplie avec son profil s'il en a un (sinon le dernier choisi, sinon le profil par
  défaut).
- Fichier : `DSCF0001-Story.jpg` (`export::Cut`, nom nettoyé des caractères interdits par
  les systèmes : `3:2` donne `3_2`).
- **LibRaw ou JPEG boîtier** : rendu, puis recadrage, puis réduction et écriture
  (`export_libraw` avec `Some(cut)`). Pas de copie sans recompression : recadrer, c'est
  recompresser.
- **darktable** : `export_version_darktable` rend un **TIFF 16 bits temporaire** dans
  l'espace du profil, en pleine définition ; il est ensuite recadré, réduit et écrit au
  format du profil, avec le profil ICC du TIFF. Il n'y a ainsi qu'une seule compression,
  et le TIFF est supprimé. Vérifié le 19/10/2026 sur le RAF de l'utilisateur (test ignoré
  `darktable_exports_a_cropped_version`).
- Le cadre est en proportions de l'image **vue** : sur un développé darktable recadré
  (2763 × 4912 pour le RAF de test), ce sont ses proportions, pas celles du capteur.

## Morceaux (carrousel)

Idée de l'utilisateur (13/11/2026) : une photo paysage recadrée en 8:5, puis coupée en
deux 4:5, publiés côte à côte dans un carrousel Instagram pour faire défiler le panorama.
Fait jusque-là à la main ; maintenant une **seule version** avec un nombre de morceaux.
Une version, plutôt que plusieurs versions liées : un seul cadre à déplacer, des coupes
toujours justes.

- **Le rapport est celui d'un morceau** ; le cadre entier s'en déduit
  (`Frame::value` : 4:5 × 2 = 8:5). Passer de 2 à 3 morceaux élargit le cadre autour de
  son centre, sans changer le 4:5. Marche aussi en libre (morceaux égaux d'un cadre libre)
  et en « original ».
- **Barre de la version** : partie « Morceaux », deux listes colonnes × lignes (1 à
  `Tiles::MAX` = 10 chacune ; 3 × 1 un carrousel, 1 × 3 une bande verticale, 3 × 3 une
  grille) ; `c` / `Maj+C` une colonne de plus / de moins, `g` / `Maj+G` une ligne
  (actions `core.version.tiles_next` / `tiles_prev`, `rows_next` / `rows_prev`) ; `0`
  (cadre d'origine) revient à un seul morceau. Les coupes sont tracées sur le cadre. Nom
  proposé : « 4:5 × 2 » pour une bande horizontale, « 1:1 3×3 » sinon. Changer le
  nombre de morceaux prend le plus grand cadre qui tienne, autour du centre actuel, comme
  un changement de rapport (retour du 04/12/2026 : 8 morceaux puis 1 laissaient une petite
  bande).
- **Export** : un fichier par morceau, dans l'ordre de lecture, numéroté
  (`DSCF0001-Pano_1.jpg`, `DSCF0001-Pano_2.jpg`). Le côté maximal du préréglage d'export
  vaut **pour un morceau** (1080 × 1350 pour Instagram) ; réduction et accentuation sont
  faites morceau par morceau. Au pixel près (`Tiles::pixel_cells`) : le cadre est ramené à
  un multiple du nombre de morceaux, les pixels en trop partagés entre les deux bords, et
  tous les morceaux ont exactement la même taille. Tout ou rien : un morceau en échec
  efface les autres. La boîte d'export l'annonce (« un fichier par morceau »).
- **En plein écran**, une version en morceaux montrée a ses coupes tracées sur l'image
  (idée de l'utilisateur, 13/11/2026), en tirets alternés clair et foncé, comme les
  sélections des logiciels d'image : lisibles sur toute image sans mesurer sa luminosité
  (`crop::draw_tile_cuts` ; `[gui.crop] tile_dash`, `tile_line_width`, `tile_opacity`).
- Grilles et bandes verticales ajoutées le même soir (13/11/2026) : la géométrie les
  faisait déjà, il ne manquait que l'interface.
- Dans le XMP : `"tiles":[2,1]` (colonnes, lignes), absent pour un seul morceau. Une
  version plus ancienne de `tri` lit une telle version comme un seul morceau, et perdrait
  les morceaux en la réécrivant.

## Préréglages de recadrage

Idée de l'utilisateur (19/10/2026) : « Story Insta » = un nom, un rapport avec son
orientation (9:16) et un profil d'export (Web). On choisit le préréglage, on ajuste le
cadre, Entrée.

- **Stockage** : `[versions.presets.<id>]` (`VersionSettings`, `Presets`), avec `name`,
  `ratio` (`"free"`, `"original"`, ou `"l:h"` dans l'orientation voulue) et `profile`
  (`""` : aucun). Une clé absente vient du préréglage fourni de même identifiant, comme
  pour les profils d'export. Préréglages fournis : `story` (9:16, Web), `post` (4:5,
  Web) et `carousel` (deux 4:5, Web). `tiles` et `rows` : morceaux côte à côte et l'un
  sous l'autre (1 par défaut).
- **Barre du recadrage** : liste « Préréglage » ; `v` / `Maj+V` ou `Tab` / `Maj+Tab` passe au suivant /
  précédent (`p` jusqu'au 21/10/2026 : c'est aussi la carte de netteté, qui restait
  affichée ; `p` l'éteint aussi pendant le recadrage). Pendant le recadrage aussi : `w`
  les zones d'écrêtage, `<leader> c v` l'image au cran choisi (son cran `<leader> c 0`…`8`,
  `<leader> c p` les couleurs perçues, `<leader> c m` les masses, `<leader> c g` le N&B ;
  la couleur et la sévérité de la carte de netteté, `<leader> p c`, `p j` / `p k` ; retours
  du 28/11/2026).
  - Choisir un préréglage applique son rapport **exact**, son nom et son profil.
  - Le profil n'est appliqué que s'il existe et s'applique, et jamais un profil « tel
    quel ».
  - Le cadre se recentre au plus grand de ce rapport, puis on l'ajuste.
- **Enregistrer comme préréglage** (petite disquette à côté de la liste des
  préréglages ; Enregistrer et Annuler à droite de la barre, à part, retour du
  20/10/2026) : le rapport, le nom et le profil du cadre en cours
  sont écrits dans le fichier de configuration, sans perdre les commentaires
  (`config_edit`). L'identifiant est tiré du nom (`versions::new_id` : minuscules,
  accents retirés, numéro s'il est pris). Appliqué à chaud.
- Fenêtre de réglages : une seule entrée « Préréglages de recadrage », liste déroulante
  des préréglages, « Nouveau… » (copie de celui affiché), « Renommer… », « Supprimer »
  (ceux de l'utilisateur), noms uniques (voir `export.md`) ; liste déroulante des rapports pour `ratio` (comme les profils
  d'export, voir `export.md`).

Au passage (19/10/2026) : les profils d'export, les préréglages et darktable modifiés
dans la fenêtre de réglages s'appliquent désormais **à chaud** (auparavant, il fallait
relancer).
