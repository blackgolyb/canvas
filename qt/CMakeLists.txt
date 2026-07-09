cmake_minimum_required(VERSION 3.21)

project(CanvasQt LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 REQUIRED COMPONENTS Core Gui GuiPrivate Qml Quick QuickPrivate)
find_program(QML_EXECUTABLE qml REQUIRED)
get_target_property(QMAKE_EXECUTABLE Qt6::qmake IMPORTED_LOCATION)

get_filename_component(QT_BASE_BIN_DIR "${QMAKE_EXECUTABLE}" DIRECTORY)
get_filename_component(QT_BASE_PREFIX "${QT_BASE_BIN_DIR}" DIRECTORY)
set(QT_BASE_LIBEXEC_DIR "${QT_BASE_PREFIX}/libexec")
get_filename_component(QT_DECLARATIVE_BIN_DIR "${QML_EXECUTABLE}" DIRECTORY)
get_filename_component(QT_DECLARATIVE_PREFIX "${QT_DECLARATIVE_BIN_DIR}" DIRECTORY)
set(QT_DECLARATIVE_LIBEXEC_DIR "${QT_DECLARATIVE_PREFIX}/libexec")
set(QT_MERGED_LIBEXEC_DIR "${CMAKE_BINARY_DIR}/qt-libexec")
file(MAKE_DIRECTORY "${QT_MERGED_LIBEXEC_DIR}")
foreach(QT_TOOL moc rcc qmltyperegistrar qmlcachegen qmlimportscanner)
    if(EXISTS "${QT_DECLARATIVE_LIBEXEC_DIR}/${QT_TOOL}")
        set(QT_TOOL_SOURCE "${QT_DECLARATIVE_LIBEXEC_DIR}/${QT_TOOL}")
    else()
        set(QT_TOOL_SOURCE "${QT_BASE_LIBEXEC_DIR}/${QT_TOOL}")
    endif()
    file(REMOVE "${QT_MERGED_LIBEXEC_DIR}/${QT_TOOL}")
    file(CREATE_LINK "${QT_TOOL_SOURCE}" "${QT_MERGED_LIBEXEC_DIR}/${QT_TOOL}" SYMBOLIC)
endforeach()
set(QMAKE_CXXQT_WRAPPER "${CMAKE_BINARY_DIR}/qmake-cxxqt")
file(WRITE "${QMAKE_CXXQT_WRAPPER}" "#!/usr/bin/env sh\nif [ \"$1\" = \"-query\" ]; then\n    case \"$2\" in\n        QT_HOST_LIBEXECS*|QT_INSTALL_LIBEXECS*)\n            printf '%s\\n' '${QT_MERGED_LIBEXEC_DIR}'\n            exit 0\n            ;;\n    esac\nfi\nexec '${QMAKE_EXECUTABLE}' \"$@\"\n")
file(CHMOD "${QMAKE_CXXQT_WRAPPER}" PERMISSIONS OWNER_READ OWNER_WRITE OWNER_EXECUTE GROUP_READ GROUP_EXECUTE WORLD_READ WORLD_EXECUTE)

qt_standard_project_setup(REQUIRES 6.5)
qt_policy(SET QTP0004 NEW)

qt_add_executable(canvas_qt
    main.cpp
    canvas_input_item.cpp
    canvas_input_item.h
    canvas_render_item.cpp
    canvas_render_item.h
    canvas_rust_bridge.h
)

set(CANVAS_RUST_TARGET_DIR "${CMAKE_BINARY_DIR}/cargo-target")
set(CANVAS_RUST_EXPORT_DIR "${CMAKE_BINARY_DIR}/cxxqt")
set(CANVAS_RUST_LIB "${CANVAS_RUST_TARGET_DIR}/debug/libcanvas_core.a")
set(CANVAS_RUST_PLUGIN_INIT "${CANVAS_RUST_EXPORT_DIR}/qml_modules/CanvasRust/plugin_init.o")

add_custom_command(
    OUTPUT
        "${CANVAS_RUST_LIB}"
        "${CANVAS_RUST_PLUGIN_INIT}"
    COMMAND
        ${CMAKE_COMMAND} -E env
            "QMAKE=${QMAKE_CXXQT_WRAPPER}"
            "CXX_QT_QT_MODULES=Core,Qml"
            "CXX_QT_EXPORT_DIR=${CANVAS_RUST_EXPORT_DIR}"
            "CXX_QT_EXPORT_CRATE_canvas-core=1"
            cargo build --manifest-path "${CMAKE_SOURCE_DIR}/../Cargo.toml" --features qt --target-dir "${CANVAS_RUST_TARGET_DIR}"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/.."
    DEPENDS
        "${CMAKE_SOURCE_DIR}/../Cargo.toml"
        "${CMAKE_SOURCE_DIR}/../build.rs"
        "${CMAKE_SOURCE_DIR}/../src/background.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/dotted/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/dotted/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/dotted/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/background/lines/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/lines/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/lines/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/background/solid/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/solid/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/solid/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/background/transparent/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/transparent/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/background/transparent/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/canvas.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/inverted_ring/cursor.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/inverted_ring/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/inverted_ring/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/inverted_ring/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/cursor/solid_circle/cursor.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/solid_circle/gpu.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/solid_circle/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/cursor/solid_circle/shader.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/gpu/canvas.rs"
        "${CMAKE_SOURCE_DIR}/../src/gpu/context.rs"
        "${CMAKE_SOURCE_DIR}/../src/gpu/mod.rs"
        "${CMAKE_SOURCE_DIR}/../src/gpu/viewport.rs"
        "${CMAKE_SOURCE_DIR}/../src/gpu/viewport.wgsl"
        "${CMAKE_SOURCE_DIR}/../src/qt_bridge.rs"
    VERBATIM
)

add_custom_target(canvas_core_rust_build DEPENDS "${CANVAS_RUST_LIB}" "${CANVAS_RUST_PLUGIN_INIT}")

add_library(canvas_core_rust STATIC IMPORTED GLOBAL)
set_target_properties(canvas_core_rust PROPERTIES IMPORTED_LOCATION "${CANVAS_RUST_LIB}")
add_dependencies(canvas_core_rust canvas_core_rust_build)

set_source_files_properties("${CANVAS_RUST_PLUGIN_INIT}" PROPERTIES GENERATED TRUE EXTERNAL_OBJECT TRUE LANGUAGE CXX)
target_sources(canvas_qt PRIVATE "${CANVAS_RUST_PLUGIN_INIT}")
add_dependencies(canvas_qt canvas_core_rust_build)

qt_add_qml_module(canvas_qt
    URI CanvasQt
    VERSION 1.0
    QML_FILES
        qml/Main.qml
)

target_link_libraries(canvas_qt
    PRIVATE
        Qt6::Core
        Qt6::Gui
        Qt6::GuiPrivate
        Qt6::Qml
        Qt6::Quick
        Qt6::QuickPrivate
        -Wl,--whole-archive
        canvas_core_rust
        -Wl,--no-whole-archive
)
