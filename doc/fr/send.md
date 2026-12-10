# Module `tri::send` : plugins d'envoi

Envoyer des images quelque part : AirDrop d'abord (macOS, l'usage de l'utilisateur), puis
d'autres destinations au besoin (dossier synchronisé, KDE Connect…). Prévu « après la
V1 », avancé au 19/10/2026 pour éprouver l'architecture des plugins.

## Le trait et la liste

`Sender` : `id` (nom court), `action` (identifiant de son action), `name` (affiché),
`available` (sur cette machine), `send` (des fichiers) et `as_is` (ce qui part tel quel,
voir plus bas ; par défaut un vrai JPEG). `senders()` les liste, `sender(id)` en trouve
un.

**Un seul chemin pour tout ce qui sort** (10/12/2026) : export sur disque, AirDrop et
Photos passent par le même export (préréglages, rendu, versions, accentuation) ; un
plugin d'envoi ne fait que recevoir des fichiers prêts. Ajouter une destination, c'est
écrire un `Sender` et l'ajouter à `senders()` : son action, son bouton dans la boîte du
clic droit (tirés de la liste) et la boîte de préparation suivent ; il reste à l'ajouter
à `Action::ALL`, à `keys.toml` et aux catalogues (un test vérifie que chaque plugin a son
action). Chaque plugin est
écrit en Rust et compilé avec `tri` : traits statiques et liste, comme décidé.

Son action dans l'interface est dans l'**espace de noms des plugins** :
`plugin.<id>.send` (`plugin.airdrop.send`, `plugin.photos.send`). Elle n'a pas de touche par défaut : on la
règle dans `[keys]` ou la fenêtre de réglages. Elle a un bouton (icône de partage) dans
la boîte du clic droit, et apparaît dans l'aide, seulement là où le plugin est
disponible. Elle porte sur la sélection (ou l'image courante).

## AirDrop

La feuille de partage de macOS (`NSSharingService`, service « Envoyer par AirDrop »)
appelée depuis Rust avec `objc2-app-kit` : le système montre les appareils à portée,
l'utilisateur choisit, l'envoi se fait en fond. Interface AppKit : **fil principal
obligatoire** ; ailleurs, `send` refuse proprement (vérifié par un test, les tests
tournant dans des fils à part). Vérifié à la main le 19/10/2026 : la feuille s'ouvre,
macOS accepte les fichiers. Hors macOS : indisponible.

## Photos (10/12/2026)

Les fichiers sont confiés à l'application Photos de macOS (`open -b com.apple.Photos`),
qui les importe dans la photothèque ouverte, comme un glisser-déposer. Pas de PhotoKit
ici : il demanderait l'autorisation d'accès à la photothèque (#543, parcours de
Photos). Photos copie les fichiers dans sa photothèque (réglage par défaut « Copier les
éléments dans la photothèque ») ; s'il est décoché, Photos garde un lien vers le fichier
préparé, retiré du cache au bout de `share_keep_hours` : à laisser coché. Disponible sur
macOS quand `/System/Applications/Photos.app` existe. Les tests ne lancent jamais la
commande (aucune écriture dans la vraie photothèque) : ils vérifient la commande seule.
Bouton : deux tirages empilés (icône distincte du partage).

## Ce qui part (retour du 30/11/2026)

Un RAW envoyé tel quel était illisible à l'arrivée (un téléphone ne lit pas un RAF). Depuis
le 10/12/2026, part tel quel un fichier **déjà au format du préréglage des envois**
(`Sender::as_is(chemin, format)` : un HEIC d'iPhone quand il est en HEIC, un JPEG quand
il est en JPEG) ; un JPEG est alors converti directement (une seule compression avec perte). Avant, seuls
de **vrais fichiers JPEG** partaient tels quels. Le
reste (RAW, développement, TIFF, PNG, version montrée) est d'abord **exporté**, puis
envoyé :

- une **version** montrée : son recadrage, avec son préréglage d'export s'il en a un ;
- sinon le préréglage des envois, `[export] share_profile` (défaut : « Partage »,
  `share`, sRGB pleine taille, en **HEIC** sur macOS depuis le 10/12/2026 : ~40 % plus
  léger, encodé par le système, métadonnées gardées, voir `export.md`) ;
- rendu comme on le regarde, comme à l'export (source affichée en plein écran, rendu de
  la grille sinon).

L'export va dans `<cache>/send/<horodatage>/` ; à la fin (`poll_export`, fil principal),
les fichiers écrits partent par le plugin. Ni rapport d'export ni bulle de fin, mais une
**boîte** pendant la préparation (retour du 30/11/2026 : la tâche de fond ne disait rien à
qui ne la connaît pas) : la fenêtre du système s'ouvrira dès que c'est prêt, une roue qui tourne
et une barre de progression (une ou deux photos : la barre bouge à peine, la roue montre
que ça travaille), « Mettre en arrière-plan » (Échap aussi ; l'envoi continue, la fenêtre
AirDrop s'ouvre quand même à la fin) et « Annuler » (rien ne part). AirDrop
lisant les fichiers en fond après la main rendue, ils restent `[export]
share_keep_hours` heures (24 par défaut), retirés au prochain envoi.
