# Module `tri::send`: send plugins

Sending images somewhere: AirDrop first (macOS, what the user uses), then other
destinations as needed (synced folder, KDE Connect…). Planned for "after V1", brought
forward to 2026-10-19 to put the plugin architecture to the test.

## The trait and the list

`Sender`: `id` (short name), `action` (its action identifier), `name` (displayed),
`available` (on this machine), `send` (files) and `as_is` (what leaves as it is, see
below; by default a real JPEG). `senders()` lists them, `sender(id)` finds one.

**One path for everything that leaves** (2026-12-10): export to disk, AirDrop and Photos
go through the same export (presets, render, versions, sharpening); a send plugin only
receives ready files. Adding a destination means writing a `Sender` and adding it to
`senders()`: its action, its button in the right-click box (taken from the list) and the
preparation dialog follow; it still has to be added to `Action::ALL`, `keys.toml` and the
catalogues (a test checks that every plugin has its action). Each plugin is written in Rust
and compiled with `tri`: static traits and a list, as decided.

Its action in the interface is in the **plugin namespace**: `plugin.<id>.send`
(`plugin.airdrop.send`, `plugin.photos.send`). It has no default key: it is set in `[keys]` or the settings
window. It has a button (share icon) in the right-click box, and appears in the help,
only where the plugin is available. It applies to the selection (or the current image).

## AirDrop

The macOS share sheet (`NSSharingService`, "Send with AirDrop" service) called from Rust
with `objc2-app-kit`: the system shows the devices in range, the user chooses, the
sending happens in the background. AppKit interface: **main thread required**;
elsewhere, `send` refuses cleanly (checked by a test, since tests run in separate
threads). Checked by hand on 2026-10-19: the sheet opens, macOS accepts the files.
Outside macOS: unavailable.

## Photos (2026-12-10)

The files are handed to the macOS Photos application (`open -b com.apple.Photos`), which
imports them into the open library, like a drag and drop. No PhotoKit here: it would ask
for access to the library (#543, browsing Photos). Photos copies the files into its
library (Photos' default setting "Copy items to the Photos library"); if it is unticked,
Photos keeps a link to the prepared file, removed from the cache after
`share_keep_hours`: leave it ticked. Available on macOS when
`/System/Applications/Photos.app` exists. Tests never run the command (nothing written to
the real library): they check the command only. Button: two stacked prints (an icon
distinct from sharing).

## What is sent (feedback of 2026-11-30)

A RAW sent as it is could not be read on arrival (a phone does not read a RAF). Since
2026-12-10, a file **already in the sending preset's format** leaves as it is
(`Sender::as_is(path, format)`: an iPhone HEIC when it is HEIC, a JPEG when it is
JPEG); a JPEG is then converted directly (one lossy compression only). Before, only
**real JPEG files** were sent as they are. The rest
(RAW, development, TIFF, PNG, shown version) is first **exported**, then sent:

- a shown **version**: its crop, with its export preset if it has one;
- otherwise the sending preset, `[export] share_profile` (default: "Sharing", `share`,
  full size in sRGB, as **HEIC** on macOS since 2026-12-10: ~40% lighter, encoded by the
  system, metadata kept, see `export.md`);
- rendered as it is looked at, as for an export (the source shown in full screen,
  otherwise the grid's render).

The export goes to `<cache>/send/<timestamp>/`; when it ends (`poll_export`, main
thread), the written files go to the plugin. No export report, no end bubble, but a **dialog**
while preparing (feedback of 2026-11-30: the background task told nothing to someone who
does not know it): the system window will open when ready, a spinning wheel
and a progress bar (one or two photos: the bar hardly moves, the wheel shows work is
going on), "Move to
background" (Escape too; the sending goes on, the AirDrop window still opens at the end)
and "Cancel" (nothing is sent). Since
AirDrop reads the files in the background after control is returned, they stay
`[export] share_keep_hours` hours (24 by default), removed at the next sending.
