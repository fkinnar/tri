# Feuille de route de tri

*[English version](ROADMAP.md)*

> **Mise à jour le 10/12/2026.** La bêta 4 se termine par de petits morceaux ; deux
> bêtas portent ensuite ce qui manque encore à tri pour la V1 (mots-clés et collections,
> puis import automatique, styles et développements faits dans d'autres logiciels). Les retours se font par les *issues* du dépôt ;
> chaque sujet ci-dessous a la sienne, en lien à côté de son nom.

## Déjà là (bêtas 1 à 3)

Grille et plein écran (rendu boîtier, rendu RAW, 1:1, zoom continu, loupe), notation XMP
compatible darktable / Lightroom / digiKam, aussi écrite dans les images et posée en
ligne de commande, filtres (notes, netteté, exposition, inversion, recherche par nom),
tri par nom, date, note ou couleur, piles de photos semblables, netteté (score, carte),
histogramme et zones d'exposition, comparaison, sélection multiple, fichiers et dossiers
(renommer, corbeille, copier / déplacer, glisser-déposer, paires RAW+JPEG au choix),
annulation, déchargement de carte, export par préréglages avec métadonnées de création
(IPTC), versions recadrées, développements par darktable, RawTherapee, ART et RapidRAW,
réglages de visualisation (exposition, balance des blancs, noir et blanc), greycard,
palettes de couleurs et recherche par couleur, consultation hors ligne des emplacements
connus (NAS, disques, cartes), superpositions, réglages dans l'interface, raccourcis
classiques et vim, cache vidé depuis l'interface, recherche de mise à jour et
signalement de problème, favoris nommés, français et anglais. Paquets macOS (`.dmg`),
Linux (`.tar.gz`, `.deb`, AppImage) et Windows (`.msi`, `.zip`), et builds de nuit
(Release « nightly »).

## Bêta 4

| Sujet | Détail |
| --- | --- |
| Envoi vers Photos | macOS : la sélection importée dans la photothèque Photos, par le même export qu'AirDrop et l'export sur disque |
| Envoi en HEIC | AirDrop et Photos reçoivent du HEIC, encodé par macOS (rien de breveté livré avec `tri`) : environ moitié moins lourd qu'un JPEG, deux fois moins de temps de transfert |
| Analyses en comparaison [#132](https://github.com/fkinnar/tri/issues/132) | Carte de netteté, zones d'exposition et couleurs en comparaison côte à côte |

## Bêta 5

| Sujet | Détail |
| --- | --- |
| Mots-clés [#133](https://github.com/fkinnar/tri/issues/133) | Hiérarchiques, compatibles avec les autres logiciels (`dc:subject`, `lr:hierarchicalSubject`, digiKam) ; saisie avec complétion floue ; interface maquettée et discutée d'abord |
| Collections [#117](https://github.com/fkinnar/tri/issues/117) | Statiques (une liste de photos, gardée dans l'index de tri, qui suit les dossiers déplacés) et dynamiques (un filtre enregistré, mots-clés compris) |

## Bêta 6

| Sujet | Détail |
| --- | --- |
| Import automatique [#698](https://github.com/fkinnar/tri/issues/698) | Un dossier surveillé : les nouvelles photos sont importées avec les règles du déchargement tant que tri est ouvert ; aussi un shooting connecté simple (#380) |
| Styles et copier-coller des réglages [#699](https://github.com/fkinnar/tri/issues/699), [#144](https://github.com/fkinnar/tri/issues/144) | Un seul mécanisme, par le logiciel de développement : tri sait lequel appeler pour un style, et colle les réglages d'une photo sur d'autres |
| Développements d'autres logiciels [#643](https://github.com/fkinnar/tri/issues/643) | Une image exportée par Lightroom, Capture One ou tout autre outil, liée à son RAW (à la main, par convention de nom ou par ses métadonnées) et montrée comme un développement de cette photo, avec ses propres notes : tri pour ceux qui ne développent pas avec des logiciels open source |

## V1

| Sujet | Détail |
| --- | --- |
| Signature [#129](https://github.com/fkinnar/tri/issues/129) | macOS : Developer ID et notarisation ; Windows : SignPath Foundation (gratuit pour l'open source). Plus d'avertissement au premier lancement |
| Collimateur des autres marques [#130](https://github.com/fkinnar/tri/issues/130) | Tous les RAW que lit LibRaw sont déjà gérés (affichage, histogramme, métadonnées) ; seul le repère du collimateur est pour l'instant propre à Fujifilm. À ajouter : Canon, Nikon, Sony, OM, Panasonic, vérifiés sur des échantillons de raw.pixls.us |
| Notes dans les autres logiciels [#131](https://github.com/fkinnar/tri/issues/131) | Vérifier digiKam, RawTherapee, ART ; Lightroom et Capture One (testeurs) |
| Retours des testeurs Windows [#124](https://github.com/fkinnar/tri/issues/124) | Essais sur de vraies machines, bugs trouvés |
| Manuel des testeurs [#125](https://github.com/fkinnar/tri/issues/125) | Captures refaites avec de vraies photos (RAW, collimateur, histogramme) |

Les bêtas ne sont **pas signées** : macOS et Windows avertissent au premier lancement, la
marche à suivre est dans le README.

## Après la V1

| Sujet | Détail |
| --- | --- |
| Services de photos | Google Photos : envoi, import d'une sélection par le Picker [#547](https://github.com/fkinnar/tri/issues/547) ; parcours de la photothèque Photos de macOS par PhotoKit [#543](https://github.com/fkinnar/tri/issues/543) ; autres services, Immich d'abord (auto-hébergé, API complète) |
| Fusion de dossiers [#134](https://github.com/fkinnar/tri/issues/134) | Déplacer un dossier dans un dossier du même nom |
| Déchargement [#136](https://github.com/fkinnar/tri/issues/136) | Gabarits de noms de dossier et de fichiers, cartes de plusieurs jours |
| Filtres complexes [#138](https://github.com/fkinnar/tri/issues/138) | Fenêtre ou panneau dédié |
| Filtres sur les EXIF [#4](https://github.com/fkinnar/tri/issues/4) | Appareil, objectif, focale, ouverture, vitesse, ISO… : au moins ce que montre le panneau des métadonnées (issue n° 4) |
| Vim plus complet [#139](https://github.com/fkinnar/tri/issues/139) | Nombres devant les actions (`5j`, `3x`) |
| Netteté par IA [#248](https://github.com/fkinnar/tri/issues/248) | Visages, yeux nets sur un portrait ; IA (locale ou non) pour l'empilement par similarité, la détection du sujet pour la netteté et l'exposition |
| Jeu d'icônes [#141](https://github.com/fkinnar/tri/issues/141) | Icônes dessinées (SVG) à la place des formes simples |
| Architecture cible [#142](https://github.com/fkinnar/tri/issues/142) | LibRaw en bibliothèque dynamique, interface en terminal (TUI) |
| Autres logiciels de développement [#143](https://github.com/fkinnar/tri/issues/143) | vkdt (`vkdt-cli`) : rendu et export comme avec darktable |
| Plugins externes [#145](https://github.com/fkinnar/tri/issues/145) | Un programme à part, dans n'importe quel langage (Python pour l'IA…), qui échange du JSON avec `tri` : analyses, filtres, envois. **Exemple fourni : notation en pas à pas**, deux raccourcis pour tout : note +1 / −1, couleur suivante / précédente (ordre réglable), rejeté → neutre → accepté, et le filtre étoiles / couleur au cran suivant / précédent ; rien ne bouge au bout de la séquence |
| HEIC par le système [#146](https://github.com/fkinnar/tri/issues/146) | Décodeurs de macOS (ImageIO) et de Windows (extension HEVC) : rien de breveté livré avec `tri` |
| Mise à jour automatique [#147](https://github.com/fkinnar/tri/issues/147) | Télécharger et installer la nouvelle version (après la signature) |
| Autres paquets [#148](https://github.com/fkinnar/tri/issues/148) | Flatpak (Flathub), winget / Microsoft Store, Homebrew : plus de systèmes, plus visible |
| Déchargement des vidéos [#149](https://github.com/fkinnar/tri/issues/149) | Aujourd'hui ignorées sur la carte |
| Analyses d'image [#150](https://github.com/fkinnar/tri/issues/150) | Histogramme de luminance des images plates, HEIC 10 bits, exposition calculée pendant le rendu RAW |
| Idées des issues | Aperçu à l'importation [#42](https://github.com/fkinnar/tri/issues/42), groupe à partir d'une image [#45](https://github.com/fkinnar/tri/issues/45), exclure des images similaires des filtres netteté / exposition [#46](https://github.com/fkinnar/tri/issues/46), plusieurs écrans [#53](https://github.com/fkinnar/tri/issues/53), diaporama [#68](https://github.com/fkinnar/tri/issues/68), serveur MCP [#121](https://github.com/fkinnar/tri/issues/121), API REST [#122](https://github.com/fkinnar/tri/issues/122), impression [#161](https://github.com/fkinnar/tri/issues/161), sauvegarde [#162](https://github.com/fkinnar/tri/issues/162), ouvrir un dossier dans darktable [#174](https://github.com/fkinnar/tri/issues/174) |

## Comment aider

- **Tester** : surtout sous Windows, et avec d'autres marques d'appareils que Fujifilm.
  Paquets sur la [page Releases](https://github.com/fkinnar/tri/releases), sur une
  **copie** de vos photos.
- **Signaler** : par les [*issues*](https://github.com/fkinnar/tri/issues) du dépôt
  (système, appareil, ce qui était attendu et ce qui s'est passé).
- **Contribuer** : compilation dans [doc/fr/build.md](doc/fr/build.md), architecture et
  modules dans [doc/fr/](doc/fr/README.md). Rust, egui, LibRaw. Une branche `fix/…` ou
  `feat/…` et une pull request vers `main`, vérifiée par la CI sur les trois systèmes.
