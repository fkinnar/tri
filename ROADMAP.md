# tri roadmap

*[Version française](ROADMAP.fr.md)*

> **Updated on 2026-12-10.** Beta 4 closes with small pieces; then two more betas carry
> what tri still needs for the V1 (keywords and collections, then automatic import,
> styles and developments made in other software). Feedback goes through the repository's *issues*; each topic below has its
> own, linked next to its name.

## Already there (betas 1 to 3)

Grid and full screen (camera render, RAW render, 1:1, continuous zoom, loupe), XMP
ratings compatible with darktable / Lightroom / digiKam, also written inside the images
and rated from the command line, filters (ratings, sharpness, exposure, invert, name
search), sort by name, date, rating or colour, stacks of similar photos, sharpness
(score, map), histogram and exposure zones, comparison, multiple selection, files and
folders (rename, trash, copy / move, drag and drop, RAW+JPEG pairs optional), undo, card
offload, export presets with creator metadata (IPTC), cropped versions, developments by
darktable, RawTherapee, ART and RapidRAW, viewing adjustments (exposure, white balance,
black and white), greycard, colour palettes and search by colour, offline browsing of
known places (NAS, disks, cards), overlays, settings in the interface, classic and vim
shortcuts, cache cleared from the interface, update check and issue report, named
favourites, French and English. Packages for macOS (`.dmg`), Linux (`.tar.gz`, `.deb`,
AppImage) and Windows (`.msi`, `.zip`), and nightly builds ("nightly" Release).

## Beta 4

