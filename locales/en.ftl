# Engine and command-line catalogue — English.
# Every identifier must also exist in fr.ftl (checked by the tests).

images-count = { $n ->
    [one] { $n } image
   *[other] { $n } images
}

# General messages
warning-prefix = warning: { $message }
instance-shared = another tri already uses the data folder { $dir }: settings, index and window state are shared, and the last one to save wins. For a separate trial, start tri with --config pointing to a file that sets its own [data] dir.

## Metadata

metadata-unreadable = unreadable file: { $error }
metadata-camera = Camera
metadata-lens = Lens
metadata-exposure = Exposure
metadata-bias = Compensation
metadata-bias-value = { $value } EV
metadata-mode = Mode
metadata-focal = Focal length
metadata-focal-equivalent = 35 mm equiv.: { $equivalent } mm
metadata-focal-value = { $focal } mm
metadata-flash = Flash
metadata-flash-fired = fired
metadata-flash-not-fired = did not fire
metadata-date = Date
metadata-date-value = { $year }-{ $month }-{ $day } { $time }
metadata-dimensions = Dimensions
metadata-dimensions-value = { $width } × { $height }
metadata-dimensions-note = { $mpx } MP
metadata-file = File
metadata-iptc-creator = Author
metadata-iptc-copyright = Copyright
metadata-iptc-usage-terms = Terms
metadata-iptc-web-statement = Terms address
metadata-iptc-credit = Credit
metadata-iptc-title = Title
metadata-iptc-caption = Caption
metadata-iptc-city = City
metadata-iptc-state = State
metadata-iptc-country = Country
metadata-size-kb = { $size } kB
metadata-size-mb = { $size } MB
program-manual = Manual
program-normal = Program
program-aperture = Aperture priority
program-shutter = Shutter priority
program-creative = Creative (depth of field)
program-action = Action (fast shutter)
program-portrait = Portrait
program-landscape = Landscape

## Errors

