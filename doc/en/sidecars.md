# Module `tri::sidecars`: the formats of the notes sidecars

Requested by the user on 2026-10-31: when an image is rated, the rating must go to
**every sidecar known** for it, each software reading its own. Rating in `tri` is then
enough: darktable (XMP) and RapidRAW (`.rrdata`) follow, even on an image never opened in
either. A format is an implementation of the `Format` trait, and the `formats()` list (a
"vector of trait objects"): the XMP ([xmp.md](xmp.md), read by darktable, Lightroom,
Capture One, digiKam…) and RapidRAW's `.rrdata` ([rrdata.md](rrdata.md)), and since
2026-10-31 the RawTherapee (`.pp3`) and ART (`.arp`) profiles, one `sidecars::Profile`
format ([pp3.md](pp3.md)), with their `[sidecars.rawtherapee]` and `[sidecars.art]`
sections.

## The `Format` trait

- `id()`: `"xmp"`, `"rrdata"` (command line); `engine()`: the software reading it, when
  there is only one (the XMP is shared); `owns(sidecar)`: from the name.
- `existing(image, index)`: the photo's sidecar of this format, from `xmp::SidecarIndex`
  (one listing of the folder, no disk access per image: issue #15); `new_path(image,
  convention)`: where to create it when missing.
- `read`, `write` (the rest of the file kept, see each format), `create` (notes only: for
  the `.rrdata`, null adjustments, like RapidRAW for an image rated without being
  developed).
- `of(sidecar)`: a sidecar's format from its name; `by_id(id)`: by format id (`rrdata`) or software id (`rapidraw`).

## When to create a missing sidecar: `[sidecars.<software>]`

An **existing** sidecar always receives the notes. A **missing** one is created according
to `create` in the software's section (`[sidecars.rapidraw]`, `SidecarSettings`):

| `create` | Created when rating |
|---|---|
| `"auto"` (default) | if the software is installed on this machine, or if the folder already has some of its sidecars |
| `"always"` | always |
| `"never"` | never: on demand only (below) |

The XMP is always created (convention `[xmp] sidecar`). `SidecarSettings::creates(installed,
in_folder)` gives the ids to create; the note book takes them through
`NoteBook::set_creates` (interface: software found by `develop::Developers`,
`NoteBook::has_format` for the folder). A user without RapidRAW therefore never sees a
`.rrdata` appear.

## On demand: `NoteBook::generate`, `tri --sidecars`

For a software used only occasionally (`create = "never"`), one generates what it needs
when needed: `NoteBook::generate(images, formats, dry_run)` creates, for the photos that
have notes, the sidecars of the requested formats they do not have yet, with their notes;
developments, images without notes and those already equipped are skipped (`Generated`:
created, unchanged, skipped, errors). Command line: `tri <folder> --sidecars
rapidraw|xmp|all [--rewrite] [--dry-run]` (`--rewrite`: the ratings are also rewritten
into the existing sidecars, the rest kept, an unreadable file recreated;
`Generated::rewritten`). In the interface (2026-10-31): action `core.file.sidecars` (no
default key), a "sidecar" icon in a thumbnail's right-click dialog (the selection) and
"Generate the sidecars…" in the open folder's right-click menu; the dialog
(`SidecarsDialog`) offers "every software" or one format ("RapidRAW (.rrdata)", "XMP"),
**installed software only** (XMP always; feedback of 2026-10-31, like the render list), a
check box "Also rewrite the existing sidecars" (with a warning: their ratings only, the
rest is kept), announces how many will be created, rewritten, left alone or skipped (dry
run), then writes; the summary goes to the status bar, and the "auto" policy is applied again (the
folder now holds that format).

## Deleting a software's sidecars: `EngineSidecars`, `tri --remove-sidecars`

For software you no longer use (#659, 2026-12-05), `EngineSidecars::find(engine, photos)`
lists its sidecars for the given photos, in three groups:

- `notes`: **rating-only** sidecars (`.rrdata` without adjustments, `.pp3` / `.arp`
  reduced to `[General]`) whose ratings are all in the photo's XMP too: deleting them
  loses nothing;
- `kept`: rating-only sidecars that say something the XMP doesn't (rated in the software,
  never read back by `tri`): **never offered** for deletion;
- `developments`: its developments (`developments::of`, as found when the folder was read).

`EngineSidecars::plan(developments)` gives a `files::DeletePlan`: the rating-only
sidecars, and with `developments` their files too (clones, virtual copies, the RapidRAW
`.rrdata`, the RawTherapee / ART profile) or, for darktable's main development, its XMP
rewritten without the history (ratings kept, `developments::Removal`). **The XMP of a
photo is never deleted** (it carries the ratings for `tri` and the other software);
darktable has no rating-only sidecar of its own. `files::delete_plan` runs it (to the
trash, undoable in the interface). Command line: `tri <folder> --remove-sidecars
rapidraw|rawtherapee|art|darktable [--developments] [--dry-run]`, to the trash according
to `[files] trash`.

In the interface: the **"Purge the sidecars of a software"** dialog
(`files::RemoveSidecars`). **Right-click any folder** of the panel › "Purge the sidecars
of a software…", or the palette (`core.file.sidecars_remove`, no default key) on the open
folder: that folder, "Subfolders included" ticked by default. The menu entry is
**greyed when there is nothing to purge** (`sidecars::probe`, checked when the menu opens:
file names only, plus the head of an XMP for darktable, within `[places] read_wait_ms`;
not known in time, it is offered). The sidecars of every
software are looked for at once in the background (`EngineSidecars::find_in`, one walk,
progress, stopped when the dialog closes); its list then shows **only the software that
has sidecars there**, the first inactive one chosen (darktable last), another one chosen
without searching again; then it says how many rating-only sidecars go and how many are kept, offers
"Also delete its developments" (unticked by default, warning when ticked), and recalls
that the XMP is never deleted; to the trash, one undo step.

**When you disable a software in the settings** (`[develop] <software>` emptied,
`DevelopSettings::disabled_by`) the same dialog opens on **the folders tri knows** (the
index of "All photos", `SeenDirs::roots`: no search of the disk), the local ones only, a
box "Include network disks" adding the folders on shares (`places::on_network`); the
dialog recalls that other folders are purged by right-click. Without any known folder, a
word in the status bar. **Never because a software is not found** (software isn't on
every machine, an unplugged disk hides an AppImage).

## Offered by themselves: missing sidecars (#659)

- **When a folder opens** (its ratings read): if rated photos lack the sidecar of an
  **active** development software whose `create` is not `"never"`, the "Generate the
  sidecars" dialog opens by itself (`TriApp::offer_missing_sidecars`), titled "Missing
  sidecars in …", with "Later" (not again this session) and "Don't ask again for this
  folder" (kept in the folder's data, `tri::store` key `no-sidecar-offer`).
  `[sidecars] ask_missing = false`: never. The count comes from what the note book
  already knows (dry run of `NoteBook::generate`), no extra disk reads.
- **When a software is enabled again in the settings** (`[develop] <software>` from
  `""` to Auto or a path): "<software> enabled again: create its sidecars?"
  (`files::CreateSidecars`) for the rated photos of the folders tri knows on local disks
  (index, as for the purge; network disks on request): the count first, then the
  creation, both in the background (`sidecars::generate_in`, progress), the status bar
  gives the summary. darktable has no own sidecar: nothing to offer.

## A `.rrdata` without adjustments is not a development

RapidRAW writes an `IMG.RAF.rrdata` as soon as an image is rated, with null adjustments
or only its `baselineExposure` marker; `tri` creates the same. That file is only a notes
sidecar: `rrdata::is_development` (adjustments other than empty) decides, and
`developments::find` makes an `IMG@rr.RAF` development only of a `.rrdata` that develops
(a virtual copy always is one). No "1 dev." stack for a merely rated photo.

## In the note book (`notes.md`)

A photo has **several sidecars** (`Entry::sidecars`, the most recent first: read; all
written); a development has only its own. `edit` writes the existing ones then creates
the missing ones of the active formats; undo (`write_only`) writes only the existing ones.

**Missing or disabled software** (2026-12-12, user feedback: Greycard uninstalled, its
`.gcd` still disagreed with the XMP): its own sidecars no longer count, neither read nor
written (`sidecars::set_inactive`, `note_formats`; `notes::notes_sidecars`). The XMP
always counts. The interface sets them as soon as it knows the software
(`TriApp::sync_inactive_engines`) and reads the folder again if needed; the command line
before reading notes (`note_engines`). Installed or enabled again, it counts again. Its
developments are already hidden from the grid; one of them chosen as the cover gives way
to the default cover (`TriApp::photo_cover_level`), the choice being kept for its return.

## Tests

`sidecars.rs`: format from the name, creation policy from the setting, the installed
software and the folder; a software's sidecars told apart (rating-only, kept because they
say more than the XMP, developments) and planned for deletion, never the XMP. `notes.rs`: rating a photo writes its XMP **and** its `.rrdata`;
a missing `.rrdata` is created when the policy says so, not otherwise; `generate` creates
the missing ones of rated photos only, dry run included. `developments.rs` / `media.rs`: a
`.rrdata` without adjustments makes no development.
