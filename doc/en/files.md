# Module `tri::files` — actions on files

Rename, delete (trash), reveal in the file manager, open in an external editor (first batch
requested on 2026-10-17). All the work is in the engine: the interface (`gui/src/files.rs`)
only handles input and confirmation, and the command line offers the same actions.

## Principle: an image never travels alone

- Its **XMP sidecars** always follow it: without them, its notes would be lost, or later
  attributed to another image with the same name.
- Its **clones** and the **settings of development software** follow it too
  (2026-10-29: a darktable clone stayed behind the moved image): darktable clones
  `IMG_01.RAF.xmp`, `IMG_02.RAF.xmp`… (a sidecar of a real image `IMG_01.RAF` stays with
  it), RawTherapee `IMG.RAF.pp3`, ART `IMG.RAF.arp`, Capture One
  `CaptureOne/Settings…/IMG.RAF.cos` (copied or moved into the same subfolder of the
  destination, renamed in place). `xmp::SidecarIndex::companions` gathers them; ratings
  are still read from the image's own sidecars only. Lightroom virtual copies live only in
  its catalogue: nothing to carry along. RapidRAW `IMG.RAF.rrdata` follows too
  (2026-10-30), with its virtual copies `IMG.RAF.<id>.rrdata`.
- A **darktable clone** shown in the grid (see `media.md`) is never split from its image
  (user's choice, 2026-10-30: "tri cannot split versions"): copying, moving or renaming it
  acts on the original, and all its clones follow (`Mer_01.RAF.xmp` after renaming
  `IMG_01.RAF` to "Mer").
- **Two-level deletion** (decided 2026-10-30, see `developments.md`): deleting a
  **development** (virtual path, `developments::get`) never touches the photo. A darktable
  clone, a virtual copy or the main RapidRAW development lose their file
  (`Development::own_file`, trash); the main darktable development shares `IMG.RAF.xmp`
  with the photo, so the XMP is **rewritten without the history**
  (`xmp::strip_darktable`, `developments::Rewrite`), the notes stay, and the photo is an
  image without development again. Deleting the **photo** (Ctrl+Delete, `dd`; from a
  development, `media::source`) takes everything: pair, sidecars, clones and copies. The
  photo and its main development requested together: nothing to rewrite, the XMP goes
  with it.
- The other image of its **RAW+JPEG pair** (same name apart from the extension, ignoring
  case) follows it too, by default (`[files] pairs = true`), as for notes: you reject a
  photo, not a file. The **Delete** and **Copy / move to…** dialogs have a "with the other
  file of the pair" checkbox when the selection brings in other files (`adds_pairs`,
  2026-10-21: deleting all the JPEGs of a RAW+JPEG shoot took the RAWs with them);
  unticking it updates the list.
- A **shared** sidecar (`IMAGE.xmp`, Adobe convention, common to the RAF and the JPG) is
  only touched if all the images using it are. Without pairs, renaming the RAF alone
  **copies** this sidecar under the new name (both images keep their notes); deleting the
  RAF alone leaves it in place.

## Prepare, then act

Each action is prepared first, to show the list of affected files before acting, and so
that foreseeable errors happen before the first modification.

