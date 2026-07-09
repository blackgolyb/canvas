.PHONY: all clean configure fmt qt run run-headless rust test

BUILD_DIR := build/qt
CMAKE_GENERATOR := Ninja
RUN_ENV ?=

all: rust qt

rust:
	nix-shell --run "cargo check"
	nix-shell --run "cargo check --features qt"

configure:
	nix-shell --run "cmake -S qt -B $(BUILD_DIR) -G $(CMAKE_GENERATOR)"

qt: configure
	nix-shell --run "cmake --build $(BUILD_DIR)"

run: qt
	nix-shell --run "$(RUN_ENV) ./$(BUILD_DIR)/canvas_qt"

run-wayland: qt
	nix-shell --run "QT_QPA_PLATFORM=wayland ./$(BUILD_DIR)/canvas_qt"

run-x11: qt
	nix-shell --run "QT_QPA_PLATFORM=xcb ./$(BUILD_DIR)/canvas_qt"

run-headless: qt
	nix-shell --run "CANVAS_QT_SMOKE=1 QT_QPA_PLATFORM=offscreen ./$(BUILD_DIR)/canvas_qt"

test:
	nix-shell --run "cargo test"
	nix-shell --run "cargo test --features qt"

fmt:
	nix-shell --run "cargo fmt --check"

clean:
	rm -rf build target output
