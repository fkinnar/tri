# Module `sync_notes`: synchronising the ratings and developments of two copies of a folder

`src/sync_notes.rs` (#750, the user's idea of 2026-12-28).

The same photos exist in two folders: a local copy on the laptop, another on the NAS, a
third on another machine. One of them is rated or developed; the sidecars of the others
are behind. This module sends that work to another copy, or fetches it from it, **without
copying the photos** and without waiting for a backup. It is a first, manual step
towards resuming a cull on another machine (#736): the NAS is the meeting point, the
machines never talk to each other.

## What is synchronised

Two things, independent: the ratings, and the developments (below).

**The ratings**: stars, flag (accepted / rejected), colours. They
are written like a rating set in `tri` (`NoteBook::resolve`): only these fields change,
everything else in a sidecar is kept (darktable history, keywords…), the RAW+JPEG pair
follows, and the usual rules apply to both copies (`Sync::configure`: sidecars created
according to `[sidecars]`, ratings written into the images according to `[xmp] embed`).

The ratings of a **clone** or a virtual copy present on both sides follow like those of
a photo (they have their own ratings; those of a main development are the photo's).

Not yet: stack covers, preferred developments. Two checkboxes in the dialog say what is
synchronised (`What`): "Ratings", "Developments".

## Developments

Second phase of the work, second checkbox (step 2, 2026-12-28). `tri` already knows
every development of every program in the same form ([developments.md](developments.md)):
a program, a copy (main, darktable clone, RapidRAW virtual copy, greycard version) and a
sidecar. Synchronising a development is **copying that sidecar** to the other side, under
the same name: no code specific to a program, darktable and its clones, RapidRAW,
RawTherapee, ART and greycard all at once.

- **The ratings on the other side stay.** Ratings and developments are two things: after
  the copy, the ratings of the replaced file are put back into it (`Format::write`, like
  a rating set in `tri`). A main development that did not exist on the other side gets
  the ratings of the photo there; a new clone arrives as it is (there was nothing to
  keep). The whole sidecar goes with the development: keywords, `tri`'s versions.
- **The same, but for the ratings**: two sidecars that are identical, or identical once
  the ratings of one are put into the other, hold the same development; nothing to do
  (`same_but_notes`, tried on a temporary copy).
- **Never merged.** A history cannot be merged. In "Merge" mode, a development present
  on one side only is copied to the other; different on both sides, it is left
  (`Plan::dev_clashes`), to be settled by a reference folder. No memory of "who changed"
  for them: nothing is replaced without naming the reference.
- **Never deleted.** A development missing from the reference folder stays on the other
  side, only reported (`Plan::dev_left`).
- **Replacing a more recent one is flagged** (safeguard of 2026-12-29,
  `DevChange::older`, `Plan::dev_older`): when a folder is the reference and the
  development on the other side looks more recent, the summary says so in orange (names
  on hover), without preventing anything. The date is only a hint: the one darktable
  writes in its sidecar (`darktable:change_timestamp`, which a rating rewritten by `tri`
  does not change) when both have it, otherwise the files' date, within 2 s — and a
  synchronised rating makes the other side's file younger. The replaced one stays in the
  backup.
- **Identical ones are counted** (`Plan::dev_same`, 2026-12-29) and always said in the
  summary: with nothing to copy, nothing showed that the comparison had taken place.
- Only the developments of photos present on both sides count. Replaced sidecars are set
  aside like those of the ratings.

`Sync::scan_developments` reads and compares the sidecars of both copies (apart: useless
when only the ratings are asked for); `Sync::plan(mode, what)` draws the summary from it.
When writing, ratings first, developments next (a rating written on the other side could
create a sidecar there in place of the one arriving).

Good to know, outside `tri`: on the receiving machine, darktable reads a modified `.xmp`
again only if its option "look for updated XMP files on startup" is on, and a new clone
only shows up there after importing the folder again.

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
sync.scan_developments(&stop);              // if developments are asked for
let plan = sync.plan(Mode::Merge, what);    // nothing is written
let report = sync.apply(&plan, &settings.sync, &stop, &|done, total| {});
```

`Plan`: photos on both sides (`matched`), to write (`changes`, `here()`, `there()`),
clashes, unmatched photos. `Report`: photos written on each side, errors, backup
folder, stop requested. `apply` remembers the base at the end, and logs the outcome.

`Sync::open_until(…, &stop)` is the same read, given up as soon as `stop` turns true
(`Interrupted` error, through `Folder::open_until`): the dialog uses it, so that a
cancelled comparison does not read both folders to the end (2026-12-29: on a NAS it went
on for long seconds, enough to delay the closing of the application).

## On the command line

```
tri <folder> --sync-notes <other folder> [--what notes,developments] [--trust here|there] [--dry-run] [--depth N]
```

Without `--what`: ratings only. Without `--trust`: merge. `--dry-run` announces without writing anything (nor the base).

## In the interface

"Synchronise with another copy" (palette, right-click on the open folder >
Folder; no default shortcut, `core.file.sync_notes`). The dialog
(`gui/src/sync_dialog.rs`): the path of the other copy (completion, "Browse…", picked up
from the last time and then read at once), the "Ratings" and "Developments"
checkboxes, the three ways, then the summary before writing. Reading and writing run in the background (reading 2800 sidecars on a NAS takes
time); changing the way redoes the summary without reading again; ticking "Developments" compares the sidecars the first time. At the end: the
outcome in the status bar, the folder's ratings read again if they changed, and the
photos left clashing **selected in the grid**, to find them.
