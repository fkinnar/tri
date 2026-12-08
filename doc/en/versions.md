# Module `tri::versions`: crops of a photo

Decided on 2026-10-19 with the user, first piece of the "post-development" (see
`CLAUDE.md`). A photo can have several **versions** (9:16 story, 4:5 post…). They are crop
**instructions**, never copies: correcting the development is enough, all the versions
follow at export.

**One concept, "Version"** (2026-11-07, the user's feedback: crop and version were
mixed up): a version is a frame (crop, ratio) with an **optional** export preset; a "crop
alone" is a version without a preset. The interface says "Version" everywhere ("New
version", "Version presets"); "crop" still finds the action in the help and the palette.
Ids `core.version.*` (`core.version.new`, `.next`, `.prev`, `.save`, `.ratio.*`…); the old
ones (`core.view.crop`, `core.view.version_next` / `_prev`, `core.crop.*`) are still
accepted in `[keys]` (`actions::renamed_id`). Internal code names (`crop.rs`,
`Action::Crop`) and TOML keys (`[versions.presets]`, `[gui.crop]`) unchanged.

## User decisions

- **You crop what you see**: darktable's developed image (on top of its own crop, if any),
  LibRaw's RAW render, or the camera JPEG (`Source`). The user's practice: not cropping in
  darktable, and cropping in `tri`.
- **No straightening** (fine rotation): that is darktable's job. It may come later, in
  another tool, to keep interfaces simple and dedicated to one task.
- A version has a **name**, a **frame**, a **ratio**, and optionally an **export preset**.
  The latter only pre-fills the export dialog, which remains editable.
- Grid: a **badge** ("3 versions") on the thumbnail, not one thumbnail per version, so as
  not to clutter the grid. Since #647, the thumbnail can show **one** version of the
  photo (the default version or the latest, see "Shown version" below).
- Cropping: the photo shown large, the adjustable frame (free or with a fixed ratio) and a
  **translucent grey veil** around it. Ratio and orientation can be set **with the mouse
  too**. Shortcuts depending on the profile: arrows (classic), `hjkl` (vim).

## Data

- `Rect`: the frame, in **proportions of the viewed image** (straightened), `[x, y, width,
  height]` between 0 and 1, rounded to 1e-5 in the file.
