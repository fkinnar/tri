# Module `tri::instance`: two `tri` on the same machine

Added on 2026-12-10, at the user's request: when two `tri` run on the same machine (theirs
and a trial, a published version and a local build), you need to know **which is which**,
and not get in each other's way without knowing it.

## Which is which

- **The version**, small, right of the logo (`Build::short`, `src/update.rs`): a published
  version's number, a nightly build's date, the **branch and commit** of a build you
  compiled yourself (read by `build.rs`: `TRI_BRANCH`, `TRI_COMMIT_DATE`). No "build
  date": `build.rs` only reruns when HEAD moves, it would often be wrong; the commit date
  is on hover. `[gui] title_version` hides it.
- **`tri-gui --label <text>`**: the text in the window title ("tri — text": Dock,
  Cmd+Tab, taskbar) and in a **pill** right of the logo, its colour taken from the text
  (two labels, two colours, nothing to set). On hover, the instance's configuration, data
  and cache: you check at a glance that a trial is really isolated.

## Shared data

Two `tri` started without options share the configuration and the **data folder** (SQLite
index, window state, favourites, log…). Nothing forbids it, but the index locks up when
both write ("database is locked") and, elsewhere, the last one to save wins. XMP sidecars
are fine (reread before writing, changes made elsewhere detected).

`claim(folder)` takes a **system lock** (`File::try_lock`) on `tri.lock` in the data
folder, held while the application runs: released by the system on exit as on a crash,
never a stale lock. The second `tri` (`Claim::Shared`) carries on, but says so
**permanently in the status bar** ("data shared with another tri", details on hover) and
in the log. Lock impossible (read-only…): `Unknown`, nothing is said.

For a separate trial: `--config` pointing to a file that sets its own `[data] dir` (and
`--cache` if needed).
