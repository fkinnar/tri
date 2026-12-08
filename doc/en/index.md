# Palette search index (`tri::index`)

Step 1 of issue #561: searching palettes across **all folders**, not only the open one. The
next steps (results grid, "Find…" for a moved folder, watched roots) will build on this
module.

## Principle: a search cache, not a library

The user does not want a "library" visible from outside: a Lightroom-style catalogue
breaks as soon as a folder is moved outside the application (in darktable, from an
internal disk to a storage disk…). Hence:

- **Only recomputable data**: the palettes. Ratings, versions, etc. stay in the XMP
  sidecars. The index can be deleted at any time: searches are partial until the next
  computations. Nothing is written next to the photos.
- **Identity by content, not by path.** Each photo has a **fingerprint** (`fingerprint`):
  its size and a BLAKE3 hash (truncated to 16 bytes) of its first and last
  `fingerprint_kb` KB (32 by default). A palette depends only on the content and on its
  parameters (`preview::stamp`: palette settings and, for a software's render, the state of
  the development in the sidecar). A moved photo therefore keeps its palette; its new path
  is simply recorded when `tri` sees it again.
- **Nothing is tracked** (moves, copies, deletions), in `tri` or elsewhere:
  - moved: the old path leads nowhere, which will show when a result is displayed;
  - copied: two paths, one fingerprint, so two results;
  - modified: another fingerprint; the old entry becomes orphaned.

## The database

SQLite (`rusqlite`, SQLite compiled with the project), file `index.sqlite` in `tri`'s
**data folder** (`[data] dir`), not in the cache, which gets cleared. WAL journal: reads
while writing. Two tables:

| Table | Key | Content |
|---|---|---|
| `paths` | path (system bytes; UTF-16 on Windows) | size, modification date (ns, as in the cache keys), fingerprint (empty until a palette is computed) |
| `palettes` | (fingerprint, source) | parameters stamp, palette (cache format, `Palette::to_bytes`) |

The size and date kept with each path will let a result's thumbnail be found in the cache
**without reading the file again** (fast on a NAS or an unplugged drive). A database of
another schema (`user_version`) or an unreadable one is rebuilt.

## Every photo seen (#561, schema 2)

For "All photos" (a virtual root above every location, where the filters act as searches),
the index records **every photo seen**, not only those with a palette:
`index::seen(folder, levels, images)` when a folder is opened (interface) and when a
folder is computed ("Compute"). Path, size and date only: the fingerprint is read only
when a palette is computed. Photos of those levels that are no longer there are forgotten
(deleted, or moved: seen elsewhere, they will be recorded there); a modified photo (other
size or date) loses its fingerprint. Developments (`IMG@dt-01.RAF`) are not files: not
recorded, they are found again by reading the folder. `Index::photos(under)` lists them
without walking any folder. Moving to schema 2 rebuilds the database once: palettes
already cached are recorded again by themselves.

### What "All photos" knows of a folder (2026-11-26)

The owner's idea: nothing said which folders had been seen. A `dirs` table (each folder seen
by `Index::seen`, and how deep), added without rebuilding the base and filled when created
from the folders of the photos already known; it follows a moved folder
(`Index::relocate`). `Index::seen_dirs` → `SeenDirs::state(folder, known subfolders)`:
**seen** (it and all its known subfolders), **partly** (seen without all its subfolders,
or not seen but a folder below is), **not seen**.

In the folders panel (read in the background, at most every 10 s): a folder not seen has
its **name in grey**, a partly seen one a **◐** after its name (tooltips). **"Add to All
photos"** on right-click for what is not quite seen (action `core.folders.add_all_photos`):
walked once in the background, like a watched root but without watching it afterwards.
### Folders taken out of "All photos" (2026-11-26)

The owner's idea: a NAS, archives… not seen in "All photos". **Folders taken out**,
subfolders included (`[index] all_photos_except`), are left out of it
(`folder::AllPhotosFilter`, `Folder::all_photos(db, convention, filter)`): right-click
"Take out of All photos" / "Put back…" (action `core.folders.all_photos`, no key by
default); an **∅** (empty set) next to the folder, which a click puts back
(`folder::all_photos_except_toggled`: taking a folder out covers its subfolders already
out, putting it back also removes the parent that took it out). A "network" switch on the
"All photos" line was tried then removed: case by case is simpler.

