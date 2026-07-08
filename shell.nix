{ pkgs ? import <nixpkgs> {} }:

let
  runtimeLibs = with pkgs; [
    libGL
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    vulkan-loader
    wayland
  ];
in
pkgs.mkShell {
  packages = with pkgs; [
    cargo
    clippy
    pkg-config
    rustc
    rustfmt

    mesa-demos
    pciutils
    vulkan-tools
    wayland-utils
  ];

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
  RUST_BACKTRACE = "1";
  WGPU_BACKEND = "vulkan";

  shellHook = ''
    if [ -d /run/opengl-driver/lib ]; then
      export LD_LIBRARY_PATH="/run/opengl-driver/lib:$LD_LIBRARY_PATH"
    fi

    if [ -d /run/opengl-driver/share ]; then
      export XDG_DATA_DIRS="/run/opengl-driver/share:''${XDG_DATA_DIRS:-}"
    fi

    echo "canvas dev shell"
    echo "  cargo test"
    echo "  cargo run --example render_strokes"
    echo "  vulkaninfo --summary"
  '';
}
