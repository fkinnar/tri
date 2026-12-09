# Palettes de couleurs (`tri::palette`)

Issue #492 (idée de l'utilisateur, 15/11/2026) : construire des **moodboards** à partir
de ses photos et d'images de référence. Extraire la palette de chaque image, chercher
les images aux couleurs proches ou qui contiennent une couleur, les rassembler.

Le module fait le calcul sur une image ; le cache par source et le calcul en fond sont
décrits plus bas, l'interface vient ensuite.

## Une palette

`Palette` : les couleurs principales d'une image (`Swatch`), de la plus présente à la
moins présente, chacune avec sa **part** de l'image (les parts font 1). Les couleurs
sont en **OKLab** (Björn Ottosson, 2020) : un espace perceptuel, où des écarts égaux se
voient à peu près égaux, ce qui rend les distances et la fusion des couleurs proches
parlantes. `Swatch::srgb` donne la couleur à écrire (`#rrggbb`, écrêtée au sRGB),
`Swatch::working` la couleur à afficher comme les images du cache, et
`Swatch::hue_chroma` sa place sur une roue chromatique (teinte, chroma).

Les images arrivent dans l'espace de travail de `tri` (primaires Rec.2020, courbe sRGB,
voir [colour.md](colour.md)) ; OKLab est calculé depuis la lumière linéaire.

## Extraction (`extract`)

1. Une grille d'au plus `side × side` points est lue dans l'image (96 × 96 par défaut) :
   la palette ne dépend pas des détails.
