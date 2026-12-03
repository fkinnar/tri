# Module `tri::send` : plugins d'envoi

Envoyer des images quelque part : AirDrop d'abord (macOS, l'usage de l'utilisateur), puis
d'autres destinations au besoin (dossier synchronisé, KDE Connect…). Prévu « après la
V1 », avancé au 19/10/2026 pour éprouver l'architecture des plugins.

## Le trait et la liste

`Sender` : `id` (nom court), `name` (affiché), `available` (sur cette machine), `send`
(des fichiers). `senders()` les liste, `sender(id)` en trouve un. Chaque plugin est
écrit en Rust et compilé avec `tri` : traits statiques et liste, comme décidé.

Son action dans l'interface est dans l'**espace de noms des plugins** :
`plugin.<id>.send` (`plugin.airdrop.send`). Elle n'a pas de touche par défaut : on la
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

## Ce qui part (retour du 30/11/2026)

Un RAW envoyé tel quel était illisible à l'arrivée (un téléphone ne lit pas un RAF). Seuls
de **vrais fichiers JPEG** partent tels quels (`sendable_as_is` dans l'interface). Le
reste (RAW, développement, TIFF, PNG, version montrée) est d'abord **exporté**, puis
envoyé :

- une **version** montrée : son recadrage, avec son préréglage d'export s'il en a un ;
- sinon le préréglage des envois, `[export] share_profile` (défaut : « Partage »,
  `share`, JPEG sRGB pleine taille, ce que lit tout téléphone) ;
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
