# Flashpad

Editor de texto y Markdown nativo para macOS, Windows y Linux. Abre y edita texto plano
de programación (Markdown, config, código fuente…) con un requisito por encima del resto:
**arrancar lo más rápido posible**.

```
Un archivo por pestaña · Cierre real (sin segundo plano) · Binario de ~3 MB · Listo en ~0,3-0,8 s
```

## Cómo está hecho

- **Tauri 2** (Rust) con el *webview del sistema* de cada plataforma: WKWebView en macOS,
  WebView2 en Windows y WebKitGTK en Linux. No se empaqueta ningún navegador (nada de Electron).
- **Frontend vanilla** en un único `dist/index.html` con CSS y JS inline: sin framework, sin
  bundler, sin red. El assets está embebido en el binario, así que arrancar es paginar ~3 MB.
- **Perfil release afinado** (`src-tauri/Cargo.toml`): `lto`, `codegen-units = 1`, `strip`,
  `panic = "abort"` y `opt-level = "s"` para minimizar tamaño y trabajo de carga.
- Arranque instrumentado: el binario escribe en stderr `[flashpad] listo (IPC) en …` (solo al
  lanzarlo desde terminal) con el tiempo desde `exec` hasta editor interactivo.

Medido en Apple Silicon, proceso en frío (como un usuario real): **~0,33-0,8 s** hasta
completamente interactivo según carga del sistema.

## Funciones

- Pestañas: una por archivo. Abrir dos veces el mismo archivo enfoca su pestaña, nunca la duplica.
- Edición con guarda en `Ctrl/Cmd+S`, *Guardar como* en `Ctrl/Cmd+Shift+S`, abrir en
  `Ctrl/Cmd+O`, nueva pestaña en `Ctrl/Cmd+T`, cerrar pestaña en `Ctrl/Cmd+W` (o clic medio).
- Buscador en el documento con `Ctrl/Cmd+F`: resalta todas las coincidencias, contador,
  siguiente/anterior con `Enter`/`Shift+Enter` o `Ctrl/Cmd+G`/`Ctrl/Cmd+Shift+G`, opción de
  distinguir mayúsculas (`Aa`) y `Esc` para cerrar dejando seleccionada la coincidencia actual.
  Reemplazar con `Ctrl/Cmd+Alt+F` (o el botón `›`): `Enter` reemplaza la actual y pasa a la
  siguiente, `Ctrl/Cmd+Enter` reemplaza todas; ambos se deshacen con `Ctrl/Cmd+Z`.
- Punto de "sin guardar" en la pestaña y en el título; confirmación antes de perder cambios.
- Abrir arrastrando archivos a la ventana; asociación de tipos de texto y código en el
  empaquetado (doble clic en Finder/Explorer lo abre en esta app): Markdown, config/datos
  (`json`, `yaml`, `toml`, `ini`…), web (`html`, `css`, `js`, `ts`…), lenguajes (`py`, `rs`,
  `go`, `c`…), scripts (`sh`, `ps1`…), texto (`txt`, `log`, `diff`…) y archivos sin
  extensión (`Makefile`, `Dockerfile`, `LICENSE`…). La lista vive en
  `EXTENSIONS`/`BASENAMES` de `src-tauri/src/main.rs` y se replica en `dist/index.html`,
  `tauri.conf.json` y `scripts/macos-app.sh`.
- Interfaz en español siguiendo la guía de estilo **xlyUI** (paleta y tipografías):
  fondo `#f7f7f5`, texto `#37352f`, acento `#2383e2`.
- **Cierre total**: cerrar la ventana o `Ctrl/Cmd+Q` termina el proceso. No hay tray, ni
  residen procesos en segundo plano. Si hay cambios sin guardar, pregunta antes de salir.

## Desarrollo

```bash
# compilar y arrancar (usa las dependencias del sistema, no necesita Node)
cd src-tauri && cargo run --release

# binario optimizado
cargo build --release   # → src-tauri/target/release/flashpad
```

## Empaquetar

### macOS (bundle .app con asociación de archivos)

```bash
./scripts/macos-app.sh   # genera Flashpad.app en la raíz del proyecto
```

Para un `.dmg` firmado, usa además `npx @tauri-apps/cli build`.

### Windows / Linux

Con WebView2 (viene de serie en Windows 10/11) o `libwebkit2gtk-4.1-dev` en Linux:

```bash
npx @tauri-apps/cli build    # .msi/.exe en Windows, .deb/.AppImage en Linux
```

La configuración de `tauri.conf.json` ya incluye iconos y `fileAssociations` para todos los
tipos soportados.
En Windows/Linux, `tauri-plugin-single-instance` agrupa las re-aperturas en la ventana
existente; en macOS lo hace el sistema vía eventos `odoc`.

## Estructura

```
dist/index.html        → UI completa (pestañas, editor, atajos, estilos xlyUI)
src-tauri/src/main.rs  → comandos Rust: leer/guardar, diálogos, cola de apertura, cierre total
src-tauri/tauri.conf.json
scripts/gen_icons.py   → iconos (png/icns/ico) desde diseño procedural
scripts/macos-app.sh   → empaqueta Flashpad.app con Info.plist y documentos .md
```