2. **k-moyennes par familles de teintes** (`to_family`, comme la vue en grand, retour du
   09/12/2026 : le panneau et les recherches gardaient l'ancien calcul ; version 5 du
   calcul, réglages des familles dans la clé du cache), départs de `cluster_best_halves`,
   les couleurs moyennes de leurs points ; miettes sous `crumbs`. Avant : 2. **k-moyennes** à `colors` centres (6), `iterations` passes (12). Départ **sans
   hasard** (même image, même palette, d'un lancement à l'autre) : le point le plus
   proche de la moyenne, puis chaque fois le point situé au milieu, en cumul, des
   distances au carré aux centres déjà pris (une version déterministe de
   k-moyennes++).
   **Teintes isolées** (`keep_distinct_hues`, retour du 09/12/2026) : les k-moyennes
   comptent des surfaces ; un bonnet rouge (5 % de l'image) coûtait moins fondu dans le
   brun des ombres que deux tons de pull confondus, et disparaissait. Tant que des points
   saturés (chroma d'au moins `mono_toned_chroma`), d'une même teinte, à plus de
   `distinct_gap` (0,1 en a, b) de leur couleur et pesant au moins `distinct_share` (2 %)
   de l'image restent, ils prennent la place de la couleur la moins coûteuse à retirer,
   puis les k-moyennes reprennent. Vaut aussi pour la vue en grand, « Auto » et les
   couleurs perçues ; sans teinte isolée, rien ne change (vérifié sur 64 photos variées).
   « Auto » ne s'arrête pas tant qu'une teinte isolée n'a pas sa couleur (`auto_count` :
   le gain d'un bonnet de 5 % sur l'erreur restait sous le seuil).

**Familles de teintes** (`to_family`, vue en couleurs, retour du 09/12/2026) : une peau
rosée, de la teinte du bonnet mais claire et peu saturée, allait avec le pull kaki, plus
proche en OKLab ; l'œil la range avec le rouge. Les k-moyennes de la vue en couleurs se
font donc dans un espace où la **teinte** compte d'abord : pleine dès que la couleur sort
des gris (chroma au-delà de `family_grey`, 0,015, rampe `family_ramp`), plus `family_chroma`
fois le chroma, la clarté comptée `family_lightness` fois (0,5) ; les gris n'y ont pas de
teinte (leur bruit ne les sépare plus). Sur le portrait : 2 couleurs, violet et kaki ; 3,
plus le rouge (bonnet et peau) ; 4, la peau à part ; 5, le noir. Les couleurs rendues sont
la moyenne OKLab des points de chacune. Départ supplémentaire par moitiés le long de l'axe
principal (`halves_centres`) : celui par le point le plus éloigné prenait un pixel isolé.
Dans l'interface, la vue en grand (manuel et « Auto », `posterize_shaded`) et « Masses »
passent aussi par les familles ; « Auto » y mesure son erreur (`auto_count`). La case
**« Ombres »** de la boîte (`shadow_space`, essai du 09/12/2026) revient à l'espace des
ombres du 06/12/2026 (`to_shade`), pour comparer. « Masses » à clarté renforcée
(`masses_lightness` > 1) est une étude de valeurs : espace des ombres, sans réservation de
teinte.
Les **couleurs perçues** de la vue en grand (`posterize_perceived`) passent aussi par les
familles (k-moyennes pondérées par la saillance, départ par moitiés en plus).
« Auto » retire ensuite ses miettes (`drop_crumbs`) : une couleur sous `crumbs` (les
pixels mêlés d'un bord, en JPEG) rend ses pixels à la couleur gardée la plus proche ; le
rattachement des pixels ambigus (`settle_ambiguous`) ne sert plus que dans l'espace des
ombres (par familles, il rendait la peau au kaki).
Les gris s'arrêtent à `family_grey` (0,015, retour du 09/12/2026 : à 0,03, une table de
bois pâle, 0,028, passait pour grise et « Auto » ne voyait qu'une couleur sur une photo
pâle ; à 0,01, le bruit des noirs repassait devant la peau). En familles, « Auto » ajoute
une couleur tant qu'une part `distinct_share` des points a une teinte à plus de
`family_gap` (0,4, espace des familles) de celle de sa couleur, ou une clarté à plus de `family_light_gap` (0,35, OKLab ; retour du 09/12/2026 : un chien
presque noir, 7 %, restait fondu dans les clairs ; à 0,3, les rayures d'un pull ajoutaient
des couleurs) de la sienne (`unrendered_share`) ; ses miettes sont sous
`crumbs` (1 % : à 2 %, un pull de 2 % disparaissait).
3. Les couleurs plus proches que `merge` (0,03, à peine distinguables côte à côte) sont
   fusionnées ; celles sous `min_share` (2 %) sont retirées, les parts recalculées.

Quelques millisecondes par image.

## Distance (`distance`)

Coût de transport des parts d'une palette vers l'autre (« Earth Mover's Distance »), en
unités OKLab : 0 pour deux palettes identiques, ~0,1 déjà bien différentes. Calculé en
servant d'abord les couples de couleurs les plus proches : une approche gloutonne,
exacte dans les cas simples, jamais plus petite que la vraie, et instantanée sur des
milliers de palettes (le calcul exact demanderait un solveur de transport pour un gain
qui ne se verrait pas dans un tri). Symétrique ; une palette vide est à distance
infinie. Teinte et saturation (a, b) y comptent `chroma_weight` fois (2) face à la clarté
(retour du 21/11/2026 : à poids égal, une photo brune au fond sombre semblait aussi
proche d'une photo violette au fond sombre que les autres violettes).

## Couleurs proches (`rank_similar`)

Les éléments sous le seuil, du plus proche au plus lointain ; ceux dont la palette n'est
pas encore calculée gardés à la fin, ceux sans palette possible retirés. Seuil de départ
et bout du curseur : `similar_threshold` (0,12), `similar_max` (0,5).

## Part d'une couleur (`Palette::share_near`)

La part de l'image dont la couleur est à moins d'un rayon d'une couleur donnée :
« contient assez de ce bleu ». Distance des recherches (`search_distance`, retour du
09/12/2026 : un ocre pipeté retrouvait des portraits au fond violet, sans jaune, leurs
ombres de peau orangées et leur barbe étant proches en OKLab) : les écarts de clarté, de
saturation et de teinte séparés, comptés `colour_lightness` (1), `colour_chroma` (8) et
`colour_hue` (20) fois, ces deux derniers adoucis quand la saturation monte (divisés par
1 + `colour_damping` (12) × le chroma moyen, comme CIEDE2000 : sans cela, deux bleus très
saturés à deux degrés l'un de l'autre étaient à 0,095). L'écart de teinte est
proportionnel à la saturation : deux gris voisins restent voisins (0,045 ; l'espace des
familles de teintes, essayé d'abord, les séparait à 0,22 et une couleur presque grise ne
retrouvait plus sa photo). Mêmes échelles de tolérance : un ocre plus clair, plus sombre
ou plus vif reste à 0,12–0,26 ; une peau orangée passe de 0,13 à 0,50, une barbe grise de
0,2 à 0,45, l'orange de 0,17 à 0,53 : dehors même au bout du curseur (0,4). Les cases de la
couverture se mesurent depuis un point à mi-chemin entre leur centre et leur point le plus
proche de la couleur cherchée (`cover_point`) : depuis le centre, leur écart, amplifié par
ces poids, dépassait la tolérance de départ. « Contient cette couleur » utilise plutôt `Palette::nearest` : la distance de la couleur
de la palette la plus proche, miettes sous `colour_min_share` (0,02) ignorées ; tolérance
`colour_radius` (0,1), `colour_radius_max` (0,4).

**Plusieurs couleurs** (`Palette::colours_cost`, `ColourQuery`, #492) : `None` si l'une
des couleurs est plus loin que la tolérance ; sinon, recherche absolue, la moyenne des
distances (une couleur seule : sa distance, l'ordre d'avant) ; hiérarchique, chaque
couleur pèse `colour_hierarchy` (0,4) fois la précédente et son coût est 1 − sa part dans
l'image (`share_near`) plus `colour_proximity` (0,25) × sa distance rapportée à la
tolérance. Mesuré le 23/11/2026 sur 300 photos d'une séance (`--find`) : avec la
distance à part égale et 0,6, l'ordre changeait à peine quand on inversait les couleurs
(une image avec 7 % de la première couleur en 5ᵉ place) ; la présence d'abord et 0,4
mettent devant les images où la première couleur occupe le plus de place.

## Couverture fine (`Coverage`)

Retour du 21/11/2026 (vidéo) : la peau dans l'ombre, orangée et saturée, était fondue
dans une couleur moyenne de la palette, bien moins saturée ; pipetée sur la photo, la
couleur ne retrouvait pas la photo. Chaque palette garde donc aussi ses points
d'échantillonnage comptés par petites cases OKLab (L par pas de 0,04 ; a et b par pas
de 0,016, de -0,32 à 0,32). « Contient cette couleur » (`Palette::nearest`) mesure la
distance en deçà de laquelle se trouve au moins `colour_coverage` de l'image (0,5 % : un
reflet pipeté suffit)
(`Coverage::reach`), et `share_near` la vraie part des pixels proches
(`Coverage::share_within`). Mesuré sur une séance (131 images) : ~1,2 Ko par palette
(0,4 à 3 Ko). Une palette d'une version précédente (sans couverture) est recalculée.

## Cache

`Palette::to_bytes` / `from_bytes` : version du calcul (`VERSION`, 2), nombre de couleurs,
puis L, a, b et part de chacune, puis la couverture (nombre de points, de cases, puis
case et points en u16). Une autre version est refusée (recalcul).

## Sources (décision de l'utilisateur, 21/11/2026)

Trois sources, pour trois usages, au choix dans l'interface des palettes :

1. **JPEG boîtier** (intégré au RAW, ou le JPEG lui-même) : quelqu'un qui photographie
   en JPEG sans y toucher ;
2. **données brutes de LibRaw** : un regard « scientifique » sur les données, hors de
   tout traitement ;
3. **rendus finis** (développements) : la recherche pour un moodboard.

Une palette par image **et par source** dans le cache (`Level::Palette(Source)`,
`palette::Source` : `Camera`, `Raw`, `Developed(logiciel)`), tirée de l'image d'où elle
vient (`preview::palette_input`) : la **vignette** (JPEG boîtier d'un RAW, image plate
réduite), le **rendu RAW** de `tri`, ou le **rendu du logiciel**. Sa clé comprend celle
de cette image : refaite (réglages de rendu changés, développement modifié dans
darktable), la palette l'est aussi. `SourceKind` est le choix de l'utilisateur
(`camera`, `raw`, `developed`) ; `SourceKind::source_for` le traduit pour chaque image :
une image plate n'a pas de données brutes (son image, la source boîtier), un rendu fini
n'existe que pour un développement de la liste.

`preview::compute_palette` calcule (l'image source d'abord, si elle manque),
`preview::palette` relit le cache. Calcul en fond : voir [scheduler.md](scheduler.md).

## Interface

Section « Couleurs » du panneau de droite (source, bande, roue et couleurs de l'image
sélectionnée), recherches dans la section Filtre (couleurs proches, couleur) ; voir
[gui.md](gui.md). Sources (`SourceKind`) : `camera`, `raw`, ou un logiciel (`darktable`…)
pour ses développements ; `developed` d'avant se relit `darktable`.

## Empiler par palette

Idée de l'utilisateur (21/11/2026), après un essai sur une vraie séance : mêler la palette
à l'empreinte des rafales n'ajoutait aucune coupure (entre voisines d'une même séance,
0,01 à 0,03). En **critère à part** (« Empiler : par palette (séries) », sous « Empiler
automatiquement », retenu par dossier : `similarity::folder_by_palette`), elle sépare les
**séries** (un éclairage, un fond) plutôt que les rafales. `stack_links` : la distance des
palettes voisines divisée par `[colours] stack_scale` (0,5, bornée à 1) prend l'échelle des
empreintes, sur laquelle le curseur des piles et son centre calculé sont calés ; **sans
l'heure** (une série est une lumière, pas un moment : à fond à gauche, tout se rejoint) ;
une palette inconnue coupe. Sans source de palette choisie,
le JPEG boîtier.

## Ligne de commande

`tri <dossier> --colours [--source camera|raw|darktable|…]` : chaque image, ses couleurs
`#rrggbb` et leur part, rangées dans le cache comme dans l'interface. Les rendus finis :
seulement ceux déjà faits par l'interface (aucun logiciel lancé en ligne de commande).
Avec `--find "#d0a080,#6a7a80"` (la plus importante d'abord) et `--hierarchical` (ou
`--mean`, la couleur moyenne, `Palette::mean`, comparée à la première) :
ensuite, les images qui contiennent toutes ces couleurs, la mieux placée d'abord, avec
leur coût et la part de chaque couleur (tolérance : `--threshold`, sinon
`colour_radius`). Avec `--posterize K --to DOSSIER` : chaque image en K couleurs
(`palette::posterize` ; 1 : sa couleur moyenne), écrite en sRGB (`NOM-pK.jpg`).

**Postérisation** (`palette::posterize`, #492, 23/11/2026) : les k couleurs principales de
l'image (k-moyennes de `palette::extract`, factorisées dans `cluster`, sans fusion des
proches ni retrait des miettes), puis chaque pixel remplacé par la plus proche (OKLab ;
un pixel déjà vu n'est pas reconverti) ; k = 1, la couleur moyenne. Renvoie l'image et ses
couleurs, parts des pixels décroissantes. Environ 10 ms pour une vignette.
En **couleurs perçues** (`posterize_with(…, true)`, expérience) : l'image en OKLab, a et b
floutés sur un carré de `perceived_surround` (0,2) du grand côté (deux passes de moyenne
glissante, `box_blur`) donnent la teinte de l'entourage ; chaque pixel en perd la part
`perceived_adaptation` (0,8 ; adaptation de l'œil à la lumière dominante), puis a et b
sont multipliés par une saturation **dégressive** : `perceived_saturation` (1,4) à
`perceived_saturation_colours` (4) couleurs, le surplus variant comme (4 / k) ^
`perceived_saturation_falloff` (0,5) — 1,8 pour 1 couleur, 1,28 pour 8, l'image entière
(cran 0) n'étant pas touchée (retours du 23/11/2026 : retirer la lumière dominante ôtait de la couleur
à tout le reste, « infiniment plus naturel » mais terne ; puis « plus il y a de couleurs,
moins il faut corriger ») ; dans les
k-moyennes (pondérées, `cluster_weighted`), un point pèse `1 + perceived_salience × écart
à son entourage / 0,1`. Sur la photo de l'utilisateur sous lumière violette, le visage
sort orange dès 2 couleurs (beige rosé en valeurs brutes).

**Masses** (`masses`, idée de l'utilisateur, 24/11/2026 : une carte claire de la photo,
pour la composition, sans les détails) : sur l'image postérisée, chaque tache
(4-connexe) plus petite que `min_area` (part de l'image) prend l'étiquette la plus présente
sur son pourtour, des plus petites aux plus grandes (`absorb_small`, deux passes) ; puis un
filtre majoritaire de rayon `smooth` (part du grand côté : une moyenne glissante par
couleur, `box_blur`, le pixel prend la plus présente) lisse les bords, et les taches
redevenues trop petites sont reprises. Les parts sont recalculées.
Avant cela, la répartition en couleurs (`posterize_with`) compte la clarté
`posterize_lightness` fois face à la teinte (1 : OKLab tel quel ; plus : une étude de
valeurs, les zones claires ensemble), et ses k-moyennes partent de deux départs, le sien et
des centres aussi éloignés que possible (`cluster_best`, `spread_centres`), le meilleur
gardé : avec un seul, une chemise claire restait prise avec le fond sombre (minimum local).
La clarté pesant plus, les couleurs rendues restent celles de la répartition par la teinte
seule, chaque masse prenant la plus proche (`steady_colours`) : seule l'étendue des masses
suit le curseur (retour du 24/11/2026 : la couleur changeait).

**Nombre de couleurs trouvé** (`merge_colours`, idée de l'utilisateur, 06/12/2026 : que
les couleurs franchement différentes restent à part et que les couleurs proches se
rejoignent) : l'image réduite au plus de couleurs, les deux couleurs les plus proches
(`shade_distance`) sont fusionnées tant qu'elles restent sous un seuil, la couleur fusionnée
étant la moyenne pondérée par les parts. Le nombre restant est celui que la photo demande ;
les masses s'appliquent ensuite. Essai du 06/12/2026 sur six photos de l'utilisateur
(`examples/masses_auto.rs`, de 8 couleurs, seuils 0,06 à 0,20) : à 0,15, un ciel en
dégradé donne 2 masses (ciel, silhouette), un fond bleu uni un seul gris face au visage,
les portraits 4 ou 5 masses lisibles ; à 0,20, des vêtements voisins se confondent.
`shade_distance` (retour du 06/12/2026) : l'écart de clarté, et celui des teintes `a`, `b`
rapportées à la clarté (`L` + 0,1), à l'échelle d'OKLab vers L = 0,6. En OKLab, un pull
bleu nuit et un fond jaune foncé n'étaient qu'à 0,05 l'un de l'autre, sombres tous deux, et
fusionnaient (une seule masse sur le développement darktable, plus sombre que le JPEG de
l'appareil) ; l'œil les voit franchement différents. Avec cette mesure, la photo donne
ses trois zones (bleu nuit, jaune, rose) à 0,15, même assombrie de 2 IL.
Le choix des couleurs se fait aussi dans cet espace pour « Auto » (`posterize_shaded`) :
sur une autre photo, plus sombre, le bleu et le jaune tombaient déjà dans la même couleur
avant la fusion, les 8 couleurs dépensées sur le visage. Ses k-moyennes ont un troisième
départ, par découpages (`split_centres` : le groupe qui coûte le plus reçoit un second
centre), les grandes masses coupées d'abord ; les deux autres départs restaient coincés
avec un centre sur chaque clair. Puis pour tous les crans des couleurs en grand, choisis à
la main aussi (même retour : en réduisant, le pull et le fond, sombres, tombaient dans un
même brun) ; les palettes en cache (`extract`) ne changent pas.
**« Auto » : le coude et les dégradés** (`auto_colours`, `auto_count`, `merge_soft`,
06/12/2026). La fusion par la couleur seule (`merge_colours`, ci-dessus) a échoué sur un
rendu Greycard sombre de l'utilisateur : le pull bleu nuit et le fond jaune n'y étaient
qu'à 0,152 l'un de l'autre, et reliés par leurs ombres (un noir intermédiaire à 0,06 de
l'un et 0,09 de l'autre), la fusion enchaînait par lui. Aucun seuil de couleur ne les
tenait séparés sans casser autre chose ; la silhouette, essayée aussi, préférait 2
couleurs (sombre / clair) pour tout portrait. Deux règles, sans seuil de couleur :

1. **Le coude** : de 1 à `max` couleurs (`posterize_shaded` sur l'image réduite à
   `auto_side`), une couleur de plus est gardée tant qu'elle réduit l'écart moyen entre
   l'image et sa réduction d'au moins `auto_gain` (40 %). Une grande masse de deux teintes
   coûte cher tant qu'elle n'est pas coupée : à 4 couleurs fixes, la réduction séparait
   déjà le pull du fond. Gains mesurés : portraits 55–65 % jusqu'à 3, puis 25–30 %.
2. **Les dégradés** : un dégradé continue de « payer » à chaque couleur (ciel : 61, 65,
   48 %). Deux couleurs voisines sont réunies si elles se fondent : de part et d'autre de
   leur frontière, les vrais pixels **à 2 % du grand côté** (juste à la frontière, ils se
   ressemblent toujours, même sur un vrai bord : 0,22–0,26 à 3 couleurs) diffèrent de
   moins de `auto_soft` (0,38) fois l'écart de leurs couleurs, sur une vraie frontière
   (un quart du grand côté au moins : un visage qui effleure un pull sur 60 pixels ne
   compte pas). Mesuré : bandes d'un ciel 0,34 ; vrais bords 0,42 (mur brun et pull
   tricoté) à 0,87.

Résultat sur les sept photos de l'essai : 3 couleurs pour les portraits (sur le rendu
sombre, bleu nuit, jaune et rose enfin séparés), 3 pour le fond bleu et le visage orange,
le ciel en deux bleus et sa silhouette.

**Lissage automatique des masses** (`auto_smooth`, idée de l'utilisateur, 06/12/2026 : le
but est de grands aplats qui schématisent l'image ; il mettait le lissage au plus fort et ne
touchait pas aux deux autres curseurs, peu intuitifs) : un seul réglage, le lissage, la
taille minimale d'une tache le suivant (`masses_area_per_smooth` fois lui, 1,25 : les
anciennes valeurs de départ). En « Auto », le plus fort lissage jusqu'à
`masses_smooth_max` qui garde toutes les couleurs, par dichotomie (8 essais) sur l'image
réduite au plus proche voisin (aucune couleur nouvelle ; lissage et taille sont des parts
de l'image, valables à toute taille). Essai sur les sept photos : le plus fort (0,02)
gardait chaque fois toutes les couleurs, en 5 à 6 ms.

**Pixels ambigus** (`settle_ambiguous`, idée de l'utilisateur, 06/12/2026 : le bord sombre
et vignetté d'un fond jaune prenait le bleu nuit du pull ; entouré de jaune, il devait
tirer vers le jaune) : un pixel est sûr quand l'écart à sa couleur est au plus
`[gui.colours_view] settle_ratio` (0,5) fois l'écart à la deuxième ; les couleurs des
pixels sûrs se propagent de proche en proche dans les ambigus, chacun ne prenant que l'une
de ses deux couleurs les plus proches. Par région, ça n'aurait pas suffi : ce bord touchait
le pull et ne faisait qu'une région avec lui. Essai sur les mêmes photos : bords de fond et
cheveux sombres rejoignent le fond plutôt que le pull, fonds plus continus ; des bretelles
rouges un peu moins marquées.

**Palette perçue en cache** (24/11/2026) : à côté de la palette mesurée, le cache range sa
version en couleurs perçues (`Palette::perceived`, `extract_perceived` : même calcul au
cran `colors`, puis fusions et miettes comme `extract`, avec sa couverture). L'image est
d'abord réduite à `perceived_side` (512 px) : le calcul porte sur chaque pixel, et
l'entourage se mesure en part de l'image. Les deux palettes forment une seule entrée,
dans le cache comme dans l'index de recherche (`VERSION` 3 : les palettes d'avant sont
recalculées une fois) ; la clé compte aussi les réglages `perceived_*`.
`Palette::view(perceived)` donne l'une ou l'autre. Dans l'interface, l'œil de la section
Couleurs vaut pour tout : la palette du panneau, les couleurs en grand, « Couleur »,
« Couleurs proches », les jumelles et l'empilement par palette (refaits quand il bascule).
En ligne de commande, `--perceived` vaut pour les palettes affichées et `--find`.

## Réglages `[colours]`

`colors`, `side`, `iterations`, `merge`, `min_share` (voir `doc/config.example.toml`).

## Tests

Bandes de couleurs synthétiques : deux couleurs et leurs parts, même image même palette,
fusion des proches et retrait des miettes, distances ordonnées et symétriques, part
d'une couleur, aller-retour binaire, teinte du rouge et chroma du gris, aller-retour
sRGB ↔ OKLab.
