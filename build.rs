fn main() {
    if std::env::var_os("CARGO_FEATURE_QT").is_none() {
        return;
    }

    let builder = cxx_qt_build::CxxQtBuilder::new().qt_module("Qml");

    if std::env::var_os("CXX_QT_EXPORT_DIR").is_some() {
        builder
            .qml_module(cxx_qt_build::QmlModule {
                uri: "CanvasRust",
                rust_files: &["src/qt_bridge.rs"],
                qml_files: &[] as &[&str],
                ..Default::default()
            })
            .build();
    } else {
        builder.file("src/qt_bridge.rs").build();
    }
}
