{
  description = "Development environment for the Rust/wgpu infinite canvas core";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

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
      {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            cmake
            clippy
            ninja
            pkg-config
            rustc
            rustfmt

            qt6.qtbase
            qt6.qtdeclarative
            qt6.qtdeclarative.dev
            qt6.qtwayland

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
            echo "  cmake -S qt -B build/qt -G Ninja && cmake --build build/qt"
            echo "  ./build/qt/canvas_qt"
            echo "  vulkaninfo --summary"
          '';
        };
      });
}
