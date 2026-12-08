// Flashpad — minimal text and Markdown editor.
// Priority #1: instant startup (no unnecessary plugins, no lazy initialization).
// Priority #2: closing the window ends the process; nothing stays in the background.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// Process start time, used to measure the time until "ready".
static T0: OnceLock<Instant> = OnceLock::new();

/// true once the UI has loaded and is listening for events.
static PAGE_READY: AtomicBool = AtomicBool::new(false);

/// Paths received from the command line or odoc events before the UI was ready.
struct PendingOpen(Mutex<Vec<String>>);

/// Startup options from the command line, read once by the UI.
struct StartupOpts {
    demo: bool,
    lang: Option<String>,
}

const USAGE: &str = "\
Flashpad: a text and Markdown editor that opens instantly.

Usage: flashpad [options] [files...]

Options:
  --demo         open with made-up documents (reads nothing from disk)
  --lang <code>  interface language: en or es (default: system language)
  -V, --version  print the version and exit
  -h, --help     print this help and exit

Environment:
  FLASHPAD_LANG  same as --lang
";

/// What the command line asks for.
#[derive(Debug, Default, PartialEq)]
struct Cli {
    paths: Vec<String>,
    demo: bool,
    lang: Option<String>,
    version: bool,
    help: bool,
}

/// Parses the arguments (without the program name). Unknown options are ignored,
/// as are the "-psn_..." ones old macOS versions pass; paths are kept as given.
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Cli {
    let mut cli = Cli::default();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--demo" => cli.demo = true,
            "-V" | "--version" => cli.version = true,
            "-h" | "--help" => cli.help = true,
            "--lang" => cli.lang = it.next(),
            a if a.starts_with("--lang=") => cli.lang = Some(a["--lang=".len()..].to_string()),
            a if a.starts_with('-') => {}
            _ => cli.paths.push(arg),
        }
    }
    cli
}

/// Delivers paths to the UI; if it has not loaded yet, queues them until loading finishes.
fn deliver_paths(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    if PAGE_READY.load(Ordering::SeqCst) {
        let _ = app.emit("open-paths", &paths);
    } else {
        app.state::<PendingOpen>().0.lock().unwrap().extend(paths);
    }
}

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| e.to_string())
}

#[tauri::command]
fn pick_open_files(
    app: AppHandle,
    filter_name: Option<String>,
    all_name: Option<String>,
) -> Option<Vec<String>> {
    let files = app
        .dialog()
        .file()
        .add_filter(
            filter_name.as_deref().unwrap_or("Text and code"),
            EXTENSIONS,
        )
        .add_filter(all_name.as_deref().unwrap_or("All files"), &["*"])
        .blocking_pick_files()?;
    Some(
        files
            .into_iter()
            .filter_map(|f| f.into_path().ok())
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
    )
}

#[tauri::command]
fn pick_save_path(
    app: AppHandle,
    file_name: Option<String>,
    filter_name: Option<String>,
) -> Option<String> {
    let mut builder = app.dialog().file().add_filter(
        filter_name.as_deref().unwrap_or("Text and code"),
        EXTENSIONS,
    );
    if let Some(name) = file_name {
        builder = builder.set_file_name(name);
    }
    builder
        .blocking_save_file()?
        .into_path()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

/// The only sanctioned way to quit the app: it terminates the process entirely.
#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn startup_ready(app: AppHandle) {
    eprintln!(
        "[flashpad] ready (IPC) in {:?}",
        T0.get().unwrap().elapsed()
    );
    show_main_window(&app);
}

