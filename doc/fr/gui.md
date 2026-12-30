# Interface graphique : `tri-gui`

Application egui/eframe, dans son propre paquet (`gui/`) du workspace Cargo. Le moteur
(`tri`) ne dépend pas d'egui : la séparation moteur / affichage du `CLAUDE.md` est ainsi
garantie par Cargo lui-même.

```sh
cargo run --release -p tri-gui -- <dossier> [--cache <dossier du cache>] [--config <fichier>]
```

Tous les réglages (thème, raccourcis, dimensions de la grille, délais, capacités, couleurs,
et ceux du moteur) viennent du fichier de configuration : voir [settings.md](settings.md)
et [config.example.toml](../config.example.toml). Une configuration invalide est signalée en
rouge dans la barre d'état (détail au survol), et les réglages par défaut sont utilisés.

Toujours en **`--release`** pour s'en servir : en build de débogage, le code Rust n'est pas
optimisé, et le 1:1 du rendu boîtier passe de 0,4 s à 2 s (rotation, conversion pour le GPU),
le 100 % RAW de 4,5 à 7 s. `--cache` utilise un autre dossier de cache que celui du système
(mesures « à froid », essais).

## Ce qui est en place

- **Grille de vignettes** du dossier, alimentée en tâche de fond par le
  [scheduler](scheduler.md) ; seules les lignes visibles sont dessinées
  (`ScrollArea::show_rows`), ce qui tient des milliers d'images.
- **Icônes des panneaux** (17/10/2026) dans la barre d'état : à gauche, panneau des
  dossiers, barre de filtres, bandeau de notation ; à droite, panneau des métadonnées.
  Chaque icône dessine une fenêtre et la bande du panneau, pleine quand il est affiché ;
  le raccourci est rappelé au survol. Mêmes actions que le clavier.
- **Barre d'état** : progression en **gris discret** (`[gui.colors] progress`, gris du
  thème par défaut) plutôt qu'en couleur d'accent, qui attirait le regard sur une
  information de fond (retour du 17/10/2026) ; dossier, nombre d'images (dont RAW), filtre, progression des vignettes,
  des aperçus « rendu boîtier » (masquée s'il n'y a aucun RAW) et des aperçus standard, nom
  de l'image sélectionnée. **Notes** en tête tant qu'elles se lisent en fond (issue n° 15,
  23/10/2026) : un dossier s'ouvre par la liste de ses images (`Folder::scan`), la grille
  s'affiche aussitôt, les notes suivent (`folder::Loading`, `TriApp::poll_loading` ; un
  filtre sur les notes s'applique une fois lues). Les résultats du moteur sont intégrés
  dans le budget d'une image (`[gui] load_budget_ms`, comme les vignettes ; des milliers
  arrivent d'un coup sur un dossier déjà calculé), et ceux déjà connus (ré-annoncés après
  chaque refiltrage) ne sont pas relus. L'ordre retenu est appliqué dès le lancement
  (issue n° 30). Les vignettes, elles, sont lues dans le cache par quelques fils
  (`grid_read`, `[gui] grid_read_threads`) : la grille les attend au plus jusqu'à la fin
  du budget de l'image, puis les prend à une image suivante (19/11/2026 : un cache gardé
  dans iCloud figeait la fenêtre à chaque lecture lente). Les analyses annoncées (empreintes de similarité, scores de netteté,
  parts saturées / bouchées des badges) sont relues dans le cache par un fil chacune
  (`bg_read`) et prises à l'image suivante (19/11/2026 : sur un cache gardé dans iCloud,
  ces lectures figeaient l'interface jusqu'à 5 s). L'histogramme de l'image sélectionnée
  est lu dernier demandé, premier servi (`BgReads::newest_first`, 21/11/2026 : en
  avançant vite sur un disque lent, l'image où l'on s'arrête attendait la lecture de
  toutes celles traversées).
- **Sélection** au clavier ou à la souris ; le scheduler est prévenu (`set_focus`), donc
  l'aperçu de l'image sélectionnée et de ses voisines passe en tête de file.
- **Sélection au clic, survol encadré** (17/10/2026, deuxième version) : la sélection
  (fond turquoise plein) ne change qu'au clic ou au clavier ; la vignette survolée par la
  souris n'est qu'encadrée en gris clair (`[gui.colors] hover`, `[gui.grid] hover_frame`).
  Historique : au départ, survol (fond gris) et sélection (turquoise) se ressemblaient au
  point de faire croire à deux images sélectionnées ; on a d'abord essayé « le survol
  sélectionne » (un seul curseur), mais aller vers le bandeau de notation en traversant
  d'autres vignettes changeait alors l'image notée. Des styles bien distincts (cadre
  contre fond plein) règlent le premier problème sans créer le second. Le pointeur, et
  avec lui le cadre, est **masqué dès qu'on tape** et réapparaît au premier mouvement de
  la souris, dans la grille comme en plein écran.
- **Résumé du dossier ouvert** (« Ce dossier », issue n° 388, 12/11/2026) : section en bas
  du panneau des dossiers, **repliée par défaut** (dépliée, retenue dans l'état
  d'affichage, clé `folders-summary-open`) ; l'arborescence lui laisse sa hauteur. Sur
  tout le dossier, pas la vue filtrée (`Folder::summary`) : photos et leur nombre par
  extension, paires RAW+JPEG, développements par logiciel (ceux d'un logiciel absent ou
  désactivé grisés, la bulle dit qu'ils ne sont ni dans la grille ni dans le total, #386),
  sans note, avec des étoiles, acceptées, rejetées, notes en conflit (seulement s'il y en
  a, en couleur d'avertissement), et où vivent les données de tri (dans ce dossier, sur
  le disque, sur cette machine). Recalculé à chaque image affichée quand la section est
  dépliée (quelques milliers de recherches en mémoire). **Chaque ligne est un filtre**
  (12/11/2026, décidé le 09/11/2026) : un clic montre ce filtre seul, à la place des
  autres ; la ligne s'allume, du même fond que le dossier ouvert dans l'arborescence
  (d'abord à l'accent, soulignée : se confondait avec les titres, 12/11/2026) ; un second clic retire tous les filtres
  ; « Photos » les retire aussi. Extension : `ExtensionFilter` (nouveau, réinitialisé en
  changeant de dossier) ; développements : le filtre « développées » (tous les logiciels
  actifs, ou celui de la ligne) ; sans note (ni étoile, ni drapeau, ni couleur), avec des
  étoiles, acceptées, rejetées, avec un libellé couleur (n'importe lequel, ou une ligne
  par couleur présente, retour du 12/11/2026) : la règle des notes ; conflits : le filtre
  « en conflit ».
  **Illisibles** (`f e`, `core.filter.unreadable`, 26/11/2026 : des DNG abîmés dans un
  dossier de 2 820) : les images dont la vignette n'a pas pu être calculée (échec du
  moteur : fichier abîmé, ou lecture ratée sur un partage SMB), d'après les événements
  `Failed` des vignettes ; une ligne du panneau Filtre, comme « En conflit », toutes deux
  sous « Semblables » (retour du 26/11/2026), montrées seulement s'il y en a (ou allumées) ;
  icône d'une photo fendue (`marks::broken_image`) ; refiltré une fois les vignettes passées. Une image
  recalculée avec succès en sort. Une photo de « Toutes les photos » dont le dossier est
  introuvable ou sur un disque débranché n'est pas illisible mais absente : pas dans ce
  filtre (retour du 26/11/2026).
  **Analysées** (`f a`, `core.filter.analysed`, 27/11/2026 : un NAS en mode léger dans
  « Toutes les photos » grisait les filtres d'analyse) : seulement les photos dont les
  analyses à la demande sont dans le cache. Le filtre regarde **lui-même** le cache de
  chaque photo du dossier (`analysed_reads`, autant de fils que de workers légers) : le
  moteur ne le fait que pour les photos montrées, et après les vignettes (retour du
  27/11/2026 : sur un NAS de 6 000 photos, presque aucune n'était encore regardée, donc
  toutes passaient pour analysées). Une photo pas encore regardée est écartée ; la grille n'est
  refiltrée qu'une fois tout le dossier regardé (vidéo du 27/11/2026 : refiltrer toutes
  les 5 s relançait le moteur sur chaque liste, vignettes revenues une à une, barre d'état
  vide) ; en attendant, le libellé dit où on en est (« Analysées (1 200 / 7 880
  regardées) »). Allumé sous un filtre d'analyse (floues, bien exposées, couleurs,
  palettes proches, semblables), il ne s'éteint pas tant que ce filtre l'est (case
  grisée, `analysed_locked`, retour du 29/11/2026 : éteint, les photos jamais analysées
  revenaient dans le résultat de la recherche par couleur). Un filtre d'analyse sur un
  dossier en mode léger, même en partie (« Toutes les photos »), l'allume de lui-même
  (`follow_analysed`, à chaque refiltrage : une recherche de palette lancée ailleurs, puis
  « Toutes les photos »). Les analyses qui comptent
  sont celles « à la demande » pour la photo (réglages, ou mode léger de son dossier) ;
  `Missing` et `Ready` du moteur tiennent aussi `unanalysed` à jour, quelle que soit la
  liste. Une photo indisponible (dossier introuvable, iCloud non monté, disque
  débranché) n'est pas analysée : écartée, et laissée hors du bouton Analyser. Appliqué avant les filtres d'analyse, qui se dégrisent alors : ils
  ne jugent que des photos complètes. Ligne sous « Illisibles », montrée seulement s'il
  manque des analyses (ou allumée) ; icône d'une photo cochée (`marks::analysed`). À
  droite, centré sous la photo de référence des semblables, le bouton **Analyser**
  (`core.file.compute.missing`, sans touche) : calcule en fond les analyses qui manquent
  aux photos du filtre (celles de la grille, ou, filtre allumé, celles qu'il écarte), une
  tâche par analyse ; grisé s'il n'y en a pas. À la fin d'un calcul, la marque de cette
  analyse est retirée et le refiltrage reprend les photos (le cache redit aussitôt s'il en
  manque encore).
  **Dossier regroupé** (#392, 14/11/2026) : « Photos » = paires + RAW seuls + JPEG seuls,
  chacun une ligne et une case du filtre à trois cases ; sous « Développements », aussi
  « JPEG boîtier » (le JPEG des paires) et « LibRaw ». Les développements montrent toujours deux
  comptes, « photos montrées (développements) », la bulle les explique (le filtre garde
  aussi les JPEG développés, 14/11/2026) ; LibRaw « RAW que
  seul LibRaw développe (tous les RAW) », son clic montre ce qui reste à développer
  (`libraw_only`). Pas cliquables : les paires d'un dossier séparé (la bulle dit comment
  regrouper) et les logiciels inactifs. Pas encore de Ctrl+clic pour combiner (filtres complexes, #138).
  Lus sur le disque, en fond (13/11/2026, `summary::Jobs`) : **avec des versions**
  (`tri::versions::with_versions`, une lecture de sidecar par photo ; recompté quand une
  version change, `versions_epoch`), un filtre comme les autres (`versions_only`) ; la
  **place du dossier dans le cache** (`Cache::folder_usage`, remesurée quand les calculs
  avancent) et **« Vider »**, qui ouvre la boîte « Réinitialiser » sur le cache seul
  (confirmation, mesures). `f d` retire aussi les filtres du résumé
  (`gui/src/app/summary.rs`).
- **Panneau des dossiers** (17/10/2026), à gauche de la grille : emplacements dépliables
  en arborescence, rangés par sections titrées et séparées d'un trait (20/10/2026) ; titres en gras, plus grands que
  les dossiers depuis le 26/10/2026, `[gui.folders] section_scale`, #120) :
  périphériques (cartes, clés, disques externes, montés ou non : un support pas monté
  est grisé, un clic ou `o` le monte puis l'ouvre, clic droit « Monter » / « Éjecter »,
  26/10/2026, #113), disques fixés, réseau (avec les partages mémorisés ; icône
  « serveur » de l'en-tête ou `c` : se connecter à un partage par son adresse,
  `\\nas\photo` ou `smb://nas/photo`, Maj+C ou clic droit l'oublie, 28/10/2026 ; un
  second clic sur l'icône ou la croix au bout du champ referme la recherche, 05/11/2026 ; voir
  [servers.md](servers.md)), hors ligne (dossiers marqués « Disponible hors ligne » au
  clic droit dont le disque n'est pas là, nom estompé, parcourus d'après l'index et le
  cache, #640 : voir [offline.md](offline.md)), dossiers personnels (avec Bureau, Documents,
  Téléchargements, Images), favoris, puis seulement le système (racine, repliée) ; icône
  **Sous-dossiers** à côté du titre (20/10/2026, gardée par dossier depuis le 11/11/2026 ; une case jusqu'au 28/10/2026,
  Actualiser passé au bord droit) : les images des sous-dossiers s'affichent aussi
  (`[gui.folders] subfolders_depth` niveaux), lue à la demande par le
  moteur (`places::Tree`, voir [places.md](places.md)). Le triangle déplie ou replie (le
  double-clic sur le nom aussi), un clic sur le nom ouvre le dossier sans redémarrer
  (`folder::Folder`, voir [folder.md](folder.md)) : les filtres sont gardés, la sélection
  repart de la première image. Un disque ou une carte branchés apparaissent d'eux-mêmes en quelques secondes
  (surveillance du moteur, `places::Monitor`) ; « Actualiser » ou `F5` relit tout de suite
  volumes et dossiers. Chaque volume a une icône « éjecter » : confirmation (modale), le
  dossier ouvert est fermé s'il est sur ce volume (sinon le système refuse), puis
  éjection en fond (`places::eject`) ; le résultat, ou le message du système, s'affiche
  dans la barre d'état. Un volume **fixé** (`[places] fixed`, ex. le disque de travail
  toujours branché) n'a pas d'icône d'éjection mais une icône de disque, non cliquable :
  pas d'éjection par accident (idée de l'utilisateur, 17/10/2026). Au survol, l'icône
  « décharger » passe à l'accent et « éjecter » en rouge (`[gui.colors] error`) : deux
  petites icônes voisines à ne pas confondre (24/10/2026, issue n° 41). Le
  dossier ouvert est déplié et montré au démarrage. `Maj+D` affiche ou masque le
  panneau. Fenêtre étroite (tuiles, colonnes, 12/12/2026) : faute de laisser
  `[gui] min_image_width` points aux images (400), le panneau des dossiers se masque,
  puis celui des métadonnées ; leur touche les remontre sans changer le choix enregistré,
  et ils reviennent quand la fenêtre s'élargit (`NarrowPanels`). Réglages `[gui.folders]` (affiché, largeur, retrait, dossiers cachés). Sans
  dossier en argument, `tri-gui` rouvre le dernier dossier ouvert (`[gui] reopen_last`,
  mémorisé par le moteur dans le dossier de données), sinon s'ouvre sur le panneau,
  avec au centre, en grand et en gris, l'invitation à choisir un dossier. Dernier dossier
  disparu (disque débranché, issue n° 66) : son nom et son chemin au-dessus, et il se
  rouvre de lui-même quand le disque revient (surveillance des volumes), sauf si un autre
  dossier a été ouvert entre-temps (ce serait revenir en arrière sans l'avoir demandé).
  Disque du dossier **ouvert** retiré sans éjection pendant les calculs, puis rebranché
  (issue n° 98) : le dossier est relu et les calculs reprennent (`TriApp::set_volumes`). La barre de filtres passe à la
  ligne quand la place manque.
- **Notation** (17/10/2026) : étoiles, couleurs, accepté / rejeté sur l'image sélectionnée
  (grille ou plein écran), écrites aussitôt dans son sidecar XMP (voir [xmp.md](xmp.md),
  [notes.md](notes.md)). Depuis le 19/11/2026, la note s'affiche tout de suite et
  s'écrit en fond, dans l'ordre (`NoteBook::prepare_edit` / `PendingEdit::run` /
  `finish_edit`, `note_writes.rs`) : sur un support lent (iCloud, NAS), noter figeait la
  fenêtre le temps d'une dizaine d'accès disque. Un échec remet ce qui est sur le disque
  et le dit ; « Notes : n images en écriture » dans la barre d'état si ça dure
  (`[gui] notes_task_ms`) ; annuler, fermer et les actions sur les fichiers et dossiers (renommer, déplacer,
  supprimer : 17/12/2026, une note en attente s'écrivait à l'ancien chemin d'un dossier
  renommé) attendent la fin des écritures ; la
  surveillance du dossier ignore les sidecars en cours d'écriture. Notes chargées à l'ouverture du dossier, avec celles déjà posées
  par darktable, Lightroom ou digiKam. **Pas de notation** (idée de l'utilisateur,
  25/11/2026 : en cours de tri, la même touche d'une passe à l'autre) : `m l` / `m h` une
  étoile de plus / de moins (0 à 5), `m k` / `m j` la couleur suivante / précédente dans
  l'ordre de `[sort] color_order` (sans couleur, puis la première de la liste… ; sous la
  première, plus de couleur ; au bout, rien ne change ; `Notes::step_stars`,
  `Notes::step_color`) ; à la souris, les chevrons ‹ › de part et d'autre des étoiles et
  des couleurs du bandeau de notation. Sur une sélection, chaque image avance d'un pas. Affichage dessiné en formes (pas de glyphes, voir
  `marks.rs`) : drapeau (coche verte / croix rouge), étoiles dorées, pastilles de couleur,
  en bas à gauche de la vignette et du plein écran ; vignette d'une photo rejetée estompée
  (`[gui.grid] rejected_opacity`). Une écriture impossible (sidecar mal formé, disque en
  lecture seule) est signalée dans la barre d'état, et la note affichée reste celle du
  disque. Une seule couleur par photo par défaut (`[xmp] multiple_colors`).
- **Filtres** (17/10/2026) : type (tout / RAW / plates) et notes (au moins n étoiles ;
  acceptées, sans les rejetées ou rejetées ; une ou plusieurs couleurs), combinés.
  Plusieurs couleurs choisies : l'une d'elles (« ou ») ; avec plusieurs couleurs par
  photo (`[xmp] multiple_colors`), un petit bouton ∨ (ou) / ∧ (et) devant les pastilles de
  la barre des filtres (comme « ≥ = ≤ » devant les étoiles ; d'abord « ou » / « et » après
  elles, retours du 12/11/2026) demande toutes les couleurs
  (`core.filter.colors.all`, sans raccourci par défaut ; retour du 12/11/2026). Gardé
  pour les couleurs choisies ensuite, et dans la vue retenue du dossier.
  - Clavier : préfixe `f` (choix de l'utilisateur), suivi de la touche de notation
    correspondante : `f f` type suivant, `f 1`…`f 5` au moins n étoiles (ou exactement,
    ou au plus : `f =` ou le bouton ≥ / = / ≤ devant les étoiles de la barre, 26/10/2026,
    #165), `f 0` étoiles
    indifférentes, `f p` acceptées, `f u` sans les rejetées, `f x` rejetées (la même
    séquence retire le filtre), `f 6`…`f 9`, `f °`, `f ,`, `f .` couleurs (ajouter / retirer),
    `f d` tout effacer (Échap ne fait que fermer le menu). **Au plus haut** (25/11/2026) :
    `f *` (ou le bouton ⤒★ groupé avec le cadenas, après les couleurs) règle le filtre d'étoiles sur la plus haute
    note des photos affichées, cherchée sans le filtre d'étoiles en cours, la comparaison
    (≥ = ≤) gardée : après une passe de N à N + 1 étoiles, les N + 1 sans chercher le
    chiffre, ou à froid les mieux notées ; `f Maj+O` (ou le ⤒●), la
    couleur la plus haute de l'ordre des couleurs, seule la couleur changeant (« et » /
    « ou » gardés). Sans étoile (ou sans couleur de l'ordre) parmi elles : allumé quand
    même, toutes passent, et la première note (ou couleur) le fait suivre (13/12/2026).
    Éteint au bouton, la note ou la couleur qu'il a posée reste en filtre fixe (« ≥ 3 » sur
    des photos de 0 à 2 étoiles, le max met 2, éteint : « ≥ 2 » ; 14/12/2026) ; s'il n'a
    rien posé (rien de noté, ou de chaque dossier), le filtre fixe posé avant revient
    (`stars_before_top`, `colors_before_top`). **Une note qui change la plus haute** (une photo passe au-dessus, ou la
    seule au sommet redescend ; retour du 08/12/2026) : filtres **verrouillés** (défaut,
    13/12/2026), le filtre suit la nouvelle plus haute ; **déverrouillés**, l'interrupteur
    saute mais la note qu'il avait posée reste (aux 2 étoiles, une passe à 3 : le filtre
    reste à 2), et `f *` vise ensuite la nouvelle plus haute (voir « Verrouiller les filtres » ; une note
    venue d'ailleurs éteint seulement le bouton) (`TriApp::follow_top_filters` ; par dossier, rien à
    faire, la plus haute de chaque dossier se recalcule). **Un deuxième clic** (ou `f *` de nouveau ; idée de l'utilisateur,
    28/11/2026) garde **les mieux notées de chaque dossier**, pas forcément à la même note
    (`notes::TopPerFolder`, après les autres filtres ; le dossier de chaque photo, utile
    dans « Toutes les photos », les dossiers choisis, ou avec les sous-dossiers ; un
    dossier sans note disparaît ; recalculée à chaque changement de note, 12/12/2026 : la
    seule photo du haut d'un dossier redescendue, ses voisines à la nouvelle meilleure note
    apparaissent) ; le bouton s'allume, un petit dossier en plus
    (`marks::small_folder`), retenu par dossier (`FolderView::stars_top_per_folder`) ; un
    troisième clic l'enlève. Ce troisième état n'existe que si les photos viennent de
    plusieurs dossiers (plusieurs dossiers, ou un dossier et ses sous-dossiers :
    `photos_from_several_folders`) ; dans un seul, il ne changerait rien, le deuxième clic
    éteint alors le filtre. Dans cet état, les étoiles et la comparaison (ou les pastilles
    et ∧ / ∨) sont grisées à leur place et ne réagissent plus à la souris (retour du
    28/11/2026 : plus clair) ; au clavier, un filtre d'étoiles le quitte. Pareil pour les
    couleurs. Aussi après le leader
    (`<leader> f 3`) : son menu les range sous « f ». Chiffres : le caractère tapé.
  - Souris : **barre de filtres** en haut de la grille (`Maj+F` l'affiche ou la masque,
    `[gui] filter_bar`) : chaque clic déclenche la même action que le clavier (recliquer
    l'étoile active efface le filtre d'étoiles). Des filtres plus complexes (fenêtre ou
    panneau latéral) restent à discuter.
  - Barre d'état : filtres actifs en clair (« RAW · 3 étoiles et plus · sans les
    rejetées »).
  - La sélection est conservée si l'image reste visible ; sinon elle garde sa place dans
    la liste. Noter une image sous un filtre de notes refiltre aussitôt : rejeter une
    photo avec « sans les rejetées » la fait disparaître et sélectionne la suivante (tri
    rapide).
- **Netteté** (17/10/2026, moteur : `tri::sharpness`, voir `sharpness.md`) : en plein
  écran (ajusté ou 1:1 depuis le 21/10/2026), `p` surligne les contours nets (focus
  peaking) ; `p` une deuxième fois montre la carte **seule**, noir sur blanc, sans la photo
  (07/12/2026), une troisième l'éteint. `Ctrl+P` change de couleur et la remet sur la
  photo (3 couleurs réglables, `[gui.sharpness] colors`) ;
  seuil lié au curseur de sévérité (`Ctrl+J` / `Ctrl+K`, curseur dans le bandeau).
  Calculée par le chargeur, teintée au dessin.
- **Témoins des modes** (07/12/2026, idée de l'utilisateur : `w` sans zone brûlée ni
  bouchée semblait ne rien faire) : dans la barre du bas du plein écran, à côté des
  couleurs sur l'image, une icône par mode d'affichage — photo d'analyse (`w`), carte de
  netteté (`p` ; encadrée quand elle est seule), collimateur (`a`), superposition (`o`) —
  à l'accent quand le mode est actif, cliquable comme les autres interrupteurs de la
  barre. Toujours là (les barres ne bougent pas) : gris plus sombre quand le mode ne
  s'applique pas à la photo (pas de collimateur connu). Le curseur de sévérité de la carte de netteté prend la place qui reste à côté
  des notes (retour du 07/12/2026 : il faisait passer la barre à la ligne) : sans son
  triangle, puis plus court, sinon absent (le clavier et la barre des filtres
  restent).
