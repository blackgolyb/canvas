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

Check Vulkan visibility if `wgpu` reports `AdapterNotFound`:

```bash
vulkaninfo --summary
```

The shell sets `WGPU_BACKEND=vulkan` and exposes Vulkan/Wayland runtime libraries. On NixOS it also adds `/run/opengl-driver` paths so the host GPU driver ICDs are visible.
