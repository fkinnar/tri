# Catalogue du moteur et de la ligne de commande — français (langue de référence).
# Chaque identifiant doit exister aussi dans en.ftl (vérifié par les tests).

images-count = { $n ->
    [one] { $n } image
   *[other] { $n } images
}

# Messages généraux
warning-prefix = attention : { $message }
instance-shared = un autre tri utilise déjà le dossier de données { $dir } : réglages, index et état de la fenêtre sont partagés, et le dernier qui enregistre l'emporte. Pour un essai à part, lancez tri avec --config vers un fichier qui pose son propre [data] dir.

## Métadonnées

metadata-unreadable = fichier illisible : { $error }
metadata-camera = Appareil
metadata-lens = Objectif
metadata-exposure = Exposition
metadata-bias = Correction
metadata-bias-value = { $value } IL
metadata-mode = Mode
metadata-focal = Focale
metadata-focal-equivalent = éq. 24 × 36 : { $equivalent } mm
metadata-focal-value = { $focal } mm
metadata-flash = Flash
metadata-flash-fired = déclenché
metadata-flash-not-fired = non déclenché
metadata-date = Date
metadata-date-value = { $day }/{ $month }/{ $year } à { $time }
metadata-dimensions = Dimensions
metadata-dimensions-value = { $width } × { $height }
metadata-dimensions-note = { $mpx } Mpx
metadata-file = Fichier
metadata-iptc-creator = Auteur
metadata-iptc-copyright = Copyright
metadata-iptc-usage-terms = Conditions
metadata-iptc-web-statement = Adresse des conditions
metadata-iptc-credit = Crédit
metadata-iptc-title = Titre
metadata-iptc-caption = Légende
metadata-iptc-city = Ville
metadata-iptc-state = Région
metadata-iptc-country = Pays
metadata-size-kb = { $size } ko
metadata-size-mb = { $size } Mo
program-manual = Manuel
program-normal = Programme
program-aperture = Priorité ouverture
program-shutter = Priorité vitesse
program-creative = Créatif (profondeur de champ)
program-action = Action (vitesse rapide)
program-portrait = Portrait
program-landscape = Paysage

## Erreurs

