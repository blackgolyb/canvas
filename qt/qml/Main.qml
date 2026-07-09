import QtQuick
import CanvasQt
import CanvasRust

Window {
    id: root
    width: 1200
    height: 800
    visible: false
    title: "Canvas MVP"

    CanvasController {
        id: rustController
    }

    property var controller: rustController

    Rectangle {
        anchors.fill: parent
        color: "#202124"

        Rectangle {
            id: toolbar
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            height: 48
            color: "#2b2d30"

            Row {
                anchors.fill: parent
                anchors.leftMargin: 8
                anchors.rightMargin: 8
                anchors.topMargin: 8
                anchors.bottomMargin: 8
                spacing: 8

                Rectangle {
                    width: 96
                    height: parent.height
                    radius: 6
                    color: root.controller.activeTool === "circle" ? "#4c8bf5" : "#3c4043"

                    Text {
                        anchors.centerIn: parent
                        text: "Circle"
                        color: "white"
                    }

                    MouseArea {
                        anchors.fill: parent
                        onClicked: root.controller.selectCircleBrush()
                    }
                }

                Rectangle {
                    width: 96
                    height: parent.height
                    radius: 6
                    color: root.controller.activeTool === "erase" ? "#4c8bf5" : "#3c4043"

                    Text {
                        anchors.centerIn: parent
                        text: "Erase"
                        color: "white"
                    }

                    MouseArea {
                        anchors.fill: parent
                        onClicked: root.controller.selectEraseBrush()
                    }
                }

                Text {
                    height: parent.height
                    verticalAlignment: Text.AlignVCenter
                    text: "Tablet pressure is forwarded to controller"
                    color: "#bdc1c6"
                }
            }
        }

        Rectangle {
            id: canvasArea
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: toolbar.bottom
            anchors.bottom: parent.bottom
            color: "#202124"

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
            }

            Text {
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
