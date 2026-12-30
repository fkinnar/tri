# Interface catalogue — English.
# Every identifier must also exist in fr.ftl (checked by the tests).

## Actions (help, tooltips, buttons): action-<action identifier>

action-core-nav-prev = Previous image
action-core-nav-next = Next image
action-core-nav-up = Row above
action-core-nav-down = Row below
action-core-nav-first = First image
action-core-nav-last = Last image
action-core-nav-page_up = Previous page
action-core-nav-page_down = Next page
action-core-filter-cycle = Type filter: all, RAW, JPEG…
action-core-filter-kind-all = Type filter: RAW and JPEG
action-core-filter-kind-raw = Type filter: RAW only
action-core-filter-kind-flat = Type filter: JPEG only
action-core-filter-stars-0 = Filter: any stars
action-core-filter-stars-1 = Filter: 1 star
action-core-filter-stars-2 = Filter: 2 stars
action-core-filter-stars-3 = Filter: 3 stars
action-core-filter-stars-4 = Filter: 4 stars
action-core-filter-stars-5 = Filter: 5 stars
action-core-filter-stars-op = Star filter: at least, exactly, at most
action-core-filter-stars-top = Star filter: the best rated (of everything, then of each folder)
action-core-filter-colors-all = Colour filter: all the chosen colours (and) or one of them (or)
filter-flag-toggle-accepted = Filter: keep the accepted ones (combines with the other flags)
filter-flag-toggle-neutral = Filter: keep the neutral ones, without a flag (combines)
filter-flag-toggle-rejected = Filter: keep the rejected ones (combines)
action-core-filter-flag-accepted = Filter: picked only
action-core-filter-flag-not_rejected = Filter: hide rejected
volume-back = Drive back: folder read again, computations resumed.
action-core-filter-flag-rejected = Filter: rejected only
action-core-filter-color-red = Filter: red
action-core-filter-color-yellow = Filter: yellow
action-core-filter-color-green = Filter: green
action-core-filter-color-blue = Filter: blue
action-core-filter-color-purple = Filter: purple
action-core-filter-color-top = Colour filter: the highest (of everything, then of each folder)
action-core-filter-clear = Clear all filters
action-core-filter-blurry = Filter: sharp (hide blurry)
action-core-filter-well_exposed = Filter: well exposed (neither blown nor blocked)
action-core-filter-stack = Filter: only the current stack, fully expanded (again: everything)
action-core-filter-invert = Filter: invert (what the filters remove)
action-core-filter-unreadable = Filter: unreadable (thumbnail impossible to compute)
action-core-filter-conflicts = Filter: in conflict (ratings that disagree from one program to another)
action-core-filter-count = Filters in use and number of photos, large
kw-core-filter-count = count number how many summary filters left total
action-core-filter-restart = After a filter change: start again from the first image (on) or stay on the image
action-core-filter-lock = Lock the filters
kw-core-filter-unreadable = unreadable damaged corrupt error failed thumbnail file
action-core-filter-analysed = Filter: analysed (analyses in the cache)
kw-core-filter-analysed = analysed computed analysis cache nas light feather sharpness exposure stacks colours
kw-core-filter-conflicts = conflict disagree ratings programs settle
action-core-filter-similar_colours = Filter: colours similar to the reference's (or end the search)
kw-core-filter-similar-colours = palette colours similar close moodboard hues
action-core-filter-colour = Filter: contains this colour (eyedropper on the image in full screen, or end the search)
kw-core-filter-colour = eyedropper colour contains hue find moodboard
action-core-view-all_photos = All photos (every folder seen), or back to the folder
kw-core-view-all-photos = everywhere all search library catalogue root
action-core-filter-reference = Set as reference (similar colours, similar)
kw-core-filter-reference = reference target starting photo palette similar
action-core-filter-similar = Filter: similar to the reference (as in stacks, or end the search)
kw-core-filter-similar = similar resemblance burst series reference search
palette-colour-title = Colour looked for
palette-colour-slot = Colour { $n }
palette-colour-slot-tip = { $hex }: the wheel sets it (1 to 5; right-click: clear)
palette-colour-next-tip = The next click on the wheel (or the eyedropper) fills this slot
palette-colour-absolute = Absolute
palette-colour-absolute-tip = All colours count the same
palette-colour-hierarchical = Hierarchical
palette-colour-hierarchical-tip = The 1st colour counts the most, then the 2nd…; images where it is the most present first
palette-colour-mean = Average
palette-colour-mean-tip = The average colour of the image compared with the first colour: photos with a cast of this colour
palette-harmony-complementary = Complementary
palette-harmony-split = Split complementary
palette-harmony-analogous = Analogous
palette-harmony-triad = Triad
palette-harmony-rectangle = Rectangle
palette-harmony-square = Square
palette-harmony-shades = Shades
palette-wheel-ryb = RYB
palette-wheel-ryb-tip = Painters' wheel (red, yellow, blue): the complement of blue is orange
palette-wheel-rgb = RGB
palette-wheel-rgb-tip = Screen wheel (HSV): the complement of blue is yellow
palette-swatch-empty = Empty swatch
palette-swatch-store-tip = Store the current colour here
palette-swatch-own-tip = { $hex } (right-click: replace or clear)
palette-swatch-replace = Replace with the current colour
palette-swatch-clear = Clear
palette-colour-search = OK
palette-colour-reset = Reset
palette-colour-reset-tip = Clears the colours looked for, puts the wheel back to its centre (white) and stops the search
palette-colour-wheel = Colour wheel
palette-colour-value = Value (brightness) of the current colour
palette-colour-tolerance = Tolerance
palette-colour-found = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}
palette-colour-h = H
palette-colour-s = S
palette-colour-v = V
palette-colour-patch-tip = Choose the colour to look for (wheel, R G B, hexadecimal, eyedropper)
palette-view-original = the image
palette-view-mean = its average colour
palette-view-colours = { $n ->
    [one] { $n } colour
   *[other] { $n } colours
}
palette-view-auto = Auto
palette-view-no-source = No render of this source for this image
palette-smooth-notice = Masses smoothing: { $value } %
palette-view-computing = Computing…
palette-view-auto-tip = The number of colours found from the photo: clearly different colours stay apart, close ones join
palette-view-grey = B&W
palette-view-grey-tip = Each colour as a grey, black to white in even steps by the number of colours (the darkest in black): the masses, without the colours; at 0 colours, the photo in grey
palette-view-shadows = Shadows
palette-view-shadows-tip = Trial: colours chosen as in the shadows (the previous computation) rather than by hue families
palette-view-perceived = Perceived colours
palette-view-masses = Masses
palette-view-needs-two = Masses: from 2 colours
palette-view-masses-tip = A clear map of the photo, for composition: small patches take the colour of the mass around them, edges are smoothed (from 2 colours; no effect below)
palette-view-masses-auto-tip = The strongest smoothing that keeps every colour: large flat areas, without losing a mass
palette-view-masses-smooth = Smoothing
palette-view-masses-smooth-tip = Smoothing of the masses' edges (double-click: starting value)
palette-view-perceived-tip = Experiment: the colours as the eye sees them, adapted to the light of their surround; areas that stand out count more
palette-view-overlay = Overlay
palette-view-overlay-none = None
palette-eyedropper-name = Eyedropper
action-core-filter-developed = Filter: developed (on / off; software to check in the list)
action-core-grid-render = Previous shown render (thumbnails and full screen)
action-core-view-render-embedded = Shown render: camera JPEG
action-core-view-render-cover = Shown render: cover (preferred development, else the latest)
action-core-view-render-darktable = Shown render: Darktable
action-core-view-render-rapidraw = Shown render: RapidRAW
action-core-view-render-rawtherapee = Shown render: RawTherapee
action-core-view-render-art = Shown render: ART
action-core-view-render-greycard = Shown render: Greycard
action-core-view-render-libraw = Shown render: RAW render (LibRaw)
action-core-view-version = Next shown version (whole image, default, latest)
action-core-view-version-original = Shown version: whole image
action-core-view-version-default = Shown version: default version
action-core-view-version-latest = Shown version: latest version
action-core-filter-sort = Next order: name, shooting date, modification date, stars, colour, flag
action-core-filter-sort_reverse = Reverse the order (ascending / descending)
action-core-filter-sort_by-name = Sort by name
action-core-filter-sort_by-captured = Sort by capture date
action-core-filter-sort_by-modified = Sort by modification date
action-core-filter-sort_by-stars = Sort by stars
action-core-filter-sort_by-color = Sort by colour
action-core-filter-sort_by-flag = Sort by flag
action-core-filter-sort_by-proximity = Sort by closeness to the search
sort-name = Name
sort-captured = Shooting date
sort-modified = Modified
sort-stars = Stars
sort-color = Colour
sort-flag = Flag
sort-proximity = Proximity
sort-proximity-none = Sorting by proximity follows a search (colour, similar colours, similar images)
sort-notice = Order: { $key }, { $direction }
filter-analysis-computing = Analysis in progress ({ $done } / { $total }): this filter will be available once it is done.
filter-analysis-on-demand = { $missing ->
    [0] Reading the cache…
    [one] Analysis on demand (settings): 1 image not computed yet. Right-click the folder, then Compute, or the Analysed filter.
   *[other] Analysis on demand (settings): { $missing } images not computed yet. Right-click the folder, then Compute, or the Analysed filter.
}
analysis-removed = Tool removed in the settings (Folder analyses).
filter-analysis-partial = Analyses in progress: filter applied to the { $done } / { $total } photos already analysed; the grid fills in as they are computed.
sort-ascending = ascending
sort-descending = descending
action-core-view-filter_bar = Show / hide the filter bar
action-core-view-image_info = Show / hide the info and ratings on the image
action-core-view-background = Next background colour (theme, dark grey, black, white)
action-core-view-rating_bar = Show / hide the rating bar
action-core-view-grid_info = Show / hide the thumbnail info (name, format, ratings, badges)
action-core-rate-auto_advance = Auto-advance after rating: on / off
action-core-select-toggle = Select / deselect the image
action-core-select-visual = Visual mode: select a range (the same key confirms)
action-core-view-compare = Compare the selected images side by side (no selection: the collapsed stack, the photo and its developments, otherwise all the images)
action-core-view-peaking = Sharpness map: on the photo, then alone
action-core-view-sharpness_lenient = More lenient sharpness (fewer blurry photos, more sharp edges)
action-core-view-sharpness_strict = Stricter sharpness (more blurry photos, fewer sharp edges)
action-core-view-peaking_color = Sharpness: next colour
action-core-view-overlay = Next overlay (grids, then yours: text, logo, format)
overlay-shown = Overlay: { $name }
overlay-none = Overlay: none
overlay-error = Overlay { $file }: { $error }
action-core-view-overlay_orient = Overlay: turn the lines (spiral eye from corner to corner)
overlay-orientation = Overlay: orientation { $n } / 4
action-core-search = Search: in the grid, by file name; in the folder panel, a folder (also /)
search-grid-hint = Search ({ $keys })
search-folder-close = Close the search
search-folder-hint = Search… ~/ or /
search-folder-tip = Search a folder ({ $keys }): among the subfolders of the pointed one; “~/…” from the home folder, “/…” from the root or a typed path; “\\nas\photo”, “smb://nas/photo”, “ftp://nas”, “sftp://…”, “davs://…” for a network server.
search-folder-in = in { $base }
search-folder-running = searching…
search-folder-none = no folder found
search-folder-connect = Connect to "{ $name }"
search-folder-address = address of a server: \\server\share, smb://server/share; also afp://, ftp://, sftp://, dav://, davs://, nfs://
search-folder-shares-running = looking for the shares of { $host }…
search-folder-shares-failed = cannot list the shares of { $host }: { $error }
search-folder-shares-none = no share on { $host }
search-folder-shares-enter = Enter: shares of { $host }
filter-summary-name = “{ $query }”
action-core-view-focus_mode = Focus mode: full screen, no panels nor bars
focus-mode-on = Focus mode ({ $keys } to leave)
action-core-view-focus_point = Show / hide the focus point
action-core-select-all = Select all
action-core-select-clear = Deselect all
action-core-file-rename = Rename…
action-core-file-delete = Move to trash…
action-core-file-reveal = { $os ->
    [macos] Show in Finder
    [windows] Show in Explorer
    [nemo] Show in Nemo
    [nautilus] Show in Files
    [dolphin] Show in Dolphin
    [thunar] Show in Thunar
    [caja] Show in Caja
   *[other] Show in the file manager
}
action-core-folders-open_in_manager = { $os ->
    [macos] Folders: open in Finder
    [windows] Folders: open in Explorer
    [nemo] Folders: open in Nemo
    [nautilus] Folders: open in Files
    [dolphin] Folders: open in Dolphin
    [thunar] Folders: open in Thunar
    [caja] Folders: open in Caja
   *[other] Folders: open in the file manager
}
folder-menu-open-in-manager = { $os ->
    [macos] Open in Finder
    [windows] Open in Explorer
    [nemo] Open in Nemo
    [nautilus] Open in Files
    [dolphin] Open in Dolphin
    [thunar] Open in Thunar
    [caja] Open in Caja
   *[other] Open in the file manager
}
kw-core-folders-open-in-manager = open folder finder explorer nemo nautilus files dolphin thunar caja manager
action-core-file-edit = Open in the external editor
action-core-file-iptc = Put the creation metadata (author, copyright…)
action-core-file-copy = Copy to…
action-core-file-export-report = Export report
action-core-file-export = Export…
action-core-version-new = New version (crop the image, optional export preset)
action-core-version-next = Next version of the image (original, then each version)
action-core-version-compare = Compare the image's versions, side by side
action-core-version-original = Versions side by side, with the whole image (the original) first; in the comparison: show it or not
action-core-version-export_all = Export every version, each with its preset
versions-compare-none = This image has no version (v creates one).
versions-compare-original = The original is not a version: nothing to edit.
versions-compare-original-label = Original
versions-pane-export = export "{ $name }"
versions-pane-no-export = no export preset
versions-export-started = { $n } versions to export, one after the other.
versions-export-all = Export all
versions-render-unavailable-export = Version "{ $name }" not exported: it was framed on a developed render, and its software is not available.
versions-render-unavailable = Render of the version unavailable (software missing)
versions-render-waiting = Render of the version on its way…
action-core-version-prev = Previous version of the image
action-core-version-move-left = Version: move the frame left
action-core-version-move-right = Version: move the frame right
action-core-version-move-up = Version: move the frame up
action-core-version-move-down = Version: move the frame down
action-core-version-size-left = Version: right edge inwards
action-core-version-size-right = Version: right edge outwards
action-core-version-size-up = Version: bottom edge up
action-core-version-size-down = Version: bottom edge down
action-core-version-ratio-free = Version: free ratio
action-core-version-ratio-original = Version: image ratio
action-core-version-ratio-square = Version: 1:1
action-core-version-ratio-5_4 = Version: 5:4 (4:5)
action-core-version-ratio-3_2 = Version: 3:2 (2:3)
action-core-version-ratio-16_9 = Version: 16:9 (9:16)
action-core-version-ratio-4_3 = Version: 4:3 (3:4)
action-core-version-rotate = Version: portrait or landscape
action-core-version-save = Version: save
action-core-version-preset = Version: next preset
action-core-version-preset_prev = Version: previous preset
action-core-version-ratio_next = Version: next ratio
action-core-version-ratio_prev = Version: previous ratio
action-core-version-tiles_next = Version: one more column of tiles
action-core-version-tiles_prev = Version: one column of tiles less
action-core-version-rows_next = Version: one more row of tiles
action-core-version-rows_prev = Version: one row of tiles less
action-core-version-ratio_custom = Version: type a ratio of your own (17:23…)
action-core-version-export_next = Version: next export preset
action-core-version-export_prev = Version: previous export preset
action-core-version-name = Version: edit the name
action-core-version-save_preset = Version: save as a preset
action-core-version-reset = Version: back to the original frame (the whole image)
action-core-file-delete_stack = Delete the whole stack
action-core-file-delete_photo = Delete the photo with its developments…
action-core-file-copy_stack = Copy the whole stack to…
stack-actions-need-stacks = No stack here (stacks: { $keys }): this action applies to a whole stack, or a photo and its developments
stack-nothing-to-open = Nothing to open here
stack-nothing-to-close = Nothing to close here
action-plugin-airdrop-send = Send with AirDrop
action-plugin-photos-send = Send to Photos
send-dialog-title = Sending with { $name }
send-dialog-text = Preparing the images to send: the { $name } window will open as soon as they are ready.
send-dialog-progress = { $done } / { $total }
send-dialog-waiting = Waiting for the current export to finish…
send-background = Move to background
send-cancelled = Sending cancelled
send-preparing = Sending: preparing { $n ->
    [one] the image
   *[other] { $n } images
}…
send-started = { $name }: { $n ->
    [one] { $n } image to send
   *[other] { $n } images to send
}
action-core-file-move = Move to…
action-core-edit-undo = Undo the last change
action-core-edit-redo = Redo
action-core-edit-history = History of changes
action-core-stack-toggle = Expand / collapse the stack (burst, else the photo's developments)
action-core-stack-open = Open the next level: the burst stack, then the developments
action-core-stack-close = Close the open level: the developments, then the burst stack
action-core-stack-all = Expand all stacks, one level at a time
action-core-stack-settings = Grouping of similar images
action-core-stack-mode = Stacks: similar photos grouped (in full screen: next / previous image inside the stack, next / previous stack)
action-core-dev-toggle = Unfold / fold the photo's developments
action-core-dev-next = Next development of the photo
action-core-dev-fold_all = Fold every development stack
action-core-dev-pairs = Group or separate RAW and JPEG (the folder's pairs)
action-core-dev-prev = Previous development of the photo
action-core-stack-choose = Make it the stack cover (its pick)
action-core-stack-first = First image of the stack (or the photo, before its developments)
action-core-stack-last = Last image of the stack (or the last development)
action-core-stack-enter = Entering a stack: its first photo (on) or its cover
## A photo's developments (darktable, RapidRAW; 2026-10-30)
dev-count-tip = { $n ->
    [one] { $n } development
   *[other] { $n } developments
  } · { $has ->
    [yes] click or { $keys }
   *[no] click
  }: unfold / fold
dev-clone = clone { $n }
dev-copy = copy { $n }
dev-none = This photo has no development (darktable, RapidRAW)
dev-before = Before: the camera JPEG instead of the development (<core.view.source>: back)
dev-after = After: the development
dev-preferred = { $name }: cover of the photo
dev-preferred-none = No preferred development any more: the stack folds on the latest one
dev-fold-tip = Fold the developments{ $has ->
    [yes] {" "}({ $keys })
   *[no] {""}
  } · Alt+click: fold and keep this one as the cover
dev-folded-already = Every development stack is folded
dev-badge-tip = Development: { $name }
dev-badge-tip-pending = Development: { $name } (the photo's thumbnail until it is rendered)
view-info-development = before ({ $name } pending or missing)

stack-chosen = { $name }: cover of its stack
stack-position = stack: { $n } / { $total }
stack-slider-tip = Stack strictness: in the middle, the value computed from the folder; to the right stricter (smaller stacks), to the left more lenient; double-click: back to the middle; hold Shift while adjusting to expand the stacks ({ $keys }: fine settings)
blur-slider-tip = Blur strictness: to the right stricter (more blurry photos), to the left more lenient; in the middle, the settings. Double click: back to the middle
clip-slider-over = blown
clip-slider-over-tip = Blown photos excluded: to the right stricter, to the left more lenient; fully to the left, blown highlights no longer exclude anything. In the middle, the settings. Double click: back to the middle
clip-slider-under = crushed
clip-slider-switch = Slider: { $side } (click: switch to the other side)
clip-slider-under-tip = Crushed photos excluded: to the right stricter, to the left more lenient; fully to the left, crushed blacks no longer exclude anything (black backgrounds). In the middle, the settings. Double click: back to the middle
sharpness-strictness = Sharpness strictness: { $value } % (0: the settings)
stack-icon-tip = Right click: fine settings ({ $keys })
action-core-panel-left = Keyboard to the left panel
action-core-panel-right = Keyboard to the right panel
action-core-panel-next = Keyboard to the next panel
action-core-panel-sources = Keyboard to the sources panel (folders)
action-core-panel-grid = Keyboard to the grid (or the image)
action-core-panel-tools = Keyboard to the tools panel (right)
action-core-folders-up = Folders: folder above
action-core-folders-down = Folders: folder below
action-core-folders-expand = Folders: expand (or enter)
summary-title = This folder
summary-photos = Photos
summary-photos-tip = All the photos of the folder: a click removes every filter.
summary-filter-on = Click: show only these (the other filters are removed)
summary-filter-off = Filter shown; click: show everything
summary-pairs = RAW+JPEG pairs
summary-pairs-tip = A RAW and a flat image of the same name, in the same folder (the camera's RAW+JPEG). Once grouped (folder menu, right-click), the line becomes a filter.
summary-developments = Developments
summary-engine-off = { $engine } is missing or disabled: its developments are neither shown in the grid nor counted in the folder's total.
summary-untouched = Not rated
summary-starred = With stars
summary-accepted = Accepted
summary-rejected = Rejected
summary-colored = With a colour label
summary-conflicts = Ratings in conflict
summary-conflicts-tip = The ratings of these images differ between their sources (sidecar, image, other software): to settle before rating them.
summary-versions = With versions
summary-cache = Cache: { $size }
summary-cache-clear = Clear
summary-cache-clear-tip = Clear this folder's cache (thumbnails, previews, analyses; they are computed again), after confirmation
summary-data-folder = tri's data: in this folder
summary-data-disk = tri's data: on the disk ({ $path })
summary-data-machine = tri's data: on this machine
action-core-folders-collapse = Folders: collapse (or go up)
action-core-folders-open = Folders: open the folder
action-core-folders-first = Folders: first folder
action-core-folders-last = Folders: last folder
action-core-metadata-up = Metadata: line above
action-core-metadata-down = Metadata: line below
action-core-metadata-copy = Metadata: copy the value
action-core-folders-offload = Folders: offload the removable drive
action-core-folders-eject = Folders: eject the removable drive
action-core-folders-create = Folders: new folder
action-core-folders-rename = Folders: rename the folder
action-core-folders-delete = Folders: delete the folder
action-core-folders-favorite = Folders: add to or remove from favourites
action-core-folders-favorite_name = Folders: name the favourite
action-core-folders-watch = Folders: watch the folder or stop watching it
action-core-folders-light = Folders: put the folder in light mode or take it out
action-core-folders-offline = Folders: make the folder available offline, or not
action-core-folders-add_all_photos = Folders: add the folder to "All photos" (walked once, not watched)
action-core-folders-all_photos = Folders: take the folder out of "All photos", or put it back
action-core-offload-cut = Offload: start a session at the photo under the cursor, or join it to the one before
action-core-folders-connect = Folders: connect to a network share
action-core-folders-forget = Folders: forget the remembered network share
action-core-folders-cache_clear = Folders: clear the cache kept in the folder or drive
action-core-folders-reset = Folders: reset the folder or drive (cache, tri's data, ratings, versions, as chosen)
action-core-folders-copy = Folders: copy the folder to…
action-core-folders-move = Folders: move the folder to…
action-core-metadata-open = Metadata: open (large histogram)
action-core-metadata-select_up = Metadata: extend the selection up
action-core-metadata-select_down = Metadata: extend the selection down
action-core-metadata-copy_all = Metadata: copy everything
action-core-metadata-section_next = Right panel: next section
action-core-metadata-section_prev = Right panel: previous section
action-core-metadata-activate = Right panel: use the pointed setting
action-core-metadata-left = Right panel: setting to the left (fold the section)
action-core-metadata-right = Right panel: setting to the right (unfold the section)
action-core-folders-section_next = Folders: next section
action-core-folders-section_prev = Folders: previous section
action-core-view-folders = Show / hide the folder panel
action-core-view-refresh_folders = Refresh folders (drive plugged in)
action-core-view-histogram = Show / hide the histogram
action-core-view-histogram_scale = Histogram: EV / linear
action-core-view-histogram_large = Large histogram
action-core-view-colours = Large colours
action-core-colours-step-0 = Large colours: the image
action-core-colours-step-1 = Large colours: its average colour
action-core-colours-step-2 = Large colours: 2 colours
action-core-colours-step-3 = Large colours: 3 colours
action-core-colours-step-4 = Large colours: 4 colours
action-core-colours-step-5 = Large colours: 5 colours
action-core-colours-step-6 = Large colours: 6 colours
action-core-colours-step-7 = Large colours: 7 colours
action-core-colours-step-8 = Large colours: 8 colours
action-core-colours-perceived = Large colours: perceived colours
action-core-colours-image = Colours on the image
action-core-colours-auto = Large colours: automatic number of colours
action-core-colours-masses_auto = Large colours: automatic masses smoothing
action-core-colours-smooth_more = Large colours: smoother masses
action-core-colours-smooth_less = Large colours: less smooth masses
action-core-colours-masses = Large colours: masses
action-core-colours-grey = Large colours: B&W
action-core-view-histogram_channel = Large histogram: next channel
action-core-histogram-red = Large histogram: red only
action-core-histogram-green = Large histogram: green only
action-core-histogram-blue = Large histogram: blue only
action-core-histogram-photo = Large histogram: show / hide the analysis photo
action-core-histogram-camera = Large histogram: show / hide the camera JPEG curve
action-core-histogram-after = Histogram: real data / image after the adjustments
histogram-photo-tip = Analysis photo (clipped highlights / shadows on the grey image): show / hide ({ $keys })
action-core-histogram-all = Large histogram: all channels
action-core-histogram-luminance = Large histogram: luminance only
action-core-view-clipping = Analysis photo: clipped highlights and shadows
action-core-view-metadata = Show / hide the metadata panel
action-core-view-open = Open full screen
action-core-view-zoom = Zoom 100 % / fit
action-core-eyedropper-zoom = Eyedropper: zoom to 100 % (and back)
action-core-eyedropper-loupe = Eyedropper: loupe (on / off)
action-core-view-loupe = Loupe at 100 % under the pointer (on / off)
action-core-view-loupe_zoom_in = Zoom, or loupe (loupe key held): next step
action-core-view-loupe_zoom_out = Zoom, or loupe (loupe key held): previous step
action-core-view-loupe_scale = Loupe: magnification typed in digits (2, 20 or 200 for 200 %)
action-core-view-zoom_scale = Zoom: percentage typed in digits (2, 20 or 200 for 200 %)
action-core-view-zoom_in = Zoom: next step up (in the grid: larger thumbnails)
action-core-view-zoom_out = Zoom: next step down (in the grid: smaller thumbnails)
action-core-view-zoom_fit = Zoom: fit (in the grid and the folders, / searches)
action-core-view-zoom_100 = Zoom: 100 % (in the grid: all thumbnails on screen, or the size before)
view-info-zoom = { " · " }{ $percent } %
view-loupe-loading = loading 100 %…
action-core-view-source = Next shown render (thumbnails and full screen): camera JPEG, cover, a software, RAW render; on a development under review: before / after
action-core-view-pan_left = Zoomed image: move left
action-core-view-pan_right = Zoomed image: move right
action-core-view-pan_up = Zoomed image: move up
action-core-view-pan_down = Zoomed image: move down
action-core-view-back = Close / go back
action-core-app-help = Show or hide this help
action-core-app-help_here = Help here: the shortcuts of where you are
action-core-view-review_developments = Review the developments: yes / no
action-core-file-allow_actions = Actions on files (rename, copy, move, delete): allowed / forbidden
action-core-app-palette = Command palette: find an action or a setting and run it
action-core-app-open_folder = Open a folder…
action-core-app-which_key = Which action for this shortcut?
action-core-app-settings = Settings
action-core-app-check_update = Check for updates
action-core-adjust-before_after = Adjustments: before / after (images without their adjustments, or with)
action-core-adjust-apply = Adjustments: harmonise the selection (exposure and balance matched to the current image)
action-core-adjust-copy = Adjustments: copy the image's
action-core-adjust-paste = Adjustments: paste (exposure and balance matched, style and black and white copied)
action-core-app-log = Application log (errors and their detail)
action-core-app-report_issue = Report a problem (prefilled GitHub form)
action-core-app-key_profile = Switch key profile
action-core-app-quit = Quit
action-core-rate-star-0 = Remove stars
action-core-rate-star-1 = 1 star
action-core-rate-star-2 = 2 stars
action-core-rate-star-3 = 3 stars
action-core-rate-star-4 = 4 stars
action-core-rate-star-5 = 5 stars
action-core-rate-star-up = One star more
action-core-rate-star-down = One star less
action-core-rate-color-red = Red label
action-core-rate-color-yellow = Yellow label
action-core-rate-color-green = Green label
action-core-rate-color-blue = Blue label
action-core-rate-color-purple = Purple label
action-core-rate-color-up = Next colour (colour order)
action-core-rate-color-down = Previous colour (colour order)
action-core-flag-accept = Pick
action-core-flag-reject = Reject
action-core-flag-none = Neither picked nor rejected

## Help groups

group-navigation = Navigation
group-selection = Selection
group-view = Display
group-rating = Rating
group-filters = Filters
group-panels = Panels
group-files = Files
group-edit = Undo
group-app = Application
group-crop = Versions
place-grid = Grid
place-view = Full screen
place-compare = Comparison
place-crop = Version
place-histogram = Large histogram
place-colours = Large colours
place-folders = Folders panel
place-metadata = Metadata panel
help-here-search-hint = Type to filter…
help-here-title = Shortcuts here: { $place }
help-here-footer = { $help }: every action, with a search · { $leader } = { $keys } (a pause after a key shows what follows)
palette-title = Command palette
palette-hint = An action or a setting…  ({ $actions } actions only, { $settings } settings only)
palette-recent = Recently launched
palette-empty = Nothing found
palette-action = action
palette-control = control
palette-setting = configuration
palette-keys = Left / Right: change a control
kw-group-navigation = navigate go move next previous browse
kw-group-selection = select choose several multiple
kw-group-view = show see view display screen
kw-group-rating = rate rating stars colours colors label flag
kw-group-filters = filter sort hide show
kw-group-panels = panel bar show hide
kw-group-files = file files manage
kw-group-edit = undo redo history mistake
kw-group-crop = version versions crop cropping frame
kw-group-app = application program
version-crop-alias = Crop
crop-bar-title = Version
crop-ratio-free = Free
crop-ratio-original = Original
crop-turn-portrait = Turn to portrait
crop-turn-landscape = Turn to landscape
crop-turn-none = Free or square frame: no orientation
crop-tiles-title = Tiles
crop-tiles-tip = Columns of tiles: the frame cut into equal tiles, each at the chosen ratio, one file per tile when exporting (3 × 1: an Instagram carousel); <core.version.tiles_next> / <core.version.tiles_prev>: one more / less
crop-rows-tip = Rows of tiles (1 × 3: a vertical strip; 3 × 3: a grid); <core.version.rows_next> / <core.version.rows_prev>: one more / less
crop-section-frame = Crop
crop-ratio-original-tip = The image's ratio; Ctrl+click (Cmd+click on a Mac): the whole original frame
crop-ratio-custom = Custom
crop-ratio-custom-bad = A ratio such as 17:23, 4/5 or 1.91:1
crop-ratio-add-tip = Add this ratio to the list (kept in the configuration: [versions] ratios)
crop-ratio-added = ratio { $ratio } added to the list
crop-name = Name
crop-render = Render
crop-default = The photo's default version
crop-default-tip = Filled bookmark: this version will be the photo's default version, the one the grid and full screen show with "Default version". Click: toggles; also <core.stack.choose> on a shown version.
crop-profile = Export
crop-profile-none = None
crop-save = Save
crop-delete = Delete the version
crop-delete-tip = Deletes this version (undoable), then goes back to where you came from.
crop-delete-new = Version not saved yet: nothing to delete.
versions-delete-original = The original is not a version: nothing to delete here.
crop-saved = Version "{ $name }" saved
crop-name-taken = This name is taken (another version, or “Original”: the uncropped image)
crop-name-original-ratio = Version
crop-name-taken-notice = Version not saved: the name "{ $name }" is taken
crop-failed = Version not saved: { $error }
crop-preset-none = Preset
crop-preset-tip = Version preset: ratio, name and export preset (<core.version.preset>: next)
crop-preset-save = Save as version preset
crop-preset-save-tip = Save as version preset: ratio, name and export of the current frame, kept in the settings
crop-preset-saved = Preset "{ $name }" saved
preset-story = Story
preset-post = Post
preset-carousel = Carousel
versions-original = Original
versions-default = Make it the default version
versions-default-tip = The photo's default version (filled bookmark): the one the grid and full screen show with "Default version". Click: make it the default version; also <core.stack.choose> on the shown version.
versions-is-default = The photo's default version
versions-edit = Edit
versions-delete = Delete
versions-delete-question = { $n ->
    [one] Delete the version { $names }?
   *[other] Delete the { $n } versions { $names }?
}
versions-delete-undo = The deletion can be undone.
cover-changed-title = { $n ->
    [one] The development of a cover has changed
   *[other] The development of { $n } covers has changed
}
cover-changed-text = Redone in its software. The cover stays this development.
cover-changed-hide = Do not show again
ok = OK
versions-delete-name = "{ $name }"
versions-deleted = Version "{ $name }" deleted

## Panels, ejection, ratings

panel-no-image = No image selected.
histogram-enlarge = Enlarge ({ $keys })
histogram-camera-tip-short = Grey line: camera JPEG
histogram-camera-row = Camera JPEG
histogram-camera-row-tip = Grey line: the camera JPEG, measured under its own white (255) and at its own height, to see what the camera did with the highlights and shadows. Figures: { $channel }.
histogram-camera-button-tip = Camera JPEG curve: show / hide ({ $keys })
histogram-after-button-tip = Real data / image after the adjustments ({ $keys }): histogram, percentages and areas
histogram-after-label = after adjustments
histogram-development-label = development render
histogram-development-button-tip = Development render / sensor data ({ $keys }): histogram and percentages
histogram-after-sensor = sensor: { $percent } saturated
histogram-computing = histogram being computed
panel-name = Name
panel-reading = reading…
folders-title = Folders
folders-section-devices = Devices
folders-section-drives = Drives
folders-section-network = Network
folders-section-personal = Personal folders
folders-section-favorites = Favourites
folders-section-system = System
folders-section-offline = Offline
folders-refresh = Refresh
folders-refresh-tip = Re-read volumes and folders. A plugged-in drive also shows up by itself within a few seconds.
folders-subfolders = Subfolders
folders-subfolders-tip = Also show the images of subfolders ({ $n } levels at most, [gui.folders] subfolders_depth)
folders-collapse = Collapse
folders-expand = Expand
folders-unreadable = unreadable
folders-reading = Reading the folder (slow disk)…
folders-fixed-drive = Fixed drive ([places] fixed): no ejection from tri
folders-offload = Offload the card…
eject = Eject
cancel = Cancel
eject-question = Eject "{ $name }"?
eject-open-folder = The open folder is on this volume: it will be closed.
ejecting = Ejecting "{ $name }"…
ejected = "{ $name }" ejected: you can remove it.
disconnect = Disconnect
disconnecting = Disconnecting "{ $name }"…
disconnected = "{ $name }" disconnected.
status-clear-tip = Click to clear the message
status-error-tip = Click to see the detail in the log (and clear the message)
panel-section-adjust = Adjustments
adjust-exposure = Exposure
adjust-warmth = Warmth
adjust-tint = Tint
adjust-histogram-after = Histogram after adjustments
adjust-histogram-after-tip = An adjusted image shows its histogram, saturated / blocked percentages and zones after its adjustments, from the first adjustment (otherwise: real data). The same setting as the large histogram's button. Kept in the configuration ([gui.histogram] after_auto).
adjust-sync = Sync { $n } images
adjust-sync-none = Sync the selection
adjust-sync-tip = Several images selected: a slider moves each by as much (exposure, tint: same difference; temperature: same ratio), a button (auto, preset) computes each one, black and white is copied
adjust-tab-base = Base
adjust-tab-style = Style
adjust-tab-mono = B&W
adjust-tab-values = Values
adjust-filter = Filter
adjust-mono-custom = Custom
adjust-mono-none = None (colour)
adjust-copy = Copy adjustments
adjust-copy-tip = To paste them on other images, even in another folder
adjust-paste = Paste adjustments
adjust-paste-tip = On this image (and the synced selection): exposure and balance matched to the copied image, style and black and white copied
adjust-harmonise = Harmonise the selection
adjust-harmonise-tip = Exposure and balance of the selected images matched to this image, style and black and white untouched
adjust-picked = Eyedropper: balance { $kelvin } K, tint { $tint }
adjust-folder-running = automatic adjustments of the folder in progress…
adjust-copied = adjustments of { $name } copied
adjust-paste-empty = nothing to paste: copy an image's adjustments first
adjust-missing = { $missing ->
    [one] one image without a thumbnail ready, left out
   *[other] { $missing } images without a thumbnail ready, left out
}
adjust-copy-all = Copy all
adjust-value-exposure = Total exposure
adjust-value-correction = Base
adjust-value-creative = Style
adjust-value-balance = Balance
adjust-value-shot = As shot
adjust-value-creative-balance = Style: balance
adjust-value-warmth-tint = warmth { $warmth }, tint { $tint }
adjust-value-mono = Black and white (R / G / B)
adjust-temperature = Temperature
adjust-creative-tint = Tint
adjust-contrast = Contrast
adjust-saturation = Saturation
adjust-value-contrast-saturation = Contrast / saturation
adjust-auto = Auto exposure
adjust-auto-exposure-tip = Brings the image's median luminance to mid grey ([adjust] auto_exposure_target); on a synced selection, each image from its own
adjust-wb-tip = White balance: as shot, auto (average of the whole image) or a preset; kelvins can also be typed in the value
adjust-wb-custom = Custom
adjust-wb-as-shot = As shot (camera)
adjust-wb-auto = Auto (whole image)
adjust-wb-daylight = Daylight ({ $kelvin } K)
adjust-wb-cloudy = Cloudy ({ $kelvin } K)
adjust-wb-shade = Shade ({ $kelvin } K)
adjust-wb-tungsten = Tungsten ({ $kelvin } K)
adjust-wb-fluorescent = Fluorescent ({ $kelvin } K)
adjust-wb-flash = Flash ({ $kelvin } K)
adjust-mono-normalise = Normalised
adjust-mono-normalise-tip = Mix brought back to 100 %: the brightness doesn't change when a slider moves
adjust-mono-total = total { $total } %
adjust-type-value = Click to type a value, drag to change it
adjust-ev-suffix = { " EV" }
adjust-eyedropper = Eyedropper
adjust-eyedropper-tip = Then, on the full-screen image: click a zone that should be grey, or draw a frame for an auto balance on that part of the image
adjust-mono-red = Red
adjust-mono-orange = Orange
adjust-mono-yellow = Yellow
adjust-mono-green = Green
adjust-mono-blue = Blue
adjust-red = Red
adjust-green = Green
adjust-blue = Blue
adjust-before = Before
adjust-before-tip = Show the images without their adjustments (toggle)
adjust-reset = Reset
adjust-reset-tip = Remove every adjustment (of the synced selection too)
adjust-developed = Image developed by another software: adjustments apply before the development.
adjust-write-failed = adjustments of { $name } not saved: { $error }
adjust-saving = Adjustments: { $done } / { $total }
adjust-busy = Adjustments being saved…
notes-saving = { $n ->
    [one] Ratings: 1 image being written
   *[other] Ratings: { $n } images being written
}
notes-busy = Ratings being written…
adjust-apply-none = select other images to apply these adjustments to them
adjust-apply-wait = thumbnail not ready yet, try again in a moment
adjust-applied = { $n ->
    [one] adjustments applied to 1 image
   *[other] adjustments applied to { $n } images
}
adjust-applied-missing = adjustments applied to { $n } images; { $missing } without a ready thumbnail, left out
log-title = Application log
log-search-hint = Search the log…
log-shown-errors = Errors
log-shown-warnings = Warnings and errors
log-shown-all = All
log-refresh = Refresh
log-inactive = Log inactive: no data folder.
log-empty = The log is empty.
log-no-match = No entry matches.
log-truncated = The { $n } most recent entries are shown: search to go further back.
log-entry-tip = Click to show or hide the detail
log-entry-copy-tip = Click for the Copy button
log-copy = Copy
log-copy-tip = Copy this entry and its detail
log-copy-all = Copy all
log-copy-all-tip = Copy the entries shown, with their detail
report-title = Report a problem
report-log-intro = The latest log entries will help understand the problem. They will be attached to the GitHub form.
report-log-privacy = Read them before sending: paths contain the names of your folders. Edit or delete anything you like.
report-log-empty = (nothing in the log)
report-with-log = Open the form with these lines
report-without-log = Without the log
mounting = Mounting "{ $name }"…
mounted = "{ $name }" mounted.
mount-failed = "{ $name }" could not be mounted: { $error }
folders-device-tip = Not mounted: click to mount it.
folders-server-tip = Remembered network share, not connected ({ $address }): click to connect.
folders-neighbour-tip = Server on the network ({ $address }): a click shows its shares, or connects.
folders-connect-tip = Type the address of a server (\\nas\photo, smb://nas/photo, ftp://nas…); the password is asked for if needed, and the server then stays under "Network".
connecting = Connecting to "{ $name }"…
connected = Connected to "{ $name }".
connect-failed = Could not connect to "{ $name }": { $error }
folder-opening-found = { $count ->
    [0] none yet
    [one] 1 found
   *[other] { $count } found
}
folder-opening-why = Slow folder (network, disk): its list is read in the background.
folder-opening-elapsed = Opening · { $seconds } s
folder-opening-list = Image list
folder-opening-notes = Ratings (stars, colours…)
folder-opening-data = Folder settings (stacks, sliders…)
stacks-waiting = Grouping stacks…
stacks-waiting-count = { $done } / { $total }
folder-open-cancelled = Opening "{ $name }" cancelled.
folder-from-index = "{ $name }": the list from the last visit, while the drive is read
folder-from-index-refused = Reading the folder: nothing is written until it is done
login-title = Connect to "{ $name }"
login-why = The server { $address } asks for an account.
login-refused = User name or password refused: check them and try again.
login-user = User
login-domain = Domain
login-domain-hint = WORKGROUP (most often)
login-password = Password
login-remember = Remember the password
login-connect = Connect
login-cancelled = Connection to "{ $name }" given up.
connected-not-saved = Connected to "{ $name }", but the password could not be remembered: { $error }
server-forgotten = Share "{ $name }" forgotten.
eject-failed = "{ $name }" not ejected: { $error }
disconnect-failed = "{ $name }" not disconnected: { $error }
cache-unavailable = cache unavailable: { $error }

## Comparison, full screen, status bar

rating-not-saved = rating not saved: { $error }
compare-needs-two = compare: select at least 2 images ({ $keys }, Shift+click), or stand on a stack or a developed photo
compare-around = comparing the { $max } images around the current one ([gui.compare] max); select some to choose
gpu-error-budget = not enough graphics memory ({ $error }): limit lowered to { $mb } MB for this session (setting: [gui.view] textures_mb)
resampled = Enlarged development
resampled-tip = This development was rendered at { $render } pixels; it is enlarged to the scale of the photo ({ $full }) to compare it at the same place. Its sharpness at this scale is therefore not that of the file: to judge it, look at the RAW render or the camera JPEG.
compare-no-full = Low-definition image (graphics memory full)
compare-no-full-tip = This image could not be loaded in full definition: the graphics memory is full ({ $mb } MB, [gui.view] textures_mb). It is shown enlarged from a smaller preview, so less sharp than the others.
textures-keep = Keep { $mb } MB
textures-keep-tip = Write this limit into the configuration ([gui.view] textures_mb): it will also apply at the next launches
textures-kept = graphics memory limit saved: { $mb } MB ([gui.view] textures_mb)
textures-over-budget = graphics memory full ({ $mb } MB, [gui.view] textures_mb): some images keep their preview instead of the 1:1
compare-limit-mark = Comparison limited to { $max } images
compare-limited = comparison limited to the first { $max } ([gui.compare] max)
view-info-selected = { " " }· selected
view-info-peaking = { " " }· sharpness
view-info-peaking-computing = { " " }· computing sharpness
view-info-sensor = { " " }({ $percent } % of the sensor)
view-info-resolution = { " · " }{ $width } × { $height }
view-info-preview-computing = { " " }· preview being computed
view-info-raw-pending = { " " }· RAW render in progress
view-info-full-computing = { " " }· computing 100 %
view-info-one-to-one-loading = { " " }· loading 1:1
view-hint-raw = <core.view.source>: render   <core.view.zoom>: 1:1   <core.view.histogram>: histogram   <core.view.clipping>: zones   <core.view.back>: grid
view-hint-flat = <core.view.zoom>: 1:1   <core.view.histogram>: histogram   <core.view.clipping>: zones   <core.view.back>: grid
status-no-folder = no folder
status-light = light
status-light-tip = Light mode, from { $root }: only thumbnails are computed in the background. An opened image gets its whole cache; "Compute all" on right-click for a folder or a selection.
status-light-some = partly light
status-light-some-tip = Light mode for the photos of these folders: only their thumbnails are computed in the background, an opened image gets its whole cache. The other photos keep their usual computations.
    { $folders }
status-images = { $n ->
    [one] { $n } image
   *[other] { $n } images
} ({ $raws } RAW{ $devs ->
    [0] { "" }
   *[other] , { $devs } dev.
}) · filter: { $filter }
status-selected = { $n } selected
status-visual-mode = { " " }· visual mode
progress-notes = ratings
progress-dates = shooting dates
progress-thumbnails = thumbnails
progress-embedded = camera render
progress-previews = previews
progress-histograms = histograms
status-key-problems = { $n ->
    [one] shortcuts: { $n } problem
   *[other] shortcuts: { $n } problems
}
status-invalid-config = invalid configuration: default settings
status-data-shared = data shared with another tri
instance-config = Configuration: { $path }
instance-data = Data: { $path }
instance-cache = Cache: { $path }
status-show-offload = Show the offload
tasks-global = { $n ->
        [one] 1 task running
       *[other] { $n } tasks running
    } · { $percent } %
tasks-unfold = Click: show the details
tasks-fold = Click: fold the details
status-retry-eject = Retry ejecting
status-dismiss = dismiss
status-open-session = Open the session "{ $name }"

## Dialogs, rating bar, filters, help

close = Close
close-tip = Close
histogram-scale-ev = in EV
histogram-scale-linear = linear
histogram-scale-tip = Scale { $current }; click or { $keys }: { $other }
or-escape = or Esc
grid-fit = All thumbnails on screen
grid-fit-back = A second click: the size before
grid-size = Thumbnail size
files-with-pairs = With the other file of the RAW+JPEG pair
files-with-pairs-tip = Untick to act only on the chosen images (e.g. delete the JPEGs and keep the RAWs)
help-copy-version = Copy the version and system (for a report)
help-version-copied = Version and system copied
help-report = Report a problem
help-log = Log
help-report-tip = Opens the GitHub form, prefilled with the version, the system and the latest log lines (to read first)
update-tip = Asks the project's Releases page (nothing is sent without this click)
update-title = Update
update-checking = Checking…
update-latest = You have the latest version ({ $version }).
update-available = Version { $version } available (you have { $current }).
update-open-page = Open the download page
download-nightly = Download the nightly build
download-nightly-tip = The nightly build: today's state, with the latest fixes and features, tested automatically but not published yet. To try what just arrived.
download-release = { $stage ->
    [alpha] Download the latest alpha
    [beta] Download the latest beta
   *[other] Download the latest version
}
download-release-tip = { $stage ->
    [alpha] The latest published alpha: a numbered version, with its notes, steadier than the nightly build but less recent.
    [beta] The latest published beta: a numbered version, with its notes, steadier than the nightly build but less recent.
   *[other] The latest published version, with its notes: steadier than the nightly build, but less recent.
}
download-searching = Looking for the package to download…
download-started = Downloading in the browser: { $name }
download-page = No package for this system: page of version { $version } opened
download-title = Download tri { $version }
download-choose = Several packages for this system:
download = Download
download-format = { $format ->
    [appimage] A single file to run, no installation, for every distribution
    [deb] Debian, Ubuntu, Linux Mint package: installed by the system
    [targz] Archive with its install script (install.sh)
    [msi] Windows installer
    [zip] Archive to unpack, no installation
    [dmg] Disk image: drag tri into Applications
   *[other] Package for this system
}
rating-bar-title = Rating
filter-bar-title = Filter
rating-bar-applies = acts on the { $n } selected images
filter-stack-none = { $keys }: stand on a stack (stacks on)
stack-enter-cover = Entering a stack: its cover
stack-enter-first = Entering a stack: its first photo
filter-restart-on = After a filter change: the first image
filter-restart-off = After a filter change: stay on the image
filter-lock-on = Filters locked: a rating changed, the best rated and the best colour follow
filter-lock-off = Filters unlocked: a rating changed drops the best rated and the best colour
filter-dropped = Filter removed: { $filters }
filter-dropped-stars-top = best rated (the stars stay)
filter-dropped-colors-top = best colour (the colour stays)
stack-enter-needs-stacks = { $now } (in full screen, stacks on: { $keys })
filter-summary-stack = stack of { $n }
filter-summary-stars = { $n ->
    [5] 5 stars
    [one] { $n } star and more
   *[other] { $n } stars and more
}
filter-summary-stars-exactly = { $n ->
    [one] exactly { $n } star
   *[other] exactly { $n } stars
}
filter-summary-stars-at-most = { $n ->
    [one] { $n } star or fewer
   *[other] { $n } stars or fewer
}
stars-op-at-least = Star filter: at least
stars-op-exactly = Star filter: exactly
stars-op-at-most = Star filter: at most
filter-summary-or = { " or " }
filter-summary-and = { " and " }
filter-colors-any-tip = One of the chosen colours (or)
filter-colors-all-tip = All the chosen colours (and)
filter-stars-top-folder = The best rated of each folder
filter-color-top-folder = The highest colour of each folder
filter-top-off = The best rated: off
filter-top-all = The best rated of everything (click: of each folder)
filter-top-all-one = The best rated (click: no filter)
filter-top-folder = The best rated of each folder (click: no filter)
filter-all = all
filter-flat = JPEG…
filter-bar-flat = JPEG…
filter-bar-raw-tip = RAW: shown (on) or hidden
filter-bar-flat-tip = JPEG and other images (TIFF, PNG, HEIC…): shown (on) or hidden
filter-bar-clear = Clear
filter-bar-count = { $shown }/{ $n }
badge-over = { $percent } % of pixels clipped (blown); click: large histogram
badge-under = { $percent } % of pixels crushed; click: large histogram
badge-versions = { $n ->
    [one] 1 version; click: see it (versions comparison)
   *[other] { $n } versions; click: see them side by side (compare, export, edit)
}
badge-version-shown = Shown: “{ $name }”, on the render it was made on
help-title = Shortcuts
help-search-hint = Search (e.g. "fpn", "star 3")…
help-commands = Command line
help-commands-group = Command line: { $theme }
help-fields = Template fields (batch rename, export folders and names)
help-topic-commands = Command line
help-topic-fields = Template fields
help-edit-keys = Edit…
help-edit-keys-tip = Change this shortcut in the settings (Shortcuts page)
help-fields-keywords = template field variable placeholder gabarit rename renaming export folder name
help-command-copy = Copy the command
help-command-example = Show an example to copy
help-command-copied = Command copied to the clipboard
help-no-match = No matching action.
empty-folder-gone = The folder "{ $name }" is no longer there (drive unplugged?)
empty-folder-gone-back = It will open again by itself when the drive is back.
empty-no-folder = Choose a folder in the left panel ({ $keys } shows it).
empty-folder = No image in this folder.
filter-toast = { $n ->
    [one] 1 image
   *[other] { $n } images
}
filter-toast-none = No images
filter-count-title = Filters
filter-count-of = { $n ->
    [one] photo
   *[other] photos
} out of { $total }
filter-count-none = No filter
develop-toast-by = { $n ->
    [one] 1 changed development to redo
   *[other] { $n } changed developments to redo
}: { $engines } ({ $done }/{ $n })
develop-toast-done-by = { $n ->
    [one] 1 development redone
   *[other] { $n } developments redone
}: { $engines }
develop-toast = { $n ->
    [one] 1 changed development to redo ({ $done }/1)
   *[other] { $n } changed developments to redo ({ $done }/{ $n })
}
develop-toast-done = { $n ->
    [one] 1 development redone
   *[other] { $n } developments redone
}
empty-filtered = No image for these filters (<core.filter.clear> to clear them).
color-red = red
color-yellow = yellow
color-green = green
color-blue = blue
color-purple = purple

## Flag filters

flag-filter-accepted = picked
flag-filter-not-rejected = without rejected
flag-filter-rejected = rejected

## Rename, trash

rename-title = Rename "{ $name }"
rename-becomes = { $from } becomes { $to }
rename-copied = { $from } copied as { $to } (shared with the pair)
rename-button = Rename
batch-rename-title = Rename { $n } photos
batch-rename-template = Template
batch-rename-start = First number
batch-rename-fields = Fields:
batch-rename-field = { $field ->
    [date] Capture date (2026-11-14)
    [time] Capture time (153012)
    [name] Original name, without extension
    [n] Counter, in grid order; { "{" }n:3{ "}" } = 001
    [folder] Folder name, without its leading date
   *[camera] Camera model
}
batch-rename-reading = Reading dates and cameras…
batch-rename-row = { $from } becomes { $to }
batch-rename-others = { $n ->
    [one] and 1 more file that follows (pair, sidecar)
   *[other] and { $n } more files that follow (pairs, sidecars)
}
export-title = { $n ->
    [one] Export 1 image
   *[other] Export { $n } images
}
export-title-version = Export the "{ $name }" version
export-contents-developed = { $n ->
    [one] 1 RAW, developed by { $engine }
   *[other] { $n } RAW, developed by { $engine }
}
export-contents-libraw = { $n ->
    [one] 1 RAW, basic rendering (LibRaw)
   *[other] { $n } RAW, basic rendering (LibRaw)
}
export-contents-embedded = { $n ->
    [one] the camera render of 1 RAW
   *[other] the camera render of { $n } RAW
}
export-contents-developments = { $n ->
    [one] 1 development
   *[other] { $n } developments
}
export-contents-flat = { $n ->
    [one] 1 already developed image
   *[other] { $n } already developed images
}
export-contents-paired = { $n ->
    [one] 1 camera JPEG (pair, suffixed name)
   *[other] { $n } camera JPEGs (pairs, suffixed names)
}
export-contents-tiles = one file per tile ({ $n } per image, numbered _1, _2…)
export-profile = Export preset
export-profile-tip = Up / down arrows: change the preset without opening the list
export-destination = Folder
export-folder-tip = A template: { "{" }source{ "}" } (each image's folder), ~/… or /…, and { "{" }date{ "}" } { "{" }time{ "}" } { "{" }name{ "}" } { "{" }folder{ "}" } { "{" }camera{ "}" }. Example: ~/Images/Export/{ "{" }date{ "}" }_{ "{" }folder{ "}" }
export-name = File names
export-name-tip = A template, without extension: {"{"}name{"}"} (the image's name), {"{"}date{"}"}, {"{"}time{"}"}, {"{"}folder{"}"}, {"{"}camera{"}"}, {"{"}n{"}"} (rank in the export; {"{"}n:3{"}"} = 001). Version, tile and pair JPEG are appended after. Remembered for this preset.
export-no-developer = No development software found: base render by LibRaw.
export-rapidraw-srgb = { $engine } renders in sRGB: the “{ $color }” space is converted from sRGB.
export-passthrough = Without recompression
export-metadata = Metadata
export-metadata-keep = As they are
export-metadata-keep-tip = Those the render writes (camera, settings, date…), nothing added
export-metadata-set-tip = This set of creation metadata added to each file (author, copyright…)
export-metadata-strip = Remove all metadata
export-metadata-strip-tip = No camera, date, GPS or author: only the image, its colour profile and its orientation, without recompression
export-passthrough-tip = Original JPEG copied as is, camera render written as is (orientation in the EXIF). An image to shrink (preset size) is re-encoded.
export-versions = { $n ->
    [one] Export the version
   *[other] Export the { $n } versions
}
export-versions-tip = The versions instead of the whole images. Each version goes with its own export preset, folder and file name; a version without a preset takes the one chosen here. Images without a version are left out.
export-versions-forced = This preset for every version
export-versions-forced-tip = The preset, folder and name chosen here replace those of each version.
export-versions-original = The whole images too
export-versions-original-tip = Besides the versions, each whole image, with the preset, folder and name chosen here.
export-contents-whole = { $n ->
    [one] the whole image
   *[other] the { $n } whole images
}
export-contents-versions = { $n ->
    [one] 1 version
   *[other] { $n } versions
} ({ $images ->
    [one] 1 image
   *[other] { $images } images
})
export-button = Export
export-profile-edit = Editing
export-profile-asis = JPEG as is
export-profile-web = Web
export-profile-share = Sharing
export-format-jpeg = JPEG { $quality }%
export-format-heic = HEIC { $quality }%
export-format-tiff = TIFF { $bits }-bit
export-format-png = PNG { $bits }-bit
export-color-image = original color space
export-color-linear = { $name } (linear)
export-sharpen-screen = screen sharpening
export-sharpen-print = print sharpening
export-sharpen = Output sharpening
export-sharpen-tip = Unchecked: nothing in this export is sharpened, versions included. Useful when output sharpening is already done in the development software.
export-size-full = full resolution
export-size-max = { $side } px max
export-queued = Export “{ $profile }” waiting ({ $total ->
    [one] 1 image
   *[other] { $total } images
})
export-queued-cancel = Remove from the queue
export-queued-notice = { $n ->
    [one] Export queued: it starts when the current one ends.
   *[other] Export queued ({ $n } waiting): it starts when the previous ones end.
}
export-done = { $n ->
    [one] 1 image exported to { $dest }
   *[other] { $n } images exported to { $dest }
}
export-done-passthrough = { " " }({ $n } without recompression)
export-partial = { $n } exported, { $failed } failed (unreadable by Darktable?), to { $dest }
export-cancelled = Export stopped (files already written are kept).
export-toast-done = { $n ->
    [one] 1 image exported
   *[other] { $n } images exported
}
export-toast-partial = { $n } exported, { $failed } failed
export-toast-open-folder = Open the folder
export-toast-report = Show the report
export-toast-close = Close
export-progress = Export “{ $profile }” { $done }/{ $total }
export-cancel = Stop the export
export-report-title = Export report
export-report-empty = No export yet.
export-report-version = version "{ $name }"
export-report-summary = { $total ->
    [one] { $written } file from 1 image
   *[other] { $written } files from { $total } images
}
export-report-passthrough = ({ $n } without recompression)
export-report-now = just now
export-report-minutes = { $n } min ago
export-report-hours = { $n } h ago
export-report-days = { $n ->
    [one] 1 day ago
   *[other] { $n } days ago
}
export-report-months = { $n ->
    [one] 1 month ago
   *[other] { $n } months ago
}
export-report-years = { $n ->
    [one] 1 year ago
   *[other] { $n } years ago
}
export-report-files = { $n ->
    [one] 1 file
   *[other] { $n } files
}
export-report-errors = { $n ->
    [one] 1 failure
   *[other] { $n } failures
}
export-report-clear = Clear the list
export-report-open = Export report
rename-failed = cannot rename: { $error }
transfer-title = { $n ->
    [one] { $n } image to…
   *[other] { $n } images to…
}
transfer-files = { $n ->
    [one] { $n } file (XMP sidecars included)
   *[other] { $n } files (XMP sidecars included)
}
transfer-shared = { $name } is shared with an image that stays: copied
transfer-create = the folder will be created
transfer-copy = Copy
transfer-move = Move
transfer-confirm = Confirm
transfer-hint = Tab: complete
transfer-bring-cache = Bring the cache along
transfer-bring-cache-tip = Thumbnails, previews and analyses follow the folder: nothing to compute again
transfer-carry-cache = Bring the previews already computed
transfer-carry-cache-tip = Thumbnails, previews and analyses follow the images: nothing to compute again (a developed render only if its sidecar follows)
transfer-cache-dropped = Thumbnails, previews and analyses will be computed again at the new place.
transfer-cache-computer = It stays in this computer's cache: other computers will not see it.
transfer-cache-kept = It joins the cache kept with the photos in "{ $place }".
transfer-cache-with-folder = It was kept with the photos: it stays so, in the moved folder ("Keep tri's data in this folder" turned on), and follows it on other computers.
transfer-progress = { $done } / { $total } files
transfer-background = Continue in the background
transfer-status = copying to "{ $name }" { $done }/{ $total }
transfer-done = Copy / move done
status-show-transfer = Show the copy
transfer-failed = copy / move failed: { $error }
transfer-folder-title = Folder "{ $name }" to…
drag-images = { $n } images
drag-move = move (⌥: copy)
drag-move-ctrl = move (Ctrl: copy)
drag-copy = copy
groups-title = Grouping of similar images
groups-enabled = Group into stacks
groups-threshold = Strictness (middle: computed from the folder)
groups-threshold-tip = To the right: only bursts; to the left: larger stacks.
groups-threshold-value = Threshold: { $threshold } (folder centre: { $centre })
groups-curve = Slider progression
groups-curve-tip = How the strictness moves. To the left, each pixel removes the same share of the stacks (more and more pixels for one stack less); above 1, the start from the middle is gentler, and the right faster. Fully to the left, everything is grouped.
groups-pauses = Weight of pauses
groups-pauses-less = content only
groups-pauses-more = pauses
groups-pauses-tip = A pause longer than the pace moves two images apart. To the left, in the studio: the content comes first; to the right, in street photography: a pause means another place.
groups-gap = Maximum time gap
groups-gap-tip = Two images taken further apart are only grouped fully to the left (0: no limit).
groups-summary = { $images } images: { $stacks } stacks, { $groups } groups in all
groups-computing = signatures: { $done } / { $total }
groups-default = Back to the middle
history-title = History of changes
history-start = State at launch
history-empty = No changes in this session.
history-undo = Undo
history-redo = Redo
history-undone = Undone: { $label }
history-redone = Redone: { $label }
history-refused = refused: { $error }
focus-folders = keyboard: folders (Esc: images)
focus-metadata = keyboard: metadata (Esc: images)
metadata-copied = { $label } copied to the clipboard
metadata-copied-lines = { $n } lines copied to the clipboard
metadata-menu-copy = Copy the value
metadata-menu-copy-selection = Copy the selection ({ $n } rows)
metadata-menu-copy-all = Copy everything
metadata-select-all = Select all
metadata-copy-line = { $label }: { $value }
folders-not-removable = "{ $name }" is not a removable drive
offload-source = Card:
folders-no-removable = no removable drive to offload
settings-title = Settings
settings-search-hint = Search a setting (name, section, description)…
settings-file = file: { $path }
settings-bold = (bold: set in this file)
settings-in-file = Set in your configuration file: "default" removes it.
settings-save-failed = cannot save { $path }: { $error }
settings-keys-doc = Shortcuts of each action: the chosen set's ([gui] profile), or those written here, which replace them for that action (in bold). Click a shortcut to remove it; “record…” adds the next key (or sequence) typed; the field takes a written shortcut (“Shift+P”, “g g”, “°”). Conflicts are reported.
loupe-key-unknown = unknown loupe key: “{ $key }”
loupe-key-taken = Loupe key “{ $key }” refused: it is already used by an action (change one or the other: [gui.zoom] loupe_key, [keys])
settings-keys-none = no shortcut
settings-keys-remove = Remove “{ $keys }”
settings-keys-record = record…
settings-keys-record-tip = Type the shortcut (a sequence: one key after the other, Escape included); it is added once the sequence delay passes with no new key ([gui] key_sequence_timeout_ms).
settings-keys-recording = type the shortcut… { $keys }
settings-keys-probe = Which action?
settings-keys-probe-tip = Type a shortcut (a key or a sequence): nothing runs, the list shows the actions that use it or start with it (g k from the images).
settings-keys-probing = type the shortcut to look up… { $keys }
settings-keys-probed = { $keys }: { $n ->
    [one] one action
   *[other] { $n } actions
}
settings-keys-probed-free = { $keys }: free, no action
settings-keys-probe-all = Show all
settings-leader-default = { $key }, by default
settings-keys-scope-note = While this window has the keyboard, its keys come before those of the images.
settings-keys-windows = Windows and tools
settings-keys-others = Other shortcuts, by theme
settings-keys-family-colours = Colours in large
settings-keys-family-histogram = Large histogram
settings-keys-family-version = Version (crop)
settings-keys-family-folders = Folders panel
settings-keys-family-metadata = Right panel (metadata)
settings-keys-family-filters = Filters
settings-keys-family-zoom = Zoom and zoomed image
settings-keys-family-render = Shown render
settings-keys-family-adjust = Viewing adjustments
settings-keys-family-offload = Offload gallery
settings-keys-family-eyedropper = Armed eyedropper
settings-keys-type-hint = or type: g g
settings-keys-default = Back to the chosen set's shortcuts
settings-reset = default
settings-color-order-sorted = Sort
settings-color-order-available = Available
settings-color-sources-none = No colour field handled ([xmp.fields])
settings-fields-head-managed = Handled
settings-fields-head-programs = Programs
settings-fields-head-fields = XMP fields
settings-fields-head-for = For
settings-fields-label = Lightroom, XnView, Windows…
settings-fields-darktable = darktable
settings-fields-digikam = digiKam
settings-fields-lightroom = Lightroom Classic
settings-fields-all = All programs
settings-fields-for-color = colour
settings-fields-for-colors = colours
settings-fields-for-color-flag = colour, accepted / rejected
settings-fields-for-flag = accepted / rejected
settings-fields-for-stars = stars, rejected
settings-color-source-darktable = darktable
settings-color-source-label = Lightroom, Capture One, XnView…
settings-color-source-digikam = digiKam
settings-color-source-digikam-hint = digiKam:ColorLabel
settings-color-source-label-hint = xmp:Label
settings-color-source-darktable-hint-several = darktable:colorlabels, always read first
settings-color-source-darktable-hint = darktable:colorlabels, if it holds a single colour
settings-default = default value: { $value }
settings-restart = on next launch
settings-section-restart = Engine settings: applied on next launch.
category-general = General
category-import = Import and files
category-sort = Sort and rate
category-display = Display
category-develop = Develop and export
category-advanced = Advanced
settings-no-path = unknown configuration file location (--config FILE)
settings-section-preview = Previews
settings-section-render = RAW rendering
settings-section-cache = Cache
cache-row-thumbnails = Thumbnails
cache-row-thumbnails-tip = Grid thumbnails: quickly recomputed (embedded previews)
cache-row-embedded = Camera previews
cache-row-embedded-tip = Camera JPEGs reduced to the screen size, shown in full screen
cache-row-standard = RAW previews
cache-row-standard-tip = RAW renders and flat images at the screen size
cache-row-full = 1:1
cache-row-full-tip = 100 % zooms: camera JPEG at its size and full RAW renders; the biggest, recomputed on demand
cache-row-developed = Developed
cache-row-developed-tip = Renders by darktable, RawTherapee, ART and RapidRAW; to clear after an update of one of them
cache-row-analysis = Analyses
cache-row-analysis-tip = Histograms, sharpness and stack fingerprints: small, but slow to recompute
cache-total = Total
cache-clear = Clear
cache-clear-all = Clear all
cache-clear-confirm = Clear
cache-clear-cancel = Cancel
cache-purge-ask = Clean up…
cache-purge = Clean up
cache-purge-tip = Clean-up according to the Clean-up section [purge]: offload history, cache of folders that are gone or not opened for a long time, sorting data of gone folders. What would go is shown first.
cache-purging = Cleaning up…
cache-purge-nothing = Nothing to clean up.
cache-purge-would = Would go: { $history } offload history entries (archived), { $size } of cache, the sorting data of { $folders } gone folders.
cache-purge-done = Cleaned up: { $history } offload history entries archived, { $size } of cache freed, the sorting data of { $folders } gone folders deleted.
settings-section-purge = Clean-up
settings-choice-purge-offload-history-1w = 1 week
settings-choice-purge-offload-history-1m = 1 month
settings-choice-purge-offload-history-3m = 3 months
settings-choice-purge-offload-history-1y = 1 year
settings-choice-purge-offload-history-3y = 3 years
settings-choice-purge-offload-history-never = Always
settings-choice-purge-cache-unused-1w = 1 week
settings-choice-purge-cache-unused-1m = 1 month
settings-choice-purge-cache-unused-3m = 3 months
settings-choice-purge-cache-unused-1y = 1 year
settings-choice-purge-cache-unused-3y = 3 years
settings-choice-purge-cache-unused-never = Never
cache-clearing = Clearing…
cache-freed = { $size } freed
cache-clear-failed = Could not clear: { $error }
cache-general-only = The general cache: the one kept with the photos (.tri/cache) follows its folder.
cache-size-kb = { $n } KB
cache-size-mb = { $n } MB
cache-size-gb = { $n } GB
settings-section-scheduler = Background work
settings-section-analysis = Folder analyses
settings-analysis-removed = Analysis removed: its settings are hidden. To bring it back:
settings-choice-analysis-exposure-background = In the background
settings-choice-analysis-exposure-on-demand = On demand
settings-choice-analysis-exposure-off = Removed
settings-choice-analysis-sharpness-background = In the background
settings-choice-analysis-sharpness-on-demand = On demand
settings-choice-analysis-sharpness-off = Removed
settings-choice-analysis-stacks-background = In the background
settings-choice-analysis-stacks-on-demand = On demand
settings-choice-analysis-stacks-off = Removed
settings-choice-analysis-colours-background = In the background
settings-choice-analysis-colours-on-demand = On demand
settings-choice-analysis-colours-off = Removed
settings-section-xmp = Ratings (XMP)
settings-choice-xmp-sidecar-darktable = Darktable
settings-choice-xmp-sidecar-darktable-hint = IMAGE.RAF.xmp
settings-choice-xmp-sidecar-adobe = Adobe
settings-choice-xmp-sidecar-adobe-hint = IMAGE.xmp
settings-choice-xmp-sidecar-both = Both
settings-choice-files-group-pairs-ask = Ask
settings-choice-files-group-pairs-separate = Separate
settings-choice-files-group-pairs-grouped = Grouped
settings-section-xmp-fields = Ratings: fields handled per program
settings-section-sidecars = Software sidecars (missing)
settings-section-sidecars-rapidraw = RapidRAW sidecars (ratings)
settings-section-sidecars-rawtherapee = RawTherapee sidecars (ratings)
settings-section-sidecars-art = ART sidecars (ratings)
settings-section-sidecars-greycard = Greycard sidecars (ratings)
settings-section-keys = Shortcuts
settings-section-develop = Development software
settings-found-none = No supported development software was found ({ $list }).
settings-developer-auto = Auto
settings-developer-manual = Manual
settings-developer-off = Disabled
settings-developer-auto-tip = Found here.
settings-developer-not-found = Not found.
settings-developer-disabled = { $name } disabled
settings-developer-browse = Browse…
settings-developer-missing = File not found.
settings-section-export-profile-user = Export preset “{ $id }”
settings-section-versions-preset-user = Version preset “{ $id }”
settings-section-export-profiles = Export presets
settings-section-versions = Versions
settings-section-versions-presets = Version presets
settings-member-new = New…
settings-member-name = Name:
settings-member-create = Create
settings-member-create-tip = Copy of the one shown, under this name
settings-member-rename = Rename…
settings-member-rename-ok = Rename
settings-member-rename-tip = New name for the one shown
settings-member-taken = This name is already taken
settings-member-delete = Delete
settings-member-builtin = Provided with tri: editable, not deletable
settings-profile-none = None
settings-section-versions-presets-story = Version preset “Story”
settings-section-versions-presets-post = Version preset “Post”
settings-section-versions-presets-carousel = Version preset “Carousel”
settings-section-export = Export
settings-section-export-sharpening = Output sharpening
settings-section-export-profiles-edit = Export preset “Editing”
settings-section-export-profiles-asis = Export preset “JPEG as is”
settings-section-export-profiles-web = Export preset “Web”
settings-section-export-profiles-share = Export preset “Sharing”
settings-section-watch = Folder watching
settings-section-sync = Ratings synchronisation
settings-section-light = Light mode
settings-section-sort = Sorting
settings-section-update = Updates
settings-section-places = Places
settings-section-exposure = Exposure
settings-section-offload = Card offload
settings-section-remote = Local copy of a server
settings-section-neighbourhood = Network neighbourhood
settings-section-files = Files
settings-section-sharpness = Sharpness
settings-section-similarity = Grouping
settings-section-colours = Colours
settings-section-index = Search index
settings-section-i18n = Language
settings-section-data = Data
settings-section-log = Application log
settings-section-adjust = Viewing adjustments
settings-section-gui = Interface
settings-section-gui-grid = Grid
settings-section-gui-view = Full screen
settings-section-gui-zoom = Zoom and loupe
settings-section-gui-dialogs = Dialogs
settings-section-gui-compare = Compare
settings-section-gui-colour_search = Colour search
settings-section-gui-colours_view = Colours in large
settings-section-gui-position = Position mark
settings-section-gui-position_bar = Position bar
settings-choice-gui-position-bar-shape-segmented = One bar, split by stack
settings-choice-gui-position-bar-shape-split = Three bars
settings-choice-gui-position-bar-place-overlay = On the image
settings-choice-gui-position-bar-place-panel = Right panel
settings-section-gui-notes = Notes on the image
settings-section-gui-end = End of the stack or of the list
end-stack-first = Start of the stack
end-stack-last = End of the stack
end-list-first = Start of the selection
end-list-last = End of the selection
position-photo = Photo { $n } / { $total }
position-stack = Stack { $n } / { $total }
position-in-stack = { $n } / { $total }
position-development = Dev. { $n } / { $total }
settings-section-gui-crop = Versions (editing)
settings-section-gui-folders = Folder panel
settings-section-gui-histogram = Histogram
settings-section-gui-sharpness = Sharpness map
settings-section-gui-metadata = Metadata panel
settings-section-gui-colors = Colours
delete-to-trash = Move to trash
delete-permanently = Delete permanently
delete-trash-question = { $n ->
    [one] Move { $n } file to trash?
   *[other] Move { $n } files to trash?
}
delete-permanently-question = { $n ->
    [one] Delete { $n } file permanently?
   *[other] Delete { $n } files permanently?
}
delete-kept-shared = { $name } kept (shared with the pair)
delete-irreversible = Cannot be undone.
delete-failed = cannot delete: { $error }
delete-developments = Remove
delete-developments-question = { $n ->
    [one] Remove the development from its XMP?
   *[other] Remove { $n } developments from their XMP?
}
delete-stripped = { $name }: darktable history removed, notes kept
folder-new-title = New folder in "{ $name }"
folder-new-button = Create
folder-rename-title = Rename the folder "{ $name }"
folder-delete-trash = Move the folder "{ $name }" to the trash?
folders-delete-trash = Move { $n } folders to the trash?
folders-delete-permanently = Delete { $n } folders permanently?
folders-more = … and { $n } more
transfer-folders-title = { $n } folders to…
folder-delete-permanently = Permanently delete the folder "{ $name }"?
folder-contents = { $files ->
    [0] Empty folder
    [one] 1 file
   *[other] { $files } files
}{ $dirs ->
    [0] {""}
    [one] , 1 subfolder
   *[other] , { $dirs } subfolders
}, everything included.
folder-failed = { $error }
folders-place-root = "{ $name }" is a place: it cannot be renamed, moved or deleted
folder-menu-new = New…
folder-menu-rename = Rename…
folder-menu-move = Move to…
folder-menu-copy = Copy to…
folder-menu-delete = Delete…
folder-menu-offload = Offload the card…
folder-menu-eject = Eject
folder-menu-mount = Mount
folder-menu-connect = Connect
folder-menu-forget = Forget this share
folder-menu-offload-here = Offload a card here…
folder-menu-cache-folder = tri's data in this folder
folder-menu-cache-disk = tri's data on this drive
folder-menu-cache-clear-folder = Clear the cache of this folder…
folder-menu-cache-clear-disk = Clear the cache of this drive…
folder-menu-cache-clear-tip = Delete every thumbnail, preview and analysis kept with these photos (.tri/cache); they are recomputed on demand. tri's other data (filters, sliders, stack covers…) stay
folder-menu-reset-folder = Reset this folder…
folder-menu-reset-disk = Reset this drive…
reset-title = Reset “{ $name }”
reset-cache = Cache
reset-cache-detail = thumbnails, previews, analyses ({ $size }); they are recomputed
reset-data = tri's data
reset-data-detail = filters and sort, sliders, stack covers, preferred developments ({ $n } files)
reset-notes = Ratings
reset-notes-detail = stars, colours, flags of { $n } photos, reset in the sidecars without touching anything else
reset-notes-conflicts = { $n } photos with conflicting ratings will be left alone
reset-notes-note = Lightroom keeps ratings in its catalogue (“Read Metadata from File”); darktable re-reads modified XMP at start-up only with its option.
reset-versions = Versions
reset-versions-detail = { $n } versions on { $photos } photos
reset-subfolders = Subfolders included
reset-measuring = Measuring…
reset-no-undo = Cache and tri's data cannot be undone; ratings and versions can.
reset-confirm = Reset
reset-running = Resetting “{ $name }”…
reset-done = “{ $name }” reset
reset-skipped = { $n } images left alone (conflict or unreadable sidecar)
folder-menu-cache-tip = The cache (thumbnails, previews, analyses) and tri's data (filters and sort, sliders, stack covers…) of the photos of this folder, subfolders included, stored in .tri: they travel with it, found again on another computer. Ratings are always in the XMP sidecars
cache-kept-here = tri's data kept in { $place }
cache-released = tri's data removed from { $place }
cache-kept-failed = tri's data kept on this computer: { $error }
cache-move-failed = Cannot move tri's data: { $error }
watch-reloaded = { $count ->
    [one] One image added, removed or changed elsewhere: folder reloaded
   *[other] { $count } images added, removed or changed elsewhere: folder reloaded
}
watch-notes = { $count ->
    [one] Notes of one image changed elsewhere: reloaded
   *[other] Notes of { $count } images changed elsewhere: reloaded
}
folder-menu-favorite = Favourite
folder-menu-watch = Watch this folder
folders-watched = Watched: walked in the background for "All photos"
folders-watch-added = "{ $name }" is watched
folders-watch-removed = "{ $name }" is no longer watched
folder-menu-light = Light mode
folders-light = Light mode: only thumbnails are computed in the background, subfolders included
folders-light-except = Out of light mode, subfolders included
folders-light-on = "{ $name }" is in light mode
folders-light-off = "{ $name }" is no longer in light mode
folder-menu-offline = Available offline
folder-menu-offline-tip = Its thumbnails and previews stay in the cache: it can be browsed while its drive is away
folders-offline = Available offline, subfolders included
folders-offline-on = "{ $name }" is available offline
folders-offline-off = "{ $name }" is no longer available offline
folders-offline-away = Offline: its drive is away. Photos, notes and previews from the last visit
offline-refused = Offline: not possible while its drive is away
offline-label = offline
offline-return-title = Offline changes
offline-return-text = { $n ->
    [one] One photo of "{ $name }" was changed offline (ratings, versions).
   *[other] { $n } photos of "{ $name }" were changed offline (ratings, versions).
}
offline-return-conflicts = { $n ->
    [one] One was also changed elsewhere: click the value to keep (otherwise, the disk's stays).
   *[other] { $n } were also changed elsewhere: click the value to keep (otherwise, the disk's stays).
}
offline-return-col-offline = Offline
offline-return-col-disk = On the disk
offline-return-col-result = Written
offline-return-versions = { $n ->
    [0] no version
    [one] one version
   *[other] { $n } versions
}
offline-return-apply = Apply
offline-return-drop = Drop
offline-return-drop-confirm = Drop these changes
offline-return-later = Later
offline-return-written = { $n ->
    [one] One photo changed offline written
   *[other] { $n } photos changed offline written
}
offline-return-failed = Offline changes: { $n } not written ({ $error })
offline-notes-saved = Offline: rated, written when the drive comes back
roots-walking = Watching: { $name } ({ $n } folders)
roots-found = Watched folders: { $folders } folders recognised, { $photos } photos found again
folder-menu-favorite-name = Name the favourite…
favorite-name-title = Name of the favourite "{ $name }"
favorite-name-button = Name
favorite-named = Favourite named "{ $name }"
favorite-not-favorite = "{ $name }" is not a favourite (m to add it)
folders-favorite = Favourite
folders-favorite-added = "{ $name }" added to favourites
folders-favorite-removed = "{ $name }" removed from favourites
folders-favorite-error = Favourites not saved: { $error }

## What is shown

shown-thumbnail = Thumbnail (preview being computed)
shown-embedded = Camera render
shown-raw = RAW render
shown-raw-full = RAW render · 100 %
shown-embedded-full = Camera render · 1:1
shown-image-full = Image · 100 %
shown-exposure = Exposure analysis
shown-developed = Developed in { $engine }
view-info-developed-pending = { " · " }development in progress…
action-core-develop-render = Develop the shown image (in the software of its development)
action-plugin-darktable-develop = Develop in Darktable (the shown image)
action-plugin-rapidraw-develop = Develop in RapidRAW (the shown image)
action-plugin-darktable-open_folder = Folders: open the pointed folder in Darktable
action-plugin-rapidraw-open_folder = Folders: open the pointed folder in RapidRAW
action-plugin-rawtherapee-develop = Develop in RawTherapee (the shown image)
action-plugin-art-develop = Develop in ART (the shown image)
action-plugin-greycard-develop = Develop in Greycard (the shown image)
action-plugin-darktable-redevelop = Redevelop in Darktable (the shown image, even when already rendered)
action-plugin-rapidraw-redevelop = Redevelop in RapidRAW (the shown image, even when already rendered)
action-plugin-rawtherapee-redevelop = Redevelop in RawTherapee (the shown image, even when already rendered)
action-plugin-art-redevelop = Redevelop in ART (the shown image, even when already rendered)
action-plugin-greycard-redevelop = Redevelop in Greycard (the shown image, even when already rendered)
action-plugin-rawtherapee-open_folder = Folders: open the pointed folder in RawTherapee
action-plugin-art-open_folder = Folders: open the pointed folder in ART
action-plugin-greycard-open_folder = Folders: open the pointed folder in Greycard
action-core-develop-folder = Develop the whole folder in the background (each image in the software of its development)
action-core-develop-redevelop_folder = Redevelop the whole folder in the background
kw-core-develop-redevelop-folder = redevelop redo renders folder cache all
folder-menu-develop = Develop all…
folder-menu-redevelop = Redevelop all…
action-core-file-embed_notes = Write the ratings into the images (JPEG, PNG, WebP, TIFF, HEIC)
kw-core-file-embed-notes = write embed ratings stars images files jpeg header embedded explorer windows spotlight
folder-menu-embed-notes = Write the ratings into the images
embed-running = Writing the ratings into { $n } images…
embed-busy = Ratings already being written
embed-none = Nothing to write (no ratings, or already up to date; JPEG, PNG, WebP, TIFF, HEIC only)
embed-done = Ratings written into { $n } images
embed-failed = { $n } images did not receive their ratings: { $first }
action-core-file-import_notes = Read the ratings back from the images (changed in another program)
kw-core-file-import-notes = read import load ratings stars images files jpeg header embedded xnview explorer
folder-menu-import-notes = Read the ratings back from the images
folder-menu-adjust = Auto adjustments
folder-group-open = Access
folder-group-files = Folder
folder-group-notes = Ratings
action-core-folders-compute-previews = Folders: compute the thumbnails and camera previews of the pointed folder
action-core-folders-compute-raw = Folders: compute the RAW renders of the pointed folder
action-core-folders-compute-exposure = Folders: compute the histograms of the pointed folder
action-core-folders-compute-sharpness = Folders: compute the sharpness of the pointed folder
action-core-folders-compute-signatures = Folders: compute the stack signatures of the pointed folder
action-core-folders-compute-colours_camera = Folders: compute the colours (camera JPEG) of the pointed folder
action-core-folders-compute-colours_raw = Folders: compute the colours (raw data) of the pointed folder
action-plugin-darktable-compute_colours = Folders: compute the colours of the Darktable renders of the pointed folder
action-plugin-rapidraw-compute_colours = Folders: compute the colours of the RapidRAW renders of the pointed folder
action-plugin-rawtherapee-compute_colours = Folders: compute the colours of the RawTherapee renders of the pointed folder
action-plugin-art-compute_colours = Folders: compute the colours of the ART renders of the pointed folder
action-plugin-greycard-compute_colours = Folders: compute the colours of the Greycard renders of the pointed folder
action-core-folders-compute-all = Folders: compute everything for the pointed folder (what is missing)
action-core-folders-compute-recreate_all = Folders: compute everything again for the pointed folder, even what is cached
action-core-file-compute-previews = Compute the thumbnails and camera previews of the selection
action-core-file-compute-raw = Compute the RAW renders of the selection
action-core-file-compute-exposure = Compute the histograms of the selection
action-core-file-compute-sharpness = Compute the sharpness of the selection
action-core-file-compute-signatures = Compute the stack signatures of the selection
action-core-file-compute-colours_camera = Compute the colours (camera JPEG) of the selection
action-core-file-compute-colours_raw = Compute the colours (raw data) of the selection
action-plugin-darktable-compute_image_colours = Compute the colours of the Darktable renders of the selection
action-plugin-rapidraw-compute_image_colours = Compute the colours of the RapidRAW renders of the selection
action-plugin-rawtherapee-compute_image_colours = Compute the colours of the RawTherapee renders of the selection
action-plugin-art-compute_image_colours = Compute the colours of the ART renders of the selection
action-plugin-greycard-compute_image_colours = Compute the colours of the Greycard renders of the selection
action-core-file-compute-missing = Analyse the photos of the filter that are not
action-core-file-compute-all = Compute everything for the selection (what is missing)
action-core-file-compute-recreate_all = Compute everything again for the selection, even what is cached
compute-images = { $n ->
    [one] 1 image
   *[other] { $n } images
}
rating-dialog-notes = Ratings
rating-dialog-notes-choose = Sidecars, embedded ratings…
rating-dialog-compute = Compute
rating-dialog-compute-choose = Previews, colours…
folder-group-compute = Compute
folder-menu-compute-palettes = Colours
folder-menu-compute-all = Compute everything
folder-menu-compute-recreate-all = Compute everything again
folder-menu-compute-recreate-all-tip = Even what is already cached
compute-previews = Thumbnails and camera previews
compute-raw = RAW renders
compute-exposure = Histograms
compute-sharpness = Sharpness
compute-signatures = Stack signatures
compute-colours-camera = Colours  camera JPEG
compute-colours-raw = Colours  raw data
compute-palette-developed = Colours  { $engine } renders
compute-task-progress = { $what } · { $name }: { $done }/{ $total }
compute-task-cancel = Stop this computation
compute-task-scanning = { $what } · { $name }: { $n } { $n ->
    [one] folder read
   *[other] folders read
}
compute-task-done = { $what } · { $name }: { $computed } computed, { $cached } already cached{ $failed ->
    [0] {""}
   *[other] , { $failed } failed
}
compute-task-error = { $what } · { $name }: { $error }
compute-task-cancelled = { $what } · { $name }: stopped
compute-task-running = { $what } is already running for { $name }
folder-group-develop = Development
folder-group-preferences = Preferences
menu-group-inline = Show this group at the top level of the menu
menu-group-fold = Fold this group back into a submenu
folder-menu-adjust-auto = Auto
folder-menu-adjust-exposure = Exposure
folder-menu-adjust-balance = White balance
folder-menu-adjust-tip = Automatic, on all its images, each from its own (Auto: balance then exposure); one undo step
import-done = Ratings read from { $n } images
import-none = Nothing to read (no ratings in the images, or the same)
import-conflicts = Ratings read from { $done } images; { $n } in conflict, to settle
import-failed = Ratings of { $n } images not read: { $first }
notes-merged = Ratings merged from other programs for { $n } images
filter-conflicts = In conflict
filter-unreadable = Unreadable
filter-unreadable-tip = The images whose thumbnail could not be computed: damaged file, or failed read on a share (Compute tries them again)
filter-analysed = Analysed
filter-analysed-compute = Analyse
filter-analysed-compute-tip = { $n ->
    [0] Every photo of the filter is analysed
    [one] Analyse the photo of the filter that is not, in the background
   *[other] Analyse the { $n } photos of the filter that are not, in the background
}
filter-analysed-checking = Analysed ({ $done } / { $total } checked)
filter-analysed-tip = Only the photos whose analyses are in the cache: the analysis filters (blurry, exposure, stacks, colours) apply to them without waiting for the others (photos of a NAS in light mode, for example)
filter-analysed-locked = Kept while an analysis filter (blurry, well exposed, colours, similar) is on: without it, photos not analysed would mix into its result
filter-conflicts-tip = Images whose ratings disagree from one program to another, to settle
conflict-badge = Ratings disagree between their sources: click to settle
conflict-title = Ratings disagree — { $name }
conflict-intro = Several programs changed this photo's ratings differently ({ $fields }). Click the value to keep for each field in bold (or a row's arrow); the others are already merged.
conflict-before = Before
conflict-col-stars = Stars
conflict-col-flag = Flag
conflict-col-colors = Colours
conflict-result = Result
conflict-modified = Modified
conflict-modified-format = %Y-%m-%d %H:%M
conflict-apply = Apply
conflict-keep-tip = Choose every value of this row
conflict-keep = Keep
conflict-all = Same choice for the { $n } other images in conflict in the folder
conflict-resolved = Ratings settled for { $n } images
conflict-source-image = In the image
conflict-source-xmp = XMP (darktable, Lightroom…)
conflict-field-stars = stars
conflict-field-flag = flag
conflict-field-colors = colours
conflict-stars = { $n ->
    [0] no stars
    [one] 1 star
   *[other] { $n } stars
}
conflict-flag-accepted = accepted
conflict-flag-rejected = rejected
folder-menu-embed = Ratings in the images
folder-menu-embed-tip = Write the ratings into the images of this folder by itself (not its subfolders), whatever the general setting
folder-embed-default = As in the settings
folder-embed-always = Always
folder-embed-never = Never
folder-embed-set-default = { $name }: ratings in the images as in the settings
folder-embed-set-always = { $name }: ratings always written into the images
folder-embed-set-never = { $name }: ratings never written into the images
folder-embed-mark-always = Ratings always written into the images of this folder
folder-embed-mark-never = Ratings never written into the images of this folder
embed-level-never = never
embed-level-internal = internal disks
embed-level-everywhere = everywhere
folder-menu-sidecars = Generate the sidecars…
action-core-file-sidecars = Generate the missing rating sidecars (one software, or all)
kw-core-file-sidecars = sidecars rrdata xmp rapidraw ratings metadata generate create
action-core-file-sidecars_remove = Purge the sidecars of a software (open folder and subfolders)
kw-core-file-sidecars-remove = sidecars rrdata pp3 arp rapidraw rawtherapee art darktable delete remove clean software disable purge
folder-menu-sidecars-remove = Purge the sidecars of a software…
remove-sidecars-title = Purge the sidecars of a software
remove-sidecars-disabled-title = { $engine } disabled: delete its sidecars?
remove-sidecars-notes = { $n ->
    [0] No sidecar without edits to delete.
    [one] 1 sidecar without edits: its ratings, if any, are already in the XMP. Deleting it loses nothing.
   *[other] { $n } sidecars without edits: their ratings, if any, are already in the XMP. Deleting them loses nothing.
}
remove-sidecars-kept = { $n ->
    [one] 1 sidecar kept: it has ratings the XMP doesn't have.
   *[other] { $n } sidecars kept: they have ratings the XMP doesn't have.
}
remove-sidecars-developments = Also delete its developments ({ $n })
remove-sidecars-developments-tip = The edits made in { $engine }: clones, virtual copies, profiles. darktable's main development is taken out of its XMP, the ratings stay.
remove-sidecars-developments-warning = The edits made in { $engine } will be lost (undoable from the trash).
remove-sidecars-none = Nothing to delete.
remove-sidecars-xmp = The photos' XMP is never deleted.
remove-sidecars-no-folder = Open a folder first (or right-click a folder of the panel).
remove-sidecars-in-folder = In "{ $folder }"
remove-sidecars-below = Subfolders included
remove-sidecars-in-known = In the { $n } folders tri knows on local disks
remove-sidecars-network = Include network disks ({ $n } folders)
remove-sidecars-elsewhere = Elsewhere: right-click a folder › Purge the sidecars of a software…
remove-sidecars-searching = Searching: { $done } / { $total } folders
remove-sidecars-disabled-notice = { $engine } disabled: its sidecars stay; right-click a folder › Purge the sidecars of a software…
remove-sidecars-nothing = No RapidRAW, RawTherapee, ART or darktable sidecar in this folder and its subfolders
sidecars-missing-title = Missing sidecars in "{ $folder }"
sidecars-later = Later
sidecars-never-here = Don't ask again for this folder
create-sidecars-title = { $engine } enabled again: create its sidecars?
create-sidecars-in-known = For the rated photos of the { $n } folders tri knows on local disks
create-sidecars-count = { $n ->
    [one] 1 .{ $id } sidecar to create
   *[other] { $n } .{ $id } sidecars to create
}, with tri's ratings.
create-sidecars-none = Nothing to create: the rated photos already have theirs.
create-sidecars-creating = Creating: { $done } / { $total } folders
create-sidecars-done = { $n } sidecars created
remove-sidecars-go = Delete
remove-sidecars-done = { $engine }: { $n } sidecars deleted or rewritten
remove-sidecars-keep = Keep
sidecars-title-folder = Sidecars of "{ $folder }"
sidecars-title-images = Sidecars of { $n ->
    [one] the image
   *[other] { $n } images
}
sidecars-all = Every software
sidecars-format = { $engine } (.{ $id })
sidecars-preview = { $created } to create · { $rewritten } to rewrite · { $unchanged } left alone (already there) · { $skipped } skipped (unrated, or developments)
sidecars-rewrite = Also rewrite the existing sidecars
sidecars-rewrite-tip = Their ratings are replaced by tri's; the rest (development, keywords…) is kept. An unreadable file is recreated.
sidecars-rewrite-warning = Warning: { $n ->
    [one] one existing sidecar will be rewritten
   *[other] { $n } existing sidecars will be rewritten
} (its ratings only, the rest is kept).
sidecars-go = Generate
sidecars-done = Sidecars: { $created } created · { $rewritten } rewritten
sidecars-done-errors = { " " }· { $n } errors: { $error }
folder-menu-open-in = Open in { $name }
folder-open-in-missing = { $name } cannot open a folder, or is not installed
folder-open-in-running = { $name } is already open: close it first (on Windows, a folder cannot be passed to it then)
develop-batch-unavailable = Darktable not found: setting [develop] darktable
develop-batch-busy = a folder is already being developed
develop-batch-progress = developing "{ $name }" { $done }/{ $total }
develop-batch-progress-in = developing "{ $name }" in { $engine } { $done }/{ $total }
develop-batch-by = { " " }({ $engines })
develop-batch-checking = developments of "{ $name }": checking the cache { $done }/{ $total }
develop-batch-done = "{ $name }" developed: { $rendered } rendered, { $cached } already done, { $failed } failed
develop-batch-error = { " " }({ $error })
develop-batch-cancelled = { " (interrupted)" }
develop-batch-cancel = Interrupt the development
view-info-developed-none = { " · " }not developed yet ({ $keys })
view-info-developed-missing = { " · " }no { $engine } development
develop-not-found = no development software found (Darktable, RapidRAW: [develop] settings)
develop-not-installed = { $engine } is not installed (or not found: [develop] settings)
view-stack-prev = Previous stack
view-stack-next = Next stack
view-back-grid = Back to the grid
view-back-view = Back to full screen
grid-render-embedded = Camera JPEG
grid-render-cover = Cover
grid-render-libraw = RAW (LibRaw)
grid-render-raw = RAW
grid-render-jpeg = JPEG
grid-render-camera = camera
grid-render-libraw-short = LibRaw
grid-render-badge = Developed in { $engine }
render-unusable = { $render }: not available (software missing or disabled)
render-filtered = { $render }: not with the current "Developed" filter
grid-render-tip = Shown render
filter-settings-in-panel = Settings: "Filters" section of the right panel ({ $keys })
panel-section-histogram = Histogram
panel-section-palette = Colours
palette-source = Source
palette-perceived = Perceived or measured colours
palette-measured = Measured colours
palette-search-open = Search for these colours
palette-follow-grid = Same as the grid
palette-follow-grid-tip = The colours of the thumbnails' render (camera JPEG, cover, program, RAW); unchecked: a source to choose
palette-follow-view = Same as the view
palette-follow-view-tip = The colours of the render shown (camera JPEG, program, RAW); unchecked: a source to choose
palette-source-none = None
palette-source-camera = Camera JPEG
palette-source-raw = Raw data (LibRaw)
palette-source-developed = Developments
palette-similar-no-photo = Choose a photo first: photos with similar colours will be searched for.
palette-choose = Choose a source: the folder's colours are then computed in the background.
all-photos = All photos
chosen-folders = Chosen folders
all-photos-tip = The photos of every folder already opened or computed, as one folder: its filters search everywhere
all-photos-no-way-back = No folder to go back to: choose one in the panel
folders-seen-not = Not seen yet: its photos are not in "All photos" (open it, or right-click "Add to All photos")
folders-seen-partly = Partly in "All photos": some subfolders have not been seen yet
folders-adding-all-photos = "{ $name }" is being walked for "All photos"
folder-menu-all-photos = In "All photos"
folders-all-photos-out = "{ $name }" is out of "All photos", with its subfolders
folders-all-photos-in = "{ $name }" is back in "All photos"
folders-all-photos-out-mark = Out of "All photos", with its subfolders
show-in-folder-all-only = Only in "All photos": the image is already in its folder
action-core-file-locate = Find its folder (moved or renamed)
folder-unplugged = Disk unplugged: plug it back in
folder-not-found = Folder not found (moved or renamed?): "Find its folder" (g l)
folder-is-there = Its folder is there
locate-searching = Looking for "{ $name }"…
locate-found = "{ $name }" found: { $path }
locate-failed = "{ $name }" found, but the cache did not follow: { $error }
open-folder-title = Open a folder
open-folder-ok = Open
open-folder-not-a-folder = No folder "{ $path }"
locate-title = Find "{ $name }"
locate-not-found = Not found automatically. Where is it now?
locate-wrong = This folder does not hold the same photos
folder-recognised = "{ $new }" is "{ $old }", renamed or moved: its notes, view and computations follow it
locate-ok = Find
palette-colour-first = Choose a colour first ("Contains this colour" filter)
palette-reference = Reference
palette-reference-take = Use as reference
palette-reference-none = none: the highlighted photo, or <core.filter.reference>
palette-reference-open-tip = See it larger, remove the reference
palette-reference-clear = Remove the reference
palette-reference-set = Reference photo set
similar-photos = Similar
similar-threshold = Resemblance: to the right, less similar photos
palette-computing = computing the colours
palette-no-render = No development for this photo.
colour-palette-empty = No colour found.
palette-dot = Colour { $hex }
palette-open-tip = Click: the large colours
palette-band-tip = { $hex } · { $share } % (click: the large colours)
palette-swatch-tip = { $hex } · { $share } % (click: the colour box, on it)
palette-similar = Similar colours
palette-colour = Colour
palette-similar-to = Colours similar to { $name }
palette-similar-threshold = Threshold: further right, more distant colours kept (double-click: starting value)
palette-copy-tip = Click: copy
palette-band = The photo's colours
palette-eyedropper-tip = Then click anywhere in the window: on a photo, its colour at that spot
palette-colour-summary = Contains { $hex }
palette-colour-radius = Tolerance: further right, more distant colours count (double-click: starting value)
progress-palettes = colours
panel-section-position = Position
panel-section-filters = Filter
panel-section-grid = Grid
panel-section-view = View
panel-section-exif = EXIF
panel-section-versions = Versions
versions-filter-title = Renders shown
versions-filter-last = At least one render stays shown (or the original).
panel-filter-sharp = Sharp
panel-filter-exposed = Well exposed
panel-filter-developed = Developed
panel-clip-over = Blown
panel-clip-under = Crushed
panel-view-source = Before / after
panel-view-developments = Developments
panel-view-review = Review the developments
panel-view-review-tip = Ticked: { $nav } go through each development of a photo (darktable, its clones, RapidRAW…). Unticked: from photo to photo, each in the shown render; to see a photo's other developments, unfold it ({ $open }). [gui.view] review_developments
panel-grid-render = Shown render
panel-render-tip = The same in the grid and full screen: each photo in this render, otherwise its RAW render (a flat image stays itself).
panel-version-shown = Shown version
panel-version-shown-tip = Shown version, for the photos that have versions: the whole image, the default version (<core.stack.choose> on a version) or the latest one created. A version is shown on the render it was made on.
version-shown-original = Whole image
version-shown-default = Default version
version-shown-latest = Latest version
version-shown-original-short = Whole
version-shown-default-short = Default
version-shown-latest-short = Latest
version-shown-other = Other
version-shown-other-tip = Another version of this photo, chosen in its list (lit when the version on screen is neither the whole image, nor the default version, nor the latest)
version-shown-none = This photo has no version: only the whole image exists
version-default-set = “{ $name }”: default version
version-default-cleared = No default version any more: the whole image
panel-grid-sort = Sort
panel-grid-stacks = Stacks
panel-grid-stacks-on = Stack automatically
stack-by-similarity = By likeness
stack-by-similarity-note = bursts
stack-by-palette = By colours
stack-by-palette-note = series
stack-by-tip = Likeness: similar images in a row (bursts); colours: same light, same background, same colours (series)
panel-grid-stacks-tip = Similar photos in a row (burst, same framing) form a stack, folded under its best photo.
panel-grid-similarity = Similarity
panel-grid-unfold-stacks = Unfold the stacks
panel-grid-unfold-developments = Unfold the developments
panel-grid-fold-all = Fold all
panel-grid-grouping = Fine settings…
panel-grid-files = Files
panel-grid-files-allow = File actions
panel-grid-files-tip = Rename, copy, move and delete images and folders from tri. Forbidden by default: darktable, Lightroom, Capture One… expect their images where they are. [files] allow_actions
files-actions-off = File actions are off: tick "File actions" (right panel, Grid) or [files] allow_actions.
rating-dialog-selection = { $n } images selected
rating-dialog-all = The whole selection ({ $n } images)
rating-dialog-all-tip = Ratings and actions on all the selected images, as with the keyboard; unticked: only the right-clicked image.
files-library-warning = tri acts on the files themselves: a software that keeps them in its library or catalogue (darktable, Lightroom, Capture One…) will no longer find them there.
slider-lenient = more lenient
slider-strict = stricter
filter-developed-none = not developed
filter-developed-engine = developed in { $engine }
filter-developed-tip = Development software: the images developed in one of the checked software, shown in the latest one; none checked: the images without development, in their LibRaw render
filter-developed-unusable = No developed photo in this folder: the "Developed" filter has nothing to show.
filter-developed-off = "Developed" filter off: none of its development software is active any more.
develop-with = Develop with
develop-with-choose = choose…
develop-with-libraw = RAW render (LibRaw)
develop-with-not-developed = Not developed in { $engine }: nothing to render (a sidecar holding only a rating is not a development)
develop-folder-title = Develop "{ $folder }"
develop-folder-each = Each image's own development (otherwise the RAW render)
develop-folder-only = All in { $engine } (the images it developed)
develop-folder-go = Develop
develop-folder-redo-title = Redevelop "{ $folder }"
develop-folder-redo-go = Redevelop
develop-stale = Development changed in { $engine }: { $keys } to render it again.
shown-image = Image

## Histogram

histogram-indicators = { $source } · headroom { $headroom } EV
histogram-zero-ev = 0 EV

## Offload

offload-history-unreadable = unreadable history: { $error }
offload-status = offloading "{ $name }" { $done }/{ $total }
offload-summary = "{ $name }": { $copied } copied, { $skipped } skipped, { $errors } errors
offload-summary-cancelled = , interrupted
offload-title = Offload "{ $name }"
offload-title-session = {" "}· session { $i } / { $n }
offload-planning = listing the card…
offload-images = { $n ->
    [one] { $n } image
   *[other] { $n } images
}
offload-images-known = { $n ->
    [one] { $n } image
   *[other] { $n } images
}: { $known } already offloaded, { $new } new
offload-already-there = , { $n } already in the destination
offload-to-copy = { " " }; { $n } to copy ({ $mb } MB).
offload-ignored = { $n ->
    [one] { $n } other file (video, camera file) is not copied.
   *[other] { $n } other files (videos, camera files) are not copied.
}
offload-root = Root folder
offload-backup = Backup
offload-backup-tip = Also copies every file into this folder (a mounted NAS, a second disk), verified like the copy. The folder must exist. Nothing is deleted from the card without its backup.
offload-backup-not-found = Backup folder not found.
offload-backup-going = Backup in the background to { $path }
offload-backup-then-delete = The card will be emptied once the backup is done.
offload-backup-progress = Backup · { $done } / { $total } files
offload-backup-waiting = Backup waiting: { $n } files, backup folder not found
offload-backup-status = backup of "{ $name }" { $done }/{ $total }
offload-backup-summary = Backup of "{ $name }": { $n } files, { $errors } errors
offload-backup-summary-deleted = , card emptied
offload-backup-summary-kept = , { $n } files kept on the card
status-stop-backup = Stop the backup
offload-session = Session folder
offload-session-tip = Suggested: YYYY-MM-DD_ (date of the newest image to copy), to complete ("_Self") or replace entirely; the year, if wanted, goes in the root folder. Empty: straight into the root folder.
offload-destination = Destination: { $path }
offload-destinations = Destination: { $n } folders in { $path }
offload-sessions = { $n } sessions on the card, each in its own folder:
offload-session-count = { $n ->
    [0] nothing to copy
    [one] 1 image, { $size }
   *[other] { $n } images, { $size }
}
offload-session-known = already offloaded ({ $n } images)
offload-no-session-chosen = No session checked.
offload-pick = Choose the photos…
offload-pick-again = Change the choice…
offload-pick-tip = The session's photos as thumbnails, to check those to offload
offload-pick-title = Photos of { $day } to offload
offload-pick-all = Select all
offload-pick-none = Deselect all
offload-pick-count = { $n } / { $total } photos, { $size }
offload-pick-size = Size
offload-pick-ok = OK
offload-pick-exclude = { $n ->
    [one] Exclude the photo already copied
   *[other] Exclude the { $n } photos already copied
}
offload-pick-exclude-tip = Already offloaded (here or elsewhere): unchecked and not copied again. Unchecked, they can be copied again.
offload-pick-known = already copied
offload-pick-partly = partly copied
offload-cuts-title = Sessions of the card
offload-cuts-header = Session { $n } · { $day } · { $start }–{ $end } · { $chosen } / { $count } { $count ->
    [one] photo
   *[other] photos
}
offload-cut-day = new day
offload-cut-pause = after a { $time } pause
offload-cut-chosen = chosen cut
offload-group = Group the selection
offload-group-tip = The checked photos make a session of their own, in its own folder, even if they do not follow each other (two people photographed in turn). Then all the photos are checked again.
offload-cut-grouped = grouped photos
offload-cut-here = Start a session here (c)
offload-cut-remove = Join with the session before (c)
offload-tool-scissors = Scissors
offload-tool-scissors-tip = Scissors: click between two photos to cut the session there ({ $key }: glue).
offload-tool-glue = Glue
offload-tool-glue-tip = Glue: click on a session's header to join it to the one before ({ $key }: scissors).
offload-tool-cut-at = Cut before { $name }
offload-tool-cut-after = Cut after { $name }
offload-tool-join = Join session { $n } to the one before
offload-cuts = Sessions…
offload-cuts-tip = The whole card as thumbnails, session by session: cut or join (key c, or right-click on a photo). Proposed cuts: each new day, and each long enough pause in shooting.
offload-tick-all = All
offload-tick-all-tip = Tick every session.
offload-tick-last = Last
offload-tick-last-tip = Tick the last session only.
offload-tick-auto = Auto
offload-tick-auto-tip = Tick the sessions with photos never offloaded.
offload-forget = Forget this card
offload-forget-tip = Forget that its photos were offloaded: removed from the history, they become new again. The copies already made are not touched (neither deleted, nor forgotten by their folder).
offload-forget-confirm = { $n ->
    [one] Forget the offloaded photo of this card?
   *[other] Forget the { $n } offloaded images of this card?
}
offload-raw-only = RAW only
offload-keep-disk = Keep tri's data on this drive
offload-keep-folder = Keep tri's data in the session folder
offload-raw-only-tip = The camera JPEGs stay on the card.
offload-again = { $n ->
    [one] Offload again the image already offloaded
   *[other] Offload again the { $n } images already offloaded
}
offload-again-tip = An earlier offload already copied them, wherever it was (offload history: same name, same size, same date): they are not copied again. Ticked: they are, unless an identical copy is already in the destination; to offload a card a second time elsewhere. Default: [offload] skip_known.
offload-open-after = Open the folder when done
offload-previews = Compute the previews during the copy
offload-previews-tip = Thumbnails, camera JPEGs, histograms, sharpness and grouping of each photo as soon as it is copied: the session is ready sooner.
offload-eject-after = Eject the card when done
offload-delete-after = Delete copied and verified files from the card
offload-delete-after-tip = Those copied and verified during this offload, and those already identical in the destination. Left: errors, images left behind, videos and camera files.
offload-delete-left = Also delete the JPEGs left on the card
offload-delete-left-tip = They are not copied: they will be lost.
offload-start = Offload
offload-progress = { $done } / { $total } files · { $mb } / { $total_mb } MB
offload-background = Continue in the background
offload-interrupt = Interrupt
offload-done = { $verified ->
    [yes] { $copied ->
        [one] { $copied } file copied and verified
       *[other] { $copied } files copied and verified
    }
   *[no] { $copied ->
        [one] { $copied } file copied
       *[other] { $copied } files copied
    }
}, { $skipped } skipped (already offloaded), { $errors } errors.
offload-done-cancelled = { " " }— interrupted
offload-not-enough-room = Not enough room: { $size } to copy, { $free } free.
offload-start-anyway = Offload anyway
offload-start-anyway-tip = The copy will stop when the room runs out, and ask what to do.
offload-full-title = Destination full
offload-full-status = { $done } files copied and verified, { $n } still to copy ({ $size }), { $free } free.
offload-full-what = Make some room, then Retry. Give up leaves the rest on the card.
offload-full-retry = Retry
offload-full-give-up = Give up
offload-done-full = Stopped: destination full. The rest is on the card.
offload-summary-full = , stopped: destination full
offload-left = { $n } JPEGs left on the card.
offload-deleted = Copied files deleted from the card.
offload-not-deleted = { $n } files could not be deleted.
offload-ejecting = Ejecting the card: see the status bar.
offload-open = Open the folder
offload-eject = Eject the card

## Keys and shortcuts (shown, and read in [keys] in every language)

keys-error = [keys] { $id }: { $error }
keys-leader-taken = “{ $key }” is already used by “{ $action }”: move that action first in [keys]
keys-profile-both = [gui] profile: “both” no longer exists, the classic profile is used (“classic” or “vim”)
keys-file-error = keys.toml [{ $section }] { $id }: { $error }
keys-file-unknown-action = unknown action
keys-file-section = keys.toml: unknown section "{ $section }" (common, classic, vim or after_leader)
keys-file-unreadable = Default shortcuts unreadable ({ $path }: { $error }): the ones built into the program are used.
keys-conflict = [keys] "{ $spec }" assigned to { $first } and to { $second }: kept for { $first }
keys-replaces = [keys] "{ $spec }" ({ $action }) replaces the shortcut of { $other }
keys-unknown-key = unknown key "{ $text }"
keys-system-cmd = "{ $text }": macOS keeps this key with Cmd (write "Ctrl+" instead)
keys-empty = empty shortcut
keys-none-short = no shortcut
key-shift-prefix = Shift+
key-leader = <leader>
key-sequence-then = { " then " }
key-menu-more = +{ $group }…
key-menu-loupe = Loupe
key-menu-zoom = Zoom
entry-menu-digits-keys = 0 – 9
entry-menu-digits = Percentage: 3 digits at once, 1 or 2 after a pause (2: 200 %)
key-menu-empty = Nothing follows here
key-submenu-filters = Filters
key-submenu-histogram = Histogram
key-submenu-colours = Colours
key-submenu-peaking = Sharpness map
key-submenu-render = Render and develop
key-submenu-stack-open = Open a level
key-submenu-stack-close = Close a level
key-submenu-quit = Quit
key-submenu-go = Go to
key-submenu-copy = Copy
key-submenu-delete = Delete
key-arrow-left = Left arrow
key-arrow-right = Right arrow
key-arrow-up = Up arrow
key-arrow-down = Down arrow
key-home = Home
key-end = End
key-page-up = Page up
key-page-down = Page down
key-escape = Esc
key-enter = Enter
key-space = Space
key-delete = Delete
key-backspace = Backspace

## Settings

settings-bad-color = colour "{ $value }": expected "#rrggbb"

## Sharpness score

progress-sharpness = sharpness
progress-groups = grouping
filter-bar-no-blurry = without blurry
filter-bar-well-exposed = well exposed
filter-bar-inverted = inverted
filter-bar-count-tip = images shown / images in the folder
filter-bar-more = Sort and number of images (the bar lacks room)
badge-blurry = Judged blurry (sharpness score)
badge-blurry-view = Judged blurry (sharpness score); click: sharpness map
clipping-of-render = Development: clipping of the render, not of the sensor
panel-sharpness = Sharpness
panel-sharpness-note = × { $folder } the folder, × { $neighbours } the neighbours
panel-sharpness-note-stack = × { $folder } the folder, × { $stack } the stack
panel-sharpness-blurry = { " " }· blurry

## Histogram statistics

stats-ev = { $value } EV
stats-percent = { $value } %
stats-red = Red
stats-green = Green
stats-blue = Blue
stats-median = Median
stats-mean = Mean
stats-range = Range ({ $low } % to { $high } %)
stats-range-value = { $low } to { $high }
stats-spread = Std. dev.
stats-over = Clipped
stats-under = Crushed
stats-raw-luminance-short = RAW: luminance per block of the mosaic · EV below saturation
stats-raw-luminance = RAW data: each photosite records a single colour; the luminance is computed on each block of the mosaic holding all three (2 × 2 in Bayer, 3 × 3 in X-Trans), with the shot's white balance and the sensor's colours. Values in EV below clipping.
stats-luminance = Luminance
stats-all = All channels
histogram-channel-tip = { $channel } ({ $key }; { $keys }: next channel)

# Hidden search keywords (help, settings: actions::keywords), per setting,
# section or action; added to what is searched.
kw-gui = interface window appearance
kw-gui-grid = thumbnails grid contact sheet
kw-gui-view = full screen viewer image
kw-gui-zoom = magnify loupe 100% enlarge
kw-gui-histogram = histogram exposure clipping blown highlights shadows
kw-gui-sharpness = sharpness focus peaking blur
kw-gui-colors = colours colors theme
kw-gui-folders = folders tree left panel
kw-gui-metadata = exif metadata information right panel
kw-gui-dialogs = dialogs windows modal
kw-gui-crop = version crop cropping frame handles
kw-gui-compare = comparison side by side burst
kw-gui-colour-search = colour color swatch search palette
kw-gui-colours-view = palette posterize masses dominant false colours
kw-keys = shortcuts keyboard keys bindings
kw-preview = previews cache size render
kw-cache = disk space clear
kw-xmp = sidecar ratings stars darktable lightroom capture one
kw-offload = sd card import copy offload ingest
kw-export = export jpeg tiff output
kw-files = files trash delete rename editor
kw-sharpness = sharpness blur score
kw-similarity = stacks groups bursts similar
kw-i18n = language french english translation
kw-update = update version new release
kw-develop = darktable development render
kw-places = volumes disks cards places eject
kw-watch = watch new files
kw-exposure = exposure histogram blown blocked
kw-gui-profile = vim nvim hjkl shortcut set keyboard classic arrows
kw-gui-leader = tmux prefix panels ctrl+b
kw-gui-theme = dark light neutral grey gray lightroom night mode
kw-gui-auto-advance = next automatically after rating
kw-gui-reopen-last = last folder startup launch
kw-gui-key-sequence-timeout-ms = delay sequence gg
kw-gui-raw-previews = raw render background
kw-gui-filter-bar = filter bar
kw-gui-rating-bar = rating bar stars mouse
kw-gui-history = undo history
kw-gui-grid-cell = thumbnail size
kw-gui-grid-info = name format badges caption hide
kw-gui-grid-rejected-opacity = rejected transparency faded
kw-gui-view-stack-wrap = loop stack wrap
kw-gui-view-focus-point = focus point autofocus af
kw-gui-zoom-max = 400% maximum
kw-gui-zoom-loupe-key = loupe key
kw-gui-histogram-badge-over = blown overexposed threshold badge
kw-gui-histogram-badge-under = blocked underexposed threshold badge
kw-gui-sharpness-colors = peaking colours colors
kw-i18n-language = language french english français
kw-xmp-sidecar = darktable lightroom capture one bridge convention
kw-xmp-multiple-colors = several colours labels
kw-files-trash = trash permanent delete
kw-files-editor = photoshop gimp affinity open with
kw-files-pairs = raw+jpeg pairs together
kw-offload-destination = destination folder root import
kw-offload-eject-after = eject card after
kw-offload-delete-after = erase card clear
kw-develop-darktable = darktable-cli path appimage flatpak
kw-develop-rapidraw = rapidraw path appimage flatpak export
kw-develop-default = preferred default software darktable rapidraw auto
kw-cache-zoom-max-mb = disk size 100% 1:1
kw-preview-standard = preview size full screen resolution
kw-render-auto-bright = automatic brightness
kw-render-camera-wb = white balance camera
kw-sharpness-blur-ratio = blurry threshold severity
kw-similarity-threshold = stacks threshold grouping
kw-similarity-max-gap-s = time gap burst seconds
kw-update-url = github releases
kw-places-fixed = fixed disks eject
kw-places-exclude = hide volumes exclude
kw-places-auto-mount = mount automatically card key device
kw-export-camera-suffix = suffix camera jpeg pair
kw-core-app-which-key = shortcut key which action test listen free taken conflict
kw-core-app-settings = preferences configuration options
kw-core-app-help = shortcuts help keys
kw-core-app-help-here = help shortcuts keys here context cheat sheet
kw-core-app-palette = command commands palette run execute find setting
kw-core-app-open-folder = open folder path go type directory
kw-core-app-check-update = update version
kw-core-app-report-issue = bug report issue github error
kw-core-app-key-profile = vim classic profile shortcuts keyboard keys arrows hjkl lend
kw-core-adjust-before-after = before after compare adjustments original
kw-core-adjust-apply = apply sync match harmonise adjustments exposure balance series
kw-core-adjust-copy = copy adjustments exposure balance black and white style
kw-core-adjust-paste = paste apply adjustments exposure balance black and white style
kw-core-app-log = log journal error errors detail crash trace diagnostic
kw-core-view-zoom = 100% 1:1 magnify
kw-core-view-source = camera jpeg raw render toggle
kw-core-view-peaking = sharpness focus peaking
kw-core-view-clipping = blown blocked zones exposure warning analysis
kw-core-view-histogram = histogram exposure
kw-core-view-overlay = grid thirds golden ratio overlay
kw-core-version-new = crop cropping frame new version story instagram
kw-core-view-compare = side by side burst developments
kw-core-view-focus-mode = full screen focus
kw-core-view-focus-point = focus point autofocus af
kw-core-view-grid-info = name format badges hide caption thumbnails
kw-core-file-delete = delete trash remove
kw-core-file-delete-photo = delete photo developments trash
kw-core-file-move = move
kw-core-file-copy = copy duplicate
kw-core-file-export = export jpeg tiff output
kw-core-file-reveal = finder explorer nautilus file manager
action-core-file-show_in_folder = Show in its folder (from "All photos")
kw-core-file-show-in-folder = go folder origin location find all photos
kw-core-file-edit = photoshop gimp external editor open with
kw-core-edit-undo = undo
kw-core-edit-redo = redo
kw-core-filter-blurry = blurry sharpness
kw-core-filter-well-exposed = exposure blown blocked sun
kw-core-filter-invert = invert opposite
kw-core-filter-developed = developed development darktable rapidraw software
kw-core-flag-accept = pick chosen keep
kw-core-flag-reject = reject discard
kw-core-select-visual = vim visual mode
kw-core-stack-toggle = stacks bursts group
kw-core-stack-open = expand open stack developments parentheses
kw-core-stack-close = collapse close stack developments parentheses
kw-core-dev-fold-all = developments fold all stacks
kw-core-dev-toggle = developments darktable rapidraw clones virtual copies stack
kw-core-dev-next = developments darktable rapidraw clones virtual copies
kw-core-dev-prev = developments darktable rapidraw clones virtual copies
kw-core-folders-offload = sd card import offload
kw-core-folders-eject = eject card disk
kw-core-search = search find file name
kw-core-panel-next = tmux panels leader
kw-plugin-airdrop-send = send iphone share
kw-plugin-photos-send = send library import apple
kw-core-develop-render = developed render darktable rapidraw
kw-plugin-darktable-develop = darktable developed render
kw-plugin-rapidraw-develop = rapidraw developed render
kw-plugin-rawtherapee-develop = rawtherapee rt developed render pp3
kw-plugin-art-develop = art developed render arp
kw-plugin-greycard-develop = greycard developed render gcd
kw-plugin-darktable-redevelop = redevelop redo render development cache darktable
kw-plugin-rapidraw-redevelop = redevelop redo render development cache rapidraw
kw-plugin-rawtherapee-redevelop = redevelop redo render development cache rawtherapee
kw-plugin-art-redevelop = redevelop redo render development cache art
kw-plugin-greycard-redevelop = redevelop redo render development cache greycard
kw-plugin-darktable-open-folder = darktable open folder lighttable film roll
kw-core-view-background = background colour black white grey lights
kw-core-view-image-info = info focus full screen label
kw-core-folders-favorite-name = rename name favourite label
kw-core-folders-connect = server network share nas smb unc connect mount
kw-core-folders-forget = server network share nas forget remove
kw-core-folders-cache-clear = clear cache empty delete space drive tri-cache .tri data thumbnails
kw-core-folders-reset = reset clear wipe clean cache data ratings stars versions
kw-core-grid-render = render thumbnails developed development cover darktable rapidraw libraw jpeg camera grid
kw-control-grid-size = size thumbnails grid bigger smaller larger
kw-core-view-render-embedded = shown render jpeg camera
kw-core-view-render-cover = shown render cover development preferred latest
kw-core-view-render-darktable = shown render development darktable
kw-core-view-render-rapidraw = shown render development rapidraw
kw-core-view-render-rawtherapee = shown render development rawtherapee
kw-core-view-render-art = shown render development art
kw-core-view-render-greycard = shown render development greycard
kw-core-view-render-libraw = shown render raw libraw
kw-core-filter-sort = sort order date name chronological
kw-core-filter-sort-reverse = sort order direction reverse descending ascending
kw-core-filter-sort-by-name = sort order file name alphabetical
kw-core-filter-sort-by-captured = sort order date time chronological exif
kw-core-filter-sort-by-modified = sort order date file recent
kw-core-filter-sort-by-stars = sort order rating
kw-core-filter-sort-by-color = sort order color label
kw-core-filter-sort-by-flag = sort order picked rejected

kw-core-filter-stars-op = stars comparison exactly at most less equal
kw-core-filter-stars-top = stars max maximum best highest rating top
kw-core-filter-color-top = colour color max maximum strongest highest order label
kw-core-rate-star-up = star raise increase more increment rating
kw-core-rate-star-down = star lower decrease less decrement rating
kw-core-rate-color-up = colour color raise next order label
kw-core-rate-color-down = colour color lower previous order label
kw-core-filter-colors-all = colours labels all and or combination several
remote-title = Copy "{ $name }" locally
remote-why = The system cannot open a { $protocol } server directly ({ $address }): its images can be copied to this computer, then sorted here.
remote-scanning = reading the server folder…
remote-summary = { $images } images, { $size } to copy
remote-destination = Into the folder:
remote-notes-local = Only the images and their XMP sidecars are copied; ratings set afterwards stay on the copy, not on the server.
remote-start = Copy
remote-background = In the background
remote-progress = Copying "{ $name }": { $done } / { $total } files · { $size } / { $total_size }
remote-progress-short = { $done } / { $total } files · { $size } / { $total_size }
remote-done = "{ $name }" copied locally
remote-scan-failed = Cannot read "{ $name }": { $error }
remote-copy-failed = Copy of "{ $name }" interrupted: { $error }
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
decimal-separator = .
path-recent = Recent
path-browse = Browse…
settings-accent = Accent colour
settings-accent-tip = Follows the theme's accent colour ([gui.colors] accent); unticked, a fixed colour to pick.
settings-editor-system = System application
settings-editor-other = Other application
settings-editor-system-tip = Each image opens in the application the system picks for its type.
settings-editor-system-apps = Each image opens in the application the system picks for its type ({ $apps }).
settings-editor-program = Program
settings-editor-args = Arguments
settings-editor-args-tip = { "{" }files{ "}" }: the images opened (added at the end if missing).
settings-editor-missing = Program not found.
kw-core-filter-kind-all = show all files
kw-core-filter-kind-raw = raw hide jpeg
kw-core-filter-kind-flat = jpeg jpg flat hide raw
kw-core-eyedropper-zoom = eyedropper zoom 100 aim colour picker
kw-core-eyedropper-loupe = eyedropper loupe aim colour magnify
kw-core-view-loupe = loupe zoom 100 pointer magnify magnifier
review-unusable = No review of developments in camera JPEG (nor without development software): change the shown render first (<core.view.source>).
review-on = Review of developments: each development of a photo, one after the other
review-off = Review of developments stopped: from photo to photo
file-actions-on = Actions on files allowed
file-actions-off = Actions on files forbidden
kw-core-view-review-developments = review developments clones virtual copies browse
kw-core-file-allow-actions = allow forbid rename copy move delete files safety
loupe-entry = Loupe: { $digits } %
loupe-scale = Loupe: { $percent } %
loupe-entry-zero = Loupe: 0 % makes no sense, ignored
kw-core-view-loupe-scale = loupe magnification zoom percent enlarge
loupe-reset = Loupe to its default value
zoom-reset = Zoom fitted to the view
loupe-reset-tip = Loupe; a click: { $percent } %
zoom-reset-tip = Zoom; a click: fit to the view ({ $percent } %)
scale-edit-tip = A click: type the value
zoom-entry = Zoom: { $digits } %
zoom-scale = Zoom: { $percent } %
kw-core-view-zoom-scale = zoom percent enlarge
zoom-percent-range = { $value } %: out of bounds ({ $low } to { $high } %)
zoom-steps-empty = at least one zoom step
zoom-fit-value = Fit
zoom-fit-tip = Fit to the view: { $percent } %

# RAW+JPEG pairs grouped (#392)
pairs-ask-title = Group RAW and JPEG?
pairs-ask-text = { $name } has { $n ->
    [one] a RAW+JPEG pair
   *[other] { $n } RAW+JPEG pairs
} (same name). Group each into one photo?
pairs-ask-detail = Grouped, a pair is a single thumbnail; the camera JPEG is filed with the RAW's developments (unfold them to see it). Nothing changes on disk. The choice is kept for this folder and can be changed from its menu (right-click).
pairs-ask-always = Don't ask again (this choice for every folder)
sort-dates-read = Shooting dates read: { $n }{ $missing ->
    [0] {""}
    [one] , { $missing } photo without a date (last, in name order)
   *[other] , { $missing } photos without a date (last, in name order)
}
sort-dates-ask-title = Sort by shooting date?
sort-dates-ask-text = The shooting date of { $n ->
    [one] { $n } photo
   *[other] { $n } photos
} must be read on this disk in light mode: it can take a while.
sort-dates-ask-detail = The grid keeps its current order while reading ("shooting dates" in the background tasks), then sorts at once. The dates read are kept: next time it will be immediate.
sort-dates-ask-always = Don't ask again
sort-dates-ask-sort = Sort
pairs-group = Group
pairs-separate = Keep separate
pairs-camera-chip = Camera
pairs-camera-tip = The camera JPEG, grouped with its RAW
pairs-grouped-notice = RAW and JPEG grouped in this folder
pairs-separated-notice = RAW and JPEG separated in this folder
folder-menu-pairs = Group RAW and JPEG
pairs-filter-raw = RAW
pairs-filter-pairs = RAW+JPEG
pairs-filter-jpeg = JPEG
pairs-filter-raw-tip = RAW files without a JPEG
pairs-filter-pairs-tip = Grouped RAW+JPEG pairs
pairs-filter-jpeg-tip = JPEGs (and other images) without a RAW
offload-group-pairs = Group RAW and JPEG ({ $n ->
    [one] one pair
   *[other] { $n } pairs
})
offload-group-pairs-tip = In the session, each RAW+JPEG pair is one photo: the camera JPEG is filed with the RAW's developments. Kept for the session folder; changed from its menu (right-click)
folders-pairs-grouped = RAW and JPEG grouped in this folder (one photo per pair)
dev-modified-format = %m/%d %H:%M
view-render-cover = Cover
view-render-cover-tip = Make it the photo's cover (the thumbnail of its stack); click again: no chosen cover, the latest one
view-render-is-cover = This render is the photo's cover
view-render-undeveloped = not developed
view-render-undeveloped-tip = No development of this software for this photo: tri shows a development made in the software, it cannot create one.
view-render-undeveloped-notice = { $name } has no { $engine } development: it stays in its RAW render. Photos developed in { $engine } show in that render.
settings-choice-gui-grid-cover-default-latest = Latest development
settings-choice-gui-grid-cover-default-camera = Camera JPEG
settings-choice-gui-grid-cover-default-libraw = RAW LibRaw
summary-developments-counts = { $photos ->
    [one] { $photos } developed photo
   *[other] { $photos } developed photos
} (what the filter shows, one thumbnail each), { $n ->
    [one] { $n } development
   *[other] { $n } developments
} in all
summary-raw-alone = RAW alone
summary-jpeg-alone = JPEG alone
summary-camera = Camera JPEG
summary-camera-tip = The JPEG of each grouped pair: a development made in the camera
summary-libraw-counts = { $only ->
    [one] { $only } RAW only LibRaw develops
   *[other] { $only } RAWs only LibRaw develops
} (no active software: what is left to develop), out of { $n } RAWs in all (each has its LibRaw render)
offload-activity = { $phase } · { $file } · { $rate } MB/s
offload-idle = Nothing has moved for { $s } s
offload-phase-preparing = Preparing
offload-phase-writing = Copying
offload-phase-syncing = Writing to the disk
offload-phase-verifying = Verifying
offload-raw-only-grouped = The pairs are grouped: their JPEGs are needed. Uncheck "Group RAW and JPEG" to copy the RAW files only
offload-group-pairs-raw-only = "RAW only" copies no JPEG: nothing to group. Uncheck it to group the pairs

iptc-title = { $n ->
    [one] Creation metadata: 1 image
   *[other] Creation metadata: { $n } images
}
iptc-set = Set
iptc-set-mine = My metadata
iptc-replaced = replaces what is there
iptc-where = A field already filled in the image is kept, except those that replace. A RAW gets them in its sidecar, a JPEG or a TIFF in the file, without recompression.
iptc-apply = Apply
iptc-edit = Edit the set…
iptc-empty = This set is empty: fill it in (author, copyright…) in the settings.
iptc-running = Creation metadata: { $n } images in progress…
iptc-done = { $n ->
    [0] Creation metadata: nothing to change ({ $same } images already up to date).
    [one] Creation metadata put on 1 image.
   *[other] Creation metadata put on { $n } images.
}
iptc-failed = Creation metadata: { $n } images not changed ({ $first }…)
iptc-field-creator = Author
iptc-field-copyright = Copyright
iptc-field-usage-terms = Usage terms
iptc-field-web-statement = Terms address
iptc-field-credit = Credit
iptc-field-title = Title
iptc-field-caption = Caption
iptc-field-city = City
iptc-field-state = State
iptc-field-country = Country
settings-section-iptc = Creation metadata
settings-section-iptc-sets = Creation metadata sets
settings-section-iptc-sets-mine = Metadata set "My metadata"
settings-section-iptc-set-user = Metadata set "{ $id }"
kw-core-file-iptc = iptc author copyright rights caption title creator credit location
status-profile-vim = vim
status-profile-classic = classic

## Synchronising the ratings of two copies of a folder (#750)
action-core-file-sync_notes = Synchronise with another copy
kw-core-file-sync-notes = synchronise synchronize sync ratings stars colours developments darktable clones sidecars copy folder nas laptop send fetch merge mirror backup
folder-menu-sync-notes = Synchronise with another copy…
sync-notes-title = Synchronise with another copy
sync-notes-other = Other copy of the folder
sync-notes-same = This is the open folder
sync-notes-no-folder = Open a folder present on the disk first
sync-notes-failed = The folders could not be read
sync-notes-merge = Merge
sync-notes-merge-tip = Ratings: what changed on one side only goes to the other; changed on both sides, nothing is written for that photo. Developments: those missing on one side are copied there; different on both sides, they are left.
sync-notes-here = This folder is the reference
sync-notes-here-tip = What is ticked in the open folder replaces what is in the other copy. Nothing is deleted.
sync-notes-there = The other folder is the reference
sync-notes-there-tip = What is ticked in the other copy replaces what is in the open folder. Nothing is deleted.
sync-notes-reading = Reading both folders…
sync-notes-compare = Compare
sync-notes-go = Synchronise
sync-notes-matched = { $n ->
    [one] 1 photo on both sides
   *[other] { $n } photos on both sides
}
sync-notes-nothing = Nothing to synchronise
sync-notes-write-here = { $n ->
    [one] 1 rating to write in this folder
   *[other] { $n } ratings to write in this folder
}
sync-notes-write-there = { $n ->
    [one] 1 rating to write in the other folder
   *[other] { $n } ratings to write in the other folder
}
sync-notes-clashes = { $n ->
    [one] 1 clashing rating, left as it is
   *[other] { $n } clashing ratings, left as they are
}
sync-notes-clashes-tip = Ratings that differ on both sides. Their images will be selected in the grid; to settle them, choose the folder that is the reference.
sync-notes-unmatched = { $n ->
    [one] 1 photo unmatched
   *[other] { $n } photos unmatched
}
sync-notes-unmatched-tip = Only here: { $here }. Only there: { $there }. Same name but another file: { $different }.
sync-notes-writing = Writing: { $done } / { $total }
sync-notes-done = Ratings written: { $here } here, { $there } there.
sync-notes-done-clashes = { $n ->
    [one] 1 clashing rating, selected in the grid.
   *[other] { $n } clashing ratings, selected in the grid.
}
sync-notes-done-errors = { $n ->
    [one] 1 error
   *[other] { $n } errors
} ({ $name }: { $error }).
sync-notes-stopped = Stopped before the end.
sync-notes-what-notes = Ratings
sync-notes-what-developments = Developments
sync-notes-what-developments-tip = The sidecars of the development programs (darktable and its clones, RapidRAW, RawTherapee, ART, greycard) are copied to the other side. The ratings there stay.
sync-notes-dev-here = { $n ->
    [one] 1 development to copy into this folder
   *[other] { $n } developments to copy into this folder
}
sync-notes-dev-there = { $n ->
    [one] 1 development to copy into the other folder
   *[other] { $n } developments to copy into the other folder
}
sync-notes-dev-clashes = { $n ->
    [one] 1 different development, left as it is
   *[other] { $n } different developments, left as they are
}
sync-notes-dev-clashes-tip = Developed differently on both sides: a development cannot be merged. To settle them, choose the folder that is the reference.
sync-notes-dev-left = { $n ->
    [one] 1 development missing from the reference folder, left
   *[other] { $n } developments missing from the reference folder, left
}
sync-notes-dev-left-tip = Nothing is ever deleted.
sync-notes-dev-older = { $n ->
    [one] 1 more recent development will be replaced
   *[other] { $n } more recent developments will be replaced
}
sync-notes-dev-older-tip = The development of the receiving folder looks more recent than the one copied over it: { $names }. It is kept in the backup.
sync-notes-dev-same = { $n ->
    [0] No development the same on both sides
    [one] 1 development the same on both sides
   *[other] { $n } developments the same on both sides
}
sync-notes-dev-same-tip = Ratings do not count: only the development is compared.
sync-notes-done-developments = Developments copied: { $here } here, { $there } there.