raw-init-failed = libraw_init failed
raw-invalid-path = path cannot be passed to LibRaw: { $path }
raw-libraw-error = LibRaw error { $code }: { $message }
raw-cancelled = LibRaw processing cancelled
raw-empty-image = LibRaw returned an empty image without an error code
raw-no-mosaic = RAW without a colour filter mosaic (linear DNG, Foveon)
raw-unsupported-image = unsupported image (type { $kind }, { $colors } channels, { $bits } bits)
flat-read-failed = cannot read: { $error }
flat-decode-failed = cannot decode: { $error }
flat-heif-not-compiled = HEIF not supported (built without "heif")
flat-heif-failed = cannot decode HEIF: { $error }
flat-heif-layout = libheif did not return 8-bit RGB
files-invalid-name = invalid name: "{ $name }"
files-exists = { $path } already exists
files-trash-failed = cannot move to trash: { $error }
files-launch-failed = cannot launch "{ $program }": { $error }
files-not-a-directory = { $path } is not a folder
files-same-folder = the images are already in { $path }
files-mismatch = copy of { $path } differs from the original (nothing was kept)
files-into-itself = cannot put { $path } inside itself
files-changed = { $path } changed in the meantime: nothing was done
files-not-in-trash = { $path } is no longer in the trash
history-notes-changed = { $name }: ratings changed elsewhere since (nothing was changed)
history-missing = { $name } cannot be found (moved or deleted elsewhere)
history-modified = { $name } was modified elsewhere since (nothing was changed)
history-nothing = nothing to undo
history-trash-one = { $name } moved to the trash
history-create-dir = folder { $name } created
history-adjust = adjustments: { $name }
history-adjust-many = adjustments of { $n } images
history-version-created = version “{ $version }” created: { $name }
history-version-changed = version “{ $version }” changed: { $name }
history-version-deleted = version “{ $version }” deleted: { $name }
history-version-default = default version “{ $version }”: { $name }
history-version-default-none = no default version: { $name }
history-stars = { $n ->
    [one] 1 star
   *[other] { $n } stars
}
history-accepted = accepted
history-rejected = rejected
history-no-flag = no flag
history-color-added = { $color }
history-color-removed = no { $color }
history-red = red
history-yellow = yellow
history-green = green
history-blue = blue
history-purple = purple
history-notes-one = { $what }: { $name }
history-notes-many = { $what }: { $n } images
history-rename = { $from } renamed to { $to }
naming-help = { $field ->
    [date] Capture date: 2026-11-14 · names and folders
    [time] Capture time: 153012 · names and folders
    [name] Original name, without extension: DSCF8158 · names and folders
    [n] Counter, in grid order; { "{" }n:3{ "}" } = 001 · names only (batch rename, export names)
    [folder] Folder name, in full: 2026-11-14_Bleu_Jaune · names and folders
    [folder_short] Folder name without its leading date: 2026-11-14_Bleu_Jaune gives Bleu_Jaune · names and folders
    [camera] Camera model: X-T4 · names and folders
   *[source] Each image's folder, in full: { "{" }source{ "}" }/export · export folders only
}
naming-unclosed = a { "{" } is never closed
naming-not-here = { "{" }{ $field }{ "}" } makes no sense here
naming-unknown = unknown field { "{" }{ $field }{ "}" } (fields: { $fields })
naming-width = invalid width { "{" }{ $field }{ "}" } (only the counter has one: { "{" }n:3{ "}" } = 001)
naming-missing = no { $field ->
    [date] capture date
    [time] capture time
    [camera] known camera
   *[other] { $field }
}
batch-rename-invalid = invalid name
batch-rename-taken = "{ $name }" already exists
batch-rename-twice = same name as another photo
history-rename-many = { $n } photos renamed
history-reset = Reset of “{ $name }”
history-copy-dir = folder { $name } copied to { $dest }
history-move-dir = folder { $name } moved to { $dest }
history-copy-dirs = { $n } folders copied to { $dest }
history-move-dirs = { $n } folders moved to { $dest }
history-copy = { $n ->
    [one] 1 image copied to { $dest }
   *[other] { $n } images copied to { $dest }
}
history-move = { $n ->
    [one] 1 image moved to { $dest }
   *[other] { $n } images moved to { $dest }
}
history-trash = { $n ->
    [one] 1 file moved to the trash
   *[other] { $n } files moved to the trash
}
history-developments = { $n ->
    [one] 1 development deleted
   *[other] { $n } developments deleted
}
config-invalid-toml = invalid TOML value: { $value }
config-not-a-section = “{ $section }” is not a section
preview-io = cannot access the file: { $error }
preview-no-embedded = no usable embedded preview
preview-cancelled = computation cancelled
scheduler-panic = internal error while computing: { $message }
preview-not-an-image = this level is not an image
exposure-unreadable = unreadable exposure data
cache-no-user-dir = user cache folder not found
xmp-io = XMP sidecar: { $error }
xmp-malformed = malformed XMP sidecar (left unchanged): { $error }
xmp-no-description = XMP sidecar without rdf:Description (left unchanged)
notes-conflict = ratings disagree between its sources (sidecars, image): resolve that first
embed-unsupported = this image format cannot carry ratings (JPEG, PNG, WebP, TIFF, HEIC only)
embed-io = ratings in the image: { $error }
strip-unreadable = unreadable file: metadata not removed
strip-unsupported = format not supported: metadata not removed (JPEG, PNG or TIFF only)
embed-write-failed = could not write the ratings into the image ({ $error }); a full copy is kept next to it: { $copy }
embed-verify-failed = the ratings read back from the image differ from those written
embed-malformed = malformed image, left as it is
embed-malformed-detail = malformed image, left as it is: { $error }
embed-bigtiff = TIFF over 4 GB (BigTIFF): ratings not written
embed-too-large = ratings too large for the image header
embed-compressed = compressed XMP in the PNG: ratings not written (nothing of it would be kept)
embed-heif-sequence = animated HEIF or image sequence: ratings not written
embed-xmp-not-utf8 = unreadable XMP in the image (not UTF-8), left as it is
settings-auto-or-integer = "auto" or a positive integer
offload-no-data-dir = data folder not found (no HOME)
offload-unnamed-file = file without a name
offload-verify-failed = the copy read back differs from the original (faulty medium?)
offload-copy-missing = copy missing or different: kept
offload-backup-missing = backup folder not found: { $path } (share not mounted?)
offload-backup-same = the backup cannot be the destination folder
offload-backup-failed = backup: { $error }
offload-backup-not-done = no backup: kept
places-home = Home folder
places-desktop = Desktop
places-documents = Documents
places-downloads = Downloads
places-pictures = Pictures
places-icloud = iCloud Drive
places-root = Root (/)
places-device = { $size } GB media
places-mount-unsupported = mounting a device only works on Linux and macOS
servers-unreachable = share unreachable: { $error }
servers-tool-missing = system tool not found: { $error }
servers-keyring-unavailable = no desktop keyring answers (Secret Service): { $error }
servers-keyring-none = the desktop has no default keyring
servers-keyring-dismissed = the desktop keyring stayed locked
servers-refused = the system refused the connection: { $error }
remote-unsupported = no local copy from a { $protocol } server
remote-cancelled = copy cancelled
remote-failed = copy failed: { $error }
servers-unsupported = { $system } cannot mount a { $protocol } server
servers-no-listing = { $system } cannot list the shares of a { $protocol } server: type the share name
servers-not-found = connected, but "{ $name }" is not among the mounted shares
servers-login-needed = the server asks for an account
servers-login-refused = user name or password refused
servers-host-unreachable = server unreachable: check its name, that it is on and on the same network
servers-share-missing = this share does not exist on the server: type the server name alone to see its shares
servers-other-account = Windows is already connected to this server with another account: disconnect it first (net use)
servers-question = the server asks a question: { $question }; connect once from the file manager first
remote-missing = folder not found or refused on the server
remote-sftp-keys = SFTP: SSH key login only (ssh-copy-id, or a key in ~/.ssh)
remote-sftp-host-key = SFTP: unknown server; connect once with ssh to accept its key
settings-defaults-used = { $warning }; default settings used
settings-defaults-but-dirs = { $warning }; default settings used, except the data and cache folders
settings-file-error = configuration { $path }: { $error }
settings-error-at = line { $line }, column { $column }
settings-error-expected = expected { $expected } (given: { $given })
settings-error-choice = "{ $value }" is not one of the choices: { $choices }
settings-error-unknown = unknown key "{ $name }"
settings-error-unknown-near = unknown key "{ $name }" (did you mean "{ $closest }"?)
settings-error-missing = missing key "{ $name }"
settings-error-duplicate = key given twice
settings-kind-unsigned = a whole number, zero or more
settings-kind-integer = a whole number
settings-kind-number = a number
settings-kind-boolean = true or false
settings-kind-text = a text in quotes
settings-kind-list = a list in brackets [ ]
settings-kind-section = a section

