# Module `tri::watch`: watching the open folder

Requested for V1 (2026-10-18, "a real comfort"): images copied into the open folder
(export, offload by another tool, tethered shooting), removed or modified, and ratings
set elsewhere (darktable…) show up by themselves, without F5.

## Polling rather than notifications

`FolderWatch` rereads the folder listing (images and XMP sidecars, with size and
modification date; everything else is ignored) every `[watch] interval_ms` (1000 ms by
default, 0: no watching), in a separate thread. A deliberate choice over the `notify`
crate (FSEvents, inotify…): no dependency, and the same behaviour on a local disk, an SD
card or a network share, where system notifications are often missing. Same principle as
volume watching (`places::Monitor`). Cost: one folder read per second (a few milliseconds
for a few thousand local files). On a slow share, one read can take minutes (GVFS on
Linux, one network round trip per file): the next one then waits accordingly, so that no
more than `[watch] max_share` % of the time is spent reading (10 %: a 3 s read waits
27 s; `Pace::wait_after`, 2026-10-29).

Folder opened with its subfolders (panel checkbox, 2026-10-20):
`FolderWatch::start_depth` / `Snapshot::of_depth` look at the same levels as the grid,
hidden folders excluded as in `media::scan`.

## One signal per change, once the folder is stable

A change is only signalled when two successive reads are identical: a copy of 500 files
in progress, or a file whose size is growing, gives only one signal, at the end. The
signal (`Changes`) lists the images and sidecars added, removed or modified since the
previous signal. A sidecar that adds or removes a **development** counts as an image (the
list is to be read again: one thumbnail more or less): a darktable clone, a RapidRAW
virtual copy, a main `.rrdata` or a `.pp3` / `.arp` profile created with adjustments
(`development_photo`); and a main sidecar **modified** into one (`became_development`,
2026-10-31: the XMP rewritten by darktable, then `.rrdata` and RawTherapee / ART profiles
filled after the rating that created them; without it the stack only saw them when the
folder was reopened). A ratings-only sidecar stays a plain sidecar change.

`FolderWatch::sync()` takes the current state as reference without signalling anything:
after a change made by `tri` itself (rating, rename, trash, folder reread), already taken
into account. The scan is made by the watch thread, right away, and `sync()` returns
without waiting (2026-11-16: scanned in place, every rating set on an iCloud mount froze
the interface); a scan started before the request is made again.

## In the interface

- changed images: the folder is reread, the selection stays on the same image; message
  "folder reloaded" in the status bar;
- sidecars only: `NoteBook::reload_sidecars` rereads the ratings of only the images
  concerned (`IMG.RAF.xmp` → `IMG.RAF`, `IMG.xmp` → `IMG.RAF` and `IMG.JPG`) and returns
  those that really changed: nothing when `tri` has just written them. The ratings filter
  and the stack covers are then updated. In the interface, **off its thread** since
  2026-11-25 (the last known disk access left there: a cold NAS or iCloud froze the
  window): `plan_reload` picks the images, without disk; `SidecarReload::read` reads in a
  separate thread; `apply_reload` applies, except to images rated in `tri` meanwhile (their
  newer rating wins) or of another folder opened since. Sidecars arriving during a reread
  are reread after it.

Watching restarts with each folder opened, or if the interval changes in the settings.
Its starting state is taken with the ratings, in the background (`folder::Loading`), then
given to `FolderWatch::start_from`: taken when the watch started (`start_depth`), it was
one disk access per file in the interface thread (issue #15).

## Back in the window, and developments redone (2026-12-30)

User feedback: a development refined in darktable, with `tri` left open, only showed its
new render after the grid's shown render was changed. Two additions:

- **Sidecar changed elsewhere: the grid batch starts again**
  (`TriApp::sidecars_changed_elsewhere`). The stale render was forgotten, but only a
  change of render or folder restarted the batch that redoes it. What is up to date is
  not redone.
- **`FolderWatch::check_now()`**: a scan right away, without waiting for the interval or
  the spacing of a slow drive; the scan that confirms the change (stable folder) follows
  after one interval at most. The interface calls it when the window **gets the focus
  back**: one often returns from a program that has just written sidecars, and on a NAS
  the next scan could be tens of seconds away.
- **`[gui.grid] develop_unfocused`** (true by default): unchecked, the grid batch waits
  until the window has the focus (`TriApp::auto_develop`), to leave the resources of a
  small machine to the program one is working in; a batch already started finishes.

## Changed development or changed rating (2026-12-17)

`Changes::redeveloped`: among the modified sidecars, those whose development is no longer
the previous one. The watching thread reads the known render fingerprint
(`develop::known_render_stamp`) before forgetting the stamps, then computes it again
(`develop::render_stamp`, reading the sidecar off the interface thread). A sidecar never
rendered nor shown, or deleted, is not in it. The interface uses it to announce a cover
redone elsewhere (`doc/en/developments.md`).