- `Ratio`: `Free`, `Original` (the image's own, possibly turned by a quarter), or
  `Fixed(w, h)`, where the orientation is the order (4:5 portrait, 5:4 landscape). Offered
  ratios (`PRESETS`): free, original, 1:1, 5:4, 3:2, 16:9, 4:3. `rotated` changes the
  orientation.
- `Version`: `name`, `crop`, `ratio`, `source`, `profile` (optional), `tiles` (see below;
  written only when there are several), `default` (the photo's default version, #647;
  written only for it, one per photo: `Versions::set_default`).
- `Tiles`: the frame cut into `columns` × `rows` equal tiles; `Frame`: the ratio of one
  tile and the tiling, the shape the geometry keeps (a `Ratio` alone is a one-tile frame).

## Geometry, tested without an interface

The interface only draws; all the computation is here.

- `Rect::fit(ratio, aspect)`: the largest frame of a ratio, centred.
- `Rect::with_ratio`: change shape (tiles) around the same centre, without growing
  beyond the current area or leaving the image.
- `Rect::largest_around`: change ratio or orientation, to the largest frame that fits in
  the image, centred on the current centre as far as possible (feedback of 2026-11-28: at
  an equal area, each choice and each quarter turn made the frame smaller).
- `Rect::drag(handle, dx, dy, ratio, aspect)`:
  - a corner keeps the opposite corner fixed;
  - a side keeps the opposite side fixed, and the other axis centred if the ratio is fixed;
  - `Move` moves the frame;
  - the frame always stays within the image, with sides of at least `MIN_SIDE`.
- `Rect::pixels`: the frame in pixels of a given image.

## Storage

- **Shared sidecar** (feedback of 2026-12-04): a photo and its main darktable development
  (`IMG.RAF` and `IMG@dt.RAF`) have the same sidecar, `IMG.RAF.xmp`, hence the same list.
  Each one only sees its own (`versions::read`): the development those framed on a
  developed render (`source = developed`), the photo the others; the other's are written
  back as they are. Before, the versions made on the development also showed on the
  photo, on a render it does not have.
- In the photo's XMP sidecar, list `tri:Versions` (namespace `urn:tri:xmp:1.0`): an
  `rdf:Seq` whose every item is a **JSON object** (`serde_json`). Example:

  ```xml
  <tri:Versions xmlns:tri="urn:tri:xmp:1.0">
   <rdf:Seq>
    <rdf:li>{"name":"Story","crop":[0.07813,0.0,0.84375,1.0],"ratio":"9:16","source":"developed","profile":"web"}</rdf:li>
   </rdf:Seq>
  </tri:Versions>
  ```

- Generic list of the XMP module (`xmp::ListField`, `read_list`, `apply_list`,
  `write_list`), **separate from the notes**: the notes rewriter does not know it, so it
  copies it over as is. Writing the list changes nothing else, byte for byte. Only `&`, `<`
  and `>` are escaped, so that the JSON stays readable.
- Checked on 2026-10-19 on a copy of the user's darktable sidecar: the only addition is the
  `tri:Versions` element, and `darktable-cli` renders the image normally.
- A **darktable development** (`IMG@dt.RAF`, a clone `IMG@dt-01.RAF`) keeps its versions in
  its own darktable sidecar (`IMG.RAF.xmp`, `IMG_01.RAF.xmp`), next to its ratings. Until
  2026-11-16 they went to a file named after the development's internal path
  (`IMG@dt.RAF.xmp`, never meant for the disk): such a file is still read, and taken over at
  the next write (versions added, the file deleted; differing adjustments stay in it).
- An unreadable version (written by a newer version of `tri`?) is kept as is
  (`Versions::unknown`).
- **Undoable**: `history::Step::Versions` keeps the list before and after. If the sidecar
  has been modified elsewhere since, the undo is refused and nothing is overwritten.
- **Offline** (#640): a photo of an available-offline folder whose drive is away keeps
  its versions in the index; editing them goes through the offline journal, written when
  the drive comes back ([offline.md](offline.md)).

## Interface (`gui/src/crop.rs`)

- **`v`** (`core.version.new`, 2026-11-07; `c` before, `r` at first): a new version of
  the displayed image (from the grid, opens full screen). You crop what you see, at the
  fitted scale. **`Shift+V`** / **`Ctrl+Shift+V`**: next / previous version (the original,
  then each version).
- Translucent grey **veil** around the frame, white frame with a dark edge, eight
  **handles**: corners and sides with the mouse, drag inside to move. The chosen overlay
  (`o`) snaps to the frame.
- **Bar** under the image, in parts titled by a label in the accent colour, like the other bars (2026-11-07): **Version**
  (preset); **Crop** (ratio in a drop-down: free, original, 1:1, 5:4, 3:2, 16:9, 4:3,
  the current one shown in the chosen orientation, 4:5, the others **in the image's
  orientation**, the one a click gives: 9:16 on a vertical photo, 16:9 on a horizontal
  one (`Crop::natural`, `Crop::choose_ratio`, feedback of 2026-11-28; a typed ratio stays
  as typed); a ratio of one's own is typed there, "Custom":
  `17:23`, `4/5`, `1.91:1`, `Ratio::parse_custom`, reduced to simple whole numbers; then
  the orientation, an icon: the frame's rectangle, standing or lying, its tooltip names
  the other one); **Export** (optional
  export preset); **Name** (it follows the ratio as long as it has not been typed) and,
  next to it, the floppy (save as a preset; greyed out without a name); Save / Cancel on
  the right. In the ratio list, the custom ratio field ("Custom" in grey inside it) and a
  "+" that adds it to the list, kept in the configuration (`[versions] ratios`). The
  filter bar, and the filters and histogram of the right panel, disappear while editing (nothing to filter on one
  image; the histogram is the whole image's, following the frame would need a RAW
  histogram recomputed on the area, later).
- **Right panel** (2026-12-04: the bottom bar was full, the panel empty while editing):
  a **Version** section on top, with the **name** (and the default version's bookmark,
  filled when it is, a click toggles; kept when editing the one that was), the **render** (the one the version is
  framed on, a setting like the others: a list when the photo has several, camera JPEG
  or LibRaw for a RAW, the development or its camera JPEG "before" for a development;
  `TriApp::crop_render`, the frame keeps its relative place), the **crop** and the
  orientation, the **tiles** and the **export** preset (`Crop::panel`). The bottom bar
  only keeps the version preset and the floppy, on the right next to Save / Delete /
  Cancel; what follows about
  the bar describes the former one. The shortcuts do not change.
- **Esc** (or Cancel) goes back to where the version was started: the grid or full
  screen (2026-11-07); once saved, it is shown full screen.
- **Each part from the keyboard** (2026-11-07): `v` / `Shift+V` next / previous version
  preset (like `Tab` / `Shift+Tab`), `r` / `Shift+R` next / previous ratio (added ones
  included, `Crop::step_ratio`), `/` a ratio of one's own (numeric keypad too; the list
  opens on its field), `e` / `Shift+E` next / previous export preset ("none" included),
  `x` the orientation, `o` / `Shift+O` the overlays (fitted to the frame), `n` (or `F2`)
  the name (Ctrl+Esc leaves it without leaving the version, as on the lists), `Ctrl+S`
  the floppy, `0` the original frame (the whole image; also Ctrl+click on "Original",
  `Crop::reset_frame`); with `1`–`7`, `x`, `Tab` / `Shift+Tab`, Enter, Esc.
- **Unique names** per image (issue #14, 2026-10-22): the proposed name (ratio or preset)
  is already numbered if taken ("Story (2)", `Versions::new_name`); a typed name that
  already exists, case and spaces aside (`Versions::name_taken`), turns red and Save is
  greyed out (Enter too: message). A reopened version keeps its own name
  (`Versions::without`). "Original" is **reserved** for the uncropped image in the
  versions list (feedback of 2026-10-23: two indistinguishable "Original" entries): a
  version at the image's ratio is first named "Version" ("Crop" before 2026-11-07).
- **Keyboard**, "crop" context (`Scope::Crop`, takes precedence while the frame is shown):
  - arrows (classic) or `hjkl` (vim) to move;
  - with Shift: right side (left / right) and bottom (up / down);
  - digits 1 to 7 (with or without Shift, AZERTY) for the ratio;
  - `x` for the orientation, `o` / `Shift+O` for the overlays;
  - Enter to save, Esc to abandon.

  The keyboard step: `[gui.crop] step`. Everything is configurable in `[keys]`.
- **Versions** of an image in full screen: a "Versions: Original ▾" list, on the notes
  line until 2026-12-04, then in the right panel under the shown render ("A single
  list", below; issue #5, 2026-10-22: on a line of their own, they came and went with
  the image and changed its size):
  - "Original" then one entry per version;
  - for the version shown: Edit (reopens its frame, on the image it was made on) and
    Delete (undoable).
  - `n` cycles through the original then each version.
  - A version shown displays only its frame, fitted to the view; its name follows the
    source in the label. Marks placed on the sensor (focus point, zones) are hidden there.
- The frame of a new version follows the actual proportions of the displayed image: as
  long as they are unknown, nothing is computed, and saving waits for the first draw. There
  are no more assumed proportions (3:2): a version saved too early would have had a wrong
  frame.
- `[gui.crop]` settings: `step`, `shade`, `shade_opacity`, `line_width`, `handle_size`,
  `handle_grab`.

- **Grid**: badge in the caption of thumbnails that have versions, left of the format
  (drawn crop icon and their number; at the top left until 2026-10-21); a click opens the
  **versions comparison** (#393, see below; before: the frame reopened for a single
  version, otherwise full screen on the first one). Creating a version stays `v`. Versions read from the sidecars on demand, then kept; read again after a
  modification (save, undo, folder watching).
- The crop bar only offers the export presets that apply to the cropped image
  (`applies_to`), and **never an "as is" preset**, whatever the image. A crop changes the
  image, so a preset that changes nothing makes no sense. User question (2026-10-19): "as
  is" is deduced from the preset (`Profile::is_as_is`: JPEG, no recompression, original
  colour space, full size, no sharpening), not from a setting. A user preset set up that
  way is treated the same.
- Export of a version without a preset: the chosen preset, otherwise the first JPEG preset
  (Web by default), rather than a retouching TIFF.

## Shown version and default version (#647)

Decided on 2026-12-04 with the user. Before, coming back to a photo landed on the whole
image, and finding the version just created from the keyboard was not obvious;
Shift+Enter on a version did nothing. In use, never seeing versions in the grid felt odd.

- A **source** says *which render* is looked at (camera JPEG, LibRaw, a development); a
  **version** says *which frame* is applied to it. Full screen already kept them apart
  (`b`, Shift+V); the grid only had the source. Hence a **"Shown version"** list, next to
  the shown render ("Grid" and "View" sections of the right panel, `<core.view.version>`:
  `g v`, setting `[gui.grid] version`, kept from one session to the next):
  - **Whole image** (as before, the default);
  - **Default version**: the one chosen with `<core.stack.choose>` (Shift+Enter);
  - **Latest version**: the last one created (`Versions::pick`).
  A photo without the wanted version shows the whole image.
- **Grid**: the thumbnail shows that version's frame (cut from the thumbnail already in
  the cache, no other render), the versions icon lit and its name in the tooltip.
