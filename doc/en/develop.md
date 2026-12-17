# Module `tri::develop`: rendering by a development software

The user's idea (2026-10-19): see your photos in `tri` **as they were developed**
elsewhere, darktable first. The render is **on request**: `Shift+B` or the button
(aperture) in the strip below the image. After that, `b` goes from the camera JPEG to the
RAW render, then to the **developed** one, and back to the camera JPEG; as long as the
image has not been developed, `b` only offers camera JPEG and RAW and never launches
darktable (user feedback, 2026-10-19: when culling, the basic render is almost always
enough, no point waiting 10 s for nothing).

## A compiled plugin driving an external program

Like the other plugins (overlays, sending), the code is in Rust and compiled with `tri`;
it calls `darktable-cli` as a **separate process**: darktable cannot bring `tri` down,
and its license remains its own. RawTherapee (`rawtherapee-cli`, `.pp3` profiles) and ART
would follow the same model.

**Several software** (2026-10-26, for RapidRAW and the next ones): each software is an
`Engine` (identifier, name, sidecar carrying its development) and a plugin of the
`Developer` trait (`render`); `Developers` is the list of those found on the machine
(`Developers::find`, work files under `<cache>/develop`), looked for at launch from
the files that exist (nothing is kept from one launch to the next), and again when
`[develop]` changes in the settings window (2026-11-05): the engine holds them in a
`SharedDevelopers` replaced live.
`Developers::found` says where each one was found (2026-11-04: `Found::location`, the
`Cli` command as one would type it, and `Found::path`, the file), shown in the settings
window; a software set to `""` is not looked for, as if it were missing. An image may have been
developed in several: `resolve` picks the one of the `[develop] default` setting
(drop-down list in the settings window: "auto" and the installed software) if it
developed the image, otherwise the latest development (`"auto"`, default). User's
choice: someone working in darktable who tries another software sets
`default = "darktable"`, so the latest does not take over.

- `find_darktable(réglage)`: `[develop] darktable` = `"auto"` (the `PATH`, then the usual
  locations: `/Applications/darktable.app/…` on macOS, `/usr/bin` on Linux,
  `Program Files` on Windows), a path, or `""` (never). On Linux, if it is not found: a
  darktable **AppImage** (`*darktable*.appimage` in `~/AppImages`, `~/Applications`,
  `~/.local/bin`, `~/bin`, the downloads folder, `/opt`; the most recent one), launched
  with `darktable-cli` as first argument: the AppImage then runs that binary instead of
  the interface (documented by darktable, "invocation per OS"). That is the user's
  installation on Mint (`~/AppImages/darktable.appimage`, 2026-10-19): **checked by him**
  the same day, rendering and export work. An AppImage path is also accepted in the
  setting. Otherwise, the **Flatpak** `org.darktable.Darktable` (system or user
  installation, `flatpak info`), launched with `flatpak run --command=darktable-cli
  org.darktable.Darktable` (`Cli`: program and arguments placed before `tri`'s);
  `"flatpak"` selects it outright. Observed on 2026-10-19 on Linux Mint: the Software
  Manager installs darktable as a Flatpak, with no `darktable-cli` in the `PATH` (and its
  exported launcher opens the interface, not `darktable-cli`). The Flatpak gets, at each
  launch, the access its render needs (`Cli::command_with_access`, 2026-12-05: `flatpak
  run --filesystem=<photo's folder>:ro --filesystem=<output>`): RapidRAW as a Flatpak,
  without access to the home folder, only sees a folder opened in its interface through
  the document portal (`/run/user/…/doc/…`) and answered "Source path does not exist".
  The same for darktable, RawTherapee, ART and the exports.
- `darktable_sidecar(image)`: `IMAGE.RAF.xmp`, **only if it describes a development**
  (`developments::is_darktable`: a non-empty history, `darktable:history_end` > 0).
  Revised on 2026-10-31: an image imported into darktable without edits is no longer
  "developed" (the "developed" filter showed merely rated photos), the rule is the same
  as for the stacks. A sidecar written by `tri` alone (notes) has none either.
- `Engine::sidecar(image)`: for a development (`developments.md`), its sidecar if it is
  this software's; for a photo that has developments of this software, **nothing**: the
  sidecar is theirs (they have their thumbnail), the photo remains the neutral render.
- `Darktable::render`: `darktable-cli image sidecar sortie --width --height --hq
  --core --configdir <cache>/darktable --library :memory: --conf
  write_sidecar_files=never --conf resourcelevel=small` (`[develop]
  darktable_resources`), cancellable (the program is stopped). **One
  `darktable-cli` at a time** (`develop::darktable_turn`, exports included; feedback of
  2026-11-22): they all share `tri`'s configuration, whose database darktable locks; a
  grid render and a folder development started together failed ("database is locked").
  The error kept is the output's "ERROR" line, not the last one (`develop::error_line`:
  the AppImage ends with harmless warnings). A failed render is no longer asked again on
  every frame (log of 2026-11-16: relaunched every 16 ms); "Develop" or other software
  retry it.

