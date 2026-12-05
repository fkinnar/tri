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
`"red"`…, une couleur). **`tri` n'écrit jamais dans un `.gcd`** : greycard relit le XMP à
chaque ouverture et le fait passer devant son `meta` dès que les octets du XMP ont changé
(empreinte gardée dans le `.gcd`). Les notes d'un développement Greycard sont donc celles
du XMP de la photo (`Development::notes_sidecars`), avec `greycard:Flag` pour l'accepté /
rejeté, le seul que Greycard lise dans un XMP (`[xmp.fields] greycard`, voir `xmp.md`).

Dans l'autre sens, Greycard n'écrit de XMP que sur option : **le `meta` du `.gcd` est lu
comme une source de notes**, en lecture seule (`notes::sources_of`, trouvé par l'index du
dossier sans lecture de plus, `gcd_of`), muette sans bloc `meta` (`has_meta`) ; une note
posée dans Greycard arrive dans `tri` comme celle d'un autre logiciel (fusion, conflits,
`reconcile.md`), une couleur seulement comme le `.rrdata`. Après une note posée dans `tri`,
le `.gcd` resté en retard n'est pas un désaccord (`notes::remember`).

## Tests

`gcd.rs` : notes lues dans `meta`, vraie retouche ou non (état par défaut, marqueur, version,
instantané), les deux emplacements. `files.rs`, `watch.rs` : le `.gcd` suit sa photo, son
dossier caché surveillé. `develop.rs` : recherche de greycard, commande, copie de travail ;
rendu réel `#[ignore]` (`TRI_TEST_RAW`, greycard installé).
