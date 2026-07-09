import QtQuick
import CanvasQt
import CanvasRust

Window {
    id: root
    width: 1200
    height: 800
    visible: false
    color: "transparent"
    title: "Canvas MVP"
    flags: transparentFullscreen
        ? (Qt.Window | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
            | (clickThrough ? Qt.WindowTransparentForInput : 0))
        : Qt.Window

    CanvasController {
        id: rustController
    }

    property var controller: rustController
    property bool transparentFullscreen: false
    property bool clickThrough: false
    property string regularBackgroundKind: "dotted"
    property color solidBackgroundColor: "#202124"
    property color dottedBackgroundColor: "#202124"
    property color dotColor: "#54585f"
    property real dotSpacing: 32
    property real dotRadius: 1.2
    property color lineBackgroundColor: "#202124"
    property color lineColor: "#3c4043"
    property real lineSpacing: 64
    property real lineWidth: 1

    component ToolbarButton: Rectangle {
        property string label: ""
        property bool selected: false
        signal clicked

        width: 96
        height: parent.height
        radius: 6
        color: selected ? "#4c8bf5" : "#3c4043"

        Text {
            anchors.centerIn: parent
            text: parent.label
            color: "white"
        }

        MouseArea {
            anchors.fill: parent
            onClicked: parent.clicked()
        }
    }

    function applyRegularBackground() {
        if (regularBackgroundKind === "solid") {
            root.controller.setSolidBackground(
                solidBackgroundColor.r,
                solidBackgroundColor.g,
                solidBackgroundColor.b,
                solidBackgroundColor.a)
        } else if (regularBackgroundKind === "lines") {
            root.controller.setLineBackground(
                lineBackgroundColor.r,
                lineBackgroundColor.g,
                lineBackgroundColor.b,
                lineBackgroundColor.a,
                lineColor.r,
                lineColor.g,
                lineColor.b,
                lineColor.a,
                lineSpacing,
                lineWidth)
        } else {
            root.controller.setDottedBackground(
                dottedBackgroundColor.r,
                dottedBackgroundColor.g,
                dottedBackgroundColor.b,
                dottedBackgroundColor.a,
                dotColor.r,
                dotColor.g,
                dotColor.b,
                dotColor.a,
                dotSpacing,
                dotRadius)
        }
    }

    function enterTransparentFullscreen() {
        transparentFullscreen = true
        clickThrough = false
        root.controller.setTransparentBackground()
        root.visibility = Window.FullScreen
    }

    function exitTransparentFullscreen() {
        clickThrough = false
        transparentFullscreen = false
        root.visibility = Window.Windowed
        applyRegularBackground()
    }

    function toggleTransparentFullscreen() {
        if (transparentFullscreen) {
            exitTransparentFullscreen()
        } else {
            enterTransparentFullscreen()
        }
    }

    function toggleClickThrough() {
        if (!transparentFullscreen) {
            enterTransparentFullscreen()
        }
        clickThrough = !clickThrough
    }

    Component.onCompleted: applyRegularBackground()

    Shortcut {
        sequence: "F11"
        onActivated: root.toggleTransparentFullscreen()
    }

    Shortcut {
        sequence: "Escape"
        enabled: root.transparentFullscreen && !root.clickThrough
        onActivated: root.exitTransparentFullscreen()
    }

    Shortcut {
        sequence: "Ctrl+Shift+X"
        onActivated: root.toggleClickThrough()
    }

    Rectangle {
        anchors.fill: parent
        color: "transparent"

        Rectangle {
            id: toolbar
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            height: 48
            visible: !root.transparentFullscreen
            color: "#2b2d30"

            Row {
                anchors.fill: parent
                anchors.leftMargin: 8
                anchors.rightMargin: 8
                anchors.topMargin: 8
                anchors.bottomMargin: 8
                spacing: 8

                ToolbarButton {
                    label: "Circle"
                    selected: root.controller.activeTool === "circle"
                    onClicked: root.controller.selectCircleBrush()
                }

                ToolbarButton {
                    label: "Erase"
                    selected: root.controller.activeTool === "erase"
                    onClicked: root.controller.selectEraseBrush()
                }

                ToolbarButton {
                    label: "Cursor A"
                    selected: root.controller.cursorMode === "solid"
                    onClicked: root.controller.selectSolidCircleCursor()
                }

                ToolbarButton {
                    label: "Cursor B"
                    selected: root.controller.cursorMode === "inverted"
                    onClicked: root.controller.selectInvertedRingCursor()
                }

                ToolbarButton {
                    label: "Solid"
                    selected: root.regularBackgroundKind === "solid"
                    onClicked: {
                        root.regularBackgroundKind = "solid"
                        root.applyRegularBackground()
                    }
                }

                ToolbarButton {
                    label: "Dots"
                    selected: root.regularBackgroundKind === "dotted"
                    onClicked: {
                        root.regularBackgroundKind = "dotted"
                        root.applyRegularBackground()
                    }
                }

                ToolbarButton {
                    label: "Lines"
                    selected: root.regularBackgroundKind === "lines"
                    onClicked: {
                        root.regularBackgroundKind = "lines"
                        root.applyRegularBackground()
                    }
                }

                ToolbarButton {
                    label: "Overlay"
                    selected: root.transparentFullscreen
                    onClicked: root.toggleTransparentFullscreen()
                }

                ToolbarButton {
                    label: "Pass Thru"
                    selected: root.clickThrough
                    onClicked: root.toggleClickThrough()
                }

                Text {
                    height: parent.height
                    verticalAlignment: Text.AlignVCenter
                    text: "F11 overlay, Esc exit, Ctrl+Shift+X click-through"
                    color: "#bdc1c6"
                }
            }
        }

        Rectangle {
            id: canvasArea
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: root.transparentFullscreen ? parent.top : toolbar.bottom
            anchors.bottom: parent.bottom
            color: "transparent"

            function syncViewportSize() {
                root.controller.setViewportSize(width, height)
            }

            Component.onCompleted: syncViewportSize()
            onWidthChanged: syncViewportSize()
            onHeightChanged: syncViewportSize()

            CanvasRenderItem {
                anchors.fill: parent
                controller: root.controller
            }

            CanvasInputItem {
                id: input
                anchors.fill: parent
                controller: root.controller
                enabled: !root.clickThrough
            }

            Text {
                visible: false
                anchors.centerIn: parent
                text: "Rust GPU viewport " + root.controller.viewportWidth + "x" + root.controller.viewportHeight
                    + "\nFrame " + root.controller.frameGeneration
                    + "\nPressure " + root.controller.lastPressure.toFixed(3)
                    + "\nInput " + input.lastInputEvent
                    + "\nQt displays Rust's Vulkan texture"
                color: "#9aa0a6"
                horizontalAlignment: Text.AlignHCenter
            }
        }
    }
}