| Function | Role |
|---|---|
| `adds_pairs(images) -> bool` | do the pairs add files (the other image not chosen)? |
| `group(images, pairs) -> Group` | images (pairs included), sidecars, clones and settings of their own (`sidecars`), shared sidecars left alone (`shared`) |
| `plan_rename(image, new_stem, settings) -> Result<Rename>` | new paths (`moves`) and copies of shared sidecars (`copies`); refuses an empty name, one with `/` or `\`, `.` / `..` (`InvalidName`) or one already taken (`Exists`); changing only the case is allowed |
| `rename(&Rename)` | executes; never overwrites (checked again just before each file); on an error, what was renamed is put back and the copies deleted |
| `plan_delete(images, settings) -> DeletePlan` | files to delete (`group`) and darktable XMP to rewrite without their development (`stripped`) |
| `delete_plan(&DeletePlan, trash, progress) -> Deleted` | rewrites, then deletions; `Deleted`: trashed files and rewritten sidecars (`history::Step::Developments`) |
| `delete(&Group, trash)` | trash ([`trash`](https://crates.io/crates/trash) crate) or permanent deletion |
| `reveal(path)` | file manager, file selected |
| `open_dir(dir)` | the folder itself opened in the file manager (`open`, `explorer`, `xdg-open`; `open_dir_command` tested without launching anything): "Open in Nemo / Finder" in a folder's right-click menu, `core.folders.open_in_manager` (2026-12-05) |
| `editor_command(editor, files)` / `open_with(editor, files)` | external editor (command built separately, to be tested without launching anything); programs launched without input or outputs (their traces do not go to the terminal of `tri`) |

Renaming keeps the extension: the name is typed without it. `IMG.RAF`, `IMG.JPG`,
`IMG.RAF.xmp`, `IMG.xmp` become `NOUVEAU.RAF`, `NOUVEAU.JPG`, `NOUVEAU.RAF.xmp`,
`NOUVEAU.xmp`: each name loses its first characters (the old name) in favour of the new
one, which covers both sidecar conventions.

The preview cache is indexed by path: a renamed image is recomputed; the entries of the old
name become orphaned (1:1 previews are size-limited, the rest is cleared with
`tri --clear-cache`).

## Per system

| | Reveal | Trash | Default application |
|---|---|---|---|
| macOS | `open -R` | Finder (via `trash`: "Put Back" works) | `open` |
| Linux | `org.freedesktop.FileManager1.ShowItems` through `gdbus` (Nautilus, Nemo, Dolphin…), otherwise `xdg-open` of the folder | freedesktop specification | `xdg-open` |
| Windows (untested) | `explorer /select,` | system recycle bin | `cmd /C start` |

Launched programs are not waited for; a thread reaps their exit (no zombie process).

## Settings (`[files]`)

| Key | Default | Role |
|---|---|---|
| `pairs` | `true` | the RAW+JPEG pair follows |
| `trash` | `true` | trash; `false`: permanent deletion |
| `editor` | `[]` | program then arguments, `{files}` replaced by the files (appended at the end otherwise); empty: default application |
| `allow_actions` | `false` | the interface may rename, copy, move and delete images and folders |

Editor examples: `["darktable"]`, `["/Applications/darktable.app"]` (macOS: a `.app`
application is opened through `open -a`, its arguments after `--args`),
`["gimp", "{files}"]`; `{file}` is the same as `{files}`.

**In the settings window** (2026-11-04, the user's idea: a TOML list to type was not for
everyone): "System application" (empty list; below, for information, the one the system
picks for a RAW and a flat image of the open folder, `files::default_app`: `NSWorkspace`
on macOS, `xdg-mime` and the `Name=` of the `.desktop` launcher on Linux, nothing on
Windows for now) or "Other application": a program (Browse…, opened in the applications
folder) and its arguments on one line (`split_args` / `join_args`, quotes for an argument
with spaces), `{files}` by default; "Program not found" if neither the path nor the
`PATH` knows it.

**Actions forbidden by default** (user's choice, 2026-10-30). A development software
(darktable, Lightroom, Capture One…) keeps images in its library or catalogue and expects
them where they are: renaming, moving or deleting them from `tri` makes it lose them.
Without `allow_actions`, the interface greys these actions out (tooltip: how to allow
them) and a shortcut says so in the status bar; a "File actions" checkbox in the right
panel (Grid) allows them and writes it to the configuration. When allowed, the dialogs
that rename, move or delete say so (copying breaks nothing). The choice is the same for
everything, images and folders, without looking at sidecars (detection from XMP files was
dropped: `tri` writes some itself for ratings, the rule became confusing). Not affected:
creating a folder, offloading a card, the command line (a typed command is an explicit
choice).

## Command line

```sh
tri --rename <image> <nom> [--dry-run]
tri --delete <image>... [--permanent] [--dry-run]
tri --reveal <image>
tri --edit <image>...
```

## Tests

Unit (`src/files.rs`): group of a pair with its two sidecars, shared sidecar kept without
pairs, invalid names, editor command (`{files}`, appended at the end, default application),
encoded URI. Integration (`tests/files.rs`), on temporary files: renaming a pair and its
sidecars with the notes read back, taken name refused without changing anything, shared
sidecar copied, case-only change, (permanent) deletion of the pair and its sidecars
without touching the rest. The real trash test is `#[ignore]`: it puts a file in the
user's trash.

## Copy / move to a folder (2026-10-18)

`plan_transfer(images, dossier, mode, réglages)` prepares, `transfer(plan, progression)`
executes. As for renaming, the **pair** (`[files] pairs`) and the **XMP sidecars** follow,
under the same name; a sidecar shared with an image that stays (`IMAGE.xmp` of a pair of
which only one image leaves) is **copied**, never moved: both images keep their notes.

- **Never overwrite**: a name already present in the destination makes the plan fail,
  before any write. A missing destination, or the source folder: refused too.
- **Verified copy**: written under a temporary name (`.NOM.tri-tmp`), read back and
  compared with the original (BLAKE3, as for offloading), **modification date kept** (it
  decides between the two sidecar conventions, see `xmp.md`), then renamed.
- **Move**: a simple rename on the same volume; to another volume (disk, card, NAS:
  `CrossesDevices`), verified copies of **all** the files, then deletion of the originals,
  never before.