- **Full screen**: arriving on a photo, the wanted version (`TriApp::arrive_version`, once
  per arrival: Shift+V then changes the version on screen, and a version just saved or
  coming from the comparison stays). With "Latest version", going back to the previous
  photo therefore lands on the version just created there.
- **One place** (feedback of 2026-12-04: two places spoke of versions, the panel and the
  bottom bar; then, gathered in one list, two selections at once): under the shown
  render, "Shown version" with **buttons** (Whole, Default,
  Latest, and Other in full screen; one lit), the same control in the grid and full screen; below, in full
  screen and for a photo that has versions, the photo's list, its name alone
  (`photo_versions_control`): the original and each version, then edit / delete the one
  on screen. The lit button says what is on screen (`version_lit`): the common choice's
  as long as what it plans is shown, otherwise what the version chosen for the photo is,
  **Other** when it is neither the whole image, nor the default version, nor the latest;
  a click on Other opens the photo's list (absent from the grid, where it would be no use;
  greyed when every version is the default or the latest), a click on the common
  choice goes back to it. Always under the render, not
  beside it (a dated darktable render left no room).
- **Bookmark** (2026-12-04, like the cover in the "Shown render" list): in that list,
  filled in front of the default version (in front of the original when there is none),
  hollow in front of the others, clickable to change it; filled next to the list when the
  shown version is the default one.
