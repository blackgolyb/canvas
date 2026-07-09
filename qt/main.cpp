#include "canvas_input_item.h"
#include "canvas_render_item.h"
#include "canvas_rust_bridge.h"

#include <QGuiApplication>
#include <QDebug>
#include <QDir>
#include <QQuickGraphicsDevice>
#include <QQuickWindow>
#include <QQmlApplicationEngine>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlError>
#include <QSurfaceFormat>
#include <QUrl>
#include <QtQml>
#include <cstdint>
#include <cstdio>
#include <vulkan/vulkan.h>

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

    QSurfaceFormat surfaceFormat;
    surfaceFormat.setAlphaBufferSize(8);
    QSurfaceFormat::setDefaultFormat(surfaceFormat);

    QGuiApplication app(argc, argv);

    if (!canvas_qt_init_gpu()) {
        std::fprintf(stderr, "Failed to initialize Rust GPU backend.\n");
        return 1;
    }

    CanvasQtVulkanDeviceInfo vulkanDeviceInfo;
    if (!canvas_qt_vulkan_device_info(&vulkanDeviceInfo)) {
        std::fprintf(stderr, "Rust GPU backend did not expose a Vulkan device.\n");
        return 1;
    }

    qmlRegisterType<CanvasInputItem>("CanvasQt", 1, 0, "CanvasInputItem");
    qmlRegisterType<CanvasRenderItem>("CanvasQt", 1, 0, "CanvasRenderItem");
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

    auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().constFirst());
    if (!window) {
        std::fprintf(stderr, "Root QML object is not a QQuickWindow.\n");
        return -1;
    }

    window->setColor(Qt::transparent);
    window->setGraphicsDevice(QQuickGraphicsDevice::fromDeviceObjects(
        reinterpret_cast<VkPhysicalDevice>(static_cast<std::uintptr_t>(vulkanDeviceInfo.physical_device)),
        reinterpret_cast<VkDevice>(static_cast<std::uintptr_t>(vulkanDeviceInfo.device)),
        static_cast<int>(vulkanDeviceInfo.queue_family_index),
        static_cast<int>(vulkanDeviceInfo.queue_index)));

    if (smokeMode) {
        return 0;
    }

    window->setVisible(true);

    return app.exec();
}
