# Module `tri::gcd` — sidecars de greycard

[greycard](https://github.com/jessolmstead/greycard) (Rust, GPL-3.0, Linux / macOS /
Windows) range la retouche d'une photo dans un fichier JSON : `IMAGE.RAF.gcd`, à côté de
la photo ou dans le dossier caché `.greycard/` du même dossier. Lu dans le code de
greycard 0.13.1 (schéma 10) le 05/12/2026 (#624).

## Emplacement

`paths(image)` : les deux places (à côté, puis `.greycard/`). `find(image)` : celle qui
existe, la plus récente s'il y en a deux (à égalité, celle d'à côté), comme greycard.
Le parcours d'un dossier (`media`) lit aussi `.greycard/` ; copier, déplacer, renommer ou
mettre à la corbeille une photo emporte son `.gcd`, dans son dossier caché s'il y était
(`xmp::SidecarIndex::companions`, `files::name_in_folder`) ; la surveillance du dossier le
voit aussi (`watch`).

## Développement ou notes seules

greycard écrit un `.gcd` **dès qu'on note une photo** (bloc `meta` seul), et un export
depuis son interface peut y enregistrer l'état par défaut. `is_development(json)` ne
compte que les vraies retouches : `current` (l'état en cours de l'original) qui change
l'image, des `snapshots`, ou une version (`versions[].line`) retouchée. Ne développent rien
à eux seuls : `version`, `process`, `placed_under`, `lift`, la force du débruitage appris,
l'objectif désactivé (la règle de greycard, `is_default_edit`), et le « marqueur d'arrêt »
`"history":[{"version":10}]` des anciennes versions.

## Clé du rendu

`development_content(json)` : ce qui est développé seulement (`current` de l'original et de
chaque version), pour la clé de cache du rendu (`develop::render_stamp`) : une note posée
dans Greycard (`meta`, `meta_at`, révisions, compteurs) ou un export (`last_export`) ne le
rend pas « à refaire » (retour du 05/12/2026).

## Notes

`parse` / `read` : le bloc `meta` (`rating` 0 à 5, `flag` `"pick"` / `"reject"`, `label`
`"red"`…, une couleur). Le `.gcd` est un **format de sidecar** comme le `.rrdata`
(`sidecars::Gcd`, `[sidecars.greycard] create`) : lu comme source de notes (muet sans bloc
`meta`, `has_meta` ; une couleur seulement, comme le `.rrdata`), et **écrit** quand on note
dans `tri`, avec le XMP de la photo (`greycard:Flag` pour l'accepté / rejeté, le seul que
Greycard lise dans un XMP, `[xmp.fields] greycard`).

**Pourquoi l'écrire** (retour du 05/12/2026) : Greycard garde en mémoire les photos qu'il a
lues (sa grille ne les relit pas, ni en relisant le dossier) et ne relit pas un XMP dont il
a déjà l'empreinte (`"xmp": {file, len, hash}`). **Comment** (`write`, `apply`, recette
lue dans son code) : une nouvelle révision à la fin de `revisions` (32 chiffres
hexadécimaux uniques, la machine), `meta_at` de chaque champ changé (`"<secondes>
<révision> <empreinte de l'ancienne valeur>"`, BLAKE3 du JSON, 8 chiffres : `4` →
`e67a9c45`), `saved` + 1, et **le reste du fichier intact octet pour octet** (seules ces
valeurs sont remplacées dans le texte, `splice` ; `floors` reste en tête). Greycard ouvert
sur la photo fusionne alors note par note à son prochain enregistrement, la plus récente
gagnant ; sa grille ne la montre qu'au passage en développement. Un fichier d'une version
plus récente de Greycard (`floors` > 10) n'est pas touché.

**Greycard décide en connaissance de cause** : un `.gcd` qui porte l'empreinte du XMP
actuel a été enregistré en voyant la note de `tri` (`saw_current_xmp`) ; sa note, même
égale à celle qu'on croyait en retard, est reprise (`reconcile.md`).

## Versions de Greycard (05/12/2026)

Greycard garde dans le même `.gcd` l'original et ses **versions** (`versions[]` : un
identifiant de 16 chiffres hexadécimaux, un nom, sa propre retouche ; à ne pas confondre
avec les versions de `tri`, ses recadrages). `lines` : l'original s'il est retouché, puis
chaque version ; chacune est un développement à part (`Copy::Virtual(id)`,
`IMG@gc-<id>.RAF`), montré « Greycard · Bright » avec son nom
(`Development::version_name`, lu au parcours du dossier).

- **Rendu** : `greycard export --version-name`, qui choisit par le nom (le premier si
  deux versions le partagent) : sur la copie de travail seulement, la version reçoit un
  nom propre à elle (`select_version`), le `.gcd` de l'utilisateur n'est pas touché.
- **Export** : nommé comme Greycard nomme les siens, `photo-Bright`.
- **Notes** : partagées par l'original et ses versions, comme dans Greycard.
- **Supprimer** une version : dans Greycard (`tri` ne réécrit pas sa liste de versions,
  que Greycard fusionne entre machines) ; supprimer l'original emporte le `.gcd`.
- Une version ajoutée, retirée ou renommée dans Greycard relit les développements de la
  photo (`watch`) ; une note posée, non. La clé du rendu (`development_content`) couvre
  toutes les lignes : retoucher une version refait aussi le rendu des autres.

## Export

Un développement Greycard est exporté par Greycard (TIFF 16 bits sRGB pleine taille, puis
fini par `tri`) : voir « Par Greycard » dans `export.md`.

## Tests

`gcd.rs` : notes lues dans `meta`, vraie retouche ou non (état par défaut, marqueur, version,
instantané), les deux emplacements. `files.rs`, `watch.rs` : le `.gcd` suit sa photo, son
dossier caché surveillé. `develop.rs` : recherche de greycard, commande, copie de travail ;
rendu réel `#[ignore]` (`TRI_TEST_RAW`, greycard installé).