| Topic | Details |
| --- | --- |
| Send to Photos | macOS: the selection imported into the Photos library, through the same export as AirDrop and export to disk |
| HEIC sending | AirDrop and Photos receive HEIC, encoded by macOS (nothing patented shipped with `tri`): about half the size of a JPEG, half the transfer time |
| Analyses in comparison [#132](https://github.com/fkinnar/tri/issues/132) | Sharpness map, exposure zones and colours in side-by-side comparison |

## Beta 5

| Topic | Details |
| --- | --- |
| Keywords [#133](https://github.com/fkinnar/tri/issues/133) | Hierarchical, compatible with other software (`dc:subject`, `lr:hierarchicalSubject`, digiKam); input with fuzzy completion; interface mocked up and discussed first |
| Collections [#117](https://github.com/fkinnar/tri/issues/117) | Static (a list of photos, kept in tri's index, following moved folders) and dynamic (a saved filter, keywords included) |

## Beta 6

| Topic | Details |
| --- | --- |
| Automatic import [#698](https://github.com/fkinnar/tri/issues/698) | A watched folder: new photos are imported with the offload rules while tri is open; also simple tethered shooting (#380) |
| Styles and copy / paste of settings [#699](https://github.com/fkinnar/tri/issues/699), [#144](https://github.com/fkinnar/tri/issues/144) | One mechanism through the development software: tri knows which one to call for a style, and pastes the settings of one photo onto others |
| Developments from other software [#643](https://github.com/fkinnar/tri/issues/643) | An image exported from Lightroom, Capture One or any other tool, linked to its RAW (by hand, by naming convention, or by its metadata) and shown as a development of that photo, with its own notes: tri for people who do not develop with open-source software |

## V1

| Topic | Details |
| --- | --- |
| Signing [#129](https://github.com/fkinnar/tri/issues/129) | macOS: Developer ID and notarisation; Windows: SignPath Foundation (free for open source). No more warning on first launch |
| Focus point for other brands [#130](https://github.com/fkinnar/tri/issues/130) | Every RAW LibRaw reads is already supported (display, histogram, metadata); the focus point marker is Fujifilm only for now. To add: Canon, Nikon, Sony, OM, Panasonic, checked on samples from raw.pixls.us |
| Ratings in other software [#131](https://github.com/fkinnar/tri/issues/131) | Check digiKam, RawTherapee, ART; Lightroom and Capture One (testers) |
| Windows testers' feedback [#124](https://github.com/fkinnar/tri/issues/124) | Tries on real machines, bugs found |
| Testers' manual [#125](https://github.com/fkinnar/tri/issues/125) | Screenshots redone with real photos (RAW, focus point, histogram) |

The betas are **not signed**: macOS and Windows warn on first launch, the steps are in
the README.

## After V1

| Topic | Details |
| --- | --- |
| Photo services | Google Photos: send, import a selection through the Picker [#547](https://github.com/fkinnar/tri/issues/547); browse the macOS Photos library through PhotoKit [#543](https://github.com/fkinnar/tri/issues/543); other services, Immich first (self-hosted, full API) |
| Folder merge [#134](https://github.com/fkinnar/tri/issues/134) | Move a folder into a folder of the same name |
| Offload [#136](https://github.com/fkinnar/tri/issues/136) | Folder and file name templates, multi-day cards |
| Complex filters [#138](https://github.com/fkinnar/tri/issues/138) | Dedicated window or panel |
| EXIF filters [#4](https://github.com/fkinnar/tri/issues/4) | Camera, lens, focal length, aperture, shutter speed, ISO…: at least what the metadata panel shows (issue #4) |
| Fuller vim [#139](https://github.com/fkinnar/tri/issues/139) | Counts before actions (`5j`, `3x`) |
| AI sharpness [#248](https://github.com/fkinnar/tri/issues/248) | Faces, sharp eyes on a portrait; AI (local or not) for similarity stacking, subject detection for sharpness and exposure |
| Icon set [#141](https://github.com/fkinnar/tri/issues/141) | Drawn icons (SVG) instead of simple shapes |
| Target architecture [#142](https://github.com/fkinnar/tri/issues/142) | LibRaw as a dynamic library, terminal interface (TUI) |
| Other development software [#143](https://github.com/fkinnar/tri/issues/143) | vkdt (`vkdt-cli`): render and export as with darktable |
| External plugins [#145](https://github.com/fkinnar/tri/issues/145) | A separate program, in any language (Python for AI…), exchanging JSON with `tri`: analyses, filters, sending. **Example provided: step-by-step rating**, two shortcuts for everything: rating +1 / −1, next / previous colour (configurable order), rejected → neutral → accepted, and the stars / colour filter one notch up / down; nothing moves at the end of the sequence |
| HEIC through the system [#146](https://github.com/fkinnar/tri/issues/146) | macOS (ImageIO) and Windows (HEVC extension) decoders: nothing patented shipped with `tri` |
| Automatic update [#147](https://github.com/fkinnar/tri/issues/147) | Download and install the new version (after signing) |
| Other packages [#148](https://github.com/fkinnar/tri/issues/148) | Flatpak (Flathub), winget / Microsoft Store, Homebrew: more systems, more visible |
| Video offload [#149](https://github.com/fkinnar/tri/issues/149) | Ignored on the card today |
| Image analysis [#150](https://github.com/fkinnar/tri/issues/150) | Luminance histogram of flat images, 10-bit HEIC, exposure computed during the RAW render |
| Ideas from the issues | Import preview [#42](https://github.com/fkinnar/tri/issues/42), group from an image [#45](https://github.com/fkinnar/tri/issues/45), exclude similar images from the sharpness / exposure filters [#46](https://github.com/fkinnar/tri/issues/46), several screens [#53](https://github.com/fkinnar/tri/issues/53), slideshow [#68](https://github.com/fkinnar/tri/issues/68), MCP server [#121](https://github.com/fkinnar/tri/issues/121), REST API [#122](https://github.com/fkinnar/tri/issues/122), printing [#161](https://github.com/fkinnar/tri/issues/161), backup [#162](https://github.com/fkinnar/tri/issues/162), open a folder in darktable [#174](https://github.com/fkinnar/tri/issues/174) |

## How to help

- **Test**: especially on Windows, and with camera brands other than Fujifilm. Packages
  on the [Releases page](https://github.com/fkinnar/tri/releases), on a **copy** of your
  photos.
- **Report**: through the repository's [*issues*](https://github.com/fkinnar/tri/issues)
  (system, camera, what was expected and what happened).
- **Contribute**: building in [doc/en/build.md](doc/en/build.md), architecture and
  modules in [doc/en/](doc/en/README.md). Rust, egui, LibRaw. A `fix/…` or `feat/…`
  branch and a pull request to `main`, checked by the CI on the three systems.
