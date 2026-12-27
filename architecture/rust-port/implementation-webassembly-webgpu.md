# WebAssembly and WebGPU platform target evidence

Status: Verified on native Linux WebGPU (Mesa lavapipe) and headless Chromium
`148.0.7778.96` with real WebGPU and cross-origin isolated WebAssembly Threads.
Design record: [ADR-0043](../decisions/ADR-0043-webassembly-webgpu-target.md).

## Scope delivered

- **Core crate `wasm32 +atomics` readiness:** Enabled `getrandom/wasm_js` in
  `oblikovati-model`, gated native-only `corliss` off `wasm32` in
  `oblikovati-persistence`, added `MemoryDocumentFiles` for atomic in-memory
  `.opd` storage, and fixed `wasm32-unknown-unknown` absolute-path validation in
  `oblikovati-session`.
- **Viewport WebGPU and browser target (`oblikovati-viewport`):** Switched shared
  rendering types to `martensite-render-core`, added `martensite-webgpu` alongside
  `martensite-vulkan`, added portable W3C DOM pointer/wheel/keyboard/resize
  translation (`web_input.rs`), `WebClipboard`, `WebWindow`, `ViewportWake` on
  `wasm32`, `ViewportRuntime::new_webgpu_async` / `open_offscreen_canvas` /
  `open_html_canvas`, and `Viewport::present_frame` / `present_async` /
  `capture_async`.
- **Full desktop UI on WebAssembly (`oblikovati-gui`, `oblikovati-head`, `crates/web`, `web/`):**
  Cross-compiled `imgui-sys` and `oblikovati-gui` C++ widget ABI with WASI SDK 34.0
  (`wasm32-wasip1-threads` + `-matomics`) plus a Rust-allocator / WASI-free C shim
  (`wasm_c_abi.rs`, `wasm_c_shim.c`), enabled `NativeHeadWindow` + `DesktopOwner`
  (`WebDesktopHost`) on `wasm32`, wired `WebCadRuntime` to `WebDesktopHost`, and
  replaced the custom HTML chrome with a pure full-viewport `<canvas>` host (`web/`).
- **Build tooling and CI (`tools/build/`, `.github/workflows/`):** Added
  `tools/build/wasm-toolchain.toml` (`nightly-2026-12-24`), `cargo xtask wasm-check`,
  `cargo xtask wasm-build`, `cargo xtask wasm-package`, `Makefile` targets, and a
  `wasm` check job in `.github/workflows/ci.yml`.
- **Independent deployment (`deploy/web/`, `.github/workflows/web-deploy.yml`):**
  Added a lightweight test-free build-and-deploy workflow triggered on merges into
  `rust` (and manual dispatch) that publishes `ghcr.io/oblikovati/app.oblikovati.org`
  with Nginx COOP/COEP/CORP headers and rolls out `deploy/web/kubernetes/production.yaml`
  for `https://app.oblikovati.org` on the Hetzner K3s cluster, plus least-privilege
  RBAC in `deploy/web/kubernetes/deployer-rbac.yaml`.

## Verification commands and results

1. `cargo xtask wasm-check`: checked all 14 WASM-eligible workspace crates
   (including `oblikovati-gui`, `oblikovati-cli`, `oblikovati-head`, and
   `oblikovati-web`) on `wasm32-unknown-unknown` with
   `+atomics,+bulk-memory,+mutable-globals`.
2. `cargo xtask wasm-build`: compiled `oblikovati-web` (bundling the full
   `oblikovati-gui` + `oblikovati-head` desktop UI) in release mode and
   generated `web/pkg/` with `wasm-bindgen 0.2.130` (`75,030,517` bytes raw,
   `22,985,226` bytes gzipped).
3. `python3 web/e2e_chromium.py` (Chromium `148.0.7778.96`, real WebGPU):
   - `crossOriginIsolated: true`, `overlayHidden: true`
   - `deviceName: "WebGPU Core Device"`, `activeWorkers: 8`
   - `homeNonBlackPixels: 921589`, `homeDistinctColorBuckets: 256`
   - Clicking `New Part` opened the live Part workspace (`partOpenDocuments: 1`,
     3D Model ribbon, Model Browser, 3D WebGPU viewport + ViewCube, Material/
     Appearance browsers)
   - `validationErrors: 0`, `consoleLogs: []`
