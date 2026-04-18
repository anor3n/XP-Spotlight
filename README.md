# xp-spotlight

At the moment, there is no automated setup. Build it locally and bind the executable in XFCE.

## Requirements

- Rust and Cargo
- GTK 3 development packages
- XFCE 4 if you want to launch it from an XFCE keyboard shortcut

## Build

Open a terminal in the project directory

```bash
cargo build --release
```

The executable will be:

```text
target/release/xp-spotlight
```

## Run

Run the executable once:

```bash
./target/release/xp-spotlight
```

The first launch starts the resident instance and shows the launcher window.

Subsequent launches do not start a second UI. They send a message to the resident instance:

- if the launcher is hidden, it is shown
- if the launcher is visible, it is hidden

This gives it toggle behavior when the executable is bound to a key combination.

## XFCE keyboard shortcut

Open XFCE Settings > Keyboard > Application Shortcuts

Add:

- Command: `/full/path/to/target/release/xp-spotlight`
- Shortcut: choose the key combination you want

Example:

```text
/home/lenar/projs/window/target/release/xp-spotlight
```

## How search works

When the launcher opens, focus is placed in the text field.

Search results are built from:

- installed desktop applications from GIO app info
- executable names found in `$PATH`
- recent launches saved by the launcher

Matching prefers strong matches first, including:

- exact matches
- acronym matches such as `gc` -> `Google Chrome`
- token prefix matches
- ordered subsequence matches
- substring matches

Examples:

- `gc` matches `Google Chrome`
- `vsc` matches `Visual Studio Code`
- `gcs` matches `google-chrome-stable`

## Keyboard behavior

- `Up` and `Down` move the selection
- `Enter` launches the selected result
- `Escape` hides the launcher
- clicking away from the window hides the launcher

The text field keeps focus while navigating the results.

## Running shell commands

If the current input does not match any other result, the first result becomes:

```text
Run "<input>"
Shell command
```

Holding `Ctrl` also forces that shell command row to appear as the first result, even if other results exist.

Pressing `Enter` while that row is selected runs the input as a shell command.

## History

Successful launches are saved and shown again in search and in the default list.

Stored launch types:

- shell commands
- desktop applications by app id

History file location:

- `$XDG_STATE_HOME/xp-spotlight/recent-commands.txt`
- fallback: `~/.local/state/xp-spotlight/recent-commands.txt`

The launcher keeps up to 8 recent launches.

## Runtime socket

The resident instance listens on a Unix socket so later launches can toggle the existing window.

Socket location:

- `$XDG_RUNTIME_DIR/xp-spotlight.sock`
- fallback: `$TMPDIR/xp-spotlight.sock`
- fallback: system temp directory `xp-spotlight.sock`

## Notes

- the window is undecorated
- the launcher stays above normal windows
- the project currently focuses on UI and command/application launching only
