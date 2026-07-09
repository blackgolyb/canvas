#pragma once

#include <QPointer>
#include <QQuickItem>

class CanvasInputItem : public QQuickItem
{
    Q_OBJECT
    Q_PROPERTY(QObject *controller READ controller WRITE setController NOTIFY controllerChanged)

public:
    explicit CanvasInputItem(QQuickItem *parent = nullptr);

    QObject *controller() const;
    void setController(QObject *controller);

signals:
    void controllerChanged();

protected:
    bool event(QEvent *event) override;
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;

private:
    enum class PointerPhase {
        Pressed,
        Moved,
        Released,
    };

    void forwardPointer(PointerPhase phase, qreal x, qreal y, qreal pressure);

    QPointer<QObject> m_controller;
};