## Command line

cli-unknown-convention = unknown convention: { $value } (darktable or adobe)
cli-adjust-not-an-image = not an image: { $path }
cli-adjust-report = { $image }: exposure { $exposure } EV (correction { $correction }, creative { $creative }), balance { $kelvin } K, tint { $tint }, B&W { $mixer } → { $out }
cli-unknown-option = unknown option: { $option }
cli-extra-argument = extra argument: { $argument }
cli-cache = cache: { $path }
cli-cache-level = { $entries } entries  { $mib } MiB  (average { $average } KiB)
cli-previews-start = { $n } images ({ $raws } RAW), thumbnails { $thumbnail } px, previews { $standard } px, { $workers } light workers + 1 heavy, { $order ->
    [thumbnails] thumbnails first
   *[mixed] mixed
}
cli-previews-progress = thumbnails { $thumbnails }   camera render { $embedded }   histograms { $histograms }   previews { $previews } { $percent } %   { $seconds } s
cli-thumbnails-done = thumbnails done in { $time }
cli-embedded-done = camera previews done in { $time } (the whole folder can be browsed)
cli-all-done = done in { $time } ({ $ms } ms per image on average)
cli-failure = failure: { $error }
cli-trimmed = 1:1 limit: { $n } old entries removed ({ $mb } MB)
cli-offload-plan = { $card }: { $n } images ({ $known } already offloaded), { $ignored } other files ignored, { $mb } MB to copy
cli-nothing-to-copy = nothing to copy
cli-destination = destination: { $path }
cli-offload-backup = backup: { $path }
cli-offload-backed-up = backed up: { $n }
cli-offload-backup-progress = Backup: { $done } / { $total } files
cli-already-there = { $n } images already in the destination (skipped if identical)
cli-to-copy = to copy
cli-offload-session = session { $day }: { $n } images
cli-offload-no-session = no session “{ $day }” on the card (day YYYY-MM-DD, or YYYY-MM-DD_HHMM when the day has several)
cli-offload-forgot = { $n ->
    [0] nothing to forget: no image of the card in the history
    [one] { $n } image of the card forgotten from the history
   *[other] { $n } images of the card forgotten from the history
}
cli-offload-progress = { $done }/{ $total } files   { $mb }/{ $total_mb } MB
cli-rate-bad-stars = invalid number of stars: { $value } (0 to 5)
cli-rate-bad-color = unknown colour: { $value } (red, yellow, green, blue, purple or none)
cli-rate-bad-flag = unknown flag: { $value } (accept, reject or none)
cli-rate-one-color = one colour per photo: several colours need [xmp] multiple_colors = true
cli-rate-mixed-colors = { $value }: either colours that replace (red,blue) or additions and removals (+blue,-red), not both
cli-rate-not-an-image = not an image
cli-rate-written = { $mode ->
    [dry-run] to rate
   *[write] rated
}
cli-rate-summary = { $rated } images { $mode ->
    [dry-run] to rate
   *[write] rated
}, { $unchanged } unchanged, { $errors } errors
cli-rate-some-failed = some images were not rated
cli-error = error
cli-offload-out-of-space = no space left in { $path }: { $left } files still to copy ({ $mb } MB, { $free } MB free); stopping, they stay on the card
cli-offload-stopped-full = offload stopped: destination full
cli-offload-done = { $verified ->
    [yes] { $copied } copied and verified
   *[no] { $copied } copied
}, { $skipped } skipped, { $left } left on the card, { $errors } errors, in { $time }
cli-deleted = { $n } files deleted from the card
cli-not-deleted = not deleted
cli-offload-nothing-deleted = offload stopped: nothing deleted from the card
cli-ejected = card ejected
cli-eject-failed = cannot eject: { $error }
eject-not-a-drive = { $path }: not a drive letter
eject-busy = volume in use (a file open?): { $error }
cli-some-not-copied = some files were not copied
cli-exposure-header = file	source	headroom (EV)	clipped	crushed	time
cli-exposure-raw-source = RAW { $bits } bits, black { $black }, white { $white }
cli-error-detail = error: { $error }
cli-xmp-written = { $mode ->
    [dry-run] to write
   *[write] written
}
cli-xmp-conflict = conflict	{ $image }: ratings differ from the image sharing the same sidecar, skipped
cli-xmp-summary = { $n } images: { $written } sidecars { $mode ->
    [dry-run] to write
   *[write] written
}, { $unchanged } unchanged, { $conflicts } conflicts, { $errors } errors
cli-xmp-some-failed = some sidecars could not be converted
cli-unknown-sidecar = unknown sidecar format: { $value } (rapidraw, xmp or all)
cli-sidecar-rewritten = { $mode ->
    [dry-run] to rewrite
   *[write] rewritten
}
cli-sidecars-summary = { $n } images: { $created } sidecars { $mode ->
    [dry-run] to create
   *[write] created
}, { $rewritten } { $mode ->
    [dry-run] to rewrite
   *[write] rewritten
}, { $unchanged } left alone (already provided), { $skipped } skipped (unrated, or developments), { $errors } errors
cli-unknown-software = unknown software: { $value } (rapidraw, rawtherapee, art or darktable)
cli-sidecar-removed = { $mode ->
    [dry-run] to delete
   *[write] deleted
}
cli-sidecar-stripped = { $mode ->
    [dry-run] to rewrite without the development
   *[write] rewritten without the development
}
cli-sidecar-kept = kept (ratings missing from the XMP)
cli-remove-sidecars-summary = { $removed } sidecars { $mode ->
    [dry-run] to delete or rewrite
   *[write] deleted or rewritten
}, { $kept } kept (ratings missing from the XMP), { $developments } developments left (--developments to delete them too)
cli-embed-written = { $mode ->
    [dry-run] to write
   *[write] written
}
cli-embed-summary = { $n } images: ratings { $mode ->
    [dry-run] to write into { $written }
   *[write] written into { $written }
}, { $unchanged } unchanged, { $skipped } skipped (RAW and other formats), { $errors } errors
cli-embed-some-failed = some images could not receive their ratings
cli-import-written = { $mode ->
    [dry-run] to read
   *[write] read
}
cli-import-summary = { $n } images: ratings { $mode ->
    [dry-run] to read from { $written }
   *[write] read from { $written }
}, { $unchanged } unchanged (nothing written inside, or the same), { $skipped } skipped (RAW and other formats), { $errors } errors
cli-import-some-failed = the ratings of some images could not be read
cli-merged = merged
cli-conflict = conflict
cli-conflict-before = before
cli-conflicts-summary = { $n } images, { $conflicts } in conflict
cli-field-stars = stars
cli-field-flag = flag
cli-field-colors = colours
cli-flag-accepted = accepted
cli-flag-rejected = rejected
cli-rename-shared-copy = (copy: shared)
cli-delete-trash = trash:
cli-delete-permanent = deleted:
cli-delete-kept = kept (shared):
cli-delete-stripped = darktable development removed from:
cli-dry-run = (--dry-run: nothing was changed)
cli-export-unknown-profile = unknown export preset: { $profile } (presets: { $known })
cli-export-plan = export “{ $profile }” ({ $summary }) to { $dest }:
cli-export-libraw = Darktable missing (or --libraw): basic LibRaw rendering
cli-export-as-is-raw = the “{ $profile }” preset only applies to already developed images (applies_to): a RAW has no color space, its rendering needs one (another preset, or --embedded for its camera render)
cli-export-raw-only = the “{ $profile }” preset only applies to rendering a RAW (applies_to)
cli-export-passthrough = of which { $n } without recompression
cli-export-done = { $n ->
    [one] 1 file written
   *[other] { $n } files written
}
cli-export-failed = { $failed } images without a written file (unreadable by Darktable?)
cli-iptc-done = { $n ->
    [0] no image changed (out of { $total })
    [one] 1 image out of { $total } received the metadata
   *[other] { $n } images out of { $total } received the metadata
}
cli-iptc-unknown = unknown metadata set: "{ $id }" ([iptc.sets.<id>])
cli-iptc-empty = the set "{ $id }" is empty: fill it in [iptc.sets.{ $id }]
cli-some-not-done = { $n } images not processed
cli-groups-header = image	next	distance	gap (s)	with the pause
cli-groups-summary = { $n } images, { $groups } groups at threshold { $threshold } ({ $ms } ms per signature)
cli-cache-cleared = cache cleared ({ $level })
cli-cache-here = cache and tri's data kept in { $place }
cli-cache-released = cache and tri's data removed from { $place }
cli-cache-moved = { $n } entries moved
cli-reset-cache = cache: { $n } entries
cli-reset-data = tri's data: { $n } files
cli-reset-notes = ratings reset: { $n } images
cli-reset-versions = versions removed: { $n }
cli-reset-conflicts = { $n } images with conflicting ratings, left alone
cli-cache-move-failed = cannot move the cache: { $error }
cli-cache-all = all
cli-cache-folder-cleared = cache of { $folder } cleared ({ $level }): { $entries } entries, { $mib } MiB freed
cli-group = GROUP { $index } ({ $n } images)

