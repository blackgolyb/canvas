#include "canvas_input_item.h"

#include <QGuiApplication>
#include <QDebug>
#include <QDir>
#include <QQmlApplicationEngine>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlError>
#include <QUrl>
#include <QtQml>
#include <cstdio>

extern void qml_register_types_CanvasRust();

int main(int argc, char *argv[])
{
    const bool smokeMode = qEnvironmentVariableIsSet("CANVAS_QT_SMOKE");
    if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM") &&
        qEnvironmentVariableIsEmpty("WAYLAND_DISPLAY") &&
        qEnvironmentVariableIsEmpty("DISPLAY")) {
        if (smokeMode) {
            qputenv("QT_QPA_PLATFORM", "offscreen");
        } else {
            const QDir runtimeDir(qEnvironmentVariable("XDG_RUNTIME_DIR"));
            const QStringList waylandEntries = runtimeDir.entryList({"wayland-*"}, QDir::System | QDir::Files);
            for (const QString &entry : waylandEntries) {
                if (!entry.endsWith(".lock")) {
                    qputenv("WAYLAND_DISPLAY", entry.toUtf8());
                    qputenv("QT_QPA_PLATFORM", "wayland");
                    break;
                }
            }

            if (qEnvironmentVariableIsEmpty("WAYLAND_DISPLAY") && qEnvironmentVariableIsEmpty("DISPLAY")) {
                std::fprintf(stderr, "No display found. Set WAYLAND_DISPLAY or DISPLAY, or run `make run-headless`.\n");
                return 1;
            }
        }
    }

    qputenv("QSG_RHI_BACKEND", "vulkan");

    QGuiApplication app(argc, argv);

    qmlRegisterType<CanvasInputItem>("CanvasQt", 1, 0, "CanvasInputItem");
    qml_register_types_CanvasRust();

    QQmlApplicationEngine engine;
    QObject::connect(
        &engine,
        &QQmlApplicationEngine::warnings,
        [](const QList<QQmlError> &warnings) {
            for (const QQmlError &warning : warnings) {
                qWarning().noquote() << warning.toString();
            }
        });
    QObject::connect(
        &engine,
        &QQmlApplicationEngine::objectCreationFailed,
        &app,
        []() {
            std::fprintf(stderr, "QML object creation failed\n");
            QCoreApplication::exit(-1);
        },
        Qt::QueuedConnection);

    const QUrl mainQmlUrl = QUrl::fromLocalFile(
        QDir(QCoreApplication::applicationDirPath()).filePath("../../qt/qml/Main.qml"));
    engine.addImportPath(QDir(QCoreApplication::applicationDirPath()).filePath("../../build/qt"));
    engine.addImportPath(QDir(QCoreApplication::applicationDirPath()).filePath("../../qt/qml"));
    engine.load(mainQmlUrl);
    if (engine.rootObjects().isEmpty()) {
        std::fprintf(stderr, "Failed to load %s\n", mainQmlUrl.toString().toUtf8().constData());
        QQmlComponent component(&engine, mainQmlUrl);
        for (const QQmlError &error : component.errors()) {
            std::fprintf(stderr, "%s\n", error.toString().toUtf8().constData());
        }
        qCritical() << "Failed to load" << mainQmlUrl;
        return -1;
    }

    if (smokeMode) {
        return 0;
    }

    return app.exec();
}