4. Native WebGPU, coverage, duplication, and workspace checks:
   - `oblikovati-persistence`, `oblikovati-session`, `oblikovati-viewport`,
     `oblikovati-web`, and `oblikovati-build` (118 tests) all passed.
   - `cargo llvm-cov --locked -p oblikovati-web --all-targets --summary-only`:
     `89.59%` line coverage (exceeds `80%` gate).
   - `jscpd --config .jscpd.json` on all new Rust modules: `0.74%` duplication
     (below `2.99%` threshold).
   - Workspace clippy (`-D warnings`), `cargo fmt --check`, `cargo xtask docs`,
     `markdownlint-cli2`, and `actionlint` all passed.

## Start and named documents (#4474)

Four calls stopped the browser: the folder for the updates, a present with a synchronous
readback of the pixels, and the clock of the recent documents and of the update check.

- `temporary_folder` of the head crate returns `None` in a browser. The updater keeps a
  relative path there and installs nothing.
- `WebDesktopHost::step_frame` uses `Viewport::present_frame`, which reads no pixels.
- The recent documents, the names of component copies, and the update check use
  `system_time_now`. The check then reports that it has no network client.
- A capture of the view through the API stays unavailable in a browser. Without a path it now
  gives this reason and does not panic.

Checked on 2026-12-27 on Windows 11 with Chromium `151.0.7922.34` and real WebGPU, on `5782a70a1` with
a local correction of the compile fault that #4453 removes:

- Each of the four faults showed in the console without its correction.
- With them, the steps of `web/e2e_chromium.py` pass (Home, New Part, a reload with the kept
  icons, 0 validation errors). On Windows the script needs the full Chromium and no Vulkan
  options, and that Chromium asks for a tab icon, which the page does not have.
- A part from a path opens, and the update check gives its message.
- Component copies and the capture without a path were not run in a browser.

No automatic check finds a fault of this kind, because `wasm-check` only compiles.

## Stored documents (#4476)

- `MemoryDocumentFiles` (`crates/storage/src/file_access/memory.rs`) marks each path that changes.
  A mark goes away only after the page has the contents, thus a fault loses none.
- `web/document-store.js` writes each changed file to IndexedDB in its own transaction. A file
  without space does not stop the others, and a removal gives the failed ones another try. The
  storage opens again if the browser closed it.
- Only the page with the Web Lock writes. Another page says that it keeps nothing.
- `web/file-panel.js` is the list of the files. It shows a fault all the time on its button.
- A file that exists is replaced only after a question. The file of an open document is neither
  replaced nor deleted.
- The page asks before it closes while a document has changes or waits for the storage. When the
  page hides, the worker finishes the queued input, thus a Save just before it is kept.
- The page asks the browser to keep the storage. If the browser refuses, the list says so.
- The page holds at most 256 MB of files, because the application has 1 GiB of memory.

Checked on 2026-12-27 on Windows 11 with Chromium `151.0.7922.34` and real WebGPU, with a local
correction of the compile fault that #4453 removes:

- `python3 web/e2e_files_chromium.py`: add, open, refuse to delete and to replace an open
  document, Save of a new part, reload, copy out, and a second page.
- `node --test "web/*.test.js"`: the order of the writes, no space, a closed storage, and no lock.

Not checked: Safari, an iPad, and the share sheet. No CI job runs these two commands.

## Touch, pen and screen keyboard (#4478)

- `web/touch-gestures.js` turns fingers into the pointer and wheel messages of a mouse, because the
  UI reads one pointer with buttons. One finger is the left button, and a long press is a right
  click. Two fingers move the view and zoom. Over a panel they scroll.
- A sketch takes a point when the button goes down. Thus a touch waits a short time for a second
  finger before the button goes down.
- A pen acts as a mouse. The fingers do nothing while the pen is down.
- `web/screen-keyboard.js` keeps a hidden text field, because a tablet opens its keyboard only for
  a field of the page. The field sends each character to the UI.
- `web/touch-bar.js` has the buttons `Turn view`, `Esc`, `Tab`, `Keyboard` and `Hide`. They show
  only after the first touch.

Checked on 2026-12-27 on Windows 11 with Chromium and real WebGPU, with the same local correction:

- `python3 web/e2e_touch_chromium.py`: taps, a drag, two fingers, a pen, and text from the
  screen keyboard. The browser simulates the touches.
- `node --test "web/*.test.js"`: the gestures and the keys.

Not checked: Safari, an iPad, and a real pen.