- **On an error**, what was done is undone (copies deleted, renames put back).
- Recent destinations: `recent_destinations` / `remember_destination` (`destinations` file
  in the data folder, at most `[files] recent`, vanished ones omitted). Input completion:
  `complete_dir` (subfolders, case ignored, hidden ones only after a ".") and
  `common_prefix`.
- Command line: `tri --copy|--move <image>...|<dossier> --to <dossier> [--no-cache]
  [--dry-run]`.
- **The cache follows** (#508, 2026-11-25): the previews, renders and analyses already
  computed follow the copied or moved images (a card copied by hand, a selection filed
  elsewhere) instead of being computed again. A cache entry's name comes from the file's
  name, size and date and the settings, not from its folder: a `tri` copy (date kept)
  finds the same names, and `preview::carry` copies (or moves) the entries into the new
  folder's storage (`Cache::carry`), in the copy's thread, with the copies for the grid.
  A developed render follows only if its sidecar does (its state is in the key).
  "Bring the previews already computed" checkbox in the dialog (offered value:
  `[files] carry_cache`), `--no-cache` on the command line. A moved folder keeps its
  "Bring the cache" checkbox (its whole storage follows).
- Interface: `y` (copy, vim's *yank*) and `Ctrl+X` (move, "cut"; `x` deletes, as in vim),
  on the selection, and right-click buttons; dialog with a field (Tab completes; recent
  destinations in the field's list, up / down arrows to choose, like the suggested folders; missing folder created if only one level is missing), copy / move
  toggle, progress during the copy (in a thread: the window stays alive). "Continue in
  the background" (2026-10-25, issue #72) closes the dialog: the copy goes on, its
  progress is in the status bar (a click reopens the dialog), the end is announced there
  and the folder read again; the other dialogs (rename, delete…) stay usable, and several
  copies can run that way (`TriApp::background_transfers`).

## Copy / move a folder (2026-10-20)

`plan_transfer_dir(dossier, dest, mode)` prepares the copy or move of a whole folder,
subfolders included (`DirTransfer`: files, subfolders to create, target `dest/nom`);
`transfer_dir(plan, progress)` executes it. `tri`'s cache kept in the folder
(`.tri/cache`, #55, #378) does not follow: it is recomputed, and its temporary files came
and went during the copy (#157: "No such file"); after a move to another volume, the one
left in the source is removed. The rest of `.tri/` (the folder's data: filters, sliders,
covers, ratings memory) follows; a `.tri/` holding only the cache is not recreated.

- **Refused**: a folder into itself or one of its subfolders (`IntoItself`), where it
  already is (`SameFolder`), over a folder with the same name (`Exists`).
- **Move on the same volume**: a single rename, instantaneous.
- **Another volume, or a copy**: subfolders created, verified copies of each file (as for
  images); for a move, the originals only go afterwards, and the emptied subfolders with
  them. A file that appeared in the source in the meantime stays there, with its folders.
  On an error, what was written is removed.
- **Undoable** (`history::Step::TransferDir`): a move goes back to its place; a copy is
  only removed as it was left (nothing added or modified since).
- Interface: folders panel, `Ctrl+C` (classic) / `y` (vim) and `Ctrl+X`, or right-click
  "Move to…" / "Copy to…"; the same dialog as for images. **Drag and drop**: a folder, or
  images from the grid (the selection if the dragged image is part of it), dropped on a
  folder of the panel open this dialog, filled in, which always asks for confirmation; copy
  by holding **Option (⌥)** on macOS (as in the Finder; Ctrl + click is the right click
  there), **Ctrl** elsewhere (Nautilus, Explorer). What is being dragged, and whether it is
  copied or moved, is written under the pointer. Places (volume, home folder, root) do not
  move.
- Dialog (user feedback of 2026-10-20): title without a verb ("Folder "Séance" to…", "3
  images to…"), the Move / Copy choice, and **Confirm**: the verb appears only once. Recent
  destinations compared as paths (`~/Images/` completed by Tab and `~/Images` no longer
  make two lines). **To do**: offer to **merge** when the destination already contains a
  folder with the same name (refused for now).

## Trash and undo (2026-10-18)

`delete` returns the trashed files (`Trashed`: original location, and what is needed to find
them again), `untrash` puts them back (see `history.md`). On macOS, moving to the trash goes
through `NSFileManager` (exact location returned) rather than through the `trash` crate,
which does not provide it.

`delete_plan` rewrites the XMP first (`Rewrite::apply`: re-read just before; a sidecar
changed between the dialog and the confirmation, by darktable for instance, stops
everything with `FileError::Changed` and puts back the ones already rewritten), then
deletes the files. The progress counts both.

`delete_with_progress(&Group, trash, progress)`: the same, with (done, total) after each
file. The interface runs it in a separate thread, with a bar in the dialog (2026-10-24,
issue #43: a hundred images to the trash froze the window). On Linux and Windows, the
files go one by one, then the trash is read only once (indexed by original location) to
find what is needed to take them out again.

## Folders (2026-10-18)

`create_dir(parent, nom)`, `rename_dir(dossier, nom)` (same parent; the case alone can
change), `dir_contents` (files and subfolders, for the confirmation),
`delete_dir(dossier, corbeille)` (all the content; to the trash, with what is needed to get
it back out). Names checked as for images (`check_name`). Undoable (see `history.md`).
In the interface (`TriApp::after_folder_change`), background work follows: open folder
deleted, it closes and its computations stop; subfolder deleted with "Subfolders" on, its
images leave the list; darktable renders of a deleted folder, interrupted (2026-10-25).

## Several folders at once (#606, 2026-11-26)

Asked by the owner: delete or move several folders without taking them one by one. The
selection lives in the engine (`places::Tree`: `toggle_selected`, `select_range`,
`toggle_visual`, `clear_selection`, `acting`); the interface only draws it.

- **Mouse**: Cmd/Ctrl+click adds or removes a folder (on the first one, the open
  folder, highlighted, joins the selection too, as in the Finder), Shift+click selects the range from
  the last one clicked (otherwise the open folder); neither opens the folder. A plain click opens the folder and ends
  the selection. Chosen folders have the accent background; the folder shown in the grid, a neutral
  grey one (accent if it is chosen too), so the two are not confused.
- **The grid shows their union** (feedback of 2026-11-28) as soon as two folders are
  chosen: a virtual folder, like "All photos" (`folder::chosen_dir`, `Folder::union`: each
  read like an open folder, subfolders per the checkbox, a photo seen twice kept once; an
  unreadable folder left out), titled "Chosen folders", neither watched nor remembered
  for the next start; "Show in its folder" opens a photo's real folder from there. The
  selection down to one or cleared (Escape) goes back to the folder before; opening
  another folder leaves the union (`TriApp::sync_chosen_folders`, which only follows
  changes of the selection).
- **Keyboard** (the panel has the keyboard, leader then `h`): the same actions as in the
  grid, `core.select.toggle` (Space) and `core.select.visual` (Shift+Space: moving selects
  the range); `core.view.back` (Escape) clears the selection first.
- **What is acted on** (`Tree::acting`): the selection if there is one, otherwise the
  pointed row; never a place (volume, home folder, favourite at the top), which cannot be chosen
  anyway; a folder whose
  parent is also chosen goes with it. Right-click or drag on a chosen folder: the whole
  selection; on another one: that one only.
- **Delete**: one confirmation with the names and the total contents, `delete_dirs` (to the
  trash at once: one undo step, `Step::Trash`).
- **Copy / move to…** and drag and drop: one dialog ("2 folders to…"), one plan per folder
  (`plan_transfer_dir`), run one after the other with a single progress; one undo step
  (`Step::Many`, undone in reverse order). Favourites, sorting data and the
  index always follow each moved folder; the cache only when "Bring the cache along" is
  ticked (review of 2026-12-14: unticked, the sorting data and the index stayed behind
  too).

## Batch rename (#439, 2026-11-14)

Several photos selected (marked), `F2` or "Rename" in the right-click dialog opens the
batch rename: a **template** of fields in braces (`tri::naming`), the **first number**,
and the live list "old becomes new". Decided with the owner:

- fields: `{date}` (capture, `2026-11-14`), `{time}` (`153012`), `{name}` (original name),
  `{n}` counter (`{n:3}` = `001`), `{folder}` (folder name in full,
  `2026-11-14_Bleu_Jaune`), `{folder_short}` (without its leading date: `Bleu_Jaune`;
  split on 2026-11-15 at the user's request, `{folder}` lost the date), `{camera}` (camera model); in a value, `/`,
  `\` and `:` become `-`, blanks `_`. The fields under the template are buttons adding
  them at its end. `{date}`, `{time}` and `{camera}` are read from the files in the
  background when the dialog opens (`naming::Fields::read`, ~10 ms per RAW);
- the counter follows the **grid order** (sort by capture date first for a
  chronological numbering);
- a photo counts once: its RAW+JPEG pair, its sidecars and its darktable clones follow
  as for a single rename (`files::photos`, `files::plan_batch` built on `plan_rename`);
- **conflicts refused and shown**: a name already taken, given to two photos (compared
  without case), or a field without value (no capture date) is written in red on its
  line, and "Rename" stays greyed; nothing is overwritten, nothing renamed halfway;
- one history step ("3 photos renamed"), undone at once; the marks follow the new names;
- the template offered the first time is `[files] rename_template`
  (`{date}_{folder_short}_{n:3}`), then the last one used in the session.

Renaming another photo's current name (shifting a numbering by one) is refused like any
taken name: rename through an intermediate template.
