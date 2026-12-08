# Flashpad

**Need to fix one line in a config file? Flashpad is open before you finish the thought.**

Flashpad is a plain text and Markdown editor built to start fast and get out of the way.
It is a tiny native app (about 4 MB) that uses the system web view instead of bundling
a browser. It runs locally: no account, no network, no telemetry.

[Español](README.es.md)

![Flashpad demo](docs/demo.gif)

## Features

- **Opens in a blink**: about 0.4 s to a usable editor on Apple Silicon.
- **Tabs, one per file**: opening a file that is already open focuses its tab.
- **Find and replace**: highlighted matches, a match counter, case toggle, and
  replacements you can undo with `Ctrl/Cmd+Z`.
- **Any text file**: Markdown, config, source code, scripts and logs, by drag and drop,
  command line or double click.
- **Really closes**: closing the window ends the process. Nothing stays in the
  background, and unsaved changes are confirmed first.
- **English and Spanish**: follows the system language, or pick one with `--lang`.

## Install

There are no prebuilt downloads yet, so you build it from source. You need
[Rust](https://rustup.rs) 1.77 or newer.

macOS:

```bash
git clone https://github.com/xlydevs/flashpad.git
cd flashpad
./scripts/macos-app.sh         # builds Flashpad.app in the project folder
cp -R Flashpad.app /Applications/
```

Windows and Linux (needs Node for the Tauri CLI; on Linux also `libwebkit2gtk-4.1-dev`):

```bash
npx @tauri-apps/cli build      # .msi/.exe on Windows, .deb/.AppImage on Linux
```

Try it without touching your files:

```bash
cd src-tauri && cargo run --release -- --demo
```

## Usage

```text
flashpad [options] [files...]

  --demo         open with made-up documents (reads nothing from disk)
  --lang <code>  interface language: en or es (default: system language)
  -V, --version  print the version and exit
  -h, --help     print this help and exit

  FLASHPAD_LANG  same as --lang
```

On macOS, `open -a Flashpad notes.md` opens a file in the running app.

Keys (`Cmd` on macOS, `Ctrl` elsewhere):

- `Cmd+O` open, `Cmd+S` save, `Cmd+Shift+S` save as
- `Cmd+T` new tab, `Cmd+W` close tab (or middle click)
- `Cmd+F` find, `Enter` / `Shift+Enter` next / previous, `Cmd+G` / `Cmd+Shift+G` too
- `Cmd+Alt+F` replace: `Enter` replaces one, `Cmd+Enter` replaces all
- `Esc` closes the find bar and keeps the current match selected
- `Cmd+Q` quit (macOS)

## How it works

Flashpad is a [Tauri 2](https://tauri.app) app. The window is the system web view
(WKWebView on macOS, WebView2 on Windows, WebKitGTK on Linux). The whole interface
is one `dist/index.html` with inline CSS and JavaScript: no framework, no bundler.
It is embedded in the binary, and the release profile is tuned for size (`lto`,
`opt-level = "s"`, `strip`). The window stays hidden until the interface is painted,
so you never see a blank frame.

Most of the startup time is the system starting its web view. The first launch after
a new build is slower (about 1 s) while macOS checks the new binary.

Files it opens:

| Kind | Extensions and names |
|---|---|
| Markdown | `md`, `markdown`, `mdown`, `mkd`, `mdx` |
| Config and data | `json`, `yaml`, `toml`, `xml`, `ini`, `env`, `csv`, `lock`, dotfiles like `.gitignore`… |
| Web | `html`, `css`, `scss`, `js`, `ts`, `jsx`, `tsx`, `vue`, `svelte`… |
| Source code | `py`, `rs`, `go`, `c`, `cpp`, `java`, `kt`, `swift`, `rb`, `php`, `sql`… |
| Scripts | `sh`, `bash`, `zsh`, `fish`, `ps1`, `bat`… |
| Text | `txt`, `log`, `diff`, `patch`, `rst`, `tex`… |
| No extension | `Makefile`, `Dockerfile`, `LICENSE`, `README`… |

The full list is `EXTENSIONS` and `BASENAMES` in `src-tauri/src/main.rs`. It is
repeated in `dist/index.html`, `tauri.conf.json` and `scripts/macos-app.sh`.

What it does not do: no syntax highlighting, no Markdown preview and no plugins.
Each of those would slow down startup, which is the point of the app.
It is tested on macOS. Windows and Linux builds pass CI but get less real use.

Privacy: Flashpad only reads the files you open and only writes when you save.

## Development

```bash
cd src-tauri
cargo run --release -- --demo    # run with demo documents
cargo test                       # Rust tests (temp files only)
cargo fmt --check && cargo clippy --all-targets -- -D warnings
python3 ../scripts/check_ui.py   # UI script parses, every string has a Spanish entry
```

Launched from a terminal, the binary prints its startup timings to stderr
(`[flashpad] ready (IPC) in …`).

The demo GIF is recorded from `--demo` data with `scripts/record_demo.sh`.

## License

[MIT](LICENSE)
