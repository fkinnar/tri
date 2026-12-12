# Module `tri::sidecars` — les formats de sidecars de notes

Demandé par l'utilisateur le 31/10/2026 : quand on note une image, la note doit aller
dans **tous les sidecars que l'on connaît** pour elle, chaque logiciel lisant le sien.
Noter dans `tri` suffit alors : darktable (XMP) et RapidRAW (`.rrdata`) suivent, même
sur une image jamais ouverte dans l'un d'eux. Un format = une implémentation du trait
`Format`, et la liste `formats()` (un « vecteur de trait ») : le XMP ([xmp.md](xmp.md),
lu par darktable, Lightroom, Capture One, digiKam…) et le `.rrdata` de RapidRAW
([rrdata.md](rrdata.md)), et depuis le 31/10/2026 les profils de RawTherapee (`.pp3`) et
d'ART (`.arp`), un même format `sidecars::Profile` ([pp3.md](pp3.md)), avec leurs
sections `[sidecars.rawtherapee]` et `[sidecars.art]`.

## Le trait `Format`

- `id()` : `"xmp"`, `"rrdata"` (ligne de commande) ; `engine()` : le logiciel qui le
  lit, s'il n'y en a qu'un (le XMP est partagé) ; `owns(sidecar)` : d'après le nom.
- `existing(image, index)` : le sidecar de ce format qu'a la photo, d'après
  `xmp::SidecarIndex` (une liste du dossier, aucun accès disque par image : issue n° 15) ;
  `new_path(image, convention)` : où le créer quand il manque.
- `read`, `write` (le reste du fichier gardé, voir chaque format), `create` (notes
  seules : pour le `.rrdata`, des réglages nuls, comme RapidRAW pour une image notée
  sans être développée).
- `of(sidecar)` : le format d'un sidecar d'après son nom ; `by_id(id)` : par identifiant de format (`rrdata`) ou de logiciel (`rapidraw`).

## Quand créer un sidecar manquant : `[sidecars.<logiciel>]`

Un sidecar **existant** reçoit toujours les notes. Un sidecar **manquant** est créé selon
`create` de la section du logiciel (`[sidecars.rapidraw]`, `SidecarSettings`) :

| `create` | Créé quand on note |
|---|---|
| `"auto"` (défaut) | si le logiciel est installé sur la machine, ou si le dossier contient déjà de ses sidecars |
| `"always"` | toujours |
| `"never"` | jamais : à la demande seulement (ci-dessous) |

Le XMP est toujours créé (convention `[xmp] sidecar`). `SidecarSettings::creates(installed,
in_folder)` donne les identifiants à créer ; le carnet les reçoit par
`NoteBook::set_creates` (interface : logiciels trouvés par `develop::Developers`,
`NoteBook::has_format` pour le dossier). Un utilisateur sans RapidRAW ne voit donc jamais
apparaître de `.rrdata`.

## À la demande : `NoteBook::generate`, `tri --sidecars`

Pour un logiciel qu'on n'utilise qu'à l'occasion (`create = "never"`), on génère ce
qu'il lui faut quand on en a besoin : `NoteBook::generate(images, formats, dry_run)` crée,
pour les photos qui ont des notes, les sidecars des formats demandés qu'elles n'ont pas
encore, avec leurs notes ; les développements, les images sans notes et celles déjà
pourvues sont passés (`Generated` : créés, inchangées, passées, erreurs). En ligne de
commande : `tri <dossier> --sidecars rapidraw|xmp|all [--rewrite] [--dry-run]` (`--rewrite` : les notes réécrites aussi dans les sidecars existants, le reste conservé, un fichier illisible recréé ; `Generated::rewritten`). Dans l'interface
(31/10/2026) : action `core.file.sidecars` (sans touche par défaut), icône « sidecar »
dans la boîte du clic droit d'une vignette (la sélection) et « Générer les sidecars… »
dans le menu du clic droit du dossier ouvert ; la boîte (`SidecarsDialog`) propose « tous
les logiciels » ou un format (« RapidRAW (.rrdata) », « XMP »), **les logiciels installés
seulement** (XMP toujours ; retour du 31/10/2026, comme la liste des rendus), une case « Réécrire aussi
les sidecars existants » (avec avertissement : leurs notes seulement, le reste conservé),
annonce le compte de ce qui sera créé, réécrit, laissé ou passé (simulation), puis écrit ; le bilan va dans la barre
d'état, et la politique « auto » est réappliquée (le dossier a maintenant ce format).