/// The window starts hidden (tauri.conf.json: "visible": false) and is shown once
/// the UI has painted its tabs, so no blank box appears while WebKit starts.
/// Idempotent: it may be called several times.
fn show_main_window(app: &AppHandle) {
    static SHOWN: AtomicBool = AtomicBool::new(false);
    if SHOWN.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Asked by the UI on startup, BEFORE it creates the "untitled" tab, so opening a
/// file never shows an empty tab that then disappears.
/// Returns (paths to open, demo mode, language from --lang / FLASHPAD_LANG).
#[tauri::command]
fn take_startup(
    pending: State<'_, PendingOpen>,
    opts: State<'_, StartupOpts>,
) -> (Vec<String>, bool, Option<String>) {
    let paths = pending.0.lock().unwrap().drain(..).collect();
    (paths, opts.demo, opts.lang.clone())
}

/// Text extensions Flashpad opens, by category. This is the same list as
/// `OPENABLE_EXTS` in dist/index.html and the groups in tauri.conf.json and
/// scripts/macos-app.sh; keep them in sync. Only checked when paths arrive
/// (CLI, odoc, re-launch) and in the dialogs: never at startup.
const EXTENSIONS: &[&str] = &[
    // Markdown
    "md",
    "markdown",
    "mdown",
    "mkd",
    "mdx",
    // Config and data
    "json",
    "jsonc",
    "json5",
    "yaml",
    "yml",
    "toml",
    "xml",
    "ini",
    "cfg",
    "conf",
    "config",
    "properties",
    "env",
    "csv",
    "tsv",
    "editorconfig",
    "gitignore",
    "gitattributes",
    "gitconfig",
    "gitmodules",
    "dockerignore",
    "npmrc",
    "nvmrc",
    "prettierrc",
    "eslintrc",
    "babelrc",
    "stylelintrc",
    "htaccess",
    "lock",
    "desktop",
    "service",
    "timer",
    "socket",
    // Web
    "html",
    "htm",
    "css",
    "scss",
    "sass",
    "less",
    "styl",
    "js",
    "mjs",
    "cjs",
    "ts",
    "mts",
    "cts",
    "jsx",
    "tsx",
    "vue",
    "svelte",
    "astro",
    "hbs",
    "ejs",
    "pug",
    // Source code
    "py",
    "pyi",
    "ipynb",
    "rb",
    "rake",
    "erb",
    "haml",
    "go",
    "rs",
    "c",
    "h",
    "cpp",
    "cc",
    "cxx",
    "hpp",
    "hh",
    "cs",
    "java",
    "kt",
    "kts",
    "scala",
    "groovy",
    "gradle",
    "swift",
    "m",
    "mm",
    "dart",
    "lua",
    "pl",
    "pm",
    "php",
    "r",
    "jl",
    "ex",
    "exs",
    "erl",
    "hrl",
    "hs",
    "clj",
    "cljs",
    "cljc",
    "edn",
    "fs",
    "fsi",
    "fsx",
    "zig",
    "nim",
    "cr",
    "v",
    "sol",
    "proto",
    "graphql",
    "gql",
    "tf",
    "tfvars",
    "hcl",
    "bzl",
    "gemspec",
    "podspec",
    "prisma",
    "sql",
    "asm",
    "s",
    "vb",
    // Scripts
    "sh",
    "bash",
    "zsh",
    "fish",
    "ksh",
    "ps1",
    "psm1",
    "psd1",
    "bat",
    "cmd",
    "command",
    "bashrc",
    "zshrc",
    "profile",
    "bash_profile",
    "inputrc",
    // Text
    "txt",
    "log",
    "patch",
    "diff",
    "rst",
    "adoc",
    "org",
    "tex",
    "bib",
    "nix",
];

/// Files Flashpad opens by name, without an extension (Makefile, LICENSE…).
const BASENAMES: &[&str] = &[
    "makefile",
    "dockerfile",
    "justfile",
    "jenkinsfile",
    "vagrantfile",
    "gemfile",
    "rakefile",
    "procfile",
    "brewfile",
    "license",
    "licence",
    "copying",
    "readme",
    "notice",
    "contributing",
    "changelog",
    "authors",
    "codeowners",
    "config",
];

fn is_openable(path: &str) -> bool {
    let p = Path::new(path);
    if !p.is_file() {
        return false;
    }
    let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    // ".gitignore" counts as extension "gitignore", same as in the UI.
    if let Some((_, ext)) = name.rsplit_once('.') {
        if EXTENSIONS.iter().any(|e| e.eq_ignore_ascii_case(ext)) {
            return true;
        }
    }
    BASENAMES.iter().any(|n| n.eq_ignore_ascii_case(name))
}

fn main() {
    T0.get_or_init(Instant::now);
    let cli = parse_args(std::env::args().skip(1));
    if cli.help {
        print!("{USAGE}");
        return;
    }
    if cli.version {
        println!("flashpad {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let lang = cli.lang.or_else(|| std::env::var("FLASHPAD_LANG").ok());
    // In demo mode nothing from disk is opened.
    let pending: Vec<String> = if cli.demo {
        Vec::new()
    } else {
        cli.paths.into_iter().filter(|p| is_openable(p)).collect()
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(PendingOpen(Mutex::new(pending)))
        .manage(StartupOpts {
            demo: cli.demo,
            lang,
        })
        .invoke_handler(tauri::generate_handler![
            read_file,
            write_file,
            pick_open_files,
            pick_save_path,
            quit_app,
            startup_ready,
            take_startup
        ])
        .setup(|_app| {
            eprintln!(
                "[flashpad] setup         in {:?}",
                T0.get().unwrap().elapsed()
            );
            // Safety net: if the UI fails and never calls startup_ready,
            // the window is shown anyway.
            let handle = _app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let h = handle.clone();
                let _ = handle.run_on_main_thread(move || show_main_window(&h));
            });
            // Windows/Linux: opening another .md routes it to this window.
            #[cfg(not(target_os = "macos"))]
            _app.handle()
                .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
                    let paths: Vec<String> = argv
                        .into_iter()
                        .skip(1)
                        .filter(|a| is_openable(a))
                        .collect();
                    deliver_paths(app, paths);
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.set_focus();
                    }
                }))?;
            Ok(())
        })
        // When the UI finishes loading, deliver the files that arrived earlier.
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                eprintln!(
                    "[flashpad] page loaded   in {:?}",
                    T0.get().unwrap().elapsed()
                );
                let app = webview.app_handle();
                PAGE_READY.store(true, Ordering::SeqCst);
                let paths: Vec<String> = app
                    .state::<PendingOpen>()
                    .0
                    .lock()
                    .unwrap()
                    .drain(..)
                    .collect();
                if !paths.is_empty() {
                    let _ = app.emit("open-paths", &paths);
                }
            }
        })
        .on_window_event(|window, event| {
            // Closing the window (red button / X) never leaves the app running:
            // the UI is asked about unsaved changes, then the process exits.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle();
                if app.emit("close-requested", ()).is_err() {
                    app.exit(0);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to build Flashpad")
        .run(|app, event| match event {
            // Cmd+Q or "Quit" in the menu go through the same confirmation flow.
            RunEvent::ExitRequested { code, api, .. } => {
                if code.is_none() {
                    api.prevent_exit();
                    if app.emit("close-requested", ()).is_err() {
                        app.exit(0);
                    }
                }
            }
            // macOS: double-clicking a .md in Finder while the app is already open.
            #[cfg(target_os = "macos")]
            RunEvent::Opened { urls, .. } => {
                let paths: Vec<String> = urls
                    .iter()
                    .filter_map(|u| u.to_file_path().ok())
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                deliver_paths(app, paths);
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("flashpad-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn temp_file(name: &str) -> std::path::PathBuf {
        // Exact name: extensionless files are detected by their basename.
        let p = temp_dir().join(name);
        std::fs::write(&p, "x").unwrap();
        p
    }

    fn args(v: &[&str]) -> Cli {
        parse_args(v.iter().map(|s| s.to_string()))
    }

    #[test]
    fn parses_flags_and_paths() {
        let cli = args(&["--demo", "--lang", "es", "a.md", "-psn_0_123", "b.txt"]);
        assert!(cli.demo);
        assert_eq!(cli.lang.as_deref(), Some("es"));
        assert_eq!(cli.paths, vec!["a.md", "b.txt"]);
        assert_eq!(args(&["--lang=en"]).lang.as_deref(), Some("en"));
        assert!(args(&["-V"]).version);
        assert!(args(&["--help"]).help);
        assert_eq!(args(&[]), Cli::default());
    }

    #[test]
    fn opens_known_text() {
        for name in [
            "a.md",
            "a.markdown",
            "x.json",
            "x.yaml",
            "Cargo.toml",
            "main.rs",
            "app.py",
            "style.css",
            "run.sh",
            "notes.txt",
            ".env",
            ".gitignore",
            "dot.eslintrc",
            "schema.graphql",
        ] {
            let p = temp_file(name);
            assert!(is_openable(p.to_str().unwrap()), "should open {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }

    #[test]
    fn opens_extensionless() {
        for name in ["Makefile", "Dockerfile", "LICENSE", "README", "config"] {
            let p = temp_file(name);
            assert!(is_openable(p.to_str().unwrap()), "should open {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }

    #[test]
    fn rejects_unknown() {
        for name in [
            "app.exe",
            "photo.png",
            "x.zip",
            "x.pdf",
            "a.desconocido",
            ".DS_Store",
        ] {
            let p = temp_file(name);
            assert!(!is_openable(p.to_str().unwrap()), "should not open {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }
}