- **The whole image as the default version** (2026-12-04): Shift+Enter on the original,
  or its bookmark, chooses it; this differs from "no default version" (a filled bookmark
  clicked again goes back to it). Written as an item of its own in `tri:Versions`,
  `{"default":"original","for":"photo"}` (`"developed"` for the development sharing its
  photo's sidecar), kept as it is by older versions of `tri` (`DefaultVersion`,
  `Versions::default_choice`). The lit button: "Default" when the whole image is the
  chosen default version, "Whole" when there is none; a photo without versions only has
  "Whole" (the other buttons greyed).
- **Shift+Enter** on a shown version: it becomes the photo's **default version** (`default`
  field of the sidecar, undoable); on the whole image, no default version any more, and
  the stack's cover follows as before (Shift+Enter keeps its role on a photo or a
  development).
- **A version brings its render**: it is framed on one render (a cropped darktable
  development does not have the RAW's dimensions). Shown, it is shown on that render,
  whatever the chosen render (`TriApp::shown_version_source`, level
  `TriApp::version_level` in the grid); choosing another render (`r`, the list) shows the
  whole image. In the grid, while that render is not in the cache (LibRaw not computed
  yet, development to make), the thumbnail shows the whole image, with its badge.

## Versions comparison (#393)

Decided on 2026-11-09 with the user, done on 2026-11-15 (`gui/src/versions_compare.rs`
for the state, `TriApp::versions_compare_view` for the drawing):

- **No versions unfolded in the grid**: a version is a frame taken from the same image,
  not another photo; unfolded, they would fill the grid with pieces of one photo and blur
  the stacks used for culling. The grid keeps the badge.
- The badge, `<core.version.compare>` (`<leader> v v`, also from full screen, on the
  version shown) or the palette open the **comparison mode** with **one pane per
  version**, cropped, in **its own render**, its label giving its export preset (or "no
  export preset"); the tiles of a carousel or grid are
  drawn. What the comparison does stays: linked zoom and position (at the same relative
  point of each frame), framed active pane, arrows, Escape back to where it was opened
  (grid or full screen, #379).
- **Original** (bar button, `<core.version.original>`: `<leader> v o`): the whole image
  as the first pane, as a reference; by default all the room goes to the versions. From
  the grid or full screen, the same key opens the comparison with the original already
  shown ("Export all" likewise, from the palette: the image's versions).
- **Export**: `Ctrl+E`, the export dialog of the active version (its frame, its preset);
  several marked versions (Space, Ctrl / Cmd + click, framed in the marks colour) go
  together, without a dialog, each with its preset (its own, else the last chosen, else
  the settings' one; never "as is"), in the folder and under the name remembered for
  that preset, one after the other in the export queue; **Export all** (bar button,
  `<core.version.export_all>`): all of them.
- **Delete** (2026-11-16): `<core.file.delete>` deletes the marked versions, otherwise the
  active one (one undo step), **after a confirmation** (everywhere a version is deleted:
  comparison, editor, full-screen list; Enter deletes, Escape keeps); never the image (the original is not a version). In the
  frame editor of an existing version, **Delete the version** (button or the same key,
  not while typing the name) deletes it and goes back to where you came from.
- **Filter by render** (2026-11-16): in the right panel, section **Versions**, one box per
  render the versions were framed on, with their count ("Camera render (2)"); unchecked,
  their panes go (and their marks). The last render shown cannot be unchecked, unless the
  original is shown; hiding the original brings the renders back if none is left.
- **Edit**: `v` on the active version opens its frame; leaving the editor (save or
  cancel) comes back to the comparison, on it.
- Enter or double-click: the active version full screen; ratings go to the image; Esc
  from there comes back to the comparison, on that version (2026-11-16).
- **A version belongs to its render** (2026-11-16): it is framed on the render being looked
  at (camera JPEG, RAW render, a development) and keeps it. The comparison shows each pane
  in it, never in another while waiting (a cropped development would not frame the same
  area): changing the grid's render changes nothing. The "Original" pane takes the render of
  the active version. A development whose software is missing: the pane says so, and the
  export refuses it instead of exporting another render. For another render, create the
  version again on it.

## Exporting a version

- **From the grid** (2026-11-16): `Ctrl+E` on images that have versions offers **Export
  the versions** in the dialog: the versions go instead of the whole images, each with its
  own preset, folder and name (the dialog's preset for a version without one; images
  without versions are left out). **This preset for every version** applies the dialog's
  preset, folder and name to all of them instead (if it suits the version: never "as
  is"). **The whole images too** adds each whole image (all of them, those without
  versions included), with the dialog's preset, folder and name.
- `Ctrl+E` on a version shown exports it, and it alone, on the image it was cropped on
  (its `source`); the dialog is titled "Export the "Story" version" and pre-filled with its
  preset if it has one (otherwise the last one chosen, otherwise the default preset).
- File: `DSCF0001-Story.jpg` (`export::Cut`, name cleaned of characters forbidden by the
  systems: `3:2` gives `3_2`).
- **LibRaw or camera JPEG**: render, then crop, then downscale and write (`export_libraw`
  with `Some(cut)`). No copy without recompression: cropping means recompressing.
- **darktable**: `export_version_darktable` renders a **temporary 16-bit TIFF** in the
  preset's colour space, at full resolution; it is then cropped, downscaled and written in
  the preset's format, with the TIFF's ICC profile. There is thus only a single
  compression, and the TIFF is deleted. Checked on 2026-10-19 on the user's RAF (ignored
  test `darktable_exports_a_cropped_version`).
- The frame is in proportions of the **viewed** image: on a cropped darktable development
  (2763 × 4912 for the test RAF), these are its proportions, not the sensor's.

## Tiles (carousel)

User idea (2026-11-13): a landscape photo cropped to 8:5, then cut into two 4:5, posted
side by side in an Instagram carousel to swipe through the panorama. Done by hand until
then; now a **single version** with a number of tiles. One version rather than several
linked ones: a single frame to move, cuts always right.

- **The ratio is that of one tile**; the whole frame follows (`Frame::value`: 4:5 × 2 =
  8:5). Going from 2 to 3 tiles widens the frame around its centre, keeping the 4:5. Works
  with free (equal tiles of a free frame) and "original" too.
- **Version bar**: a "Tiles" part, two lists columns × rows (1 to `Tiles::MAX` = 10 each;
  3 × 1 a carousel, 1 × 3 a vertical strip, 3 × 3 a grid); `c` / `Shift+C` one column
  more / less, `g` / `Shift+G` one row (actions `core.version.tiles_next` / `tiles_prev`,
  `rows_next` / `rows_prev`); `0` (original frame) goes back to a single tile. The cuts
  are drawn on the frame. Proposed name: "4:5 × 2" for a horizontal strip, "1:1 3×3"
  otherwise. Changing the number of tiles takes the largest frame that fits, around the
  current centre, like a change of ratio (feedback of 2026-12-04: 8 tiles then 1 left a
  small strip).
- **Export**: one file per tile, in reading order, numbered (`DSCF0001-Pano_1.jpg`,
  `DSCF0001-Pano_2.jpg`). The export preset's longest side applies **to one tile**
  (1080 × 1350 for Instagram); downscaling and sharpening are done tile by tile. Pixel
  exact (`Tiles::pixel_cells`): the frame is brought to a multiple of the number of tiles,
  the extra pixels shared between both edges, and all tiles have exactly the same size.
  All or nothing: a failed tile removes the others. The export dialog says so ("one file
  per tile").
- **In full screen**, a version in tiles that is shown has its cuts drawn on the image
  (user idea, 2026-11-13), as dashes alternately light and dark, like the selections of
  image editors: readable on any image without measuring its brightness
  (`crop::draw_tile_cuts`; `[gui.crop] tile_dash`, `tile_line_width`, `tile_opacity`).
- Grids and vertical strips added the same evening (2026-11-13): the geometry already
  did them, only the interface was missing.
- In the XMP: `"tiles":[2,1]` (columns, rows), absent for a single tile. An older `tri`
  reads such a version as a single tile, and would lose the tiles when rewriting it.

## Crop presets

User idea (2026-10-19): "Insta story" = a name, a ratio with its orientation (9:16) and an
export preset (Web). You choose the preset, adjust the frame, Enter.

- **Storage**: `[versions.presets.<id>]` (`VersionSettings`, `Presets`), with `name`,
  `ratio` (`"free"`, `"original"`, or `"l:h"` in the desired orientation) and `profile`
  (`""`: none). A missing key comes from the built-in preset with the same identifier, as
  for export presets. Built-in presets: `story` (9:16, Web), `post` (4:5, Web) and
  `carousel` (two 4:5, Web). `tiles` and `rows`: tiles side by side and one under the
  other (1 by default).
- **Crop bar**: "Preset" list; `v` / `Shift+V` or `Tab` / `Shift+Tab` moves to the next / previous one
  (`p` until 2026-10-21: it is also the sharpness map, which stayed on; `p` turns it off
  during cropping too). Also during cropping: `w` the clipping zones, `<leader> c v` the
  image in the chosen step (its step `<leader> c 0`…`8`, `<leader> c p` the perceived
  colours, `<leader> c m` the masses, `<leader> c g` black and white; the sharpness map's
  colour and strictness, `<leader> p c`, `p j` / `p k`; feedback of 2026-11-28).
  - Choosing a preset applies its **exact** ratio, its name and its export preset.
  - The export preset is only applied if it exists and applies, and never an "as is"
    preset.
  - The frame re-centres to the largest of that ratio, then you adjust it.
- **Save as crop preset** (small floppy disk next to the presets list; Save and Cancel on
  the right of the bar, apart, user feedback of 2026-10-20): the ratio, name and export
  preset of the current frame are written to the configuration file, without losing the
  comments (`config_edit`). The identifier is derived from the name (`versions::new_id`:
  lowercase, accents removed, a number if it is taken). Applied live.
- Settings window: a single "Crop presets" entry, drop-down list of the presets, "New…"
  (copy of the one shown), "Rename…", "Delete" (the user's own), unique names (see
  `export.md`); drop-down list of the ratios for
  `ratio` (like export presets, see `export.md`).

Along the way (2026-10-19): export presets, crop presets and darktable settings modified
in the settings window are now applied **live** (previously, a restart was needed).
