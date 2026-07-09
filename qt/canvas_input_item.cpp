#include "canvas_input_item.h"

#include <QEvent>
#include <QMetaObject>
#include <QMouseEvent>
#include <QTabletEvent>

CanvasInputItem::CanvasInputItem(QQuickItem *parent)
    : QQuickItem(parent)
{
    setAcceptedMouseButtons(Qt::AllButtons);
    setAcceptHoverEvents(true);
    setFlag(QQuickItem::ItemAcceptsInputMethod, true);
}

QObject *CanvasInputItem::controller() const
{
    return m_controller.data();
}

void CanvasInputItem::setController(QObject *controller)
{
    if (m_controller == controller) {
        return;
    }

    m_controller = controller;
    emit controllerChanged();
}

bool CanvasInputItem::event(QEvent *event)
{
    switch (event->type()) {
    case QEvent::TabletPress:
    case QEvent::TabletMove:
    case QEvent::TabletRelease: {
        auto *tabletEvent = static_cast<QTabletEvent *>(event);
        const QPointF position = tabletEvent->position();
        const qreal pressure = tabletEvent->pressure();

        PointerPhase phase = PointerPhase::Moved;
        if (event->type() == QEvent::TabletPress) {
            phase = PointerPhase::Pressed;
        } else if (event->type() == QEvent::TabletRelease) {
            phase = PointerPhase::Released;
        }

        forwardPointer(phase, position.x(), position.y(), pressure);
        event->accept();
        return true;
    }
    default:
        return QQuickItem::event(event);
    }
}

void CanvasInputItem::mousePressEvent(QMouseEvent *event)
{
    forwardPointer(PointerPhase::Pressed, event->position().x(), event->position().y(), 1.0);
    event->accept();
}

void CanvasInputItem::mouseMoveEvent(QMouseEvent *event)
{
    forwardPointer(PointerPhase::Moved, event->position().x(), event->position().y(), 1.0);
    event->accept();
}

void CanvasInputItem::mouseReleaseEvent(QMouseEvent *event)
{
    forwardPointer(PointerPhase::Released, event->position().x(), event->position().y(), 0.0);
    event->accept();
}

void CanvasInputItem::forwardPointer(PointerPhase phase, qreal x, qreal y, qreal pressure)
{
    if (!m_controller) {
        return;
    }

    const char *method = nullptr;
    switch (phase) {
    case PointerPhase::Pressed:
        method = "pointerPressed";
        break;
    case PointerPhase::Moved:
        method = "pointerMoved";
        break;
    case PointerPhase::Released:
        method = "pointerReleased";
        break;
    }

    QMetaObject::invokeMethod(
        m_controller,
        method,
        Qt::DirectConnection,
        Q_ARG(double, static_cast<double>(x)),
        Q_ARG(double, static_cast<double>(y)),
        Q_ARG(double, static_cast<double>(pressure)));
}
