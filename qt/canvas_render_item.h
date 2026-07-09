#pragma once

#include <QMetaObject>
#include <QPointer>
#include <QQuickItem>
#include <QSize>

class CanvasRenderItem : public QQuickItem
{
    Q_OBJECT
    Q_PROPERTY(QObject *controller READ controller WRITE setController NOTIFY controllerChanged)

public:
    explicit CanvasRenderItem(QQuickItem *parent = nullptr);

    QObject *controller() const;
    void setController(QObject *controller);

signals:
    void controllerChanged();

protected:
    QSGNode *updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *) override;

private slots:
    void scheduleUpdate();

private:
    QPointer<QObject> m_controller;
    QMetaObject::Connection m_frameConnection;
    std::uint64_t m_wrappedImage = 0;
    std::int32_t m_wrappedGeneration = 0;
    QSize m_wrappedSize;
};