The photos stay in the index (nothing is forgotten): only what is shown changes.

## Similarity fingerprints (schema 3)

The stacks' fingerprints (`similarity::Signature`, ~70 bytes) are recorded with each path
(`paths.signature`, and `signature_stamp`: their parameters) as soon as they are ready
(`index::note_signature`, scheduler and "Compute"). They follow the file: a modified file
loses them, a repaired folder keeps them. "All photos" loads them all at once when it
opens (`Index::signatures`): "similar" everywhere without reading the cache photo by
photo (100,000 photos: ~7 MB). Moving to schema 3 rebuilds the database once.

## Filling

Every **ready** palette, computed or found in the cache, is reported through
`index::note`:
- by the scheduler (`scheduler::finish`), so when a folder is opened, whether its palettes
  are computed or already cached;
- by chosen computations (`compute::run`, right-click › Compute, `tri --compute`).

A **separate thread** (`index::start`, `tri-index`) writes in batches (at most `batch`, one
transaction): the computation never waits for it. A path already known at the same size
and date, with the palette at the same parameters, only costs a database read; otherwise
the fingerprint is computed (at most 2 × 32 KB read) and the palette read back from the
cache. `index::flush` waits until everything is written (command line, before exiting).
The interface starts the index with the engine (never in tests); `--compute` too, when it
computes palettes. The folder opened at launch, read before the writer thread exists, is
recorded when the engine starts.

**Camera cards are never indexed** (feedback of 2026-11-22: raw files, before they are
copied elsewhere): nothing under a `DCIM` folder (`locate::is_camera_card`).

## Folders available offline (#640)

`Index::subdirs(dir)` gives the known subfolders of a folder (those of its photos and the
folders seen), and `Folder::offline` lists a folder from the index alone, notes included:
see [offline.md](offline.md). A folder where no photo could be read (empty mount point) is
not recorded as seen empty.

## Finding a moved folder (`tri::locate`)

In "All photos", the completion from disk (`folder::complete_from_disk`) also returns the
**unreachable** folders; their photos stay, **greyed**, with the reason on hover: **disk
unplugged** (the first existing parent is a mount folder, `/Volumes`,
`/media/<user>`…: `locate::unplugged`, plugging it back in is enough) or **not found**
(moved or renamed on a disk that is there).

**Find its folder** (`core.file.locate`, `g l`, right-click, or the folder-and-magnifier
icon **in the middle of each greyed thumbnail**, feedback of 2026-11-22: with the mouse
too; an unplugged disk shows a disk there, not clickable)
searches in the background (`locate::find`) under the disks, the home folder and the
favourites:
1. the old path placed on each root, from its end towards its start
   (`…/2026-11-18_Sarah`, `…/2026/2026-11-18_Sarah`…): a folder moved from one disk to
   another often keeps its structure, and these tries cost nothing;
2. then the folders with the same name, down to the grid's subfolder depth
   (`[gui.folders] subfolders_depth`, feedback of 2026-11-22: the same setting), hidden
   folders and cards left out.

