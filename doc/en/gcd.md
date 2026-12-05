# Module `tri::gcd` — greycard sidecars

[greycard](https://github.com/jessolmstead/greycard) (Rust, GPL-3.0, Linux / macOS /
Windows) keeps a photo's edit in a JSON file: `IMAGE.RAF.gcd`, beside the photo or in the
hidden `.greycard/` folder of the same folder. Read in greycard 0.13.1's code (schema 10)
on 2026-12-05 (#624).

## Location

`paths(image)`: both places (beside, then `.greycard/`). `find(image)`: the one that
exists, the newer if there are two (on a tie, the one beside), like greycard. Reading a
folder (`media`) also reads `.greycard/`; copying, moving, renaming or trashing a photo
takes its `.gcd` along, into its hidden folder if it was there
(`xmp::SidecarIndex::companions`, `files::name_in_folder`); the folder watch sees it too
(`watch`).

## Development or ratings only

greycard writes a `.gcd` **as soon as a photo is rated** (a `meta` block only), and an
export from its interface may record the default state in it. `is_development(json)`
only counts real edits: a `current` (the original's current state) that changes the
image, `snapshots`, or an edited version (`versions[].line`). Develop nothing on their
own: `version`, `process`, `placed_under`, `lift`, the learned denoiser's strength, the
lens turned off (greycard's own rule, `is_default_edit`), and the "stop marker"
`"history":[{"version":10}]` of older builds.

## Render key

`development_content(json)`: what is developed only (`current` of the original and of each
version), for the render's cache key (`develop::render_stamp`): a rating set in Greycard
(`meta`, `meta_at`, revisions, counters) or an export (`last_export`) does not make it "to
redo" (2026-12-05 feedback).

## Ratings

`parse` / `read`: the `meta` block (`rating` 0 to 5, `flag` `"pick"` / `"reject"`,
`label` `"red"`…, one colour). The `.gcd` is a **sidecar format** like the `.rrdata`
(`sidecars::Gcd`, `[sidecars.greycard] create`): read as a ratings source (silent without
a `meta` block, `has_meta`; one colour only, like the `.rrdata`), and **written** when
rating in `tri`, along with the photo's XMP (`greycard:Flag` for accepted / rejected, the
only one Greycard reads in an XMP, `[xmp.fields] greycard`).

**Why write it** (2026-12-05 feedback): Greycard keeps the photos it read in memory (its
grid does not re-read them, not even when the folder is re-read) and does not re-read an
XMP whose fingerprint it already has (`"xmp": {file, len, hash}`). **How** (`write`,
`apply`, recipe read in its code): a new revision at the end of `revisions` (32 unique
hex digits, the machine), `meta_at` for each changed field (`"<seconds> <revision>
<fingerprint of the old value>"`, BLAKE3 of the JSON, 8 digits: `4` → `e67a9c45`), `saved`
+ 1, and **the rest of the file untouched byte for byte** (only these values are replaced
in the text, `splice`; `floors` stays first). Greycard open on the photo then merges
rating by rating at its next save, the latest winning; its grid shows it only when going
to develop. A file from a newer Greycard (`floors` > 10) is not touched.

**Greycard deciding knowingly**: a `.gcd` carrying the current XMP's fingerprint was saved
while seeing `tri`'s rating (`saw_current_xmp`); its rating, even equal to the one
thought left behind, is taken (`reconcile.md`).

## Greycard versions (2026-12-05)

Greycard keeps the original and its **versions** in the same `.gcd` (`versions[]`: a
16-hex-digit id, a name, an edit of its own; not to be mixed up with `tri`'s versions, its
crops). `lines`: the original if edited, then each version; each is a development of its
own (`Copy::Virtual(id)`, `IMG@gc-<id>.RAF`), shown as “Greycard · Bright” with its name
(`Development::version_name`, read when the folder is scanned).

- **Render**: `greycard export --version-name`, which picks by name (the first if two
  versions share it): on the working copy only, the version gets a name of its own
  (`select_version`); the user's `.gcd` is not touched.
- **Export**: named as Greycard names its own, `photo-Bright`.
- **Ratings**: shared by the original and its versions, as in Greycard.
- **Deleting** a version: in Greycard (`tri` does not rewrite its version list, which
  Greycard merges across machines); deleting the original takes the `.gcd`.
- A version added, removed or renamed in Greycard reloads the photo's developments
  (`watch`); a rating, no. The render key (`development_content`) covers every line:
  editing a version also redoes the others' renders.

## Export

A Greycard development is exported by Greycard (full-size 16-bit sRGB TIFF, then finished
by `tri`): see “By Greycard” in `export.md`.

## Tests

`gcd.rs`: ratings read from `meta`, real edit or not (default state, marker, version,
snapshot), both locations. `files.rs`, `watch.rs`: the `.gcd` follows its photo, its hidden
folder is watched. `develop.rs`: finding greycard, the command, the working copy; real
render `#[ignore]` (`TRI_TEST_RAW`, greycard installed).
