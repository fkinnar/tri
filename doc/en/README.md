# `tri` documentation

`tri` is a fast RAW viewer for culling after a photo shoot (a free equivalent of
FastRawViewer), for Linux, macOS and, if possible, Windows. The context and architecture
decisions are in [`CLAUDE.md`](../../CLAUDE.md); this folder documents the code as it
exists.

## Contents

| Document | Content |
|---|---|
| [long-story-short.md](long-story-short.md) ([français](../fr/long-story-short.md)) | Why `tri`: the story, the intended workflow, the principles and the goals, in short |
| [manual.md](manual.md) ([français](../fr/manual.md)) | First steps for testers (screenshots, deliberately short); screenshots produced by `scripts/manual-screenshots.sh` |
| [gui.md](gui.md) | egui interface: grid, full screen, actions and shortcuts |
| [build.md](build.md) | Prerequisites, build per platform, environment variables |
| [packaging.md](packaging.md) | Ready-to-install packages (`.dmg`, `.tar.gz`), shipped licenses, macOS signing |
| [config_edit.md](config_edit.md) | Module `tri::config_edit`: list of settings taken from the example, editing the file without losing anything (settings window) |
| [settings.md](settings.md) | Configuration file (TOML): location, sections, errors; module `tri::settings` |
| [commands.md](commands.md) | `tri::commands` module: the commands described once (`tri --help`, the interface's help) |
| [config.example.toml](../config.example.toml) | All keys with their default value, commented |
| [media.md](media.md) | Module `tri::media`: folder scanning, RAW / flat images |
| [filter.md](filter.md) | Module `tri::filter`: `Filter` trait, groups, `KindFilter` |
| [cache.md](cache.md) | Module `tri::cache`: persistent cache of thumbnails and previews |
| [colour-check.md](colour-check.md) ([français](../fr/colour-check.md)) | Checking colours: sheet for testers, with the charts in `doc/charts` |
| [colour.md](colour.md) | Module `tri::colour`: colour management (working space, source profiles, screen) |
| [preview.md](preview.md) | Module `tri::preview`: computing thumbnails and previews |
| [compute.md](compute.md) | Module `tri::compute`: chosen computations on a folder, in the background |
| [scheduler.md](scheduler.md) | Module `tri::scheduler`: background work queue |
| [jpeg.md](jpeg.md) | Module `tri::jpeg`: fast JPEG (libjpeg-turbo, pure Rust fallback) |
| [exposure.md](exposure.md) | Module `tri::exposure`: histograms on the sensor data, clipped / blocked, mask |
| [i18n.md](i18n.md) | Module `tri::i18n`: languages (Fluent), `.ftl` catalogs, plurals, `t!` |
| [instance.md](instance.md) | Module `tri::instance`: two `tri` on the same machine (version next to the logo, `--label`, shared data reported) |
| [index.md](index.md) | Module `tri::index`: palette search index across all folders (SQLite, fingerprints); `tri::locate`: finding a moved folder; `tri::roots`: watched roots |
| [palette.md](palette.md) | Module `tri::palette`: colour palettes (OKLab, k-means), distances, share of a colour |
| [similarity.md](similarity.md) | Module `tri::similarity`: fingerprints, distances, grouping into stacks (bursts, series) |
| [sort.md](sort.md) | Module `tri::sort`: order of the images (name, shooting date, modification date) |
| [adjust.md](adjust.md) | Module `tri::adjust`: viewing adjustments (exposure, balance, black and white), matching a series, `tri --adjust` |
| [log.md](log.md) | Module `tri::log`: application log (`tri.log`), error details, crashes, log window |
| [history.md](history.md) | Module `tri::history`: undo, redo, history list (session) |
| [files.md](files.md) | Module `tri::files`: rename, trash, reveal, external editor (pairs and sidecars follow) |
| [sharpness.md](sharpness.md) | Module `tri::sharpness`: sharpness map (focus peaking) at 1:1 |
| [selection.md](selection.md) | Module `tri::selection`: multiple selection (marks, visual mode, action targets) |
| [folder.md](folder.md) | Module `tri::folder`: open folder (images, notes, filtered list) |
| [offload.md](offload.md) | Module `tri::offload`: card offloading (verified copy, history, deletion) |
| [developments.md](developments.md) | Module `tri::developments`: a photo's developments (darktable and its clones, RapidRAW and its virtual copies), one grid image each |
| [pairs.md](pairs.md) | Module `tri::pairs`: RAW+JPEG pairs grouped as one photo, the JPEG filed with the RAW's developments; decision per folder |
| [develop.md](develop.md) | Module `tri::develop`: rendering by darktable (plugin driving `darktable-cli`) |
| [versions.md](versions.md) | Module `tri::versions`: crops of a photo (versions), stored in the XMP |
| [export.md](export.md) | Module `tri::export`: JPEG / TIFF / PNG export with presets (darktable), no ProPhoto in 8 bits; `tri::export_log`: export report |
| [export.md](export.md) | … including `tri::strip`: removing the metadata of exported files (without recompression) |
| [fuzzy.md](fuzzy.md) | Module `tri::fuzzy`: fuzzy search (filter by name, folders, help) |
| [overlay.md](overlay.md) | Module `tri::overlay`: overlays (grids, text, logo, format), plugins written in Rust or TOML files |
| [send.md](send.md) | Module `tri::send`: send plugins (AirDrop, Photos) |
| [update.md](update.md) | Module `tri::update`: checking for a new version, on demand |
| [purge.md](purge.md) | Module `tri::purge`: clean-up (offload history, cache and sorting data of gone folders) |
| [light.md](light.md) | Module `tri::light`: light mode (NAS, iCloud: only thumbnails in the background, the rest on demand) |
| [offline.md](offline.md) | Module `tri::offline`: folders available offline (browsed from the index and the cache while their drive is away) |
| [watch.md](watch.md) | Module `tri::watch`: watching the open folder (images added, XMP modified elsewhere) |
| [servers.md](servers.md) | Module `tri::servers`: network servers joined by their address (`\\nas\photo`, `smb://`, `ftp://`, `sftp://`, WebDAV, NFS) |
| [neighbourhood.md](neighbourhood.md) | Module `tri::neighbourhood`: network neighbourhood, servers announced by Bonjour / mDNS |
| [remote.md](remote.md) | Module `tri::remote`: local copy of a server the system cannot mount (FTP, SFTP) |
| [places.md](places.md) | Module `tri::places`: places (volumes, home folder, root) and tree |
| [process.md](process.md) | Module `tri::process`: external programs, without a console window on Windows |
| [metadata.md](metadata.md) | Module `tri::metadata`: capture metadata (LibRaw, EXIF), lines to display |
| [notes.md](notes.md) | Module `tri::notes`: a folder's notes in memory, editing, filters on notes |
| [gcd.md](gcd.md) | Module `tri::gcd`: greycard sidecars (`.gcd`, beside or in `.greycard/`), real development or ratings only |
| [rrdata.md](rrdata.md) | Module `tri::rrdata`: notes in RapidRAW sidecars (`.rrdata`, virtual copies included) |
| [pp3.md](pp3.md) | Module `tri::pp3`: ratings in RawTherapee (`.pp3`) and ART (`.arp`) profiles, same format |
| [sidecars.md](sidecars.md) | Module `tri::sidecars`: the formats of the notes sidecars (XMP, `.rrdata`, `.pp3`, `.arp`, `.gcd`), all written, the missing ones created according to `[sidecars]` or on demand |
| [embedded.md](embedded.md) | Module `tri::embedded`: ratings written into the images themselves (JPEG, PNG, WebP, TIFF, HEIC), read without a sidecar, written and read back on demand |
| [iptc.md](iptc.md) | Module `tri::iptc`: creation metadata (author, copyright…) as XMP, by sets, when exporting and on demand (#277) |
| [store.md](store.md) | Module `tri::store`: a folder's data (filters, sliders, covers, ratings memory) in its `.tri/` or on the machine, one switch with the cache |
| [reset.md](reset.md) | Module `tri::reset`: resetting a folder (cache, tri's data, ratings reset in the sidecars, versions), one dialog with checkboxes |
| [reconcile.md](reconcile.md) | Module `tri::reconcile`: ratings coming from several sources (sidecars, image), field by field merge and conflicts, `.tri/notes.json` memory |
| [sync_notes.md](sync_notes.md) | Module `tri::sync_notes`: ratings and developments of two copies of a folder synchronised (merge, or one is the reference), without copying the photos (#750) |
| [xmp.md](xmp.md) | Module `tri::xmp`: notes (stars, colors, accepted/rejected) in XMP sidecars |
| [bitmap.md](bitmap.md) | Module `tri::bitmap`: common RGB8 image type |
| [flat.md](flat.md) | Module `tri::flat`: decoding JPEG, PNG, TIFF, WebP, HEIC |
| [raw.md](raw.md) | Module `tri::raw`: reading and developing RAWs via LibRaw |
| [tests.md](tests.md) | Organization and running of the tests |
| [licensing.md](licensing.md) | Dependency licenses, HEVC patents, distribution options |

## Code overview

```
tri/
├── build.rs              locates LibRaw, compiles the C shim, emits the link directives
├── csrc/libraw_shim.c    access to LibRaw parameters with no setter in the C API
├── src/
│   ├── lib.rs            library crate (the "engine"): declares the modules
│   ├── main.rs           command-line demo: listing, background previews, cache
│   ├── media.rs          folder scanning, RAW / flat classification
│   ├── filter.rs         Filter trait, groups, KindFilter
│   ├── files.rs          rename, trash, reveal, external editor
│   ├── i18n.rs           languages: Fluent catalogs (locales/, gui/locales/), t!
│   ├── bitmap.rs         Bitmap: common RGB8 image
│   ├── cache.rs          persistent on-disk cache (BLAKE3 keys, JPEG)
│   ├── preview.rs        computing thumbnails, previews and 1:1 (computation settings)
│   ├── scheduler.rs      background work queue: priorities, progress, cancellation
│   ├── selection.rs      multiple selection: marks, visual mode, targets
│   ├── sync_notes.rs     ratings of two copies of a folder synchronised
│   ├── sharpness.rs      sharpness map (focus peaking)
│   ├── settings.rs       configuration file: engine sections, reading
│   ├── jpeg.rs           fast JPEG: libjpeg-turbo (feature) or image crate
│   ├── flat/
│   │   ├── mod.rs        decoding flat images (image crate)
│   │   └── heif.rs       HEIC/HEIF via libheif (feature `heif`)
│   └── raw/
│       ├── ffi.rs        raw declarations of the LibRaw C API (private)
│       └── mod.rs        safe API: RawFile, Thumbnail, RenderOptions, RawError
├── gui/                  tri-gui package: the egui interface (see gui.md)
├── examples/decode.rs    command-line tool: RAW preview / render, flat decoding
└── tests/                integration tests (one file per module)
    └── fixtures/         small synthetic test files (HEIC)
```

The engine (`src/lib.rs` and its modules) depends on no display library: it produces data
(`Bitmap`, file lists) that the interface consumes.

## Generated documentation

Every public item also carries a `///` comment (enforced by `#![warn(missing_docs)]`). The
browsable API documentation is obtained with:

```sh
cargo doc --no-deps --open
```

These Markdown files explain the *why* and how things fit together; `cargo doc` remains
the reference for exact signatures.