Each candidate is **checked** as soon as it comes up (`locate::verify`): three sample
photos of the old folder (first, middle, last by name, `Index::photos_in`) must be there,
at the same size, and with the same content when the index has its fingerprint. Not
found: a box asks where it is (Tab completion, "Browse…"), checked the same way ("This
folder does not hold the same photos"). Once found, **everything follows**
(`locate::relocate`): the index (`Index::relocate`, subfolders included, fingerprints and
palettes kept), the cache (`Cache::relocate`) and the sorting data kept on the machine
(`store::relocate`); "All photos" is read again. A folder moved or renamed **inside
`tri`** takes its index along too.

**Photos moved, renamed or copied by `tri`** (`files::rename`, `files::transfer`, like the
notes, `reconcile::carry`): the index follows them (`index::carry`, `Index::carry`), even
into a folder never opened. Moved, a photo keeps everything; copied, the copy takes the
original's content fingerprint (its palettes follow). A photo moved **outside `tri`** on
its own leaves "All photos": its folder is there, read again, and it is no longer in it;
the watched roots will find it at its new place. A folder **that no longer exists** is
never recorded as "seen empty" (reopened at launch after a rename, it erased everything
the index knew about it): its photos stay, greyed.

**Notes kept** (schema 4, feedback of 2026-11-22: "otherwise you cannot see they are no
longer there"): stars, flag and colours of every reachable photo, in one integer
(`paths.notes`), reported when read or changed (`index::note_notes`, from
`TriApp::notes_changed`). An unreachable photo shows these notes (`NoteBook::set_known`,
`Index::notes_in`): the filters find it, greyed. Going from schema 2 or 3 to 4 adds the
columns (`ALTER TABLE`): nothing is lost.

**Developments and versions kept** (#640, 2026-12-08), so that an offline folder is
complete ([offline.md](offline.md)): table `developments` (each development of a photo,
as the walk found it, `Index::set_developments`; name of a Greycard version, fingerprint
of its render, its notes) and table `versions` (the `tri:Versions` list of each photo or
development with its own sidecar, `Index::set_versions`, reported each time the list is
read or written by `index::note_versions`). Added without rebuilding the database; a
forgotten photo takes its own with it.

**Folder recognised when opened** (`locate::recognise`, idea of 2026-11-22): opening a
folder the index does not know (`TEST4`) whose sample photos (same name, same size,
`Index::with_sizes`, then `locate::verify`) are those of a known folder **that no longer
exists** (`TEST3`): it is that folder, renamed or moved outside `tri`. Everything follows
(`locate::relocate`) before its view is read, in the opening thread: remembered view,
notes kept by `tri`, cached computations, index; a message says so. An old folder that is
still there is not taken (a copy is not a rename).

## Watched roots (`tri::roots`, 2026-11-22)

Folders `tri` walks by itself, in the background (`roots::walk`, thread `tri-roots`), so
that "All photos" knows what they hold without opening them, and to repair the index when
photos moved outside `tri`. Chosen with `[index] roots` or from a folder's right-click,
**Watch this folder** (`core.folders.watch`, `w` in the folder panel), which rewrites the
configuration; an eye marks it in the tree.

**When** (owner's choice, 2026-11-22: "taking care not to slow anything down"): at launch
(`walk_at_launch`), after `walk_idle_minutes` doing nothing, and for a removable disk when
plugged in (`walk_plugged`), **never a camera card** (a `DCIM`: raw files, before they
are copied elsewhere). A pause between two folders (`walk_pause_ms`); a line in the
status bar, cancellable.

**What it does**, folder by folder (`walk_depth` levels, hidden folders and cards left
out):
- an unknown folder: maybe a known folder renamed or moved (`locate::recognise`);
- an unknown photo: maybe a photo **moved on its own** (same name, same size, same
  content if the fingerprint is known, old path gone): the index follows it
  (`Index::carry`) with its notes, palettes and fingerprints, and `tri`'s notes memory
  too (`reconcile::carry`). This is how a photo moved on its own outside `tri` is found
  again (owner's choice: no greyed thumbnail for it);
- the photos seen are recorded; those that disappeared are only forgotten **at the end**
  of the walk (a photo that left a folder walked before the one it arrived in must still
  be known), and never if the walk is interrupted.

## `[index]` settings

| Key | Default | Role |
|---|---|---|
| `enabled` | `true` | record palettes in the index |
| `fingerprint_kb` | 32 | KB read at the start and end of a file for its fingerprint |
| `batch` | 256 | palettes recorded per write, at most |
| `all_photos_except` | `[]` | folders taken out of "All photos", subfolders included |

## Measurements (2026-11-22)

100,000 synthetic palettes (6 colours, coverage of 96 × 96 noisy points), Apple Silicon Mac,
release (`cargo test --release --test index -- --ignored --nocapture`):

| | |
|---|---|
| palette | 2.4 KB on average (real ones: ~1.2 KB, measured on 131 photos, #562) |
| database | 429 MB |
| writing, batches of 256 | 48 s (~0.5 ms per palette, in the background) |
| reading everything | 0.34 s |
| "similar colours" over everything | 96 ms |
| "contains this colour" over everything | 68 ms |

Searching in memory is enough (under 0.1 s, plus loading, once). The database size is the
point to watch: compressed or coarser coverage in the index, to decide on real photos.

## Tests

- `src/index.rs`: moved photo (one more path, same palette), palette recomputed with other
  settings (replaced), fingerprint (only the ends of the file), database of another schema
  rebuilt, non-ASCII paths.
- `tests/index.rs`: end to end, real palette computation, index filled by the writer
  thread, nothing new on a second computation, moved photo found again; the measurement
  above (`#[ignore]`).
