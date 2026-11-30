# Module `tri::send`: send plugins

Sending images somewhere: AirDrop first (macOS, what the user uses), then other
destinations as needed (synced folder, KDE Connect…). Planned for "after V1", brought
forward to 2026-10-19 to put the plugin architecture to the test.

## The trait and the list

`Sender`: `id` (short name), `name` (displayed), `available` (on this machine), `send`
(files). `senders()` lists them, `sender(id)` finds one. Each plugin is written in Rust
and compiled with `tri`: static traits and a list, as decided.

Its action in the interface is in the **plugin namespace**: `plugin.<id>.send`
(`plugin.airdrop.send`). It has no default key: it is set in `[keys]` or the settings
window. It has a button (share icon) in the right-click box, and appears in the help,
only where the plugin is available. It applies to the selection (or the current image).

## AirDrop

The macOS share sheet (`NSSharingService`, "Send with AirDrop" service) called from Rust
with `objc2-app-kit`: the system shows the devices in range, the user chooses, the
sending happens in the background. AppKit interface: **main thread required**;
elsewhere, `send` refuses cleanly (checked by a test, since tests run in separate
threads). Checked by hand on 2026-10-19: the sheet opens, macOS accepts the files.
Outside macOS: unavailable.

## What is sent (feedback of 2026-11-30)

A RAW sent as it is could not be read on arrival (a phone does not read a RAF). Only
**real JPEG files** are sent as they are (`sendable_as_is` in the interface). The rest
(RAW, development, TIFF, PNG, shown version) is first **exported**, then sent:

- a shown **version**: its crop, with its export preset if it has one;
- otherwise the sending preset, `[export] share_profile` (default: "Sharing", `share`,
  full-size sRGB JPEG, what any phone reads);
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
