# Qt/QML Shell

This is the first Qt integration step.

It provides:

- QML application shell.
- Circle and Erase tool buttons.
- `CanvasInputItem`, a `QQuickItem` that forwards mouse and tablet/stylus events.
- A Rust `cxx-qt` `CanvasController` exposed as the `CanvasRust` QML module.

Build:

```bash
make all
```

Run:

```bash
make run
```

If your shell does not export `WAYLAND_DISPLAY`, but a Wayland socket exists under `/run/user/$UID`, the app auto-detects it. Manual fallback:

```bash
WAYLAND_DISPLAY=wayland-1 make run-wayland
```

Headless startup smoke test:

```bash
make run-headless
```

Manual build:

```bash
cmake -S qt -B build/qt -G Ninja
cmake --build build/qt
```

This builds `canvas-core` through Cargo with `--features qt`, exports the generated `CanvasRust` QML plugin, and links it into `canvas_qt` as a static plugin.

The visible canvas is currently a debug preview. Rust writes `output/qt_preview.bmp` after strokes and QML reloads it via `previewGeneration`. This intentionally uses CPU readback only as a temporary validation path.

Manual run:

```bash
./build/qt/canvas_qt
```

The CMake build invokes Cargo with `--features qt`, links the generated Rust static library, and imports the generated static QML plugin.

The production render path must not use CPU tile readback. Direct GPU rendering is planned as a separate Qt QRhi/Vulkan interop prototype.