## RapidRAW (2026-10-26, #114)

Exporting RapidRAW developments goes through the same command (16-bit sRGB TIFF, then
conversion; `export_rapidraw`, see `export.md`, "Through RapidRAW").

RapidRAW (AGPL-3.0, called as a separate process) has a command without interface since
version 1.6: `rapidraw export <image> --output <file> --format jpeg --quality 95`, which
applies by itself the settings of the **`IMAGE.RAF.rrdata`** sidecar next to the image
(`rapidraw_sidecar`, when it holds real adjustments: a sidecar holding only a rating,
written by `tri`, is not a development and is not rendered, 2026-10-31; its virtual copies
`IMAGE.RAF.<id>.rrdata` are not read). It exports
at full size, with no size option: `tri` then shrinks to the standard preview side
(`shrink`). **RapidRAW's interface open**: the export without interface still runs (it
skips the single instance), but rendered an **all-black image** without any error (test of
2026-10-26). `shrink` refuses an image with no pixel above 0 (sensor noise is enough to go
above 0 on a real photo): nothing enters the cache, and the message says so plainly ("close
it and try again"). Should a future version return the "already running" refusal, it is
translated the same way.

`find_rapidraw(setting)`: `[develop] rapidraw` = `"auto"` (`rapidraw` / `RapidRAW` in the
`PATH`, `/usr/bin` of the `.deb` package, `RapidRAW.app` on macOS, `Program Files` on
Windows; on Linux, a `*rapidraw*` AppImage, then the `io.github.CyberTimon.RapidRAW`
Flatpak), a path (the executable or the AppImage, which receives `export` directly),
`"flatpak"`, or `""`. The program's messages go to a file (not a pipe: a talkative
program does not block). The real resolution of the developed image is read for
darktable only: for RapidRAW, unknown rather than wrong.

## greycard (2026-12-05, #624)

`greycard export <photo> <output.jpg> --long-edge <side> --on-exists overwrite` applies the
photo's `.gcd` ([gcd.md](gcd.md)). Two precautions, read in its code:

- **A working copy** (`Greycard::stage`): greycard writes the export into the `.gcd`
  (`last_export`) and may run at the same time as `tri`. The render therefore works on a
  link to the photo (symbolic, otherwise hard, otherwise a copy) and a copy of its `.gcd`,
  in `tri`'s cache: the user's files are never touched, and nothing may overwrite an edit
  made during the render. greycard finds the `.gcd` beside the path it is given, without
  following the link nor checking the photo's identity.
- **Its settings isolated**: `XDG_CONFIG_HOME` and `XDG_STATE_HOME` in `tri`'s cache
  (greycard honours them on every system): its export settings (format, space,
  sharpening) do not change the render, its defaults are used (JPEG sRGB). Its profiles,
  looks and models (`XDG_DATA_HOME`, `XDG_CACHE_HOME`) stay its own, for a render
  identical to its own.

