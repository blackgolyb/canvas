#include "canvas_render_item.h"

#include "canvas_rust_bridge.h"

#include <QQuickWindow>
#include <QSGSimpleTextureNode>
#include <QSGTexture>
#include <QtQuick/private/qquickwindow_p.h>

CanvasRenderItem::CanvasRenderItem(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(QQuickItem::ItemHasContents, true);
}

QObject *CanvasRenderItem::controller() const
{
    return m_controller.data();
}

void CanvasRenderItem::setController(QObject *controller)
{
    if (m_controller == controller) {
        return;
    }

    if (m_controller) {
        QObject::disconnect(m_frameConnection);
    }

    m_controller = controller;
    if (m_controller) {
        m_frameConnection = QObject::connect(
            m_controller,
            SIGNAL(frameGenerationChanged()),
            this,
            SLOT(scheduleUpdate()));
    }

    update();
    emit controllerChanged();
}

void CanvasRenderItem::scheduleUpdate()
{
    update();
}

QSGNode *CanvasRenderItem::updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *)
{
    auto *node = static_cast<QSGSimpleTextureNode *>(oldNode);
    if (!window() || !m_controller) {
        delete node;
        m_wrappedImage = 0;
        m_wrappedGeneration = 0;
        m_wrappedSize = QSize();
        return nullptr;
    }

    CanvasQtViewportTextureInfo textureInfo;
    const int generation = m_controller->property("frameGeneration").toInt();
    if (!canvas_qt_viewport_texture_info(generation, &textureInfo) || textureInfo.image == 0) {
        QMetaObject::invokeMethod(this, "scheduleUpdate", Qt::QueuedConnection);
        return node;
    }

    if (textureInfo.generation != generation) {
        QMetaObject::invokeMethod(this, "scheduleUpdate", Qt::QueuedConnection);
    }

    const QSize textureSize(static_cast<int>(textureInfo.width), static_cast<int>(textureInfo.height));
    if (node && (m_wrappedImage != textureInfo.image || m_wrappedSize != textureSize)) {
        delete node;
        node = nullptr;
    }

    if (!node) {
        QSGTexture *texture = QQuickWindowPrivate::get(window())->createTextureFromNativeTexture(
            textureInfo.image,
            textureInfo.layout,
            textureSize,
            QQuickWindow::CreateTextureOptions());
        if (!texture) {
            m_wrappedImage = 0;
            m_wrappedGeneration = 0;
            m_wrappedSize = QSize();
            return nullptr;
        }

        node = new QSGSimpleTextureNode;
        node->setOwnsTexture(true);
        node->setTexture(texture);
        node->setFiltering(QSGTexture::Nearest);
        m_wrappedImage = textureInfo.image;
        m_wrappedSize = textureSize;
    }

    if (m_wrappedGeneration != textureInfo.generation) {
        node->markDirty(QSGNode::DirtyMaterial);
        m_wrappedGeneration = textureInfo.generation;
    }

    node->setRect(boundingRect());
    return node;
}