- **Photos floues** (17/10/2026, moteur : score de `tri::sharpness`, voir `sharpness.md`) :
  goutte (contour) sous la vignette (mot « floue » jusqu'au 21/10/2026), ligne « Netteté » du panneau des métadonnées, filtres
  « sans les floues » (`f b`), inversé pour les floues seulement (`f i`) ; jugement relatif à la médiane du dossier. Les barres de
  progression terminées sont masquées (`[gui] progress_hide_done`), la barre d'état reste
  courte. Un clic sur un message de la barre d'état l'efface, erreurs comprises
  (26/10/2026, #157 : une erreur en rouge restait).
- **Collimateur** (17/10/2026) : repère du collimateur de mise au point en plein écran et
  en comparaison (`m`), lu dans le RAW (Fujifilm pour l'instant) ; carré, croix, cercle ou
  cœur (`[gui.view] focus_marker`), couleur `[gui.colors] focus`, liseré sombre dessous
  pour rester visible sur tout fond.
- **Repère de position** (04/11/2026, idée de l'utilisateur : en parcourant les piles,
  on se perdait) : à chaque changement d'image, en grille et en plein écran, un petit
  cadre dit où on en est, « Photo 12 / 94 », avec les piles « Pile 3 / 20 · 2 / 5 » (la
  pile, puis la photo dans la pile ; une photo seule : « Pile 3 / 20 »), et « Dév. 2 / 3 »
  quand on passe en revue les développements (`review_developments`), qui comptent pour
  une photo ; en plein écran, un clic sur l'image ou Entrée le remontre (`Stacks::photo_number`,
  `stack_number`, `development_number`). `[gui.position] seconds` (2 ; 0 : jamais ; -1 :
  toujours ; fondu sur la fin) et `place` (`center`, `top-left`, `top-right`,
  `bottom-right`, `bottom-left`).
- **Barre de position** (`[gui.position_bar]`, #537, 21/11/2026, idée de l'utilisateur :
  en triant en plein écran, on ne sait plus où on en est, et personne ne regarde la barre
  d'état), sur la liste affichée (filtrée : ce que ← / → parcourent). Deux formes
  (`shape`, `split` par défaut avec `place = "panel"`, choix de l'utilisateur) : `segmented`, une barre découpée en segments, un par pile, aussi
  large que la pile, la pile en cours éclairée (`accent_light`) et la photo marquée
  (`accent`, 3 points au moins dans un grand dossier) ; `split` (idée de l'utilisateur,
  plus lisible avec de petites piles dans un grand dossier), trois barres : en haut la
  photo dans la pile et la pile dans la liste, côte à côte, en dessous la photo dans la
  liste. Sans piles, une seule barre. Deux places (`place`) : `overlay`, le long du bas de
  l'image, masquée avec les infos sur l'image (`t`), durée `seconds` (-1 : toujours) ;
  `panel`, une section « Position » sous l'histogramme du panneau de droite, toujours
  visible, en grille aussi (une recherche de palettes lancée du plein écran passe en
  grille : le panneau ne remonte pas ; sans résultat, histogramme et position gardent
  leur place) (pendant le calcul de l'histogramme, le précédent reste affiché, `last_histogram` :
  sinon il clignotait et la barre sautait à chaque image ; grisé si le calcul dépasse
  `[gui.metadata] histogram_stale_ms`, 400 ms, sur un disque lent par exemple). Sur l'image, les notes et les repères du bas remontent au-dessus d'elle
  (`marks_area`). Jamais pendant le recadrage. **À la souris** (#650, 04/12/2026) : un
  clic va à la photo sous le pointeur, et la barre se tire pour défiler ; en trois barres,
  celle du haut à droite va à la couverture de la pile, et le geste reste sur la barre où
  il a commencé (`Position::target`). Une barre verticale de la place dans la pile a été
  essayée puis retirée (redondante avec la barre segmentée). Position seulement (décidé le
  21/11/2026 : colorer selon le tri viendra quand on saura quoi y montrer d'utile ;
  l'utilisateur trie par passes d'étoiles). Géométrie testable à part dans
  `gui/src/position_bar.rs` (`Position::layout`, `split`), segments par
  `Stacks::photos_per_group` (développements comptés avec leur photo). Épaisseur
  `thickness`.
- **Palette de couleurs** (#492, 21/11/2026). Section « Couleurs » du panneau de droite,
  en grille et en plein écran, en bas du panneau : surtout pour voir. La **source** : « Comme la
  grille », coché par défaut, suit le rendu des vignettes (JPEG boîtier, couverture : le
  rendu de chaque développement et le JPEG boîtier des photos sans développement,
  logiciel, RAW) ; en plein écran, « Comme la vue » (24/11/2026) : le rendu affiché de
  l'image (`r`, « Rendu affiché »), sauf pendant une recherche par couleur, qui garde sa
  source (en changer l'arrêterait) ; décoché, une liste sur le modèle du rendu affiché (`palette_source`,
  `palette_follow_grid` de l'état d'affichage, retenus) : aucune (rien ne se calcule),
  « JPEG boîtier », « Couverture », chaque logiciel de développement actif (tous ses
  développements, clones compris), « RAW LibRaw ». Choisie,
  les palettes du dossier se calculent en fond (`Scheduler::set_palette`, avancement
  « palettes » dans la barre d'état). Pour l'image sélectionnée : la **bande** des
  couleurs, chacune aussi large que sa part, la **roue chromatique** (teinte en angle,
  chroma en racine du rayon pour étaler les couleurs peu saturées d'une photo, taille
  selon la part) et la liste des couleurs ; avec un logiciel, chacun de ses développements
  de la photo avec sa bande, nommés quand il y en a plusieurs (seul, le nom répétait la
  source). Un clic sur une couleur (bande, point de la roue,
  pastille de la liste) cherche les images qui la contiennent ; un clic sur un `#rrggbb` le
  copie. Lecture du cache en fond, la dernière demandée d'abord (`palette_reads`).
  Dessin dans `gui/src/palette_view.rs`.
- **Recherches de palettes** (section Filtre, sous les autres filtres, même forme : case,
  icône, nom ; et dans la barre des filtres du haut, avec les autres ; grisées sans source ;
  retours du 21/11/2026). Seuil et tolérance retenus par dossier comme les autres curseurs
  (`tri::palette::folder_threshold` / `folder_radius`, écrits au lâcher du curseur). **Couleurs proches** (une
  cible, action `core.filter.similar_colours`) : la grille ne garde que les images dont la palette
  est à moins du seuil de celle de l'image (curseur dessous, double-clic : valeur de
  départ, `[colours] similar_threshold` / `similar_max`), de la plus proche à la moins
  proche. **Couleur** (icône pipette, action `core.filter.colour` : cochée, la dernière
  couleur cherchée, sinon la boîte de choix). À droite du nom, la **pastille** de la
  couleur : un clic ouvre la boîte de choix (retour du 21/11/2026) — roue TSV (teinte en
  angle, saturation au rayon, à la valeur en cours ; la clarté d'OKLab, essayée, ne parlait
  pas), R V B, teinte / saturation / valeur, `#rrggbb`, et une
  **pipette** : la boîte se masque, un clic n'importe où dans la fenêtre relève la couleur
  (sur une vignette ou l'image en plein écran, la couleur moyenne d'une petite zone de
  l'image d'où la palette est tirée, lue en fond ; ailleurs, le pixel de la capture de la
  fenêtre), puis la boîte revient ; sur une image, un **collimateur** montre la zone
  moyennée (`[colours] pick_area`, 2 % du grand côté), et la loupe l'agrandit pour viser
  juste (idée de l'utilisateur, 21/11/2026) ; pipette armée, `z` seul zoome à 100 % et `m`
  seul allume la loupe (portée `Eyedropper`, actions `core.eyedropper.zoom` et
  `core.eyedropper.loupe`, retour du 28/11/2026 : `z z` et `z m` ailleurs) ; cette loupe est
  celle de la pipette, à part de celle de `z m`, et s'éteint avec elle (la boîte revenue,
  les vignettes ne restent pas grossies au survol) ; « Valider » garde la recherche.
  **Plusieurs couleurs** (#492, idée de l'utilisateur, 23/11/2026) : en haut de la boîte,
  les couleurs cherchées, en pastilles comme les autres (`[gui.colour_search] max`
  emplacements, 5 ; retours du 23/11/2026) : rien par défaut, un « + » dans les vides. Un
  clic sur la roue (ou la pipette) **remplit le premier emplacement vide**, et le glisser
  le règle tant que le bouton reste enfoncé ; au relâcher, plus rien n'est choisi : le clic
  suivant remplit l'emplacement suivant (plus de « + » à cliquer avant, ni de doublon).
  Cinq rangées et rien de choisi : le dernier est retouché. Une **pastille** cliquée fait
  comme un clic sur la roue ; une **valeur tapée** (R V B, T S V, `#rrggbb`) remplit de
  même le prochain vide, puis le retouche (elles ne changeaient que la roue, pas la
  recherche). Un clic sur un emplacement
  plein le **choisit exprès** (sa pastille plus grande) : la roue, les valeurs et la
  pipette le retouchent, autant de fois qu'on veut, jusqu'à un clic sur un « + », qui ne
  range rien (il dupliquait la couleur choisie) : plus rien de choisi, le prochain vide
  (son « + » plus marqué) est rempli au clic suivant ; clic droit « Vider » (les suivants
  avancent). Au clavier, les flèches remplissent de même le prochain vide au premier
  appui, puis le retouchent. À l'ouverture, la recherche en cours ou la dernière,
  même d'une seule couleur, la première choisie ; rien de rangé, « Valider » prend la
  couleur de la roue. Centrées entre deux traits fins.
  **Aperçu en direct** (retour du 23/11/2026) : à chaque changement de couleur dans la
  boîte, la grille cherche derrière, au plus une fois par `[gui.colour_search] live_ms`
  (150 ms ; 0 : pas d'aperçu) ; l'ouverture ne lance rien ; filtre éteint, changer la
  couleur, la tolérance ou le mode lance la recherche ; « Valider » (ex-« Chercher »)
  garde la recherche, « Annuler » ou la croix rendent celle d'avant (ou aucune) et le
  tri d'avant. **Réinitialiser** (en bas à gauche) vide les emplacements, remet la roue au
  blanc (son centre, 100 %) et arrête la recherche ; « Valider » juste après laisse la grille sans recherche et
  oublie les couleurs d'avant (la boîte se rouvre vide).
  **Roue et harmonies** (idée de l'utilisateur, 23/11/2026, comme Adobe Color ; la roue
  toujours en pleine luminosité, la valeur au champ V : dessinée à la valeur de la couleur
  réglée, elle changeait d'aspect d'une couleur à l'autre ; à gauche, un **curseur
  vertical de la valeur**, de la pleine luminosité au noir : la couleur choisie, sinon la
  dernière rangée, double-clic 100 % ; une couleur nouvelle prise sur la roue est celle
  qu'on voit, à 100 %, une couleur retouchée garde sa valeur) : sous la
  roue, la **roue des peintres** (RJB : rouge, jaune, bleu ; complémentaire du bleu :
  l'orange, `palette_view::RYB_TO_RGB`, par paliers) ou la **roue de l'écran** (RVB, TSV ;
  complémentaire du bleu : le jaune), `[gui.colour_search] wheel` ; et sept
  **harmonies** en icônes (`palette_view::Harmony`) : complémentaire, complémentaire
  adjacente, analogue, triade, rectangle, carré, camaïeu. Un clic : la couleur réglée
  devient la base (premier emplacement), les autres emplacements suivent (au plus `max`) ;
  la même harmonie une seconde fois la détache, couleurs gardées. Sur la roue, chaque
  couleur rangée a son point (celle qu'on règle plus grand), reliée au centre par
  l'harmonie ; glisser un point fait **tourner** l'harmonie (les autres suivent ; loin de
  tout point, la base) ; le point glissé devient celui qu'on règle (sa pastille en haut, plus grande que les
  autres : un cadre blanc était trop présent). Choisir un
  emplacement ne fait que le choisir ; retoucher n'importe quel point (roue, valeurs,
  pipette) fait tourner l'harmonie (retour du 23/11/2026 : retoucher un autre emplacement
  que la base la détachait, et choisir revenait à retoucher) ; elle ne se détache qu'en
  recliquant son icône, ou en rangeant ou vidant un emplacement.
  Disposition (retours du 23/11/2026) : la boîte a la largeur de sa ligne du milieu
  (`Dialog::width` ; le trait sous le titre prenait sinon toute la place disponible, et la
  boîte s'étirait sur un grand écran), le bloc des valeurs et des
  pastilles calé à droite sur les boutons, RJB / RVB à droite de la ligne des harmonies.
  Capture : `TRI_GUI_ACTIONS=colour_dialog:#2050c0,harmony:triad`. En bas
  de la boîte (retours du 23/11/2026) : la **tolérance**, le même curseur que celui du
  panneau (retenue par dossier, double-clic : valeur de départ), et le **nombre de photos**
  trouvées par l'aperçu en direct. En hiérarchique, la tolérance **s'élargit de rang en
  rang** (`[colours] colour_widen`, 0,25 : la deuxième couleur ×1,25, la troisième ×1,5…) :
  la première couleur plus précise que la dernière. **Chercher ces couleurs** (les
  jumelles à droite de la source, section Couleurs, depuis le 24/11/2026, et à droite du cran dans les couleurs en grand depuis le 25/11/2026, qui se ferment, rouvertes par « Annuler » ; la **superposition** de composition sur l'image des couleurs en grand (idée du 24/11/2026 : voir les masses par rapport aux tiers, à la spirale…), `o` et `Maj+O` agissant derrière la boîte, ou sa liste « Superposition » sous les cases (`palette_view_overlay`) ; un bouton sous
  la palette avant) : celles du cran affiché, ses couleurs principales (les plus présentes, sans
  les miettes sous `colour_min_share`, au plus `max`) dans la boîte, cherchées tout de
  suite, à ajuster ; « Annuler » rend la recherche d'avant. **Couleurs en grand** (à côté,
  action `core.view.colours`, `g c`, comme `g i` pour le grand histogramme depuis le
  23/11/2026 (`Maj+I` jusque-là ; dedans, `g` reste le canal vert, Échap le ferme) ; `c 0`…`8` (préfixe `c` comme `f` pour les filtres, depuis le
  28/11/2026 ; `<leader> c …` aussi) choisit le cran (0 l'image, 1 la moyenne), `<leader> c p` les couleurs perçues (actions `core.colours.step.N`, `core.colours.perceived`), `<leader> c *` ou la case **« Auto »** à gauche du curseur (`core.colours.auto`, idée du 06/12/2026 ; cochée au départ, comme celle du lissage : rien à régler pour voir ; le panneau, lui, garde alors la palette de la photo, celle des recherches, et ne suit qu'un nombre choisi) le nombre de couleurs trouvé d'après la photo (le nombre au « coude », puis les couleurs d'un même dégradé réunies, `palette::auto_count` et `merge_soft`, `[gui.colours_view] auto_gain`, `auto_soft`, `auto_side`, voir `palette.md` ; curseur grisé sur le nombre trouvé, celui d'avant pendant un calcul, dit par « Calcul en cours… » sur l'imagette (`computing_badge`, 06/12/2026 : une ligne à côté du curseur changeait la taille de la boîte), `ColourStep::Auto` dans les clés ; un cran choisi au clavier la retire ; masses et N&B s'appliquent ensuite), `<leader> c m` le mode **« masses »** (`core.colours.masses`, idée du 24/11/2026 : une carte claire de la photo pour la composition ; case « Masses » de la boîte et, sur la même ligne, une case « Auto » (cochée au départ) et le curseur du **lissage** seul (06/12/2026 : l'utilisateur le mettait au plus fort et ne touchait pas aux autres, peu intuitifs ; avant, trois curseurs sous un triangle) : en « Auto » (`<leader> c /`, `core.colours.masses_auto`), le plus fort lissage qui garde toutes les couleurs (`palette::auto_smooth`, dichotomie sur une image de `masses_auto_side`, curseur grisé sur la valeur trouvée, décoché il repart de là ; `<leader> c l` / `c L`, `core.colours.smooth_more` / `smooth_less`, un cran de `masses_smooth_step` de plus / de moins, « Auto » retiré, seulement masses cochées (12/12/2026 : en mode simple, rien ; avant, les masses s'allumaient) ; juste après, « l » ou « L » seuls continuent tant qu'on les tape dans `[gui] key_repeat_timeout_ms`, relancé à chaque appui, comme le repeat-time de tmux, toute autre touche en sort, `Keymap::repeat_chords`, la valeur dite dans la barre d'état ; un seul calcul en fond à la fois, la dernière valeur demandée ensuite, retour du 06/12/2026 : en faisant glisser le lissage, un calcul par valeur épuisait la mémoire) ; la taille minimale d'une tache suit le lissage (`masses_area_per_smooth`), le poids de la clarté est fixé (`masses_lightness`), `[gui.colours_view] masses_*` ; `palette::masses`, à partir de 2 couleurs ; N&B et masses actifs à tous les crans, 06/12/2026 : grisés sous 2 couleurs, un N&B coché restait sur la photo au cran 0 sans pouvoir être retiré ; vaut aussi pour l'image au cran choisi), `<leader> c v` l'**image affichée au cran choisi** en plein écran et en recadrant une version (`core.colours.image`, idée du 24/11/2026 ; éteinte en quittant le plein écran, 06/12/2026 : Entrée, `c v`, Échap, Entrée remontrait les couleurs ; boîte fermée, `c p`, `c g` et `c m` la montrent aussi ; hors plein écran, tous les raccourcis `<leader> c …` ouvrent la boîte, `open_colours_box_in_grid`, 06/12/2026 : en grille rien ne se voyait ; `show_colours_on_image`, 06/12/2026 : un seul raccourci pour voir les couleurs en plein écran ; couleurs invisibles, boîte fermée et rien sur l'image, tout raccourci `<leader> c …` repart des réglages par défaut (Auto, perçues, N&B et masses décochés, `reset_colours`) et allume son option, puis montre le résultat, la boîte en grille, l'image en plein écran (`reveal_colours`) ; visibles, il bascule ce qu'on voit ; 06/12/2026 : `c g`, `c v`, `c g` montrait l'image en couleurs, `c m`, `c g`, Échap, `c m` montrait encore le N&B ; allumée ainsi, elle s'éteint quand les options reviennent comme avant, deux fois `c g` : l'image initiale ; en attendant un calcul, seulement ce qui était à l'écran, la photo sinon, et « Calcul en cours… » par-dessus, `colours_image_shown`, sans montrer un autre réglage déjà calculé ; bouton du bandeau, un cadre et ses aplats ; tirée de l'aperçu ajusté, aussi zoomée, calculée en fond à la demande et gardée, `colours_image`, `posterized_image` partagé avec les couleurs en grand ; en attendant un cran, l'autre cran de l'image reste, sinon l'image telle quelle) ; la palette du **panneau** suit aussi, sans ouvrir la boîte (cran rappelé sous la source ; au cran 0 sans couleurs perçues, la palette du dossier ; `palette_step`, même calcul en fond que la boîte ; en attendant un cran, celui d'avant reste, de la même photo ou, en changeant de photo, au même nombre de couleurs, plutôt que la palette du dossier ; crans gardés, `[gui.colours_view] cache`). À droite du sous-titre « Source » (idée de l'utilisateur, 24/11/2026) : un **œil** (couleurs perçues) ou **quatre pixels** (couleurs mesurées, celles du fichier), un clic bascule, pour le panneau comme pour les recherches (« Couleur », « Couleurs proches », jumelles, piles par palette, refaites ; palette perçue du cache depuis le 24/11/2026, voir `palette.md`) ; la même icône, à garder en vue, à côté de la pipette dans la boîte des couleurs et, dans le filtre, au-dessus de la cible (la pastille de la couleur cherchée au-dessus de la référence : deux colonnes, `perceived_toggle`, `colour_patch`) ; des **jumelles** ouvrent la boîte de recherche des couleurs (`palette_source_icons`, `marks::pixels`, `marks::binoculars`) ; un clic sur la bande ou la roue de la palette du
  **Dans la boîte ouverte** (12/12/2026, comme le grand histogramme) : les mêmes lettres seules, sans `c` — `g` N&B, `m` masses, `p` perçues, `*` et `/` les « Auto », `l` / `L` le lissage (portée `Scope::Colours`, aide « ici » à elle) ; ailleurs, `c` puis la lettre (`Action::prefix`). En mode simple (masses décochées), `l` et `L` ne font rien, ni là ni ailleurs (`c l`) : pas de lissage sans masses. Les chiffres y restent aux étoiles, et `v` (l'image en couleurs, en plein écran) garde `c v`.
  panneau l'ouvre aussi, comme l'histogramme ; idée de l'utilisateur du 23/11/2026) : une boîte déplaçable
  comme le grand histogramme, pour voir les **rapports de masses** de la photo en
  surbrillance (l'image d'où vient sa palette) ; à droite de l'image (retour du
  23/11/2026 : dessous, la boîte était déséquilibrée), un curseur à crans : 0
  l'image telle quelle, 1 sa couleur moyenne (la dominante), n l'image en n couleurs (chaque
  pixel remplacé par la plus proche, `palette::posterize`), jusqu'à `[gui.colours_view]
  max` (8) ; **boîte simplifiée** par défaut (`[gui.colours_view] simple`, retour du 09/12/2026 : les couleurs perçues tombaient presque toujours à côté) : sans « Couleurs perçues » ni « Ombres » (décochées), le lissage des masses au plus fort qui garde toutes les couleurs (« Auto », pas `masses_smooth_max` : un pull de 3 % était avalé) sans son curseur ni sa case, leurs raccourcis cachés (`Action::available`, `actions::set_simple_colours`), et l'œil des couleurs perçues aussi, dans le panneau, le filtre et la boîte de choix de couleur (recherches en couleurs mesurées) ; boîte complète : case **« Ombres »** (essai du 09/12/2026, `[colours] shadow_space`, `set_shadow_space` : les couleurs choisies dans l'espace des ombres plutôt que par familles de teintes, manuel et « Auto », images calculées oubliées ; voir `palette.md`) ; **N&B** au choix (`<leader> c g`, `core.colours.grey`, à la place des fausses couleurs
  depuis le 24/11/2026, « en moins criard » : chaque couleur en gris selon sa clarté, du
  noir au blanc à pas égaux selon le nombre de couleurs, `palette::grey_levels`, la bande des
  proportions coupée en deux en légende, à la même hauteur, chaque gris au-dessus de sa couleur (06/12/2026 :
  une rangée de pastilles côte à côte ne se lisait pas) ; au cran 0, l'image en gris ; l'ancienne clé `false_colours`
  est ignorée) ; à droite, la palette du cran (un clic sur une couleur la
  ferme et ouvre la boîte des couleurs sur elle, sans chercher encore ; la main seulement
  sur ce qui se clique). Dans le panneau aussi, une couleur de la liste ouvre la boîte
  des couleurs plutôt que de filtrer (retours du 23/11/2026 : la couleurs en grand restait
  ouverte sur une grille vide). **Couleurs perçues** (expérience du 23/11/2026, idée de l'utilisateur : sous
  une lumière violette, un visage beige rosé paraît orange) : les couleurs adaptées à la
  lumière de leur entourage, les zones qui tranchent pesant plus
  (`palette::posterize_with`, réglages `[colours] perceived_*`) ; au cran 0, l'image
  « telle que vue », avec la palette perçue du cran `[colours] colors` (6), saturation
  comprise, l'image restant intacte (retour du 23/11/2026 : les deux différaient). Ni le cache ni la recherche n'en tiennent compte (à décider à
  l'usage). Calculé en fond, à la demande ; changer d'image (flèches) la suit, Échap la
  ferme. Son titre, comme celui du grand histogramme, nomme un développement par sa photo
  et son logiciel, « DSCF6228 (Darktable) » (`image_title`). La boîte des couleurs ouverte
  sur des couleurs (cliquées dans une palette, ou la recherche d'avant) les cherche tout
  de suite, en grille même depuis le plein écran ; « Annuler » ramène d'où l'on vient
  (plein écran sur la même photo, couleurs en grand). Capture : `TRI_GUI_ACTIONS=core.view.colours,palette_k:4g`. **Clavier** (retour du
  23/11/2026 : la boîte ne se pilotait qu'à la souris, et derrière elle les flèches
  déplaçaient la sélection) : la grille ne reçoit plus rien tant que la boîte est ouverte ;
  hors saisie dans un champ, `1`–`5` choisissent une couleur (un vide : plus rien de
  choisi), ← → ou `h` `l` la teinte (`key_hue_step`, 5° ; Maj : 1°), ↑ ↓ ou `k` `j` la
  saturation (Maj : la valeur ; `key_step`, 0,05 ; hjkl avec le profil vim seulement, retours du
  23/11/2026), `a` l'harmonie suivante (Maj : précédente ; après la
  dernière, aucune), `m` le mode, `w` la roue, `p` la pipette, Suppr vide la couleur
  choisie, `+` / `-` la tolérance (`key_radius_step`), Entrée valide, Échap annule. Des
  touches de boîte, comme les flèches des listes : pas dans `[keys]` ; dites dans les
  bulles des boutons. Une image doit les contenir **toutes** (même tolérance pour toutes : une par
  couleur serait ingérable). À droite, **Absolue** (toutes comptent pareil : la moyenne des
  distances) ou **Hiérarchique** (la première compte le plus, chaque suivante
  `[colours] colour_hierarchy` fois la précédente, d'après sa présence dans l'image, la
  proximité départageant : l'image où la première couleur occupe le plus de place passe
  devant ; deux recherches aux mêmes couleurs dans un autre ordre gardent les mêmes images,
  dans un autre ordre ; un ordre exigé des
  surfaces, essayé en idée, aurait vidé les résultats) ; le choix est écrit dans
  `[gui.colour_search] mode`. Troisième mode, **Moyenne** (idée de l'utilisateur,
  23/11/2026) : la couleur moyenne de chaque image (celles de sa palette, pondérées par leur
  part) comparée à la première couleur, la teinte et la saturation surtout (clarté comptée
  `[colours] mean_lightness` fois) : les photos à dominante de cette couleur, pas celles
  qui en ont un peu (une photo bleue avec un peu de peau sort d'une recherche de la peau,
  pas d'une recherche de la peau en moyenne) ; une photo bicolore a une moyenne grise et
  ne sort qu'en recherche ordinaire. Les autres emplacements sont cachés (retour du
  23/11/2026 : grisés, c'était bizarre), leurs couleurs gardées pour les autres modes ;
  toute retouche (roue, pastille, valeurs, clavier, pipette) va dans la première, un seul
  point sur la roue. Mesuré sur 116 photos de quatre séances : les 6 photos à dominante bleue
  entre 0,07 et 0,09 d'un bleu, les suivantes à 0,17. Une nouvelle recherche (couleurs, mode, palettes
  proches) choisit la meilleure réponse et remet la grille au début (retour du 23/11/2026 :
  la sélection d'avant restait choisie et la grille défilait jusqu'à elle, au milieu des
  résultats ; les meilleurs, au-dessus, ne se voyaient pas). Sous les valeurs, trois rangées de **pastilles**, sans titres (ça se voit) : franches
  (`pure` : lumières de studio, rouge et bleu francs), « photo » (`photo` : ciel,
  feuillage, peau, coucher de soleil, mer, terre) et libres (`own`, `own_max` : un clic
  sur une pastille vide y range la couleur réglée, clic droit « Remplacer » ou « Vider »,
  écrites dans la configuration) ; un clic sur une pastille pleine la prend pour la
  couleur réglée. La pastille du filtre montre les couleurs côte à côte. Capture :
  `TRI_GUI_ACTIONS=colour_dialog:#d03020 #2050c0`. Ou un clic sur une couleur
  de la section Couleurs : les images dont une couleur de la palette est assez proche, la plus
  proche d'abord (un seul curseur, la tolérance, `colour_radius` / `colour_radius_max` ;
  miettes sous `colour_min_share` ignorées). Règles communes : une recherche à la fois ;
  celles pas encore calculées restent, à la fin (sinon le calcul en fond, qui ne voit que
  la liste, ne les ferait jamais) ; celles sans palette possible partent ; **noir et blanc
  et couleur ne se mélangent pas** (`Palette::is_monochrome` : toutes les couleurs sous
  `mono_chroma`, ou teintées, sépia, virage, sous `mono_toned_chroma` et dans
  `mono_hue_spread` degrés de teinte ; la série brune en couleur de l'utilisateur, teintes
  sur 26°, reste en couleur, un sépia type, 14°, est monochrome ; plus de `colour_min_share` des vrais pixels au-delà de `mono_toned_chroma`
  (couverture fine) : en couleur, un portrait chaud peu saturé n'est plus pris pour un
  sépia, retour du 21/11/2026). Selon la couleur cherchée (22/11/2026) : **grise**, le noir et
  blanc pur seulement (`Palette::is_grey`) ; **peu saturée** (chroma entre `mono_chroma`
  et `mono_toned_chroma` : peau, beige, sépia), tout sauf lui (c'est ce que contient une
  image teintée) ; **saturée**, ni noir et blanc ni teintées. Couleurs proches :
  le noir et blanc pur d'un côté, le reste de l'autre (la distance départage teintées et
  couleur). Lancée du plein écran, une
  recherche montre ses résultats en grille ; le haut du panneau ne bouge pas, même sans
  résultat. Mentionnée dans le résumé des filtres ; inversible comme les autres filtres sur le
  contenu (inversée : ce qu'elle écarte, dans l'ordre habituel) ; décocher, effacer les
  filtres (`f d`) ou changer de source y met fin. Les palettes du dossier sont lues en fond à leur
  arrivée, la grille refiltrée de temps en temps (`analysis_refilter_ms`).
- **Bout de la pile ou de la liste** (`[gui.end]`, #307, 05/11/2026) : en plein écran,
  ← / → qui ne bougent plus le disent un instant, dans le même cadre que le repère de
  position (« Fin de la pile », « Début de la pile », « Fin de la sélection », « Début
  de la sélection », celle-ci aussi au bout de la dernière pile ; `TriApp::at_end`,
  `end_mark`), au centre par défaut.
- **Notes sur l'image** (`[gui.notes]`, 04/11/2026, retours de l'utilisateur) : en plein
  écran, les notes de l'image (drapeau, étoiles, couleurs) dans le même cadre que le repère
  de position (`mark_frame`, `mark_opacity`), sur le même principe : durée après un
  changement d'image ou de notes (`seconds`, 2 ; 0 : jamais ; -1 : toujours ; clic sur
  l'image ou Entrée : remontrées) et place (`place`, `bottom-left`), bandeau du bas affiché
  ou non. À la même place que le repère, les notes restent et le repère se met à côté
  (au-dessus en bas, en dessous en haut et au centre).
- **Filtres et tri par dossier** (30/10/2026, `state::FolderView`) : les filtres (RAW /
  JPEG, étoiles et leur comparaison, couleurs, drapeaux, netteté, exposition,
  développées, inversion), le tri et, depuis le 31/10/2026, le **rendu des vignettes**
  (`f d` : JPEG boîtier, couverture, un logiciel, LibRaw ; `[gui.grid] render` est la
  valeur d'un dossier jamais réglé, pas celle du dossier précédent : on trie en JPEG
  boîtier, on revient sur un dossier traité en couverture ; au lancement, le dossier rouvert
  garde son rendu d'un logiciel, vérifié une fois les logiciels cherchés : il retombait
  sur le JPEG boîtier, vidéo du 23/11/2026) et, depuis le 11/11/2026,
  **« Empiler automatiquement »** (`[gui.grid] stacks` pour un dossier jamais réglé), les
  logiciels du filtre « développées », la case **« Sous-dossiers »** (`[gui.folders]
  subfolders` pour un dossier jamais réglé), l'**image courante** et les **piles
  dépliées** (#414 ; ces deux-là écrites en quittant le dossier ou en fermant `tri`, pas à
  chaque image ; l'image retrouvée est mise en haut de la grille et y reste pendant que
  les piles se forment, jusqu'au premier clic, défilement ou raccourci) de chaque dossier
  sont retenus
  dans les données du dossier (`view.json`, écrit quand ils changent ;
  [store.md](store.md)) et repris à son ouverture, au lancement compris ; un logiciel désactivé ou désinstallé depuis
  cède la place à la couverture, ou au JPEG boîtier sans aucun logiciel (05/11/2026) ;
  un dossier sans rien de retenu s'ouvre sans filtre, dans l'ordre retenu pour tous. La recherche par nom n'en
  fait pas partie. Les filtres qui ne sont pas retenus par dossier, « en conflit » et
  « illisibles », s'éteignent en ouvrant un autre dossier, comme le filtre fixe gardé
  avant « max » (revue du 14/12/2026 : ils donnaient une grille vide dans le dossier
  suivant) ; le même dossier rouvert les garde.
  `[gui] remember_folder_view = false` : comme avant, les filtres du dossier précédent
  restent. **En plein écran aussi**, la barre des filtres (Maj+F) et tout le panneau de
  droite (filtres, grille) : on note par passes (1 étoile, filtre, 2 étoiles…) sans
  repasser par la grille.
- **État d'affichage gardé** (17/10/2026, `gui/src/state.rs`) : ce qu'on affiche ou
  masque d'une touche (collimateur, carte de netteté, zones, histogramme, panneaux,
  barres, avance automatique) est repris au lancement suivant, depuis `gui-state.toml`
  du dossier de données ; la configuration ne donne que la valeur du premier lancement
  (`[gui] remember_display = false` : toujours elle). Écrit seulement quand l'état change
  (fichier temporaire puis renommage), jamais pendant une capture automatique ni dans les
  tests (dossier de données temporaire). **La fenêtre aussi** (25/10/2026, issue n° 58) :
  taille hors agrandissement, position du cadre (absente sous Wayland, qui ne la donne
  pas) et agrandie, suivies à chaque image (`TriApp::track_window`) mais retenues une fois
  immobiles depuis `[gui] window_save_ms` (1 s), ou à la fermeture ; reprises au
  lancement (`state::restore_window`), `[gui] window` ne servant qu'au premier. Sous
  Wayland, egui ne donne pas non plus le rectangle intérieur (il demande la position) :
  la taille vient de la zone de dessin (retour du 25/10/2026 : rien n'était retenu). La
  position, elle, reste au compositeur : Wayland ne laisse pas une application placer sa
  fenêtre. L'agrandissement demandé à la création de la fenêtre y est ignoré (retour du
  26/10/2026) : il est redemandé à la première image si la fenêtre ne l'est pas.
- **Aide-mémoire des touches** en haut à droite du plein écran (« b : rendu boîtier / RAW,
  z : 1:1… ») : masqué par défaut depuis le 17/10/2026 (il mordait sur l'image, F1 ouvre
  l'aide complète avec recherche) ; `[gui.view] key_hints = true` pour le retrouver.
- **1:1 depuis la grille** (17/10/2026) : `z z` (au clavier seulement depuis le 07/11/2026 :
  en grille, le bouton « 1:1 » du bandeau a laissé la place à la loupe réglable) ouvre
  l'image sélectionnée directement à 100 %, pour vérifier vite la netteté ; Échap ramène
  à la grille. Au clavier et au bouton, le 1:1 est **centré sur le collimateur** quand le
  boîtier l'a enregistré (`[gui.view] zoom_on_focus_point`), sinon au milieu ; si les
  métadonnées ne sont pas encore lues, il se recentre dès leur arrivée. Le double-clic
  zoome toujours sur le point cliqué.
- **Bandeau de notation, à droite** (17/10/2026) : 1:1 (fond turquoise quand on y est),
  image précédente / suivante (chevrons, utiles surtout en 1:1) et avance automatique (étoile suivie d'une flèche : « après une
  note, on avance » ; fond turquoise quand elle est active), en boutons à icône
  (`[gui] bar_icon_size`), libellé et raccourci au survol.
- **Histogramme en courbe lissée** (18/10/2026, retour : les barres faisaient escalier) :
  les cases du moteur sont regroupées en classes (`[gui.histogram] classes`), lissées par
  un noyau gaussien (`smoothing`, écart type en classes), puis dessinées en surface pleine
  par canal avec un liseré. Les classes larges comblent les cases vides d'un JPEG en
  échelle IL (l'ancien « peigne »). **Pastilles** saturés / bouchés des coins : allumées
  au-delà de `indicator_min` (0,1 % des pixels) et non plus dès un pixel (sur DSCF0305 :
  0,007 % de bouchés, quelques pixels morts, allumait la pastille, la courbe loin du
  bord). Le **grand histogramme** (`Maj+E`) est une boîte comme les autres : titre,
  déplaçable, boutons en bas, à sa propre largeur (`Dialog::free_width`).
  Couleurs en **mélange additif** (retour du 18/10/2026) : rouge + vert = jaune, les trois
  = blanc, comme la lumière (`fill_strength`). Le **petit** histogramme (panneau) ne montre
  que la courbe ; la ligne d'indicateurs (source, marge ; saturés et bouchés sont dans
  le tableau, par canal, retour du 18/10/2026) et un **tableau de
  statistiques** par canal ne sont que dans le grand : médiane, moyenne, plage des ombres
  aux hautes lumières (centiles `stats_tail`, 1 % et 99 %), écart-type, saturés, bouchés,
  en IL sous la saturation (`Exposure::channel_stats`, calculé dans le moteur à partir
  de l'histogramme en IL déjà en cache), et une ligne **Luminance** quand elle est
  choisie, comme sa courbe (28/10/2026 ; sur un RAW, calculée par bloc de la mosaïque,
  c'est indiqué : voir `exposure.md`).
  **Outil d'analyse** (idée de l'utilisateur, 18/10/2026) : cinq pastilles en bas à
  droite du grand histogramme (rouge, vert, bleu, luminance — un disque à moitié clair,
  `l`, 28/10/2026, couleur `[gui.colors] hist_luminance` —, blanc = tous ; `Maj+C` les
  fait tourner et ouvre le grand histogramme) n'affichent qu'un canal, sa seule ligne de
  statistiques et ses zones (luminance : celles de tous les canaux, le masque étant par
  canal). À droite du tableau, une **petite image d'analyse** : la vignette en gris,
  zones saturées en jaune et bouchées en bleu (`analysis_over`, `analysis_under`), d'après
  le masque d'exposition du moteur (bits par canal, `tri::exposure::mask`) ; tous canaux :
  saturé dans un canal quelconque, bouché dans l'ensemble des canaux
  (`histogram::analysis_image`, testé). Mise en page : depuis le 19/10/2026, un carré à
  droite de l'histogramme, à sa hauteur, fond un peu plus clair que la boîte
  (`analysis_lighten`), image centrée, sans légende (voir plus bas). Le pointeur
  « saisir » de la boîte déplaçable ne remplace plus celui d'un élément (main sur les
  pastilles).
- **Actualiser** (panneau des dossiers) : icône de flèche circulaire, libellé, raccourci
  (F5) et explication au survol.
- **Boîtes** (notation au clic droit, éjection, déchargement, renommage, corbeille ;
  retour du 17/10/2026) : **déplaçables** en glissant leur **titre** (sur toute la
  largeur de la boîte ; d'abord aussi par leur fond, jusqu'au retour du 01/11/2026 :
  dans la fenêtre de réglages, glisser une pastille à côté déplaçait la fenêtre ; une
  boîte sans titre se saisit encore partout), plus
  grandes et aérées (`[gui.dialogs]` : marges, espacement, largeurs ; couleur du
  titre `[gui.colors] title`, souligné d'une ligne de séparation).
  La `Modal` d'egui ne se déplace pas (sa zone couvre aussi le fond grisé) : `Dialog`
  garde la position et la décale au glissement ; les textes n'y sont pas sélectionnables
  (sinon glisser le titre sélectionnait du texte). Boutons et champs restent prioritaires.
- **Barre de filtres compacte** (retour du 17/10/2026 : elle débordait sur un écran de
  portable) : icônes dessinées (étoiles ; drapeaux : coche verte = acceptées, croix grise
  = masquer les rejetées, croix rouge = rejetées seulement ; triangle (netteté, 21/10/2026 : la goutte barrée ne se comprenait pas) =
  masquer les floues, soleil = bien exposées (21/10/2026), tous deux à l'accent quand ils
  sont allumés ; couleurs), inverseur ◐ et entonnoir tout à droite,
  compteur « 26/26 » ; le libellé complet et le raccourci de chaque bouton au survol.
  Type de fichier (21/10/2026, retour d'un testeur : « Plates » n'était pas clair) : deux
  **interrupteurs**, des étiquettes RAW et JPG (JPEG, TIFF, PNG, HEIC…) à la taille des
  autres icônes (sans icône de page, retour du 21/10/2026), à la place de « Tout / RAW /
  Plates » ; allumé, le type est montré, l'un des deux reste allumé (`marks::file_type`). Curseur de sévérité du flou montré seulement avec un filtre sur
  la netteté, comme celui des piles avec les piles ; même largeur (90 points).
- **Comparaison côte à côte** (17/10/2026, `c`, `gui/src/compare.rs` pour la disposition ;
  bouton de la barre du bas depuis le 07/11/2026, allumé en comparaison où il la quitte,
  et le retour à la grille aussi en comparaison ; **ouverte du plein écran, elle y
  ramène** sur l'image active, bouton « Retour au plein écran » (#376) ; **sans sélection ni pile, toutes les
  images montrées**, au plus `[gui.compare] max` autour de l'image courante ; curseur de
  la grille masqué et rien de sélectionné : rien n'est en surbrillance, donc tout, et `=`
  agit du premier coup ; à la sortie, la grille revient à l'identique, curseur masqué
  sur l'image d'avant, `compare_from`) :
  les images sélectionnées, ou sans sélection celles de la pile courante (25/10/2026,
  issue n° 52 : `c` sur une pile repliée ; Échap revient sur sa couverture ; **31/10/2026 :
  la pile de rafale si elle est repliée, sinon la photo et ses développements** (JPEG
  boîtier, darktable, clones, copies RapidRAW ; `TriApp::compare_stack`), sinon la pile de
  rafale ; une rafale compare chaque photo par la couverture de sa pile de développements,
  jamais deux fois la même photo ; Échap sur un développement caché le montre à la place
  de sa couverture, comme `Maj+W` ; pour une
  pile plus grande que la limite, `f c` montre toute la pile, dépliée, dans la grille (une
  seule pile, sans regroupement à part : #163),
  `f c` encore ou « Effacer » rend tout, et une pile qui était repliée se replie ; un
  bouton pile dans la barre des filtres fait de même (une petite pile entre des coins de
  cadrage), allumé à l'accent quand on regarde une pile (06/11/2026), grisé hors d'une
  pile ou sans les piles ; piles actives, une photo seule est une pile d'une image et se compare
  aussi, 26/10/2026, #167) (au moins 2, au plus `[gui.compare] max`, 21 par défaut depuis le 06/11/2026 (6 avant) : chacune
  garde son aperçu et son 1:1 en mémoire graphique), disposées pour être vues le plus
  grand possible (nombre de colonnes choisi d'après les proportions des images et de la
  fenêtre, dernière ligne centrée). L'**image active** (cadre de la couleur de sélection)
  est l'image courante : panneau des métadonnées, histogramme et bandeau la suivent ;
  flèches / hjkl la changent (haut / bas d'une ligne à l'autre), clic aussi. Les notes
  vont à l'image active seule (avance automatique : vers l'image comparée suivante) ;
  `Espace` **l'élimine** (elle quitte la comparaison et la sélection : on garde la
  meilleure d'une rafale par élimination) ; `Entrée` ou double-clic l'ouvre en plein écran,
  et Échap de là revient à la comparaison (16/11/2026 : Échap ramène toujours d'où l'on
  vient) ; Échap ou `c` revient à la grille. `z` : **1:1 lié**, au même point relatif de chaque
  image, déplacé ensemble (glisser n'importe laquelle, Maj + flèches) ; `b` change la
  source de toutes ; `w` montre la photo d'analyse de chacune. Depuis le 10/12/2026
  (#132) : la **carte de netteté** (`p`, curseur de sévérité dans le bandeau) et les
  **couleurs sur l'image** (`<leader> c v`) sur chacune aussi, et leurs boutons (zones,
  netteté, collimateur, superposition, couleurs) dans le bandeau comme en plein écran. Le
  chargeur calcule une carte par image (`Loader::want_peaking` prend une liste ; les
  cartes voulues pendant une image sont envoyées une fois l'image dessinée,
  `TriApp::flush_peaking`, gardées jusqu'à `[gui.compare] max` + 3) ; les couleurs, une à
  la fois en fond, chacune gardée. **Loupe** (retour du 10/12/2026) : sur l'image sous la
  loupe, zones, couleurs et netteté vont dans la loupe seulement, comme en plein écran ;
  pointeur sur aucune image, la loupe au clavier va sur l'image active ; menée au clavier
  (ouverte ou déplacée par les touches), elle reste sur son image où que soit le pointeur,
  jusqu'à ce que la souris bouge. Le moteur sert toutes les images comparées
  (`Scheduler::set_shown`), pas seulement l'image courante et ses voisines.
- **« Comparaison limitée à N images »** (07/11/2026, idée de l'utilisateur) : au-delà de
  `[gui.compare] max`, une bulle le dit, réglable comme le repère de position
  (`limit_seconds`, `limit_place` ; `TriApp::compare_limit_mark`) ; durée 0 : la barre
  d'état le dit.
- **Sélection multiple** (17/10/2026, moteur : `tri::selection`, voir `selection.md`) :
  `Espace` marque, `v` mode visuel (plage qui suit le curseur, `v` valide, Échap annule),
  `Ctrl+A` / `Ctrl+Maj+A`, Maj+clic (plage), Cmd/Ctrl+clic (ajout / retrait) ; Échap
  désélectionne avant de quitter le plein écran. Notes, corbeille et éditeur s'appliquent
  aux images sélectionnées visibles. Cadre orange (`[gui.colors] marked`).
- **Calculer** (clic droit sur un dossier, #555, 21/11/2026, voir `compute.md`) : vignettes
  et aperçus boîtier, rendus RAW, histogrammes, netteté, empreintes des piles, palettes
  (JPEG boîtier, données brutes, rendus de chaque logiciel installé), « Tout calculer »,
  « Tout recalculer ». Chacun une action, une tâche en fond avec sa ligne et son bouton
  d'arrêt dans la barre d'état (`compute_tasks.rs`) ; le fond du dossier ouvert attend.
  Sur la sélection aussi : boîte du clic droit sur une image, où les actions de notes
  (sidecars, notes inscrites) et les calculs sont des listes de texte (« Notes »,
  « Calculer », « Développer avec »), plus lisibles que des icônes (21/11/2026).
- **Développé dans darktable** (19/10/2026, voir `develop.md` ; tout un dossier en fond :
  `Ctrl+Maj+B` ou le clic droit sur un dossier, 25/10/2026, issue n° 69 ; le dossier
  lui-même s'ouvre dans Darktable par le clic droit « Ouvrir dans Darktable » ou `d` dans
  le panneau des dossiers, 28/10/2026) : `Maj+B` ou le bouton
  diaphragme lance le rendu (quelques secondes, gardé en cache) ; ensuite seulement, `b`
  passe du rendu boîtier au rendu RAW puis au développé ; collimateur masqué sur le développé ; la photo d'analyse y est celle du rendu.
  **Résolution** dans la ligne d'information (21/10/2026, `TriApp::shown_resolution`) :
  celle de l'image à 100 % dans la source affichée (1:1 chargé, sinon dimensions des
  métadonnées ; rendu boîtier : `Metadata::embedded_size`, lue dans l'en-tête du JPEG
  embarqué) ; pour une version, son cadre, réduit au côté long de son préréglage
  d'export ; **pendant le recadrage**, le cadre en cours et le préréglage d'export de la
  barre (en direct). Développé (21/10/2026) : darktable rend à la
  taille de l'aperçu ; la vraie taille, l'image entière recadrée dans darktable, se lit
  dans le sidecar (`develop::developed_size`, relue quand il change) ; rien avec un
  redressement ou une perspective (taille inconnue plutôt que fausse).
  Le choix « développé » reste d'une image à l'autre, mais une image **sans
  développement** se montre dans la source d'avant (boîtier ou RAW), avec son 1:1 ;
  « pas encore développé (Maj+B) » le dit (`TriApp::source_for`, retour du 20/10/2026 :
  après un Maj+B, plus aucune autre image ne zoomait).
- **Exporter** (19/10/2026, voir `export.md`) : `Ctrl+E`, boîte (`gui/src/export.rs`) avec
  les préréglages d'export (flèches haut / bas sur la liste seulement, résumé de chacun ;
  Tab passe au dossier) et le dossier (complétion par Tab) ; export en fond, barre de progression et bouton × dans la barre d'état, bilan à
  la fin. Profil choisi retenu pendant la session. Image exportée : ce qu'on regarde
  (grille : le logiciel du rendu développé, sinon LibRaw ; plein écran : la source
  affichée ; un développement, toujours par son logiciel), modifiable dans la boîte
  (`export::Render`, `TriApp::export_engine`). Boîte épurée (retour du 19/10/2026) : profils, dossier et
  destination réelle seulement ; les explications (flèches, règle du dossier, rendu) sont
  dans la doc.
- **Rapport d'export** (20/10/2026, voir `export.md`) : `Ctrl+Maj+E` ou bouton
  « Rapport d'export » avant le bilan dans la barre d'état ; `export::report_dialog`,
  journal `TriApp::export_log` lu au lancement. Le clic du bouton qui l'ouvre tombe aussi
  sur le fond de la boîte dans la même image : ignoré (`export_report_since`).
- **Icône, barre du haut, mode concentration** (19/10/2026) : icône choisie parmi trois
  pistes (un « t » et l'étoile de la note, `scripts/make-icon.py`, images dans
  `gui/assets`) pour la fenêtre, le Dock et la barre des tâches ; **barre du haut** avec
  le **mot-symbole « t★ri »** à gauche, comme darktable (idée de l'utilisateur : plus net
  que l'icône suivie du nom ; lettres teintées de la couleur du texte du thème, étoile
  jaune, version au survol ; `[gui] title_bar`, `title_bar_size`). **Version et étiquette
  d'instance** (10/12/2026, pour distinguer deux `tri` ouverts sur la même machine) : à
  droite du logo, en petit, la version (`Build::short` : numéro d'une version publiée,
  date d'un build de nuit, branche et commit d'un build personnel, lus par `build.rs` ;
  date du commit au survol ; `[gui] title_version`) ; `tri-gui --label <texte>` ajoute
  le texte au titre de la fenêtre (« tri — texte », `window_title`) et dans une pastille
  dont la couleur est tirée du texte (`label_colour`, en espace gamma pour un texte blanc
  lisible). Données partagées avec un autre `tri` : dit dans la barre d'état, voir
  `instance.md`. **Mode concentration** (`F11`, `Ctrl+Maj+F` : sur macOS, F11 montre
  le bureau) : plein écran du système, toutes les barres et tous les panneaux masqués
  (pas fermés : ils reviennent tels quels), indication pour en sortir quelques secondes
  en haut (`focus_mode_hint_ms`). Échap n'en sort pas : il sert à revenir à la grille.
- **Plein écran, rien sur l'image** (22/10/2026) : numéro, source, taille et attentes
  (« rendu RAW en cours ») dans la barre d'état, après le nom ; notes dans le bandeau.
  En mode concentration, sans barres, ils sont dessinés sur l'image ; `Ctrl+I`
  (`core.view.image_info`, `[gui.view] image_info`) les masque ou les affiche, retenu ;
  aussi les notes et le repère de position posés sur l'image. Une icône « i » dans le bandeau
  du bas, à gauche du 1:1, montre cet état (à l'accent quand elles sont affichées) et le
  change à la souris (05/11/2026).
- **Couleur de fond** (`Ctrl+L`, `core.view.background`, 22/10/2026, comme les
  « lumières » de Lightroom) : grille et plein écran (comparaison et loupe comprises),
  tour à tour le fond du thème puis `[gui.colors] backgrounds` (gris foncé, noir, blanc),
  sans doublon (une couleur égale au fond du thème ou déjà vue est sautée :
  `next_background`) ; retenue d'une session à l'autre.
- **Thème gris neutre** (`[gui] theme = "neutral"`, 19/10/2026, façon Lightroom) :
  panneaux gris foncé, fond central gris neutre en grille comme en plein écran (un fond
  noir fait paraître les images plus claires et plus contrastées), cellules un peu plus
  claires, fonds des piles accordés, noms des images en sombre sur les cellules, champs
  de saisie à part ; tons relevés sur une capture de darktable (panneaux `#2a2a2a`, fond
  `#5e5e5e`, cellules `#767676`, champs `#3e3e3e`, sélection gris clair `#b3b3b3` et
  texte sombre, sauf `selection` donnée) ; couleurs `[gui.colors] neutral_*`. Retouche
  seulement les fonds du thème sombre d'egui (`Theme::apply`), remis d'origine en
  changeant de thème ; appliqué à chaud depuis les réglages.
- **Couleur d'accent** (demandée le 04/11/2026 : elle n'était pas réglable) :
  `[gui.colors] accent` (thèmes sombre et gris neutre) et `accent_light` (thème clair),
  par défaut celles d'egui. `Theme::apply` en fait la sélection d'egui
  (`visuals.selection`) ; tout ce qui « prend l'accent » la lit là (étoiles,
  `focus_line = "accent"`, boutons actifs). Le texte posé dessus est l'accent très
  éclairci (accent sombre) ou très assombri (accent clair) : lisible sur un jaune.
  Les couleurs qui peuvent suivre l'accent (`focus_line`, `stars` : `"accent"` ou
  `"#rrggbb"`) ont dans la fenêtre de réglages une case « Couleur d'accent » ; décochée,
  le sélecteur de couleur, parti de l'accent du moment (retour du 05/11/2026 : le mot
  « accent » à taper dans un champ).
- **Recherche** (19/10/2026) : `/` en grille et dans le panneau des dossiers (en plein
  écran, `/` reste « ajusté »), Ctrl+F partout. **Grille** : champ à droite de la barre des
  filtres, juste avant le compteur (#241, 31/10/2026 ; après les filtres avant ;
  `[gui.grid] search_width` ; fenêtre étroite, issue n° 71 : le
  tri, le rendu des vignettes et le nombre d'images passent dans un menu « … » juste
  avant l'inversion et l'effacement, toujours visibles, leurs listes en sous-menus
  (`bar_choice`, #181 : une liste déroulante ouverte depuis un menu se refermait avec lui), et le champ se rétrécit jusqu'à `search_min_width` ;
  les boutons de droite du bandeau de notation passent à la ligne, et y restent tant que
  la largeur ne change pas ; filtre sans résultat, le bandeau reste, ses boutons grisés
  (retour du 23/11/2026 : il disparaissait) ; largeurs mesurées à l'image précédente), filtre en direct par nom de fichier
  (`tri::fuzzy::NameFilter`, combiné aux autres filtres, « Effacer » le vide aussi) ; une **liste** (« 1234,2345 », séparateur `[gui.grid] search_separator`) garde les photos qui correspondent à l'un de ses éléments (les numéros choisis par un client, #739) ;
  Entrée garde le filtre et rend le clavier à la grille, Échap l'efface. **Dossiers** :
  champ sous le titre ; pendant la recherche, les résultats remplacent l'arborescence
  (voir `places.md` : `~/…`, `/…`, sinon depuis le dossier pointé) ; ↑ ↓ choisissent,
  Entrée ou un clic ouvre (et montre le dossier dans l'arborescence), Échap referme.
  egui retire le clavier au champ dès qu'Échap arrive : `search_focused` retient le champ
  actif de l'image précédente pour qu'Échap lui revienne.
- **Grand histogramme revu** (19/10/2026) : photo d'analyse dans un **carré à droite de
  l'histogramme, à sa hauteur**, sans légende (« les couleurs parlent d'elles-mêmes ») ;
  masquée par défaut (`[gui.histogram] analysis`), `p` ou l'icône de photo (à gauche de
  celle de l'échelle, en couleur d'accent quand elle est montrée) la basculent, et
  l'histogramme prend alors toute la largeur ; statistiques dessous. Les déplacements
  (flèches, hjkl, Début / Fin, pages) passent sous la boîte : on parcourt les images,
  l'histogramme suit. L'échelle se bascule par une **icône** à gauche des pastilles de canal
  (droite : linéaire, courbe logarithmique : IL ; elle montre l'échelle en cours), plus
  par un bouton texte à côté de « Fermer ».
- **Superpositions** (`o`, `Maj+O` orientation, comme Lightroom, 19/10/2026, voir
  `overlay.md` ; les zones saturées / bouchées passent de `o` à `w`) : grilles intégrées
  et superpositions de l'utilisateur (texte, logo, format 4:5…), en plein écran et en
  comparaison ; nom dans la barre d'état.
- **AirDrop** (19/10/2026, voir `send.md`) : action `plugin.airdrop.send`, bouton de
  partage dans la boîte du clic droit, sans touche par défaut ; macOS seulement (masquée
  ailleurs : `Action::available`). **Photos** (10/12/2026) : action
  `plugin.photos.send`, même principe, bouton à deux tirages empilés ; les boutons
  d'envoi de la boîte sont tirés de `tri::send::senders()`.
- **Au clavier dans l'aide et les réglages** (retours du 18/10/2026) : l'aide défile aux
  flèches haut / bas pendant une recherche (`[gui.dialogs] help_scroll_line` ; sans
  recherche, elles changent de thème, depuis le 15/11/2026), Page préc. / suiv. et Ctrl+U /
  Ctrl+D, la recherche gardant les lettres. Réglages : la liste des sections défile
  jusqu'à celle choisie aux flèches (et les réglages repartent du haut) ; depuis la
  recherche, → (recherche vide), Entrée ou Tab donnent le clavier au premier réglage
  montré, puis Tab / Maj+Tab passent de l'un à l'autre. Pendant une recherche (retour du
  21/11/2026), ↑ / ↓ parcourent les sections trouvées à gauche et Entrée ouvre celle
  pointée (`found_cursor`, `found_targets`). Un test parcourt toutes les
  sections : il a trouvé un « ← » des commentaires de l'exemple, absent de la police
  d'egui (remplacé par des mots).
- **Curseur masqué** (18/10/2026, pour voir les piles d'ensemble) : en grille, Échap
  quand il n'y a plus rien à fermer (sélection multiple déjà vidée), ou un clic dans le
  vide (qui vide aussi la sélection), masque l'image en surbrillance. Une action qui vise
  l'image courante (se déplacer, noter, supprimer, ouvrir, sélectionner…,
  `uses_cursor`) le fait seulement réapparaître, à sa place, sans agir sur une image
  qu'on ne voyait pas ; un clic sur une image aussi. Filtres, panneaux, bandeaux restent
  utilisables curseur masqué. Recliquer l'image ou Espace écartés : double-clic (ouvrir)
  et sélection multiple.
- **Raccourcis dans la fenêtre de réglages** (section « Raccourcis [keys] », 18/10/2026) :
  une ligne par action, par thème comme l'aide (la recherche trouve aussi les actions :
  libellé, identifiant, touches). Ses raccourcis en pastilles (ceux du profil, ou ceux de
  `[keys]` : libellé en gras), un clic retire ; « enregistrer… » prend les touches
  tapées ensuite (Échap compris, la fenêtre ne se ferme pas ; une séquence touche après
  touche, finie après le délai des séquences ; un caractère sans touche nommée, « ° »,
  pris comme caractère) ; le petit champ accepte un raccourci écrit (« g g ») ;
  « défaut » revient au profil. Les conflits s'affichent en tête et sous l'action.
  `Keymap::specs_for` / `keys_spec` écrivent les raccourcis comme `[keys]` les lit (un
  test vérifie l'aller-retour de tous les raccourcis des profils).
  En tête de la section, le **leader** (`[gui] leader`, déplacé d'Interface le 28/11/2026 :
  seul et vide, il semblait ne rien valoir ; une recherche le trouve aussi là-bas), vide
  par défaut, la valeur qu'il prend alors dite en gris (« Ctrl+b, par défaut »,
  `empty_hint`).
  **« Quelle action ? »** (idée de l'utilisateur, 28/11/2026 : savoir si un raccourci est
  pris sans passer la liste en revue ni ouvrir le fichier) : un bouton en tête de la
  section, ou `g k` depuis les images (`core.app.which_key`), se met à l'écoute ; la touche
  ou la séquence tapée ne déclenche rien, lue comme le clavier de l'application
  (`Keymap::chords_repeated`, une touche suivie de son caractère comptée une fois), et la
  liste ne montre plus que les actions qui l'utilisent ou commencent par elle (`c` :
  toutes les `c …`, tous panneaux confondus, `Keymap::actions_starting_with`) ; « libre »
  si aucune ; « Tout afficher » revient à la liste entière. En tête de la liste,
  **« Fenêtres et outils »** (retours du 28/11/2026 : « Grand histogramme : bleu seul »
  parmi l'affichage, les couleurs en grand mêlées au reste ; pour la découvrabilité) : un
  titre par fenêtre (couleurs en grand, grand histogramme, version, panneaux des dossiers
  et de droite, filtres, zoom, rendu affiché, réglages de visualisation, galerie du
  déchargement, pipette armée ; `KEY_FAMILIES`), avec sur sa ligne le raccourci qui l'ouvre,
  et ses raccourcis **dépliables** dessous, aux libellés sans le nom de la fenêtre (« Bleu
  seul » ; seul le préfixe le plus courant de la famille est retiré, `dominant_prefix`) ;
  une note pour celles dont les touches passent avant celles des images. Repliées par
  défaut, dépliées par une recherche ou « Quelle action ? » qui y trouve. Puis les autres
  raccourcis, par thème.
- **Réglages des logiciels de développement masqués sans eux** (04/11/2026 : la plupart
  des utilisateurs n'en ont aucun) : sans darktable, RapidRAW, RawTherapee ni ART, la
  fenêtre de réglages cache `[develop] default`, `[gui.grid] develop` et
  `develop_toast_ms`, `[gui.view] review_developments`, `[gui.colors] development_mark`,
  `[develop] high_quality`, `export_high_quality` et `darktable_resources` sans darktable, et chaque `[sidecars.<logiciel>]` sans son
  logiciel (`SettingsWindow::hidden`) ; les chemins des logiciels restent, pour en
  indiquer un installé ailleurs. La section « Vue » du panneau n'a alors pas de
  « Développements ».
- **Logiciels de développement dans les réglages** (04/11/2026, idée de l'utilisateur :
  des AppImage restées après une désinstallation gardaient les logiciels « installés »,
  sans moyen de le voir) : chaque logiciel de `[develop]` a une liste **Auto / Manuel /
  Désactivé** (`DeveloperMode`, valeur du fichier : `"auto"`, un chemin ou `"flatpak"`,
  `""`). Auto montre dessous où il a été trouvé (programme, AppImage ou commande
  Flatpak ; `Developers::found`) ou « Non trouvé » ; Manuel, un
  champ prérempli avec le chemin trouvé et « Parcourir… » (ouvert au dossier du logiciel
  trouvé, sinon à la racine), « Fichier introuvable » si le chemin est faux ; Désactivé,
  « darktable désactivé » (traité comme absent : ni rendus ni export, réglages et sidecars
  masqués). Aucun logiciel trouvé : un message en tête de section avec la liste de ceux pris
  en charge. Appliqué tout de suite (05/11/2026 ; jusque-là « au prochain lancement ») :
  un changement de `[develop]` relance la recherche (`TriApp::find_developers`), pour
  l'interface, le moteur et la fenêtre.
- **« Parcourir… »** (04/11/2026) : tout champ de chemin de dossier (`PathField` :
  copier / déplacer vers, export, déchargement, copie depuis un serveur, dossiers de la
  fenêtre de réglages, `folder` des préréglages d'export compris) a un bouton qui ouvre
  la fenêtre de choix de dossier du système (`rfd`), au chemin tapé ou à son plus proche
  parent existant, sinon au dossier personnel ; la complétion par Tab reste.
  **Sans figer l'interface** (14/12/2026, `gui/src/native_dialog.rs`, `Picker`) : sous
  Linux la fenêtre vient du portail XDG, un autre processus ; attendue sur le fil de
  l'interface, `tri` ne répondait plus au compositeur, qui proposait de le fermer
  (Hyprland). Elle est attendue sur un fil à part et le choix repris à une image suivante
  (`Picker::take`) ; un second clic pendant ce temps n'ouvre pas une seconde fenêtre. Sur
  macOS et Windows, la fenêtre modale du système reste sur le fil de l'interface. Les
  « Parcourir… » de la fenêtre de réglages (éditeur externe, logiciel de développement)
  passent par le même `Picker`.
  **Liste sous le champ** (12/12/2026, retour de l'utilisateur : un seul contrôle pour
  tous les champs de chemin) : tant que le champ a le clavier, les dossiers qui commencent
  comme le texte sont proposés pendant la frappe (le nom seul, le chemin au survol ; chaque
  dossier lu une fois, pas à chaque touche), ou les destinations récentes de « Copier /
  déplacer vers… » tant que rien n'est tapé. Flèches haut / bas : choisir une ligne, le
  texte la suit (au-dessus de la première, le texte d'avant revient) ; un clic aussi.
- **Place du cache et vidage** (10/11/2026, issue n° 128, `gui/src/cache_panel.rs`) : en
  tête de la section « Cache » de la fenêtre de réglages, la place de chaque famille de
  niveaux (vignettes, aperçus boîtier, aperçus RAW, 1:1, développés, analyses) et le
  total, mesurés en fond à l'ouverture ; « Vider » par ligne et « Tout vider », confirmés
  sur place (le bouton devient « Vider » / « Annuler »), en fond, l'espace libéré annoncé
  dessous. Le cache général seulement : celui gardé avec les photos (`.tri/cache`) suit
  son dossier. Rien n'est à relancer : ce qui manque se recalcule à la demande.
- **Fenêtre de réglages** (`Ctrl+,`, 18/10/2026 ; `gui/src/settings_window.rs`, moteur :
  `tri::config_edit`, voir `config_edit.md`) : sections à gauche (flèches haut / bas
  depuis la recherche), réglages et leurs commentaires à droite, recherche floue comme
  l'aide (nom, section, description). Champ selon le type : case à cocher, nombre à
  glisser ou taper, couleur (sélecteur), texte ou liste TOML (écrits à la validation).
  Clé présente dans le fichier en gras (dit dans la fenêtre et au survol, issue n° 6), bouton « défaut » pour la retirer. Chaque
  changement est validé (fichier entier relu) puis écrit (quand la souris est lâchée) ;
  une valeur refusée revient en arrière avec le message d'erreur. Appliqués tout de
  suite : interface (`[gui.*]`), raccourcis, langue, `[files]`, `[xmp]`, `[offload]` ;
  le moteur (`[preview]`, `[render]`, `[cache]`, `[scheduler]`, `[exposure]`,
  `[sharpness]`, `[places]`, `[data]`) et la taille de la fenêtre au prochain lancement,
  c'est indiqué. Fichier : celui lu au lancement, sinon `--config` ou l'emplacement par
  défaut. Sections nommées par un libellé traduit suivi du nom du fichier en gris
  (« Couleurs [gui.colors] », `settings-section-*` dans les catalogues ; un test vérifie
  qu'aucune section n'en manque). Les clés de dossier (`dir`, `*_dir`, `destination`) ont
  la complétion par Tab.
- **Zoom continu et loupe** (18/10/2026, `[gui.zoom]`) : l'échelle (1,0 = 100 %, un
  pixel de l'image par pixel de l'écran) va de l'ajusté à `max` (400 %). Clavier, par
  **paliers** comme Lightroom : `+` / `-` (rangée du haut ou pavé numérique : liés comme
  caractères, la touche dépendant de la disposition) palier supérieur / inférieur
  (`steps`), `*` 100 %, `/` ajusté (inversés le 18/10/2026, comme Lightroom), `z z` et le
  double-clic basculent ajusté / 100 % ; on peut **dézoomer sous l'ajusté** jusqu'à
  `min` (10 %), l'image plus petite que l'écran, centrée ; le bouton 1:1 n'est allumé
  qu'à 100 %. Dans la configuration, `steps`, `max`, `min` et `loupe_scale` s'écrivent
  en **pourcentages** (07/11/2026 : `max = 400`, plus lisible que `4.0`), triés à la
  lecture ; garde-fou : refusés hors de 1 à 999 %, `max` sous 100 % et `min` au-dessus
  (`ZOOM_PERCENT`, bornes de bon sens, pas des réglages ; 999 % : la saisie au clavier
  prend trois chiffres). Dans la fenêtre de réglages, l'erreur sous la valeur est le
  message seul (`tri::settings::parse_message`), sans la ligne du fichier. Un nombre tapé
  n'est vérifié qu'à Entrée ou en quittant le champ (`update_while_editing(false)`) :
  « 800 » passait par « 8 », refusé, et `max` ne se changeait pas au clavier.
- **Retour à la grille à la souris** (issue n° 193) : en plein écran, une icône de grille
  tout à droite de la barre du bas (comme Échap).
  Souris et pavé tactile, en **continu** : pincer, ou Ctrl / Cmd + molette, zoome autour
  du pointeur ; défiler déplace l'image zoomée. Au-delà de l'ajusté, c'est le 1:1 qui est
  affiché, réduit ou agrandi ; l'échelle s'affiche (« 200 % ») ; elle est gardée d'une
  image à l'autre, comme la position, et vaut aussi en comparaison. **Loupe** : en vue
  ajustée, tant que `loupe_key` est maintenue (`t` par défaut depuis le 19/10/2026 :
  avec Maj, chaque raccourci Maj+… la faisait apparaître ; une touche libre ou un
  modificateur, une touche déjà liée à une action est signalée ; `<` impossible, egui
  n'en reçoit que le caractère), après `loupe_delay_ms` (pas de clignotement sur une
  pression brève), un carré de `loupe_size` points sous le pointeur montre
  l'image à `loupe_scale` (100 %) ; son 1:1 est chargé pour l'occasion, l'aperçu agrandi
  en attendant (« 100 % en cours »). Depuis le 25/11/2026 (idée de l'utilisateur ;
  `m` passé aux pas de notation), la loupe s'**allume** par `z m` et reste jusqu'à `z m`
  ou Échap (`loupe_toggled`, `TriApp::loupe_wanted`), posée au centre de l'image
  sélectionnée (en grille, même si le pointeur est sur une autre vignette ; les touches de
  navigation la déplacent, la souris qui bouge la reprend) ; plus de touche tenue par défaut
  (`loupe = "none"` dans keys.toml, `loupe_key` reste possible). **Superpositions** en
  plein écran (retour du 08/12/2026) : loupe ouverte, la carte de netteté (`p`), la photo
  d'analyse (`w`) et les couleurs (`c v`) ne sont posées que dans la loupe, à son échelle,
  plus sur le reste de l'image ; la loupe fermée, elles y reviennent. Le **zoom** passe sur
  `z z` (aussi depuis la grille) ; zoomé, `z z` ou Échap ramènent d'où l'on venait : la
  grille si le zoom y a été lancé, sinon le plein écran ajusté (`zoom_from_grid`,
  `TriApp::unzoom`). En **comparaison** aussi depuis le 06/11/2026 :
  l'image sous le pointeur (`loupe_index`), dessinée par-dessus les autres.
- **Bouton « déplier »** à côté du curseur de similarité (`Maj+S`) ; son libellé dit le
  prochain pas (29/12/2026) : « Déplier les piles », « Déplier les développements »,
  « Tout replier ».
- **Piles de développements** (30/10/2026, `Stacks::with_developments`, moteur
  `tri::developments`, voir `developments.md`) : une photo et ses développements
  (darktable et ses clones, RapidRAW et ses copies virtuelles) forment une pile, **sous**
  les piles de rafales (une pile de rafale dépliée montre ses photos, chacune repliée ou
  non ; une pile de rafale repliée ne montre jamais un développement caché). Repliée par
  défaut : une vignette, la **couverture** (le développement qu'on a fait défiler sur
  place, sinon **selon le rendu des vignettes**, décidé le 31/10/2026 avec l'utilisateur :
  « JPEG boîtier » et « Rendu RAW (LibRaw) », la photo elle-même, la grille ne change plus
  après coup ; « Couverture », le développement préféré, sinon le plus récent ; un
  logiciel, son développement principal ; à défaut la photo), et la **bobine** des
  développements (l'icône du filtre « développées », dans la couleur du texte de la
  cellule, sans fond : retour du 31/10/2026, « N dév. » en pastille colorée accrochait
  l'œil ; le nombre est dans sa bulle) en haut à droite, sous la première pastille de
  couleur, centrée sur elle et de sa taille (`marks::development_mark_rect`, même
  géométrie que la pastille ; le nombre d'images d'une rafale est en haut à gauche ;
  masquée avec les infos des
  vignettes, Maj+T : #243) ; dépliée, chaque vignette dans un cadre fin de la
  même couleur. Le nom affiché est celui de la photo, la pastille à côté du format dit
  lequel : « DT », « DT · 1 », « RR · 2 » (le numéro seul, retour du 31/10/2026). `s` déplie / replie (comme une pile :
  harmonisation du 31/10/2026, voir plus bas), `Maj+W` / `Maj+Q` passent au développement suivant / précédent (en boucle ; une pile repliée le
  montre à la place de sa couverture, en grille comme en plein écran, boutons ‹‹ ›› du
  bandeau) ; `Maj+Entrée` sur un développement en fait le **préféré** (couverture ; sur la
  photo elle-même : plus de préféré ; `choices.json` des données du dossier), **sans
  bascule** (31/10/2026 : refaire ne retire rien). Dépliée, chaque vignette porte une
  icône « replier » (`marks::fold`, 31/10/2026, demande de l'utilisateur : rien ne
  repliait à la souris) : clic = replier, **Alt+clic** = replier en gardant ce
  développement en couverture ; `Maj+S` déplie toutes les piles **un niveau à la fois**, comme `((` sur une
  seule (29/12/2026, `TriApp::all_stacks_step` : tout dépliait d'un coup, une pile de 7
  photos développées montrait 14 vignettes) : les rafales, puis les développements, puis
  tout se replie ; quelques piles ouvertes à la main : tout se replie d'abord. **Mêmes touches pour les deux sortes de piles** (31/10/2026, demande de
  l'utilisateur : « les notions sont proches ») : `s`, `(` `)`, `Maj+S`, `d)` `y)` et le
  mode pile (`Ctrl+S`, ← →) visent la rafale si les piles sont actives et qu'elle compte
  plusieurs photos, sinon les développements de la photo (`TriApp::applicable_stack`,
  règle de `Maj+Entrée`). `((` ouvre le niveau suivant (la rafale repliée, sinon les
  développements) et `))` ferme le plus intérieur (idée de l'utilisateur : les
  parenthèses s'emboîtent comme les piles ; jamais `[` `]` ni `{` `}`, Alt+Maj sur
  macOS). `core.dev.toggle` et `core.dev.fold_all` restent sans touche par défaut.
  **Double suppression** (30/10/2026) : `x` / Suppr sur un développement ne retire que
  lui (clone, copie, principal RapidRAW : son fichier à la corbeille ; principal
  darktable : son XMP réécrit sans l'historique, notes gardées, voir `files.md`), la photo
  reste ; **Ctrl+Suppr** / `dd` (`core.file.delete_photo`) supprime la photo avec tous ses
  développements, même depuis un développement ; `Maj+Suppr` / `d)` toute la pile. Même
  boîte de confirmation ; plusieurs développements choisis : une case cochée par
  développement, à décocher pour en garder. Sans développement, Suppr et Ctrl+Suppr
  font la même chose. En plein
  écran, un développement montre **son rendu** (demandé de lui-même s'il manque, le JPEG
  boîtier en attendant, étiqueté « · clone 1 » et « avant (… en cours) ») ; `b` y bascule
  avant / après (le JPEG boîtier à sa place) sans toucher à la source des photos. Dans la
  grille, la vignette d'un développement est toujours son rendu, quel que soit le rendu
  choisi pour la grille, calculé en fond même avec `[gui.grid] develop = "manual"`
  (31/10/2026, `grid_render::to_render` : les développements toujours, chacun dans son
  logiciel ; les photos seulement en `"auto"`, dans le logiciel du rendu choisi). La
  barre d'état compte les photos et, à part, les développements (« 12 images (10 RAW,
  3 dév.) »).
- **Piles** (18/10/2026, `gui/src/stacks.rs`, moteur `tri::similarity`, voir
  `similarity.md`) : les images semblables voisines (rafales, séries) forment des piles,
  repliées par défaut : une vignette, la **couverture** (l'acceptée, sinon la mieux notée,
  sinon la plus nette, sinon la première), avec le nombre d'images dans une pastille
  d'accent (les vignettes qu'elle montrerait dépliée : une photo aux développements
  repliés compte pour une, `Stacks::collapsed_count`) et des feuilles derrière ; dépliée, un trait d'accent continu au-dessus de ses
  images. `s` déplie / replie la pile de l'image, `Maj+S` toutes. La grille n'est qu'une
  **vue** : la liste complète reste celle du moteur (calculs de chaque image, netteté) ;
  la navigation et l'avance automatique sautent les images cachées. **Fenêtre de
  regroupement** (`Ctrl+G`, comme Capture One) : regrouper ou non, curseur du seuil (la
  grille suit en direct), écart de temps maximal, nombre de piles ; le seuil est retenu
  pour le dossier à la fermeture (`group-thresholds.tsv` du dossier de données ; le
  défaut : `[similarity] threshold`). Depuis le 06/11/2026 (#306), aussi **« Progression
  du curseur »** (plus douce vers la gauche au-delà de 1 ; à fond à gauche, tout est
  regroupé) et **« Importance des
  pauses »** (à gauche le contenu seul, à droite les pauses coupent davantage), retenues
  par dossier, même fermée au clavier (voir `similarity.md`).
  Second retour du 18/10/2026 : **un seul interrupteur** (`Ctrl+S`, bouton pile de la
  barre des filtres et du bandeau, icône à l'accent quand actif, toujours visible ; clic
  droit : `Ctrl+G`) : piles actives, regroupement en grille **et** en plein écran ← / →
  dans la pile, ↑ / ↓ de pile en pile ; inactives, ← / → de photo en photo. Piles en
  **tons de gris**, plus de turquoise. Troisième retour : toutes piles dépliées, cadres
  et traits ne se lisaient plus (un trait sous chaque image) ; une pile dépliée a
  maintenant un **fond**, deux gris en alternance d'une pile à la suivante
  (`[gui.colors] stack_band`, `stack_band_alt`), comme pendant le réglage du curseur.
  Grille **non groupée au démarrage** (retour du 19/10/2026) : `[gui.grid] stacks`
  (faux par défaut) ; les empreintes se calculent en fond quand même
  (`[analysis] stacks`), `Ctrl+S` regroupe aussitôt.
  Quatrième retour : une photo isolée est un groupe d'une image, avec son fond aussi
  (deux photos isolées voisines ne se confondent plus) : piles actives, chaque groupe
  alterne, deux cas au lieu de trois.
  Retours du 18/10/2026 (remplacés depuis) : cadre autour de chaque image et trait en
  bas ; **curseur de similarité** dans la barre des filtres (icône de
  pile : `Ctrl+G`) : pendant le réglage, les piles restent repliées, on voit les piles
  obtenues (retour du 20/10/2026) ; **Maj** tenue pendant le réglage les déplie, une sur
  deux sur un fond plus clair (`stack_band`) ; seuil retenu pour le dossier au lâcher.
  Depuis le 21/10/2026, **curseur de sévérité** comme celui du flou : centre calculé
  d'après le dossier, à droite plus strict (petites piles), double-clic : retour au
  centre (voir `similarity.md`) ; de même dans la fenêtre `Ctrl+G`. **Mode pile** en
  plein écran (`Ctrl+S`, bouton du bandeau, inspiré du mode tri de Capture One) : ← / →
  parcourent la pile, images cachées comprises (au bout : arrêt, ou retour à l'autre bout
  avec `[gui.view] stack_wrap`), ↑ / ↓ passent à la couverture de la pile d'avant /
  d'après (boutons ↑ ↓ à côté de ‹ ›), « pile : 3 / 12 » dans la barre d'état. **La
  préférée** : Entrée en mode pile, ou `Maj+Entrée`, fait de l'image la couverture de sa
  pile, séparée des notes (une par pile, retenue : `choices.json` des données du dossier ;
  la rechoisir l'oublie). En plein écran, sur une **version** montrée, `Maj+Entrée` en
  fait la version par défaut de la photo (#647, voir `versions.md`).
- **Panneaux au clavier, façon tmux** (18/10/2026, `actions::Scope`) : le leader
  (`[gui] leader`, `Ctrl+B` par défaut) puis `h` / `l` (ou ← / →) donne le clavier au
  panneau de gauche / de droite, `o` au suivant (leader puis `b` : signaler un problème,
  22/10/2026 ; l'aide l'écrit `<leader> h`, #175, puisqu'il est réglable) (dossiers,
  images, métadonnées ; un
  panneau masqué s'affiche, les dossiers n'existent qu'en grille). Le panneau actif a un
  fond un peu plus clair (plus foncé en thème clair, `[gui.dialogs] focus_panel_tint` ;
  liseré d'accent jusqu'au 25/10/2026, issue n° 78 : avec le curseur, lui aussi en
  accent, le double cadre alourdissait ; le curseur des métadonnées n'encadre plus
  l'histogramme, issue n° 77) et un **trait en haut** (26/10/2026, #77 : le fond seul
  ne se voyait pas assez ; `focus_line` = `"accent"` ou `"#rrggbb"`, `focus_line_width`,
  0 pour aucun) ; depuis le 22/11/2026, un **court trait dans le coin en haut à gauche**
  (`focus_line_length`, 24 points ; 0 : toute la largeur), le même sur la **grille ou
  l'image** quand elles ont le clavier et qu'un panneau latéral est affiché (dans la
  marge du coin du panneau central : sur une vignette sélectionnée, de la couleur
  d'accent, il ne se voyait pas). **`<leader> s` / `g` / `t`** vont directement aux
  sources (dossiers), à la grille (ou à l'image) et aux outils (panneau de droite), un
  panneau masqué s'affichant (`TriApp::focus_on`) ; `h` / `l` / `o` restent. La barre
  d'état le dit ; la ligne pointée au clavier
  (dossiers, métadonnées, résultats de recherche) est une **bande grise discrète** sur
  toute la largeur (`[gui.dialogs] cursor_tint`, `cursor_row` ; cadre d'accent avant le
  25/10/2026, trop voyant et coupé à gauche quand le panneau défilait). **Le survol
  pointe** (09/11/2026, #383, #385) : la souris qui bouge sur une ligne des dossiers ou
  des EXIF y met la bande (une seule bande, le clavier repart de là) ; panneau sans le
  clavier, la bande suit la souris. Le dossier ouvert garde son fond d'accent, à part ;
  plus de fond ni de cadre d'egui autour du nom survolé. Partout, le survol d'un
  contrôle n'a plus de cadre blanc, seulement son fond gris clair, comme les icônes des
  barres (`Theme::apply`) ;
  un clic dans un panneau lui donne le clavier, un clic dans la zone des images le leur
  rend (`TriApp::click_focus`, 22/10/2026 ; les boîtes ouvertes par-dessus ne comptent
  pas). **Ses touches passent d'abord, les autres
  gardent leur effet** (choix de l'utilisateur : `3` note toujours l'image courante) ;
  Échap rend le clavier aux images. Dossiers : ↑ ↓ / `j` `k`, → / `l` déplie (déjà
  déplié : entre), ← / `h` replie (déjà replié : remonte), Début / `gg`, Fin / `G`,
  Entrée ouvre et rend le clavier aux images (curseur dans le moteur :
  `places::Tree::cursor`…) ; sur un support amovible, `o` le décharge et `e` l'éjecte
  (mêmes boîtes que les icônes ; `o` plutôt que `d`, qui masquerait le `dd` de vim) ; sur
  un dossier ordinaire, `o` **décharge ici** : boîte de déchargement avec ce dossier pour
  racine (pas retenue pour les suivants), et une liste pour choisir la carte s'il y en a
  plusieurs. Dossiers (idée du 18/10/2026, comme nvim-tree) : `a` crée un dossier dans le
  dossier pointé, `r` / F2 le renomme, `x` / Suppr le supprime (confirmé, avec ce qu'il
  contient ; corbeille selon `[files] trash`) ; les emplacements ne se renomment ni ne se
  suppriment ; tout s'annule (`u`), le dossier ouvert suit son renommage. **Favoris**
  (18/10/2026) : `m` (« mark », comme les marque-pages de nvim-tree) ajoute le dossier
  pointé aux favoris ou l'en retire ; ils sont en tête du panneau, avant les volumes,
  marqués d'une étoile (le dossier aussi, là où il paraît dans l'arborescence), et
  suivent un renommage fait dans `tri`. `n` (ou le clic droit) **nomme** le favori pointé
  (22/10/2026) : ce nom dans la section des favoris, le chemin au survol ; un favori se
  déplie sans toucher au même dossier dans l'arborescence. À la souris :
  **clic droit** sur un dossier, menu des mêmes actions (nouveau dossier, renommer,
  supprimer, favori ; décharger une carte ici, ou sur un support amovible : décharger,
  éjecter ; afficher dans le Finder / l'Explorateur, 08/11/2026), raccourci au survol.
  Rangé en groupes (10/11/2026, issue n° 406, `gui/src/menu_groups.rs`) : **Accès**
  (afficher dans le Finder, ouvrir dans darktable, favori), **Dossier** (nouveau, renommer, déplacer, copier, supprimer), **Notes** (sidecars,
  notes dans les images), **Développement** (développer tout le dossier, réglages auto)
  et **Préférences** (cache). Un groupe est un sous-menu, son titre en tête (petites
  capitales grises) ; le petit bouton à sa droite l'installe **au premier niveau**, entre deux traits, son titre en
  petites capitales sur le trait du haut, avec l'icône qui le replie. Choix retenu pour
  tous les dossiers (`[gui.folders] menu_inline`, « Accès » et « Dossier » dépliés par
  défaut ; décharger reste en bas) ; le
  menu reste ouvert pendant qu'on le compose (chaque entrée le ferme elle-même).
  **Panneau de droite** (27/10/2026, `TriApp::side_begin` / `side_end`) : ↑ ↓ / `j` `k`
  parcourent aussi les **réglages** au-dessus des EXIF (titres de section compris), un à
  la fois ; **Espace** / Entrée actionnent le réglage pointé (cocher, choisir, replier
  une section, curseur au centre, bouton) ; ← → / `h` `l` le font varier (curseur d'un
  pas, `[gui.metadata] slider_step` ; liste et boutons
  radio au choix voisin ; titre : replier / déplier) ; **Tab** / Maj+Tab (`)` / `(` en
  vim) passent d'un titre de section à l'autre, en boucle. Les mêmes touches passent
  d'une section à l'autre dans le **panneau des dossiers** (première ligne de la
  section ; au milieu d'une section, Maj+Tab revient à son début). Tab ne déplace plus
  le focus d'egui dans un panneau qui a le clavier (comme dans le recadrage).
  Lignes des EXIF : chaque ligne (netteté comprise) se pointe, Entrée ouvre
  l'histogramme en grand ; Maj + ↑ ↓ / Maj + `j` `k`
  (ou Maj+clic) étendent la sélection, `y` la copie (une ligne : la valeur ; plusieurs :
  « libellé : valeur » par ligne ; `Ctrl+C` / `Cmd+C` aussi), Maj+`y` copie tout le
  panneau ; un clic sur une ligne la pointe et donne le clavier au panneau.
  **Plusieurs lignes** (09/11/2026, #384) : Maj+clic étend depuis la dernière ligne
  cliquée, Ctrl+clic ou Cmd+clic ajoute ou retire une ligne (la première
  aussi, seule), **Ctrl+Maj+clic** (Cmd+Maj+clic ; #390) ajoute la plage depuis la
  dernière ligne cliquée en gardant le reste, comme le Finder et l'Explorateur (un
  Ctrl+clic compte aussi comme dernière ligne cliquée, pour Maj+clic aussi), Ctrl+A et l'icône
  au bout du titre « EXIF » sélectionnent tout ; la sélection est la bande grise sur
  toute la largeur (plus de fond bleu par ligne), un peu plus marquée que la ligne
  pointée ; après un Ctrl+clic, la ligne pointée n'est plus marquée (la ligne retirée
  semblait sinon toujours sélectionnée), de nouveau au clavier ou au clic simple.
  La ligne cliquée garde une bande intermédiaire (plus marquée que le survol, moins que
  la sélection) : le départ du Maj+clic ou du Ctrl+clic suivant ; les bandes sont
  calculées après la grille, coupées au milieu de l'interligne et arrondies au pixel
  de l'écran, pas au point d'egui (toujours le même écart entre deux bandes, écran mis à
  l'échelle compris). **Clic droit** sur une ligne : copier
  la valeur, la sélection (si la ligne en fait partie), tout. **Sans
  clic** (#383) : le raccourci de copie du panneau (`y`, `Ctrl+C` / `Cmd+C`, Maj+`y`)
  copie la ligne sous la souris même quand le panneau n'a pas le clavier
  (`Keymap::panel_action`) ; ailleurs, la touche garde son effet (`Ctrl+C` : copier
  l'image vers…). Textes des deux panneaux latéraux et des barres non sélectionnables :
  plus de curseur de texte au survol (`bar_texts`). Grand
  histogramme ouvert : `r`, `g`, `b` un canal, `a` tous (il prend les touches le temps
  d'être ouvert : `b` n'y change pas la source). Un seul keymap : chaque action dit son panneau (`Action::scope`) ; à la
  recherche d'une touche, celle du panneau actif l'emporte sur l'action générale, et les
  conflits ne sont signalés qu'entre actions d'un même panneau. Pas de `z` (agrandir le
  panneau, comme tmux) pour l'instant : `Maj+D` / `Maj+M` masquent déjà les panneaux.
- **Annuler / rétablir** (18/10/2026, moteur `tri::history`, voir `history.md`) : `u` ou
  `Ctrl+Z` (`Cmd+Z` sur macOS), `Ctrl+R` ou `Ctrl+Maj+Z` ; `Ctrl+H` : liste de
  l'historique de la session, cliquer un pas y revient. Notes, renommage, copie /
  déplacement, corbeille ; refus expliqué si un fichier a changé ailleurs.
- **Champs de chemin** (18/10/2026, `gui/src/path_field.rs`) : partout où l'on tape un
  dossier existant (copier / déplacer, racine du déchargement, réglages), Tab complète
  comme un terminal : un seul dossier possible, il est pris ; sinon le début commun, et
  la liste des dossiers sous le champ.
- **Jamais plus large que la fenêtre** (12/12/2026, fenêtres en tuiles sous Omarchy) :
  toute boîte (cadre commun `Dialog`, et l'aide) garde la même marge de chaque côté,
  `DIALOG_AIR` (16 points) ; une boîte à largeur libre plus large que la fenêtre y est
  ramenée (`fit_width`). La palette coupe les titres trop longs (en entier au survol), les
  réglages resserrent la liste des sections et la colonne des noms, la vue des couleurs
  réduit l'image ; palette, réglages et grandes vues sont centrés exactement. Les
  **grandes boîtes** (aide, réglages, grand histogramme, couleurs) ont une largeur commune,
  `[gui.dialogs] large_width` (1200 points, `help_width` avant) : dans une fenêtre plus
  étroite, toutes la même marge. La boîte est tenue à distance des bords d'après sa
  largeur mesurée, pas par sa zone (qui porte aussi le fond grisé : borné avec elle, il
  laissait une bande claire autour, retour du 12/12/2026). Grand histogramme avec sa
  photo : la photo prend au plus un tiers de la largeur.
- **Croix de fermeture** (24/10/2026, issue n° 39) : toutes les boîtes (cadre commun
  `Dialog`) ont la même croix en haut à droite, à la hauteur du titre, libellée
  « Fermer » ; plus de bouton « Fermer » en bas (Annuler reste dans les boîtes à
  confirmer). Sans croix (`Dialog::busy`) : copie et suppression en cours, qu'on ne peut
  pas interrompre. L'aide, fenêtre d'egui, avait déjà la sienne.
- **Données de tri gardées avec les photos** (24/10/2026, issue n° 55 ; cache et données
  ensemble depuis le 11/11/2026, issue n° 378, [store.md](store.md)) : clic droit sur un
  dossier du panneau, Préférences, « Données de tri dans ce dossier » (sur un disque
  amovible : « sur ce disque »), cochée quand c'est le cas ; la décocher les rend au cache
  central : un seul interrupteur pour le cache et les données des dossiers
  (filtres et tri, curseurs, couvertures de piles, mémoire des notes) ; pas proposé là où
  `[cache] location` les met déjà. Boîte de déchargement : « Garder les données de tri
  sur ce disque » (cochée d'office quand la destination est sur un disque amovible) ou
  « …dans le dossier de la séance » (non cochée), absente là où elles sont déjà gardées. À l'ouverture d'un dossier, `location` (`disk`, `folder`) s'applique s'il
  est encore chez l'utilisateur. Déplacement d'un dossier : case « Emporter le cache »
  (cochée), avec en dessous où il ira (19/11/2026) : dans le cache de cet ordinateur
  (que les autres ne voient pas), dans celui gardé avec les photos de la destination, ou,
  s'il était gardé avec les photos et que la destination ne garde pas le sien (clé vers
  iCloud), gardé avec le dossier déplacé (« Données de tri dans ce dossier »
  cochée, `Cache::use_disk`), pour qu'il le suive sur les autres ordinateurs ; renommage :
  le cache suit toujours. Le travail se fait en fond
  (`TriApp::cache_job`), message dans la barre d'état. Là où il est gardé, « Vider le
  cache de ce dossier… » (« de ce disque » ; groupe Préférences, 10/11/2026), une action
  (`core.folders.cache_clear`, sans raccourci par défaut, sur le dossier pointé au
  clavier) : depuis le 11/11/2026 (#411), elle ouvre la boîte « Réinitialiser », le cache
  seul coché ; le cache reste gardé là. Sur tout dossier, « Réinitialiser ce dossier… »
  (« ce disque… », `core.folders.reset`) : cache, données de tri, notes (remises à zéro
  dans les sidecars, seulement avec « Actions sur les fichiers ») et versions, au choix
  ([reset.md](reset.md)). Le cache général se vide depuis la fenêtre de
  réglages (section Cache).
- **Pointeur dans les boîtes** : la main sur tout ce qui se clique (`interact_cursor` dans
  le cadre commun `Dialog`) ; « saisir » ailleurs, pour déplacer la boîte. **Dans les
  barres et les panneaux aussi** (09/11/2026, #386 : la main sur les icônes des barres,
  la flèche sur les cases des panneaux, pas cohérent) : la main sur tout ce qui se clique
  (boutons, cases et leur libellé, listes, curseurs, lignes des dossiers ;
  `hand_over_clickable`, et `interact_cursor` pour les boutons d'egui partout, menus
  compris) ; pas sur les images (grille, plein écran), ni sur les lignes des EXIF (un
  clic n'y fait que pointer la ligne ; la main le jour où il fera quelque chose).
- **Actions sur les fichiers** (17/10/2026, moteur : `tri::files`, voir `files.md`) :
  renommer (`F2`), mettre à la corbeille (`Suppr`, `Backspace` — la touche « effacer »
  des Mac — ou `x`, comme dans vim ; `dd` retiré le 18/10/2026), afficher dans le Finder / le gestionnaire de
  fichiers (`Maj+R`), ouvrir dans l'éditeur externe (`e`, `[files] editor`), copier
  (`y`) ou déplacer (`Ctrl+X`, couper) vers un dossier, **toute la pile** de l'image :
  `d)` (corbeille) / `y)` (copier) : la pile est une phrase, comme dans vim (25/10/2026,
  issue n° 62, choix de l'utilisateur ; `dw` / `yw` avant, une pile comme un mot, idée
  du 18/10/2026 : une ligne de la grille, `dd`, n'avait pas de sens ; piles actives
  requises), et `(` / `)` vont à son début et à sa fin (Maj+Début / Maj+Fin en
  classique ; `[` / `]` écartés : Alt+Maj en AZERTY sur macOS). Lus comme des
  caractères : directs en AZERTY ; en QWERTY, Maj+9 / Maj+0 les donnent (et ne notent
  donc plus dans le profil vim : 9 et 0 seuls restent). `y` étant aussi le début de
  `y)`, il attend la suite un court instant
  (`[gui] key_ambiguous_timeout_ms`, 300 ms) : une touche qui est un raccourci et le
  début d'un autre n'est plus signalée comme masquée, le séquenceur
  (`Sequencer::expire`, `deadline`) la fait au bout du délai, ou avant la touche
  suivante qui ne continue pas. Copier / déplacer (18/10/2026, voir `files.md` : champ avec
  complétion par Tab, destinations récentes aux flèches, progression). Aussi par des
  boutons à icône dans la boîte du clic droit (crayon, deux feuilles, flèche dans un
  dossier, poubelle, dossier, flèche sortante, et depuis le 31/10/2026 une feuille de
  sidecar à point : générer les sidecars de notes, `sidecars.md` ; libellé et raccourci au
  survol ; `[gui.dialogs] icon_size`). Renommer : le nom (sans extension) est
  sélectionné, on tape le nouveau ; la boîte montre ce que deviennent l'image, sa paire et
  ses sidecars, ou pourquoi c'est impossible (nom pris) ; Entrée confirme, Échap annule.
  Corbeille : la liste des fichiers (paire et sidecars compris) avant confirmation
  (Entrée). Ensuite le dossier est relu, la vue (grille ou plein écran) gardée : l'image
  renommée reste sélectionnée, après une suppression la suivante prend sa place. Erreurs
  dans la barre d'état. Code : `gui/src/files.rs` (boîtes), `TriApp::file_action`,
  `reload_folder`.
- **Repartir du début après un filtre** (`[gui] filter_restart`, désactivé par défaut ;
  16/11/2026, retour de l'utilisateur : après avoir posé N étoiles puis `f N`, toujours
  `g g` pour revenir au début) : allumé, tout changement de filtre (étoiles, couleurs,
  drapeau, type, « nettes »…, pas l'ordre) ramène à la première image, en grille comme
  en plein écran (`TriApp::perform` enchaîne `core.nav.first` après une action
  `Action::changes_filter`). `f g` (`core.filter.restart`) ou le bouton de la barre du
  bas (entonnoir et « |‹ », à côté de l'entrée dans les piles) l'allume ou l'éteint,
  retenu d'un lancement à l'autre ; un message dit lequel est actif.
- **Verrouiller les filtres** (`[gui] filter_lock`, activé par défaut ; retour du
  13/12/2026) : concerne les filtres **dynamiques**, les mieux notées et la meilleure
  couleur. Verrouillés, une note changée les recalcule : ils suivent la nouvelle
  meilleure note ou couleur. Déverrouillés, une note qui les touche (étoiles pour l'un,
  couleurs pour l'autre) les fait **sauter** : seul l'interrupteur, la valeur qu'ils
  avaient posée reste en filtre fixe (aux 2 étoiles, une passe à 3 : le filtre reste à
  « au moins 2 »), la barre d'état le dit, et `f *` vise ensuite la nouvelle meilleure
  (`TriApp::drop_touched_filters`, d'après les notes avant / après du pas d'historique).
  Les filtres **fixes** (étoiles, couleurs, drapeau, « en conflit ») ne sautent jamais :
  la grille suit toujours. `f v` (`core.filter.lock`) ou le cadenas de la barre des
  filtres, retenu d'un lancement à l'autre. Dans la barre, les deux filtres dynamiques
  et le cadenas sont groupés après les couleurs : ⤒ et une petite étoile (les mieux
  notées), ⤒ et une petite pastille (la meilleure couleur), puis le cadenas
  (`marks::top_of`).
- **Les filtres en cours, en grand** (`f k`, « kount », `core.filter.count`, idée de
  l'utilisateur, 18/11/2026) : un encadré au milieu de la zone des images, les filtres un
  par ligne (« Aucun filtre » sinon), puis le nombre de photos qui restent, en grand
  (`[gui.grid] filter_count_size`), et « sur N » (le dossier). Il reste ouvert pendant
  qu'on change les filtres (le nombre suit ; la bulle du nombre ne s'affiche pas en
  plus) ; Échap ou `f k` le ferment, un clic dessus aussi, toute autre action le ferme
  et se fait (`TriApp::filter_count_box`).
- **La roulette en plein écran** (`[gui.view] wheel_step`, 16/11/2026, pour ceux qui
  trient à la souris) : image ajustée, un cran vers le bas passe à l'image suivante, vers
  le haut à la précédente (`wheel_step` points de défilement par image au pavé tactile ;
  0 : rien) ; zoomée, la roulette déplace l'image, comme avant
  (`TriApp::view_wheel_input`).
- **Avance automatique après une note** (`[gui] auto_advance`, désactivée par défaut ;
  `Maj+A` ou le bouton « avance auto » du bandeau) : après une note au clavier ou au
  bandeau, l'image suivante est sélectionnée (pas depuis la boîte du clic droit, qui note
  l'image cliquée). Deux règles (`TriApp::rate_selected`) :
  - **sous un filtre, ne jamais sauter d'image** : si la note fait sortir l'image du
    filtre (rejet sous « sans les rejetées », 2 → 1 étoile sous « 2 étoiles et plus »),
    elle disparaît et la suivante prend déjà sa place sous la sélection ; avancer en plus
    en sauterait une (bug connu de Capture One à une époque). On n'avance donc que si
    l'image notée est toujours dans la liste ;
  - **l'autre image d'une paire RAW+JPEG**, notée en même temps, est sautée.
  En plein écran en mode pile, on avance dans la pile comme avec → (arrêt en fin de
  pile, ou boucle selon `[gui.view] stack_wrap`), pas à la pile suivante (24/10/2026,
  issue n° 60). En option, `[gui.view] stack_advance_next` (désactivé par
  défaut) passe au bout de la pile à la première photo de la pile suivante (25/10/2026).
  De pile en pile (↑ / ↓), comme en entrant dans une pile repliée depuis la grille
  (Entrée, double-clic ; 26/10/2026), on arrive sur sa couverture ou, avec `[gui.view] stack_enter =
  "first"`, sur sa première photo : bouton « |‹ » du bandeau du plein écran, près de
  l'interrupteur des piles (toujours là depuis le 25/10/2026, en grille comme en plein
  écran : parti de la barre des filtres avec sa réorganisation du 27/10/2026, revenu
  dans le bandeau le 31/10/2026 ; « |‹ » en grille aussi, pour en voir l'état, depuis
  le 26/10/2026 ; grisé sans les piles), ou Ctrl+Maj+S, retenu
  d'un lancement à l'autre (issue n° 62) ; un message dit lequel est actif (rien ne
  bouge à l'écran).
  Échec d'écriture du sidecar : on reste sur l'image (l'erreur est dans la barre d'état).
- **Notation à la souris** (17/10/2026, demande de l'utilisateur : tout le monde ne veut
  pas tout faire au clavier) :
  - **bandeau de notation** en bas (au-dessus de la barre d'état), dans la grille et en
    plein écran : drapeaux, étoiles et couleurs de l'image sélectionnée, cliquables,
    estompés quand ils ne sont pas posés, leurs raccourcis dans la bulle (22/10/2026) ; `Maj+N` l'affiche ou le masque
    (`[gui] rating_bar`) ; à droite, le bouton « avance auto » (voir ci-dessous). Ses
    boutons, comme ceux de la barre des filtres, n'apparaissent ni ne disparaissent selon
    l'état (piles actives ou non, photo avec ou sans développements) : celui qui ne sert
    pas reste à sa place, grisé plus sombre, sans effet ; rien ne bouge sous le pointeur
    (18/11/2026). En
    plein écran, les notes sont aussi posées sur l'image, quelques secondes
    (`[gui.notes]`, voir plus haut ; issue n° 8 : elles y restaient en permanence en
    double). En plein écran aussi,
    après les notes : les badges de la grille, brûlée / bouchée (clic : grand
    histogramme) et floue (clic : carte de netteté ; issue n° 9) ;
  - **clic sur une marque de la vignette** (#257, 31/10/2026) : les étoiles (en bas à
    gauche, les cinq emplacements même vides), le drapeau (en bas à droite, cercle du
    neutre compris : dessiné comme la pastille de couleur vide au-dessus, même cercle et
    même trait, #394) ou les couleurs (en haut à droite) ouvrent un **petit sélecteur** du
    groupe concerné, à cet endroit (`mark_picker`, `marks::thumbnail_mark_zones`,
    contrôles du bandeau scindés en `flag_controls` / `star_controls` / `color_controls`) ;
    une étoile ou un drapeau posé le ferme, les couleurs restent ouvertes (plusieurs à
    cocher), Échap ferme ; main au survol des marques ;
  - **clic droit** sur une vignette ou en plein écran : **boîte modale** avec les mêmes
    contrôles, pour l'image cliquée (sélectionnée). Un simple menu ne suffisait pas
    (retour du 17/10/2026) : la souris qui sortait du menu sélectionnait d'autres
    vignettes, alors que la note allait à l'image cliquée. Derrière la boîte, rien ne
    bouge : ni survol, ni navigation ; seules les touches de notation (pour cette image)
    et Échap agissent. Elle reste ouverte pour poser plusieurs notes, et se ferme par
    Échap, « Fermer » ou un clic à côté. Ouverte d'abord au point du clic (17/10/2026),
    elle s'ouvre **au centre** depuis le 10/11/2026, comme toutes les boîtes : `modal_at`
    avec `CENTRED`, placée d'après sa taille réelle, mesurée pendant ses premières images
    (`[gui.dialogs] centring_frames`, 3), puis immobile : un contenu arrivé ensuite ne la
    fait pas glisser sous le pointeur ;
  - **réaction au survol** (même retour) : sur les étoiles, pastilles et drapeaux
    cliquables (bandeau, boîte, barre de filtres), pointeur en main et fond surligné
    (`marks::clickable`) ;
  - chaque clic déclenche la même action que le clavier. **Drapeau** : le recliquer ne
    l'efface pas (retour du 17/10/2026 : un vrai danger en tri rapide), un cercle vide
    à part (« Ni acceptée ni rejetée », comme Maj+U). **Étoiles** : depuis le 21/10/2026,
    **recliquer l'étoile posée remet à zéro**, comme le filtre des étoiles (à la souris,
    pas de double clic involontaire à craindre) ; le contrôle « ⊘ » (retirer les
    étoiles) est retiré. Au clavier, seule la touche 0 remet à zéro (`1` deux fois reste
    à 1). Les couleurs s'ajoutent ou se retirent au clic, comme au clavier ;
  - contrôles nommés pour l'accessibilité (`WidgetInfo`), ce qui permet aussi aux tests
    d'interface de cliquer « 3 étoiles ».
- **Déchargement d'une carte** (17/10/2026) : icône « décharger » sur chaque volume non
  fixé du panneau des dossiers ; boîte au centre : inventaire en fond, racine et
  dossier de la séance (proposé `AAAA-MM-JJ_` ; racine mémorisée), cases à cocher (RAW seulement,
  ouvrir le dossier, éjecter la carte, supprimer de la carte les fichiers copiés et
  vérifiés), copie vérifiée en fond avec progression et « Interrompre », puis suites
  cochées enchaînées (suppression, ouverture, éjection) et bilan. **En arrière-plan**
  (« Continuer en arrière-plan », Échap) : la copie continue, progression cliquable dans
  la barre d'état ; à la fin, la séance est proposée (« Ouvrir la séance ») plutôt
  qu'ouverte d'office. Voir [offload.md](offload.md). Le travail est dans
  le moteur ([offload.md](offload.md)), la boîte (`offload.rs`) ne fait qu'afficher.
- **Panneau de droite en sections** (réorganisation du 27/10/2026, idée de
  l'utilisateur ; `TriApp::side_panel`) : la barre des filtres ne garde que ce qui se
  règle d'un clic (étoiles, drapeaux, couleurs, puis les interrupteurs des filtres
  calculés : nettes / bien exposées / développées, couleur cherchée, palettes proches,
  semblables, dans l'ordre du panneau ; retour du 23/11/2026 : les notes d'abord) et la recherche par nom, avec le nombre d'images (« affichées / du dossier » ; le total
  sans les développements des logiciels absents ou désactivés, masqués de la grille,
  `TriApp::folder_total`, 09/11/2026), l'inversion
  et l'effacement ; les **réglages** passent dans le panneau de droite, en sections
  titrées comme celles du panneau des dossiers (`section_title` : majuscules, gras, à
  l'accent, `[gui.folders] section_scale`, écart `section_gap` au-dessus), repliables
  d'un clic sur le titre, dans l'ordre habituel des autres logiciels (Lightroom) :
  **Histogramme** en haut, **Filtres** et **Grille** (en grille seulement), **EXIF** en
  bas. Les sections du **panneau des dossiers** se replient de même (retour du
  27/10/2026, `Tree::set_folded` : une section repliée garde son titre, ses lignes
  quittent `Tree::rows`, donc aussi le curseur clavier). Sections repliées des deux
  panneaux retenues d'une session à l'autre (`gui-state.toml`, `panel_folded` :
  `grid`, `exif`, `folders-personal`…). Depuis le 11/11/2026 (retour : le panneau est
  long, il fallait replier des sections pour garder l'histogramme sous les yeux),
  l'**histogramme est fixé** en haut du panneau de droite, au-dessus de la zone qui
  défile, et ne se replie plus (`TriApp::side_panel_pinned`, `section_heading` : un titre
  sans triangle, aligné sur les autres). `[gui] one_section_open = true` (désactivé par
  défaut) : déplier une section replie les autres du même panneau
  (`unfold_side_section`, `fold_folder_section`) ; dès que l'option s'allume (fenêtre de
  réglages, configuration), chaque panneau ne garde qu'une section dépliée, la dernière
  dépliée si elle l'est encore, sinon la plus haute (`apply_one_section_open`).
  - *Filtres* : d'abord les fichiers montrés, RAW et JPEG (deux cases sans titre, l'une
    reste cochée ; dans la barre des filtres jusqu'au 27/10/2026, puis une journée dans
    la section Grille ; retour du 28/10/2026), puis chaque filtre réglable avec une case (comme son icône de la barre), ses
    réglages seulement quand il est allumé : sévérité du flou ; **deux curseurs** pour
    l'exposition (brûlé et bouché, à la place d'un curseur et d'un interrupteur) ;
    logiciels de développement en **cases à plat**. Sous chaque curseur, « plus souple »
    à gauche, « plus strict » à droite. La bulle des icônes de la barre dit où sont les
    réglages.
  - *Grille* : tri (liste et sens ; en tête de la section, retour du 27/10/2026 ; titre
    « Ordre » jusqu'au 28/10/2026), rendu des vignettes en liste déroulante (#246, 31/10/2026 ;
    boutons radio avant, à la place de la liste cachée dans le menu « … » des fenêtres
    étroites, qui disparaît), piles (case,
    similarité, tout déplier / replier, réglages fins). Restent dans la barre du bas
    (choix de l'utilisateur, 27/10/2026, pas de doublon) : taille et infos des
    vignettes, entrée dans une pile par la couverture ou la première photo.
  - *Vue* (plein écran seulement, à la place de *Grille* : #239, 31/10/2026) : la
    **source affichée** en liste déroulante (rendu boîtier, rendu RAW, chaque
    développement déjà rendu ; sur un développement, une case « avant » : `b`),
    l'interrupteur des piles (comme dans *Grille* ; retour du 31/10/2026) et
    l'interrupteur des actions sur les fichiers. Les boutons de développement de la barre
    du bas (‹‹ ›› : développement précédent / suivant de la photo) sont symétriques
    (#240).
  - Libellés **« NOTE »** (barre du bas), **« FILTRE »** (barre du haut) et **« DOSSIERS
    »** (panneau de gauche), « FILTRE » au singulier comme le titre « FILTRE » du panneau
    : majuscules un peu plus petites que le texte, à l'accent (`bar_label`, `[gui.grid]
    bar_label_scale` ; retour du 27/10/2026).
  - Après un changement de filtre, le **nombre d'images** s'affiche un instant au milieu
    de la zone des images (`TriApp::filter_toast`, `[gui.grid] filter_toast_ms`, 0 :
    jamais ; idée de l'utilisateur, 27/10/2026 : « JPEG » seul dans un dossier de RAW ne
    laissait rien sans qu'on le remarque). Pas pour la recherche par nom, dont le champ
    montre déjà le nombre, ni à l'ouverture d'un dossier.
  - Clés retirées : `[gui.grid] stack_slider` et `clip_slider` (les
    curseurs du panneau prennent sa largeur) ; `blur_slider` ne sert plus qu'à la barre
    du bas du plein écran.
- **Panneau des métadonnées** (17/10/2026), à droite, en grille et en plein écran
  (`Maj+M`, `[gui.metadata]`) : nom du fichier en première ligne (22/10/2026, plutôt
  qu'un titre), puis les lignes du moteur (`Metadata::rows`, voir
  [metadata.md](metadata.md)) pour l'image sélectionnée, valeurs à la ligne plutôt que
  d'élargir le panneau (noms d'objectif). Lecture dans un fil à part (`meta.rs`,
  `MetaLoader`) : quelques ms en local, mais un NAS ne doit pas figer l'interface ;
  résultats gardés en mémoire, oubliés au changement de dossier. En grille, le panneau
  montre aussi l'**histogramme** de l'image sélectionnée (en plein écran, il est sur
  l'image) ; ses indicateurs passent à la ligne quand le panneau est étroit.
- **Histogramme et alertes d'exposition** (17/10/2026), calculés par le moteur sur les
  **données du capteur** pour un RAW, même quand le rendu boîtier est à l'écran (voir
  [exposure.md](exposure.md)) ; le dessin est dans `histogram.rs` :
  - **histogramme** en haut du panneau des métadonnées, en grille comme en plein écran
    (`i` l'affiche ou le masque) ; panneau masqué : pas d'histogramme (demande du
    17/10/2026 : la surimpression sur l'image gênait plus qu'elle n'aidait). **Grand
    histogramme** en boîte modale centrée (`Maj+E`, ou clic sur l'histogramme du
    panneau ; `[gui.histogram] large` : part de la largeur de la fenêtre), fermé par
    Échap, la même touche ou un clic à côté ;
    étendue = **plage utile de l'image** (~13,9 IL pour un RAW 14 bits, ~11,7 pour un
    JPEG ; `[gui.histogram] ev_shown` : plafond, 0 = automatique) ; canaux R, V, B superposés,
    une barre par case (pas par pixel, sinon un « peigne »), échelle **en IL sous la
    saturation** par défaut (`Maj+I` : linéaire), graduations, pastilles rouge / bleue si
    des pixels sont saturés / bouchés, et en clair : profondeur du RAW, marge avant
    saturation, parts saturées et bouchées ;
  - **JPEG boîtier en trait fin gris** (27/10/2026, idée de l'utilisateur) : pour un RAW, la
    courbe du JPEG boîtier (tous canaux, ou le canal choisi) par-dessus celle du capteur,
    à sa propre hauteur ; on voit ce que le boîtier a fait des hautes lumières et des
    ombres. En IL, chacune sous son propre blanc (saturation du capteur, 255 du JPEG),
    sur la plage du RAW. Calculée d'après l'aperçu boîtier en cache
    (`preview::camera_exposure`, quelques dizaines de ms, gardée en mémoire), dès qu'il
    est prêt. Gris discret (28/10/2026 : en blanc, il attirait l'œil). Légende dans le
    grand histogramme : une ligne « JPEG boîtier » sous Rouge, Vert, Bleu, avec ses
    chiffres sous son propre blanc (canal choisi, sinon la luminance) ; bulle d'aide du petit.
    Bouton (appareil photo, à gauche de la photo d'analyse) et `j` dans le grand
    histogramme pour la montrer ou la masquer, retenu d'une session à l'autre ;
    `[gui.histogram] camera_jpeg` (valeur au premier lancement), `camera_width`, couleur
    `[gui.colors] hist_camera` ;
  - **après les réglages de visualisation** (11/11/2026, issue n° 420, décidé avec
    l'utilisateur) :
    - **Données réelles par défaut.** Un seul réglage, `[gui.histogram] after_auto`, fait
      passer l'histogramme, les pourcentages et les zones d'une image réglée à **l'image
      telle qu'on la voit**, réglages compris (exposition, balance, contraste,
      saturation, noir et blanc), pour toutes les sources, dès son premier réglage. Trois
      façons de le basculer, qui se reflètent : la case « Histogramme après réglages » en
      tête de la section Réglages (demande de l'utilisateur, 11/11/2026 : plus clair là
      que dans la boîte de l'histogramme), le bouton du grand histogramme (deux curseurs,
      à gauche des autres boutons, en couleur d'accent quand le réglage est actif) et `e`
      (`<leader> i e` ailleurs). Chacun l'écrit dans la configuration. (Le bouton et `e`
      étaient d'abord un interrupteur de session à part : la case cochée, ils ne
      ramenaient plus l'avant ; réunis le 12/11/2026.) « après réglages » est écrit en
      haut, et le pourcentage saturé du **capteur** reste dans les indicateurs : ce que
      le capteur a perdu est perdu, quel que soit le réglage.
    - **Un développement à l'écran** (darktable…, retour de l'utilisateur du 07/12/2026 :
      l'histogramme restait celui du capteur) : l'histogramme, les pourcentages et le
      tableau sont **toujours** ceux du rendu, mesuré de la même façon, quel que soit
      `after_auto` ; « rendu du développement » est écrit en haut, le saturé du capteur
      reste à côté. Rien en attendant la mesure (jamais le capteur entre-temps). Le
      bouton « après » et `e` y basculent vers les données du capteur, et retour (pour la
      session, sans toucher à `after_auto` ; choix de l'utilisateur : le bouton ne
      « voyait » pas un développement d'un autre logiciel) ; allumé quand le rendu est
      montré.
    - **Comment c'est mesuré** (`app/after.rs`) : l'aperçu affiché est réglé comme à
      l'écran, réduit à `[gui.histogram] after_side` (1280 px), puis mesuré
      (`Exposure::from_bitmap`), dans un fil en arrière-plan, jamais sur celui de
      l'interface. En plein écran, c'est l'aperçu à l'écran ; en grille, celui de la
      vignette. Tant que cet aperçu n'est pas calculé, la vignette sert en attendant.
    - **Pendant le glissement d'un curseur**, la dernière mesure est décalée tout de suite
      de l'écart d'exposition et de balance (`Exposure::shifted` : histogrammes en IL
      déplacés le long de leur axe, exacts sur le décalage, au 1/8 d'IL près dans une
      case). La mesure complète suit ; le contraste et le noir et blanc arrivent avec elle.
    - **Badges de la grille** : sur les données réelles. `[gui.histogram]
      badges_follow_adjustments = true` : ceux d'une image réglée suivent son exposition et
      sa balance, d'après l'analyse réelle décalée de la même façon, sans repasser sur les
      pixels ;
  - **photo d'analyse en grand** (`w`, « warnings » ; `o` jusqu'au 19/10/2026) : la
    photo d'analyse du grand histogramme à la place de la photo (aussi à 100 %, étirée) :
    en gris, saturé en `analysis_over` (jaune), bouché en `analysis_under` (bleu), du
    canal choisi (`<leader> i c`). Remplace le 07/12/2026 les zones colorées posées sur la
    photo (idée de l'utilisateur : sans zone, `w` semblait ne rien faire ; la photo qui
    passe en gris montre que le mode a changé). Tirée de l'aperçu de la vue ajustée, réglages
    compris, calculée en fond une à la fois (`gui/src/app/analysis.rs`). Sur un développé
    (darktable…), l'analyse du capteur ne correspond plus (recadrage, tons changés) : la
    photo d'analyse est celle du **rendu**, ses propres pixels saturés ou bouchés
    (`Exposure::from_bitmap`, idée de l'utilisateur du 07/12/2026 : « est-ce que mon
    développement brûle ? ») ; la bulle du témoin le dit, et le grand histogramme montre
    la même (sa courbe reste celle du capteur). Les anciennes clés
    (`clipping_opacity`, `clipping_channels`, `clip_red` / `clip_green` / `clip_blue`)
    restent acceptées, sans effet ;
  - **badges** dans la grille : triangle mi-blanc mi-noir en haut à gauche de la vignette
    (pastilles en haut à droite jusqu'au 21/10/2026), clic : grand histogramme, au-delà de `[gui.histogram] badge_over` / `badge_under`, détail au
    survol ; analyses lues dans le cache dans le budget de chargement de l'image ; pas
    sur une pile repliée (issue n° 75 : son nombre d'images est à cette place) ;
  - vérifié sur une vraie séance : photo entièrement brûlée (rouge partout, badge),
    portrait au pull noir (zones bleues dans les plis, badge bleu, -3,5 IL de marge),
    portraits sur fond blanc (rien, -0,45 IL de marge).
- **Paires RAW+JPEG** : noter `IMG.RAF` note aussi `IMG.JPG` (choix de l'utilisateur,
  17/10/2026), voir [notes.md](notes.md).
- **Aide** (`F1`, fermeture par Échap ou `F1` ; `?` montre l'aide « ici », plus bas) : chaque action avec un libellé
  compréhensible et ses touches, **rangée par thème** (Navigation, Affichage, Notation,
  Filtres, Panneaux, Application : `Action::group`) ; l'identifiant technique n'apparaît
  qu'au survol. L'aide est **modale** : tant qu'elle est ouverte, seules Échap, l'aide et
  Quitter agissent. **Préparée d'avance** (issue n° 11, 22/10/2026 : ~75 ms par image,
  le fondu d'ouverture saccadait) : lignes (`HelpLines`) et largeurs des colonnes
  calculées dès les premières images, refaites seulement quand la recherche, les
  raccourcis ou la langue changent ; seules les lignes visibles sont dessinées
  (`ScrollArea::show_rows`). Environ 0,3 ms par image.
- **Recherche dans l'aide, à la fzf** : le champ en tête a le focus dès l'ouverture, on
  tape directement. Chaque mot de la requête doit se retrouver lettre par lettre, dans
  l'ordre, éventuellement avec des trous, dans le libellé, les touches ou l'identifiant
  (« pnd » → *panneau des dossiers*, « etoile 3 », « maj+e », « core.nav »), sans tenir
  compte des accents ni de la casse ; les mots peuvent être dans le désordre. Résultats
  triés par pertinence (`tri::fuzzy` : lettres consécutives et débuts de mots comptent
  plus, les trous pénalisent ; à égalité, le libellé le plus court). Pendant la saisie,
  `?` s'écrit dans le champ : on ferme par Échap ou `F1`.
- **Catégories des réglages** (15/11/2026, pour découvrir les réglages sans rien
  chercher) : la liste de gauche range les pages sous six titres repliables, Général,
  Importer et fichiers, Trier et noter, Affichage, Développer et exporter, Avancé (aperçus,
  rendu RAW, cache, calculs en fond : rarement à toucher). Table `CATEGORIES` de
  `gui/src/settings_window.rs`, qui fixe aussi l'ordre des pages ; un test exige qu'une
  nouvelle section y soit citée. La fenêtre s'ouvre sur la première page (Langue) ; les
  flèches suivent l'ordre affiché. Pendant une recherche, la liste reste celle des
  résultats, sans titres. **L'aide pareil** (même jour) : deux colonnes, ses thèmes à
  gauche sous les mêmes titres (`gui/src/categories.rs`, commun aux deux fenêtres ;
  `HelpTopic::ALL` range les thèmes : Navigation, Panneaux, Annuler, Application sous
  Général, la ligne de commande sous Avancé), les lignes du thème choisi à droite ; sans
  recherche, ↑ / ↓ changent de thème et les pages font défiler ; pendant une recherche,
  les thèmes trouvés en tête avec leur nombre de résultats, un clic ouvre le thème et
  efface la recherche. **Lien entre les deux** : au survol d'une ligne de l'aide,
  « Modifier… » ouvre les réglages sur la page Raccourcis, la ligne de l'action en vue et
  encadrée (`SettingsWindow::focus_action`). Largeur de la liste des thèmes :
  `[gui.dialogs] help_topics_width`.
- **Recherche, aide et réglages** (revue le 22/10/2026 : on ne sait souvent qu'« à peu
  près » ce qu'on cherche) : les **thèmes** de l'aide et les **sections** des réglages
  restent visibles pendant la recherche (dans les réglages, la liste de gauche met en
  tête les sections trouvées, avec leur nombre de résultats, les autres grisées ; un clic
  quitte la recherche et ouvre la section comme sans recherche, pour une famille le
  membre le mieux trouvé — issue n° 24, 23/10/2026 : il amenait seulement ses résultats
  en vue, et une famille montrait tous ses membres l'un après l'autre) ; le **titre** d'une section ou d'un thème
  la trouve en entier ; des **mots-clés invisibles** par réglage, section ou action
  (`kw-<id>` dans `gui/locales/*.ftl`, `actions::keywords` ; « vim » trouve le jeu de
  raccourcis, « collimateur » le repère d'autofocus ; un test vérifie que chacun désigne
  quelque chose qui existe) ; et quand un mot tapé apparaît **tel quel** quelque part,
  les correspondances à lettres éparpillées sont écartées (`tri::fuzzy::find` et
  `relevant`) : « vim » ne noie plus le bon réglage dans tous ceux où traînent un v, un i
  et un m. Revu le 06/11/2026 (refonte de l'aide) : l'aide cherche dans les libellés et
  mots-clés de **toutes les langues** (`Action::search_texts` : « crop », « peaking »,
  « stack » dans une interface en français), avec des **mots-clés par thème**
  (`kw-group-<thème>` : « noter » trouve les étoiles) ; une **faute de frappe** est
  pardonnée dans un mot assez long (« histrogramme », voir `fuzzy.md`) ; une action
  trouvée dans son **libellé** passe devant celles qui n'ont le mot que dans leurs
  mots-clés (« darktable »). Retour du même jour (« ctrl f » remontait des actions sans
  rapport) : une requête qui se lit comme une **touche avec modificateurs** (« ctrl f »,
  « Ctrl+F », « maj p ») ne montre que les actions liées à cette touche seule, avec au
  moins ces modificateurs (`Keymap::actions_for_typed_keys` ; aide et palette) ; et une
  **lettre seule** n'est pas un mot : elle ne trouve qu'une lettre seule (une touche,
  « x », ou un mot d'une lettre), plus le « f » au milieu de « filtre ».
- **Saisie dans un champ** (recherche de l'aide, nom de dossier du déchargement) : les
  touches sont du texte ; seules celles qui ne tapent rien (Échap, F1 à F12 :
  `Trigger::types_no_text`) restent des raccourcis.
- Taille des aperçus standard **« Auto »** : plus grand côté de l'écran, en pixels physiques.
- Thème sombre par défaut.

- **Plein écran** (Entrée ou double-clic) : voir plus bas.
- **« Toutes les photos »** (#561, conception dans l'issue) : un dossier virtuel en tête
  du panneau des dossiers, au-dessus de tous les emplacements, fait des photos que
  l'index a vues (`tri::folder::all_photos`, chemin marqueur `all_photos_dir`). Pas de
  boîte de recherche : ce sont les filtres qui cherchent, sur cette liste. Il s'ouvre
  tout de suite sur l'index (tailles et dates connues : vignettes en cache sans accès au
  disque, `cache::seed_stamps`), puis se complète en fond dossier par dossier
  (`folder::complete_from_disk` : développements, photos ajoutées, celles qui n'y sont
  plus ; un disque débranché garde ce que l'index en savait), la liste remplacée comme
  par la surveillance (`TriApp::replace_folder`). Pas surveillé, pas retenu comme
  dernier dossier. Échap (grille, plus rien à fermer) ramène au dossier d'où l'on venait
  (`all_photos_from`). **`g a`** (`core.view.all_photos`) bascule : y va, et de là
  ramène au dossier (retour du 22/11/2026 : plutôt que des variantes « partout » de
  chaque filtre). Les filtres restent posés en changeant de dossier : un filtre posé ici
  (`f l` couleurs proches, `f o` couleur, `f m` semblables) cherche ensuite partout, la
  photo de référence relue dans la source de là-bas. **Montrer dans son dossier**
  (`core.file.show_in_folder`, `g f`, icône dossier et cible dans la boîte du clic
  droit, seulement depuis « Toutes les photos ») : le vrai dossier de l'image, elle en
  surbrillance en grille (`select_after_open`). **Retrouver son dossier**
  (`core.file.locate`, `g l`, icône dossier et loupe) : photos d'un dossier
  injoignable grisées, recherche et réparation décrites dans `index.md`
  (`TriApp::locate`, boîte `locate_dialog.rs`).
  **Photo de référence** (retour du 22/11/2026), commune à « couleurs proches » et à
  « semblables » (`TriApp::reference`) : dans la section Filtres, « Couleur » d'abord,
  puis ces deux filtres, la référence à leur droite (`reference_box` : son imagette, ou
  un cadre vide ; elle tient sur les deux lignes, surbrillance comprise, `[gui.grid]
  reference_scale`, retour du 23/11/2026 ; à sa gauche, centrée, une **cible** qui prend la
  photo en surbrillance comme référence, comme `core.filter.reference`) ; un clic l'ouvre en grand (photo au centre, boutons à droite) avec
  « Supprimer la référence ». **Semblables** (`core.filter.similar`) : les photos dont
  l'empreinte (celle des piles) est proche de celle de la référence, de la plus proche
  à la plus lointaine (`rank_by_similarity`, un développement a l'empreinte de sa
  photo), seuil au curseur (`[similarity] filter_threshold`, `filter_max`) ; une
  recherche à la fois avec les palettes. Leurs curseurs (et celui de la couleur) se
  pointent au clavier comme les autres réglages du panneau : ← / → d'un pas, Entrée la
  valeur par défaut (`TriApp::keyed`). Sans
  référence, allumer le filtre prend la photo en surbrillance (grisé s'il n'y en a pas) ;
  elle reste ensuite (autre dossier, autre source : sa palette relue,
  `reference_palette`, lue dans le cache si elle n'est pas dans la liste) tant qu'on ne
  l'efface ni ne la remplace : `f t` (`core.filter.reference`), bouton de la boîte du
  clic droit.

## Plein écran

Pensé pour le tri : en passe rapide, le **JPEG du boîtier** sert de base (disponible en
quelques secondes pour tout le dossier) pendant que les rendus RAW se calculent derrière ;
puis on vérifie la netteté des candidates **à 100 %**.

- **Deux réglages indépendants** (choix du 16/10/2026) : `b` choisit la **source** (JPEG
  boîtier par défaut, ou rendu RAW), `z` choisit l'**échelle** (ajusté ou 1:1). Zoomer ne
  change jamais de source, donc jamais le « look » de l'image ; `b` en restant zoomé passe
  d'un 1:1 à l'autre au même endroit. La source choisie reste active d'une image à l'autre.
  Si la source voulue n'est pas encore calculée, la meilleure disponible est affichée
  (l'autre source, puis la vignette agrandie). Les images plates n'ont qu'une source.
- **Rendus RAW à la demande** : en mode JPEG, aucun rendu RAW n'est calculé, la machine
  reste libre. En mode RAW, l'interface demande au scheduler le rendu de l'image affichée
  et de ses voisines (`Scheduler::request`, politique `RawPreviews::OnDemand`) ; un premier
  `b` coûte ~0,5 s. Le calcul de tout le dossier en fond reste possible
  (`RawPreviews::Background`, défaut du moteur et de la démo en ligne de commande).
- **Ce qui est affiché est toujours écrit** en haut à gauche : position, nom, « JPEG
  boîtier », « Rendu RAW », « Rendu RAW · 100 % », « Vignette (aperçu en cours de calcul) »,
  et « calcul du 100 % en cours » le cas échéant. Le rendu boîtier reflète les réglages du
  boîtier (contraste, simulation de film) ; le rendu RAW de LibRaw est plus neutre, donc
  plus terne : c'est attendu.
- **1:1** : `z z` (centré), ou double-clic (le point cliqué reste sous le curseur). Glisser
  avec la souris déplace l'image, sans jamais laisser de bord vide.
  - en JPEG : le JPEG embarqué à sa taille d'origine, ~70 ms. Étiquette honnête : « JPEG
    boîtier · 1:1 (71 % du capteur) » (4416 px sur 6240 pour un X-T4). Netteté et débruitage
    du boîtier : répond à « est-ce assez net pour ce que j'en ferai ? » ;
  - en RAW : le rendu complet, ~4–5 s, « Rendu RAW · 100 % ». Répond à « la mise au point
    est-elle vraiment sur l'œil ? ».
  En attendant, l'image reste ajustée avec la mention « chargement du 1:1 » ou « calcul du
  100 % en cours ». Le cadrage du JPEG embarqué peut différer de quelques pixels de celui du
  RAW ; la position relative est gardée, donc la même zone à quelques pixels près.
- **Navigation** : ←/→ (h/l), Début/Fin (g/Maj+G). **En 1:1, le zoom et la zone affichée
  sont conservés d'une image à l'autre** : on compare la netteté de plusieurs vues au même
  endroit. Échap revient à la grille (sur l'image affichée).
  - **Préchargement** : zoomé, le 1:1 des deux voisines est demandé et chargé à l'avance ;
    en avançant d'une image, son 1:1 est en général déjà là (mesuré : affichage immédiat).
  - **Jamais de passage par la vue ajustée ni d'écran noir** : si le 1:1 de la nouvelle
    image n'est pas encore prêt, le meilleur aperçu disponible est affiché **déjà à
    l'échelle 1:1** (taille estimée d'après le dernier 1:1 affiché, même boîtier), flou un
    instant puis net, comme dans Lightroom. En dernier recours, la vignette (chargée en
    1–2 ms) tient lieu d'attente.
  - Mode RAW : la source reste RAW d'une image à l'autre. Si aucun rendu RAW n'est encore
    prêt pour la nouvelle image, le rendu boîtier est affiché en attendant, avec la mention
    « rendu RAW en cours » (sans elle, on croyait le mode RAW désactivé : retour du
    16/10/2026). Les demandes partent **dans l'ordre des priorités** (image affichée
    ajustée, son 1:1, puis les voisines) : envoyées dans un autre ordre, un 100 % (~4,5 s,
    non interruptible) passait devant le rendu ajusté (~0,5 s) et le JPEG restait affiché
    plusieurs secondes.
  - Mode RAW : un 100 % RAW (~4,5 s, que LibRaw ne sait pas interrompre) n'est demandé
    qu'après **0,4 s passées sur l'image** (`gui.view.full_raw_dwell_ms`). Sans ce délai, en enchaînant
    vite les flèches, chaque image traversée pouvait lancer son 100 %, et le rendu RAW de
    l'image où l'on s'arrêtait attendait jusqu'à ~5 s derrière un calcul devenu inutile (le
    JPEG restait affiché : retour du 16/10/2026). Mesuré après correction : aucune demande
    de 100 % pour les images traversées, rendu RAW de l'image d'arrivée en 0,8 s. Le rendu
    ajusté (~0,5 s) et le 1:1 du JPEG (rapide) restent demandés immédiatement.
  - Mode RAW : le préchargement passe par l'unique worker LibRaw (~4,5 s par 1:1). En
    sautant une image, le 1:1 voulu attend la fin de celui de la voisine déjà commencé (le
    dématriçage X-Trans ne s'interrompt pas) : jusqu'à ~6 s mesurées.
  - Dans un dossier RAW+JPEG, les voisines d'un .RAF sont ses .JPG : le préchargement RAW
    ne sert vraiment qu'avec le filtre « RAW seuls » (`f f`).
  - Dans un dossier RAW+JPEG, le 1:1 d'un .JPG (6240 px) et celui du JPEG embarqué d'un
    .RAF (4416 px) n'ont pas le même grossissement : c'est le principe du 1:1 (un pixel de
    l'image pour un pixel de l'écran).
- **Fluidité** : les grandes images sont décodées par un thread de chargement
  (`loader.rs`) : l'image affichée d'abord, puis ses voisines n+1 et n-1 (préchargement). La
  liste remplace la précédente : une image dépassée n'est jamais chargée pour rien. Les
  grandes textures vivent dans un LRU de 8 entrées (un 1:1 de 26 Mpx occupe ~100 Mo de
  mémoire graphique). Une image plus grande que la limite de texture du GPU est réduite
  pour l'affichage (sa taille d'origine sert toujours à la géométrie).

## Modules

| Fichier | Rôle |
|---|---|
| `main.rs` | Arguments, fenêtre, thème |
| `app.rs` | `TriApp` : état, événements du moteur, dessin |
| `actions.rs` | Actions nommées et raccourcis |
| `grid.rs` | Calculs purs de la grille : colonnes, navigation, défilement |
| `textures.rs` | Cache LRU des textures |
| `view.rs` | Logique pure du plein écran : choix de la source, ajustement, 100 %, déplacement |
| `loader.rs` | Thread de chargement des grandes images |
| `marks.rs` | Dessin des notes : étoiles, pastilles de couleur, drapeau |

### Actions et raccourcis (`actions.rs`)

Une touche n'appelle jamais une fonction directement : elle est traduite en `Action`, avec
un identifiant stable (`core.nav.next`, `core.filter.cycle`…), comme décidé dans le
`CLAUDE.md`. La section `[keys]` du fichier de configuration associe des touches à ces
identifiants (voir plus bas) ; la souris déclenche les mêmes actions.

Les raccourcis du presse-papiers n'arrivent pas comme des touches : egui-winit les
remplace par « couper », « copier », « coller » (Ctrl / Cmd + X, C, V, et sous Windows
Maj+Suppr, Ctrl+Inser, Maj+Inser). `Keymap::chords_repeated` les retraduit en touches
d'après les modificateurs tenus (issue n° 194 : Maj+Suppr ne supprimait pas la pile sous
Windows, Ctrl+C / Ctrl+X ne copiaient ni ne déplaçaient).

Deux jeux de raccourcis sont livrés, **au choix** (`[gui] profile` : `"classic"` par
défaut, `"vim"`, ou `"both"` pour les deux ensemble, qui ne se recouvrent pas ; liste
déroulante dans la fenêtre de réglages). Décidé le 18/10/2026 : un utilisateur d'outils
classiques n'a que faire des touches de vim, et inversement ; ce qui est pareil pour les
deux n'est écrit qu'une fois, dans la section commune, le propre de chaque jeu dans la
sienne. Un test vérifie que chaque jeu couvre toutes les actions, sans conflit.

**Passer de l'un à l'autre sans les réglages** (idée de l'utilisateur, 23/12/2026 : prêter
sa machine à quelqu'un) : `<leader> k` (`core.app.key_profile`, `Action::KeyProfile`),
ou un clic sur le nom du jeu, écrit à droite de la barre d'état (« vim » / « classique » :
il change l'effet des touches, il est donc toujours dit). `TriApp::toggle_key_profile`
écrit `[gui] profile` dans la configuration, puis l'applique comme la fenêtre de réglages
(les raccourcis de `[keys]` restent).

**Fichier des raccourcis par défaut** (06/11/2026, issue n° 280 : plus aucun raccourci
dans le code) : `gui/resources/keys.toml`, sections `[common]`, `[classic]`, `[vim]` et
`[after_leader]` (touches après le préfixe des panneaux ; le préfixe lui-même en tête,
`leader = "Ctrl+b"`, que `[gui] leader` remplace pour soi, vide par défaut), dans la syntaxe de `[keys]`, les
sections s'ajoutant. **Toutes les actions y figurent**, `[]` pour celles sans raccourci
(choix de l'utilisateur : un fichier à lire d'un coup d'œil, et complet pour qui écrit le
sien) ; un test le vérifie, donc toute nouvelle action s'y ajoute aussi. Il est **livré à
côté du programme** et lu au lancement (`actions::Defaults`, `resource_file`) : à côté de
l'exécutable (Windows), `../Resources` (macOS), `../share/tri` (Linux) ; changer les
raccourcis par défaut ne demande plus de recompiler. Une copie est intégrée au programme
(`include_str!`), utilisée si le fichier manque (exécution depuis `cargo`) ou s'il est
illisible (signalé dans la barre d'état, avec les entrées fautives : action ou touche
inconnue). Généré le 06/11/2026 depuis les anciennes tables Rust, avec une vérification
qu'il donnait exactement les mêmes raccourcis ; commentaires en anglais (fichier livré).
Pour ses propres raccourcis, l'utilisateur garde `[keys]` (un fichier livré est remplacé
à chaque mise à jour). La fenêtre d'aide défile avec les touches de navigation du profil
qui ne tapent pas de texte (flèches, pages, Ctrl+U / Ctrl+D). Restent dans le code des
**touches de widgets**, conventions d'interface plutôt que raccourcis : Entrée valide un
champ, Tab complète un chemin, ↑ / ↓ parcourent une liste de suggestions ; et la touche
de loupe, réglable à part (`[gui.zoom] loupe_key`).
L'aide et les textes qui citent une touche la lisent dans la table en vigueur : ils
suivent le jeu choisi. Pour une action qui a des touches propres au jeu choisi (`[vim]`
ou `[classic]`, ou `[keys]`), ils ne montrent qu'elles (06/11/2026 : en vim, « x »
supprime, sans Suppr ni Retour arrière, communs et toujours actifs ; plus lisible) ;
sinon, les communes (`Keymap::keys_for`). Les flèches et Entrée s'écrivent
←, →, ↑, ↓, ↵ (Espace reste écrite : ␣ se lisait mal) quand une police du système les a (`fonts.rs` : Apple Symbols, DejaVu
Sans, Segoe UI Symbol, ajoutée en secours de celle d'egui, qui n'en a aucun ; rien
d'embarqué ; chaque police a son échelle, ses flèches à la taille du texte : Apple
Symbols 1,4, DejaVu Sans 1, Segoe UI Symbol 1,1 ; `[gui] arrow_font`, et
`arrow_font_scale` par-dessus) ; sinon en toutes lettres. Les tests
ne l'installent pas : leurs textes restent stables. Une action liée à une flèche et à une lettre
`hjkl` (après le leader, communes aux deux jeux) ne montre que la variante du jeu choisi,
dans l'aide comme dans le menu des suites (`Keymap::other_set_variant`). Cas particulier de la recherche : en grille,
« ajusté » (`/`) la lance (`TriApp::perform`), l'aide écrit donc `/` pour elle, seul en vim
(comme dans vim), avec `Ctrl+f` en classique. Le champ de recherche n'est montré qu'en
grille (retour du 06/11/2026 : en vue agrandie il ne sert à rien, et `/` y remet en
« ajusté »).

### Menu des suites (06/11/2026)

Idée de l'utilisateur (refonte de l'aide : qu'un débutant trouve facilement quoi faire),
comme **which-key** dans nvim. Un début de séquence (`<leader>`, `f`, `<leader> r`, `g`…)
laissé sans suite `[gui] key_menu_delay_ms` (400 ms) affiche en bas de l'écran les touches
possibles et ce qu'elles font, en colonnes ; une séquence connue, tapée d'un trait, ne
l'affiche pas. Le menu affiché, la séquence **n'expire plus** (`Sequencer::hold`) : on a le
temps de lire ; un sous-menu suit tout de suite (`<leader> r`). **Échap** abandonne
(`Sequencer::cancel`), sans revenir en arrière, sauf s'il est lui-même une suite
(aucune par défaut depuis le 18/11/2026 : `f d` effaçait les filtres, c'est
maintenant `f d`, pour qu'Échap ne fasse toujours que fermer le menu). Pas de menu après une touche ambiguë (`y` avant `y )`) :
elle agit seule après un court délai. `[gui] key_menu = false` le désactive.

Tout vient de la table en vigueur (`Keymap::continuations`) : `keys.toml`, `[keys]`, jeu
choisi, et le panneau qui a le clavier, classé comme `lookup` (`<leader> r d` développe
depuis les images, ouvre le dossier depuis les dossiers). Plusieurs touches pour la même
chose sont sur une ligne (`Maj+h / Maj+Flèche gauche`). Un sous-menu est nommé par la
section `[menus]` de `keys.toml` (`"<leader> i" = "histogram"` : message
`key-submenu-histogram` des catalogues, sinon le texte tel quel), à défaut par le thème
le plus fréquent de ses actions. Capture : étape `keys:Ctrl+b r` de `TRI_GUI_ACTIONS`.

### Champs des gabarits dans l'aide (F1, 14/11/2026)

Après la ligne de commande, un groupe « Champs des gabarits (renommage par lot, dossiers
d'export) » : chaque champ de `tri::naming::help` (`{date}`, `{time}`, `{name}`, `{n}`,
`{folder}`, `{folder_short}`, `{camera}`, puis `{source}`), ce qu'il donne avec un exemple et où il sert
(noms, dossiers, ou l'un des deux seulement) à gauche, le champ tel qu'on l'écrit à
droite, en couleur d'accent. Une seule liste pour les deux usages, tirée du moteur : elle
suit le code ; cherchée comme le reste (`help_fields` : description, champ, titre du
groupe, mots-clés cachés « gabarit », « placeholder »…). Les noms des champs ne changent
jamais avec la langue.

### Ligne de commande dans l'aide (F1, issue n° 441)

À la suite des raccourcis, une section par thème (« Ligne de commande : Notes »…), tirée
de `tri::commands` (voir [commands.md](commands.md)) : chaque commande sur une ligne, un
triangle et sa description (en entier au survol, avec la syntaxe et les options), et à
droite sa forme (`Command::form` : `--offload <carte>`). Un clic déplie dessous, sur toute
la largeur, l'exemple rempli avec le dossier ouvert et la sélection (`Command::example`)
et un bouton qui le copie (retour du 13/11/2026 : l'exemple entier, à droite, était
coupé). Cherchée avec le reste (`help_commands`) : des mots seulement, pas
des lettres éparpillées (les textes sont longs). Une touche tapée ne cherche que les
actions.

### Aide « ici » (`?`, 06/11/2026)

Deuxième morceau de la refonte de l'aide (idée de l'utilisateur : qu'un débutant trouve
facilement quoi faire). `?` (`core.app.help_here`) montre par-dessus l'écran assombri
**seulement les raccourcis de l'endroit où l'on est**, rangés par thème dans des cartes
en colonnes, en grand (`[gui.dialogs] help_here_text`, `help_here_column`) ; `F1` reste la
liste complète avec recherche. L'endroit (`cheatsheet::Place`) : recadrage, grand
histogramme, panneau des dossiers ou des métadonnées s'il a le clavier, sinon le mode
des images (grille, plein écran, comparaison). `cheatsheet::applies` dit ce qui vaut où :
les actions du panneau ; pour les images, sauf ce qui ne vaut que sur une image en grand
(zoom, carte de netteté, superpositions, source…) en grille, le recadrage et les versions
hors du plein écran, ce qui ne vaut qu'en grille (rendu des vignettes, pages, tri…)
ailleurs. Les actions sans touche n'y sont pas (elles restent dans F1). Modale : `?` ou
Échap ferment, `F1` passe à la liste complète, un clic ferme ; les flèches et les pages
font défiler. En bas, le rappel de F1 et du leader en vigueur. **Recherche** (#382,
09/11/2026) : taper filtre la liste au fil de la frappe (champ sous le titre, clavier pris
à l'ouverture), avec la même recherche floue que F1 et la palette (`help_rows` : mots des
deux langues, fautes de frappe pardonnées), limitée aux raccourcis de l'endroit
(`cheatsheet::filtered`) ; les lettres trouvées sont à l'accent, soulignées
(`fuzzy::matched_chars`). Les lettres tapées ne déclenchent rien derrière ; `?` ferme
toujours (`Keymap::chord_action`). Échap efface la recherche, un second Échap ferme.

### Palette de commandes (06/11/2026)

**Contrôles en blocs réutilisables** (proposition du 07/11/2026, idée de l'utilisateur :
« que le résultat de la palette soit un bloc strictement similaire au bloc correspondant
dans l'interface ») : `app/controls.rs`. Chaque contrôle du panneau de droite est un
`Control` (cases RAW / JPEG, filtres netteté / exposition / développées avec leurs
curseurs et cases, ordre et sens, rendu affiché, piles, revue des développements,
actions sur les fichiers), dessiné et appliqué par une seule fonction,
`TriApp::control(ui, control, host)`. Le panneau l'appelle (`Host::Panel` : pointable au
clavier par `side_begin` / `side_end`) ; la palette aussi, sous la ligne d'une action
qui a un contrôle (`Control::of_action`, `palette_control` : une fois par contrôle ;
`Host::Palette` : hors du pointage du panneau, `side_detached`). On y voit l'état et on
le change sans fermer la palette ; le champ reprend le clavier après un clic (sauf liste
déroulante ouverte). Changer un contrôle le change aux deux endroits.
**Au clavier** (retour du 07/11/2026) : ↑ / ↓ passent aussi par les éléments des
contrôles montrés (`PaletteState::stops` : chaque ligne, puis les éléments de son
contrôle, relevés à l'image précédente) ; sur un élément, ← / → le changent (choix
précédent / suivant, curseur d'un cran) et Entrée l'active, sans fermer la palette
(`PaletteItems` : le même pointage que le panneau, `side_begin` / `side_end`, numéros à
partir de `PALETTE_ITEM`). Sur une ligne, ← / → restent au champ. Pas de contrôles dans l'historique (champ vide) :
on y relance, ↓ va à la commande suivante. Un contrôle sans action à lui a **sa propre
ligne**, à son nom (`palette::Item::Control`, `ControlRef`, `Control::id`) : « Taille des
vignettes » en grille (retour du 07/11/2026 : sous « Zoom : palier supérieur », elle ne
se comprenait pas) ; trouvée seulement au début d'un mot (`tri::fuzzy::starts_words`) ;
Entrée lui donne le clavier.
**Recherche** (même retour : « nettes », « taille des vignettes » introuvables) : les
libellés des contrôles qui font une action (`interface_labels` : « Nettes », « Taille des
vignettes »…) comptent comme son nom dans le classement ; à nom égal, une action passe
avant un réglage, qui n'ouvre que la configuration.
Les piles comprennent, en grille et actives, la similarité et les boutons « Tout
déplier » / « Réglages fins… » (`stacks_settings`). Restent hors du système (à convertir
si la proposition est retenue) : les outils de la barre du bas (réglage d'échelle, curseur de sévérité), les
interrupteurs de la barre des filtres ; les sous-titres restent au panneau (mise en
page). La fenêtre de réglages est d'une autre nature (valeurs par défaut, pas l'état) :
ses lignes « configuration » de la palette ouvrent toujours la fenêtre.

**Historique** (07/11/2026, choix de l'utilisateur) : champ vide, la palette montre ce
qu'on y a lancé, le plus récent en haut (« Lancées récemment ») ; ↑ / ↓ et Entrée le
relancent, taper cherche, effacer y revient. Seulement ce qui est lancé depuis la palette
(actions et réglages ouverts), sans doublon, `[gui.dialogs] palette_history` au plus (20 ;
0 : aucun). Gardé d'une session à l'autre dans le dossier de données (`palette-history`,
une ligne par commande : `action<TAB>id`, `setting<TAB>section<TAB>clé` ; une action
disparue ou une ligne illisible est sautée). `palette::remember`, `history_hits`.

Idée née de la refonte de l'aide (« trop de résultats pour que ce soit utile ») : comme
Ctrl+Maj+P dans VS Code, ou la ligne de commande de vim. `core.app.palette` :
`Ctrl+Maj+P` en classique, `:` en vim (choix de l'utilisateur ; `:` rejoint les
caractères liés pour eux-mêmes, quelle que soit la disposition). On tape quelques
lettres ; dessous, les **actions** de l'endroit où l'on est (`cheatsheet::applies`, sans
la palette) et **tous les réglages** (`settings_window::settings_list`, sans ceux que la
fenêtre masque), la meilleure ligne choisie (`palette::search`, même recherche que
l'aide : toutes les langues, fautes de frappe, mots-clés ; à égalité, une action avant un
réglage, puis le titre le plus court). Flèches haut / bas, Tab, Ctrl+N / Ctrl+P changent
de ligne ; **Entrée lance** l'action, ou ouvre la fenêtre de réglages filtrée sur le
réglage (`section.clé`) ; un clic aussi ; Échap ferme. Comme dans vim, `q` (ou `quit`) tapé
tel quel ne propose que « Quitter » : `:q` quitte (05/12/2026, `palette::ex_command`),
`o` (ou `open`) ouvre un dossier (`:o`, 12/12/2026) ; pas de `:w`, `:wq` ni `:q!`, tout étant enregistré au fil de l'eau.

**Ouvrir un dossier** (`core.app.open_folder`, Cmd+O / Ctrl+O, `:o` ; 12/12/2026, idée de
l'utilisateur sous Omarchy : ouvrir un dossier tout au clavier, panneau masqué ou non) :
une boîte avec le champ de chemin, prérempli du dossier ouvert. Les sous-dossiers qui
commencent comme le texte tapé sont proposés pendant la frappe (le nom seul, le chemin au
survol, un clic en prend un ; chaque dossier lu une fois, pas à chaque touche :
`PathField`, le même contrôle que tous les champs de chemin), flèches haut / bas pour choisir, Tab complète, « Parcourir… » ouvre la fenêtre du système, Entrée
ouvre. Pas un dossier : la boîte le dit et reste ouverte. Le dossier s'ouvre dans la
grille, montré dans l'arborescence, comme un dossier trouvé par la recherche
(`open_dialog.rs`). Chaque action montre ses touches :
on apprend les raccourcis en passant, et les actions sans raccourci deviennent
accessibles au clavier. Réglages `[gui.dialogs] palette_width`, `palette_max`. Plus tard
peut-être : basculer un oui / non directement dans la palette. Retours du même jour : un
titre, un champ plus aéré, et des actions qui manquaient pour s'y trouver : **Trier par…**
(`core.filter.sort_by.<clé>`, une par ordre, sans raccourci par défaut). Puis des
**préfixes** (idée de l'utilisateur) : `>` ne cherche que les actions (comme dans VS
Code), `?` que les réglages ; seul, le préfixe liste tout, dans l'ordre de l'aide ou du
fichier, pour parcourir (`palette::split_prefix`, `Only` ; `[gui.dialogs]
palette_actions_prefix` et `palette_settings_prefix`, un caractère, vide : aucun).
L'indication grisée du champ les rappelle. La palette est dessinée dans le cadre commun
des boîtes (`modal_at`, `Dialog` : couleurs, marges, titre et croix comme les autres).
Premières recherches de l'utilisateur qui n'aboutissaient pas, chacune devenue un test
(`palette::tests::what_the_user_looked_for_is_found`) : le libellé d'une case du
panneau (« Empiler automatiquement » : `Action::interface_labels`, cherchés dans toutes
les langues), le pluriel (« rendus vignette » : `fuzzy` tient un « s » ou « x » final
pour rien), les cases RAW / JPEG (actions `core.filter.kind.all|raw|flat`). Dans la
palette comme dans l'aide, une ligne trouvée par des **mots** de son titre (pas par des
lettres éparpillées) passe devant. Une action **grisée** ici (« Développées » sans photo
développée dans le dossier : `TriApp::action_unusable`) vient après les autres dans la
palette et est refusée quand on la lance, avec la raison dans la barre d'état. La **loupe** (touche maintenue,
réglée à part) a son entrée d'aide, `Action::Loupe` (`core.view.loupe`), avec sa touche
en vigueur ; elle ne se lie pas (`Action::bindable`) : absente de `keys.toml`, de `[keys]`
et de la page des raccourcis ; lancée de la palette, elle rappelle sa touche. Chaque case du panneau a son
action, pour la palette (retour du même soir : « passer en revue » ne trouvait que la
valeur par défaut) : `core.view.review_developments` et `core.file.allow_actions`, sans
raccourci, qui basculent l'état actuel ; les lignes de réglages s'y appellent
« configuration ». La palette propose **tout, sans filtre** (retour du même soir : depuis
un panneau latéral, « passer » ne trouvait pas la revue), sans limite de lignes par
défaut ; à correspondance égale, ce qui vaut ici (`TriApp::palette_places` : le panneau
qui a le clavier et les images) passe devant.

### Un seul rendu affiché (06/11/2026)

**Un rendu précis, directement** (07/11/2026, demandé par l'utilisateur) : une action par
rendu, `core.view.render.<id>` (`embedded`, `cover`, `darktable`, `rapidraw`,
`rawtherapee`, `art`, `libraw` ; `Action::Render`), comme `SortBy` pour le tri. Sans
touche par défaut : la palette les trouve (« rendu darktable »), et `[keys]` peut leur en
donner une. Un logiciel absent ou désactivé, ou la couverture sans aucun logiciel :
refusé avec la raison (`action_unusable`), grisé dans la palette.

Discuté avec l'utilisateur (la section Vue du plein écran déroutait depuis le 05/11) :
« Source affichée » et « Développement de chaque photo » ne font plus qu'**une liste,
« Rendu affiché »**, la même en grille et en plein écran : JPEG boîtier, couverture
(développement préféré, sinon le plus récent), chaque logiciel installé, rendu RAW
(LibRaw, un développement comme un autre : sans aucun logiciel, la liste est « JPEG
boîtier · Rendu RAW »). Chaque photo s'y montre, sinon dans son rendu RAW, comme sa
vignette ; une image plate reste elle-même. **`r` / `Maj+R`** : rendu suivant /
précédent, pour tout le dossier, retenu d'une photo à l'autre (`TriApp::change_render`).
Le plein écran suit par `sync_source` (changement de rendu, ouverture, dossier rouvert) ;
le logiciel montré est celui de la vignette (`developed_level`, relevé de la grille vidé
à chaque changement, sinon calculé de même). Sur un développement passé en revue, `r`
reste l'avant / après (JPEG boîtier). « Passer en revue les développements » reste à
part (la navigation), grisée en JPEG boîtier. Disparus : la rotation propre à une photo
(`Source::next`), la liste « Développement de chaque photo ».

**Plein écran, une liste stable** (retour du 14/11/2026, #465) : sur un développement,
la liste devenait « Avant / après », sous la souris en passant d'une image à l'autre.
Elle garde maintenant son titre et ses choix (sans « Couverture », un choix de grille) ;
une entrée par **développement** de la photo (« Darktable », « Darktable · clone 1 »,
logiciels actifs), avec l'heure de son sidecar (`dev-modified-format`) et un
**signet** devant ; signets aussi sur « JPEG boîtier » et « RAW LibRaw » : la
couverture d'une photo est **une seule** clé (`cover_keys`, `set_cover`) : un
développement, le JPEG (d'une paire regroupée, l'image plate elle-même, sinon
`IMG@camera.RAF` pour le JPEG embarqué) ou la photo (son rendu LibRaw) ; le signet plein
est la couverture effective (`effective_cover` : choisie, sinon la plus récente) ; un clic
la choisit et l'affiche, recliquer la retire ; liste fermée, un signet plein (non
cliquable, couleur du texte) entre le nom et sa précision (« RAW ▮ LibRaw ») si le rendu à
l'écran est la couverture ; Maj+Entrée sur un
développement le garde à l'écran ; ni étoile ni coche, prises par les notes.
Un développement du JPEG regroupé est marqué « · JPEG ». Changer de rendu oublie le
développement regardé en grand (`dev_shown`). Puis les
logiciels dont elle n'en a pas (`view_render_choices`) ; sa
valeur est le rendu **à l'écran** (`TriApp::displayed_render`) ; en choisir un
(`TriApp::show_render`) va au membre de la pile de la photo qui l'a (son développement
principal, le JPEG d'une paire regroupée), prend l'« avant » d'un développement pour le
JPEG boîtier, sinon change le rendu affiché de toutes les photos.

### Loupe au clavier (06/11/2026)

Idée de l'utilisateur : la touche de loupe maintenue, les touches de navigation du jeu
choisi (flèches, `hjkl` en vim) déplacent la loupe de `[gui.zoom] loupe_step` points, les
touches de défilement d'une image zoomée (avec Maj) de `loupe_step_large`, **mesurés dans
la loupe** (l'image à 100 %, `loupe_sizes` ; mesurés d'abord sur l'image affichée, ils
sautaient des centaines de pixels sur une vignette ; un premier appui avant tout dessin
de la loupe la pose seulement), au lieu de
changer d'image (`TriApp::loupe_key_move`, avant le reste des actions). Départ : sous le
pointeur s'il est sur l'image, sinon au centre ; le point visé est relatif à l'image
(`loupe_point`), dans le cadre relevé au dessin (`loupe_rects`, une entrée par image en
comparaison). Bouger la souris, ou relâcher la touche, rend la loupe au pointeur.
**Dans la grille** aussi (demandé le même soir) : chaque vignette retient où elle est
dessinée (`grid_images`) ; `grid_loupe` pose la loupe sur celle sous le pointeur, sinon
(clavier) sur la sélectionnée, dessinée au premier plan et coupée à la grille ; son 1:1
est demandé comme en plein écran (`displayed` : l'image de la loupe), la vignette
agrandie en attendant.

### Grossissement de la loupe au clavier (06/11/2026)

Idée de l'utilisateur. `Ctrl+K` / `Ctrl+J` (`core.view.loupe_zoom_in` / `_out`) changent
le grossissement d'un palier (`[gui.zoom] steps`, dans les bornes `min` / `max`), la
loupe tenue ou pour la prochaine fois ; la loupe tenue, `+` / `-` aussi. `<leader> m`
(`core.view.loupe_scale`) ouvre une saisie sans Entrée, comme l'opacité d'un pinceau dans
Photoshop (`TriApp::loupe_entry_keys`) : les chiffres vont au nombre (pas aux étoiles),
trois s'appliquent aussitôt, un ou deux après `loupe_digits_ms` en centaines ou en
dizaines (`loupe_entry_percent` : `2` et `20` = 200 %, `01` = 10 %) ; un chiffre tapé
dans la même durée après coup complète encore le nombre (`loupe_entry_done` : avec Maj
sur un clavier AZERTY, on tape moins vite, et le chiffre suivant changeait la note) ; 0 est ignoré, Échap
annule, une autre touche applique ce qui est tapé puis agit. Pour la session
(`TriApp::loupe_scale`) ; `loupe_scale` reste la valeur de départ. La roulette, la loupe
tenue, change le grossissement d'un palier par cran (`loupe_wheel_step` points ;
`TriApp::loupe_wheel_input` retire le défilement : la grille reste en place). La valeur
se voit dans la barre du bas (réglage d'échelle, ci-dessous).

### Le zoom comme la loupe (07/11/2026)

**Un développement à l'échelle de sa photo** (même jour) : darktable et RapidRAW rendent
à la taille de l'aperçu ; à « 100 % » de ses pixels, un développement apparaissait ~2,4
fois plus petit que la photo à côté en comparaison. Zoomé, il prend la taille du 100 %
de la photo (`view::developed_zoom_size`, `TriApp::developed_full_size`) : sa vraie
résolution si elle est connue (darktable : recadrage lu dans le sidecar), sinon le côté
long du capteur à la proportion du rendu (exact sans recadrage ; approché pour un
recadrage fait dans RapidRAW, RawTherapee ou ART, qu'on ne lit pas). Agrandi ainsi, il
porte une petite icône d'info en haut à droite (`resampled_mark`, plein écran et
comparaison) : au survol, la taille du rendu et celle de la photo, et que sa netteté à
cette échelle n'est pas celle du fichier.

Décidé avec l'utilisateur : ce qui vaut pour la loupe vaut pour le zoom du plein écran.
`<leader> z` (`core.view.zoom_scale`) ouvre la même saisie que `<leader> m`
(`entry_for_zoom`, `TriApp::set_zoom_scale`, centré comme `+` / `-`). `Ctrl+K` / `Ctrl+J`
règlent la loupe si sa touche est tenue, sinon le zoom (une paire de touches, la touche
tenue choisit).

**Retour à 100 % et à l'ajusté** (idée de l'utilisateur, 07/11/2026) : `<leader> m m`
remet la loupe à `loupe_scale` (100 %), `<leader> z z` le zoom à 100 %, `<leader> z /`
l'ajuste. Pas des séquences du séquenceur : `<leader> m` serait devenu ambigu (il
attendrait un second `m`, et un chiffre tapé pendant l'attente ouvrirait la saisie *et*
noterait la photo). C'est la saisie qui reconnaît, avant tout chiffre, la touche qui l'a
ouverte (`entry_trigger`, lue avec l'action ; aucune depuis la palette) ; `/` ferme la
saisie vide puis agit comme toujours (ajusté).
Dans le menu des suites, `m` et `z` sont des sous-menus (« +Loupe… », « +Zoom… ») ; la
saisie ouverte, encore vide, a le sien (`TriApp::entry_menu`, même dessin :
`key_menu_area`) : les chiffres, la touche retapée (et `*` pour le zoom) pour 100 %, `/`
pour l'ajusté ; après le délai du menu, tout de suite s'il était déjà affiché.

**Un seul réglage d'échelle dans la barre du bas** (retour du 07/11/2026 : deux réglages
côte à côte, zoom et loupe, n'étaient pas clairs ; `TriApp::scale_control`) : une icône,
−, la valeur, +, à gauche du bouton 1:1. Il règle le **zoom** (loupe ronde,
`marks::loupe_icon`), ou la **loupe** tant que sa touche est tenue (loupe carrée,
`marks::square_loupe_icon` ; un compte-fil, essayé, ne se lisait pas à cette taille). En
grille, sans zoom, il règle toujours la loupe, et seulement s'il reste la place. Un clic
sur l'**icône** réinitialise (zoom ajusté à la vue, loupe à `loupe_scale`) ; un clic sur
la **valeur** la fait taper en pourcentage (`ScaleEdit` : Entrée applique, Échap ou un
clic ailleurs annule ; la cible est fixée au clic, la touche de loupe peut être relâchée ;
le champ prend tout le clavier). La touche de loupe tenue ne masque plus le pointeur
(sa répétition le masquait, jusque sur la barre) ; main sur l'icône, − et +. La loupe ne
s'affiche que sur la partie visible d'une image (`painter.clip_rect()`) : une vignette
coupée par la barre du bas continuait dessous, et la loupe restait pendant qu'on cliquait
− et +. L'interrupteur des infos sur l'image (`Ctrl+I`) est tout à droite de la barre.

### Revue des raccourcis (06/11/2026, issue n° 280)

Faite avec l'utilisateur, une fois les raccourcis sortis du code (`keys.toml`). Les
touches citées ailleurs dans ce document sont **celles de leur date** : la référence
est `gui/resources/keys.toml` et l'aide (F1). Règle retenue (en tête de `keys.toml`) :

- **une lettre par domaine**, tirée du nom **anglais** : `i` histogramme, `m`
  magnify (loupe), `n` ordre, `o` overlays, `p` peaking, `r` render, `s` stacks, `t`
  text (infos), `v` versions, `a` AF point, `b` background, `e` external, `w` warnings ;
- **lettre seule** : l'action principale ; **Maj+lettre** : sa variante ; **Ctrl+lettre** :
  la fenêtre de réglages du domaine ;
- **réglage secondaire** (changé de temps en temps) : `<leader>`, la lettre du domaine,
  puis le réglage (`<leader> i s` : échelle de l'histogramme) ; une séquence du leader
  atteint les actions de tous les panneaux (`Keymap::lookup` : panneau actif, puis
  général, puis autre panneau) ;
- sauf les **réflexes de tous** : `Ctrl+Z`, `Ctrl+C`, `Ctrl+X`, `Ctrl+A`, `Ctrl+F`,
  `Ctrl+E`, `Ctrl+,`.

Autres décisions : le profil **« both » est retiré** (lu comme `classic`, et signalé) :
classique et vim peuvent ainsi lier une même touche différemment (panneau des dossiers :
conventions du Finder / de l'Explorateur en classique, nvim-tree en vim). La **loupe**
rejoint `keys.toml` (`loupe = "m"`, `[gui.zoom] loupe_key` vide par défaut). **Strict** :
un leader ou une touche de loupe déjà liés à une action sont **refusés** (celui de
`keys.toml` reste, et c'est dit) ; un leader sur Espace demande d'abord de déplacer la
sélection dans `[keys]`.

| Action | Avant | Après |
|---|---|---|
| Piles actives / inactives | `Ctrl+S` | `s` |
| Fenêtre de regroupement | `Ctrl+G` | `Ctrl+S` |
| Déplier / replier la pile courante | `s` | `( (` / `) )` |
| Développement suivant / précédent | `Maj+W` / `Maj+Q` | `( (` / `) )` et les flèches |
| Grand histogramme | `Maj+E` | `Maj+I` |
| Échelle de l'histogramme | `Maj+I` | `<leader> i s` (`s` dans le grand) |
| Canal suivant / un canal | `Maj+C` / (grand histogramme) | `<leader> i c` / `<leader> i r g b a l` (`c`, `r g b a l` dans le grand) |
| Source (JPEG boîtier, RAW, développé) | `b` | `r` (rendu affiché suivant, 06/11/2026) |
| Rendu des vignettes | `f d` | `Maj+R` (rendu affiché précédent, 06/11/2026) |
| Développer (logiciel de l'image / dossier) | `Maj+B` / `Ctrl+Maj+B` | `<leader> r r` / `<leader> r Maj+R` |
| Développer dans darktable / RapidRAW / RawTherapee / ART | `<leader> d` / `p` / — / — | `<leader> r d` / `p` / `t` / `a` |
| Ouvrir le dossier dans un logiciel (dossiers) | `d` | `<leader> r d` / `p` / `t` / `a` |
| Tri suivant / inverser | `f s` / `f r` | `n` / `Maj+N` |
| Filtre « pile courante » / « développées » | `f c` / `f Maj+D` | `f s` / `f r` |
| Nouvelle version (recadrer) | `r` | `c`, puis `v` (07/11/2026 : recadrage et version ne font qu'un) |
| Version suivante / précédente | `n` / — | `v` / `Maj+V` (06/11/2026), puis `Maj+V` / `Ctrl+Maj+V` (07/11/2026) |
| Mode visuel (sélection d'une plage) | `v` | `Maj+Espace` |
| Comparer | `c` | `=` |
| Loupe (maintenue) | `t` | `m` |
| Collimateur | `m` | `a` |
| Infos sur l'image | `Ctrl+I` | `t` |
| Fond | `Ctrl+L` | `b` |
| Révéler dans le gestionnaire de fichiers | `Maj+R` | `Maj+E` |
| Couleur / sévérité de la carte de netteté | `Ctrl+P` / `Ctrl+J`, `Ctrl+K` | `<leader> p c` / `<leader> p j`, `p k` (ou ↓ ↑) |
| Panneaux dossiers / métadonnées / filtres / notation | `Maj+D` / `Maj+M` / `Maj+F` / `Maj+N` | `<leader> Maj+H` / `Maj+L` / `Maj+K` / `Maj+J` (ou Maj + flèches) |
| Avance automatique | `Maj+A` | `<leader> Espace` |
| Signaler un problème | `<leader> b` | `<leader> ?` |
| Dossiers, classique : créer / renommer / favori | `a` / `r` / `m` | `Ctrl+Maj+N` / `F2` / `Ctrl+D` |
| Profil | `classic` / `vim` / `both` | `classic` / `vim` |

Idée notée pour plus tard : un nombre après une séquence (`<leader> m 200` : loupe à
200 %).


| Action | Classique | Vim |
|---|---|---|
| `core.nav.prev` / `core.nav.next` | ← / → | h / l |
| `core.nav.up` / `core.nav.down` | ↑ / ↓ | k / j |
| `core.nav.first` / `core.nav.last` | Début / Fin | gg / Maj+G |
| `core.nav.page_up` / `core.nav.page_down` | Page préc. / suiv. | Ctrl+U / Ctrl+D |
| `core.view.open` | Entrée | Entrée |
| `core.view.zoom` | z | z |
| `core.view.source` | b | b |
| `core.view.pan_left` / `pan_right` | Maj+Flèche gauche / droite | Maj+h / Maj+l |
| `core.view.pan_up` / `pan_down` | Maj+Flèche haut / bas | Maj+k / Maj+j |
| `core.view.back` | Échap | Échap |
| `core.app.help` | F1, ? | F1, ? |
| `core.app.open_folder` | Cmd+O (Ctrl+O sous Linux et Windows) | Cmd+O, `:o` |
| `core.app.quit` | Ctrl+Q (et Cmd+Q du système sur macOS) | ZZ (Maj+Z deux fois), `:q` |
| `core.file.copy` / `core.file.move` | Ctrl+C / Ctrl+X | y / Ctrl+X |
| `core.file.copy_stack` / `delete_stack` | Ctrl+Maj+C / Maj+Suppr | y) / d) |
| `core.stack.first` / `core.stack.last` | Maj+Début / Maj+Fin | ( / ) |
| `core.stack.open` / `core.stack.close` | ( ( / ) ) | ( ( / ) ) |
| `core.stack.enter` | Ctrl+Maj+S | Ctrl+Maj+S |
| `core.filter.restart` | f g | f g |
| `core.filter.lock` | f v | f v |
| `core.filter.count` | f k | f k |
| `core.dev.next` / `core.dev.prev` | Maj+W / Maj+Q | Maj+W / Maj+Q |
| `core.dev.toggle` / `core.dev.fold_all` | — (`s`, `Maj+S` le font) | — |
| `core.file.delete` | Suppr, Backspace | x, Suppr, Backspace |
| `core.file.delete_photo` | Ctrl+Suppr, Ctrl+Backspace | dd, Ctrl+Suppr, Ctrl+Backspace |
| `core.edit.undo` / `redo` | Ctrl+Z / Ctrl+Maj+Z, Ctrl+Y | u, Ctrl+Z / Ctrl+R, Ctrl+Maj+Z |
| panneaux (dossiers, métadonnées) | flèches, Début / Fin, Maj + flèches | j k h l, gg / G, Maj + j k, y |

Notation, commune aux deux profils (17/10/2026, pensée aussi pour l'AZERTY) :

| Action | Touches |
|---|---|
| `core.rate.star.0` … `core.rate.star.5` | 0 … 5 (le caractère, d'où qu'il vienne) |
| `core.rate.color.red` / `yellow` / `green` / `blue` | 6 / 7 / 8 / 9 (idem) |
| `core.rate.color.purple` | ° / , / . |
| `core.rate.star.up` / `down` | m l / m h |
| `core.rate.color.up` / `down` | m k / m j |
| `core.flag.accept` / `reject` / `none` | Maj+P / Maj+X / Maj+U |

Depuis le 23/11/2026 (retour de l'utilisateur), un chiffre de `keys.toml` est le
**caractère** tapé, comme `+ - * /` : rangée du haut (Maj en AZERTY, sans en QWERTY) ou
pavé numérique, sans les doublons `Maj+3` d'avant, qui ne valaient qu'en AZERTY (en
QWERTY, Maj+3 tape « # ») ; `f 3`, `c 3` (couleurs en grand) aussi. La touche suivie de
son caractère lié est laissée de côté (`chords_repeated`). Historique : sur l'AZERTY, les
chiffres de la rangée du haut demandent Maj, ceux du pavé numérique non ; egui-winit traduit la touche *logique* et, s'il ne la connaît pas (« & »,
« é »), la touche *physique* : les deux donnent `Num1`… Exception : le 6 non majuscule de
l'AZERTY est « - », reconnu comme `Minus`, d'où Maj sur la rangée du haut. Le violet est sur
« ° » (Maj + la touche à droite du 0 en AZERTY), qu'egui ne nomme pas : c'est un
**caractère**, reçu par l'événement `Text` ; seuls les caractères liés à un raccourci sont
pris en compte (les autres interrompraient une séquence). La virgule (`Comma`) et le
point (`Period`) couvrent le séparateur décimal du pavé numérique, « , » sur macOS mais
« . » sous Linux Mint (constaté le 17/10/2026 ; egui ne distingue pas le pavé), ainsi que
les touches de la rangée du bas. `u`
seul reste libre pour l'annulation (à venir), comme dans vim.

Une couleur déjà posée est retirée par la même touche ; en mode une couleur (défaut), une
autre couleur remplace la précédente.

Alt ne déclenche aucune action : il reste au système. **`Cmd+` dans `keys.toml`**
(20/11/2026, retour de l'utilisateur : les raccourcis d'application en Ctrl détonnaient
sur Mac) : Cmd sur macOS, Ctrl sous Linux et Windows (`Chord::cmd`, `command_chord`).
Les raccourcis d'une application y sont écrits (annuler, copier, exporter, réglages,
recherche, palette…), là où chaque système les met. **`Ctrl+`** reste Ctrl partout, macOS
compris : les touches de vim et tmux (Ctrl+U / Ctrl+D / Ctrl+R du profil vim, le leader
Ctrl+B) et celles que macOS garde avec Cmd (`MAC_SYSTEM_CMD_KEYS` : Cmd+H masque
l'application, d'où l'historique sur Ctrl+H ; Cmd+Q, Cmd+M, Cmd+W, Cmd+Espace, Cmd+Tab ;
un test vérifie qu'aucun défaut ne les prend). Sous Linux et Windows, egui signale aussi
Ctrl comme `command` : seul `mac_cmd`, ou `command` sans Ctrl, désigne Cmd, refusé hors
de macOS. Pas de raccourci Ctrl + flèches (sur macOS, cela change de bureau), d'où Maj
pour le déplacement.

Filtres, communs aux deux profils : voir « Filtres » plus haut (`core.filter.*` : `f f`,
`f 0`…`f 5`, `f p` / `f u` / `f x`, `f 6`…`f 9`, `f °`, `f ,`, `f .`, `f d`) ;
`core.view.filter_bar` : Maj+F ; `core.view.rating_bar` : Maj+N ; `core.view.folders` :
Maj+D ; `core.view.refresh_folders` : F5 ; `core.view.histogram` : i ;
`core.view.histogram_scale` : Maj+I ; `core.view.histogram_channel` : Maj+C ;
`core.view.clipping` : o ; `core.view.metadata` :
Maj+M.

Caractères : « ° » arrive comme une touche (Maj + `Minus`, physique, egui ne connaissant
pas « ° ») **puis** comme caractère, parfois dans une image suivante (constaté le
17/10/2026 sous macOS et Linux : `f °` notait en violet au lieu de filtrer). Deux
protections : `Keymap::chords` ignore une touche suivie d'un caractère lié dans la même
image, et le `Sequencer` ignore, au milieu d'une séquence, une touche liée à aucun
raccourci (même seule) : `f` reste en attente jusqu'au caractère. Une touche qui a un sens
seule interrompt toujours la séquence (`g` puis `j` : ligne du dessous). `f &` marche sur
l'AZERTY parce qu'egui, ne connaissant pas « & », se rabat sur la touche physique `1`.

**Section `[keys]`** du fichier de configuration, rangée par action :

```toml
[keys]
"core.flag.accept" = ["Maj+P", "a"]
"core.nav.first" = ["Début", "g g"]
```

- les raccourcis cités **remplacent** ceux des profils pour cette action (liste vide : plus
  aucun) ; le jeu choisi (`[gui] profile`) reste la base ;
- une touche s'écrit comme l'aide l'affiche (« Flèche gauche », « Page préc. », « Échap »,
  « Maj+P », « Ctrl+u ») ou avec le nom d'egui (« ArrowLeft », « PageUp ») ; une majuscule
  seule vaut Maj + la lettre (« G », comme dans vim) ; une séquence se sépare par des
  espaces (« g g ») ; un caractère sans nom de touche (« ° ») est reconnu comme caractère ;
- problèmes signalés au démarrage (stderr et barre d'état, détail au survol), sans
  invalider le reste du fichier : action ou touche inconnue, raccourci attribué à deux
  actions (le premier par ordre d'identifiant est gardé ; un raccourci du fichier l'emporte
  sur celui d'un profil, et le dit). Un raccourci qui commence une séquence plus longue
  n'est plus un problème : il attend la suite un court instant
  (`[gui] key_ambiguous_timeout_ms`) ;
- un test vérifie que chaque raccourci par défaut, écrit comme l'aide l'affiche, se relit à
  l'identique.

**Séquences de touches** : un raccourci peut être une suite de touches, comme `gg` (vim). La
première est mise en attente (`Sequencer`) ; la suivante doit arriver avant
`[gui] key_sequence_timeout_ms` (1000 ms par défaut, comme le `timeoutlen` de vim). Si elle
ne complète aucune séquence, elle agit seule (`g` puis `j` : ligne du dessous). Aucun
raccourci n'est à la fois une touche seule et le début d'une séquence (vérifié par test) :
pas besoin d'attendre l'expiration pour décider.

**Touche tenue** (26/10/2026, #160) : seules les actions faites pour se répéter suivent
la répétition du clavier (déplacements, défilement, zoom, panneaux, recadrage, sévérité
du flou : `Action::repeats`) ; les autres ne partent qu'une fois par appui (`e` tenu
ouvrait l'éditeur en boucle sous Windows).

**Déplacement dans une image zoomée** : Maj + flèches ou Maj + hjkl, d'une fraction de la
vue par appui (`[gui.view] pan_step`, 0,2), touche maintenue possible ; sans effet hors
zoom.

Chaque action a deux noms : un **identifiant** stable pour les fichiers et le code
(`core.view.back`), et un **libellé** pour l'utilisateur (« Fermer / revenir »).
`core.view.back` ferme ce qui est au premier plan : l'aide, sinon le plein écran.

Les touches sont affichées par des **noms français en toutes lettres** (`key_label` :
« Flèche gauche », « Début », « Page suiv. », « Échap »), en police à chasse fixe pour que
« l » et « I » restent distincts. Pas de symboles : « ⏴ » (nom fourni par egui) et même
« ← » manquent dans la police par défaut d'egui. Les tests d'interface échouent sur tout
caractère sans glyphe, ce qui garantit que l'aide s'affiche partout.

L'aide défile si elle dépasse 75 % de la hauteur de la fenêtre (33 actions au 17/10/2026).

### Grille (`grid.rs`)

Fonctions pures, testées sans fenêtre :

- `Layout::fit(largeur, cellule, espace)` : nombre de colonnes ; `rows`, `row_pitch`,
  `rows_in`, `width` ;
- `navigate(sélection, n, layout, lignes_par_page, action)` : haut/bas gardent la colonne ;
  vers le bas depuis l'avant-dernière ligne, on va à la dernière image si la colonne n'existe
  pas sur la dernière ligne ;
- `scroll_to_show(layout, ligne, décalage, hauteur)` : défilement minimal pour rendre une
  ligne visible.

Le défilement est mémorisé comme une *intention* (`Reveal::Minimal` après un déplacement,
`Reveal::Top` après un changement de liste) et résolu au moment de dessiner la grille, quand
la largeur, donc le nombre de colonnes, est connue. Le calculer plus tôt donnait une mauvaise
ligne au démarrage (bug vu sur une capture). Un refiltrage (curseur d'un filtre, notes,
analyses qui arrivent) alors que la sélection est hors de la vue — on a défilé à la
molette sans la déplacer — garde la **région affichée** (`Reveal::Anchor`,
`TriApp::grid_anchor`) : la première image visible, ou la suivante restée dans la liste,
reste en haut, au même décalage (issue n° 100 : la grille repartait au début).

Un **changement de filtre** garde ce qu'on a choisi sous les yeux (retour du 23/12/2026) :
la première photo marquée qui reste dans la liste, sinon la photo courante, ne bouge pas à
l'écran (`TriApp::selection_on_screen` note où elle était, `Reveal::Anchor` l'y remet). De
préférence une photo marquée déjà à l'écran : rien ne saute quand des photos marquées
reviennent au-dessus. Aucune à l'écran : la rangée de la première marquée vient en haut.
Un filtre plus strict se combine à la sélection : les photos marquées qu'il masque ne
comptent plus (`Selection::visible`), et reviennent avec lui ; la photo courante sortie de
la liste, la première marquée qui reste la remplace. **« Effacer les filtres »** suit la
même règle ; sans rien de choisi (curseur masqué, aucune photo marquée), la grille repart
du début, sur la première image, d'un seul saut (`Reveal::Start`, retour du 18/11/2026).
Un refiltrage de fond (analyses, tri, surveillance) arrivé avant que la grille ait fait ce
défilement ne le remplace pas (`refilter`, `pending`) : il gardait la région « affichée »
de l'ancienne liste, et la photo choisie se retrouvait loin sous la vue.

Un défilement imposé se fait sans l'élastique d'egui, le temps d'une image : au-delà de la
fin de l'ancienne liste, plus courte, egui prenait la position pour un dépassement, y
ramenait la grille avec de l'élan, et elle glissait jusqu'au début (la grille qui « se
recalait en plusieurs fois » du 18/11/2026).

### Réglages (`settings.rs`)

Le fichier de configuration entier vu par l'interface (sections du moteur + `[gui]`) : voir
[settings.md](settings.md#interface--guisrcsettingsrs).

### Textures (`textures.rs`)

Les vignettes visibles sont chargées depuis le cache disque (~1–2 ms chacune) dans un
budget de **8 ms par image affichée** : au-delà, le chargement reprend à l'image suivante,
sans figer l'interface. Les textures vivent dans un **cache LRU de 600 entrées**, indexé par
chemin (il survit donc à un changement de filtre). Sans borne, 5 000 vignettes de 400 px
occuperaient ~2 Go de mémoire graphique.

## Développement : capture automatique

```sh
TRI_GUI_SCREENSHOT=/tmp/aide.png TRI_GUI_SELECT=40 TRI_GUI_ACTIONS=core.app.help \
  cargo run --release -p tri-gui -- <dossier>
```

L'application se capture elle-même (contenu de sa fenêtre seulement, pas l'écran), puis se
ferme. La capture a lieu une fois toutes les vignettes calculées et celles qui sont
visibles affichées (en plein écran : l'image voulue affichée, y compris le 100 % s'il est
demandé), **et au moins 1 s après le démarrage**, au plus tard après 60 s. Sans ce
délai, une capture faite pendant le fondu d'ouverture d'une fenêtre la montrait à
moitié transparente.

- `TRI_GUI_SELECT=<n>` : image sélectionnée au démarrage ;
- `TRI_GUI_ACTIONS=<étape>,<étape>...` : script exécuté au démarrage. Étapes : un
  identifiant d'action (`core.nav.next`, `core.app.help`…), `wait:<ms>` (pause, pour
  laisser le moteur travailler), `shot` (capture immédiate, sans attendre que tout soit
  prêt : pour voir un état intermédiaire), `rating_dialog` (boîte du clic droit pour
  l'image sélectionnée), `view_render` (liste « Rendu affiché » du plein écran ouverte),
  `settings:<section>` (fenêtre de réglages ouverte sur une
  section : `settings:keys`), `export_toast` (bulle de fin d'export, comme après l'export
  de l'image sélectionnée, sans rien exporter), `opening_box:<étape>` (boîte d'ouverture d'un
  dossier lent, à l'étape 0 liste, 1 notes ou 2 réglages), `search:<texte>` (tapé dans la recherche de la fenêtre de
  réglages ou de l'aide ouverte : `search:vim`). Une étape inconnue est signalée et ignorée.
  section : `settings:keys`), `search:<texte>` (tapé dans la recherche de la fenêtre de
  réglages, de l'aide ou de l'aide `?` ouverte : `search:vim`). Une étape inconnue est signalée et ignorée.
  Exemple : `core.view.open,core.view.zoom,wait:1500,core.nav.next,wait:30,shot`.
- **Plantages** (`gui/src/crash.rs`, 19/10/2026) : toute erreur Rust est consignée
  (message, fichier et ligne, fil, pile d'appels) au journal de l'application, `tri.log`
  du dossier de données (niveau `CRASH` ; un `crash.log` à part jusqu'au 10/11/2026,
  repris dans le journal au lancement suivant), avant l'arrêt ; un plantage pendant le
  dessin de la fenêtre (appelé depuis AppKit sur macOS) ne laissait sinon qu'un rapport
  du système, sans le message.
- **Réglages de visualisation** (issue n° 137, voir [adjust.md](adjust.md)) : section
  « Réglages » en bas du panneau de droite (`gui/src/app/adjust.rs`), réglages appliqués
  aux pixels avant la texture (`gui/src/adjust_view.rs`, carte partagée avec le fil de
  chargement ; textures de l'image refaites à chaque changement), pipette en plein écran.
- **Journal de l'application** (issue n° 398, voir [log.md](log.md)) : toute erreur
  montrée dans la barre d'état y est écrite une fois (`TriApp::log_errors`), après le
  détail que le moteur vient d'y mettre ; un clic sur l'erreur ouvre la fenêtre du
  journal (`gui/src/log_view.rs`) sur ces entrées, mises en avant et dépliées, et efface
  le message. La fenêtre s'ouvre aussi depuis la palette (`core.app.log`) et le bouton
  « Journal » de l'aide : les plus récentes d'abord, gravités montrées (erreurs ;
  avertissements et erreurs, par défaut ; tout), recherche floue, détail au clic, copier
  une entrée ou tout, afficher le fichier dans le gestionnaire de fichiers. « Signaler un
  problème » propose d'abord les dernières entrées (`[gui] report_log_entries`, 20), à
  relire et modifier (les chemins contiennent des noms personnels), jointes au formulaire
  de GitHub (champ `logs`), ou « Sans le journal ».
- **Espace couleur de la fenêtre** (11/11/2026, sur un écran wide gamut calibré, le rendu
  darktable sortait largement trop saturé) : sur macOS, wgpu laisse la couche Metal sans
  espace couleur pour une surface sRGB (`CAMetalLayer.colorspace = nil`), et macOS ne
  convertit alors rien : les valeurs partaient telles quelles vers l'écran, et le profil
  de l'écran était ignoré. `display::declare_working` déclare la couche dans l'espace de
  travail de `tri` (primaires Rec.2020, courbe sRGB) à chaque image (wgpu la remet à zéro
  à chaque reconfiguration de la surface ; ni eframe ni egui-wgpu ne permettent de le
  choisir) ; macOS convertit ensuite vers le profil de l'écran (ColorSync, calibration
  comprise). Sous Linux et Windows, `display::to_screen` convertit chaque image avant
  d'en faire une texture. Détails : [colour.md](colour.md).
- **Mémoire graphique** (07/11/2026, plantage « wgpu error: Out of Memory » : 21 images
  comparées à 1:1 sur une carte graphique intégrée, ~100 Mo par 1:1 de 26 Mpx) : les
  grandes textures ont un budget, `[gui.view] textures_mb` (1500 Mo). À l'arrivée d'une
  image (`TriApp::make_room`), les moins récentes non affichées sortent ; si ça ne suffit
  pas, elle garde son aperçu (`over_budget`, pas redemandée tant qu'elle reste affichée)
  et la barre d'état le dit. Filet de sécurité : une erreur de la carte graphique n'arrête
  plus le programme (le gestionnaire de wgpu par défaut le faisait) ; elle est consignée
  au journal (`CRASH`, « (no crash) ») et dite dans la barre d'état
  (`crash::gpu_error`, branché sur `Device::on_uncaptured_error` dans `main.rs`). La
  texture en cause sort du cache (nommée dans le message, `egui_texid_Managed(n)` ;
  sinon la dernière chargée) et son image garde son aperçu : sans cela, chaque image
  dessinée ensuite échouait sur elle (essai à `textures_mb = 2000` sur un vieux portable :
  écran figé, erreurs en rafale). Le budget de la session descend à ce qui tenait
  (`textures_cap_mb`, `TriApp::gpu_failed`), et la barre d'état donne la valeur, avec
  un bouton « Garder N Mo » qui l'écrit dans la configuration (`keep_textures_budget` :
  pas assez de mémoire aujourd'hui, sans doute pas plus demain). En
  comparaison zoomée, une image sans sa pleine définition montre son aperçu à l'échelle
  du 1:1 (taille connue ou estimée, `last_zoom_size`), avec un avertissement en haut à
  droite expliqué au survol. Le terminal n'a qu'une ligne par session (« détails dans
  …/tri.log ») ; une rafale d'erreurs (5 s) ne laisse que la première au journal.
- `TRI_IO_WATCH=1` et `TRI_SLOW_IO_MS=<ms>` (19/11/2026, `tri::io_watch`, outils de
  développement sans effet en usage normal) : le premier signale sur la sortie d'erreur
  chaque accès disque fait **depuis le fil de l'interface** (cache, données de tri,
  sidecars), une fois par endroit du code avec la pile des fonctions de `tri` jusqu'à
  celle de l'interface en cause, puis un bilan à la fermeture ; le second fait attendre
  chacun de ces accès, dans tous les fils, comme sur un montage lent (iCloud sous Linux,
  NAS). Compilé avec `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, la pile donne fichier et
  ligne. Motif : ces accès ne se voient que sur un support lent ; on les trouve tous d'un
  coup sur la machine de développement, au lieu d'un par un chez l'utilisateur.
- `TRI_GUI_TRACE=1` : trace minutée des étapes du démarrage (configuration lue, fenêtre
  ouverte, dossier lu, arborescence, première image, moteur ; ajoutées le 19/10/2026
  pour une lenteur de démarrage vue sur macOS) et de chaque étape du chargement des images (demande au
  moteur, image prête, abandonnée, lecture et décodage, image affichée) sur la sortie
  d'erreur. C'est elle qui a permis de mesurer les délais ci-dessus. Depuis le
  29/10/2026 (interface figée sur un NAS), une image de l'interface plus lente que
  `[gui] trace_slow_ms` (100 ms) est tracée avec la durée de ses étapes (« image lente :
  850 ms (événements 2, chargements 3, centre 840) ») : de quoi trouver un accès disque
  resté dans le fil de l'interface.
  Depuis le 07/11/2026, aussi les touches et le texte reçus de la fenêtre (« touche
  reçue : Key { key: Num1, … } », « Text("1") ») et les raccourcis qu'en tire `tri`
  (« raccourcis lus ») : de quoi voir ce qu'envoie un clavier ou un système particulier.
  C'est elle qui a montré que sous Linux, egui-winit envoie aussi Maj et Ctrl comme
  touches (`ShiftRight`…) : Maj, tapé avant un chiffre de la rangée du haut d'un clavier
  AZERTY, fermait la saisie de `<leader> m` et le chiffre changeait la note. Un
  modificateur seul n'est plus un raccourci (`Chord::from_event`).

**Fermeture** : les calculs en fond (moteur, chargement des images, surveillance du
dossier et des volumes) s'arrêtent sans être attendus (`detach`) ; une vignette en cours
sur un NAS ne retient plus la fermeture. Le cache s'écrit sous un nom temporaire puis est
renommé : rien n'y reste à moitié écrit.

**Captures du manuel des testeurs** (`doc/manuel.md`, `doc/manual.md`) :
`scripts/manual-screenshots.sh <dossier de photos> [--lang fr|en]` copie les photos sur un
volume de démonstration (image disque « Photos » sur macOS : le panneau des dossiers ne
montre qu'elle), lance l'interface avec sa propre configuration, son cache et son dossier
de données (rien de l'utilisateur n'est touché), enchaîne les captures (grille, plein
écran, clic droit, comparaison, aide), numérote les zones et convertit en JPEG dans
`doc/manual-images/<langue>/`. Le jugement de netteté y est désactivé : sur un dossier de
sujets variés (gros plans sur fond flou parmi des paysages), il marquait à tort des
photos nettes.

## Retouches du 21/10/2026

- **Couleur d'accent** (celle de la sélection du thème) pour ce qui est allumé : étoiles
  (barre des filtres, bandeau, vignettes ; `[gui.colors] stars` pour une autre couleur),
  anneau de la couleur choisie, interrupteurs [RAW] / [JPG] (le rectangle seul, plus de
  grand carré autour). En thème clair, étoiles et anneaux prennent la variante foncée
  de l'accent (`marks::accent_mark`) : le bleu pâle ne se lisait pas sur le blanc.
- **Double-clic sur un curseur : valeur par défaut**, partout (comme Lightroom) : flou et
  piles au centre, écart de temps des piles à `[similarity] max_gap_s`. Toute nouvelle
  glissière doit faire de même.
- **Largeur minimale des panneaux** (`[gui.metadata] min_width`, `[gui.folders]
  min_width`, 280 points, la même des deux côtés ; retour du 10/11/2026) : le bord tiré ne
  descend pas plus bas (avant, le panneau se rétrécissait puis reprenait la largeur de son
  contenu). Les listes des réglages se compriment pour tenir.
- **Un seul curseur dans toute l'interface** (`gui/src/fine_slider.rs`, retours du
  10/11/2026) : **glisser** avance par grands crans (0,1 IL, 50 K…) ; **Maj + glisser**
  règle finement, relatif et démultiplié (`[gui] slider_fine_speed`, 1/10), par petits
  crans ; un clic sur le rail, loin de la poignée, y place la valeur. Maj prise ou lâchée
  en cours de geste repart de la valeur atteinte (la poignée ne saute pas). Ctrl+clic
  écarté : c'est le clic droit sur macOS. Sur le curseur de similarité, Maj déplie aussi
  les piles pendant le réglage, comme avant.
- **Curseur du flou** : à fond à gauche, aucune photo floue (toutes visibles, même au
  plus souple il en manquait) ; en plein écran, il ne refiltre plus la grille (l'image
  regardée sortait du filtre et l'image changeait) : refiltrage au retour à la grille.
- **Barres de progression** masquées `[gui] progress_delay_ms` (400 ms) après un
  refiltrage : le cache répond presque toujours avant, une barre montrée 1/10 s ne se
  lisait pas. **Une seule barre** depuis le 25/10/2026 (issue n° 36 : avec un
  déchargement en arrière-plan, elles s'alignaient en bas) : tâches de fond (notes,
  calculs du dossier, export, copies et déchargement en arrière-plan, `TriApp::tasks`)
  réunies en une barre globale (nombre de tâches, avancement moyen) en bas du panneau
  des métadonnées, ou dans la barre d'état s'il est masqué ; un clic déplie le détail,
  une barre par tâche au-dessus (clic sur une copie ou un déchargement : sa boîte ;
  « × » : interrompre l'export). Repliée (retour du 25/10/2026), la barre globale est
  une **fine barre grise** sans texte (`[gui] tasks_folded_height`, texte au survol) ;
  elle reste à sa place une fois dépliée, un second clic replie. Une seule tâche : pareil.
  Le détail déplié s'arrête à une part de la fenêtre (`[gui] tasks_open_max_share`,
  30/12/2026) et défile au-delà : des dizaines d'exports en file montaient sur
  l'histogramme.
- « JPEG boîtier » devient **« Rendu boîtier »**, pendant de « Rendu RAW ».
- **Badge RAW** des vignettes à l'accent (le bleu clair se lisait mal ; sur la cellule
  sélectionnée, dont le fond est l'accent, la couleur de son texte) ; étoiles des
  vignettes en accent éclairci (`marks::chip_star_color`), lisibles sur leur pastille
  sombre. Filtre « sans les floues » : un **triangle** (netteté) au lieu de la goutte
  barrée ; de même à côté du curseur de la carte de netteté en plein écran.
- **Vignettes, après-midi** (peu de mots en toutes lettres) : sous la vignette, le nom
  **sans extension** et le **format** à droite (RAW, JPEG, TIFF, PNG, HEIF… : `format_label`),
  photo floue = **contour de goutte**, le tout de la couleur du texte de la cellule ; plus
  de rectangle sombre sous les notes : **étoiles en bas à gauche, drapeau en bas à
  droite, couleurs en haut à droite**, chaque marque cerclée de sombre
  (`marks::thumbnail_notes`). L'**écrêtage** passe en haut à gauche : triangle rectangle
  cerclé de sombre, moitié droite blanche (brûlée) ou gauche (bouchée), `marks::clip_badge`
  (la pastille magenta se confondait avec un libellé violet, puis un petit histogramme ne
  se lisait pas) ; un clic ouvre le grand histogramme. Les **versions** passent dans la
  légende, à gauche de la goutte (icône de recadrage et nombre, sans fond) ; un clic
  passe en recadrage. Main au survol des deux ; le nom se raccourcit à la place qui
  reste.
- **Infos des vignettes masquables** (`Maj+T`, bouton du bandeau) : nom, format, notes et
  badges disparaissent, l'image prend la place du texte ; `[gui.grid] info`, retenu.
- **Taille des vignettes** : curseur en bas à côté de ‹ › (logarithmique,
  `[gui.grid] cell_min` / `cell_max`, double-clic : `cell`), bouton « tout à l'écran »
  (`grid::fit_all` : la plus grande taille qui montre tout le dossier filtré ; un
  interrupteur depuis le 07/11/2026, `TriApp::toggle_grid_fit` : éteint, il rend la
  taille d'avant ; changer la taille à la main l'éteint) ; au
  clavier, comme Lightroom, `+` / `-` (un quart de plus ou de moins, `grid::step_cell`)
  et `*` ; à la souris, Ctrl / Cmd + molette ou pince au pavé tactile, en continu
  (24/10/2026, issue n° 44). Taille retenue d'un lancement à l'autre. Contrôles montrés seulement s'il reste
  la place dans le bandeau (sinon ils recouvraient les notes).
- **Effacer les filtres** : un entonnoir barré tout à droite de la barre des filtres,
  grisé sans filtre, le nombre d'images juste à sa gauche.
- **Filtres « bien exposées » et « inverser »** (fin d'après-midi) : soleil (`f w`) qui
  retire les images brûlées ou bouchées au-delà des seuils des badges
  (`tri::exposure::ClipFilter` ; parts lues dans le cache d'analyse pour tout le dossier,
  une image pas encore analysée reste ; grille refiltrée quand les histogrammes sont
  finis, et depuis le 25/10/2026 au fil du calcul, au plus toutes les `[gui]
  analysis_refilter_ms` (5 s), netteté comprise ; depuis le 22/11/2026, les filtres d'une analyse
  en cours — netteté, exposition, couleurs proches, couleur — et « Empiler
  automatiquement » (empreintes, palettes empilées par palette) sont **grisés** jusqu'à la
  fin du calcul, la bulle dit où il en est ; allumés, ils s'éteignent toujours,
  `TriApp::action_unusable`. **Analyses à la demande ou retirées** (`[analysis]`, #564) :
  « à la demande », rien n'est calculé en fond, l'outil reste grisé tant qu'une image du
  dossier manque au cache (`TriApp::analysis_missing`, compté par `Event::Missing`) et se
  dégrise après « Calculer » sur le dossier ; « retirée », l'outil disparaît des barres, du
  panneau (section Couleurs, piles, choix « par palette »), des menus « Calculer », de
  l'aide, de `?`, de `:` et du clavier (`Action::tool`, `Action::available` ; outils
  retirés propres au fil de l'interface, `actions::set_removed_tools`). Exposition
  retirée : l'histogramme, le grand histogramme et les zones aussi (retour du
  22/11/2026 : « sinon ce n'est pas logique »). Piles retirées : l'interrupteur, la
  fenêtre de regroupement, « pile courante » et l'entrée dans les piles ; les touches de
  pile restent, elles servent aussi aux développements d'une photo. La carte de netteté
  reste (pas une analyse du dossier). Leurs **réglages** aussi sont masqués, dans la
  fenêtre et dans `:` (`settings_window::setting_tool`) : une page qui n'est qu'à
  l'analyse garde son titre, dit « Analyse retirée » et mène à *Analyses du dossier* ;
  une ligne parmi d'autres sans rapport part seule. Réglage appliqué à chaud, dossier
  relu) ; ◐ (`f i`) montre ce que les filtres sur le **contenu** (notes, netteté,
  exposition) retirent, type de fichier et recherche par nom restant appliqués
  (`tri::filter::invert`) : « floues seulement » est « nettes » inversé, la goutte et
  `f B` sont retirées. Triangle et soleil à l'accent quand ils sont allumés, gris sinon.
- **Curseurs « brûlé » et « bouché »** (24/10/2026, issue n° 48 : des photos sur fond
  noir étaient exclues) : à côté du soleil, filtre allumé ; même logique que celui du
  flou (centre = seuils des badges, à droite plus strict, double-clic : le centre), un
  par côté ; tout à gauche, ce côté n'exclut plus rien. Seuils multipliés ou divisés par
  `[gui.histogram] strictness_span` (`tri::exposure::clip_threshold`), retenus par
  dossier ; les badges suivent. Depuis le 25/10/2026 (retour de l'utilisateur : deux
  curseurs à libellé gris se lisaient mal) : **un seul curseur**, et à sa gauche un
  interrupteur à l'icône des badges d'écrêtage (triangle blanc : brûlé, noir : bouché)
  qui choisit le côté réglé.
- **Recadrage** : préréglages sur `Tab` / `Maj+Tab` (`p` aussi la carte de netteté, qui
  restait affichée ; `p` l'éteint pendant le recadrage) ; egui y déplaçait le focus vers
  la barre, rendu en fin d'image. Nom de l'image retiré du
  bandeau et, en grille, de la barre d'état (redondant, plusieurs images pouvant être
  sélectionnées).

## Tests

**Tests d'interface** avec [egui_kittest](https://crates.io/crates/egui_kittest) (banc de
test officiel d'egui) : l'application tourne sans fenêtre, sur un dossier et un cache
temporaires, et reçoit des touches simulées. Vérifié : l'aide s'ouvre et se ferme avec F1,
l'aide « ici » avec `?` (avec ou sans Maj), Échap la ferme, elle est modale, elle affiche
les libellés et non les identifiants, rangés par thème ; la recherche filtre (« pnd »),
« q » tapé dans la recherche ne quitte pas, et la recherche est vide à la réouverture. Plein écran : ouverture par Entrée et retour par Échap, navigation
image par image (haut/bas sans effet), bascule de source, aperçu standard réellement chargé
et affiché, 1:1 réellement calculé puis affiché, conservé à l'image suivante, zoom conservé
en basculant de source. Ces tests
ont trouvé un glyphe manquant (« ⏴ ») dans l'aide, et l'absence de fermeture par Échap.

Logique du plein écran (`view.rs`, unitaires) : choix de la source et repli sur ce qui est
prêt, libellés, ajustement, placement à 100 %, limites du déplacement, point cliqué gardé
sous le curseur.

Les tests de l'interface doivent être dans le paquet (`src/`, `#[cfg(test)]`) et non dans
`tests/` : `tri-gui` est un binaire, ses modules ne sont pas importables depuis `tests/`.

Notation à la souris (17/10/2026) : clics dans le bandeau (3 étoiles, rejeter, vert, puis
retrait des étoiles et du drapeau en recliquant), relus du disque ; Maj+N masque le
bandeau ; clic droit sur la troisième vignette : elle est sélectionnée, la boîte s'ouvre ;
la souris passe sur la première vignette sans changer la sélection ; « 4 étoiles » et la
touche 8 notent la troisième image ; → ne navigue pas ; Échap ferme la boîte sans quitter
la grille.

Sélection multiple (17/10/2026) : voir [selection.md](selection.md#tests).

Netteté (17/10/2026) : voir [sharpness.md](sharpness.md#tests).

Boîtes (17/10/2026) : la boîte « Renommer », saisie par son titre et glissée, suit le
pointeur et reste ouverte.

Comparaison (17/10/2026) : `c` refusé avec une seule image (indication dans la barre
d'état) ; `c` sur une photo développée compare la photo et son clone, Échap revient sur
l'image active montrée à la place de la couverture, une rafale repliée compare ses photos
sans doublon (31/10/2026) ; trois images en mode visuel puis `c` : l'image courante reste active, les
flèches restent dans la comparaison, la note ne va qu'à l'image active, `Espace` l'élimine
(comparaison et sélection), Échap revient à la grille en gardant la sélection, Entrée ouvre
le plein écran. Disposition (`compare.rs`) : deux paysages côte à côte en fenêtre large,
l'un sous l'autre en fenêtre haute, portraits, dernière ligne centrée, voisines bornées.
Moteur : `tests/scheduler.rs` vérifie que toutes les images comparées sont servies,
l'active d'abord, et que revenir au plein écran abandonne les autres.

Actions sur les fichiers (17/10/2026) : `F2`, le nom tapé remplace le nom sélectionné
(« q » ne quitte pas), la boîte annonce l'image et sa paire renommées, Entrée renomme sur le
disque et garde l'image sélectionnée ; un nom pris est refusé (rien ne change), Échap ne
ferme que la boîte ; `Suppr` puis Échap ne supprime rien, `Backspace` puis Entrée supprime
(définitivement, dans le dossier temporaire) et sélectionne la suivante ; les boutons de
la boîte du clic droit ouvrent l'action pour l'image cliquée.

Avance automatique (17/10/2026) : désactivée par défaut ; avec Maj+A, une note passe à
l'image suivante en sautant l'autre image de la paire (notée aussi, relue du disque), une
couleur aussi, la dernière image reste sélectionnée ; sous « sans les rejetées », rejeter
img0 laisse la sélection sur img1 (vérifié : sans la règle, le test échoue sur img2).

Déchargement (17/10/2026) : fausse carte (deux JPEG dans `DCIM`) déclarée comme volume,
icône « décharger », inventaire (« 2 à copier »), copie (« 2 fichiers copiés et
vérifiés »), « Ouvrir le dossier » : la séance s'ouvre à plat, historique écrit. Ce test a
trouvé un glyphe manquant (« → ») dans la boîte.

Métadonnées (17/10/2026) : la ligne « Dimensions » de l'image sélectionnée apparaît après
lecture en fond (64 × 48), `Maj+M` masque le panneau.

Exposition (17/10/2026) : une image blanche ajoutée au dossier donne une part saturée
> 99 % (badge) ; en plein écran, histogramme affiché par défaut, `i` le masque, `Maj+I`
passe en linéaire, `w` affiche la photo d'analyse en grand. Unitaires (`histogram.rs`) :
regroupement en colonnes sans perte de pixel, placement en IL (blanc dans la dernière
colonne, noir dans la première), photo d'analyse, nombres à la française.

Filtres (17/10/2026) : `f Maj+2`, `f 0`, `f u` (deux fois : retiré), `f 9`, `f °`,
`f d` ; rejeter sous « sans les rejetées » sélectionne l'image suivante ; barre
masquée / affichée par Maj+F, clics sur les interrupteurs JPEG et RAW, Effacer.

Notation (17/10/2026) : Maj+3, Maj+X, 8 puis « ° » (événement `Text`) écrivent le sidecar
de l'image sélectionnée (relu du disque : 3 étoiles, rejetée, violet seul), l'image
suivante est notée à part ; un sidecar mal formé est signalé et laissé intact.

Tests unitaires du paquet (`cargo test -p tri-gui`) : identifiants d'actions uniques et
préfixés, touches de notation avec ou sans Maj, Ctrl+U / Ctrl+D (aussi sous la forme
Linux, Ctrl + `command`), `u` libre, caractère « ° », lecture des raccourcis du fichier
(« Maj+P », « G », « g g », « Flèche gauche », « + », « ° »...) et relecture de toutes les
touches par défaut, remplacement par `[keys]`, conflits et séquences masquées signalés,
largeur d'une ligne de notes, profils complets et sans doublon, union des profils, modificateurs système
ignorés, noms de touches et libellés de l'aide, identifiants réversibles ; colonnes, navigation (bords, colonnes, dernière ligne
incomplète, pages, grille vide), défilement ; LRU (éviction, remplacement, capacité
minimale) ; troncature des noms, mise à jour des statuts ; réglages (`settings.rs`) :
fichier d'exemple égal aux valeurs par défaut, sections inconnues et valeurs invalides
signalées (thème, profil, couleur), section du moteur transmise, liste de profils vide. Le
rendu est vérifié par capture automatique (aussi avec un fichier de configuration :
`tri-gui <dossier> --config <fichier>`).