## Supprimer les sidecars d'un logiciel : `EngineSidecars`, `tri --remove-sidecars`

Pour un logiciel dont on ne se sert plus (#659, 05/12/2026), `EngineSidecars::find(engine,
photos)` liste ses sidecars pour les photos données, en trois groupes :

- `notes` : les sidecars de **notes seules** (`.rrdata` sans réglages, `.pp3` / `.arp`
  réduits à `[General]`) dont toutes les notes sont aussi dans le XMP de la photo : les
  supprimer ne perd rien ;
- `kept` : les sidecars de notes seules qui disent quelque chose que le XMP n'a pas (notés
  dans le logiciel, jamais relus par `tri`) : **jamais proposés** à la suppression ;
- `developments` : ses développements (`developments::of`, tels que vus au parcours du
  dossier).

`EngineSidecars::plan(developments)` donne un `files::DeletePlan` : les sidecars de notes
seules, et avec `developments` leurs fichiers aussi (clones, copies virtuelles, `.rrdata`
de RapidRAW, profil de RawTherapee / ART) ou, pour le développement principal darktable,
son XMP réécrit sans l'historique (notes gardées, `developments::Removal`). **Le XMP d'une
photo ne part jamais** (il porte les notes pour `tri` et les autres logiciels) ; darktable
n'a pas de sidecar de notes à lui. `files::delete_plan` l'exécute (à la corbeille,
annulable dans l'interface). En ligne de commande : `tri <dossier> --remove-sidecars
rapidraw|rawtherapee|art|darktable [--developments] [--dry-run]`, à la corbeille selon
`[files] trash`.

Dans l'interface : la boîte **« Purger les sidecars d'un logiciel »**
(`files::RemoveSidecars`). **Clic droit sur n'importe quel dossier** du panneau › « Purger
les sidecars d'un logiciel… », ou la palette (`core.file.sidecars_remove`, sans touche par
défaut) sur le dossier ouvert : ce dossier, « Sous-dossiers compris » coché par défaut. L'entrée du
menu est **grisée quand il n'y a rien à purger** (`sidecars::probe`, vérifié à l'ouverture
du menu : les noms de fichiers seuls, plus le début d'un XMP pour darktable, dans la limite
de `[places] read_wait_ms` ; pas su à temps, elle est proposée).
Les sidecars de tous les logiciels sont cherchés d'un coup en fond
(`EngineSidecars::find_in`, un seul parcours, progression, arrêt à la fermeture) ; sa liste
ne montre ensuite **que les logiciels qui ont des sidecars là**, le premier inactif choisi
(darktable en dernier), un autre choisi sans chercher à nouveau ; elle dit ensuite combien de sidecars de notes seules partent et
combien sont gardés, propose « Supprimer aussi ses développements » (décochée par défaut,
prévenu quand on la coche) et rappelle que le XMP ne part jamais ; à la corbeille, un pas
d'annulation.

**Quand on désactive un logiciel dans les réglages** (`[develop] <logiciel>` vidé,
`DevelopSettings::disabled_by`), la même boîte s'ouvre sur **les dossiers que tri
connaît** (l'index de « Toutes les photos », `SeenDirs::roots` : aucune recherche sur le
disque), les locaux seulement, une case « Inclure les disques réseau » ajoutant ceux des
partages (`places::on_network`) ; la boîte rappelle que les autres dossiers se purgent
par le clic droit. Sans dossier connu, un mot dans la barre d'état. **Jamais parce qu'un
logiciel est introuvable** (un logiciel n'est pas sur toutes les machines, un disque
débranché cache une AppImage).

## Proposés d'eux-mêmes : les sidecars manquants (#659)

- **À l'ouverture d'un dossier** (ses notes lues) : si des photos notées n'ont pas le
  sidecar d'un logiciel de développement **actif** dont `create` n'est pas `"never"`, la
  boîte « Générer les sidecars » s'ouvre d'elle-même (`TriApp::offer_missing_sidecars`),
  titrée « Sidecars manquants dans … », avec « Plus tard » (plus cette session) et « Ne
  plus demander pour ce dossier » (retenu dans les données du dossier, clé
  `no-sidecar-offer` de `tri::store`). `[sidecars] ask_missing = false` : jamais. Le compte
  vient de ce que le carnet de notes sait déjà (simulation de `NoteBook::generate`), sans
  lecture de plus sur le disque.
- **Quand on réactive un logiciel dans les réglages** (`[develop] <logiciel>` passé de
  `""` à Auto ou un chemin) : « <logiciel> réactivé : créer ses sidecars ? »
  (`files::CreateSidecars`) pour les photos notées des dossiers que tri connaît sur les
  disques locaux (l'index, comme pour la purge ; disques réseau sur demande) : le compte
  d'abord, puis la création, toutes deux en fond (`sidecars::generate_in`, progression),
  le bilan dans la barre d'état. darktable n'a pas de sidecar à lui : rien à proposer.

## Un `.rrdata` sans réglages n'est pas un développement

RapidRAW écrit un `IMG.RAF.rrdata` dès qu'on note une image, avec des réglages nuls ou
réduits à son marqueur `baselineExposure` ; `tri` en crée de même. Ce fichier n'est qu'un
sidecar de notes : `rrdata::is_development` (des réglages autres que vides) décide, et
`developments::find` ne fait un développement `IMG@rr.RAF` que d'un `.rrdata` qui
développe (une copie virtuelle en est toujours un). Pas de pile « 1 dév. » pour une photo
seulement notée.

## Dans le carnet (`notes.md`)

Une photo a **plusieurs sidecars** (`Entry::sidecars`, le plus récent en tête : lu ; tous
écrits) ; un développement n'a que le sien. `edit` écrit les existants puis crée les
manquants des formats actifs ; l'annulation (`write_only`) n'écrit que les existants.

**Logiciel absent ou désactivé** (12/12/2026, retour de l'utilisateur : Greycard
désinstallé, son `.gcd` entrait encore en désaccord avec le XMP) : ses sidecars propres ne
comptent plus, ni lus ni écrits (`sidecars::set_inactive`, `note_formats` ;
`notes::notes_sidecars`). Le XMP compte toujours. L'interface les pose dès qu'elle connaît
les logiciels (`TriApp::sync_inactive_engines`) et relit le dossier s'il le faut ; la ligne
de commande avant de lire des notes (`note_engines`). Réinstallé ou réactivé, il compte de
nouveau. Ses développements sont déjà masqués de la grille ; l'un d'eux choisi comme
couverture cède la place à la couverture par défaut (`TriApp::photo_cover_level`), le
choix restant retenu pour son retour.

## Tests

`sidecars.rs` : format d'après le nom, politique de création selon le réglage, les
logiciels installés et le dossier ; les sidecars d'un logiciel triés (notes seules, gardés
parce qu'ils disent plus que le XMP, développements) et leur suppression prévue, jamais le
XMP. `notes.rs` : noter une photo écrit son XMP **et** son
`.rrdata` ; un `.rrdata` manquant est créé quand la politique le dit, pas sinon ;
`generate` crée les manquants des photos notées seulement, simulation comprise.
`developments.rs` / `media.rs` : un `.rrdata` sans réglages ne fait pas de développement.
