# Changelog

*[Version française](CHANGELOG.fr.md)*

## 1.0.0-beta.4 — 2026-12-18

Fourth beta: folders available offline (ratings and versions while the drive is away,
merged when it comes back), Greycard as a development software, sending to Photos and
HEIC on macOS, a reworked colours box ("Auto" colours and masses, hue families), the
analysis photo and the render's own histogram on a development, analyses in the
comparison, a default version per photo, "Open a folder…", narrow windows, and the fixes
from a full review of the code and from the tests.

- **Fixed**: a folder renamed in tri no longer comes back under its old name (seen on a session renamed just after its offload, with culling data kept next to the photos). A rating still being written when the folder is renamed, moved or deleted is written first, instead of landing in a new sidecar at the old place.
- **Added**: when the development chosen as the cover of a photo is redone elsewhere (in darktable, say) while tri is open, a dialog says so, with its thumbnail; the cover stays that development. "Do not show again" turns it off (`[gui] cover_changed_notice`). New `[gui.dialogs] picture_side` for the photo shown in a dialog.
- **Changed**: two developments of a photo with the same content share one render. A clone just created in darktable takes the render of its original instead of asking for a second one; cloning then editing the original leaves a single development to redo. Renders of existing clones are redone once.
- **Fixed**: a development redone in darktable (a clone, say) while tri is open could keep showing its first render, in full screen and as its grid thumbnail, until tri was restarted; the image shown now always follows the current development.
- **Fixed**: on Linux, "Browse…" no longer makes the system say that tri is not responding (seen on Hyprland): the system's folder or file window is awaited without freezing the interface.
- **Fixed**: the "in conflict" and "unreadable" filters no longer follow into another folder, where they showed an empty grid. Rating a multiple selection is refused, like a single photo, on a folder not yet re-read from the disk, and refreshes the stack covers. The developed previews tri shrinks itself (RapidRAW, Greycard, profiles) now follow `[cache] jpeg_quality`.
- **Fixed**: the RawTherapee / ART (`.pp3`) and RapidRAW (`.rrdata`) sidecars, the favourites, the remembered shares and the offline journal are written at once (temporary file, then rename): an interruption no longer leaves a truncated file. A file that exists but cannot be read is no longer taken for an empty one: adding a favourite or a share kept only that one, and pending offline ratings were dropped.
- **Fixed**: a folder moved or renamed with "Bring the cache along" unticked keeps its culling data (per-folder settings, chosen covers) and its place in "All photos"; they stayed behind with the cache.
- **Fixed** (security): on macOS, a server address is passed to the mount script as an argument, never as part of its text, and only a real IPv6 address goes between brackets: a crafted address could run a command. A hostile FTP or SFTP server can no longer make tri write outside the destination folder with names such as `../x`.
- **Fixed**: a colour label tri does not know ("Rouge" from a French Lightroom, "Select" from Bridge, a custom label) is no longer removed from the sidecar by the first rating written; it stays until a colour is chosen in tri. A kept value containing `&` or a quote no longer gives an invalid XMP.
- **Fixed**: an `[exposure] ev_range` below 1 no longer crashes the histogram (at every start, the value being saved). A decoder that panics on a damaged file now fails that one photo: it used to kill its worker and block all background computing until tri was closed.
- **Fixed**: offloading never deletes from the card what has no safe copy. With "RAW only" and "also delete the JPEGs left", a JPEG is deleted only if its RAW has a copy in the destination (a JPEG without a RAW, or whose RAW failed to copy, was deleted too). Copies made without verification are compared with the original before it is deleted (only the size was). After a cancelled offload or a stop for lack of room, nothing is deleted, on the command line too. The offload dialog no longer miscounts (or crashes) when fewer photos are picked in the gallery than are already in the destination.
- **Added**: a padlock for the dynamic filters, the best rated and the best colour, grouped with them in the filter bar, each with its own icon now (`f v`, `[gui] filter_lock`, remembered). Locked (default), a rating changed recomputes them: they follow the new best. Unlocked, a rating that touches them drops their switch, the rating or colour they set stays as a fixed filter, the status bar says so, and `f *` targets the new best. Fixed filters never drop. The best rated / best colour now light up even with no rating or colour yet, and turning them off keeps the rating or colour they set as a fixed filter (the fixed filter set before comes back only if they set nothing).
- **Changed**: offloading a card of several sessions ticks the ones with new photos, and only the last one when all or none are new (a fresh install used to tick the whole card); All / Last / Auto (sessions with new photos) buttons tick at once. With "RAW only", the JPEGs of a RAW+JPEG shoot no longer keep an offloaded session "to offload".
- **Fixed**: the "best rated / best colour of each folder" filters are computed again when a rating changes: lowering the only top photo of a folder shows its siblings at the new best rating.
- **Added**: in the large colours box, the letters work alone, like in the large histogram: `g` B&W, `m` masses, `p` perceived colours, `*` and `/` the "Auto" ones, `l` / `L` the smoothing; elsewhere, `c` then the letter as before.
- **Changed**: the masses smoothing keys (`l` / `L`, `c l` / `c L`) do nothing in simple mode (masses unticked, or colours hidden) instead of turning the masses on.
- **Fixed**: with the "In conflict" filter on, a photo whose conflict has just been settled leaves the grid at once.
- **Fixed**: the sidecars of development software that is missing or disabled (a `.gcd` after uninstalling Greycard…) no longer take part in the ratings sync, so they no longer cause conflicts; a development of such software chosen as the cover gives way to the default cover until the software comes back.
- **Fixed**: the grey background behind a dialog covers the whole window again, and the large dialogs (help, settings, large histogram, colours) share one width, `[gui.dialogs] large_width` (formerly `help_width`, still accepted), so they all keep the same margin in a narrow window. The large histogram's photo no longer crushes the histogram.
- **Fixed**: under the "Developed" filter, the "Shown render" list shows the render actually shown and only offers the camera JPEG, the filtered software (the cover when there are several) and the RAW render, which now work there; the choice lasts as long as that filter.
- **Fixed**: in a narrow window (tiled or column windows), the dialogs no longer go past the window or touch its edges: the command palette, the settings, the help, the large histogram and the colours view keep the same margin on each side, and are centred.
- **Added**: "Open a folder…" (Cmd+O, Ctrl+O on Linux and Windows; `:o` in the command palette): type the path of a folder, its subfolders are suggested as you type, Tab completes, Enter opens it. No need for the folders panel.
- **Changed**: every folder path field (open a folder, copy / move to, export, offload, settings…) lists the folders starting like the typed text as you type, and the up / down arrows choose in that list; "Copy / move to…" shows its recent destinations in the same list while nothing is typed (the down arrow now picks the most recent one).
- **Added**: a narrow window (tiled or column windows) hides the folders panel, then the metadata panel, so the images keep at least `[gui] min_image_width` points (400). Their key shows them anyway, and they come back when the window gets wider.
- **Fixed**: darktable uses less memory (new `[develop] darktable_resources`, `small` by default: same result, split into tiles), and when the system still stops it for lack of memory, the error says so in plain words. New `[develop] export_high_quality` (on by default): untick it so darktable shrinks early and renders a version only at the size its preset needs.
- **Fixed**: in comparison, a loupe opened or moved from the keyboard stays on its image wherever the mouse pointer is (it showed nothing with the pointer beside a photo).
- **Fixed**: in comparison, the loupe shows the sharpness map, exposure zones and colours, as in full screen.
- **Added**: the version shows, small, next to the logo (release number, nightly date, or branch and commit of a local build); `tri-gui --label <text>` names an instance in the window title and in a coloured pill; a second tri using the same data folder says so in the status bar.
- **Added**: in side-by-side comparison, the sharpness map and the colours show on every compared image, and the view buttons (zones, sharpness, focus point, overlay, colours) are in the bar, as in full screen.
- **Added**: sending by AirDrop or to Photos is done in HEIC (macOS, encoded by the system): about 40% lighter than JPEG, metadata kept; a `heic` format for export presets.
- **Fixed**: an image rendered by tri itself (LibRaw…) now carries the photo's capture date, camera and exposure, so Photos files it at the right date.
- **Added**: send to Photos (macOS): the selection is imported into the Photos library, prepared like an AirDrop sending (a RAW or a version is exported first).
- **Changed**: searching photos by colour weighs hue and saturation more: a picked ochre no longer finds orange skin, a grey beard or a red hat, while lighter or darker ochres still match.
- **Fixed**: a network share that stopped answering (NAS asleep, NFS mount hung) no longer blocks thumbnails in every folder; only its own photos wait.
- **Fixed**: in the colour palettes, a small but clearly different colour (a red hat on 5% of the photo) no longer melts into a nearby colour; it keeps its own, even with few colours, and "Auto" counts it.
- **Changed**: the colours box (manual, "Auto" and masses) groups colours by hue family first, as the eye does: a pinkish skin goes with a red hat rather than with an almost grey sweater.
- **Added**: a temporary "Shadows" checkbox in the colours box, to compare with the previous computation.
- **Changed**: the colours box is simplified by default (no perceived colours, no "Shadows", masses smoothing at the strongest that keeps every colour); `[gui.colours_view] simple = false` brings back the full box.
- **Fixed**: on a pale photo (white wall, light wood, a muted sweater), the colours box no longer shrinks to a single grey.
- **Changed**: the photos' palettes (panel, colour searches) are also grouped by hue family; they are recomputed once.
- **Fixed**: "Auto" in the colours box no longer melts a dark subject (a black dog on a light sofa) into the light colours.
- **Changed**: a folder already seen on a slow drive (NAS, iCloud) shows its photos at once, as on the last visit, while the drive is read; the drive's list then takes over in place. Nothing is written until it does.
- **Added**: a folder available offline keeps its clones and copies (darktable, RapidRAW, Greycard) and its versions; versions can be created, changed and deleted while the drive is away, and are written when it comes back, in the same dialog as the ratings (a version list also changed elsewhere meanwhile is never overwritten without asking).
- **Fixed**: with a network share that stops answering (NFS mounted `hard`, network cut), refreshing the folders no longer freezes tri: the folders available offline are checked in the background.
- **Fixed**: NAS system folders (Synology `@eaDir`, recycle bins, snapshots…) are no longer shown in the folder panel nor walked; on a Synology, preparing a folder for offline use computed every thumbnail the NAS keeps there and slowed everything down. The preparation no longer holds back the open folder either.
- **Added**: photos of a folder available offline can be rated while its drive is away; the ratings are kept and, when the drive comes back, a dialog shows them next to what is on the disk and writes them (field by field: a rating also changed elsewhere meanwhile is never overwritten without asking).
- **Changed**: on a cloud drive (iCloud Drive, Google Drive, OneDrive, Dropbox, rclone mounts, or a folder listed in the new `[places] cloud` setting), "tri's data in this folder" keeps only the sort data there: the cache, thousands of small files that sync badly, stays on each machine. A cache already kept there is brought back when the folder is opened.
- **Added**: ticking "Available offline" prepares the folder before leaving, in the background: its subfolders recorded too (even those never opened), its missing thumbnails and previews computed, and its data kept on the disk itself copied centrally; it is prepared again when the drive comes back.
- **Fixed**: with the loupe open in full screen, the sharpness map, the analysis photo and the colours are shown only inside the loupe instead of over the whole image.
- **Changed**: after `f *` (best rated), a rating that changes the highest one turns the button off without touching the filter, so nothing being reviewed disappears; the next `f *` aims at the new highest instead of removing the filter. Same for the colours.
- **Added**: folders available offline (#640, step 1): right-click a folder or place, "Available offline"; when its drive is away (unplugged disk, NAS not mounted), it stays in the folder panel ("Offline" section) and can still be browsed — photos, notes, thumbnails and previews from the last visit — while notes, file actions, export and developments wait for the drive. The cache purge never touches it.
- **Changed**: the on/off entries of the folder menu (favourite, watch, light mode, "All photos", keeping tri's data in the folder, grouping RAW and JPEG, ratings in the images, available offline) keep the same label and show a tick on the right when on, instead of "Add…" / "Remove…" pairs; "All photos" now has a single entry instead of two.
- **Changed**: on a development from another program (darktable…), the histogram is the render's, with the sensor's saturated percentage beside it; the large histogram's "after" button (and `e`) switches between the render and the sensor data.
- **Added**: on a development (darktable…), `w` shows the analysis photo of the render itself: what the development clips in the highlights and shadows, not the sensor. The large histogram shows the same analysis photo.
- **Fixed** (Linux): a card ejected but left in a built-in reader no longer stays in the folder panel with an eject icon that does nothing, and is no longer mounted again by itself; it reappears once removed and put back. A card that comes back after an offload only reopens the offload dialog when it has images not already in the session.
- **Changed**: `w` shows the analysis photo full size (the photo in grey, clipped highlights and shadows in colour) instead of zones laid over the photo: even with nothing clipped, you see the mode change. `p` now takes three steps: sharpness map on the photo, map alone in black on white, off. Full screen: an indicator per display mode (analysis photo, sharpness, focus point, overlay) in the bottom bar, lit when on.
- **Fixed**: an invalid configuration file keeps its data and cache folders (`[data] dir`, `[cache] dir`); before, everything fell back to the defaults and tri wrote to the system's data folder.
- **Added**: an "Auto" checkbox next to the colour slider of the large colours view (`<leader> c *`) finds the number of colours from the photo: clearly different colours stay apart, gradients stay whole, dark hues are told apart as the eye does in the shadows.
- **Changed**: the masses mode has a single setting, the smoothing, on the same row as "Masses", with an "Auto" checkbox (ticked at first) that takes the strongest smoothing keeping every colour; ambiguous dark pixels follow their surroundings.
- **Fixed**: in the grid with the "Cover" render, the large colours stayed empty for a photo with developments shown as itself (camera JPEG or LibRaw render); they worked in full screen.
- **Changed**: while the large colours compute, "Computing…" shows over the thumbnail instead of a line next to the slider that changed the box size.
- **Added**: `<leader> c /` toggles the automatic masses smoothing, `<leader> c l` / `c L` make the masses smoother / less smooth; both Autos are on at first.
- **Added**: right after `<leader> c l` / `c L`, `l` / `L` alone keep changing the masses smoothing for a moment.
- **Fixed**: dragging the masses smoothing started one background computation per value, enough to exhaust a small machine's memory: one at a time now.
- **Fixed**: in Auto, moving the masses smoothing no longer moves the colour slider (it shows the number found before the masses).
- **Changed**: with the colours box closed, `<leader> c p`, `c g` and `c m` also show the colours on the full-screen image, like `c v`.
- **Changed**: pressing `<leader> c p`, `c g` or `c m` twice brings back the initial image; while the colours on the image compute, the previous display stays with "Computing…" over it, no intermediate step.
- **Fixed**: in the grid, the `<leader> c …` shortcuts open the colours box, where their effect shows (nothing seemed to happen).
- **Fixed**: `<leader> c g`, `c v`, `c g` showed the image in colour: while the colours are not visible, `c g`, `c p` and `c m` turn their option on instead of toggling it.
- **Fixed**: a `<leader> c …` shortcut used while the colours are hidden starts from the default settings, so earlier, unseen choices do not come back (`c m`, `c g`, Escape, `c m` showed B&W again).
- **Changed**: the colours on the image (`<leader> c v`) turn off when leaving full screen; opening an image again shows the real image.
- **Fixed**: the bottom bar no longer keeps the other view's height for an instant when switching between the grid and full screen.
- **Changed**: in the large colours view in B&W, the proportions band is the legend, each grey right above its colour (the separate row of swatches read as stray patches); the masses sliders are folded under a triangle next to "Masses".
- **Fixed**: the B&W and Masses checkboxes of the large colours view stay active at every step: a B&W ticked with several colours could no longer be unticked back at 0 colours.
- **Fixed**: with several colours per image, a photo with a single colour also gets `xmp:Label` (and `digiKam:ColorLabel`), so Greycard, Lightroom or XnView see its colour.
- **Added**: Greycard versions are developments of their own in the grid ("Greycard · Bright"), rendered and exported with their own edit.
- **Added**: Greycard developments are exported by Greycard (16-bit TIFF, then finished by tri like the other exports).
- **Fixed**: only one render by a development software at a time, all software together (two Greycard exports at once could freeze a small machine).
- **Added**: Greycard ratings both ways: those set in Greycard are read from its `.gcd`, and those set in tri are written into it (following Greycard's own merge rules, the rest of the file untouched) and as `greycard:Flag` in the XMP (`[sidecars.greycard]`, `[xmp.fields] greycard`).
- **Added**: "Redevelop in <software>" (palette) redoes the shown image's render even when it is cached, and "Redevelop all" (`<leader> r *`, folder right-click menu) a whole folder: for a look, a profile or the software itself changed.
- **Changed**: development software (darktable, RapidRAW, RawTherapee, ART…) render and export with a low priority, `[develop] nice` (10 by default): a background development no longer freezes a small machine.
- **Added**: Greycard as a development software (#624): its `.gcd` (beside the photo or in `.greycard/`) recognised, its developments shown and rendered by `greycard export` on a working copy (your files are never written), the `.gcd` follows its photo; `[develop] greycard`, develop with `r g`.
- **Changed**: the sidecar purge says precisely what goes (sidecars without edits, whose ratings, if any, are already in the XMP) and what stays.
- **Fixed**: development software installed as a Flatpak (RapidRAW, darktable, RawTherapee, ART) gets access to the photo's folder and the output at each render or export: RapidRAW failed with "Source path does not exist".
- **Added**: "Open in Nemo / Finder / Explorer" in a folder's right-click menu opens the folder itself, next to "Show in…" which shows it in its parent.
- **Added**: missing sidecars are offered by themselves: when a folder opens with rated photos lacking the sidecar of an active software ("Later", "Don't ask again for this folder", `[sidecars] ask_missing`), and when a software is enabled again, for the folders tri knows (#659).
- **Added**: "Purge the sidecars of a software": right-click any folder (subfolders included) or the palette; also offered when you disable a software in the settings, for the folders tri knows on local disks (network disks on request, no search of the disk). The rating-only sidecars, its developments only if you tick the box; never the XMP. To the trash, undoable (#659).
- **Added**: `tri <folder> --remove-sidecars <software> [--developments] [--dry-run]` deletes the sidecars of software you no longer use: the rating-only ones whose ratings are also in the XMP, its developments on request; never the XMP, nor a sidecar holding ratings the XMP lacks (#659).
- **Changed**: quitting is now Ctrl+Q (Cmd+Q, the system's, still quits on macOS) in the classic profile and Z Z (Shift+Z twice) in the vim profile, instead of "q q"; ":q" in the command palette quits too.
- **Fixed**: unticking "Review the developments" in full screen goes back to the photo's cover, where ← / → come back, instead of staying on the photo itself or another development.
- **Fixed**: clicking a "Shown version" button in full screen no longer shows the whole image for a moment before the chosen version.
- **Fixed**: thumbnails: the outline of the empty colour dot and of the neutral flag sits on the coloured dot's edge (the coloured dot looked 1 pixel smaller); the "fold" icon of unfolded developments is centred on the colour dot, without the reel's offset for its film strip. Both fixes of 2026-10-31 had stayed on their branches after the merge.
- **Changed**: "Shown version" becomes buttons under the shown render, the same in the grid and full screen: Whole, Default, Latest, and in full screen Other, lit when the version on screen is none of them (a click opens the photo's list). In full screen, the photo's versions list moves from the bottom bar to the right panel, below them, with the version's name alone.
- **Fixed**: Enter confirms a version deletion asked from the right panel.
- **Changed**: Shift+Enter on the whole image makes it the chosen default version, distinct from having no default version (a filled bookmark clicked again goes back to none). Without a default version, "Whole" is lit; on a photo without versions, the other buttons are greyed.
- **Added**: in full screen, the "Versions" list marks the default version with a filled bookmark (hollow for the others), clickable to change it; the bookmark also shows next to the list when the shown version is the default one.
- **Fixed**: Shift+Enter on a version no longer flashes the whole image for a frame.
- **Changed**: while editing a version, its settings (name, crop and orientation, tiles, export preset) move to a "Version" section on top of the right panel; the bottom bar keeps the version preset, save as preset, Save and Cancel.
- **Added**: the render a version is framed on is shown in that section, and can be changed there when the photo has several (camera JPEG or LibRaw, a development or its camera JPEG).
- **Added**: a bookmark next to the version's name in that section says, and sets, whether it is the photo's default version.
- **Fixed**: editing the default version and saving it no longer takes that role away from it.
- **Fixed**: changing the number of tiles of a version takes the largest frame that fits, like a change of ratio; going to 8 tiles then back to 1 left a small strip.
- **Added**: the position bar can be clicked and dragged to go to a photo, or to a stack with its top right bar (three bars).
- **Changed**: in the large colours box, "Perceived colours" comes first; "Black and white" and "Masses" are greyed below 2 colours, where they mean nothing, and their keys say so.
- **Added**: a "Shown version" list under the shown render ("Grid" and "View" sections, `g v`, `[gui.grid] version`): the whole image, the default version, or the latest one. The grid shows that version's frame, and full screen lands on it when arriving on a photo: coming back to a photo now shows the version just created there.
- **Added**: Shift+Enter on a shown version makes it the photo's default version (undoable); on the whole image, the photo has no default version any more.
- **Changed**: a shown version is always shown on the render it was made on; choosing another render shows the whole image.
- **Fixed**: the versions made on a darktable development no longer also show on its photo (they share the `IMG.RAF.xmp` sidecar), where they waited for a render the photo does not have.

## 1.0.0-beta.3 — 2026-12-03

Third beta: light mode and "All photos" for network folders (NAS, iCloud), several
folders chosen at once, offloading a card into several sessions with its photo gallery,
creation metadata (IPTC sets) at export, colour masses and searches by perceived colours,
"Analysed" and "Unreadable" filters, the best rated of each folder, AirDrop through an
export, a clean-up of what grows without limit, and the fixes from the tests.

- **Changed**: AirDrop sends only JPEG files as they are; a RAW, a development or the shown version is first exported with the new "Sharing" preset (full-size sRGB JPEG, `[export] share_profile`) or the version's own preset. A dialog shows the preparation, with "Move to background" and "Cancel".
- **Fixed**: "Analysed" can no longer be turned off while an analysis filter (blurry, well exposed, colours, similar) is on; the photos never analysed came back into its result.
- **Changed**: an analysis filter on a folder in light mode (All photos included) turns "Analysed" on by itself.
- **Fixed**: under a colour search, the RAW and the JPEG of a grouped pair no longer split apart in the grid.
- **Changed**: with "the best rated of each folder" on, the star buttons and the comparison (or the colour dots and and/or) are greyed in the filter bar.
- **Fixed**: in "All photos" with folders in light mode (a NAS), each filter change checked again the missing analyses of every photo and the background progress started over; what is known missing is now said at once.
- **Added**: a second click on the "best rated" button (stars or colours, `f *`) keeps the best rated of each folder, not necessarily at the same rating (useful in "All photos", chosen folders or with subfolders); a third click removes it.
- **Changed**: with several folders chosen in the folders panel (Cmd/Ctrl+click, Shift+click), the grid shows all their photos together ("Chosen folders"); back to the previous folder when the selection is cleared.
- **Fixed**: while cropping a version, `<leader> c m` (masses), `<leader> c g` (black and white) and the sharpness map's colour and strictness did nothing.
- **Changed**: the colour keys start with `c`, like `f` for the filters (`c 3`, `c v`…); `<leader> c …` still works.
- **Added**: "Which action?" in the settings' shortcuts section (and `g k` from the images): type a key or a sequence, nothing runs, and the list shows the actions that use it or start with it, or says it is free.
- **Fixed**: while cropping a version, `w` (clipping zones) and `<leader> c v` (the image in the chosen colour step) did nothing.
- **Changed**: in the version crop bar, ratios from the list follow the image's orientation (9:16 on a vertical photo, 16:9 on a horizontal one) and are labelled that way; changing the ratio or turning the frame takes the largest one that fits instead of shrinking it.
- **Fixed**: with the grid cursor hidden (a click in the void), `z m` opened the loupe on the selected photo instead of the one under the pointer.
- **Fixed**: the grid loupe on a thumbnail far from the selected photo stayed on "100 % loading…" for good; its 100 % now arrives.
- **Fixed**: the eyedropper's loupe (`m`) goes off with the eyedropper; back in the colour box, thumbnails were still magnified on hover, the loupe over the box.
- **Fixed**: a crash when a filter without result (a colour search, for instance) emptied the grid while the loupe was on.
- **Changed**: with the colour search eyedropper armed, `z` alone zooms to 100 % and `m` alone turns the loupe on, to aim (`z z` and `z m` elsewhere; `core.eyedropper.zoom` and `core.eyedropper.loupe` in `keys.toml`).
- **Fixed**: in the colour search dialog, emptying every slot one by one now searches nothing, as Reset does; Validate used to keep searching the colour left on the wheel, leaving an empty grid.
- **Fixed**: in the offload gallery, clicks select like a file manager: click = this photo only, Cmd/Ctrl+click adds or removes it, Shift+click selects the range, Cmd/Ctrl+Shift+click adds it (Shift+click showed nothing, every photo being checked).
- **Fixed**: the "In conflict" filter showed nothing when the conflict was on the JPEG of a grouped RAW+JPEG pair; the pair is now kept.
- **Changed**: changing a filter no longer makes the engine check the whole cache again: what it already knows is ready shows at once (All photos with a NAS: thousands of checks on every filter).
- **Added**: "Analysed" filter (`f a`): only the photos whose analyses are in the cache, so the analysis filters work on them without waiting for the others (a NAS in light mode in All photos); its "Analyse" button computes what the filtered photos miss.
- **Fixed**: All photos respects light mode photo by photo: photos of a light folder (a NAS) get only thumbnails in the background, the others their usual computations; the status bar says "partly light".
- **Changed**: the ratings read-cache report (`notes:`) is written to the log only with `[log] trace = true`.
- **Fixed**: an NFS (or SMB) share mounted on demand from `/etc/fstab` (`x-systemd.automount`) showed in the devices until first entered; it is now under Network from the start (Linux).
- **Added**: "Unreadable" filter (`f e`): the images whose thumbnail could not be computed (damaged file, failed read on a share), in the Filter panel when there are some.
- **Added**: in light mode, sorting by shooting date with many dates to read warns first that it can take a while (`[gui] sort_dates_ask`, "Don't ask again").
- **Fixed**: opening a folder read all its ratings again (every sidecar, every image), slow on a NAS; sidecars and images unchanged since the last reading are no longer opened.
- **Fixed**: sorting by shooting date in a folder in light mode stayed on names; the dates alone are now read in the background, without waiting for "Compute all".
- **Added**: the folders panel shows what "All photos" knows: a folder not seen yet has its name in grey, a partly seen one a ◐ after its name, and right-click "Add to All photos" walks a folder once without watching it.
- **Added**: a folder can be taken out of "All photos" with its subfolders (right-click; an ∅ next to it puts it back on a click; `[index] all_photos_except`), for a NAS or archives you do not want to see there.
- **Fixed**: in the folders panel, the folder you were on (opened with a click) joins the selection on the first Cmd/Ctrl+click, so deleting or moving the two highlighted folders takes both.
- **Fixed**: renaming a folder right after offloading it no longer fails with "No such file or directory" while its previews are still being computed.
- **Added**: several folders can be chosen in the folders panel (Cmd/Ctrl+click, Shift+click, or Space and Shift+Space when the panel has the keyboard) and deleted, copied or moved together, also by drag and drop, with one confirmation and one undo step.
- **Added**: clean-up of what grows without limit (`[purge]`, settings section "Clean-up"): offload history entries of old photos move to an archive (1 year by default), the cache and sorting data of folders that no longer exist are deleted (folders on unplugged disks, cards or an offline NAS are kept), and optionally the cache of folders not opened for a while. In the background once a day, by hand with "Clean up…" in the cache panel (what would go is shown first), or `tri --purge [--dry-run]`.
- **Changed**: the keys of the offload gallery go through the shortcut actions (`keys.toml`, `[keys]`); cutting is `core.offload.cut` (`c`), the visual mode is Shift+Space as in the grid.
- **Changed**: "Forget this card" sits next to its checkbox in the offload dialog and is confirmed in a popup.
- **Added**: offloading cuts a card into sessions anywhere, not only by day: cuts proposed at day changes and long pauses in shooting (`[offload] split_days`, `split_pause_minutes`, `max_sessions`), placed or removed by hand in a gallery of the whole card ("Sessions…", with scissors and glue tools as on an editing table, or the `c` key; checked photos can also be grouped into a session of their own, even if they do not follow each other); two sessions on the same day get their start time in their folder name.
- **Added**: "Forget this card" in the offload dialog (and `tri --offload <card> --forget`): the card's images are removed from the offload history, the copies stay.
- **Changed**: the offload gallery is centred in its window; its thumbnails and previews are kept in the cache and follow the copies, so the same card opens faster and the offloaded session shows its thumbnails at once.
- **Added**: a mounted network share can be disconnected from the folders panel, with an eject icon next to it as in the Finder.
- **Added**: light mode for network folders (NAS, iCloud): only thumbnails are computed in the background. The preview of the shown image and its neighbours comes when you look at them, an image opened in full screen gets its whole cache, and analyses wait for "Compute all" (one folder or one selection at a time). On by default for network places; right-click on a folder to turn it on or off, and a feather marks where it starts (`[light]`).
- **Fixed**: switching to another folder on a slow disk (NAS) is faster: the folder left behind stops computing thumbnails, reading its ratings and watching for changes while the new one opens, instead of competing with it for the disk.
- **Fixed**: on Linux Mint, "Remember" in the login box of a network share now really keeps the password: `tri` writes it to the desktop keyring itself, instead of relying on the `secret-tool` command, which Mint does not install.
- **Fixed**: on Linux Mint, messages from the network tools (`gio`) no longer show "?" in place of accented letters, and their errors are explained again: `tri` now runs them in English with UTF-8.
- **Fixed**: ratings changed in another program (darktable…) are reread in the background: on a slow NAS or iCloud mount, the window no longer freezes while the open folder's sidecars are read again. A rating set in `tri` meanwhile is kept.
- **Added**: creation metadata (#277): sets of author, copyright, usage terms, caption, title, location (`[iptc.sets.<id>]`, `{year}` and `{name}` in the values) written as XMP, in the file for JPEG / TIFF / PNG / WebP / HEIF without recompression and in the sidecar for a RAW. A field already filled is kept unless the set lists it in `replace`. Put by an export preset (`metadata` key), on the selection ("Put the creation metadata…") or with `tri --iptc <set>`; shown in the metadata panel.
- **Added**: a "Metadata" list in the export dialog, set to the preset's (`metadata` key, formerly `iptc`): as they are, a set of creation metadata, or all removed ("strip": no camera, date or GPS, only the image with its colour profile and orientation, without recompression; JPEG, PNG and TIFF). In the settings, the default set and a preset's metadata are chosen from a list.
- **Added**: offloading a card of several sessions (#507): the dialog lists one row per shooting day, each checked session goes into its own folder, and copying, history and deleting from the card only touch those images. "Choose the photos…" opens a gallery of the session (embedded previews, adjustable size, a check on each photo, the grid's gestures: Cmd/Ctrl+click, Shift+click, `v`, Space, Cmd/Ctrl+A, large view on double-click). `[offload] day_cut` (4 o'clock) keeps a late evening in its session. Command line: `tri --offload <card> --session <day>`, `--dry-run` lists the sessions.
- **Added**: a card of one day also has its photo gallery ("Choose the photos…" next to the session folder).
- **Added**: in the offload gallery, photos already copied are unchecked and marked as such; "Exclude the photos already copied" (on by default) can be unticked to copy them again.
- **Added**: copying or moving images (or copying a folder) brings the thumbnails, previews and analyses already computed instead of computing them again (#508); a checkbox in the dialog (`[files] carry_cache`), `--no-cache` on the command line. A developed render follows only with its sidecar.
- **Added**: rating steps while sorting: `m l` / `m h` one star more / less, `m k` / `m j` the next / previous colour in the colour order (`[sort] color_order`), also with the ‹ › chevrons of the rating bar. `f *` and `f Shift+O` (or the ⤒ buttons of the filter bar) set the star / colour filter to the highest one among the photos shown, the comparison kept.
- **Changed**: zoom is now `z z` and the loupe `z m`, which turns it on until `z m` again or Escape (no held key by default any more; `[gui.zoom] loupe_key` still works). Zoomed, `z z` or Escape go back where you were: the grid if the zoom started there, otherwise the fitted full screen.
- **Fixed**: importing a session into darktable or exporting an image no longer makes `tri` develop it all again: darktable's import, change, export and print dates are left out of the development's fingerprint. Developments already cached are redone once, after which only a real change of development counts.
- **Changed**: "False colours" of the large colours becomes "B&W" (`<leader> c g`): each colour turns grey by its lightness, from black to white in even steps by the number of colours, the same use but less garish. At step 0, the image in grey. The `[gui.colours_view] false_colours` setting is gone (an old one is ignored).
- **Added**: a "masses" mode for the large colours and the image in the chosen step (`<leader> c m`, or the "Masses" checkbox): small patches take the colour of the mass around them and edges are smoothed, for a clear map of the photo when composing. Two sliders set the minimum patch size and the smoothing (`[gui.colours_view] masses_*`).
- **Added**: a "Lightness" slider in the masses mode weighs lightness against hue when splitting the image into colours, for a value study (`[colours] posterize_lightness` without the mode); and the split now keeps the better of two starts, so light areas no longer stay stuck with a dark background. Moving the slider changes where the masses are, never their colours.
- **Added**: `<leader> c v` (or the new button of the full-screen bar) shows the image itself in the chosen number of colours (`<leader> c N`, perceived and false colours included), in full screen and while cropping a version, to judge the colour masses of a composition. Computed on demand and kept.
- **Fixed**: the thumbnail grid is centred in its area again (it was shifted left by one gap).
- **Fixed**: stacks by palette and colour searches are redone as soon as the palettes arrive; a palette read while the panel was drawn could leave a series cut in two.
- **Added**: the composition overlays show over the large colours image, to see the colour masses against the thirds, the spiral…: `o` and `Shift+O` work behind the box, or pick one in its new "Overlay" list.
- **Added**: perceived colours are now kept in the cache with each palette, and the eye of the Colours section applies to searches too: "Colour", "Similar colours", the binoculars and stacking by palette search in perceived colours when it is on. Palettes are computed again once. On the command line, `--perceived` applies to the palettes and `--find`. Setting: `[colours] perceived_side`.
- **Fixed**: in full screen, the colours' source follows the render shown ("Same as the view"): changing it with `r` no longer leaves the palette on the grid's render.
- **Added**: the eye (or the four pixels) also sits in the colour box, next to the eyedropper, and in the filter above the reference target (the colour patch now sits above the reference photo), so you can always see whether you search in perceived or measured colours; a click toggles.
- **Added**: the large colours box has binoculars too, right of the step: they search for the colours shown; "Cancel" brings the large colours back.
- **Large colours**: a box shows the highlighted photo as is, in its average colour (the dominant), or in 2 to 8 colours, to see the balance of colour masses; false colours make close colours easy to tell apart. Open it with `g c` or from the Colours section; `<leader> c 0` to `8` picks the number of colours, `<leader> c p` the perceived colours, for the panel's palette too. From the command line: `tri <folder> --colours --posterize K --to <folder>`. An experimental "Perceived colours" switch shows the colours as the eye sees them, adapted to the surrounding light (`--perceived` on the command line). Settings: `[gui.colours_view]`, `[colours] perceived_*`.
- **Changed**: the large histogram opens with `g i` (was `Shift+I`), like `g c` for the large colours.
- **Changed**: digit shortcuts (ratings, `f 3`, `c 3`…) answer the typed character, wherever it comes from (top row with or without Shift depending on the keyboard, numeric keypad): "Shift+3" only held on AZERTY. A `Shift+3` kept in `[keys]` stays the key.
- **Added**: in the panel, right of the colours' source, an eye (perceived colours) or four pixels (measured colours) that a click toggles, and binoculars that open the colour search.
- The filter bar now shows the colour labels right after the flags, before the computed filters, and its colour, similar-palette and similar searches follow the panel's order.
- **Set the reference with the mouse**: a small target next to the reference thumbnail (Similar colours, Similar) takes the highlighted photo as reference.
- **Manual**: a short section on searching by colour, with a capture of the colour box.
- **Colour harmonies**: in the colour box, choose the painters' wheel (red, yellow, blue, the default) or the screen's wheel, then a harmony (complementary, split complementary, analogous, triad, rectangle, square, shades): the search colours follow the current colour, and dragging a dot on the wheel turns the whole harmony. The box also has its tolerance slider and the number of photos found, a hierarchical search widens the tolerance rank by rank, "Search for these colours" (the binoculars next to the colours' source) starts from the photo's main colours, and the box works from the keyboard (1–5, arrows or hjkl, a, m, w, p, +/-, Enter). Settings: `[gui.colour_search] wheel` and `key_*`, `[colours] colour_widen`.
- **Fixed**: the bottom rating bar no longer disappears when a filter shows nothing; its buttons are greyed instead.
- **Fixed**: quitting tri while in All photos now reopens All photos at the next launch (the way back still leads to the last folder).
- **Fixed**: a folder shown with a development render (darktable, RapidRAW…) came back in camera JPEG when tri reopened it at launch.
- **Search several colours at once**: the colour box takes up to 5 colours, and an image must contain them all. Choose **Absolute** (all colours count the same) or **Hierarchical**: the images where the first colour covers the most come first, then the second colour breaks ties. A third mode, **Average**, compares the average colour of each photo with the first colour: it finds photos with a cast of that colour, not those that only contain a little of it. The grid follows each change in the box live; Cancel brings back the previous search, Reset empties the box. The 5 search colours are swatches: click "+" to store the current colour, click a colour to adjust it with the wheel, right-click to clear it. The box also has swatches: 6 pure colours, 6 "photo" colours (sky, foliage, skin, sunset, sea, earth) and 6 of your own, kept in the configuration. A new **Proximity** sort orders the results of colour, palette and similar-image searches from the closest; the searches themselves only filter, so you can also keep them sorted by name or date. Starting a search switches to Proximity, and stopping it brings back the previous sort. From the command line: `tri <folder> --colours --find "#d0a080,#6a7a80" [--hierarchical|--mean]`. Settings: `[gui.colour_search]`, `[colours] colour_hierarchy` and `colour_proximity`, `mean_lightness`.
- **Watched folders**: right-click a folder and choose "Watch this folder" (or press `w` in the folder panel); an eye marks it in the tree. tri walks watched folders in the background at launch, after 10 minutes of inactivity, and walks a removable disk when it is plugged in (never a camera card). All photos then knows their photos without opening each folder. A renamed folder, or a photo moved on its own outside tri, is found again with its notes and palettes. Settings are in `[index]`: `roots`, `walk_at_launch`, `walk_plugged`, `walk_idle_minutes`, `walk_depth` and `walk_pause_ms`.
- Switching the shown render no longer makes a notes conflict appear. RapidRAW keeps a single colour, so its sidecar holding one of the photo's colours now counts as agreeing. A render by external software never changes the photo's sidecars any more.
- **Find a moved folder**: in All photos, photos whose folder is gone are greyed, with the reason on hover: disk unplugged, or folder not found. "Find its folder" (`g l`, right-click, or the icon in the middle of a greyed thumbnail) looks for it on the disks, the home folder and the favourites, and checks that it holds the same photos. If it is not found, a box asks where it is. The index, the cache and the sorting data then follow it.
- Camera cards (under a `DCIM` folder) are never added to the index.
- The folder opened at launch is now recorded in the index, and a folder moved or renamed in tri takes its index entries along.
- Photos moved, renamed or copied in tri stay in All photos at their new place, even in a folder never opened. A folder renamed outside tri and reopened at launch no longer erases what the index knew about it.
- An unreachable photo keeps its last known ratings, flag and colours (kept in the index), so rating and colour filters still find it, greyed. Upgrading the index keeps everything it knew.
- **A renamed folder is recognised**: opening a folder that was renamed or moved outside tri recognises it from its photos. Its view, notes, cached computations and index entries follow it, with no need for "Find its folder".
- **"Similar" everywhere**: the stacks' fingerprints are now kept in the search index, and All photos loads them at once, so the Similar filter works across every folder without reading each photo's cache entry. The index database is rebuilt once.
- **All photos**: a virtual folder at the top of the folders panel gathers the photos of every folder already opened or computed, and its filters search them all. It opens at once from the search index, then completes in the background; `g a` goes there and back (Escape returns too), and filters stay set, so a filter set in a folder then searches everywhere. From there, "Show in its folder" (`g f`, or the right-click box) opens a photo's real folder with the photo highlighted.
- **Similar** filter (`f m`): photos that look like a reference photo, as stacks do. The reference is shared with similar colours (`f l`): taken from the highlighted photo, shown at the right of both filters, kept until removed (click its thumbnail) or replaced (`f t`, or the right-click box). Contains this colour is now `f o`, and the `f` menu says "Sharp" like the panel.
- **Panels from the keyboard**: `<leader> s`, `g`, `t` go straight to the sources (folders), the grid and the tools (right panel); the panel with the keyboard has a short accent line in its top left corner, the grid included, and the right panel's search sliders move with ← / →.
- **The search index remembers every photo seen** (groundwork for "All photos"): opening or computing a folder notes its photos (path, size, date), and those gone from it are forgotten; the index database is rebuilt once.
- **darktable renders no longer collide**: only one `darktable-cli` runs at a time (a grid render and a folder development started together failed with "database is locked"), the error shown is darktable's own "ERROR" line rather than the AppImage's last warning, and a failed render is no longer relaunched on every frame.
- **Crash fixed** in the right panel when the list had just shrunk (a palette search) while stacks were not yet regrouped.
- **Removed analyses leave everything behind them**: with exposure removed, the histogram, the large histogram and the zones go too; the settings of a removed analysis are hidden in the settings window and in the command palette, and a page that belongs only to it says so, with a link back to *Folder analyses*. Stack keys stay without automatic stacks, since they also serve a photo's developments.
- **Palette search index** (groundwork for searching every folder): each computed palette is also noted in `index.sqlite` in tri's data folder, with a fingerprint of the photo's content, so a moved photo keeps its palette. It holds nothing irreplaceable and can be deleted at any time; `[index]` settings.
- **Folder analyses can be turned down** (settings, *Folder analyses*): exposure, sharpness, stacks and palettes each run in the background, on demand (nothing in the background; the tool stays greyed until the folder is computed with right-click › Compute) or removed (the tool leaves the bars, the panel, the menus and the help). The old `[scheduler] exposure`, `[sharpness] background` and `[similarity] background` keys still work.
- **Filters wait for their analysis**: sharpness, exposure, similar colours, colour and automatic stacks are greyed out while their analysis is being computed, with how far it is.
- **Colour search** (#492): a colour picked on a photo now finds that photo — the search measures the real share of nearby pixels, not just the palette's average colours. The eyedropper shows the averaged area with a reticle, magnified in the loupe (`m` held).
- **Compute on a folder** (#555): right-click a folder, "Compute": thumbnails, RAW renders, histograms, sharpness, stack signatures or palettes, or everything, each in the background with its own line in the status bar; also `tri <folder> --compute …`. On a selection too, from the right-click box on an image, where the rating actions and the computations are now text lists.
- **Stacks by palette** (#492): under "Stack automatically", stack by likeness (bursts) or by palette (series: same light, same background), kept per folder.
- **Slow-folder opening box**: a single animation, on the current stage (the large one by the title is gone).
- **Contains this colour** (#492): the eyedropper (in the grid or in full screen) or a click on any colour of the Colours section; the grid shows the images with a close colour, the closest first, with a single tolerance slider. Palette searches sit in the Filter section; black and white or toned images never mix with colour ones; the palette source list follows the shown-render list (one entry per development program).
- **Similar colours** (#492): from the Colours section or the `core.filter.similar_colours` action, the grid keeps the images whose palette is close to the selected one's, closest first, with a threshold slider; every development is compared with the finished-renders source.
- **Palettes of every finished render** (#492): with the finished-renders source, the Colours section shows each development of the photo (darktable clones, other software), each under its name.
- **Colours section in the right panel** (#492): choose a source (camera JPEG, raw data, finished renders) and see the selected image's colours as a band, a colour wheel and a list (click a colour to copy its `#rrggbb`); the folder's palettes are computed in the background with their progress in the status bar.
- **Colour palettes from three sources** (#492): camera JPEG, raw LibRaw data or finished renders, one palette per image and per source in the cache, computed in the background once a source is chosen; `tri <folder> --colours [--source camera|raw|developed]`.
- **Colour palettes, first step** (#492): the engine extracts each image's main colours and their share (OKLab), compares palettes and measures the share of a colour; settings in `[colours]`. Nothing visible in the interface yet.
- **Histogram after moving fast** on a slow drive: the image you stop on is read first, instead of waiting behind every image passed through.
- **Settings window**: with a search typed, ↑ / ↓ go through the sections found and Enter opens the one pointed at.
- **Position bar in full screen** (#537): where you are in the shown list, by default three bars (photo in the stack, stack in the list, photo in the list) under the histogram of the right panel; also one bar split into a segment per stack, and on the image; set in `[gui.position_bar]` (`shape`, `place`).

## 1.0.0-beta.2 — 2026-11-20

Second beta: RAW+JPEG pairs grouped as one photo, a folder summary that filters,
viewing adjustments and colour management, versions in tiles and side by side, batch
rename, export templates and queue, rating from the command line, a responsive window on
slow drives (iCloud, NAS), Cmd shortcuts on macOS, and the fixes from the tests on macOS,
Linux and Windows.

- Status bar: while the developed renders of a folder are checked against the cache, it
  says "checking the cache"; "developing" now only counts the renders actually redone,
  and nothing shows when everything was already in the cache.
- Export with output sharpening or of a version (through darktable): the photos are
  rendered and written one at a time, so the progress bar moves with each photo instead
  of staying at 0 until all of them are rendered.
- Folder panel: iCloud Drive appears in the Network section (macOS; also iCloud for
  Windows). It was hidden in the Library folder.
- Fixed a crash when the grid was refiltered twice before its stacks were rebuilt, for
  example after a filter that left no photo.
- Log window: long messages wrap inside the window instead of spilling out on the left.
- Export through darktable: the progress bar moves as each file is written. It used to
  stay at 0 until the end, because darktable only reports its files when it exits.
- macOS: the application shortcuts use Cmd, like every Mac application (Cmd+Z, Cmd+C,
  Cmd+E, Cmd+, …). `Cmd+` in the shortcuts is Cmd on macOS and Ctrl elsewhere; the vim
  and tmux keys (Ctrl+U / Ctrl+D / Ctrl+R, the leader Ctrl+B) and the history (Ctrl+H:
  Cmd+H hides the application) stay on Ctrl.
- Sharpness is judged in capture order whatever the grid's sort: sorting by stars or name
  no longer changes which photos count as neighbours, nor the blur verdict and its label.
- The `?` help scrolls with the keyboard again (arrows up and down, page keys, Ctrl+U /
  Ctrl+D), and the arrows no longer make its search field blink.
- The box shown while a slow folder opens is airier: the folder's name as its title, then
  its three stages (image list, ratings, folder settings) ticked off as they finish.
- Rating a photo in full screen under a ratings filter no longer makes it blink out (on a
  slow drive, vanish for several seconds) while the folder is filtered again.
- Changing or pasting viewing adjustments no longer freezes the window on a slow drive:
  the thumbnails to redraw are read from the cache in the background.
- Opening a folder on a slow drive no longer freezes the window while tri looks for the
  photos developed in darktable (39 s on 1,811 photos on iCloud), nor while the folder
  panel shows which folders write ratings into images: both are read in the background.
- A grid sorted by capture date no longer restarts the background work over and over
  while the similarity signatures are read: it is sorted once they are all there.
- Opening a folder on a slow mount (iCloud, NAS): the XMP sidecars checked for darktable
  developments are opened 16 at a time instead of one by one (`[gui.folders]
  sidecar_check_threads`); 300 sidecars on a simulated slow drive: 19 s → 3 s.
- Ratings show at once and are written in the background, in order: on a slow drive
  (iCloud, NAS), rating no longer freezes the window. A failed write brings back what is
  on disk and says so; it is no longer remembered as written.
- The version chips of the full-screen image, the folder's kept view and its kept stacks
  are read and written in the background, in order: on a slow drive, browsing and
  filtering no longer freeze the window.
- The folder panel's pair marks and the selected image's histogram are read in the
  background: on a slow drive, browsing folders and images no longer freezes the window.
- Development tools: `TRI_IO_WATCH=1` reports every disk access made from the interface
  thread, and `TRI_SLOW_IO_MS` simulates a slow drive (iCloud, NAS), to find what can
  freeze the window there.
- Finding where a folder keeps its data no longer holds a lock while it reads the drive:
  on a slow mount (iCloud, NAS), the cache, the engine and the window no longer wait
  behind one slow lookup, which froze the window for seconds at launch.
- The "Opening…" box of a slow folder shows that it is alive: a larger spinner, turning
  smoothly, and the time elapsed.
- Similarity signatures, sharpness scores and exposure badges are read from the cache in
  the background: with a cache on a slow drive (iCloud, NAS), the window no longer freezes
  for seconds while a folder is being analysed.
- The grid reads its thumbnails from the cache in the background: a cache on a slow drive
  (kept in iCloud, on a NAS) no longer freezes the window (`[gui] grid_read_threads`,
  `grid_read_keep`).
- Moving a folder: the dialog says where its cache will go. A cache kept with the photos
  (a stick, a disk) moved to a place that does not keep its own (iCloud…) is now kept
  with the moved folder, so that it follows it on other computers, instead of staying in
  this computer's cache.
- Opening a folder on a slow drive (iCloud, NAS) no longer freezes the window between the
  click and the opening: the folder's data is read in the background, and the "Opening…"
  box says which step is under way (list, ratings, folder settings).
- A folder reopened on the image one was on keeps it at the top of the grid while the
  stacks form: the grid no longer scrolls by itself and stops on grey thumbnails.
- A folder moved to a FAT32 stick with its cache no longer computes everything again: the
  cache key keeps the modification date to 2 seconds. The cache format changes (`v5`):
  previews and analyses are computed once more after the update.
- `f k` (also `<leader> f k`) shows the filters in use and the number of photos left,
  large, in a box in the middle of the screen; it follows filter changes and closes
  with Esc (`[gui.grid] filter_count_size`).
- Clearing the filters in the grid goes back to the first image, at the top, in a single
  jump (the grid used to stop somewhere in the middle, after several moves).
- Filters: `f d` clears every filter; Esc after `f` now only closes the menu, as after
  the leader (it used to clear the filters). The filters are also reachable after the
  leader (`<leader> f 3`), listed under "f" in its menu.
- Adjustments on many images no longer freeze the interface: from `[gui]
  adjust_background_from` images on (20), pasting, harmonising and saving are done in the
  background, with "Adjustments: n / N" in the status bar.
- Adjustments: an image whose balance is beyond the range of the kelvin slider no longer
  gets it rewritten (and an extra undo step) just by being shown in the panel.
- Full screen: the ↑ / ↓ buttons of the bottom bar are named "Previous stack" and "Next
  stack" (their tooltip said "Row above" / "Row below").
- Offloading a card: the "not enough room" messages are shorter, with sizes in GB
  ("Not enough room: 12.4 GB to copy, 7.8 GB free."); the explanation of "Offload anyway"
  moved to its tooltip.
- The bottom bar and the filter bar no longer rearrange themselves: buttons that do not
  apply (stack buttons without stacks, development arrows on a photo without
  developments) stay in place, greyed out darker, instead of disappearing.
- The "current stack only" filter button has its own icon (a small stack between framing
  corners), no longer the same as the stacks switch.
- After a filter change, tri can start again from the first image instead of staying on
  the selected one: `f g` or the new bottom bar button (next to the stack entry) turns it
  on or off (`[gui] filter_restart`, remembered).
- In fitted full screen, the mouse wheel goes to the next image (down) or the previous
  one (up), one per notch (`[gui.view] wheel_step`); zoomed in, it still moves the image.
- Linux: an ejected disk no longer stays in the folder panel when its mount folder is
  left in `/media`; only real mount points are shown as volumes.
- Exporting several versions at once ("Export the N versions", "Export all") now ends
  with a single summary bubble for all of them, instead of one per version.
- Slow mounts (iCloud Drive, NAS) no longer freeze the window: the folder panel reads
  the folders it unfolds, rereads and favourites in the background, with a spinner on
  a folder still being read (`[places] read_wait_ms`), and the open folder's watch takes
  its new reference itself after a rating instead of rescanning the folder in the
  interface.
- Versions: deleting a version now asks for confirmation everywhere (comparison, frame editor, full-screen list); Enter deletes, Escape keeps. In the versions comparison, each pane's label also gives the version's export preset, or says it has none. Obvious key hints ("Enter: …", "Esc: close") are gone from dialogs, tooltips and the help. Escape from an image or a version opened full screen from a comparison now goes back to that comparison (it went to the grid).
- Versions comparison: a "Versions" section in the right panel filters the panes by render (camera JPEG, RAW render, a development), one box per render with its number of versions.
- Versions can be deleted where they are looked at: in the versions comparison, Delete (`x` in vim) deletes the marked versions, otherwise the active one, in one undo step; the frame editor of an existing version has a "Delete the version" button (and the same key, not while typing the name).
- Export dialog: with "Export the versions" checked, "The whole images too" also exports each whole image (those without versions included) with the dialog's preset, folder and name.
- darktable: when a render fails because the installed darktable is older than the one that made the development (for example AgX from darktable 5.x with the 4.6 of Linux Mint 22), the error now names the unknown modules and the installed version, and advises installing an up-to-date darktable. darktable's standard output is also kept in the log.
- Versions belong to their render: the versions comparison shows each version in the render it was framed on (camera JPEG, RAW render or a development), never in the grid's render, so what you see is what is exported. The "Original" pane takes the active version's render. A version framed on a development whose software is missing is shown as unavailable and is not exported in another render.
- Export dialog: when the marked images have versions, an "Export the versions" box exports them instead of the whole images, each with its own export preset, folder and name (the dialog's preset for those without one). A second box, "This preset for every version", applies the dialog's preset, folder and name to all of them.
- Versions of a darktable development are now kept in its darktable sidecar (`IMG.RAF.xmp`, next to its ratings) instead of a stray `IMG@dt.RAF.xmp` file named after tri's internal path. Existing stray files are still read, and taken over at the next change without losing anything.
- Selection: Shift+click, visual mode and "select all" no longer mark the photos and developments hidden in a folded development stack. Four thumbnails marked are four images, not seven, and an export no longer sends the same photo several times.
- Saving the first version of an image with no `.xmp` sidecar no longer shows a ratings conflict: the new sidecar now carries the ratings tri keeps for the image (for example stars written inside a JPEG) instead of empty ones.
- Versions side by side (#393): the versions badge of a thumbnail, `<leader> v v` (also from full screen) or the palette open the comparison with one pane per version, cropped, with linked zoom; "Original" shows the whole image as the first pane. Ctrl+E exports the active version; marked versions (Space, Ctrl+click) or "Export all" go together, each with its preset, through the export queue. `v` edits the active version and comes back to the comparison.
- Export: the file names are a template per preset (`file_name`), with the batch rename fields: `{name}`, `{date}`, `{time}`, `{folder}`, `{camera}` and `{n}`, the rank in the export (`{n:3}` = 001); `{name}` by default. The export dialog has a "File names" field under the folder, remembered per preset like it; `tri --export … --name <template>` on the command line. The former `suffix` key still works (`-web` reads `{name}-web`) (#485).
- Template fields: `{folder}` is now the folder name in full, with its date; `{folder_short}` is the name without the leading date (what `{folder}` gave before). The default batch rename template becomes `{date}_{folder_short}_{n:3}`.
- Settings window and help: the same six collapsible headings (General, Import and files, Sort and rate, Display, Develop and export, Advanced), to discover them without searching. The settings open on Language; the help gets two columns like the settings (topics on the left, their shortcuts on the right; the arrows change topic). Hovering a help line shows "Edit…", which opens the settings on that shortcut.
- Settings window: no more walls of text. Every long comment of the example configuration starts with a one-line summary, the only part the window shows; the reference that follows stays in the file and is still found by the window's search (#486). An empty "Data [data]" page (its only setting is a commented example) is no longer listed.
- Shown render list (full screen): a developer that has not developed the photo says so (greyed "not developed" entry in the list, "no Darktable development" in the status bar instead of "not developed yet (<leader> rr)": tri renders a development made in the software, it cannot make one); the entries line up, with or without a bookmark, and the highlight spans the whole list (#487).
- **Template fields in the help** (#484): the F1 help lists the fields of the batch rename
  and export folder templates (`{date}`, `{time}`, `{name}`, `{n}`, `{folder}`, `{camera}`,
  `{source}`), each with an example and where it can be used; search "template" or a
  field.
- **Settings window: one sentence for the presets** (#483): the export and version preset
  pages showed the whole key reference of the example file under their title; they now
  show one sentence, the reference staying in the file for hand editing.
- **A grouped pair's JPEG keeps its own adjustments** (#482, closes #481): +1 EV set on a
  RAW also showed on its camera JPEG, which clipped. Each file now keeps its own: with
  one shared sidecar (Adobe convention, `IMG.xmp`) the JPEG's go under
  `tri:AdjustJpeg`, and syncing over a selection, "apply to the selection" and paste no
  longer pass from a RAW to its grouped JPEG or back.
- **Export folder as a template** (#479, closes #480): a preset's folder is a template —
  `{source}` (each image's folder), `~/…` or `/…`, and the batch rename fields `{date}`,
  `{time}`, `{name}`, `{folder}`, `{camera}` (`~/Images/Export/{date}_{folder}`) —
  instead of the implicit "a relative `export` is next to each image" (`export` now reads
  `{source}/export`, the default). The export dialog shows the template itself, without
  the "Destination" line below, an error in red for an unknown field; a folder typed or
  picked with Browse is remembered as is for its preset, across sessions.
- **Batch rename** (#478, closes #439): with several photos selected, `F2` (or Rename in
  the right-click dialog, no longer greyed) renames them all by a template of fields in
  braces — `{date}`, `{time}`, `{name}`, `{n}` / `{n:3}`, `{folder}`, `{camera}` — numbered in
  grid order, with a live preview of the new names. Pairs, sidecars and clones follow; a
  name already taken or given twice is shown in red and blocks the whole batch; one
  undo step. Default template `[files] rename_template`.
- **Export queue** (#477, closes #400): `Ctrl+E` during an export is no longer refused
  ("An export is already running", easy to miss); the new export waits its turn and
  starts when the previous one ends, with what was asked (images, preset, folder,
  render). Each waiting export has its line in the status bar, with a × to remove it;
  each keeps its own end bubble and report line.
- **Settings errors in plain words** (#476, closes #353): a refused value no longer says
  "invalid value: integer `-2`, expected u64" but "expected a whole number, zero or
  more (given: -2)", in the interface language; an unknown choice lists the possible
  ones, a mistyped key suggests the closest ("did you mean "thumbnail"?"), a key given
  twice is said so. Same at startup for an invalid configuration file, which keeps its
  line and column.
- **Changelog fragments** (#475): each pull request now writes its changelog entry in
  `changelog.d/<PR>.md` and `.fr.md` instead of the top of the changelogs, so pull
  requests open at the same time no longer conflict; `scripts/changelog.py` checks them
  (in the CI) and gathers them into `CHANGELOG.md` / `CHANGELOG.fr.md` for a version.
- **A grouped pair is filtered as one photo** (#474): under a content filter (well
  exposed, sharp, ratings…) the JPEG of a grouped pair follows its RAW; judged on its
  own while the analyses arrived, it left the filter, the pair's thumbnail switched
  between the JPEG and the RAW and the grid flickered.
- **Ejecting waits for tri's own work** (#473): a USB stick tri was still busy with (a
  folder just moved there, renders running) was refused "target is busy"; ejecting now
  stops the development batch on it and retries a few times while the running
  computations finish (`[places] eject_retries`, `eject_retry_ms`).
- **No more "Enter / Esc" hint** (#472) next to the buttons of the export, rename,
  copy / move and delete dialogs: it goes without saying.
- **Offloading says what it is doing** (#471, #469, #470): the progress shows the step
  (preparing, copying, writing to the disk, verifying), the file, the throughput, and
  "Nothing has moved for n s" when it stalls, to tell a slow copy (a USB stick) from a
  stuck one. "RAW only" and "Group RAW and JPEG" exclude each other: both stay in place,
  one greyed while the other is checked.
- **Folder summary counts photos** (#468): in a grouped folder a pair is one photo
  (472 files made 236 photos, ratings were counted twice); "Photos" = pairs + RAW alone
  + JPEG alone, each a filter; developments show the photos shown and the developments,
  "2 (3)"; under them, "Camera JPEG" and "LibRaw" (RAWs only LibRaw develops, out of all
  RAWs; a click shows what is left to develop). Also: the "developed" filter keeps the
  JPEGs developed in darktable (it kept RAW files only, one photo less than counted).
- **Grouped pairs: the real JPEG, and a default cover** (#467, closes #391 and #392):
  with the camera JPEG render, a grouped pair shows the JPEG file itself, at its true
  resolution (full screen and 1:1 included) instead of the RAW's embedded preview; with
  the "Cover" render, a photo without a chosen cover shows `[gui.grid] cover_default`:
  its latest development (default), the camera JPEG or the LibRaw render. Also: the
  development reel of a thumbnail is no longer hidden under a landscape image.
- **Grouped pairs: summary filter, offload and folder mark** (#466, #392, closes #388):
  in a grouped folder the summary's "RAW+JPEG pairs" line is a filter (the pairs only);
  offloading a card that has pairs offers "Group RAW and JPEG", kept for the session
  folder; a grouped folder has a small mark in the folder panel.
- **One "Shown render" list in full screen** (#465): the View section's list no longer
  turns into "Before / after" on a development while stepping through the images; it
  keeps its title and choices, says which render is on screen (camera JPEG, one entry
  per development of the photo, e.g. "Darktable" and "Darktable · clone 1", with the time
  of its sidecar, the other software, LibRaw), and choosing one shows that render of the photo (its
  development, the JPEG of a grouped pair, the "before" of a development) or, if the
  photo has none, becomes the shown render of every photo. A bookmark in front of each
  render that can be the photo's cover (camera JPEG, each development, LibRaw render)
  makes it the cover in one click and shows it; one cover per photo (filled; in the
  closed list, between the name and its detail, "RAW ▮ LibRaw", when the render on
  screen is the cover), a
  development of the grouped JPEG is marked "· JPEG". Also: changing the grid's render
  now updates the thumbnail of the development just viewed in full screen too, and a
  folder opened at launch lists the developments of the software found at startup
  (they were left out until the first render change).
- **Grouped pairs: three-way filter** (#464, #392): in a grouped folder the type filter
  has three checkboxes, RAW (without a JPEG), RAW+JPEG (the pairs) and JPEG (without a
  RAW), combinable, stepped by the type key. Also: a darktable development of the JPEG
  joins the RAW's stack too, and the status bar counts photos (the grouped JPEGs with
  the developments).
- **RAW+JPEG pairs grouped as one photo** (#463, first part of #392): in a grouped
  folder a pair is one thumbnail, the camera JPEG filed with the RAW's developments
  ("Camera" chip, Shift+V to unfold). Off by default: opening a folder that has pairs
  asks once ("Don't ask again" makes the answer the global setting, `[files]
  group_pairs` = `ask` / `separate` / `grouped`); the decision is kept per folder and
  changed from the folder's menu or the palette (`core.dev.pairs`).
- **CI: a failed test is retried once** (#461): the tests run through cargo-nextest on
  GitHub; a test that only passes on the retry is marked FLAKY (lost simulated clicks on
  GitHub's machines) instead of blocking the pull request; a real bug still fails twice.
- **No "Base" tab on a JPEG** (#458): exposure and white balance of the adjustments
  are for RAW files; on a JPEG (or another already developed image) the tab is hidden and
  "Style" opens instead, unless the image already has a base, kept to remove it.
- **The cuts of a version in tiles are shown** (#460): in full screen, a version in
  tiles has its cuts drawn on the image, as dashes alternately light and dark, readable
  on any image (`[gui.crop] tile_dash`, `tile_line_width`, `tile_opacity`).
- **Versions in a grid** (#459): the "Tiles" part of the version bar is now columns ×
  rows, for a vertical strip (1 × 3) or a grid (2 × 2, 3 × 3); `g` / `Shift+G` one row
  more / less (`c` / `Shift+C` stay for the columns); `rows` key in the version presets.
- **The grid exports what it shows** (#457): Ctrl+E in the grid follows the thumbnails'
  shown render (camera JPEG, LibRaw render or a development software), adjustments
  included; it went through darktable whenever darktable was installed, without the
  adjustments.
- **Adjustments follow the export** (#456): exposure, white balance, contrast,
  saturation and black and white are applied when exporting through LibRaw (RAW render,
  camera JPEG, flat images), the exposure on the sensor data for a RAW; computed in 16
  bits without clamping, whatever the export colour space. "JPEG as is" stays a pure
  copy. Also fixed: the "Linear Rec709" and "Linear Rec2020" export spaces kept the sRGB
  curve when converting an already developed image.
- **A version in tiles, for a carousel** (#455): a version can be cut into equal tiles
  side by side ("Tiles" list in the version bar, `c` / `Shift+C` one more / less), each
  at the chosen ratio, the cuts drawn on the frame; the export writes one file per tile,
  numbered (`DSCF0001-Pano_1.jpg`, `_2`…), each at the export preset's size. A built-in
  "Carousel" preset: two 4:5 for an Instagram panorama. `tiles` key in the version
  presets.
- **The versions badge edits** (#454): a click on the badge of a thumbnail reopens the
  frame of its version, or with several opens the image full screen with the first one
  shown (the "Version" list to pick, edit or delete); it started a new version. "Edit"
  and "Delete" in that list look like its other items.
- **Folder summary: versions and cache** (#453, part of #388): a "With versions" line
  (counted in the background, a filter like the other lines), and the folder's room in
  the cache with a "Clear" button (asks for confirmation). `f Esc` now also removes the
  summary's filters.
- **The command line in the help** (#452, fixes #441): F1 lists the commands after the
  shortcuts, by theme, searched like them, with their form; a click unfolds an example
  filled in with the open folder or the selected images, and a button copies it. The help
  window has a narrower label column where long labels wrap, a little air between the
  lines and the example in a frame (`[gui.dialogs] help_width`, `help_label_width`,
  `help_row_padding`, `help_example_margin`). A short paragraph in the manual.
- **`tri --help`** (#451, part of #441): every command of the command line explained
  by theme, with its options and an example (`-h` too); the short usage shown on an
  error comes from the same description.
- **Rate from the command line** (#450, fixes #275): `tri <image>... --stars N
  --color red,…|+blue,-red|none --flag accept|reject|none [--dry-run]`, or the list of
  images on standard input; colours replaced, or added and removed keeping the others; the RAW+JPEG pair and the main developments follow, sidecars as in the
  interface.
- **Filter bar: the stars comparison looks like the other buttons** (#449): "≥ / = / ≤"
  is drawn like the ∨ / ∧ of the colour filter, same size, grey frame on hover, and the
  usual gap after "FILTER".
- **Colour filter: all the colours or one of them** (#444): with several colours per
  photo (`[xmp] multiple_colors`), an ∨ / ∧ button before the colour dots of the
  filter bar asks for photos carrying all the chosen colours instead of one of them
  (action `core.filter.colors.all`, no default shortcut).
- **The folder summary filters** (#443, part of #388): a click on a line of "This folder"
  shows that filter alone (an extension, a software's developments, not rated, with
  stars, accepted, rejected, with a colour label or one colour, in conflict), the line
  lights up with the background of the open folder; a second click, or
  "Photos", removes every filter.
- **Summary of the open folder** (#442, part of #388): a "This folder" section at the
  bottom of the folders panel, folded by default, counts the photos per type, the
  RAW+JPEG pairs, the developments per software (greyed when the software is missing or
  disabled), the culling progress (not rated, with stars, accepted, rejected), the
  ratings in conflict, and says where tri's data lives. Clicking a line to filter comes
  next.
- **Right-click on a selection acts on the whole selection** (#440): ratings and file
  actions of the right-click dialog apply to every selected image, as the keyboard does
  (a checkbox goes back to the right-clicked image alone; rename stays one image at a
  time, #439). The rating bar now says it "acts on the N selected images", not only
  their ratings.
- **Offloading to a full destination stops and asks** (#438): it used to fail without a
  word, every following file in error. The copy now stops on the file that did not fit,
  and the dialog comes back (even from the background) with what is done, what is left
  and the free room, until "Retry" (after making room) or "Give up" (the rest stays on
  the card, nothing deleted or ejected). Before the copy, the dialog warns when the room
  is not enough; on the command line, a message and an error exit code.
- **Offloading: the session is dated by its newest image, and what was already offloaded
  is skipped** (#437): the suggested folder takes the date of the newest image to copy
  (it took the oldest); what an earlier offload copied anywhere is now left out by
  default (`[offload] skip_known = true`, from the offload history), the dialog says how
  many images are already offloaded and how many are new, and an "Offload again the n
  images already offloaded" checkbox copies them anyway (to offload a card a second time
  elsewhere).
- **A known folder stays quick when its cache is partly redone** (#436): what is still
  cached (grouping signatures, sharpness, exposure, a 1:1) is delivered at once instead of
  waiting behind the thumbnails being recomputed, so the stacks form right away after a
  change of the cache keys (as after colour management).
- **A development software just written is started anyway** (#435): on Linux, a tool
  refused for a moment with "Text file busy" is tried again a few times (155 ms at most);
  it made the CI fail now and then.
- **One setting for the histogram after adjustments** (#434): the "Histogram after
  adjustments" checkbox, the large histogram's button and `e` now switch the same
  setting and reflect each other; with the checkbox ticked, the button could no longer
  bring back the real data.
- **Developed images no longer dull in the grid** (#433): the grid copies of
  developments carry the working colour profile, but it changed from one launch to the
  next (creation date) and was then taken for sRGB, so the copies were converted a second
  time; full screen was right. The profile is now always the same, and the older copies
  are recognised.
- **No flash of another render between developed images** (#432): going from one
  developed image to the next in full screen, the camera JPEG (or the RAW render), loaded
  sooner, showed for an instant between the thumbnail and the development; full screen
  now waits on the thumbnail, which already shows the development.
- **Checking colours** (#430): a sheet for testers ([doc/en/colour-check.md](doc/en/colour-check.md))
  and the colour charts in `doc/charts`, to check in ten minutes that `tri` displays
  colours right on a calibrated or wide-gamut screen, without building anything.
- **Settings applied at once** (#429): `[adjust]` (automatic exposure and balance),
  `[sidecars]` and `[watch]` changed in the settings window now apply immediately; they
  used to wait for the next launch.
- **Stack covers right from the opening** (#426): while ratings are still being read, a
  stack shows its usual cover even when the list changed a little since last time
  (sorting or filtering by ratings, a moved slider); it used to show its first image.
- **Histogram after the adjustments** (#427): a button in the large histogram (or `e`
  there) shows the histogram, the clipping percentages and the zones of the image as you
  see it, viewing adjustments included; the sensor's saturated share stays shown. While a
  slider moves, the histogram follows at once. A checkbox at the top of the Adjustments
  section switches automatically for adjusted images; a setting lets the grid badges
  follow the adjustments. The histogram is now pinned at the top of the right panel and
  no longer folds; `[gui] one_section_open` keeps a single section unfolded per panel.
- **Colour charts** (#425): `cargo run --release --example colour_charts -- <folder>`
  writes the same chart in every common colour space (sRGB, Adobe RGB, Display P3,
  ProPhoto, Rec.2020, linear ones), as JPEG, TIFF and PNG with their profile, and checks
  that tri reads them all alike. The Display P3 profile given to iPhone HEIC files no longer
  carries a wrong cinema-P3 tag.
- **Colour management** (#423): every image is shown with its real colour space instead
  of being assumed sRGB: camera JPEGs (Adobe RGB too), flat images with their ICC profile
  (16-bit TIFF / PNG converted at their depth), HEIC, and developments with the output
  profile of their history (ProPhoto…; tri never forces one). They go through one wide
  working space (Rec.2020 primaries, sRGB curve), converted once when cached. On Linux and
  Windows, images are converted to the screen profile (`[gui] display_profile`, else
  colord's or Windows's); macOS does it by itself. RAW renders are now read with their
  real tone curve: a little brighter than before, mostly in the shadows. Thumbnails and
  previews are recomputed once.
- **Colours follow the screen profile on macOS** (#421): tri now declares its window in
  sRGB to the system, which converts to the screen profile (calibration included).
  Before, colours went to the screen unconverted: far too saturated on a wide-gamut
  screen.
- **Faster first grid at launch** (#419): thumbnails in RAW or developed render keep a
  small copy in the cache the first time they are reduced; later launches read it instead
  of the whole preview, and the grid no longer fills in one by one.
- **Development thumbnails no longer swap on opening** (#418): a thumbnail whose
  developed render is not known yet (its sidecar being read) stays empty a moment
  (`[gui.grid] render_wait_ms`) instead of showing the camera JPEG and then changing image;
  stack covers too. Same for a thumbnail whose viewing adjustments are still being read: it
  was shown without them, then every adjusted thumbnail was decoded again at once (half a
  second of frozen interface when opening an adjusted folder), and a thumbnail is no
  longer redone when its adjustments are read back unchanged. Stacks opened folded (#417)
  also keep their covers: shown first with their first image, they switched to the real
  cover once ratings and sharpness scores were read; the covers are now remembered too.
  And the grid waits for the folder's ratings: sorted by colour, its first frame showed the
  name order without marks, then reordered. The ratings are read with the folder's list,
  within the opening wait (`[gui.folders] open_wait_ms`): the previous folder stays shown
  until the new one arrives complete.
- **Stacked folders open already folded** (#417): the stacks of a folder are remembered in
  its cache after a complete grouping; reopened with nothing changed, it shows folded at
  once instead of folding on screen. Otherwise the grid waits for its stacks a moment
  (`[gui.grid] stacks_wait_ms`), with a "Grouping stacks…" box on large folders
  (`[gui.grid] stacks_overlay_from`).
- **More kept per folder** (#415): the image where one was (back to it when reopening
  the folder), the unfolded stacks, the "Subfolders" checkbox (`[gui.folders] subfolders`
  for a folder never set; no longer common to all folders), the stack time gap, and the
  software ticked in the "developed" filter. A folder coming from another computer keeps
  the render and the software chosen there, even when they are missing here.
- **"Stack automatically" kept per folder** (#413): like the filters, the sort and the
  thumbnail render; a folder never set takes the configuration's value.
- **Reset a folder** (#412): right click on a folder, Preferences, "Reset this folder…"
  ("this drive…"): one dialog with a checkbox per thing to clear, each with what it
  concerns, measured in the background: cache, tri's data (filters, sliders, covers…),
  ratings and versions. Ratings are reset inside the sidecars, never deleted: only
  stars, colours and flags change, so darktable's or Lightroom's sidecars keep the rest.
  Ratings need "File actions" allowed. Ratings and versions can be undone, in one step.
  "Clear the cache…" opens the same dialog with only the cache ticked, now on every
  folder. Command line: `tri <folder> --reset cache,data,notes,versions [--dry-run]`.
- **Everything on the drive** (#410): "Keep tri's data in this folder / on this drive"
  (right click on a folder or a drive) now keeps, besides the cache, everything `tri`
  remembers about the folders below: filters and sort, slider values, stack covers,
  preferred developments, ratings memory, in a hidden `.tri` folder, by file name only.
  A drive carried to another computer (or a synced folder) keeps everything. Off by
  default: nothing is then written next to the photos (before, `.tri/notes.json` was).
  The offload dialog offers it, ticked when the destination is a removable drive. Moved
  on first opening: the old `.tri-cache` becomes `.tri/cache`, and what the data folder
  kept per folder joins the folder's files. To sync a folder without its cache, exclude
  `.tri/cache`.
- **Dialogs in the centre** (#409): confirmations and dialogs open in the centre of the
  window from their real size (a fixed offset put them askew), the right-click rating
  dialog included.
- **Clear the cache kept with the photos** (#409): on a folder or drive that keeps its
  cache (`.tri-cache`), right click, Preferences, "Clear the cache of this folder…" (or
  "of this drive"), confirmed by a dialog with its size; the cache stays kept there. An
  action, which can be given a shortcut (`core.folders.cache_clear`).
- **Clear the cache from the interface** (#408): at the top of the "Cache" section of the
  settings window, the size of the thumbnails, camera previews, RAW previews, 1:1,
  developed renders and analyses, and the total; "Clear" per row and "Clear all",
  confirmed, in the background, the freed space announced. For example, clear the 1:1
  without losing the thumbnails, or the developed renders after a darktable update.
- **Tidier right-click menu on a folder** (#407): in groups, Access (show in the file
  manager, named: Finder, Explorer, Nemo, Dolphin…; open in darktable, favourite), Folder, Ratings, Development and Preferences; offload
  stays at the bottom. Each group is a submenu that the small button at
  its top right puts at the top level, between two lines (and the icon on its title folds
  it back): everyone arranges their own menu, kept for every folder
  (`[gui.folders] menu_inline`).
- **Viewing adjustments** (#404): exposure, white balance and black and white (channel
  mixer), to compare and cull a series. A new "Adjustments" section in the right panel,
  in tabs: Base (exposure with "Auto", highlight priority; balance in kelvins and tint, as shot, auto on the nearly neutral pixels,
  daylight, cloudy, shade, tungsten, fluorescent and flash presets; eyedropper: click a
  grey zone or draw a frame for an auto balance on that part), Style (creative offset: exposure, warmth, tint, contrast,
  saturation),
  B&W (filter presets, mix kept at 100 % when normalised) and Values (the table to copy
  into a development software); a double-click on a tab resets it; the open folder's right-click menu sets automatic
  exposure, white balance or both on all its images, in the background. With several images selected, "Sync N images" applies
  every change to all of them (a slider shifts each image by as much, temperature by the
  same ratio; a button, auto or preset, computes each one; one undo step). Also copy /
  paste adjustments (exposure and balance matched to the copied image), "Harmonise the
  selection", "Before" to compare. Stored in the sidecar under `tri:`; shown on
  thumbnails and large images. Every slider of the interface now moves by large steps,
  and finely with Shift (`[gui] slider_fine_speed`); both side panels have a minimum
  width (280 points) that the dragged edge respects.
  `tri --adjust <reference> <images>… --to <folder>` sets the reference and applies its
  adjustments to the others: exposure and balance matched to the reference (a photo at
  -1 EV gets about +1 EV), creative offset and black and white copied. It writes the
  adjusted JPEGs and prints the values to copy (`--ev auto`, `--kelvin`). On a RAW,
  exposure is applied to the sensor data. New `[adjust]` section: automatic exposure
  target, kelvins of the presets (#137).
- **Application log** (#403): errors keep a short message in the status bar, and their
  full detail goes to `tri.log` in the data folder: for a development software that
  fails, the image, the command, the exit code and all its messages; also failed
  exports, thumbnails and previews, an invalid configuration, crashes (`crash.log` is
  taken in). Click an error to open the log on its detail. The log window (palette, or
  the help's "Log" button) shows the newest entries first, filters by level, searches,
  copies, and shows the file. "Report a problem" offers the latest lines, to read and
  edit before they are attached to the form. New `[log]` section (size, kept files,
  detailed trace) and `[gui] report_log_entries` (#398).
- **End of an export in the middle of the screen** (#399): the summary ("3 images
  exported", the folder) also shows in a bubble over the images, with "Open the folder"
  ("Show the report" when the files went to several folders). It fades after a few
  seconds (`[gui.grid] export_toast_ms`), waits while the pointer is on it; an error
  stays until closed, even when other exports finish after it (#381).
- **Ctrl+Shift+click in the EXIF rows** (#401): Ctrl+Shift+click (Cmd+Shift+click) adds
  the range from the last clicked row to the selection, keeping what was already
  selected; Shift+click alone still replaces it. A Ctrl+click now also counts as the
  last clicked row, as in the Finder and the Explorer (#390).
- **Search in the `?` help** (#402): with the `?` help open, typing filters the list as
  you type, with the same fuzzy search as F1 and the palette (words of both languages,
  typos forgiven); the letters found are highlighted. Esc clears the search, a second
  Esc closes; `?` still closes (#382).
- **"Developed" filter after disabling the software** (#397): with the filter on,
  disabling every development software in the settings left it visible and active until
  turned off by hand. A disabled software now leaves the filter's list (it comes back
  checked when enabled again); when none of the filter's software is active any more, the
  filter turns itself off and says so in the status bar (#395). With a single software
  left, no more empty line under the filter's box.
- **Empty flag circle on the thumbnails** (#396): with nothing set, the flag's grey circle
  (bottom right) had a thicker stroke than the colour's (top right); it reused the neutral
  icon of the rating controls, whose stroke grows with its size. Both circles are now
  drawn alike (#394).

## 1.0.0-beta.1 — 2026-11-09

First beta: ratings kept in step with darktable and inside the images (embedded ratings,
merge and conflicts, colour lists), command palette and help, zoom and loupe from the
keyboard, comparison of up to 21 images, versions, a review of the shortcuts, and the
fixes from the end-to-end tests on macOS, Linux and Windows.

- **Image count of the filter bar** (#386): "570/571" for 570 photos; a RapidRAW sidecar
  (`.rrdata`) counted in the folder total while its development was hidden, RapidRAW
  being absent or disabled. The total now leaves out the developments of such software,
  like the grid.
- **Several EXIF rows** (#386, fixes #384): Shift+click, Ctrl+click or Cmd+click to add or remove a row,
  Ctrl+A and an icon next to the "EXIF" title to select everything; the selection is a
  grey band across the row instead of blue boxes. Right-click on a row copies its value,
  the selection or everything.
- **Hovering in the side panels** (#386, fixes #383 and #385): the row under the mouse
  (folders, EXIF) gets the same light grey band as the keyboard cursor, across the whole
  width, and becomes the pointed row; the open folder keeps its accent background
  separately. Hovered controls lose egui's white frame everywhere, like the bar icons.
  The metadata copy shortcut (`y`, `Ctrl+C` / `Cmd+C`) copies the EXIF row under the
  mouse without a click. The pointer is a hand over everything clickable in the bars
  and panels (buttons, checkboxes and their label, lists, folder rows), like in dialogs, instead
  of a mix of hand, arrow and text cursor; no text cursor over the bars' texts either.
- **Leaving a comparison opened from full screen** (#379, fixes #376): it went back to
  the grid; it now goes back to full screen, on the active image ("Back to full screen"
  button). Opened from the grid, it still goes back to the grid.
- **Clearer note icons** (#374): "Write ratings into the images" and "Read ratings
  back from the images" share the same picture (a photo with its star) with an arrow
  going in or coming out, so one reads as the reverse of the other; "Generate sidecars"
  shows a sheet with a star and a "+".
- **Show a folder in the file manager** (#375): right-click on a folder, "Show in
  Finder" (Explorer, file manager), like for an image.
- **darktable sees colors set in tri** (#373): the `darktable:colorlabels` list was
  written after darktable's history, and darktable then ignored it when syncing changed
  XMP files at startup. It now goes before the history, where darktable puts it. Sidecars
  already written move it at their next color change.
- **Cited shortcuts up to date** (#372): setting descriptions and a few messages
  (full-screen key reminder, "Before" of a development, version presets…) cited
  hard-coded shortcuts, some of them stale ("Shift+B" to see one's developments, "b" for
  the render). They now cite the action, and the interface shows the shortcuts in use,
  `[keys]` included; a test prevents writing them hard-coded again. An action without a
  shortcut no longer has an empty "()" in its tooltip.
- **Sidecars of both conventions** (#371): `[xmp] sidecar = "both"` creates and keeps up
  to date `IMG.RAF.xmp` (darktable) and `IMG.xmp` (Lightroom, Capture One). Two XMP
  sidecars of the same photo are now both read and merged (before: the most recent only).
  "Generate sidecars" creates the ones the convention expects (set to Adobe, a folder of
  darktable sidecars gets its `IMG.xmp`). Drop-down in plain words: "Darktable",
  "Adobe", "Both", with the file name in grey. The disagreeing-ratings dialog shows each
  source's modification date (a hint: a 2012 sidecar against a 2026 one).
- **Colors: one or several, and fields per program** (#371): in one-colour mode,
  `xmp:Label`, darktable's list and digiKam are written; when `Label` and darktable's
  or digiKam's colour differ (darktable never touches `Label`, which could hide a colour
  changed there), the reading order `[xmp] color_sources` decides (darktable, Label,
  digiKam by default; dragged into place in the settings window). In
  several-colours mode, like darktable, only its list is read and written.
  `[xmp.fields]` (a table in the settings window): one box per program (Label, darktable, digiKam, Lightroom), all
  ticked; an unticked field is neither read nor written, stays as it is and leaves the
  reading order. Drop-down list for `[xmp] embed` in the
  settings window.
- **Ratings kept in step by themselves** (#368): with `[xmp] embed` = `internal`
  (internal and fixed disks) or `everywhere`, each rating also goes into the image
  (JPEG, PNG, WebP, TIFF, HEIC), and a rating merged from another program is written at
  once into the other sources (an XnView colour reaches darktable's XMP). A folder can
  have its own setting, which wins (right-click on the folder, "Ratings in the images":
  as in the settings, always, never), kept in its `.tri` folder and marked in the folder
  panel; it does not apply to subfolders.
- **Ratings changed in several programs are merged** (#368): when darktable changes the
  stars and RapidRAW the colour (or XnView the image itself), both are kept, field by
  field, instead of the most recent sidecar winning, and the status bar says so. `tri`
  remembers what each source said last time (`.tri/notes.json` next to the photos, in
  `tri`'s data folder for a read-only folder). Two sources changing the same field
  differently, or sources never seen together that disagree: an orange sign on the
  thumbnail, and a dialog to choose which ratings to keep (also for every conflict in
  the folder at once); `tri <folder> --conflicts` lists them.
- **Ratings in the images themselves** (#276): JPEG, PNG, WebP, TIFF and HEIC can carry
  their ratings (embedded XMP, without re-encoding, nothing else lost), to find them in
  Windows Explorer, Spotlight, Lightroom, XnView… Read when an image has no sidecar
  (stars set elsewhere). Two actions, on the selection or from the folder menu: "Write
  the ratings into the images" and "Read the ratings back from the images" (changed in
  another program; undoable); `tri <folder> --embed-notes` / `--import-notes`. Never
  into a RAW.
- **No more crash when the graphics memory is full** (21 images compared at 1:1): the
  large textures have a budget (`[gui.view] textures_mb`, 1500 MB); beyond it, an image
  keeps its preview. A graphics card error is now logged and shown instead of stopping
  `tri`; the texture in cause is dropped and the session's budget lowered to what fitted.
  In a zoomed comparison, such an image is enlarged at the same scale as the others, with
  a warning sign. One line in the terminal, the details in `crash.log`. A "Keep N MB"
  button writes the lowered limit into the configuration.
- **A development zoomed at the scale of its photo**: at 100 %, a darktable or RapidRAW
  development (rendered at the preview size) looked ~2.4 times smaller than the photo
  next to it; it now matches the photo's 100 %. An info icon says it is enlarged, so its
  sharpness at that scale is not the file's.
- **Leaving a comparison of everything** gives back the grid as it was: nothing
  highlighted, so the next comparison takes everything again.
- **"Comparison limited to N images"**: a bubble, placed and timed like the position
  mark (`[gui.compare] limit_seconds`, `limit_place`), instead of a status-bar line.
- **Crop and version are one concept: "Version"**: a version is a frame with an optional
  export preset. The interface says "Version" everywhere; `v` creates one (instead of
  `c`), `Shift+V` / `Ctrl+Shift+V` go to the next / previous one; "crop" still finds it
  in the help and the palette. The action ids become `core.version.*`; the old ones
  (`core.crop.*`, `core.view.crop`…) still work in `[keys]`. The version bar is
  organised in titled parts (Version, Crop with the ratios in a drop-down, Export,
  Name); a custom ratio can be typed there (`17:23`, `1.91:1`) and added to the list
  with "+" (kept in `[versions] ratios`). Each part has its keys (`v` version preset,
  `r` ratio, `x` orientation, `o` overlays on the frame, `/` custom, `e` export, `n`
  name, `Ctrl+S` save as a preset, `0` or Ctrl+click on "Original": back to the original
  frame); Esc goes back to the grid when the version was started there; the orientation
  is an icon (the frame's rectangle, standing or lying). The filter bar, and the
  filters, view settings and histogram of the right panel, disappear while editing.
- **Big bug: RawTherapee and ART developments were exported without their development**
  (as their photo, a plain LibRaw render). They are now rendered by RawTherapee / ART, in
  full resolution (16-bit TIFF in the colour space of their profile), then converted,
  cropped, reduced and sharpened like the other exports. Interface and command line.
- **Back to 100 % and to fit from the keyboard**: `<leader> m m` sets the loupe back to
  100 %, `<leader> z z` the zoom to 100 %, `<leader> z /` fits it. In the menu of
  continuations, `m` and `z` are sub-menus listing what can follow.
- **Comparison from the bottom bar**: a button (lit while comparing, where it leaves the
  comparison), and the back-to-grid button in comparison too. Without a selection or a
  stack, everything shown is compared (at most `[gui.compare] max`, around the current
  image); with nothing highlighted in the grid, `=` does it at the first press.
- **Cmd / Ctrl+click takes the current image too**: without a selection, the highlighted
  image counts as chosen, so the first Cmd / Ctrl+click on another one selects both.
  With a selection and the grid cursor hidden, `=` (and ratings, file actions) act at
  once instead of only showing the cursor again.
- **One zoom control in the bottom bar**: the zoom and loupe controls are merged. It sets
  the zoom (round magnifier), or the loupe while its key is held (square magnifier). A
  click on the icon resets, a click on the value lets you type it. The pointer stays
  visible while the loupe key is held, the loupe no longer shows over the bar, and the
  image info switch moves to the far right.
  `TRI_GUI_TRACE` also shows the keys received.
- **Typed zoom and loupe on Linux**: after `<leader> m` or `<leader> z`, the top-row
  digits of an AZERTY keyboard (with Shift) changed the rating instead of the value:
  Linux also sends Shift itself as a key, which closed the entry. A lone modifier is now
  ignored.
- **Zoom settings in percent**: `[gui.zoom] steps`, `max`, `min` and `loupe_scale` are
  written as percentages (`max = 400`), and absurd values are refused (outside 1 to
  999 %, `max` below 100 %, `min` above). An existing file with the old values
  (`max = 4.0`) is reported as invalid. The value in the bottom bar keeps a fixed width.
  In the settings window, a typed number is checked on Enter or when leaving the field
  (not at each digit), and the error shows the message alone.
- **Comparison**: the active image no longer jumps back to its stack's cover when the
  stacks are recomputed during the comparison (a thumbnail arriving, slower machines).
- **Controls in the command palette**: under an action that has a control in the right
  panel (a box, a list, a slider), the palette shows that same control, with its state,
  to change it without closing the palette. Panel and palette draw it with the same code.
  From the keyboard: ↓ goes to the control, ← / → change it, Enter activates it. The
  search finds the panel's words ("sharp") and puts actions before settings. The
  thumbnail size has its own row.
- **A precise shown render from the palette**: one action per render (camera JPEG,
  cover, each development software, RAW render), without going through the others. No
  default key; `[keys]` can give them one.
- **One style for the key lists** (F1, `?`, the menu of continuations, the palette):
  keys in the accent colour, one row in two on a lighter background, and the "/"
  between several keys in grey so the keys stand out.
  In the menu of continuations, a label shared by most rows goes to the title (`f`:
  "Filter"); no details in brackets there (F1 and the palette keep them); shorter labels for the star
  filters and the colours (no "(add / remove)").
- **No 1:1 button in the grid**: the adjustable loupe replaces it; `z` still opens the
  selected image at 100 %.
- **"All thumbnails on screen" is a switch** (button and `*` in the grid): on, the
  thumbnails shrink to show them all; off, they get their size back. Changing the size by
  hand turns it off.
- **Palette history**: with an empty field, the command palette shows what was launched
  from it, most recent first; ↑ / ↓ and Enter launch it again. Kept between sessions
  (`[gui.dialogs] palette_history`, 20).
- **Stacks: pauses and slider progression** (#306): a pause longer than the folder's
  pace moves two images apart (a change of pose in the studio often falls on one). Two
  new sliders in the grouping window (`Ctrl+G`), remembered per folder: "Weight of
  pauses" (to the left, content only; to the right, pauses cut more, e.g. street
  photography) and "Slider progression" (to the left, each pixel removes the same share
  of the stacks; above 1, a gentler start from the middle and a faster right side).
  Fully to the left, the strictness slider now groups everything. Settings `[similarity]
  pause_weight`, `pause_range`, `strictness_curve`, `strictness_curve_max`. The window
  closed with Esc or `Ctrl+G` now also remembers the strictness.
- **Comparison**: up to 21 images by default (`[gui.compare] max`, 6 before: about the
  size of the thumbnails on a screen), and the loupe (`t` held) on the image under the
  pointer, like in full screen.
- **Stack filter button** in the filter bar, with stacks on: shows only the current
  stack (`f c`), lit while looking at it, click again to see everything.
- **Default shortcuts in a file** (#280): no shortcut is written in the code any more.
  The classic, vim and common sets are in `keys.toml`, shipped next to the program and
  read at startup. It lists every action, with `[]` for those without a shortcut. A
  built-in copy takes over if the file is missing or unreadable; an unreadable file is
  reported in the status bar. Your own shortcuts stay in `[keys]`. The panel prefix
  (`leader`, Ctrl+b) is in the file too; `[gui] leader` is now empty by default and
  replaces it only if you set it.
- **Shortcut review** (#280): one letter per domain, from its English name (c crop, i
  histogram, m magnify, n order, r render, s stacks, t text, v versions…). Shift + the
  letter is its variant, Ctrl + the letter the settings of the domain, and `<leader>`
  + the letter + a key a secondary setting (`<leader> i s`: histogram scale). The
  panels show and hide with `<leader>` Shift + a direction. The "both" profile is gone,
  and the loupe moves to `m` and into `keys.toml`. A leader or loupe key already bound
  to an action is refused. The full before / after table is in `doc/en/gui.md`.
- **Zoom like the loupe**: `<leader> z` then a number without Enter (`150`, `20` =
  200 %, `2` = 200 %); `Ctrl+K` / `Ctrl+J` change the zoom one step (the loupe if its key
  is held); in the bottom bar, next to 1:1, −, the value ("Fit" or the percentage; a
  click: fit or 100 %) and +.
- **Previous version** of an image in full screen: `Shift+V`, the other way round from
  `v`.
- **Small histogram** follows the chosen channel too (`<leader> i r`, `g`, `b`, `l`, `a`),
  not only the large one. Choosing a channel no longer opens the large histogram. In
  the large histogram, `s` changes the scale and `c` goes to the next channel.
- **Menu of continuations** (like which-key in nvim): after the start of a sequence
  (`<leader>`, `f`, `<leader> r`…), a short moment without a next key shows the possible
  keys and what they do at the bottom of the screen. The menu then waits for the next
  key without a delay; Esc abandons it. Settings `[gui] key_menu` and
  `key_menu_delay_ms` (400 ms); sub-menus named in `keys.toml` (`[menus]`).
- **Help here**: `?` shows over the screen the shortcuts of where you are (grid, full
  screen, comparison, crop, large histogram, folders or metadata panel), arranged by
  theme, in large type. `F1` remains the full list with a search. Settings
  `[gui.dialogs] help_here_text` and `help_here_column`.
- **Help search**: it also finds the words of the other language and forgives a typo
  in a long enough word ("histrogramme"); keywords per theme ("rate" finds the stars);
  an action with the word in its label comes first. Typos and ranking also apply to the
  settings search.
- **Typed loupe magnification** (`<leader> m`): one second between digits (600 ms
  before), and a digit typed just after still completes the number instead of rating the
  photo (with Shift on an AZERTY keyboard, typing is slower).
- **Command palette**: `Ctrl+Shift+P` (classic) or `:` (vim), type a few letters, Enter
  runs the action found or opens the setting found in the settings window. Each action
  shows its keys; actions without a shortcut become reachable from the keyboard.
- **Easier help**: for an action that has keys of its own in the chosen set (vim or
  classic), the help, the help here and the texts show only those (in vim, "x" to
  delete, without Delete); the common keys still work.
- **Search for a key**: in the help and the palette, "ctrl f" (or "Ctrl+F", "shift p")
  only shows the actions bound to that key. A single letter now only finds single
  letters (a key, "x"), no longer the "f" inside words.
- **Sort by…**: one action per order (name, capture date, modification date, stars,
  colour, flag), besides "Next order": in the palette ("sort name"), without a default
  shortcut (set one in `[keys]`). The palette gets a title and a roomier field.
- **Palette prefixes**: `>` only searches the actions (as in VS Code), `?` only the
  settings; alone, the prefix lists them all. Configurable:
  `[gui.dialogs] palette_actions_prefix`, `palette_settings_prefix`. The palette takes
  the look of the other dialogs (colours, margins, title, cross).
- **Search in the grid only**: the name search field is no longer shown in full screen,
  where `/` goes back to "fit". The help writes `/` for the search (alone in vim, with
  `Ctrl+F` in classic).
- **Palette, what it did not find**: the labels of the panel checkboxes ("Stack
  automatically"), the plural ("thumbnails render"), and three actions for the RAW / JPEG
  switches (RAW only, JPEG only, both). A line found by the words of its title comes
  first (palette and help).
- **Loupe in the bottom bar**: − and + change the magnification (they did nothing), and
  the magnifier icon is no longer a button.
- **Greyed-out filter**: "Developed", greyed out when no photo of the folder is
  developed, no longer turns on from the palette (left out) nor with `f r` (refused, with
  the reason in the status bar); turning it off still works.
- **The loupe in the help**: "loupe" finds it in the help, `?` and the palette, with its
  key (`m`, held); run from the palette, it reminds you to hold it.
- **One shown render**: "Shown source" and "Development of each photo" become one list,
  "Shown render", the same in the grid and full screen (camera JPEG, cover, each
  software, RAW render). `r` / `Shift+R`: next / previous render for the whole folder,
  kept from photo to photo; on a development under review, `r` stays before / after.
- **Review of developments tooltip**: it names the keys of the chosen set (`h` / `l` in
  vim, no more hard-coded "← / →") and `( (` to unfold a photo, instead of keys that no
  longer existed.
- **Loupe from the keyboard**: with the loupe key held (`m`), the arrows (`hjkl` in vim)
  move it without changing image, by a large step with Shift; moving the mouse gives it
  back to the pointer. Steps: `[gui.zoom] loupe_step`, `loupe_step_large`. The loupe also
  works **in the grid**, on the thumbnail under the pointer (from the keyboard: the
  selected one).
- **Panel checkboxes in the palette**: "Review the developments" and "Actions on files"
  have their action, which toggles the current state (the palette only offered their
  default value). Settings lines in the palette are now called "configuration": they
  open the default value.
- **Keyboard loupe steps**: measured in the loupe (the image at 100 %), the same in the
  grid and full screen: a quarter of a loupe, a whole loupe with Shift (on a thumbnail
  they jumped hundreds of pixels).
- **Right panel**: each section starts at the same distance from its title ("View" and
  "Grid", which open on a subheading, started lower).
- **Palette without filter**: it offers every action and every setting, wherever the
  keyboard is (from a side panel, "passer" did not find the review of developments), with
  no line limit by default (`[gui.dialogs] palette_max = 0`); what applies here comes
  first, and an action greyed out here says why when run.
- **Arrows as symbols**: in the help, the menus and the palette, arrows and Enter are
  written as symbols instead of "Left arrow"…, taken from a system font (Apple
  Symbols, DejaVu Sans, Segoe UI Symbol). Without one, spelled out. Settings `[gui] arrow_font`,
  `arrow_font_scale`; `[keys]` still accepts the written names.
- **Labels without keys**: the stacks one spoke of "left / right arrows" (in vim, `h` /
  `l`); labels say what the action does, its keys are shown next to it, those of the
  chosen set.
- **Loupe at the edge of the screen**: it stays inside the visible area (at the top or
  bottom, half of it went off-screen, mostly in the grid and focus mode), the aimed point
  at the centre of what it shows.
- **Arrows or hjkl, by key set**: after the leader, the menu of continuations and the
  help showed "h / Left"; they now show only `h` in vim, the arrow in classic (both keys
  still work).
- **Easier menu of continuations**: each key on the line of its label, and the order of
  `keys.toml` (purple with the other colours, no longer first because of "°"); columns
  separated by a rule and some room, each at its own width. A faint line between rows,
  there and in the help here (`?`).
- **Developments of active software only**: without development software, or with one
  disabled, its developments leave the grid (no more badge nor stack to unfold); its
  sidecars stay, enabling it again brings them back.
- **Loupe magnification from the keyboard**: `Ctrl+K` / `Ctrl+J` (or `+` / `-` with the
  loupe held) one step; `<leader> m` then a number, without Enter: three digits at once
  (`150`), two as tens (`20` = 200 %), one as hundreds (`2` = 200 %) after a short pause
  (`[gui.zoom] loupe_digits_ms`). The wheel, with the loupe held, changes it too (the grid
  does not scroll). The value shows in the bottom bar (loupe, −, value, +; a click on the
  value: 100 %). For the session.
- **Bar icons without a background at rest**: the buttons on the right of the bottom bar
  (grid, comparison, stacks, arrows…) had a slightly different background from the bar;
  like the other icons, they only get one under the pointer.

## 1.0.0-alpha.8 — 2026-11-05

Eighth and last test version before the beta: development software (darktable, RapidRAW,
RawTherapee, ART), network shares, stacks, accent colour and settings, fixes from the
end-to-end tests.

- **Filter count bubble** counts the photos like the status bar: a development shown on
  its own (clone, copy) no longer counts as one more image. Under "Developed", a software
  without any development in the folder is greyed out.
- **Image info icon** in the bottom bar (full screen, left of the 1:1): shows and changes
  whether the infos on the image are shown (`Ctrl+I`); hidden, the position mark goes too,
  like the notes.
- **Fixes from the end-to-end test**: the grid's own development renders stop when
  another folder opens (#303), without the line above the tasks; moving a strictness
  slider of an active filter shows the image count (#304); the "Developed" filter is
  greyed out in a folder without any development (#305).
- **End of the stack or of the list** (#307): in full screen, ← / → that no longer move
  say so for a moment ("End of the stack", "End of the selection"…), place and time in
  `[gui.end]`; it goes away as soon as another image shows.
- **"Developed" filter with a single software** (#301): one box instead of two, and no
  "None checked" line. Background tasks at the bottom of the right panel take its
  background colour (#300).
- **"Shown source" in the grid's order**: camera JPEG first, then the software, RAW last.
- **Development of each photo** (full screen): the list goes under "Review the
  developments", without a title, and is hidden while reviewing instead of greyed out.
  Reviewing outside stack mode now goes through every development (→ skipped those of a
  folded photo, or got stuck). On a development, "Shown source" is a list (the software,
  camera JPEG) like on a photo, instead of a "Before" box. With the camera JPEG as source,
  the developments options are greyed out (no review), and their list no longer offers
  the camera JPEG: it is chosen in one place, the source.
- **Development software applied at once**: changing Auto / Manual / Disabled in the
  settings looks for the software again, no restart needed; a disabled one is no longer
  offered for the thumbnails render. "Thumbnails render" and "Shown source" use the same
  names: JPEG and RAW, with "camera" and "LibRaw" in grey, the software. In full screen,
  "Render (the same as the grid)" becomes "Development of each photo", what it chooses.
- **Folder search, way out with the mouse**: a cross at the end of the field, and a second
  click on the "server" icon, close it (a click on the icon by mistake left "smb://").
- **Accent colour** adjustable (`[gui.colors] accent`, `accent_light` for the light
  theme), with a colour picker in the settings: selections, sliders, and everything that
  takes the accent (stars, dialog focus line) follow it. Colours that can follow the accent
  get an "Accent colour" box instead of the word to type. The bottom bar buttons light up
  like the filter bar ones: icon in the accent colour, no background. The title colour
  moves to the colours: `[gui.colors] title` (the old `[gui.dialogs] title_color` is
  still read).
- **External editor easier to set**: "System application" (the one the system picks for
  each image type, named in the settings) or "Other application", chosen with
  "Browse…", with `{files}` already as argument.
- **Notes on the image**: same frame and principle as the position mark, display time and
  place adjustable (`[gui.notes]`), bottom bar shown or not; at the same place, the mark
  goes next to the notes. In full screen, the folder panel icon is greyed out (it only exists in the grid).
- **Development software in the settings**: for each one, Auto (with where it was found
  at launch: a forgotten AppImage shows up), Manual (a path, "Browse…") or Disabled; with
  none, the list of supported ones.
- **"Browse…"** next to every path field (copy / move to, export, offload, copy from a
  server, settings): the system's folder chooser.
- **Without a development software installed** (darktable, RapidRAW, RawTherapee, ART),
  the settings only useful with them are hidden (settings window, View section of the
  panel); their paths stay, to point to one installed elsewhere.
- **Position mark**: "Dev. n / m" only when reviewing the developments; in full screen,
  a click on the image or Enter shows it again.
- **Full screen, photo to photo**: ← / → go from one photo to the next, each in the
  grid's render, without going through all its developments (Shift+W / Shift+Q for
  them). A "Review the developments" checkbox in the View section (with the render list,
  the same as the grid's) brings back browsing every development
  (`[gui.view] review_developments`).
- **Full screen, stack mode**: in a burst, a photo with developments no longer blocks
  browsing; after its last development, → goes to the next photo of the burst (← to the
  previous one). The position mark has a subtler shadow.
- **Offload without a subfolder** (#281): a session folder left empty offloads straight
  into the root folder ("offload here" into a folder just created).
- **Centred dialogs** (#282): ejecting a device and "Develop with…" (right-click on a
  folder) open in the middle, like the other dialogs.
- **Position mark**: on each image change, in the grid and in full screen, a small frame
  says where one is ("Photo 12 / 94", with stacks "Stack 3 / 20 · 2 / 5", and "Dev. 2 /
  3" for developments); display time and place in `[gui.position]`.
- **Dialogs move by their title only** (feedback of 2026-11-01: in the settings window,
  dragging a colour dot slightly off moved the whole window); a dialog without a title
  can still be grabbed anywhere.
- Thumbnails: no more "LibRaw" chip on a photo shown in the internal render (feedback of
  2026-10-31: it said nothing); only a software's render carries a chip.
- **Settings window: a dot editor for the colour sort order** (`[sort] color_order`,
  user's idea): five empty slots under "Sort", the remaining colours under "Available";
  drag or click to build the order, written at every change and applied at once (the
  grid sorted by colour follows). **Fixed: at launch, a sort by ratings was applied
  before the ratings were read** (name order until the next change): the grid is sorted
  again once the background reading ends.
- **"Develop with": every software is greyed until the photo is developed there**,
  darktable included (it would render by default, but there is nothing to see); only the
  LibRaw render is always offered. The keyboard shortcuts say so too (user's rule,
  2026-10-31: "c'est moi qui développe").
- **Fixed: a RawTherapee / ART profile (or a RapidRAW `.rrdata`) filled after the rating
  that created it did not enter the development stack** until the folder was reopened
  (feedback of 2026-10-31): the folder watcher now treats a main sidecar that becomes a
  development like the darktable XMP rewritten by darktable.
- Thumbnail chips of clones and copies: the number alone ("DT · 1", "RR · 2"); a photo
  shown in a software's render carries the short name too ("RT", not "RawTherapee").
- **Sort by ratings** (`f s`, the sort list of the "Grid" section, `[gui] sort`): by
  **stars** (a rejected photo below 0 stars), by **colour** (order of the new
  `[sort] color_order`, which may name only a few colours: the others and the uncoloured
  go last) or by **flag** (accepted, no flag, rejected). A rating set, undone or changed
  elsewhere sorts the grid again at once, the selection follows the image. Colours are
  written `"red"`, `"yellow"`… in TOML and in the saved folder views (the former
  `"Red"` is still read).
- **Sidecars dialog: installed software only** (XMP always), like the render list; ART
  was offered without being there (feedback of 2026-10-31).
- **RawTherapee / ART as an AppImage on Linux**: recent AppImages only launch the
  interface, so `tri` extracts the AppImage once into its cache and runs the extracted
  `rawtherapee-cli` / `ART-cli` with the bundled libraries. An ART AppImage is recognised
  by its name (`ART_*`), no longer confused with darktable's ("art" is in "darktable").
- **Fixed: the RawTherapee / ART render of a development failed** (first real run,
  2026-10-31): the background batch handed the development's virtual path (`IMG@rt.RAF`)
  to the command line instead of the photo's file.
- **Stacks switch back in the bottom bar of the grid** (it had left the filter bar with
  its reorganisation, #199) and **in the "View" section** of the right panel in full
  screen, next to the shown source (feedback of 2026-10-31).
- **Fixed: the "developed" filter showed photos that were only rated, as orphan darktable
  developments** (same-day feedback). Two causes: the stacks and the renderer / filter
  had two different rules for "a darktable development", and the filter judged the photo
  and its development separately (the development owns the photo's sidecar, so only the
  development passed). One rule now, everywhere: a darktable XMP is a development only
  with a **non-empty history** (`darktable:history_end` > 0, attribute or element); an
  XMP merely imported into darktable, or written by `tri` for the ratings, is not; and
  the filter keeps a photo with its developments of the checked software.
- **Fixed: rating photos restarted the background development batch** (same-day
  feedback: twenty ratings, twenty restarts). With RapidRAW installed a rating creates
  a `.rrdata`, which the folder watcher took for a new development: it reloaded the
  folder and relaunched the batch. A `.rrdata` holding only ratings no longer counts.
- **Fixed: rating a RapidRAW-developed photo re-rendered its development in the
  background** (same-day feedback: twenty ratings, twenty renders). The render cache key
  of a `.rrdata` now covers its adjustments only, like the darktable XMP ignores the
  colour labels and the RawTherapee / ART profiles ignore `[General]`.
- **Thumbnail info hidden by itself on small cells** (`[gui.grid] info_min_cell`, 110
  points): name, format and marks were unreadable; the Shift+T setting does not change,
  the info comes back when enlarging the thumbnails.
- **Thumbnails: empty marks** (`[gui.grid] empty_marks`, replaces `neutral_flag`): where
  nothing is set, a dark outline (`[gui.colors] empty_mark`; light grey at first,
  invisible on the selected cell) of a star, a colour dot and the neutral flag's circle
  shows every piece of information and where to click.
- Thumbnails: a uniform two-point dark rim around the stars (a traced outline, the
  points thinned a scaled star) and the dots; the mark picker is as wide as its content.
- **Developments on the thumbnail: a reel icon** (the "developed" filter's icon, in the
  cell's text colour, no coloured badge) replaces "N dev."; the count is in its tooltip;
  the "fold" icon of an unfolded stack is drawn the same way, without background. Both
  are centred on the colour dot above them, at its apparent size.
- Rating bar and pickers: no more accent ring around the chosen colour, the full dot
  against the faded ones is enough, like the stars and flags. The neutral flag's ring is
  drawn a little smaller, so that it looks the size of the accepted / rejected badges,
  and on the thumbnail it is a single dark circle. The filter bar's flags and colours
  follow the same style: full colour when the filter is on, faded otherwise, no background
  nor ring. The filter bar's **flags are three combinable buttons** (accepted, neutral,
  rejected: keep any mix; the keyboard presets stay), and the analysis switches fade when
  off (then back to medium grey: the faded accent was unreadable on the bar). The "N
  dev." and "fold" badges are dark grey (`[gui.colors]
  development_mark`, a bit darker in the light theme) instead of light blue.
- **Rating with the mouse on the thumbnail itself** (#257): clicking the stars, the flag or
  the colour dots of a thumbnail opens a small picker of that group right there (the
  rating bar's controls, split in three); a star or a flag closes it, colours stay open.
- **RawTherapee and ART as development software**, on the same traits as darktable and
  RapidRAW: their main development (`IMG.RAF.pp3`, `IMG.RAF.arp`, no clones) shows in the
  photo's stack, is rendered on demand by `rawtherapee-cli` / `ART-cli` (found in the
  PATH, the usual places, as an AppImage or a Flatpak; `[develop] rawtherapee`, `art`),
  and the folder can be opened in them. **Ratings follow in their profiles** (`[General]
  Rank`, `ColorLabel`, `InTrash` = rejected; new module `tri::pp3`, one format for both),
  created like the `.rrdata` according to `[sidecars.rawtherapee]` / `[sidecars.art]`; a
  profile holding only ratings is not a development. The neutral flag is the same empty
  circle everywhere (thumbnail, rating bar, filter), sized like the other badges; in the
  rating bar the unchosen accepted / rejected badges keep their colour, faded like the
  colour dots; the "N dev." badge keeps one height.
- **Same keys for burst stacks and development stacks**: `s`, `(` `)`, `Shift+S`, `d)`
  `y)` and the stack mode's arrows act on the burst when stacks are on and it holds
  several photos, else on the photo's developments. New **`((`** opens the next level
  (the folded burst, then the developments) and **`))`** closes the innermost one.
  `Shift+V` and `Ctrl+Shift+V` lose their default keys (`core.dev.toggle`,
  `core.dev.fold_all` stay bindable in `[keys]`). A photo's developments now always stay
  in its burst stack (the similarity cut between them, and the development stack vanished
  as soon as stacks were on). The "N dev." badge and the "fold" badge sit below the colour
  labels instead of over them. The **neutral flag is drawn too** (an empty circle at the
  flag's place, `[gui.grid] neutral_flag`), so every thumbnail shows all its information.
- **Fixed: "Develop with RapidRAW" on a photo whose `.rrdata` holds only a rating** rendered
  an orphan development, outside the stack: such a sidecar is no longer a RapidRAW
  development for the renderer either, and the entry is greyed in the right-click dialog.
- **Generate the missing rating sidecars from the interface** (follow-up to #253): a
  sidecar icon in a thumbnail's right-click dialog (the selection) and "Generate the
  sidecars…" in the open folder's right-click menu; the dialog offers every software or
  one format, can **also rewrite the existing sidecars** (their ratings only, the rest
  kept, an unreadable file recreated; with a warning; `--rewrite` on the command line),
  says how many sidecars will be created or rewritten before doing it, and reports in the
  status bar. Action `core.file.sidecars`, no default key.
- **Right panel: air below each group of settings** (`[gui.metadata] group_gap`, in line
  heights), and the full screen's development buttons in reading order, previous on the
  left (feedback of 2026-10-31).
- **Filter bar: the name search sits at the right**, just before the image count (#241).
- **Help: "Report a problem" in dark red** (#242), and **the help window can be moved**
  (#251; grab cursor on its title bar). The **offload dialog opens at the centre** like the other dialogs (#252).
- **`q q` quits** instead of `q` alone, too immediate next to `Shift+Q` (#244).
- **`tri-gui <image>` opens the image in full screen**, in its folder (#250), in focus mode
  by default (`[gui] image_focus`); **`tri-gui --focus`** forces the focus mode in every
  case, so `tri` can be the system's image viewer.
- **EXIF panel: details in grey** (#249): the 35 mm equivalent focal length and the
  sharpness coefficients on a second line, the megapixels after a dash, without
  parentheses. `Metadata::rows` returns `Row`s (label, value, note); `tri --metadata`
  prints "value – note".
- **Full screen: a "View" section in the right panel** in place of "Grid" (#239): the
  shown source as a drop-down list (camera render, RAW render, each development already
  rendered; on a development, a "before" check box) and the file actions switch. The grid
  section's thumbnail render is a drop-down list too (#246). The bottom bar's development
  buttons now step through the developments (they went to the rating code and moved
  one photo) and are symmetric (#240), and the "N dev." badge is hidden with the thumbnail info,
  where it was truncated (#243).
- **Notes written to every sidecar of the photo** (`tri::sidecars`, a format per
  software): the XMP and RapidRAW's `IMG.RAF.rrdata`, read from the most recent, all
  written. A missing `.rrdata` is created when rating according to
  `[sidecars.rapidraw] create` (`auto`: RapidRAW installed or the folder already has
  some; `always`; `never`), so a note set in `tri` shows in RapidRAW even on an image
  never opened there; `tri <folder> --sidecars rapidraw|xmp|all [--dry-run]` creates
  them on demand for the rated photos. A `.rrdata` without adjustments (a merely rated
  image) is no longer a development: no "1 dev." stack for it.
- **Thumbnail render kept per folder**, like the filters and the sort (`f d`, right panel):
  a folder never set uses `[gui.grid] render`. The render now decides the **cover** of a
  photo with developments: "camera JPEG" and "LibRaw" show the photo itself (the grid no
  longer changes after a few seconds), **"Cover"** (replaces "Latest development") shows
  the preferred development, else the latest, a software shows its main development.
  `render = "latest"` is still accepted in the configuration.
- **Folding development stacks with the mouse**: each thumbnail of an unfolded stack
  carries a "fold" badge (click: fold; Alt+click: fold and keep this development as the
  cover). `Ctrl+Shift+V` folds every development stack. `Shift+Enter` now always makes
  the development the cover (on the photo: no preferred one) instead of toggling.
- **Fixed: ratings reached RapidRAW only when set on its development** (#234). A photo
  and its main developments (darktable, RapidRAW) now share the same notes: rating any
  of them writes the photo's XMP (darktable, the RAW+JPEG pair) and RapidRAW's
  `IMG.RAF.rrdata`. Clones and virtual copies keep their own notes. Undo restores both
  sidecars.
- **Developments counted apart** in the status bar ("12 images (10 RAW, 3 dev.)": a photo
  and its two copies are no longer "3 images"), and **their thumbnails always rendered in
  the background**, each by its software, even with `[gui.grid] develop = "manual"`
  (which now only concerns the photos to develop for the chosen render).
- **Comparing a photo's developments** (`c` on a photo with developments, no selection):
  the camera JPEG, the darktable development, its clones and the RapidRAW copies side by
  side, like a burst; on a development, `b` shows the camera JPEG before / after. A collapsed
  burst still compares its photos, each through the cover of its development stack. Esc
  comes back to the grid on the active development, shown in place of the cover.
- **Exporting RapidRAW developments** (`Ctrl+E`, `tri --export`): a RapidRAW copy or
  main development is rendered by RapidRAW (16-bit TIFF, converted to the preset's space,
  cropped, reduced and sharpened like the others), a darktable clone by darktable,
  whatever is being looked at; a development without its software is exported as its
  photo. Files are named as the software names its own exports (`IMG_01`, `IMG_VC01`).
  Fixed: a darktable clone exported with a crop or sharpening preset was silently skipped.
- **Deleting a development** (Delete / `x` on a development) removes only it: a darktable
  clone, a RapidRAW copy or the main RapidRAW development lose their sidecar, the main
  darktable development has its XMP rewritten without the history (notes kept); the photo
  stays. **Ctrl+Delete** / `dd` deletes the photo with all its developments, even from a
  development; Shift+Delete / `d)` still deletes the whole stack. Several developments
  selected: one ticked checkbox each. Undoable (`u`); a sidecar changed by darktable in
  the meantime is never overwritten. Command line: `tri --delete` does the same.
- **Developments of a photo** (darktable and its clones, RapidRAW and its virtual
  copies): each one is an image of the grid with its own thumbnail (its render), its own
  notes and its own export, stacked under its photo (folded by default, "N dev." badge;
  `Shift+V` unfolds, `Shift+W` / `Shift+Q` step through them, `Shift+Enter` picks the
  cover, `b` in full screen shows the camera JPEG before / after). A photo with
  developments stays the camera JPEG and the LibRaw render; a development's name is the
  photo's, a chip says which one ("DT · clone 1", "RR · copy 2"). Clones used to be loose
  thumbnails and RapidRAW copies were missing.
- **Launching on a slow folder** (NAS): the window opens at once, and the last folder is
  read in the background with its progress; it waited several seconds for the folder's
  list, with a generic icon in the Dock.
- **Filters in full screen**: the filter bar (Shift+F) and the whole right panel
  (filters, grid) are there in full screen too, to rate in passes without going back to
  the grid.
- **Filters and sort kept per folder**, from one launch to the next
  (`[gui] remember_folder_view`, on by default).
- **RapidRAW virtual copies** (`IMG.RAF.<id>.rrdata`): they now follow the copied,
  moved or renamed image; they were left behind.
- **Default darktable render**: an image imported into darktable but not edited (a
  virgin clone, for example) now has its darktable render, which is not LibRaw's; a
  non-empty history was required until now.
- **One thumbnail per darktable clone**: a clone (`IMG_01.RAF.xmp`) appears next to its
  image, with its own ratings and its own development. Deleting it deletes only its
  sidecar; copying, moving or renaming it takes the image and all its clones along.
  RapidRAW's sidecar (`.rrdata`) follows the image too.
- **File actions forbidden by default**: renaming, copying, moving and deleting images
  and folders from tri only happens once allowed ("File actions" checkbox in the right
  panel, `[files] allow_actions`); otherwise these actions are greyed out and say why.
  When allowed, the dialogs remind that darktable, Lightroom or Capture One will no longer
  find moved or deleted files.
- **Network neighbourhood**: the servers announced on the local network (Bonjour / mDNS:
  SMB, AFP, SFTP, WebDAV, FTP, NFS) appear under "Network" in the folders panel; a click
  lists their shares, as when typing their address (`[neighbourhood] enabled`).
- **Developments to redo announced**: when photos developed elsewhere (darktable) have
  changed, a banner at the top says how many renders are redone, with a progress bar,
  then that they are done; it fades by itself (`[gui.grid] develop_toast_ms`).
- **Network shares on Linux (GVFS)**: listing a folder no longer asks the type of each
  file over the network (1 to 2 images per second on a share opened by Nemo); the folder
  watch spaces its reads out when they are slow (`[watch] max_share`, 10 % of the time at
  most) instead of keeping the network busy.
- **Clones and settings of other software follow the image**: moving, copying, renaming
  or deleting an image also takes its darktable clones (`IMG_01.RAF.xmp`…) and the
  settings of RawTherapee (`.pp3`), ART (`.arp`) and Capture One
  (`CaptureOne/Settings…/IMG.RAF.cos`, kept in its subfolder). They used to stay behind.
- **Slow folders (NAS, slow disk)**: a folder whose list takes time opens in the
  background, with a box showing how many images were found so far and a Cancel button
  (or Escape); the previous folder stays on screen meanwhile. Quitting no longer waits for
  the thumbnails in progress. `TRI_GUI_TRACE=1` now also traces slow frames of the
  interface, step by step (`[gui] trace_slow_ms`). The grid no longer reads the size and
  date of every source file again on each frame (up to 37 s frozen on a NAS): they are
  read once, and forgotten when the folder watch sees a file change; while the grid is
  drawn, a missing one is read in the background instead of holding the page, as are the
  sidecars it needs (darktable development, version badges), the most recent request
  first (scrolling fast, the visible thumbnails come before those already passed). A
  sidecar is looked up by its exact name before the whole folder is listed (full screen,
  from one image to the next). The engine checks the thumbnails on screen first, then the
  others by distance (dragging the scroll bar no longer waits for every row above). In
  full screen, the camera JPEG histogram is computed in the background.
- **Network login box**: a server asking for an account that the system does not ask
  for itself (Linux, Windows; macOS keeps its own dialog) opens a box: user, domain
  (SMB), password, "Remember the password" (Windows Credential Manager, desktop keyring on
  Linux). A refused account brings the box back with an explanation; other failures say
  why (server unreachable, share unknown, already connected under another account). FTP
  copies use it too; SFTP stays with SSH keys.
- **Network servers, other protocols**: besides SMB, `afp://`, `ftp://`, `sftp://`,
  `dav://` / `davs://` (WebDAV) and `nfs://` addresses, mounted by the system where it
  can (all on Linux, all but SFTP on macOS, SMB and WebDAV on Windows). Elsewhere, FTP
  and SFTP are copied locally (`curl`, OpenSSH `sftp`: no new dependency), after a box
  announcing the number of images and the size, with the destination to choose
  (`[remote]`).
- **Network shares**: connect to a share by its address, `\\nas\photo` or
  `smb://nas/photo` (the "server" icon of the folders panel, `c`, or the address typed in
  the folder search). The system mounts and asks for the password; the share is then
  kept in the "Network" section (right click or Shift+C to forget it). On Windows,
  network drives (`Z:`) go under "Network". A server alone (`smb://nas.local/`) lists
  its shares, to pick one; a share already mounted over AFP (Nemo) is recognised.
- **Folders panel**: "Subfolders" becomes an icon (a folder tree), grey, in the accent
  colour when the option is on (like the filters), right after the title; Refresh moves
  to the right edge of the panel, and the "Folders" title takes the size of the sections
  below.
- **Fixes from the review of 2026-10-28**:
  - rating an image developed in Darktable no longer redoes its render: only the
    sidecar's development counts, no longer its date (`tri` also writes the ratings
    there); renders already cached are redone once;
  - the LibRaw export follows the `[render]` settings, like the display;
  - the `[gui.colors] error` colour applies to every error message;
  - new settings `[gui.dialogs] poll_ms`, `max_errors`, `completions` (values that were
    hard-coded);
  - the tests type shortcuts as the real window delivers them (egui-winit's cut / copy /
    paste, #194), for every shortcut of every profile.
- **Download the latest version**: at the top of the help (F1), two buttons, the
  nightly build and the latest alpha, with a tooltip explaining the difference. This
  system's package downloads in the browser; when there are several (Linux: AppImage,
  .deb, archive; Windows: .msi, .zip), a dialog lets you choose, and the choice is
  remembered (`[update] formats`).
- **Open a folder in Darktable**: right click on a folder, "Open in Darktable", or `d`
  in the folder panel. Darktable opens on that folder (imported if needed), with its own
  library; an instance already open receives it on Linux and macOS; on Windows, the entry
  is greyed while Darktable is open. RapidRAW can only open an
  image, not a folder.
- **Luminance in the large histogram**: one more dot (a half-light disc) and `l` show
  the luminance alone, with its row in the table. On a RAW, it is computed on
  the sensor data, per block of the mosaic (2 × 2 in Bayer, 3 × 3 in X-Trans), with the
  shot's white balance; green no longer stands in for it. Colour `[gui.colors]
  hist_luminance`. Cached exposure analyses are recomputed once.
- **Camera JPEG in the histogram**: for a RAW, the camera JPEG's curve is drawn as a
  thin grey line over the sensor data's, to see what the camera did with the highlights
  and shadows. In the large histogram, a "Camera JPEG" row under Red, Green, Blue is its
  legend, with its figures (median, mean, range, spread, saturated, blocked); a button
  and `j` show or hide it, and that is remembered (`[gui.histogram] camera_jpeg`,
  `camera_width`, `[gui.colors] hist_camera`).
- **Right panel in sections**: the filter bar keeps the one-click filters and the name
  search; their settings and the grid's move to the right panel, in sections titled like
  the folder panel's and folded with a click: Histogram, Filters (each filter's settings
  only while it is on; two sliders for exposure; development software as check boxes),
  Grid (sort, thumbnail render, stacks), EXIF at the bottom; the RAW and JPEG boxes open
  the Filters section.
  The folder panel's sections fold too; folded sections are remembered. Section titles
  in capitals, larger, in the accent colour, with a gap between sections (`[gui.folders]
  section_scale`, `section_gap`). After a filter change, the number of images shows a
  moment in the middle of the screen (`[gui.grid] filter_toast_ms`). **From the
  keyboard** (leader then `l`): ↑ ↓ go through the settings too, Space uses them, ← →
  vary them, Tab / Shift+Tab (`)` / `(` in vim) go from section to section, in the
  folder panel too. The Grid section starts with the sort; the stack entering choice
  stays only in the bottom bar. "RATING", "FILTER" and "FOLDERS" labels on the bottom
  and top bars and the folder panel, in small capitals in the accent colour (`[gui.grid]
  bar_label_scale`). `[gui.grid] stack_slider` and `clip_slider` are gone: remove them
  from your configuration file if you set them. In a narrow window, the end of the
  filter and rating bars no longer slides under the right panel.
- **Developments in the grid**: after developing, the grid can show each RAW's
  development instead of the camera JPEG: `[gui.grid] render` = `embedded` (default),
  `latest`, `darktable`, `rapidraw` or `libraw`, also a list in the filter bar and `f d`,
  kept between sessions. A RAW without the wanted development shows its LibRaw render,
  computed in the background; missing developments are rendered in the background
  (`[gui.grid] develop = "auto"`) or on request (`"manual"`). A chip under the thumbnail
  names the software (issue #114).
- **"Developed" filter**: a film reel in the filter bar (`f Shift+D`), then the installed
  software to check: the images developed in one of them, shown in the most recent one,
  whatever the grid's render; none checked, the images without development, in their
  LibRaw render. Invertible; the checked software are remembered. Full screen opens on
  what the thumbnail shows.
- **RapidRAW** as a second development software, next to darktable: `rapidraw export`
  applies its `.rrdata` sidecar; found in the PATH, the usual places, as an AppImage or a
  Flatpak (`[develop] rapidraw`). `[develop] default` = `"auto"` (latest development) or a
  software. With RapidRAW's interface open, its export gave an all-black image: it is now
  refused with a plain message (issue #114).
- **Choosing the software**: `<leader> r` (the image's software), `<leader> d`
  darktable, `<leader> p` RapidRAW; "Develop with" in the right-click dialog; a dialog to
  develop a whole folder (each image in its own software, or all in one). In full screen,
  `b` goes through the camera JPEG, the RAW render, then each development already
  rendered, to compare them. Develop errors name their software. **Changed action ids**:
  `core.develop.render`, `core.develop.folder` (and new `plugin.rapidraw.develop`,
  `core.grid.render`, `core.filter.developed`): a `[keys]` section using the old ids must
  be updated (issue #114).
- **"Darktable"** with a capital D wherever the name is shown; identifiers, configuration
  values and `darktable-cli` stay lowercase.
- **Star filter**: at least, exactly or at most (`f =` or the ≥ / = / ≤ button before the
  stars) (issue #165).
- **Removable media** (Linux): plugged in but not mounted, they show greyed under a new
  "Devices" section, mounted and opened with a click; arriving media are mounted by
  themselves (`[places] auto_mount`, on by default); fixed drives get their own "Drives"
  section (issue #113).
- **Folder panel**: section titles larger than the folders, in bold (`[gui.folders]
  section_scale`; issue #120).
- **Panels**: a line at the top of the panel that has the keyboard (`[gui.dialogs]
  focus_line`, `focus_line_width`; issue #77).
- **Help and settings**: sequences starting with the panel prefix read `<leader> r`, the
  leader being shown on its own (issue #175).
- **Stacks**: the stack entry button is also in the grid bar, and its click works;
  entering a folded stack from the grid honours it too (issue #62). Under `f c`, a stack
  no longer splits in two (issue #163). With stacks on, `c` on a single photo compares
  it (issue #167).
- **Keys**: a held key repeats only moves (navigation, panning, zoom…), not one-shot
  actions: holding `e` opened the editor over and over (issue #160).
- **Windows**: external programs (eject, editor) no longer open a console window (issue
  #159).
- **Folders**: copying or moving a folder no longer takes its own `.tri-cache`; a click
  clears a status bar message (issue #157).
- **Background tasks**: folding back restores the panel's height (issue #158).
- **Window under Wayland**: maximized again at launch when it was (issue #58).
- **Narrow window**: in the "…" menu of the filter bar, the lists open as submenus (they
  closed with the menu; issue #181).
- **Linux**: `install.sh --uninstall` updates the icon cache; the app icon disappeared
  after moving from the archive to the `.deb`.
- **Several cards in a row**: the next card is also picked up after closing the
  offload summary or offloading in the background, and when it is mounted at the
  previous card's path (two cards of the same camera) (issue #37).
- **Background tasks**: folded, a thin discreet grey bar (`[gui] tasks_folded_height`,
  text on hover); it stays in place once unfolded, so a second click folds the details
  again (issue #36).
- **Panels**: the line under the keyboard cursor is a discreet grey band across the
  whole width (`[gui.dialogs] cursor_tint`) instead of an accent frame, which was cut
  on the left in the folder panel (issue #77).
- **Stacks**: `f c` again folds back a stack it unfolded (issue #52); the "|‹" button
  (enter a stack by its cover or its first photo) is always in the full screen bar, and
  Ctrl+Shift+S says which one is on (issue #62).
- **Grid**: a refilter (filter slider, ratings, analyses coming in) keeps the region
  shown when the selection is out of view, instead of going back to the start (issue
  #100).
- **Offload**: the progress bar follows the files when some are skipped (already
  offloaded or already there) (issue #101).
- **Drive pulled out** without ejecting during the computations: plugged back, the
  open folder is read again and the computations resume (issue #98).
- **Window under Wayland**: its size is remembered (the position stays with the
  compositor) (issue #58).
- **Deleted folder**: a deleted subfolder (with "Subfolders" on) leaves the grid and
  its computations stop; a darktable batch on a deleted folder is interrupted.
- **Comparing a stack**: `c` with no selection compares the photos of the current
  stack side by side (a collapsed stack too); `f c` shows only the current stack,
  expanded, in the grid (issue #52).
- **Several cards in a row**: with the offload dialog left open on its summary,
  plugging in the next card starts it again on that card, towards the same session
  folder (issue #37).
- **Background tasks**: one global bar (number of tasks, mean progress) at the bottom
  of the metadata panel, or in the status bar when it is hidden, instead of a row of
  bars; a click unfolds one bar per task above it (issue #36).
- **A whole folder in darktable**: Ctrl+Shift+B, or the right click on a folder of the
  panel, renders in the background every image with a darktable sidecar, one after the
  other, into the cache (progress in the background tasks, "×" to interrupt, summary
  at the end) (issue #69).
- **Grid**: no clipping badge on a collapsed stack, where its image count is (issue
  #75).
- **Panels**: the panel that has the keyboard has a slightly lighter background
  (darker in the light theme) instead of an accent outline; `[gui.dialogs]
  focus_panel_tint` replaces `focus_frame_width`. The metadata cursor no longer frames
  the histogram (issues #77, #78).
- **"Well exposed" filter**: a single slider, with a switch showing the clipping badge
  icon to choose between blown highlights and crushed shadows, instead of two sliders
  with hard-to-read grey labels.
- **Sharpness and exposure filters during the analyses**: the grid fills in as they
  are computed (at most every `[gui] analysis_refilter_ms`, 5 s) instead of only at
  the end, and the status bar says how many photos are analysed when the filter is
  turned on; a refilter no longer drops the analysis in progress (issue #73).
- **Copy / move to…**: "Continue in the background" closes the dialog during the copy;
  its progress is in the status bar (a click reopens it) and the end is announced
  there (issue #72).
- **Narrow window**: the end of the filter bar no longer covers the search field (sort
  and image count go into a "…" menu, invert and clear stay visible), and the rating
  bar's right-hand buttons wrap to a second line instead of covering the colours
  (issue #71).
- **Last folder gone**: launched while the drive of the last folder is unplugged, the
  window says which folder and why, large and centred, and opens it again by itself
  when the drive is back, unless another folder was opened meanwhile (issue #66).
- **Window**: its size, position and maximized state are restored at the next launch
  (issue #58; position not available on Wayland).
- **Stacks**: start and end of the stack with `(` / `)` (vim) or Shift+Home /
  Shift+End (classic); in the vim profile, the whole stack is now `d)` / `y)` (instead
  of `dw` / `yw`: a stack is a sentence, as in vim; on AZERTY, Shift+5 still gives 5
  stars). In stack mode, a "|‹" button next to the arrows (Ctrl+Shift+S, `[gui.view]
  stack_enter`) chooses whether ↑ / ↓ land on the stack's cover or on its first photo
  (issue #62). The cache location gets a drop-down list in the settings window.
- **Nightly builds**: their packages are named after the day and the commit
  (`tri-1.0.0-alpha.7-nightly-20261025-d16c32f-…`), no longer like the published
  version.
- **Stacks slider**: towards the right (stricter), it follows the rank of the folder's
  distances, so each step joins about as many photos and the far right leaves no stack
  at all; it was pixel-sensitive there and stopped with stacks left (issue #61).
- **Linux packages**: a `.deb` (Debian, Ubuntu, Mint) and an AppImage (to try it
  without installing anything), next to the `.tar.gz` archive.
- **Offload**: the previews and analyses of each photo are computed as soon as it is
  copied, while the copy goes on; the session is ready sooner. Checkbox in the offload
  dialog, `[offload] previews` (on by default); `--previews` on the command line
  (issue #40).
- **Cache on a USB stick**: the switch to winter time no longer computes the whole cache
  of a FAT32 drive again (dates in local time, shifted by one hour); reading the cache
  no longer writes to the drive; turning on the "well exposed" filter during the analyses
  no longer freezes the window (issue #74). The cache is computed again once.
- **Auto advance, stack mode**: option `[gui.view] stack_advance_next` (off by default)
  to move, at the end of a stack, to the first photo of the next stack.
- **Trash**: deleting many images no longer freezes the window; a progress bar shows
  in the dialog (on Linux, the whole trash was also read again for each file; issue #43).
- **Dialogs**: the same close cross at the top right of every dialog, instead of a "Close"
  button at the bottom (issue #39).
- **Offload, RAW only**: the progress counts only the RAW files, one by one (it
  counted the JPEGs left on the card too and moved forward two by two; issue #38).
- **Grid**: Ctrl / Cmd + mouse wheel, or a pinch on the touchpad, changes the size of the
  thumbnails (issue #44).
- **"Well exposed" filter**: two sliders, "blown" and "crushed", next to the sun, like the
  blur one; fully to the left, that side no longer excludes anything (photos on a black
  background, highlights blown on purpose). Remembered per folder; the badges follow
  (`[gui.histogram] strictness_span`; issue #48).
- **Folder panel**: on hover, the "offload" icon of a volume turns to the accent colour and
  "eject" to red, so they are not confused (issue #41).
- **Auto advance**: the star of the button stays visible when it is on (it had the accent
  colour of the background; issue #59).
- **Auto advance in stacks**: in full screen in stack mode, a rating moves to the next
  photo of the stack, like →, instead of the next stack (issue #60).
- **External programs** (editor, default application, file manager): their messages no
  longer fill the terminal `tri` was started from.
- **Cache with the photos**: the cache can be kept at the root of a removable drive (a
  transfer drive, found again on another computer) or in a folder (it follows the folder
  when it is moved): right click in the folder panel, `tri <folder> --cache-here` /
  `--cache-user`, or by default with `[cache] location = "disk"` / `"folder"`. Moving or
  renaming a folder from `tri` brings its cache along. The existing cache is computed
  again once (new format; issue #55).

## 1.0.0-alpha.7 — 2026-10-23

Seventh test version: large folders open at once, cache of one folder from the command line, XMP and settings fixes.

- **Cache of one folder**: `tri <folder> --clear-cache [level] [--depth N]` clears only
  the cache of that folder's images (and of its subfolders down to `--depth`), so they are
  computed again; all levels accepted (`embedded-full`, `developed` too). The cache is now
  organised by folder of photos: the existing cache is computed again once, the old one
  is deleted in the background.
- **Settings**: during a search, a click on a section in the list opens it as without
  search (export presets were all shown one after the other; issue #24).
- **Versions**: "Original" is reserved for the uncropped image in the versions list; a
  version at the image's ratio is first named "Crop".
- **Large folders on a slow disk or NAS**: the grid shows at once, the ratings are read in
  the background with their progress in the status bar (2,820 images on an external hard
  drive: 15 s of empty window before); setting a rating no longer rereads every sidecar
  of the folder; the engine's results no longer freeze the first frames (issues #15,
  #29).
- **Order**: the remembered order is applied at startup too (issue #30).
- **XMP**: sidecars with a nested `rdf:Description` (Lightroom, photographer's contact
  details): crop versions are written again (they were reported as saved but not
  written), and a rating field after the nested block is read and replaced (issue #27).
- **`tri <folder> --previews`**: waits for the background analyses (sharpness,
  similarity) before ending; some were not cached, and the final cache table missed them.

## 1.0.0-alpha.6 — 2026-10-22

Sixth test version: names of versions and presets, faster settings search.

- **Versions**: no two versions of an image with the same name (case aside); the
  proposed name is numbered, a taken name turns red and cannot be saved (issue #14).
- **Settings**: export and crop presets are renamed with a "Rename…" button instead of
  an editable name field, and two presets cannot share a name (issues #17, #18).
- **Settings**: scrolling a search ("export") is smooth again: the translation
  catalogues were re-read for every setting on every frame (issue #16).

## 1.0.0-alpha.5 — 2026-10-22

Fifth test version: the testers' issues, image order, named favourites.

- **Order**: by name, shooting date or modification date, ascending or descending (list
  and arrow in the filter bar, `f s` / `f r`, remembered); RAW+JPEG pairs stay together.
- **Favourites**: a favourite can be named (`n` or right click; path on hover), and
  unfolds without unfolding the same folder in the tree, and vice versa.
- **Full screen**: number, source and size in the status bar instead of on the image;
  in focus mode, on the image, hidden by `Ctrl+I`.
- **Background colour**: `Ctrl+L` turns the grid and full-screen background through the
  theme's, dark grey, black and white (`[gui.colors] backgrounds`), without duplicates.
- **Panels**: file name as a metadata row; a click in a panel gives it the keyboard, a
  click on the images gives it back to them; thinner outline (`[gui.dialogs] focus_frame_width`).
- **Ratings**: the tooltips of the stars, colours and flags give their shortcuts.
- **Help**: opens at its final size at once (it grew over several frames the first
  time), and the keys column no longer overflows the window (issue #11). Smooth opening:
  prepared at startup, only the visible lines drawn (75 ms per frame down to 0.3 ms).
- **Full screen**: blown, blocked and blurry badges in the rating bar, as in the grid
  (click: large histogram, sharpness map; issue #9).
- **Full screen**: ratings no longer shown twice; on the image only when the rating bar
  is hidden (issue #8).
- **"Well exposed" filter**: the grid could no longer be scrolled (refiltered endlessly,
  each time brought back to the selection; issue #10).
- **Full screen**: an image's versions in a list on the ratings line; the image no longer
  changes size from one photo to the next (issue #5).
- **Update dialog**: release notes formatted (bold, lists, code) instead of raw Markdown
  (issue #3).
- **Help**: version more visible and copyable (with the system), and a "Report a
  problem" button opening the GitHub form prefilled with them (issue #7), also `Ctrl+B b`
  (leader, then b).
- **Settings**: a key set in your configuration file is in bold, now said in the
  window and on hover (issue #6).
- **Release notes in the interface language**: the "Update" dialog shows the notes in
  English or French; changelog in English (`CHANGELOG.md`) and French
  (`CHANGELOG.fr.md`), both in the Release.
- **Crop**: a handle approached from inside is grabbed as soon as the cursor changes (it
  moved the whole frame; issue #1).

## 1.0.0-alpha.4 — 2026-10-22

Fourth test version, before beta 1.

- **Check for updates**: button at the top of the help (F1) and `tri --check-update`, on
  demand only (Releases page, read through `curl`); the dialog gives the new version's
  notes and opens its page. A nightly or personal build says so, and counts the commits
  of `main` it lacks ("git pull, then rebuild"); version number with the commit in the
  help.
- **Search in the help and the settings**: topics and sections stay visible (sections
  found first, with their number of results), a section's title finds it whole, hidden
  keywords ("vim" finds the shortcut set), and words found as typed set aside matches
  with scattered letters.
- **Nightly builds**: the CI builds and tests every night `main` changed, packages on the
  "nightly" Release.
- **Filters**: "invert" icon the size of the colour dots.
- **Mouse ratings**: clicking the set star again clears it, like the stars filter; the
  "⊘" button is gone (on the keyboard, the 0 key; `1` twice stays at 1).

## 1.0.0-alpha.3 — 2026-10-21

Third test version, the first with **Windows** (`.msi` and portable `.zip`), next to the
macOS (`.dmg`) and Linux (`.tar.gz`) packages, still without HEIC.

- **Stacks**: severity slider like the blur one; in the centre, the threshold computed
  from the folder (cut between series and scene changes), to the right stricter (small
  stacks); remembered per folder. `tri --groups` groups at the computed centre.
- **Sliders**: double-click = default value, everywhere. Blur: all the way left, all
  images; in full screen, the grid is no longer refiltered before going back (the image
  being looked at could change).
- **Colours**: stars, chosen colour and [RAW] / [JPG] switches in the theme's accent
  colour (no more yellow and big square), thumbnails' RAW badge too; "without blurred"
  filter: a triangle instead of the crossed-out drop.
- **Status bar**: no more flashing progress bars while adjusting a setting
  (`[gui] progress_delay_ms`).
- "Camera JPEG" becomes "Camera render".
- **Full screen**: resolution of the darktable development, its crop read from the
  sidecar.
- **Filters**: "well exposed" (sun, `f w`: without blown or blocked ones) and "invert"
  (◐, `f i`: what the filters remove; "blurred only" becomes inverted "sharp", `f B`
  removed).
- **RAW+JPEG pairs**: "with the other file of the pair" checkbox in the Delete and Copy /
  move dialogs (deleting all the JPEGs took the RAWs along).
- **Crop**: presets on `Tab` / `Shift+Tab` (`p` stays the sharpness map).
- **Windows**: `.msi` installer (Start menu, uninstall from Settings) and portable zip,
  with LibRaw and the Visual C++ runtime; no more console window behind the interface.
- **Settings**: English descriptions in the settings window
  (`doc/config.example.en.toml`), following the interface language.
- **Grid**: adjustable thumbnail size (slider at the bottom, `+` / `-`, `*` or "fit all"
  button), hideable thumbnail info (`Shift+T`); name without extension and format (RAW,
  JPEG, TIFF…) on the right; blurred photo: drop outline; ratings without a dark
  rectangle (stars bottom left, flag bottom right, colours top right); clipping as a
  half-white half-black triangle top left (click: large histogram), versions in the
  caption (click: crop); clear the filters: crossed-out funnel at the far right of the
  filter bar.

## 1.0.0-alpha.2 — 2026-10-21

Second test version, the first published with its packages on the Releases page (public
repository). macOS (`.dmg`) and Linux (`.tar.gz`) packages, without HEIC; Windows to
come.

- **Folders**: copy or move a whole folder (`Ctrl+C` or `y` / `Ctrl+X` in the folders
  panel, right click, undoable); `y` copied the selected images instead of the folder.
  **Drag and drop** of a folder or of grid images onto a folder, always confirmed
  (Option on macOS, Ctrl elsewhere: copy). Panel in titled sections: removable drives,
  network (mounted shares, GVFS on Linux), personal folders (Desktop, Documents,
  Downloads, Pictures, like the Finder), favourites, then the system. The "Add to
  favourites" right click opened the delete dialog: fixed.
- **Blur**: severity slider in the filter bar (settings in the centre, stricter to the
  right, more lenient to the left), live, remembered per folder; the metadata panel also
  gives the ratio to the stack.
- **Full screen**: resolution of what is shown (a version: its frame, reduced by its
  export preset).
- **Settings**: a crop preset's export preset is chosen from a list (no more typos).
- **Sharpness**: the map (`p`) also shows in the fitted view and follows the severity
  slider (more lenient: more sharp edges); in full screen, the slider in the strip and
  `Ctrl+J` / `Ctrl+K`.
- **Full screen**: right resolution while cropping and for the camera JPEG.
- **Documentation** in two languages (`doc/en/`, `doc/fr/`), `README.md` in English.
- **Filter bar**: two switches, labelled RAW and JPG, instead of "All / RAW / Flat"; blur
  slider shown only with a sharpness filter, as wide as the stacks one.
- **Subfolders**: checkbox in the folders panel, their images in the grid too (3 levels
  by default), choice kept.
- **Copy / move to…**: title without a verb and a "Confirm" button; recent destinations
  without duplicates.
- **Full screen**: after a darktable development (Shift+B), the other images no longer
  zoomed ("not developed yet"); an image without development now shows in the previous
  source, with its 1:1.
- **Stacks**: the similarity slider no longer unfolds the stacks while adjusting (the
  resulting stacks are visible); hold Shift to see them unfolded.
- **Export report** (`Ctrl+Shift+E`, or the button next to an export's summary): the
  finished exports, kept from one session to the next, with a link to each destination
  folder; can be cleared.
- **Vocabulary**: "export preset", like "crop preset" ("profile" stays for colour
  profiles).
- **Settings**: a single entry for export presets and one for crop presets, with a list,
  "New…" and "Delete".
- **Crop**: "Save as preset" becomes a small floppy disk next to the presets list; Save
  and Cancel on the right.
- **Export dialog**: the arrows only change the preset on its list; Tab moves on to the
  folder.

## 1.0.0-alpha.1 — 2026-10-19

First test version (private repository; the beta will be public). Ready-to-install
packages for macOS (`.dmg`) and Linux (`.tar.gz`), without HEIC; Windows to come.

- **Folders**: folders panel (volumes, favourites, `/` search), watching of the open
  folder, card offload (verified copy, duplicates, eject).
- **Grid**: thumbnails in the background with a persistent cache, filters (type, stars,
  colours, flag, sharpness, name), multiple selection, stacks of similar images (live
  adjustable threshold), side-by-side comparison.
- **Full screen**: camera JPEG or real RAW render (LibRaw), continuous zoom up to 400 %,
  loupe, focus point (Fujifilm), sharpness map, blown / blocked zones, overlays (grids,
  golden spiral, text, logo, 4:5 format…).
- **Ratings**: stars, colours, accepted / rejected, in XMP (darktable and Adobe
  conventions, nothing else touched), undoable.
- **Analyses**: RAW histogram in EV, sharpness score judged within the folder and the
  stack, grouping by similarity.
- **Files**: rename, trash, copy / move to…, external editor, AirDrop (macOS).
- **Developed in darktable**: `Shift+B` (or the button under the image) runs the
  darktable-cli render, cached, nothing written on your side; `b` then shows it.
- **Export**: `Ctrl+E`, JPEG / TIFF / PNG by export profiles ("Retouch" 16-bit ProPhoto
  TIFF, "Web" sRGB JPEG), developed by darktable (installed, AppImage or Flatpak);
  without darktable, a basic render by LibRaw; no ProPhoto in 8 bits.
- **Interface**: everything from the keyboard ("classic" and "vim" sets, adjustable
  shortcuts), settings window, help with search, French and English, dark, light and
  neutral grey themes; icon, top bar, focus mode (F11).
