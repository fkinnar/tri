# Module `sync_notes`: synchronising the ratings of two copies of a folder

`src/sync_notes.rs` (#750, the user's idea of 2026-12-28).

The same photos exist in two folders: a local copy on the laptop, another on the NAS, a
third on another machine. One of them is rated; the sidecars of the others are behind.
This module sends the ratings to another copy, or fetches them from it, **without
copying the photos** and without waiting for a backup. It is a first, manual step
towards resuming a cull on another machine (#736): the NAS is the meeting point, the
machines never talk to each other.

## What is synchronised

**Ratings only** in this first version: stars, flag (accepted / rejected), colours. They
are written like a rating set in `tri` (`NoteBook::resolve`): only these fields change,
everything else in a sidecar is kept (darktable history, keywords…), the RAW+JPEG pair
follows, and the usual rules apply to both copies (`Sync::configure`: sidecars created
according to `[sidecars]`, ratings written into the images according to `[xmp] embed`).

Not yet: developments (a second phase of the work, with several sidecars per photo),
stack covers, versions. The planned extension is a list of checkboxes in the dialog.

## Matching the photos

By their **name in the folder** (relative path, subfolders included when they are
shown), and of the **same size**: a file with the same name but another size is not the
same photo, it is left alone (`Plan::different`). Exception: the images `tri` can write
ratings into (JPEG, TIFF, PNG, WebP, HEIC), which grow on one side; they are matched by
name alone.

A photo present on one side only (deleted or renamed on the other) is **only reported**
(`Plan::only_here`, `Plan::only_there`). Developments (clones, which have their own
sidecar) are skipped.

## Three ways (`Mode`)

- **Merge** (`Mode::Merge`): field by field. What changed on one side only since the
  last synchronisation goes to the other; the same field changed on both sides is a
  **clash** (`Plan::clashes`): nothing is written for that photo, on either side.
- **This folder is the reference** (`Mode::Here`): its ratings replace those of the
  other copy, even empty ones.
- **The other folder is the reference** (`Mode::There`): the reverse.

The reference modes are not a comfort: two copies rated each on its side, meeting for
the first time, have nothing in common to compare with, and every difference would be a
clash (2800 photos in the original case, where the right copy is known).

A photo whose sources already contradict each other inside one copy
([reconcile.md](reconcile.md)) has no sure ratings: when merging, it is a clash; if that
copy is the reference, the photo is left alone; if the other one is, the reference
settles it.

## The common base

Merging needs to know what both copies had in common the last time. `Sync::remember`
keeps it per folder, in `sync.json` of the culling data ([store.md](store.md)): the last
other folder (`last`, picked up by the dialog) and, for each other folder (`others`),
the common ratings per photo. Only photos with **equal and sure ratings on both sides**
enter it; a clashing photo keeps what was remembered.

Without a base (never synchronised), merging acts as if both copies had started from
nothing: a copy never rated receives the ratings of the other, and only photos rated
differently on both sides are clashes.

After a reference run, both copies have a base; the following merges go through without
a clash as long as one side only changes.

## Nothing lost

Before writing, the sidecars about to change are copied into the data folder,
`sync-backup/<date>/here|there/…`, at their place in the folder (never on the other
folder's disk; without a data folder, in the folder's `.tri/`). `[sync] backups` backups
are kept (10; 0: none), the oldest deleted. To go back: copy these files to their place.
Ratings written into the images are not part of it.

## API

```rust
let mut sync = Sync::open(here, there, depth, convention, data)?;
sync.configure(&settings, &installed);
let plan = sync.plan(Mode::Merge);          // nothing is written
let report = sync.apply(&plan, &settings.sync, &stop, &|done, total| {});
```

`Plan`: photos on both sides (`matched`), to write (`changes`, `here()`, `there()`),
clashes, unmatched photos. `Report`: photos written on each side, errors, backup
folder, stop requested. `apply` remembers the base at the end, and logs the outcome.

## On the command line

```
tri <folder> --sync-notes <other folder> [--trust here|there] [--dry-run] [--depth N]
```

Without `--trust`: merge. `--dry-run` announces without writing anything (nor the base).

## In the interface

"Synchronise the ratings with another copy" (palette, right-click on the open folder >
Ratings; no default shortcut, `core.file.sync_notes`). The dialog
(`gui/src/sync_dialog.rs`): the path of the other copy (completion, "Browse…", picked up
from the last time and then read at once), the three ways, then the summary before
writing. Reading and writing run in the background (reading 2800 sidecars on a NAS takes
time); changing the way redoes the summary without reading again. At the end: the
outcome in the status bar, the folder's ratings read again if they changed, and the
photos left clashing **selected in the grid**, to find them.
