# Canvas Core

Rust GPU core for an infinite canvas drawing app.

## Nix Development Shell

Enter the flake dev environment:

```bash
nix develop
```

Or use the non-flake shell, which works before the new files are staged in Git:

```bash
nix-shell
```

Run tests:

```bash
cargo test
```

Render the debug brush-stroke image:

```bash
cargo run --example render_strokes
```

The example writes:

```text
output/brush_strokes.png
```

Build the Qt/QML shell:

```bash
make all
```

Run the Qt/QML shell:

```bash
make run
```

If Qt picks the wrong platform plugin, force one:

```bash
make run-wayland
make run-x11
```

If your shell does not export `WAYLAND_DISPLAY` but `/run/user/$UID/wayland-*` exists, the app auto-detects the first Wayland socket. You can also force it manually:

```bash
WAYLAND_DISPLAY=wayland-1 make run-wayland
```

Run the headless startup smoke test:

```bash
make run-headless
```

Equivalent manual Qt build:

```bash
cmake -S qt -B build/qt -G Ninja
cmake --build build/qt
```

The Qt build invokes Cargo with `--features qt` and links the generated `cxx-qt` `CanvasController` QML module.

The current Qt view uses a temporary debug preview path: after a stroke, Rust reads back the visible GPU tiles, writes `output/qt_preview.bmp`, and QML displays that image. This is only for validating input-to-brush rendering; production rendering should replace it with direct GPU/QRhi interop.

Equivalent manual run:

```bash
./build/qt/canvas_qt
```

The first Qt step includes a QML toolbar, a tablet-aware `CanvasInputItem`, and a placeholder canvas. GPU tile rendering stays planned as the next Vulkan/QRhi interop step.

Check Vulkan visibility if `wgpu` reports `AdapterNotFound`:

```bash
vulkaninfo --summary
```

The shell sets `WGPU_BACKEND=vulkan` and exposes Vulkan/Wayland runtime libraries. On NixOS it also adds `/run/opengl-driver` paths so the host GPU driver ICDs are visible.