Exit code 0: written; 2: written, but something the edit names was missing (a look, a
model): kept, logged; 1: failed. `find_greycard(setting)`: `[develop] greycard` = `"auto"`
(`greycard` in the `PATH`, `greycard.app` in `/Applications` or `~/Applications`,
`~/.local/bin`, `%LOCALAPPDATA%\Programs\greycard` on Windows, then its AppImage on
Linux, run with `--cli`), a path, or `""`. Develop with greycard: `r g`. Not yet: export
through greycard and its versions as separate thumbnails (next steps of #624).

## Nothing is written in the user's files

Configuration specific to `tri` (in its cache), library in memory: neither darktable's
configuration nor its library is touched, and darktable can stay open (no lock).
`write_sidecar_files=never`: the sidecar is never rewritten, whatever the configuration;
a test checks this on a real render (on a copy).

**Sidecars kept during a render** (feedback of 2026-11-22): each render by external
software goes through `SidecarGuard::protect` (scheduler), which keeps the photo's
sidecars (`IMAGE.RAF.*`, `IMAGE.xmp`) and puts back, content and date, any the tool
changed (a rewritten `.rrdata` made a notes conflict appear when switching renders);
logged in `tri.log`.

## Opening a folder in the software (2026-10-28)

`Developer::open_folder` gives the command that opens a folder in the software's
interface; `Developers::folder_openers` lists the installed software that can,
`Developers::open_folder` gives the command (started by `files::launch`, without waiting
for it).

- **darktable**: `darktable <folder>` opens the lighttable with that folder as the
  collection, imported if needed. An instance already open receives it: through D-Bus on
  Linux; on macOS, through `open -a darktable.app <folder>` (the system passes it,
  darktable's `_osx_openfile_callback`). Starting the `.app`'s program started a second
  instance, which crashed (feedback of 2026-10-28). On Windows, nothing of the kind:
  with darktable already open (`process::running`, `tasklist`), the entry is greyed
  (`Developer::open_blocked`). This time with the user's configuration and library, not `tri`'s: the user is
  the one working. The interface is found from `darktable-cli`
  (`develop::darktable_gui`): the `darktable` program next to it (package, `.app`,
  Windows installer), the AppImage without the `darktable-cli` command, or the Flatpak
  without `--command`.
- **RapidRAW**: no folder opening; as an argument, it only opens an image in its editor
  (RapidRAW's `launch_request.rs`: a path = `OpenFile`, checked on 2026-10-28).

## One render at a time (2026-12-05)

One render by a development software at a time, **all software together**, renders and
exports (`develop_turn`, at first for darktable alone, which locks its database): two
Greycard exports started together (the grid and the folder development in the background),
each with its models, froze a small machine until the system killed a process. A wait is
given up if the render is cancelled. Along with the low priority (`[develop] nice`, see
`process.md`).

## Cache and computation

Level `Level::Developed(engine)`, one per software (folder `developed` for darktable,
unchanged: its cache stays valid): the software's JPEG, at the standard preview size, stored **as is**
in the cache. Its key includes the fingerprint of the **development** described by the
sidecar (`develop::render_stamp`: the `darktable:…` fields without
`darktable:colorlabels`, or the whole `.rrdata`): changing the development in darktable
redoes the render, rating the image in `tri` (which writes to the same `IMAGE.RAF.xmp`)
does not. Until 2026-10-28, the file's size and date: every rating redid the render.
Since 2026-11-24, without darktable's **dates** either (`import_timestamp`,
`change_timestamp`, `export_timestamp`, `print_timestamp`, `NOT_DEVELOPMENT`): importing the
session into darktable on another machine, without developing anything, then exporting an
image, rewrote every sidecar with its import date, and the whole session was developed
again. (The changed fingerprint redoes cached developments once.) **One render per content, not per development** (2026-12-17): the key of
the developed render (and of its palette) is computed on the photo, not on the development
that carries it (`preview::key`, `Engine::sidecar_per_development`). A clone just created
in darktable has the development of its original (checked on real sidecars: same history,
only the ratings differ): it takes the render already made. User feedback: cloning then
editing the original announced two developments to redo; there is only one now, and the
clone keeps the previous image. Greycard is the exception (the original and its versions
in a single `.gcd`). Clone renders made before this change are redone once. In the interface, a developed image already
displayed whose sidecar has changed (folder watching, or at the time of `b` / `Shift+B`)
is forgotten: `b` goes back to the basic render and `Shift+B` redoes it (feedback from
2026-10-19: a modified crop was not seen). The loaded image remembers the cache entry it
comes from (`Big::key`, `Loaded::key`): when the development's key is no longer that one,
it is forgotten and the right one read again, even if the new render is already in the
cache (`TriApp::developed_ready`, checked for every displayed image; feedback from
2026-12-17: a clone redone in darktable showed the first development until `tri` was
restarted; the new render being already cached, nothing called it stale). The same
goes for its thumbnail in the grid (`texture_keys`, the entry read by
`GridReader::read_key`): the old one stays shown while the new one is read. Computed **on explicit request only**
(`Shift+B`, displayed image; an image already in the cache stays in the `b` rotation,
even from one session to the next), by the heavy worker (darktable occupies the whole
machine), never the whole folder in the background. Measured on 2026-10-19 (X-T4 RAF,
Apple Silicon Mac): 8 to 10 s per image, of which ~6 s is darktable's startup.

## When darktable fails (2026-11-16)

Everything goes to the log (#398): command, exit code, and both outputs of `darktable-cli`
(its standard output too since 2026-11-16: it writes some errors there). A sidecar
developed with a **newer darktable** fails with an older one (feedback: AgX, darktable 5.x,
refused by the 4.6 of Linux Mint 22, without a word). On failure, `tri` lists the modules
of the history (`darktable:operation`) and looks for each one in the **plugins folder** of
the installed darktable (`lib<module>.so`, next to the program: `Contents/Resources/lib/
darktable/plugins` on macOS, `/usr/lib/<arch>/darktable/plugins` for a Linux package);
the unknown ones are named in the error, with the version (`darktable-cli --version`) and
the advice to install an up-to-date darktable. No table of module versions to keep up to
date. Flatpak: plugins not looked for (nothing said).

## Size of the developed image (2026-10-21)

`developed_size(xmp, size)`: the size of the image darktable would produce at full
resolution, for the resolution shown in full screen. Read from the sidecar's history
(`darktable:history`, entries before `darktable:history_end`, last state of each module,
main instance):

- **`crop`**: its parameters are four little-endian 32-bit floats in hexadecimal, left,
  top, right and bottom edges as fractions of the image (checked on real sidecars of the
  user, darktable 5, crop v3);
- **`flip`**: `-1` (`ffffffff`) follows the EXIF orientation; another value is a
  darktable orientation, width and height swapped if bit 4 is set;
- **`ashift`**, **`clipping`**, **`rotatepixels`**, **`scalepixels`** active: unknown
  size (`None`), rather than a wrong one; likewise for compressed parameters (`gz…`).

## Comparing developments in full screen (2026-10-26, #114)

`b` goes through everything that exists for the shown image: camera JPEG, RAW render, then
**each of its developments already rendered** (`view::Source::next`,
`TriApp::rendered_engines`), its most recent development first (or the preferred
software's), and back to the camera JPEG. A development not rendered yet is not in the
round (`Shift+B`, `<leader>d` / `<leader>p` render it). The label says which one is shown
("Developed in RapidRAW").

## In the interface

While waiting for the render, the RAW render (or the camera JPEG) with "darktable
development in progress…"; when the image has no development, the reason instead. No
developed 1:1: you zoom into the render. The focus point and the clipped / blocked areas,
placed on the whole sensor, are hidden on a developed image (cropped). Without darktable,
the source is not offered and `Shift+B` says so.

**A whole folder in the background** (2026-10-25, issue #69): `Ctrl+Shift+B` (the open
folder) or the right click on a folder of the panel, "Development", "Develop
all…". Each image with a darktable sidecar that has a history is rendered one
after the other (`gui/src/develop_batch.rs`), by the same producer as `Shift+B`
(`CachedPreviews`, `Developed` level): another rendering program plugged in there will
serve the same way. Already in the cache: skipped. One batch at a time; its progress is a
background task ("×": interrupt), the summary (rendered, already done, failed) goes to
the status bar; afterwards, `b` offers the developed render of each rendered image.

**Renders to redo announced** (2026-10-29: photos edited in darktable were rendered
again without a word): the batch first sees what is already in the cache
(`DevelopBatch::redone` → (done, to redo)); if renders are left to redo, a banner at the
top of the image says so, "12 changed developments to redo (3/12)" with the progress bar,
then "12 developments redone" at the end; each fades by itself (`[gui.grid]
develop_toast_ms`, 6 s; 0: never). Progress stays in the status bar.

**Redevelop** (2026-12-05, user feedback): a cached render is redone by itself when its
sidecar changes; to redo it although the sidecar did not change (a look, a profile or the
software itself updated, a failed render), "Redevelop in <software>" (one action per
software, `plugin.<software>.redevelop`, no shortcut: palette) forgets the render of the
shown image and of its developments in that software (`preview::forget`: the entry and
its grid copy), then develops; "Redevelop all" (`<leader> r *`,
`core.develop.redevelop_folder`, and in a folder's right-click menu, Development group,
"Redevelop all…") does the same for the whole folder, in the background
(`DevelopBatch::start_with`, `recreate`).

**Checking is not developing** (2026-11-20: on iCloud, the slow cache check showed as
"developing … n/total", as if everything were rendered again): the status bar task
follows `DevelopBatch::phase`. First "developments of …: checking the cache n/total";
then "developing … k/m" for the renders to redo only; nothing at all if everything was
in the cache.

**Which software** (2026-12-05, feedback from the user, who uses several): when several
software are active, the batch counts its renders per software
(`DevelopBatch::stale_by`, `Summary::rendered_by`) and keeps the one being rendered
(`DevelopBatch::current`): "3 changed developments to redo: Darktable 2 · Greycard 1
(1/3)", "developing … in Greycard 2/3", and the summary names them too. With a single
active software, the messages stay short.

**Choosing the software** (2026-10-26, user's choice; shortcuts configurable):
`Shift+B` and `<leader>r` develop the image in its software (the one of its development,
see `[develop] default`), `<leader>d` in darktable, `<leader>p` in RapidRAW
(`Action::DevelopWith`, identifiers `plugin.darktable.develop`,
`plugin.rapidraw.develop`; `core.develop.render` and `core.develop.folder` for the other
two). Right click on an image, "Develop with": the installed software, **greyed until the
image is developed there** (`is_developed_in`, the "developed" filter's rule; decided on
2026-10-31: darktable would render by default, but without a development there is
nothing to see), or the RAW render (LibRaw), always there. The chosen software takes over
the development's one for that image, for the
session (`develop_choice`). Right click on a folder, "Development", "Develop all…" opens a
dialog: each image in the software of its development (otherwise it keeps the RAW
render), or all in one software (the images it developed). `Ctrl+Shift+B`: each image in
its own, without dialog.

Coming: `darktable-cli` can process a folder in a single launch (amortized startup) — for
sending developed JPEGs in the "after-development" stage.

## Developments in the grid (2026-10-26, #114)

After developing, one wants to see the developed images; when offloading and culling, the
camera JPEG is enough. `[gui.grid] render` (`gui/src/grid_render.rs`, `GridRender`), also
in the filter bar (list on the right, `f d` for the next one), kept from one session to the
next: `embedded` (camera JPEG, default), `latest` (each image's most recent development,
`develop::resolve` without preference), `darktable` / `rapidraw` (always this software),
`libraw` (RAW render). The list only offers the installed software. A thumbnail has only
**two states**: camera JPEG, or developed (a chip under the thumbnail with the software's
name, or "LibRaw"; "DEV" at first, feedback of 2026-10-26: it said nothing). A RAW without the wanted development shows its **LibRaw render**: as
soon as the grid shows renders, LibRaw renders go to the background for the whole folder
(`Scheduler::set_raw_previews`, one more background task). A development not rendered yet:
in the background, a batch like `Ctrl+Shift+B` (`[gui.grid] develop = "auto"`, no summary if
there was nothing to render), or on request only (`"manual"`); LibRaw, then the thumbnail,
meanwhile. The batch's renders, made outside the engine, are looked up in the cache at most
once per `render_poll_ms`. The render, much larger than a thumbnail, is decoded reduced
(`jpeg::decode` at thumbnail size). Flat images keep their thumbnail.
Enter or a double click opens full screen on what the thumbnail shows: its development
(in the same software), or the RAW render; with the camera JPEG in the grid, the source
chosen in full screen (`b`) stays.

## Filtering the developed images (2026-10-27)

The user's idea: a **film reel** in the filter bar (`f Shift+D`), filtering when on; a
list of the installed software then appears next to it, to **check**: the images
developed in **one of the checked software**; **none checked**, the images **without
development** (shown in their LibRaw render). Folded, the list names the software when it
is alone, the abbreviations when there are several ("DT + RR", `Engine::short`), "LibRaw"
when none is checked. The checked boxes are kept from one session to the next
(`gui-state.toml`, `developed_engines`); at first launch, all the installed software.
With a single software installed (#301, 2026-11-05): no box of its own, the "Developed"
box targets it. A software without any development in the folder is greyed out in the
list (2026-11-05, `TriApp::developed_in`). A software disabled in the settings (or no
longer found) **leaves the list** and the filter (#395, 2026-11-09), without being
forgotten: enabled again, it comes back checked. When none of the filter's software is
active any more (none at all, or none of the checked ones), the filter **turns itself
off** and says so in the status bar (`TriApp::drop_inactive_developed`, also on reopening
a folder whose filter was kept on).
Engine: `develop::DevelopedRule` (checked software) and `DevelopedFilter` (`Filter`
trait), which read the sidecars (`Engine::sidecar`: non-empty darktable history,
RapidRAW's `.rrdata`); a flat image has no development. A content filter: cleared by
`f d`, invertible (`f i`).

**Render shown under the filter** (2026-12-12, user feedback): the filter shows its
developments by itself (its software, the cover if it has several, LibRaw when none is
checked), and the "Shown render" list says so. It then only offers the camera JPEG, the
filter's software (the cover if there are several) and the RAW render: other software
would have nothing to show. A choice made in that list is for that filter only
(`TriApp::filter_render`): changing the checked software, leaving or inverting the
filter brings back the folder's usual render.

Under the filter, the thumbnails show the checked software's development, whatever the
render chosen for the grid (feedback of 2026-10-27): the most recent one when several are
checked (`DevelopedRule::engine_for`), the LibRaw render when none is; full screen opens on
it. Inverted, the filter leaves the grid its render (`TriApp::shown_render`).

## RawTherapee and ART (2026-10-31)

Same model as RapidRAW, one type for both (`ProfileTool`, ART being a RawTherapee fork):
`rawtherapee-cli` / `ART-cli -o <folder> -p <profile> -j95 -Y -c <image>` applies the
profile (`IMAGE.RAF.pp3` / `.arp`, [pp3.md](pp3.md)) and writes `<folder>/<name>.jpg` (no
size option: `tri` then shrinks, `shrink`); one output folder per render, in the cache.
Executables (`find_profile_cli`, `[develop] rawtherapee` / `art`): `PATH`,
`/Applications/<App>.app/Contents/MacOS/…`, `C:\Program Files\RawTherapee\<version>\`,
and on Linux an AppImage (`*rawtherapee*`, `ART_*` / `ART.AppImage`: "art" alone is
contained in "darktable") or the `com.rawtherapee.RawTherapee` Flatpak (no known Flatpak
for ART). **AppImage**: recent ones only launch the interface (the `--cli` of the old
ones is gone, pixls.us thread of 2023); `tri` extracts it once (`appimage_cli`:
`--appimage-extract` into `<cache>/develop/<software>/appimage/<name>-<size>-<date>/`, a
new version is extracted in turn) and runs `squashfs-root/usr/bin/rawtherapee-cli` /
`ART-cli` with its libraries (`LD_LIBRARY_PATH`). **Checked by the user** on Linux Mint
with the RawTherapee 5.13 AppImage (2026-10-31): ratings both ways and render. "Open the
folder in…" launches the interface next to the command line
(`rawtherapee` / `ART <folder>`; an AppImage, itself).

The profile is a development (`Engine::sidecar`, `profile_sidecar`) only when it has a
section other than `[Version]` and `[General]`: a ratings-only profile (written by their
browser or by `tri`) is not rendered, and "Develop with" greys it like any software
without a development. The
render cache key ignores `[General]` (`render_stamp`): rating does not redo the render.
No clones nor virtual copies in these programs. Checked against docs and man pages, not
yet on a real installation (testers).

## Other development software (research of 2026-10-28)

What each program allows from the command line: a render without interface (what a
render plugin needs), opening a folder ("Open in…"), and where it keeps the edits (to
know an image was developed). From docs and man pages; what only comes from forums is
marked.

| Software | Render without interface | Open a folder | Edits | Linux |
|---|---|---|---|---|
| darktable | `darktable-cli` (integrated) | `darktable <folder>` (integrated) | `photo.raw.xmp` | yes |
| RapidRAW | `rapidraw export` (integrated) | no: one image only | `photo.raw.rrdata` | yes |
| RawTherapee | `rawtherapee-cli` | `rawtherapee <folder>` | `photo.raw.pp3` | yes |
| ART | `ART-cli` | `ART <folder>` | `photo.raw.arp` | yes |
| vkdt | `vkdt-cli` (GPU) | unverified | `photo.raw.cfg` (forum) | yes |
| digiKam / showFoto | no | `showfoto <folder>` | XMP | yes |
| Lightroom Classic | no | files as arguments → import dialog | catalog, XMP `crs:` optional | no |
| Lightroom (cloud) | no | no | in the cloud | no |
| Capture One | no (AppleScript on macOS) | no (forum) | `CaptureOne/Settings…/*.cos` (sessions) | no |
| DxO PhotoLab / PureRAW | no | no | `photo.raw.dop` (forum) | no |
| ON1 Photo RAW | no | no | database, optional `.on1` | no |
| Photomator | no | no | sidecars in Pictures / iCloud | no |
| Luminar Neo | no | no | catalog | no |
| Exposure X7 | no | no | `.exposurex7` in a subfolder | no |
| NX Studio | no | no | `NKSC_PARAM/*.nksc` | no |

- **RawTherapee and ART** are the only candidates for a plugin like darktable's: render
  with `rawtherapee-cli -o out.jpg -s -j92 -Y -c photo.raf` (`-s`: the sidecar; `-c`
  last), the same for `ART-cli` with the `.arp`. No size option: it would have to come
  from a profile (`-p`). Opening a folder is documented; the behaviour with an instance
  already open is not (to try, given darktable on macOS). The user's decision: later,
  not urgent.
- **vkdt**: `vkdt-cli -g photo.raf.cfg --filename out --format o-jpg --width 2560
  --height 2560`, on the graphics card (Vulkan); Windows not mentioned.
- **Commercial software**: none can be driven from the command line for a render. At
  best, recognise their sidecars to mark "developed in…", without showing their render.
  Lightroom Classic takes files as arguments (import dialog, broken when it is already
  open according to FastRawViewer); Capture One has an AppleScript dictionary, said to
  be incomplete.
- "Open in…" therefore stays with darktable (and one day RawTherapee / ART).

Sources: [RawTherapee](https://rawpedia.rawtherapee.com/Command-Line_Options),
[ART](https://manpages.opensuse.org/Tumbleweed/ART/ART.1.en.html),
[vkdt](https://github.com/hanatos/vkdt),
[showFoto](https://dyn.manpages.debian.org/trixie/showfoto/showfoto.1.en.html),
[darktable](https://www.mankier.com/1/darktable),
[Lightroom Classic, XMP and ACR](https://helpx.adobe.com/au/lightroom-classic/desktop/organize-photos-in-lightroom-classic/create-xmp-acr-files.html),
[Lightroom Classic started by FastRawViewer](https://fastrawviewer.com/node/855),
[Capture One, AppleScript](https://support.captureone.com/hc/en-us/articles/360002681418),
[DxO (forum)](https://forum.dxo.com/t/automation-using-cli/36444),
[Exposure](https://support.exposure.software/hc/en-us/articles/360005225913-How-large-are-Exposure-s-sidecar-files),
[NX Studio](https://nikonimglib.com/nxstdo/onlinehelp/en/save_80.html),
[Photomator](https://support.pixelmator.com/faq-photomator/advanced-workflows/save-photomator-linked-files-to-an-alternate-location-on-mac).
