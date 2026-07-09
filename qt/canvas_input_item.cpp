#include "canvas_input_item.h"

#include <QCursor>
#include <QEvent>
#include <QEventPoint>
#include <QHoverEvent>
#include <QMetaObject>
#include <QMouseEvent>
#include <QTabletEvent>

namespace {
QString mouseSourceName(Qt::MouseEventSource source)
{
    switch (source) {
    case Qt::MouseEventNotSynthesized:
        return QStringLiteral("mouse");
    case Qt::MouseEventSynthesizedBySystem:
        return QStringLiteral("synth-system");
    case Qt::MouseEventSynthesizedByQt:
        return QStringLiteral("synth-qt");
    case Qt::MouseEventSynthesizedByApplication:
        return QStringLiteral("synth-app");
    }

    return QStringLiteral("mouse-unknown");
}
}

CanvasInputItem::CanvasInputItem(QQuickItem *parent)
    : QQuickItem(parent)
{
    setAcceptedMouseButtons(Qt::AllButtons);
    setAcceptHoverEvents(true);
    setCursor(QCursor(Qt::BlankCursor));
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

QString CanvasInputItem::lastInputEvent() const
{
    return m_lastInputEvent;
}

bool CanvasInputItem::event(QEvent *event)
{
    switch (event->type()) {
    case QEvent::TabletPress:
    case QEvent::TabletMove:
    case QEvent::TabletRelease: {
        auto *tabletEvent = static_cast<QTabletEvent *>(event);
        const QPointF position = tabletEvent->position();
        const qreal rawPressure = tabletEvent->pressure();
        m_lastTabletEvent.restart();
        forwardHover(position.x(), position.y(), true);

        PointerPhase phase = PointerPhase::Moved;
        QString phaseName = QStringLiteral("move");
        qreal forwardedPressure = rawPressure;
        if (event->type() == QEvent::TabletPress) {
            phase = PointerPhase::Pressed;
            phaseName = QStringLiteral("press");
            m_tabletActive = true;
        } else if (event->type() == QEvent::TabletRelease) {
            phase = PointerPhase::Released;
            phaseName = QStringLiteral("release");
            forwardedPressure = 0.0;
            m_tabletActive = false;
        } else {
            m_tabletActive = true;
        }

        setLastInputEvent(QStringLiteral("tablet %1 raw %2 sent %3")
                              .arg(phaseName)
                              .arg(rawPressure, 0, 'f', 3)
                              .arg(forwardedPressure, 0, 'f', 3));
        forwardPointer(phase, position.x(), position.y(), forwardedPressure);
        event->accept();
        return true;
    }
    default:
        return QQuickItem::event(event);
    }
}

void CanvasInputItem::hoverEnterEvent(QHoverEvent *event)
{
    forwardHover(event->position().x(), event->position().y(), true);
    event->accept();
}

void CanvasInputItem::hoverMoveEvent(QHoverEvent *event)
{
    forwardHover(event->position().x(), event->position().y(), true);
    event->accept();
}

void CanvasInputItem::hoverLeaveEvent(QHoverEvent *event)
{
    forwardHover(0.0, 0.0, false);
    event->accept();
}

void CanvasInputItem::mousePressEvent(QMouseEvent *event)
{
    if (!shouldIgnoreMouseEvent(event)) {
        const qreal pressure = mousePressure(event, 1.0);
        m_mouseStrokeActive = true;
        m_lastMousePressure = pressure;
        setLastInputEvent(QStringLiteral("%1 press sent %2")
                              .arg(mouseSourceName(event->source()))
                              .arg(pressure, 0, 'f', 3));
        forwardPointer(
            PointerPhase::Pressed,
            event->position().x(),
            event->position().y(),
            pressure);
    } else {
        setLastInputEvent(QStringLiteral("%1 press ignored").arg(mouseSourceName(event->source())));
    }
    event->accept();
}

void CanvasInputItem::mouseMoveEvent(QMouseEvent *event)
{
    if (!shouldIgnoreMouseEvent(event)) {
        const qreal rawPressure = mousePressure(event, 1.0);
        const qreal pressure = filteredMousePressure(rawPressure);
        if (pressure != rawPressure) {
            setLastInputEvent(QStringLiteral("%1 move filtered raw %2 sent %3")
                                  .arg(mouseSourceName(event->source()))
                                  .arg(rawPressure, 0, 'f', 3)
                                  .arg(pressure, 0, 'f', 3));
        } else {
            setLastInputEvent(QStringLiteral("%1 move sent %2")
                                  .arg(mouseSourceName(event->source()))
                                  .arg(pressure, 0, 'f', 3));
        }
        m_lastMousePressure = pressure;
        forwardPointer(
            PointerPhase::Moved,
            event->position().x(),
            event->position().y(),
            pressure);
    } else {
        setLastInputEvent(QStringLiteral("%1 move ignored").arg(mouseSourceName(event->source())));
    }
    event->accept();
}

void CanvasInputItem::mouseReleaseEvent(QMouseEvent *event)
{
    if (!shouldIgnoreMouseEvent(event)) {
        setLastInputEvent(QStringLiteral("%1 release sent 0.000").arg(mouseSourceName(event->source())));
        forwardPointer(PointerPhase::Released, event->position().x(), event->position().y(), 0.0);
    } else {
        setLastInputEvent(QStringLiteral("%1 release ignored").arg(mouseSourceName(event->source())));
    }
    m_mouseStrokeActive = false;
    m_lastMousePressure = -1.0;
    event->accept();
}

bool CanvasInputItem::shouldIgnoreMouseEvent(const QMouseEvent *event) const
{
    if (event->source() == Qt::MouseEventSynthesizedBySystem ||
        event->source() == Qt::MouseEventSynthesizedByQt ||
        event->source() == Qt::MouseEventSynthesizedByApplication) {
        return true;
    }

    return m_tabletActive || (m_lastTabletEvent.isValid() && m_lastTabletEvent.elapsed() < 200);
}

qreal CanvasInputItem::mousePressure(const QMouseEvent *event, qreal fallback) const
{
    if (!event->points().isEmpty()) {
        const qreal pressure = event->points().first().pressure();
        if (pressure > 0.0 && pressure <= 1.0) {
            return pressure;
        }
    }

    return fallback;
}

qreal CanvasInputItem::filteredMousePressure(qreal rawPressure) const
{
    // Some Qt/Wayland tablet stacks report pen motion as non-synthesized mouse
    // events and emit a final full-pressure move while the pen is being lifted.
    if (m_mouseStrokeActive && rawPressure >= 0.999 && m_lastMousePressure >= 0.0 &&
        m_lastMousePressure < 0.2) {
        return m_lastMousePressure;
    }

    return rawPressure;
}

void CanvasInputItem::setLastInputEvent(const QString &event)
{
    if (m_lastInputEvent == event) {
        return;
    }

    m_lastInputEvent = event;
    emit lastInputEventChanged();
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

void CanvasInputItem::forwardHover(qreal x, qreal y, bool visible)
{
    if (!m_controller) {
        return;
    }

    QMetaObject::invokeMethod(
        m_controller,
        "pointerHovered",
        Qt::DirectConnection,
        Q_ARG(double, static_cast<double>(x)),
        Q_ARG(double, static_cast<double>(y)),
        Q_ARG(bool, visible));
}
