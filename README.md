# Paon-Browser

A very simple, lightweight, and fast web browser in Rust.

## Architectural decision

**Engine: embedded Chromium 86 via the Chromium Embedded Framework (CEF), branch 4183** — the last Chromium/CEF release that runs on **macOS 10.13 High Sierra** (Chrome/CEF 87 dropped 10.13). `WKWebView` is deliberately **not** used: on High Sierra the system WebView is frozen at Safari 13, which breaks modern JS, TLS and certificates.

Why CEF 86 is the best viable embeddable engine on 10.13:

- Self-contained Chromium: its own Blink renderer, V8, network stack with **TLS 1.3**, **HTTP/2**, modern root certificates, **CSS Grid/Flexbox**, **WebGL** — none of it depends on the OS.
- V8 in Chromium 86 implements **ES2020** plus many later features; full ES2023 (e.g. `Array.prototype.toSorted`, `findLast`) landed in Chromium 97+ and **cannot** run on 10.13 in any embeddable engine — that is an OS ceiling, not a CEF one. (The community "Chromium Legacy" backport ships a *modern standalone* Chromium for 10.13, but it is not embeddable in a Rust shell without porting CEF to that fork — not maintainable for this project.)
- Media: CEF open-source builds ship free codecs (VP9, AV1, Opus, Vorbis) but **not** proprietary H.264/AAC, and no Widevine DRM — so DRM sites (Netflix) won't play; YouTube works via VP9/AV1.

**Trade-off: binary size.** Bundling Chromium costs roughly **250–350 MB** in the `.app` and more RAM than WKWebView. That is the unavoidable price of modern web compatibility on a 2017 OS; the alternative (system WebView) fails the compatibility requirement outright.

The Rust side talks to CEF through a small hand-written FFI layer (`src/cef.rs`) that mirrors the CEF 4183 C-API structs exactly (verified against the branch headers), so no third-party binding crate can drift out of sync with the pinned engine. The chrome (window, toolbar, address bar, shortcuts) is native Cocoa via the `cocoa` crate.

## Project structure

```
├── Cargo.toml               # deps: cocoa, objc, libc
├── .cargo/config.toml       # MACOSX_DEPLOYMENT_TARGET=10.13, @rpath
├── build.rs                 # links "Chromium Embedded Framework.framework"
├── scripts/fetch_cef.sh     # downloads CEF 86 (branch 4183) binary dist
├── src/
│   ├── main.rs              # entry: NSApp + CEF init + browser + run loop
│   ├── cef.rs               # CEF 86 C-API FFI (structs match branch 4183)
│   └── ui.rs                # Cocoa window/toolbar/address bar/shortcuts
└── packaging/
    ├── Info.plist           # LSMinimumSystemVersion 10.13
    └── bundle_app.sh        # assembles Paon.app
```

## Build (on any macOS machine, targeting 10.13 Intel)

```bash
# 1. Fetch the CEF 86 binaries (last version supporting macOS 10.13)
./scripts/fetch_cef.sh

# 2. Build for x86_64 Intel with the 10.13 deployment target
#    (on Apple Silicon: rustup target add x86_64-apple-darwin)
MACOSX_DEPLOYMENT_TARGET=10.13 cargo build --release --target x86_64-apple-darwin

# 3. Bundle into Paon.app
./packaging/bundle_app.sh
# -> dist/Paon.app  (run it on the High Sierra machine)
```

## Build for Windows (x86_64)

```bash
./scripts/fetch_cef_windows.sh          # CEF 86 windows64 dist -> cef/dist-windows
cargo build --release --target x86_64-pc-windows-msvc
./packaging/bundle_windows.sh            # -> dist-windows/Paon/ (paon.exe + CEF runtime)
# Optional installer (needs Inno Setup 6):
"C:\Program Files (x86)\Inno Setup 6\ISCC.exe" packaging\paon.iss
# -> dist-windows/Paon-Windows-x86_64-Setup.exe
```

The Windows UI is a minimal Win32 chrome (`src/ui/windows.rs`, `windows-rs`):
back/forward/reload buttons, address bar, Ctrl+L / Ctrl+R shortcuts. Both
platforms share the same CEF FFI layer (`src/cef.rs`, cfg-split) and the same
navigation logic. The Inno Setup installer (`packaging/paon.iss`) adds Start
Menu/Desktop shortcuts and registers `.html` files plus the `http`/`https`
protocols, so Paon opens local HTML files and web links; the app reads the
first command-line argument as a file path or URL (`initial_url()` in
`src/main.rs`).

`cargo run` also works during development: `build.rs` adds the CEF `cef/dist` dir
to the rpath so the framework resolves outside the bundle.

## Install & launch on the High Sierra Mac

1. Download `Paon-macOS-10.13-x86_64.zip` (Actions → run → Artifacts, or a `v*` Release), unzip, copy `Paon.app` to the Mac.
2. Move it to **Applications**.
3. Remove the Gatekeeper quarantine attribute (otherwise 10.13 refuses to launch it):
   ```bash
   xattr -rd com.apple.quarantine /Applications/Paon.app
   ```
4. Right-click → **Open** (or double-click). If it crashes, run it from Terminal to see the error:
   ```bash
   /Applications/Paon.app/Contents/MacOS/Paon
   ```

The bundle embeds the full Chromium framework **and** the four `Paon Helper*.app`
sub-process bundles in `Contents/Frameworks/` — do not delete them, CEF needs them
to render pages.

## Runtime behavior

- Toolbar: Back `‹`, Forward `›`, Reload `⟳`, address bar, spinning loading indicator.
- Address bar: `https://` is auto-prepended to bare domains; anything else falls
  back to a DuckDuckGo Lite search. Default homepage: `https://lite.duckduckgo.com/lite/`.
- Shortcuts: `Cmd+L` focus address bar, `Cmd+R` reload, `Cmd+Left/Right` back/forward,
  `Cmd+Q` quit, `Cmd+C/V/X/A` clipboard (Edit menu + CEF's own handling).
- CEF runs windowed with `no_sandbox` (sub-process sandbox helpers are skipped for
  simplicity on 10.13 — noted trade-off); TLS/cert validation stays strict.
