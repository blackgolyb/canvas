#pragma once

#include <QElapsedTimer>
#include <QPointer>
#include <QQuickItem>
#include <QString>

class CanvasInputItem : public QQuickItem
{
    Q_OBJECT
    Q_PROPERTY(QObject *controller READ controller WRITE setController NOTIFY controllerChanged)
    Q_PROPERTY(QString lastInputEvent READ lastInputEvent NOTIFY lastInputEventChanged)

public:
    explicit CanvasInputItem(QQuickItem *parent = nullptr);

    QObject *controller() const;
    void setController(QObject *controller);
    QString lastInputEvent() const;

signals:
    void controllerChanged();
    void lastInputEventChanged();

protected:
    bool event(QEvent *event) override;
    void hoverEnterEvent(QHoverEvent *event) override;
    void hoverMoveEvent(QHoverEvent *event) override;
    void hoverLeaveEvent(QHoverEvent *event) override;
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;

private:
    enum class PointerPhase {
        Pressed,
        Moved,
        Released,
    };

    bool shouldIgnoreMouseEvent(const QMouseEvent *event) const;
    qreal mousePressure(const QMouseEvent *event, qreal fallback) const;
    qreal filteredMousePressure(qreal rawPressure) const;
    void setLastInputEvent(const QString &event);
    void forwardPointer(PointerPhase phase, qreal x, qreal y, qreal pressure);
    void forwardHover(qreal x, qreal y, bool visible);

    QPointer<QObject> m_controller;
    QString m_lastInputEvent;
    QElapsedTimer m_lastTabletEvent;
    qreal m_lastMousePressure = -1.0;
    bool m_tabletActive = false;
    bool m_mouseStrokeActive = false;
};
