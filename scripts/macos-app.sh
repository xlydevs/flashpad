#!/bin/bash
# Empaqueta Flashpad.app (macOS) a partir del binario release.
# Uso: ./scripts/macos-app.sh
set -euo pipefail
cd "$(dirname "$0")/.."

echo "→ compilando (release)…"
(cd src-tauri && cargo build --release)

APP="Flashpad.app"
echo "→ ensamblando ${APP}…"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp src-tauri/target/release/flashpad "$APP/Contents/MacOS/flashpad"
cp src-tauri/icons/icon.icns "$APP/Contents/Resources/icon.icns"

cat > "$APP/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>es</string>
  <key>CFBundleExecutable</key><string>flashpad</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundleIdentifier</key><string>io.github.xlydevs.flashpad</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>Flashpad</string>
  <key>CFBundleDisplayName</key><string>Flashpad</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>10.15</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Documento Markdown</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>md</string>
        <string>markdown</string>
        <string>mdown</string>
        <string>mkd</string>
        <string>mdx</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Configuración y datos</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>json</string><string>jsonc</string><string>json5</string>
        <string>yaml</string><string>yml</string><string>toml</string>
        <string>xml</string><string>ini</string><string>cfg</string>
        <string>conf</string><string>config</string><string>properties</string>
        <string>env</string><string>csv</string><string>tsv</string>
        <string>editorconfig</string><string>gitignore</string>
        <string>gitattributes</string><string>gitconfig</string>
        <string>gitmodules</string><string>dockerignore</string>
        <string>npmrc</string><string>nvmrc</string><string>prettierrc</string>
        <string>eslintrc</string><string>babelrc</string><string>stylelintrc</string>
        <string>htaccess</string><string>lock</string><string>desktop</string>
        <string>service</string><string>timer</string><string>socket</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Web</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>html</string><string>htm</string><string>css</string>
        <string>scss</string><string>sass</string><string>less</string>
        <string>styl</string><string>js</string><string>mjs</string>
        <string>cjs</string><string>ts</string><string>mts</string>
        <string>cts</string><string>jsx</string><string>tsx</string>
        <string>vue</string><string>svelte</string><string>astro</string>
        <string>hbs</string><string>ejs</string><string>pug</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Código fuente</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>py</string><string>pyi</string><string>ipynb</string>
        <string>rb</string><string>rake</string><string>erb</string>
        <string>haml</string><string>go</string><string>rs</string>
        <string>c</string><string>h</string><string>cpp</string>
        <string>cc</string><string>cxx</string><string>hpp</string>
        <string>hh</string><string>cs</string><string>java</string>
        <string>kt</string><string>kts</string><string>scala</string>
        <string>groovy</string><string>gradle</string><string>swift</string>
        <string>m</string><string>mm</string><string>dart</string>
        <string>lua</string><string>pl</string><string>pm</string>
        <string>php</string><string>r</string><string>jl</string>
        <string>ex</string><string>exs</string><string>erl</string>
        <string>hrl</string><string>hs</string><string>clj</string>
        <string>cljs</string><string>cljc</string><string>edn</string>
        <string>fs</string><string>fsi</string><string>fsx</string>
        <string>zig</string><string>nim</string><string>cr</string>
        <string>v</string><string>sol</string><string>proto</string>
        <string>graphql</string><string>gql</string><string>tf</string>
        <string>tfvars</string><string>hcl</string><string>bzl</string>
        <string>gemspec</string><string>podspec</string><string>prisma</string>
        <string>sql</string><string>asm</string><string>s</string>
        <string>vb</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Scripts</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>sh</string><string>bash</string><string>zsh</string>
        <string>fish</string><string>ksh</string><string>ps1</string>
        <string>psm1</string><string>psd1</string><string>bat</string>
        <string>cmd</string><string>command</string><string>bashrc</string>
        <string>zshrc</string><string>profile</string><string>bash_profile</string>
        <string>inputrc</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Texto</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>txt</string><string>log</string><string>patch</string>
        <string>diff</string><string>rst</string><string>adoc</string>
        <string>org</string><string>tex</string><string>bib</string>
        <string>nix</string>
      </array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeIconFile</key><string>icon</string>
    </dict>
  </array>
</dict>
</plist>
EOF

echo "→ firmando (ad-hoc)…"
codesign --force --deep -s - "$APP"

echo "Listo: $APP"
echo "  open $APP                # arrancar"
echo "  open -a $APP archivo.py  # abrir cualquier texto/código"
