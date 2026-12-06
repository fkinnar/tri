# Réglages : fichier de configuration

Règle du projet (`CLAUDE.md`, 16/10/2026) : **pas de valeurs codées en dur**. Tout « potard »
(taille, délai, capacité, qualité, seuil, nombre de workers, couleur…) est un réglage, avec
sa valeur par défaut dans le code, et peut être changé dans un fichier de configuration
sans recompiler.

## Le fichier

Format **TOML** (choisi le 16/10/2026 : commentaires possibles, sections lisibles, standard
de l'écosystème Rust ; le JSON reste réservé à la frontière FFI prévue par l'architecture).

| Système | Emplacement par défaut |
|---|---|
| Linux et autres Unix | `$XDG_CONFIG_HOME/tri/config.toml` (si absolu), sinon `~/.config/tri/config.toml` |
| macOS | `~/Library/Application Support/tri/config.toml` |
| Windows | `%APPDATA%\tri\config.toml` |

Ou n'importe quel fichier avec `--config FICHIER`, pour `tri` comme pour `tri-gui`. Les
options de la ligne de commande (`--cache`, `--side`, `--workers`…) l'emportent sur le
fichier.

**Toutes les clés, leurs valeurs par défaut et leur rôle** : [`config.example.toml`](../config.example.toml)
(décrites en anglais : [`config.example.en.toml`](../config.example.en.toml), mêmes clés et
valeurs ; la fenêtre de réglages montre les descriptions dans la langue de l'interface).
Il suffit d'y copier les lignes à changer : toute clé absente garde sa valeur par défaut, et
un fichier absent équivaut aux réglages par défaut. Deux tests (moteur et interface)
vérifient que ce fichier d'exemple reste **exactement** égal aux valeurs du code : on ne
peut pas changer une valeur par défaut sans mettre à jour sa documentation.

| Section | Contenu | Lu par |
|---|---|---|
| `[preview]` | Tailles (vignette, aperçu « auto » ou fixe), règle `half_size`, seuils d'acceptation de l'aperçu boîtier | moteur |
| `[render]` | Développement LibRaw : balance des blancs, luminosité, luminosité automatique | moteur |
| `[cache]` | Dossier, qualité JPEG, taille maximale des 1:1 (éviction des moins récemment utilisés) | moteur |
| `[scheduler]` | Workers légers (« auto » = moitié des cœurs), vignettes d'abord | moteur |
| `[analysis]` | Analyses du dossier (exposition, netteté, piles, palettes) : en fond, à la demande ou retirées avec leurs outils (#564) | moteur |
| `[light]` | Mode léger (#597) : vignettes seules en fond sur le réseau ou dans les dossiers choisis, voir [light.md](light.md) | moteur |
| `[xmp]` | Convention d'un nouveau sidecar (`darktable` / `adobe`), une ou plusieurs couleurs, notes inscrites d'office dans les images (`embed`) | moteur |
| `[sidecars.<logiciel>]` | Création du sidecar manquant d'un logiciel quand on note (`auto` / `always` / `never`, `sidecars.md`) | moteur |
| `[sort]` | Ordre des couleurs pour le tri par couleur (`color_order`, `sort.md`) | moteur |
| `[places]` | Emplacements du panneau des dossiers : masquer Time Machine, motifs à exclure, volumes fixés (sans éjection), intervalle de surveillance des volumes | moteur |
| `[exposure]` | Seuils de saturation et d'ombres bouchées (IL), cases des histogrammes, taille du masque | moteur |
| `[offload]` | Déchargement des cartes : racine, vérification, fichiers déjà déchargés, historique | moteur |
| `[remote]` | Copie en local d'un serveur que le système ne sait pas monter (FTP, SFTP) : destination, profondeur, lots | moteur |
| `[i18n]` | Langue des textes : `auto` (système), `fr`, `en` (`i18n.md`) | moteur |
| `[sharpness]` | Carte de netteté : seuil, épaississement, points isolés (`sharpness.md`) | moteur |
| `[files]` | Actions sur les fichiers : autorisées ou non, paires qui suivent, corbeille ou suppression définitive, éditeur externe (`files.md`) | moteur |
| `[data]` | Dossier des données (historique des déchargements, dernier dossier ouvert) | moteur |
| `[log]` | Journal de l'application : taille, anciens fichiers gardés, trace détaillée ([log.md](log.md)) | moteur |
| `[adjust]` | Réglages de visualisation : cible de l'exposition automatique, kelvins des préréglages de balance ([adjust.md](adjust.md)) | moteur |
| `[gui]` | Thème, profils de raccourcis, délai des séquences de touches (`gg`), fenêtre, politique des rendus RAW, budget de chargement, mode concentration pour une image en argument (`image_focus`) | interface |
| `[gui.grid]` | Dimensions de la grille (dont `info_min_cell`, sous lequel les infos se masquent), vignettes en mémoire, taille des notes, marques vides dessinées (`empty_marks`), opacité d'une photo rejetée, cadre du survol | interface |
| `[gui.view]` | Attente avant un 100 % RAW, grandes textures en mémoire, pas du déplacement clavier, taille des notes | interface |
| `[gui.folders]` | Panneau des dossiers : affiché, largeur, retrait, dossiers cachés, groupes du clic droit au premier niveau | interface |
| `[gui.histogram]` | Histogramme (affiché, échelle IL / linéaire, taille du grand histogramme, IL montrés), zones (affichées, opacité), seuils des badges | interface |
| `[gui.metadata]` | Panneau des métadonnées : affiché, largeur, histogramme en grille et sa hauteur, pas des curseurs au clavier, air sous chaque groupe de réglages (`group_gap`) | interface |
| `[gui.sharpness]` | Carte de netteté affichée au démarrage, couleurs de la rotation, opacité | interface |
| `[gui.compare]` | Comparaison : images au plus, espace, cadre de l'image active | interface |
| `[gui.colors]` | Couleurs `"#rrggbb"` (accent par thème, sélection, cadre du survol, barres de progression, badge, erreurs, fond du plein écran, étoiles, drapeaux, couleurs de notation) | interface |
| `[keys]` | Raccourcis par action, qui remplacent ceux des profils (voir [gui.md](gui.md#actions-et-raccourcis-actionsrs)) | interface |

### Erreurs

Une clé inconnue dans une section (faute de frappe), une valeur du mauvais type ou hors
domaine est **signalée**, avec la ligne et, pour une faute de frappe, la clé valide la plus proche :

```
attention : configuration ~/.config/tri/config.toml : ligne 2, colonne 1
  |
2 | thumbnial = 300
  | ^^^^^^^^^
clé inconnue : « thumbnial » (vouliez-vous dire « thumbnail » ?) ; réglages par défaut utilisés
```

Les messages sont dits avec des mots de tous les jours, dans la langue de l'interface
(issue n° 353 : « expected u64 » n'aide personne) : « attendu : un nombre entier positif
ou nul (donné : -2) », « « sepia » n'est pas un choix possible : dark, light, system,
neutral », « clé donnée deux fois ». `tri::settings::readable` traduit les formes
courantes de serde / TOML (type attendu, choix inconnu, clé inconnue ou manquante, clé en
double) ; tout autre message (nos propres vérifications, syntaxe TOML) est montré tel
quel. La fenêtre de réglages montre le même message sous la valeur refusée, sans la
ligne.

Le programme démarre quand même, avec **tous** les réglages par défaut (pas un mélange : un
fichier à moitié pris en compte serait plus trompeur), **sauf les emplacements où il écrit** :
`[data] dir` et `[cache] dir`, lus chacun à part s'ils sont lisibles (retour du 06/12/2026 :
une section en double ailleurs, et journal, historique, données de tri partaient dans le
dossier de données du système, celui d'une autre configuration ; `locations`). Une faute de
frappe ne doit pas empêcher de trier ses photos. L'interface affiche « configuration invalide » en rouge dans la
barre d'état, le message complet au survol ; la ligne de commande l'écrit sur la sortie
d'erreur. Un fichier demandé avec `--config` mais introuvable est signalé de même ; un
fichier absent à l'emplacement par défaut, non.

## Fenêtre de réglages

Dans l'interface, `Ctrl+,` ouvre une fenêtre qui modifie ce fichier sans perdre ses
commentaires ni ses autres clés (voir `config_edit.md` et `gui.md`). Quelques réglages
ont leur propre éditeur : les raccourcis (`[keys]`), et `[sort] color_order` (idée de
l'utilisateur, 31/10/2026) : sous « Tri », cinq emplacements (pastilles vides) qui
reçoivent les couleurs dans l'ordre voulu ; sous « Disponibles », les couleurs restantes.
On glisse une couleur d'un côté à l'autre ou dans l'ordre, ou on clique (une disponible
s'ajoute à la fin, une triée se retire) ; la liste est écrite à chaque changement
(`SettingsWindow::color_order_editor`, pastilles aux couleurs du thème).


### Raccourcis cités dans les textes (08/11/2026)

Un commentaire de `config.example.toml` (ou un message de l'interface) ne cite jamais un
raccourci écrit en dur, qui se périme dès qu'on change `keys.toml` ou ses `[keys]`
(retour de l'utilisateur : « Maj+B » pour voir ses développements, qui n'existait plus).
Il cite l'**action**, par son identifiant entre chevrons : `<core.view.source>`. La
fenêtre de réglages, la palette et les messages concernés passent le texte par
`Keymap::with_keys`, qui met à la place les raccourcis en vigueur (« r » ; plusieurs
séparés par « / » ; le leader écrit en clair, « Ctrl+b rr »), ou « sans raccourci ».
`<leader>` seul devient le leader ; le reste (`tri-gui <image>`) ne change pas. Dans le
fichier brut, l'identifiant renvoie à la section `[keys]`. Le test
`texts_cite_actions_not_hardcoded_shortcuts` vérifie que chaque référence existe, que les
deux exemples citent les mêmes actions, et qu'il ne reste aucun raccourci à modificateur
ni touche F1 à F12 écrits en dur (sauf la syntaxe de `[keys]` entre guillemets, le
leader par défaut de `keys.toml` et les clics de souris). Les touches fixes des boîtes
(Échap, Entrée, flèches de la palette) ne sont pas des actions : elles restent écrites.

## Module `tri::settings` (moteur)

- **`EngineSettings`** : les sections du moteur (`PreviewSection`, `RenderSection`,
  `CacheSection`, `SchedulerSection`). Les sections inconnues du moteur (`[gui]`) sont
  ignorées ici, pour que la ligne de commande lise le même fichier que l'interface.
  - `preview(screen_side)` → `preview::Settings` : résout la taille « auto » (côté long de
    l'écran ; `auto_fallback` sans écran, en ligne de commande) ;
  - `scheduler(raw_previews)` → `scheduler::Config` : résout « auto » (moitié des cœurs) ;
    la politique des rendus RAW est un paramètre car elle dépend de l'usage (l'interface les
    calcule à la demande, la démo `--previews` tout en fond) ;
  - `open_cache()` : cache au dossier configuré (sinon celui du système), avec la qualité
    configurée.
- **`Auto<T>`** : `"auto"` ou un entier positif, avec un message d'erreur clair pour toute
  autre valeur (`"automatique"`, `-1`, `1.5`).
- **`load::<T>(path)`** → `Loaded { settings, path, warning }` : générique sur le type du
  fichier entier, pour que l'interface lise le même fichier avec son propre type.
- **`parse::<T>(text)`**, **`default_path()`**.

Les valeurs par défaut des sections ne sont pas recopiées : elles viennent des types du
moteur (`preview::Settings::default()`, `RenderOptions::default()`,
`cache::DEFAULT_JPEG_QUALITY`, `scheduler::Config::default()`). Une seule source.

Pourquoi des types de fichier (`PreviewSection`…) distincts des types internes
(`preview::Settings`…) : le fichier contient des valeurs à résoudre (« auto ») et des choix
de présentation (pas de `half_size`, réglé par niveau) ; le contrat du fichier est ainsi
découplé de l'API interne, dans l'esprit de la frontière JSON prévue pour la FFI.

### Réglages et cache

Chaque réglage de calcul entre dans la clé de cache **des seuls niveaux qu'il influence**
(`preview::params`) : changer `auto_bright` recalcule les rendus RAW (aperçus standard et
1:1), pas les vignettes ni les aperçus boîtier. Deux exceptions, assumées et documentées dans
le code :

- `cache.jpeg_quality` n'entre pas dans la clé : les entrées déjà écrites représentent la
  même image ; vider le cache (`tri --clear-cache`) pour les réécrire ;
- le repli `half_size` des vignettes de RAW **sans** aperçu embarqué (rare) n'y met pas le
  rendu, pour ne pas invalider toutes les vignettes à chaque réglage de rendu.

## Interface : `gui/src/settings.rs`

`AppSettings` reprend les quatre sections du moteur et y ajoute `[gui]` (`GuiSettings`,
`GridSettings`, `ViewSettings`, `Colors`). Ici, **toute** section inconnue est une erreur
(`[previw]` est signalé). `Color` se lit depuis `"#rrggbb"` ; sélection et survol absents =
couleurs du thème. Une liste de profils de raccourcis vide revient aux profils par défaut
(sinon le clavier ne ferait plus rien).

## Pas encore réglable

Mis à jour à la revue du 28/10/2026 (l'éviction du cache 1:1, `[cache] zoom_max_mb`, et
les raccourcis, `[keys]`, sont réglables depuis longtemps).

- Les priorités du scheduler (classes 0 à 5) : c'est l'algorithme, pas un potard. De même
  les poids de la recherche floue (`fuzzy`) et le nombre d'essais de verrouillage d'un
  volume à éjecter sous Windows (`places`, d'après l'exemple de Microsoft), et les essais
  de lancement d'un exécutable « occupé » (`process::spawn`, une parade à une course du
  système).
- L'intervalle de surveillance d'un programme externe qui travaille (`darktable-cli`,
  RapidRAW : 50 ms, puis 20 ms pour ses dernières lignes) : à régler seulement s'il
  pesait, ce qui n'est pas le cas.
- Le dessin de l'interface : tailles de police, marges, espacements, épaisseurs de trait
  et une partie des couleurs (fonds et textes en surimpression, histogramme, poignées du
  recadrage, icônes). Ils relèveront d'un futur système de thèmes plutôt que d'une clé
  par endroit (voir le rapport de revue du 28/10/2026).

## État d'affichage (`gui-state.toml`)

À côté du dernier dossier ouvert, dans le dossier de données, l'interface garde ce qu'on
affiche ou masque d'une touche (collimateur, carte de netteté, zones, histogramme,
panneaux, barres, avance automatique) : ces valeurs l'emportent sur la configuration à
partir du deuxième lancement. `[gui] remember_display = false` pour toujours partir de la
configuration ; effacer `gui-state.toml` pour y revenir une fois.
