// Flashpad — editor mínimo de texto y Markdown.
// Prioridad #1: arranque instantáneo (sin plugins innecesarios, sin inicialización perezosa).
// Prioridad #2: cerrar la ventana = terminar el proceso, sin residir en segundo plano.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// Instante de arranque del proceso, para medir el tiempo hasta "listo".
static T0: OnceLock<Instant> = OnceLock::new();

/// true cuando la UI ya cargó y escucha eventos.
static PAGE_READY: AtomicBool = AtomicBool::new(false);

/// Rutas recibidas por línea de comandos o eventos odoc antes de que la UI estuviera lista.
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

/// Entrega rutas a la UI; si aún no cargó, las encola para entregarlas al terminar la carga.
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

/// Única forma autorizada de terminar la app: mata el proceso por completo.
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

/// La ventana nace oculta (tauri.conf.json: "visible": false) y se muestra cuando
/// la UI ya pintó sus pestañas, para no enseñar un recuadro en blanco mientras
/// arranca WebKit. Idempotente: puede llamarse varias veces.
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

/// Extensiones de texto que Flashpad abre, por categoría. Es la misma lista que
/// `OPENABLE_EXTS` en dist/index.html y los grupos de tauri.conf.json y
/// scripts/macos-app.sh; mantenlas sincronizadas. Solo se consulta al recibir
/// rutas (CLI, odoc, re-instancia) y en los diálogos: nunca en el arranque.
const EXTENSIONS: &[&str] = &[
    // Markdown
    "md",
    "markdown",
    "mdown",
    "mkd",
    "mdx",
    // Configuración y datos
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
    // Código fuente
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
    // Texto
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

/// Archivos que Flashpad abre por nombre, sin extensión (Makefile, LICENSE…).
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
    // ".gitignore" cuenta como extensión "gitignore", igual que en la UI.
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
            // Red de seguridad: si la UI falla y nunca llama a startup_ready,
            // la ventana se muestra igualmente.
            let handle = _app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let h = handle.clone();
                let _ = handle.run_on_main_thread(move || show_main_window(&h));
            });
            // Windows/Linux: reabrir con otro .md lo enruta a esta ventana.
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
        // Cuando la UI termina de cargar, entregamos los archivos que llegaron antes.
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
            // Cerrar la ventana (botón rojo / X) nunca deja la app viva:
            // se pregunta a la UI por cambios sin guardar y se sale del proceso.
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
            // Cmd+Q o "Salir" del menú pasan por el mismo flujo de confirmación.
            RunEvent::ExitRequested { code, api, .. } => {
                if code.is_none() {
                    api.prevent_exit();
                    if app.emit("close-requested", ()).is_err() {
                        app.exit(0);
                    }
                }
            }
            // macOS: doble clic en un .md (Finder) con la app ya abierta.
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
        // Nombre exacto: los archivos sin extensión se detectan por basename.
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
    fn abre_texto_conocido() {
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
            assert!(is_openable(p.to_str().unwrap()), "debería abrir {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }

    #[test]
    fn abre_sin_extension() {
        for name in ["Makefile", "Dockerfile", "LICENSE", "README", "config"] {
            let p = temp_file(name);
            assert!(is_openable(p.to_str().unwrap()), "debería abrir {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }

    #[test]
    fn rechaza_lo_desconocido() {
        for name in [
            "app.exe",
            "photo.png",
            "x.zip",
            "x.pdf",
            "a.desconocido",
            ".DS_Store",
        ] {
            let p = temp_file(name);
            assert!(!is_openable(p.to_str().unwrap()), "no debería abrir {name}");
            std::fs::remove_file(&p).unwrap();
        }
    }
}
