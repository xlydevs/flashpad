# Flashpad

**¿Tienes que cambiar una línea de un archivo de configuración? Flashpad ya está abierto antes de que termines de pensarlo.**

Flashpad es un editor de texto plano y Markdown hecho para arrancar rápido y no estorbar.
Es una app nativa diminuta (unos 4 MB) que usa el visor web del sistema en vez de traer
un navegador entero. Funciona en local: sin cuenta, sin red y sin telemetría.

[English](README.md)

![Demo de Flashpad](docs/demo.gif)

## Funciones

- **Se abre en un instante**: unos 0,4 s hasta poder escribir en un Mac con Apple Silicon.
- **Pestañas, una por archivo**: si abres un archivo que ya está abierto, va a su pestaña.
- **Buscar y reemplazar**: resalta las coincidencias, las cuenta, distingue mayúsculas
  si quieres y los reemplazos se deshacen con `Ctrl/Cmd+Z`.
- **Cualquier archivo de texto**: Markdown, configuración, código, scripts y logs.
  Se abren arrastrándolos, desde la terminal o con doble clic.
- **Se cierra de verdad**: cerrar la ventana termina el proceso. No queda nada en segundo
  plano y, si hay cambios sin guardar, pregunta antes.
- **Inglés y español**: sigue el idioma del sistema, o elige con `--lang`.

## Instalación

Todavía no hay descargas compiladas, así que se compila desde el código. Necesitas
[Rust](https://rustup.rs) 1.77 o posterior.

macOS:

```bash
git clone https://github.com/xlydevs/flashpad.git
cd flashpad
./scripts/macos-app.sh         # genera Flashpad.app en la carpeta del proyecto
cp -R Flashpad.app /Applications/
```

Windows y Linux (hace falta Node para la CLI de Tauri; en Linux también `libwebkit2gtk-4.1-dev`):

```bash
npx @tauri-apps/cli build      # .msi/.exe en Windows, .deb/.AppImage en Linux
```

Para probarlo sin tocar tus archivos:

```bash
cd src-tauri && cargo run --release -- --demo
```

## Uso

```text
flashpad [opciones] [archivos...]

  --demo         abre documentos inventados (no lee nada del disco)
  --lang <code>  idioma de la interfaz: en o es (por defecto, el del sistema)
  -V, --version  muestra la versión y sale
  -h, --help     muestra la ayuda y sale

  FLASHPAD_LANG  igual que --lang
```

En macOS, `open -a Flashpad notas.md` abre un archivo en la app que ya está abierta.

Teclas (`Cmd` en macOS, `Ctrl` en el resto):

- `Cmd+O` abrir, `Cmd+S` guardar, `Cmd+Shift+S` guardar como
- `Cmd+T` pestaña nueva, `Cmd+W` cerrar pestaña (o clic central)
- `Cmd+F` buscar; `Enter` / `Shift+Enter` siguiente / anterior, también `Cmd+G` / `Cmd+Shift+G`
- `Cmd+Alt+F` reemplazar: `Enter` reemplaza una, `Cmd+Enter` todas
- `Esc` cierra el buscador y deja seleccionada la coincidencia actual
- `Cmd+Q` salir (macOS)

## Cómo funciona

Flashpad es una app de [Tauri 2](https://tauri.app). La ventana es el visor web del sistema
(WKWebView en macOS, WebView2 en Windows y WebKitGTK en Linux). Toda la interfaz es un único
`dist/index.html` con CSS y JavaScript dentro: sin framework y sin empaquetador. Va
incrustado en el binario, y el perfil release está ajustado para ocupar poco (`lto`,
`opt-level = "s"`, `strip`). La ventana no se muestra hasta que la interfaz está pintada,
así que nunca ves un recuadro en blanco.

Casi todo el tiempo de arranque es el sistema poniendo en marcha su visor web. La primera
vez que abres una compilación nueva tarda más (alrededor de 1 s) porque macOS revisa el
binario nuevo.

Archivos que abre:

| Tipo | Extensiones y nombres |
|---|---|
| Markdown | `md`, `markdown`, `mdown`, `mkd`, `mdx` |
| Configuración y datos | `json`, `yaml`, `toml`, `xml`, `ini`, `env`, `csv`, `lock`, archivos punto como `.gitignore`… |
| Web | `html`, `css`, `scss`, `js`, `ts`, `jsx`, `tsx`, `vue`, `svelte`… |
| Código | `py`, `rs`, `go`, `c`, `cpp`, `java`, `kt`, `swift`, `rb`, `php`, `sql`… |
| Scripts | `sh`, `bash`, `zsh`, `fish`, `ps1`, `bat`… |
| Texto | `txt`, `log`, `diff`, `patch`, `rst`, `tex`… |
| Sin extensión | `Makefile`, `Dockerfile`, `LICENSE`, `README`… |

La lista completa está en `EXTENSIONS` y `BASENAMES` de `src-tauri/src/main.rs`, y se
repite en `dist/index.html`, `tauri.conf.json` y `scripts/macos-app.sh`.

Lo que no hace: no colorea la sintaxis, no previsualiza Markdown y no tiene plugins.
Cada una de esas cosas haría más lento el arranque, que es la razón de ser de la app.
Está probado en macOS. Las compilaciones de Windows y Linux pasan la CI, pero se usan menos.

Privacidad: Flashpad solo lee los archivos que abres y solo escribe cuando guardas.

## Desarrollo

```bash
cd src-tauri
cargo run --release -- --demo    # arrancar con los documentos de demo
cargo test                       # tests de Rust (solo archivos temporales)
cargo fmt --check && cargo clippy --all-targets -- -D warnings
python3 ../scripts/check_ui.py   # el script de la UI compila y todo texto tiene traducción
```

Lanzado desde una terminal, el binario escribe sus tiempos de arranque en stderr
(`[flashpad] ready (IPC) in …`).

El GIF de demo se graba con datos de `--demo` mediante `scripts/record_demo.sh`.

## Licencia

[MIT](LICENSE)