## Sharpness (command line)

cli-sharpness-header = file	score	× folder	× neighbours	× stack	verdict	time
cli-sharpness-blurry = BLURRY
cli-sharpness-summary = { $n } images, median { $median }: { $blurry } blurry (below { $ratio } × the folder median, or { $neighbour_ratio } × that of the { $neighbours } neighbours on each side)

## Overlays
overlay-thirds = Thirds
overlay-golden = Golden ratio
overlay-spiral = Golden spiral
overlay-diagonals = Diagonals
overlay-bad-color = colour “{ $color }”: expected "#rrggbb"
overlay-bad-ratio = format “{ $ratio }”: expected width:height, for example "4:5"
overlay-bad-image = logo { $path } unreadable: { $error }

## Sending (plugins)
send-nothing = nothing to send
send-main-thread = cannot send outside the interface's main thread
send-unavailable = { $name } is not available on this machine
send-refused = { $name } refuses these files

## Rendering by a development program
develop-none = no development for this image
develop-unknown-engine = unknown development software: "{ $value }" (auto, darktable, rapidraw, rawtherapee, art)
develop-unavailable = { $engine } not found ([develop] { $id } setting)
develop-rapidraw-open = interface open: the command line export does not run at the same time, close it and try again
develop-greycard-no-version = this version is no longer in the .gcd (removed in Greycard?)
develop-rapidraw-black = all-black image: RapidRAW's interface is probably open, close it and try again
develop-killed = stopped by the system, probably out of memory: close other programs and try again
develop-failed = { $engine }: { $error }
develop-darktable-unknown-modules = this development uses modules this darktable ({ $version }) does not know: { $modules }. It was made with a newer darktable; install an up-to-date version (Flatpak, AppImage) or set it in the settings (Develop).
export-no-profile = no development to apply (no profile, or a profile holding only ratings)
export-bad-bits = export preset “{ $profile }”: { $bits } bits not possible in { $format }
export-bad-quality = export preset “{ $profile }”: quality { $quality } outside 1 to 100
export-format-unavailable = export preset “{ $profile }”: the { $format } format is not available on this machine (HEIC: macOS only)
export-heic-failed = could not convert to HEIC: { $reason }
export-bad-color = export preset “{ $profile }”: unknown color space “{ $value }”
export-bad-intent = export preset “{ $profile }”: unknown rendering intent “{ $value }”
export-needs-16-bits = export preset “{ $profile }”: “{ $color }” needs 16 bits or more (gradients break up in 8 bits), so 16-bit TIFF or PNG
export-libraw-color = export preset “{ $profile }”: the “{ $color }” color space needs Darktable (without Darktable: sRGB, Adobe RGB, ProPhoto, Rec709, Rec2020)
export-libraw-bits = export preset “{ $profile }”: 32-bit TIFF needs Darktable
preset-bad-ratio = preset “{ $preset }”: unknown ratio “{ $value }” (free, original, or w:h such as 9:16)
export-bad-icc = unreadable image color profile: no conversion possible (“JPEG as is” keeps it as it is)
export-version-empty = Darktable rendered nothing for this version