raw-init-failed = libraw_init a échoué
raw-invalid-path = chemin non transmissible à LibRaw : { $path }
raw-libraw-error = LibRaw erreur { $code } : { $message }
raw-cancelled = traitement LibRaw annulé
raw-empty-image = LibRaw a renvoyé une image nulle sans code d'erreur
raw-no-mosaic = RAW sans mosaïque de filtres couleur (DNG linéaire, Foveon)
raw-unsupported-image = image non gérée (type { $kind }, { $colors } canaux, { $bits } bits)
flat-read-failed = lecture impossible : { $error }
flat-decode-failed = décodage impossible : { $error }
flat-heif-not-compiled = HEIF non pris en charge (compilé sans « heif »)
flat-heif-failed = décodage HEIF impossible : { $error }
flat-heif-layout = libheif n'a pas renvoyé de RGB 8 bits
files-invalid-name = nom invalide : « { $name } »
files-exists = { $path } existe déjà
files-trash-failed = mise à la corbeille impossible : { $error }
files-launch-failed = lancement de « { $program } » impossible : { $error }
files-not-a-directory = { $path } n'est pas un dossier
files-same-folder = les images sont déjà dans { $path }
files-mismatch = copie de { $path } différente de l'original (rien n'a été gardé)
files-into-itself = impossible de mettre { $path } dans lui-même
files-changed = { $path } a changé entre-temps : rien n'a été fait
files-not-in-trash = { $path } n'est plus dans la corbeille
history-notes-changed = { $name } : notes modifiées ailleurs depuis (rien n'a été changé)
history-missing = { $name } est introuvable (déplacé ou supprimé ailleurs)
history-modified = { $name } a été modifié ailleurs depuis (rien n'a été changé)
history-nothing = rien à annuler
history-trash-one = { $name } mis à la corbeille
history-create-dir = dossier { $name } créé
history-adjust = réglages : { $name }
history-adjust-many = réglages de { $n } images
history-version-created = version « { $version } » créée : { $name }
history-version-changed = version « { $version } » modifiée : { $name }
history-version-deleted = version « { $version } » supprimée : { $name }
history-version-default = version par défaut « { $version } » : { $name }
history-version-default-none = aucune version par défaut : { $name }
history-stars = { $n ->
    [0] 0 étoile
    [one] 1 étoile
   *[other] { $n } étoiles
}
history-accepted = acceptée
history-rejected = rejetée
history-no-flag = sans drapeau
history-color-added = { $color }
history-color-removed = sans { $color }
history-red = rouge
history-yellow = jaune
history-green = vert
history-blue = bleu
history-purple = violet
history-notes-one = { $what } : { $name }
history-notes-many = { $what } : { $n } images
history-rename = { $from } renommé en { $to }
naming-help = { $field ->
    [date] Date de prise de vue : 2026-11-14 · noms et dossiers
    [time] Heure de prise de vue : 153012 · noms et dossiers
    [name] Nom d'origine, sans extension : DSCF8158 · noms et dossiers
    [n] Compteur, dans l'ordre de la grille ; { "{" }n:3{ "}" } = 001 · noms seulement (renommage par lot, noms d'export)
    [folder] Nom du dossier, en entier : 2026-11-14_Bleu_Jaune · noms et dossiers
    [folder_short] Nom du dossier sans la date en tête : 2026-11-14_Bleu_Jaune donne Bleu_Jaune · noms et dossiers
    [camera] Modèle de l'appareil : X-T4 · noms et dossiers
   *[source] Dossier de chaque image, en entier : { "{" }source{ "}" }/export · dossiers d'export seulement
}
naming-unclosed = accolade { "{" } jamais fermée
naming-not-here = { "{" }{ $field }{ "}" } n'a pas de sens ici
naming-unknown = champ inconnu : { "{" }{ $field }{ "}" } (champs : { $fields })
naming-width = largeur invalide : { "{" }{ $field }{ "}" } (seul le compteur en a une : { "{" }n:3{ "}" } = 001)
naming-missing = pas de { $field ->
    [date] date de prise de vue
    [time] heure de prise de vue
    [camera] appareil connu
   *[other] { $field }
}
batch-rename-invalid = nom invalide
batch-rename-taken = « { $name } » existe déjà
batch-rename-twice = même nom qu'une autre photo
history-rename-many = { $n } photos renommées
history-reset = Réinitialisation de « { $name } »
history-copy-dir = dossier { $name } copié vers { $dest }
history-move-dir = dossier { $name } déplacé vers { $dest }
history-copy-dirs = { $n } dossiers copiés vers { $dest }
history-move-dirs = { $n } dossiers déplacés vers { $dest }
history-copy = { $n ->
    [one] 1 image copiée vers { $dest }
   *[other] { $n } images copiées vers { $dest }
}
history-move = { $n ->
    [one] 1 image déplacée vers { $dest }
   *[other] { $n } images déplacées vers { $dest }
}
history-trash = { $n ->
    [one] 1 fichier mis à la corbeille
   *[other] { $n } fichiers mis à la corbeille
}
history-developments = { $n ->
    [one] 1 développement supprimé
   *[other] { $n } développements supprimés
}
config-invalid-toml = valeur TOML invalide : { $value }
config-not-a-section = « { $section } » n'est pas une section
preview-io = accès fichier impossible : { $error }
preview-no-embedded = pas d'aperçu embarqué exploitable
preview-cancelled = calcul annulé
scheduler-panic = erreur interne pendant le calcul : { $message }
preview-not-an-image = ce niveau n'est pas une image
exposure-unreadable = données d'exposition illisibles
cache-no-user-dir = dossier de cache utilisateur introuvable
xmp-io = sidecar XMP : { $error }
xmp-malformed = sidecar XMP mal formé (non modifié) : { $error }
xmp-no-description = sidecar XMP sans rdf:Description (non modifié)
notes-conflict = notes en désaccord entre ses sources (sidecars, image) : à trancher d'abord
embed-unsupported = ce format d'image ne porte pas de notes (JPEG, PNG, WebP, TIFF, HEIC seulement)
embed-io = notes dans l'image : { $error }
strip-unreadable = fichier illisible : métadonnées non retirées
strip-unsupported = format non pris en charge : métadonnées non retirées (JPEG, PNG ou TIFF seulement)
embed-write-failed = écriture des notes dans l'image impossible ({ $error }) ; une copie complète est gardée à côté : { $copy }
embed-verify-failed = notes relues dans l'image différentes de celles écrites
embed-malformed = image mal formée, laissée telle quelle
embed-malformed-detail = image mal formée, laissée telle quelle : { $error }
embed-bigtiff = TIFF de plus de 4 Go (BigTIFF) : notes non inscrites
embed-too-large = notes trop volumineuses pour l'en-tête de l'image
embed-compressed = XMP compressé dans le PNG : notes non inscrites (rien ne serait gardé)
embed-heif-sequence = HEIF animé ou séquence d'images : notes non inscrites
embed-xmp-not-utf8 = XMP de l'image illisible (pas en UTF-8), laissé tel quel
settings-auto-or-integer = "auto" ou un entier positif
offload-no-data-dir = dossier de données introuvable (HOME absent)
offload-unnamed-file = fichier sans nom
offload-verify-failed = la copie relue diffère de l'original (support défectueux ?)
offload-copy-missing = copie absente ou différente : conservé
offload-backup-missing = dossier de sauvegarde introuvable : { $path } (partage non monté ?)
offload-backup-same = la sauvegarde ne peut pas être le dossier de destination
offload-backup-failed = sauvegarde : { $error }
offload-backup-not-done = pas de sauvegarde : conservé
places-home = Dossier personnel
places-desktop = Bureau
places-documents = Documents
places-downloads = Téléchargements
places-pictures = Images
places-icloud = iCloud Drive
places-root = Racine (/)
places-device = Support de { $size } Go
places-mount-unsupported = monter un support n'est possible que sous Linux et macOS
servers-unreachable = partage injoignable : { $error }
servers-tool-missing = outil du système introuvable : { $error }
servers-keyring-unavailable = aucun trousseau du bureau ne répond (Secret Service) : { $error }
servers-keyring-none = aucun trousseau par défaut dans le bureau
servers-keyring-dismissed = trousseau du bureau resté verrouillé
servers-refused = le système a refusé la connexion : { $error }
remote-unsupported = pas de copie en local depuis un serveur { $protocol }
remote-cancelled = copie annulée
remote-failed = échec de la copie : { $error }
servers-unsupported = { $system } ne sait pas monter un serveur { $protocol }
servers-no-listing = { $system } ne sait pas lister les partages d'un serveur { $protocol } : tapez le nom du partage
servers-not-found = connecté, mais « { $name } » n'apparaît pas parmi les partages montés
servers-login-needed = le serveur demande un compte
servers-login-refused = utilisateur ou mot de passe refusé
servers-host-unreachable = serveur injoignable : vérifiez son nom, qu'il est allumé et sur le même réseau
servers-share-missing = ce partage n'existe pas sur le serveur : tapez le nom du serveur seul pour voir ses partages
servers-other-account = Windows est déjà connecté à ce serveur sous un autre compte : déconnectez-le d'abord (net use)
servers-question = le serveur pose une question : { $question } ; connectez-vous une première fois depuis le gestionnaire de fichiers
remote-missing = dossier introuvable ou refusé sur le serveur
remote-sftp-keys = SFTP : connexion par clé SSH seulement (ssh-copy-id, ou une clé dans ~/.ssh)
remote-sftp-host-key = SFTP : serveur inconnu ; connectez-vous une première fois par ssh pour accepter sa clé
settings-defaults-used = { $warning } ; réglages par défaut utilisés
settings-defaults-but-dirs = { $warning } ; réglages par défaut utilisés, sauf les dossiers des données et du cache
settings-file-error = configuration { $path } : { $error }
settings-error-at = ligne { $line }, colonne { $column }
settings-error-expected = attendu : { $expected } (donné : { $given })
settings-error-choice = « { $value } » n'est pas un choix possible : { $choices }
settings-error-unknown = clé inconnue : « { $name } »
settings-error-unknown-near = clé inconnue : « { $name } » (vouliez-vous dire « { $closest } » ?)
settings-error-missing = clé manquante : « { $name } »
settings-error-duplicate = clé donnée deux fois
settings-kind-unsigned = un nombre entier positif ou nul
settings-kind-integer = un nombre entier
settings-kind-number = un nombre
settings-kind-boolean = true ou false
settings-kind-text = un texte entre guillemets
settings-kind-list = une liste entre crochets [ ]
settings-kind-section = une section

## Ligne de commande

cli-unknown-convention = convention inconnue : { $value } (darktable ou adobe)
cli-adjust-not-an-image = pas une image : { $path }
cli-adjust-report = { $image } : exposition { $exposure } IL (correction { $correction }, créatif { $creative }), balance { $kelvin } K, teinte { $tint }, N&B { $mixer } → { $out }
cli-unknown-option = option inconnue : { $option }
cli-extra-argument = argument en trop : { $argument }
cli-cache = cache : { $path }
cli-cache-level = { $entries } entrées  { $mib } Mio  (moyenne { $average } Kio)
cli-previews-start = { $n } images ({ $raws } RAW), vignettes { $thumbnail } px, aperçus { $standard } px, { $workers } workers légers + 1 lourd, { $order ->
    [thumbnails] vignettes d'abord
   *[mixed] mélangé
}
cli-previews-progress = vignettes { $thumbnails }   rendu boîtier { $embedded }   histogrammes { $histograms }   aperçus { $previews } { $percent } %   { $seconds } s
cli-thumbnails-done = vignettes terminées en { $time }
cli-embedded-done = aperçus boîtier terminés en { $time } (tout le dossier consultable)
cli-all-done = terminé en { $time } ({ $ms } ms par image en moyenne)
cli-failure = échec : { $error }
cli-trimmed = limite des 1:1 : { $n } entrées anciennes supprimées ({ $mb } Mo)
cli-offload-plan = { $card } : { $n } images ({ $known } déjà déchargées), { $ignored } autres fichiers ignorés, { $mb } Mo à copier
cli-nothing-to-copy = rien à copier
cli-destination = destination : { $path }
cli-offload-backup = sauvegarde : { $path }
cli-offload-backed-up = sauvegardés : { $n }
cli-offload-backup-progress = Sauvegarde : { $done } / { $total } fichiers
cli-already-there = { $n } images déjà dans la destination (ignorées si identiques)
cli-to-copy = à copier
cli-offload-session = séance { $day } : { $n } images
cli-offload-no-session = pas de séance « { $day } » sur la carte (jour AAAA-MM-JJ, ou AAAA-MM-JJ_HHMM quand le jour en a plusieurs)
cli-offload-forgot = { $n ->
    [0] rien à oublier : aucune image de la carte dans l'historique
    [one] { $n } image de la carte oubliée de l'historique
   *[other] { $n } images de la carte oubliées de l'historique
}
cli-offload-progress = { $done }/{ $total } fichiers   { $mb }/{ $total_mb } Mo
cli-rate-bad-stars = nombre d'étoiles invalide : { $value } (0 à 5)
cli-rate-bad-color = couleur inconnue : { $value } (red, yellow, green, blue, purple ou none)
cli-rate-bad-flag = drapeau inconnu : { $value } (accept, reject ou none)
cli-rate-one-color = une seule couleur par photo : plusieurs couleurs demandent [xmp] multiple_colors = true
cli-rate-mixed-colors = { $value } : soit des couleurs qui remplacent (red,blue), soit des ajouts et retraits (+blue,-red), pas les deux
cli-rate-not-an-image = pas une image
cli-rate-written = { $mode ->
    [dry-run] à noter
   *[write] noté
}
cli-rate-summary = { $rated } images { $mode ->
    [dry-run] à noter
   *[write] notées
}, { $unchanged } inchangées, { $errors } erreurs
cli-rate-some-failed = certaines images n'ont pas été notées
cli-error = erreur
cli-offload-out-of-space = plus de place dans { $path } : { $left } fichiers restent à copier ({ $mb } Mo, { $free } Mo libres) ; arrêt, ils restent sur la carte
cli-offload-stopped-full = déchargement arrêté : destination pleine
cli-offload-done = { $verified ->
    [yes] { $copied } copiés et vérifiés
   *[no] { $copied } copiés
}, { $skipped } ignorés, { $left } laissés sur la carte, { $errors } erreurs, en { $time }
cli-deleted = { $n } fichiers supprimés de la carte
cli-not-deleted = non supprimé
cli-offload-nothing-deleted = déchargement arrêté : rien n'est supprimé de la carte
cli-ejected = carte éjectée
cli-eject-failed = éjection impossible : { $error }
eject-not-a-drive = { $path } : pas une lettre de lecteur
eject-busy = volume en cours d'utilisation (fichier ouvert ?) : { $error }
cli-some-not-copied = certains fichiers n'ont pas été copiés
cli-exposure-header = fichier	source	marge (IL)	saturés	bouchés	durée
cli-exposure-raw-source = RAW { $bits } bits, noir { $black }, blanc { $white }
cli-error-detail = erreur : { $error }
cli-xmp-written = { $mode ->
    [dry-run] à écrire
   *[write] écrit
}
cli-xmp-conflict = conflit	{ $image } : notes différentes de l'image qui partage le même sidecar, ignorée
cli-xmp-summary = { $n } images : { $written } sidecars { $mode ->
    [dry-run] à écrire
   *[write] écrits
}, { $unchanged } inchangées, { $conflicts } conflits, { $errors } erreurs
cli-xmp-some-failed = certains sidecars n'ont pas pu être convertis
cli-unknown-sidecar = format de sidecar inconnu : { $value } (rapidraw, xmp ou all)
cli-sidecar-rewritten = { $mode ->
    [dry-run] à réécrire
   *[write] réécrit
}
cli-sidecars-summary = { $n } images : { $created } sidecars { $mode ->
    [dry-run] à créer
   *[write] créés
}, { $rewritten } { $mode ->
    [dry-run] à réécrire
   *[write] réécrits
}, { $unchanged } laissées (déjà pourvues), { $skipped } passées (sans notes, ou développements), { $errors } erreurs
cli-unknown-software = logiciel inconnu : { $value } (rapidraw, rawtherapee, art ou darktable)
cli-sidecar-removed = { $mode ->
    [dry-run] à supprimer
   *[write] supprimé
}
cli-sidecar-stripped = { $mode ->
    [dry-run] à réécrire sans le développement
   *[write] réécrit sans le développement
}
cli-sidecar-kept = gardé (des notes absentes du XMP)
cli-remove-sidecars-summary = { $removed } sidecars { $mode ->
    [dry-run] à supprimer ou réécrire
   *[write] supprimés ou réécrits
}, { $kept } gardés (des notes absentes du XMP), { $developments } développements laissés (--developments pour les supprimer aussi)
cli-embed-written = { $mode ->
    [dry-run] à inscrire
   *[write] inscrites
}
cli-embed-summary = { $n } images : notes { $mode ->
    [dry-run] à inscrire dans { $written }
   *[write] inscrites dans { $written }
}, { $unchanged } inchangées, { $skipped } passées (RAW et autres formats), { $errors } erreurs
cli-embed-some-failed = certaines images n'ont pas pu recevoir leurs notes
cli-import-written = { $mode ->
    [dry-run] à relire
   *[write] relues
}
cli-import-summary = { $n } images : notes { $mode ->
    [dry-run] à relire depuis { $written }
   *[write] relues depuis { $written }
}, { $unchanged } inchangées (sans notes inscrites, ou les mêmes), { $skipped } passées (RAW et autres formats), { $errors } erreurs
cli-import-some-failed = les notes de certaines images n'ont pas pu être relues
cli-merged = fusionnées
cli-conflict = conflit
cli-conflict-before = avant
cli-conflicts-summary = { $n } images, { $conflicts } en conflit
cli-field-stars = étoiles
cli-field-flag = drapeau
cli-field-colors = couleurs
cli-flag-accepted = acceptée
cli-flag-rejected = rejetée
cli-rename-shared-copy = (copie : partagé)
cli-delete-trash = corbeille :
cli-delete-permanent = supprimé :
cli-delete-kept = gardé (partagé) :
cli-delete-stripped = développement darktable retiré de :
cli-dry-run = (--dry-run : rien n'a été modifié)
cli-export-unknown-profile = préréglage d'export inconnu : { $profile } (préréglages : { $known })
cli-export-plan = export « { $profile } » ({ $summary }) vers { $dest } :
cli-export-libraw = Darktable absent (ou --libraw) : rendu de base par LibRaw
cli-export-as-is-raw = le préréglage « { $profile } » ne s'applique qu'aux images déjà développées (applies_to) : un RAW n'a pas d'espace couleur, son rendu doit en recevoir un (autre préréglage, ou --embedded pour son rendu boîtier)
cli-export-raw-only = le préréglage « { $profile } » ne s'applique qu'au rendu d'un RAW (applies_to)
cli-export-passthrough = dont { $n } sans recompression
cli-export-done = { $n ->
    [one] 1 fichier écrit
   *[other] { $n } fichiers écrits
}
cli-export-failed = { $failed } images sans fichier écrit (illisibles par Darktable ?)
cli-iptc-done = { $n ->
    [0] aucune image changée (sur { $total })
    [one] 1 image sur { $total } a reçu les métadonnées
   *[other] { $n } images sur { $total } ont reçu les métadonnées
}
cli-iptc-unknown = jeu de métadonnées inconnu : « { $id } » ([iptc.sets.<id>])
cli-iptc-empty = le jeu « { $id } » est vide : remplissez-le dans [iptc.sets.{ $id }]
cli-some-not-done = { $n } images non traitées
cli-groups-header = image	suivante	distance	écart (s)	avec la pause
cli-groups-summary = { $n } images, { $groups } groupes au seuil { $threshold } ({ $ms } ms par empreinte)
cli-cache-cleared = cache vidé ({ $level })
cli-cache-here = cache et données de tri gardés dans { $place }
cli-cache-released = cache et données de tri retirés de { $place }
cli-cache-moved = { $n } entrées déplacées
cli-reset-cache = cache : { $n } entrées
cli-reset-data = données de tri : { $n } fichiers
cli-reset-notes = notes remises à zéro : { $n } images
cli-reset-versions = versions retirées : { $n }
cli-reset-conflicts = { $n } images en conflit de notes, laissées
cli-cache-move-failed = déplacement du cache impossible : { $error }
cli-cache-all = tout
cli-cache-folder-cleared = cache de { $folder } vidé ({ $level }) : { $entries } entrées, { $mib } Mio libérés
cli-group = GROUPE { $index } ({ $n } images)

## Netteté (ligne de commande)

cli-sharpness-header = fichier	score	× dossier	× voisines	× pile	jugement	durée
cli-sharpness-blurry = FLOUE
cli-sharpness-summary = { $n } images, médiane { $median } : { $blurry } floues (sous { $ratio } × la médiane du dossier, ou { $neighbour_ratio } × celle des { $neighbours } voisines de chaque côté)

## Superpositions
overlay-thirds = Tiers
overlay-golden = Nombre d'or
overlay-spiral = Spirale d'or
overlay-diagonals = Diagonales
overlay-bad-color = couleur « { $color } » : attendu "#rrggbb"
overlay-bad-ratio = format « { $ratio } » : attendu largeur:hauteur, par exemple "4:5"
overlay-bad-image = logo { $path } illisible : { $error }

## Envoi (plugins)
send-nothing = rien à envoyer
send-main-thread = envoi impossible hors du fil principal de l'interface
send-unavailable = { $name } n'est pas disponible sur cette machine
send-refused = { $name } refuse ces fichiers

## Rendu par un logiciel de développement
develop-none = pas de développement pour cette image
develop-unknown-engine = logiciel de développement inconnu : « { $value } » (auto, darktable, rapidraw, rawtherapee, art)
develop-unavailable = { $engine } introuvable (réglage [develop] { $id })
develop-rapidraw-open = interface ouverte : l'export en ligne de commande ne tourne pas en même temps, fermez-la puis recommencez
develop-greycard-no-version = cette version n'est plus dans le .gcd (retirée dans Greycard ?)
develop-rapidraw-black = image toute noire : l'interface de RapidRAW est sans doute ouverte, fermez-la puis recommencez
develop-killed = arrêté par le système, sans doute faute de mémoire : fermez d'autres programmes puis recommencez
develop-failed = { $engine } : { $error }
develop-darktable-unknown-modules = ce développement utilise des modules que ce darktable ({ $version }) ne connaît pas : { $modules }. Il a été fait avec un darktable plus récent ; installez une version à jour (Flatpak, AppImage) ou indiquez-la dans les réglages (Développement).
export-no-profile = pas de développement à appliquer (pas de profil, ou un profil qui ne porte que des notes)
export-bad-bits = préréglage d'export « { $profile } » : { $bits } bits impossible en { $format }
export-bad-quality = préréglage d'export « { $profile } » : qualité { $quality } hors de 1 à 100
export-format-unavailable = préréglage d'export « { $profile } » : le format { $format } n'est pas disponible sur cette machine (HEIC : macOS seulement)
export-heic-failed = conversion en HEIC impossible : { $reason }
export-bad-color = préréglage d'export « { $profile } » : espace couleur inconnu « { $value } »
export-bad-intent = préréglage d'export « { $profile } » : intention de rendu inconnue « { $value } »
export-needs-16-bits = préréglage d'export « { $profile } » : « { $color } » demande 16 bits ou plus (en 8 bits, les dégradés se cassent), donc TIFF ou PNG en 16 bits
export-libraw-color = préréglage d'export « { $profile } » : l'espace « { $color } » demande Darktable (sans Darktable : sRGB, Adobe RGB, ProPhoto, Rec709, Rec2020)
export-libraw-bits = préréglage d'export « { $profile } » : le TIFF 32 bits demande Darktable
preset-bad-ratio = préréglage « { $preset } » : rapport inconnu « { $value } » (free, original, ou l:h comme 9:16)
export-bad-icc = profil couleur de l'image illisible : conversion impossible (« JPEG tel quel » la garde telle quelle)
export-version-empty = Darktable n'a rien rendu pour cette version

# Recherche d'une mise à jour (src/update.rs)
update-no-curl = curl introuvable ({ $error }) : il fait la requête
update-request-failed = recherche impossible : { $error }
update-bad-answer = réponse illisible : { $error }
cli-update-available = Nouvelle version : { $version }
   { $url }
cli-update-latest = Vous avez la dernière version ({ $version }).
update-build = Build personnel ({ $commit }) : pas une version distribuée.
update-nightly = Build de nuit ({ $commit }) : pas une version publiée.
update-nightly-behind = { $count ->
    [one] La branche main a 1 commit de plus : il sera dans le prochain build de nuit.
   *[other] La branche main a { $count } commits de plus : ils seront dans le prochain build de nuit.
}
update-build-current = À jour avec la branche main.
update-build-behind = { $count ->
    [one] La branche main a 1 commit de plus : git pull, puis recompiler.
   *[other] La branche main a { $count } commits de plus : git pull, puis recompiler.
}
update-build-unknown = Impossible de comparer avec la branche main (commit inconnu, ou pas encore poussé).
update-nothing-published = rien de publié pour ce système

## Aide de la ligne de commande (src/commands.rs, issue n° 441)
cli-usage-title = usage :
cli-usage-more = tri --help : chaque commande expliquée, avec ses options et un exemple ; option commune : --config <fichier>
cli-help-intro = tri — visionneuse RAW pour le tri. Sans option : l'interface. En ligne de commande :
cli-help-example = exemple :
cli-help-common = option commune :
cli-theme-folder = Dossier et aperçus
cli-theme-notes = Notes
cli-theme-files = Fichiers
cli-theme-export = Export
cli-theme-offload = Déchargement
cli-theme-analysis = Analyses
cli-theme-cache = Cache et données
cli-theme-other = Divers
cli-ph-what = quoi
cli-ph-day = jour (AAAA-MM-JJ)
cli-ph-folder = dossier
cli-ph-template = gabarit
cli-ph-image = image
cli-ph-images = images
cli-ph-name = nom
cli-ph-card = carte
cli-ph-root = racine
cli-ph-preset = préréglage
cli-ph-set = jeu
cli-ph-reference = référence
cli-ph-level = niveau
cli-ph-file = fichier
cli-ph-destination = destination
cli-cmd-list = Liste les images du dossier, par nature.
cli-cmd-previews = Calcule en fond vignettes, aperçus et analyses du dossier, avec la progression.
cli-cmd-convert-xmp = Recopie les notes dans les sidecars de l'autre convention (darktable : IMAGE.RAF.xmp, Adobe : IMAGE.xmp).
cli-cmd-sidecars = Crée les sidecars manquants des photos notées, pour un logiciel qu'on n'utilise qu'à l'occasion.
cli-cmd-remove-sidecars = Supprime les sidecars d'un logiciel dont on ne se sert plus : ceux de notes seules, ses développements avec --developments ; jamais le XMP.
cli-cmd-embed-notes = Inscrit les notes dans les images elles-mêmes (JPEG, PNG, WebP, TIFF, HEIC ; les RAW sont passés).
cli-cmd-import-notes = Recopie dans les sidecars les notes inscrites dans les images (changées dans un autre logiciel).
cli-cmd-conflicts = Liste les images dont les sources de notes se contredisent, et les fusions faites.
cli-cmd-rename = Renomme l'image (extension gardée), sa paire RAW+JPEG et ses sidecars.
cli-cmd-delete = Met les images, leurs paires et leurs sidecars à la corbeille.
cli-cmd-copy = Copie ou déplace les images (ou un dossier entier), leurs paires et leurs sidecars ; copies vérifiées.
cli-cmd-reveal = Montre l'image dans le gestionnaire de fichiers.
cli-cmd-edit = Ouvre les images dans l'éditeur externe ([files] editor).
cli-cmd-export = Exporte les images avec un préréglage d'export (darktable s'il est installé, sinon LibRaw).
cli-cmd-iptc = Pose les métadonnées de création d'un jeu ([iptc.sets.<id>] : auteur, copyright…) : un RAW dans son sidecar, un JPEG ou un TIFF dans le fichier, sans recompression.
cli-cmd-adjust = Harmonise l'exposition et la balance des images sur la première (la référence) et écrit le résultat.
cli-cmd-offload = Décharge une carte : copie vérifiée des nouvelles images vers le dossier de la séance.
cli-cmd-exposure = Exposition de chaque image : marge avant saturation, pixels saturés et bouchés.
cli-cmd-metadata = Métadonnées de prise de vue de chaque image.
cli-cmd-sharpness = Score de netteté de chaque image, et les floues.
cli-cmd-groups = Regroupe les images semblables en piles.
cli-cmd-compute = Calcule seulement ce qui est choisi pour le dossier, en cache comme dans l'interface : previews (vignettes et aperçus boîtier), raw (rendus RAW), exposure (histogrammes), sharpness (netteté), signatures (empreintes des piles), colours-camera, colours-raw, colours-darktable, colours-rapidraw, colours-rawtherapee, colours-art.
cli-opt-recreate = refait même ce qui est déjà en cache
cli-compute-summary = { $kind } : { $computed } calculées, { $cached } déjà en cache, { $failed } en échec ({ $seconds } s)
cli-compute-bad-kind = calcul inconnu : « { $kind } » (previews, raw, exposure, sharpness, signatures, colours-camera, colours-raw, colours-darktable…)
cli-cmd-colours = Palette de couleurs de chaque image (couleurs principales et leur part).
cli-opt-source = source de la palette : camera (JPEG boîtier, défaut), raw (données brutes de LibRaw), darktable, rapidraw, rawtherapee ou art (rendus de ses développements déjà faits)
cli-palette-header = palettes (source : { $source }) : fichier, couleurs et leur part, durée
cli-palette-summary = { $n } palettes
cli-opt-find = « contient ces couleurs » : #rrggbb séparés par des virgules, la plus importante d'abord ; ensuite, les images qui les contiennent toutes, la mieux placée d'abord, avec la part de chaque couleur (tolérance : --threshold, sinon [colours] colour_radius)
cli-opt-hierarchical = avec --find : la première couleur compte le plus ([colours] colour_hierarchy)
cli-opt-mean = avec --find : la couleur moyenne de chaque image comparée à la première couleur (teinte et saturation surtout, [colours] mean_lightness)
cli-opt-posterize = vue par palette : chaque image en K couleurs (1 : sa couleur moyenne), écrite dans --to (NOM-pK.jpg)
cli-opt-perceived = en couleurs perçues, adaptées à la lumière de l'entourage : les palettes, --find et --posterize (NOM-pKv.jpg)
cli-ph-colours = couleurs
cli-colours-bad = couleur illisible : « { $colour } » (#rrggbb)
cli-colours-header = { $n } images contiennent ces couleurs : fichier, coût, part de chaque couleur
cli-palette-bad-source = source de palette inconnue : « { $source } » (camera, raw, darktable, rapidraw, rawtherapee ou art)
cli-cmd-clear-cache = Vide le cache (un niveau ou tout) ; avec un dossier, seulement ses images.
cli-cmd-cache-usage = Taille du cache, par niveau.
cli-cmd-purge = Fait le ménage selon [purge] : historique des déchargements, cache et données de tri des dossiers disparus ou pas ouverts depuis longtemps.
cli-purge-done = Ménage fait : { $history } entrées de l'historique des déchargements archivées, { $entries } entrées du cache supprimées ({ $mb } Mo), données de tri de { $folders } dossiers disparus supprimées.
cli-purge-would = À l'essai : { $history } entrées de l'historique des déchargements à archiver, { $entries } entrées du cache à supprimer ({ $mb } Mo), données de tri de { $folders } dossiers disparus à supprimer.
cli-cmd-cache-here = Garde le cache et les données de tri dans le dossier (--cache-here), ou les rend au cache de l'utilisateur (--cache-user).
cli-cmd-reset = Efface du dossier le cache, les données de tri, les notes ou les versions.
cli-cmd-check-update = Cherche une version plus récente (sur demande seulement).
cli-ph-color = couleur
cli-cmd-rate = Note les images (sans image : la liste sur l'entrée standard) ; la paire RAW+JPEG et les développements principaux suivent.
cli-opt-stars = étoiles, 0 à 5
cli-opt-color = couleurs : red, yellow, green, blue, purple ; red,blue remplace, +blue ajoute, -red retire, none efface
cli-opt-flag = drapeau : accept, reject ou none
cli-opt-raw = RAW seulement
cli-opt-flat = images plates seulement (JPEG, TIFF, PNG, HEIC…)
cli-opt-depth = profondeur des sous-dossiers (1 : le dossier seul)
cli-opt-side = côté long des aperçus, en pixels
cli-opt-adjust-side = côté long de l'image écrite, en pixels
cli-opt-thumb = côté des vignettes, en pixels
cli-opt-workers = nombre de calculs légers en parallèle
cli-opt-mixed = aperçus sans attendre la fin des vignettes
cli-opt-cache = dossier du cache, à la place de celui des réglages
cli-opt-dry-run = montre ce qui serait fait, sans rien changer
cli-opt-remove-sidecars-developments = supprime aussi ses développements (clones, copies virtuelles, profils ; le développement principal darktable retiré de son XMP, notes gardées)
cli-opt-rewrite = réécrit aussi les notes des sidecars existants
cli-opt-permanent = suppression définitive, sans corbeille
cli-opt-no-cache = sans reprendre les aperçus déjà calculés (`[files] carry_cache`)
cli-opt-to = dossier de destination
cli-opt-offload-to = racine des séances (défaut : [offload] destination)
cli-opt-export-to = dossier, à la place de celui du préréglage
cli-opt-export-name = nom des fichiers, un gabarit ({"{"}name{"}"}, {"{"}date{"}"}, {"{"}n{"}"}…), à la place de celui du préréglage
cli-opt-libraw = rendu LibRaw, même avec darktable installé
cli-opt-embedded = le JPEG boîtier
cli-opt-adjust-embedded = part du JPEG boîtier plutôt que du rendu RAW
cli-opt-passthrough = JPEG sans recompression quand c'est possible
cli-opt-ev = correction d'exposition en IL, ou auto
cli-opt-neutral = balance neutralisée : toute l'image (auto) ou une zone en fractions
cli-opt-kelvin = balance en kelvins (et teinte), ou un préréglage
cli-opt-creative-ev = décalage créatif d'exposition, en IL
cli-opt-warmth = décalage créatif de chaleur
cli-opt-tint = décalage créatif de teinte
cli-opt-contrast = contraste, en pour cent
cli-opt-saturation = saturation, en pour cent
cli-opt-mono = noir et blanc : un préréglage ou trois pourcentages r,v,b
cli-opt-folder = nom du dossier de la séance (défaut : AAAA-MM-JJ)
cli-opt-backup = dossier racine où sauvegarder aussi chaque fichier (il doit exister)
cli-opt-session = une seule séance de la carte (le jour, ou le jour et l'heure de début quand il en a plusieurs : AAAA-MM-JJ_HHMM)
cli-opt-forget = oublie que la carte a été déchargée (historique seulement, les copies restent)
cli-opt-raw-only = laisse les JPEG sur la carte
cli-opt-previews = calcule ensuite vignettes et aperçus
cli-opt-delete-copied = supprime de la carte les fichiers copiés et vérifiés
cli-opt-delete-left = supprime aussi les JPEG laissés par --raw-only
cli-opt-eject = éjecte la carte à la fin
cli-opt-threshold = seuil de similarité (plus haut : piles plus grandes)
cli-opt-config = fichier de réglages (défaut : l'emplacement du système)

## Synchronisation des notes de deux copies d'un dossier (#750)
sync-same-folder = les deux dossiers sont le même
cli-cmd-sync-notes = Synchronise les notes de deux copies d'un dossier, et leurs développements avec --what : fusion, ou --trust pour dire laquelle fait foi. Les photos ne sont pas copiées, rien n'est supprimé.
cli-opt-trust = la copie qui fait foi : here (le premier dossier) ou there (le second) ; sans elle, fusion
cli-sync-here = notes écrites ici
cli-sync-there = notes écrites en face
cli-sync-both = notes écrites des deux côtés
cli-sync-clash = notes en désaccord
cli-sync-missing = photo absente d'un côté
cli-sync-different = autre fichier
cli-sync-summary = { $matched } photos des deux côtés, { $missing } sans correspondance ; notes : { $here } à écrire ici, { $there } à écrire en face, { $clashes } en désaccord
cli-opt-what = ce qui est synchronisé : notes, developments, ou les deux séparés par une virgule ; sans elle, les notes
cli-sync-dev-here = développement copié ici
cli-sync-dev-there = développement copié en face
cli-sync-dev-clash = développements différents
cli-sync-dev-left = développement laissé
cli-sync-dev-older = attention, remplace un développement plus récent
cli-sync-dev-summary = développements : { $same } identiques, { $here } à copier ici, { $there } à copier en face, { $clashes } différents, { $left } laissés
cli-sync-backup = sidecars d'avant gardés dans { $path }
cli-sync-some-failed = certaines notes n'ont pas pu être écrites
