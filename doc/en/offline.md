# Available offline (`tri::offline`, #640)

Away from home with the laptop, the NAS is not mounted, the external disk is not plugged
in. A folder marked **available offline** can still be **browsed**: the folder panel, the
grid, full screen, filters on the notes, and **rating** or **editing its versions**
(written when the drive comes back). Nothing else that needs the file itself: RAW render,
100 %, new analyses, export, file actions.

Steps 1 to 3 of #640: browsing, the folder prepared before leaving, ratings and versions
changed offline.

## Marking a folder

Right-click on a folder or a place in the panel, **Preferences**: **Available offline**
(ticked on the right when on; action `core.folders.offline`, no default key). Its
subfolders follow: a subfolder of a marked folder shows it ticked and greyed. A small disk next to the name shows where the mark
is.

The marks live in the `offline` file of the data folder (`[data] dir`), one path per line
(`offline::marked`, `offline::set_marked`). Marking a folder above other marks replaces
them; marking inside a marked folder adds nothing.

## Prepared before leaving (step 2)

Ticking **Available offline** prepares the folder at once, in the background (a line in
the status bar, with its stop button; `compute_tasks::Target::Offline`):

1. the folder and its subfolders (`[index] walk_depth` levels) are recorded in the index,
   even those never opened, with the notes and versions read from their sidecars
   (`index::note_sort_data`): they can be browsed offline too. Each folder is recorded as
   soon as it is read (a drive leaving in the middle keeps what was read), and the status
   bar counts the folders read until the previews start. NAS system folders (`@eaDir`…)
   are left out. The open folder keeps computing meanwhile (no pause, unlike other chosen
   computations);
2. their missing thumbnails and previews are computed (`compute::Kind::Previews`: camera
   preview for a RAW, standard preview for a flat image); what is already there is
   skipped;
3. when their cache is kept on the disk itself ("tri's data on this drive", #378), it is
   copied into the central cache (`Cache::copy_to_central`, not the 1:1): otherwise it
   would leave with the disk.

When the drive of a marked folder comes back, the folder is prepared again (photos added
elsewhere meanwhile): only what is missing is computed.

## Drive mounted but slow

A folder already seen whose drive is there but slow (NAS over Wi-Fi, iCloud): past the
waiting time (`[gui.folders] open_wait_ms`), its grid shows at once the list from the
**last visit**, taken from the index (`Folder::known`: photos, developments, notes;
thumbnails and previews from the cache), with a word in the status bar. The walk of the
drive goes on; its list replaces the index's **in place** (photos added or gone since,
selection and view kept), then the folder is recorded in the index as usual. Until then,
**nothing is written** on the index's word: ratings, versions, file actions and undo are
refused, the status bar says why (`TriApp::provisional`). A folder the index does not
know opens as before.

## Absent, not gone

`offline::is_absent(dir)`: the folder does not exist and its volume is not there either
(`purge::gone` is false: unplugged disk, share not mounted), or it is an **empty mount
point** (an NFS share not mounted leaves its folder empty). A folder deleted from a disk
that is there is gone, not absent.

`offline::is_offline(marks, dir)`: covered by a mark (`offline::covering`) and absent.

The folder panel checks the marks **in the background** (`Tree::check_absent`, one check
at a time; feedback of 2026-12-08): an NFS share mounted `hard`, network cut, makes every
access wait forever, and the window froze on F5. A check stuck that way blocks its own
thread only; the section follows when the answer arrives. On Linux, mounting such a share
with `soft,timeo=50,retrans=2` (and `x-systemd.mount-timeout=10` with an automount) makes
the accesses fail after a few seconds instead.

## Where things come from

| What | From |
|---|---|
| Subfolders (panel) | the index: folders of the known photos and folders seen (`Index::subdirs`) |
| Photos of a folder | the index (`Folder::offline`), on the depth of the "Subfolders" box |
| Notes (stars, flag, colours) | the index (`Index::notes_in`, recorded while the folder was there) |
| Developments (darktable clones, RapidRAW copies, Greycard versions…) and their notes | the index (`Index::developments_in`, recorded when the folder is walked); the fingerprint of their render too (`develop::seed_render_stamps`): their developed preview in the cache is found again |
| Versions (`tri:Versions`) | the index (`Index::versions_in`, recorded each time the sidecar is read or written); read and written offline through `journal::offline_versions` and `journal::record_offline_versions` |
| Thumbnails, previews, analyses | the cache: their keys use the size and date known to the index (`cache::seed_stamps`), the file is never read |

The index records every folder opened (see [index.md](index.md)): a folder must have been
opened once, drive present, to be browsable offline. A folder opened while its drive is
away is never written to the index (nothing is forgotten): `index::seen` skips a folder
where no photo could be read.

## In the interface

- **Folder panel**: an "Offline" section lists the marked folders whose drive is away,
  their name dimmed (it follows the theme), with the reason on hover. Their subfolders
  come from the index.
- **Grid**: the thumbnail is **never dimmed** (it is judged like the others); a thin frame
  around it tells it apart, and its hover says why. The same in "All photos" for the
  photos of a marked folder.
- **Full screen**: the preview the cache kept, with "offline" in the status bar.
- **EXIF panel**: "Offline: its drive is away…" instead of a read error.
- **Ratings** (stars, flag, colours; the RAW+JPEG pair follows): shown at once, kept in
  a journal until the drive comes back (see below), not in the undo history.
- **Versions** (new, changed, deleted, default; undoable as usual): on the preview the
  cache kept, kept in the same journal.
- **Refused** (`Action::needs_files`): file actions (rename, move, copy, delete, reveal,
  external editor), export (versions included), send, developments, computations. Their
  buttons are greyed, with the reason on hover; from the keyboard, the status bar says
  why.
- **Drive back** (volume monitor, or F5): the open folder is read again from the disk
  (`TriApp::follow_offline`); the drive leaving does the reverse.

## Ratings and versions changed offline (step 3, `tri::journal`)

A rating on an offline photo goes into a journal of the data folder
(`offline-notes.json`): for each photo, its ratings **before** (those known at the first
offline rating) and **after** (the last one set). They are shown over the index's (the
grid, "All photos") and survive a restart.

Its **versions** too: the `tri:Versions` list before and after, in the same entry.
Reading or writing that list (`xmp::read_list_of`, `xmp::write_list`) goes through the
journal while the photo is offline: the rest of tri (cropping, default version, undo)
sees no difference. The main darktable development shares its photo's list
(`journal::versions_key`).

When the drive of a marked folder comes back (or at launch, the drive already there), an
**Offline changes** dialog lists its photos: ratings and number of versions set offline,
on the disk now, and what will be written. Each photo is merged **field by field**
(`journal::merge`, as in [reconcile](notes.md)): a field changed on one side only is
taken; changed on both sides differently (rated elsewhere meanwhile, in darktable…), it
is a conflict, the disk's value kept unless the offline one is clicked. Versions are
judged as a whole: the disk's list unchanged since leaving, the offline one is written;
changed elsewhere too, it is a conflict, settled by a click as well. A box per photo
(unticked: dropped); **Apply** writes in the background (`journal::write_all`: ratings
like a rating set in tri, then versions), **Drop** (confirmed by a second click) empties the journal of these photos,
**Later** keeps everything for next time. A photo that cannot be read, or whose own
sources disagree, stays in the journal.

## Cache purge

The automatic purge (`purge::run`, [purge.md](purge.md)) never touches the cache entries of
a marked folder, even unused for a long time. Clearing the cache by hand still does.