# Recherche d'une mise à jour (src/update.rs)
update-no-curl = curl not found ({ $error }): it makes the request
update-request-failed = check failed: { $error }
update-bad-answer = unreadable answer: { $error }
cli-update-available = New version: { $version }
   { $url }
cli-update-latest = You have the latest version ({ $version }).
update-build = Personal build ({ $commit }): not a released version.
update-nightly = Nightly build ({ $commit }): not a released version.
update-nightly-behind = { $count ->
    [one] The main branch has 1 more commit: it will be in the next nightly build.
   *[other] The main branch has { $count } more commits: they will be in the next nightly build.
}
update-build-current = Up to date with the main branch.
update-build-behind = { $count ->
    [one] The main branch has 1 more commit: git pull, then rebuild.
   *[other] The main branch has { $count } more commits: git pull, then rebuild.
}
update-build-unknown = Cannot compare with the main branch (unknown commit, or not pushed yet).
update-nothing-published = nothing published for this system

## Command line help (src/commands.rs, issue 441)
cli-usage-title = usage:
cli-usage-more = tri --help: every command explained, with its options and an example; common option: --config <file>
cli-help-intro = tri — RAW viewer for culling. Without options: the interface. From the command line:
cli-help-example = example:
cli-help-common = common option:
cli-theme-folder = Folder and previews
cli-theme-notes = Ratings
cli-theme-files = Files
cli-theme-export = Export
cli-theme-offload = Offload
cli-theme-analysis = Analyses
cli-theme-cache = Cache and data
cli-theme-other = Other
cli-ph-what = what
cli-ph-day = day (YYYY-MM-DD)
cli-ph-folder = folder
cli-ph-template = template
cli-ph-image = image
cli-ph-images = images
cli-ph-name = name
cli-ph-card = card
cli-ph-root = root
cli-ph-preset = preset
cli-ph-set = set
cli-ph-reference = reference
cli-ph-level = level
cli-ph-file = file
cli-ph-destination = destination
cli-cmd-list = Lists the images of the folder, by kind.
cli-cmd-previews = Computes the folder's thumbnails, previews and analyses in the background, with progress.
cli-cmd-convert-xmp = Copies the ratings into the sidecars of the other convention (darktable: IMAGE.RAF.xmp, Adobe: IMAGE.xmp).
cli-cmd-sidecars = Creates the missing sidecars of rated photos, for software used only now and then.
cli-cmd-remove-sidecars = Deletes the sidecars of software you no longer use: the rating-only ones, its developments with --developments; never the XMP.
cli-cmd-embed-notes = Writes the ratings into the images themselves (JPEG, PNG, WebP, TIFF, HEIC; RAW files are skipped).
cli-cmd-import-notes = Copies into the sidecars the ratings written in the images (changed in other software).
cli-cmd-conflicts = Lists the images whose rating sources disagree, and the merges made.
cli-cmd-rename = Renames the image (extension kept), its RAW+JPEG pair and its sidecars.
cli-cmd-delete = Moves the images, their pairs and their sidecars to the trash.
cli-cmd-copy = Copies or moves the images (or a whole folder), their pairs and their sidecars; verified copies.
cli-cmd-reveal = Shows the image in the file manager.
cli-cmd-edit = Opens the images in the external editor ([files] editor).
cli-cmd-export = Exports the images with an export preset (darktable if installed, LibRaw otherwise).
cli-cmd-iptc = Puts the creation metadata of a set ([iptc.sets.<id>]: author, copyright…): a RAW in its sidecar, a JPEG or a TIFF in the file, without recompression.
cli-cmd-adjust = Matches the exposure and balance of the images to the first one (the reference) and writes the result.
cli-cmd-offload = Offloads a card: verified copy of the new images to the session folder.
cli-cmd-exposure = Exposure of each image: headroom before clipping, clipped and crushed pixels.
cli-cmd-metadata = Shooting metadata of each image.
cli-cmd-sharpness = Sharpness score of each image, and the blurry ones.
cli-cmd-groups = Groups similar images into stacks.
cli-cmd-compute = Computes only what is chosen for the folder, cached as in the interface: previews (thumbnails and camera previews), raw (RAW renders), exposure (histograms), sharpness, signatures (stack signatures), colours-camera, colours-raw, colours-darktable, colours-rapidraw, colours-rawtherapee, colours-art.
cli-opt-recreate = computes again even what is already cached
cli-compute-summary = { $kind }: { $computed } computed, { $cached } already cached, { $failed } failed ({ $seconds } s)
cli-compute-bad-kind = unknown computation: "{ $kind }" (previews, raw, exposure, sharpness, signatures, colours-camera, colours-raw, colours-darktable…)
cli-cmd-colours = Colour palette of each image (main colours and their share).
cli-opt-source = palette source: camera (camera JPEG, default), raw (raw LibRaw data), darktable, rapidraw, rawtherapee or art (renders of its developments already made)
cli-palette-header = palettes (source: { $source }): file, colours and their share, time
cli-palette-summary = { $n } palettes
cli-opt-find = "contains these colours": #rrggbb separated by commas, the most important first; then the images that contain them all, best first, with the share of each colour (tolerance: --threshold, otherwise [colours] colour_radius)
cli-opt-hierarchical = with --find: the first colour counts the most ([colours] colour_hierarchy)
cli-opt-mean = with --find: the average colour of each image compared with the first colour (mostly hue and saturation, [colours] mean_lightness)
cli-opt-posterize = palette view: each image in K colours (1: its average colour), written to --to (NAME-pK.jpg)
cli-opt-perceived = in perceived colours, adapted to the light of the surround: the palettes, --find and --posterize (NAME-pKv.jpg)
cli-ph-colours = colours
cli-colours-bad = unreadable colour: "{ $colour }" (#rrggbb)
cli-colours-header = { $n } images contain these colours: file, cost, share of each colour
cli-palette-bad-source = unknown palette source: "{ $source }" (camera, raw, darktable, rapidraw, rawtherapee or art)
cli-cmd-clear-cache = Clears the cache (one level or all); with a folder, only its images.
cli-cmd-cache-usage = Size of the cache, by level.
cli-cmd-purge = Cleans up according to [purge]: offload history, cache and sorting data of folders that are gone or not opened for a long time.
cli-purge-done = Cleaned up: { $history } offload history entries archived, { $entries } cache entries deleted ({ $mb } MB), sorting data of { $folders } gone folders deleted.
cli-purge-would = Dry run: { $history } offload history entries to archive, { $entries } cache entries to delete ({ $mb } MB), sorting data of { $folders } gone folders to delete.
cli-cmd-cache-here = Keeps the cache and tri's data in the folder (--cache-here), or gives them back to the user's cache (--cache-user).
cli-cmd-reset = Removes from the folder the cache, tri's data, the ratings or the versions.
cli-cmd-check-update = Looks for a newer version (on request only).
cli-ph-color = colour
cli-cmd-rate = Rates the images (without images: the list on standard input); the RAW+JPEG pair and the main developments follow.
cli-opt-stars = stars, 0 to 5
cli-opt-color = colours: red, yellow, green, blue, purple; red,blue replaces, +blue adds, -red removes, none clears
cli-opt-flag = flag: accept, reject or none
cli-opt-raw = RAW only
cli-opt-flat = flat images only (JPEG, TIFF, PNG, HEIC…)
cli-opt-depth = depth of subfolders (1: the folder alone)
cli-opt-side = long side of the previews, in pixels
cli-opt-adjust-side = long side of the written image, in pixels
cli-opt-thumb = side of the thumbnails, in pixels
cli-opt-workers = number of light computations in parallel
cli-opt-mixed = previews without waiting for all thumbnails
cli-opt-cache = cache folder, instead of the settings' one
cli-opt-dry-run = shows what would be done, without changing anything
cli-opt-remove-sidecars-developments = also deletes its developments (clones, virtual copies, profiles; darktable's main development taken out of its XMP, ratings kept)
cli-opt-rewrite = also rewrites the ratings of existing sidecars
cli-opt-permanent = permanent deletion, no trash
cli-opt-no-cache = without carrying the previews already computed (`[files] carry_cache`)
cli-opt-to = destination folder
cli-opt-offload-to = root of the sessions (default: [offload] destination)
cli-opt-export-to = folder, instead of the preset's
cli-opt-export-name = file names, a template ({"{"}name{"}"}, {"{"}date{"}"}, {"{"}n{"}"}…), instead of the preset's
cli-opt-libraw = LibRaw rendering, even with darktable installed
cli-opt-embedded = the camera JPEG
cli-opt-adjust-embedded = starts from the camera JPEG rather than the RAW rendering
cli-opt-passthrough = JPEG without recompression when possible
cli-opt-ev = exposure correction in EV, or auto
cli-opt-neutral = neutralised balance: the whole image (auto) or an area in fractions
cli-opt-kelvin = balance in kelvins (and tint), or a preset
cli-opt-creative-ev = creative exposure shift, in EV
cli-opt-warmth = creative warmth shift
cli-opt-tint = creative tint shift
cli-opt-contrast = contrast, in percent
cli-opt-saturation = saturation, in percent
cli-opt-mono = black and white: a preset or three percentages r,g,b
cli-opt-folder = name of the session folder (default: YYYY-MM-DD)
cli-opt-backup = root folder where every file is also backed up (it must exist)
cli-opt-session = only one session of the card (the day, or the day and start time when it has several: YYYY-MM-DD_HHMM)
cli-opt-forget = forgets that the card was offloaded (history only, the copies stay)
cli-opt-raw-only = leaves the JPEGs on the card
cli-opt-previews = then computes thumbnails and previews
cli-opt-delete-copied = deletes the copied and verified files from the card
cli-opt-delete-left = also deletes the JPEGs left by --raw-only
cli-opt-eject = ejects the card at the end
cli-opt-threshold = similarity threshold (higher: larger stacks)
cli-opt-config = settings file (default: the system location)

## Synchronising the ratings of two copies of a folder (#750)
sync-same-folder = both folders are the same
cli-cmd-sync-notes = Synchronises the ratings of two copies of a folder, and their developments with --what: merged, or --trust to say which one is the reference. Photos are not copied, nothing is deleted.
cli-opt-trust = the copy that is the reference: here (the first folder) or there (the second); without it, merge
cli-sync-here = ratings written here
cli-sync-there = ratings written there
cli-sync-both = ratings written on both sides
cli-sync-clash = clashing ratings
cli-sync-missing = photo missing on one side
cli-sync-different = another file
cli-sync-summary = { $matched } photos on both sides, { $missing } unmatched; ratings: { $here } to write here, { $there } to write there, { $clashes } clashing
cli-opt-what = what is synchronised: notes, developments, or both separated by a comma; without it, the ratings
cli-sync-dev-here = development copied here
cli-sync-dev-there = development copied there
cli-sync-dev-clash = different developments
cli-sync-dev-left = development left
cli-sync-dev-older = warning, replaces a more recent development
cli-sync-dev-summary = developments: { $same } the same, { $here } to copy here, { $there } to copy there, { $clashes } different, { $left } left
cli-sync-backup = previous sidecars kept in { $path }
cli-sync-some-failed = some ratings could not be written
