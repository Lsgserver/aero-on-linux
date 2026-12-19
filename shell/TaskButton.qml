import Quickshell
import Quickshell.Hyprland
import Quickshell.Widgets
import QtQuick

Rectangle {
    id: root

    required property var toplevel

    property bool hovered: false
    property string appId: {
        if (toplevel.wayland && toplevel.wayland.appId.length > 0)
            return toplevel.wayland.appId
        var ipc = toplevel.lastIpcObject
        if (ipc && ipc["class"])
            return ipc["class"]
        return ""
    }

    radius: 4
    border.width: 1
    border.color: toplevel.activated ? Qt.rgba(0.92, 0.98, 1.0, 0.95) : Qt.rgba(0.75, 0.90, 0.98, 0.55)
    gradient: Gradient {
        GradientStop { position: 0.0; color: toplevel.activated ? Qt.rgba(0.80, 0.94, 1.0, 0.95) : root.hovered ? Qt.rgba(0.65, 0.86, 0.96, 0.85) : Qt.rgba(0.50, 0.73, 0.86, 0.68) }
        GradientStop { position: 0.5; color: toplevel.activated ? Qt.rgba(0.30, 0.62, 0.82, 0.95) : root.hovered ? Qt.rgba(0.28, 0.57, 0.75, 0.85) : Qt.rgba(0.18, 0.43, 0.61, 0.72) }
        GradientStop { position: 1.0; color: toplevel.activated ? Qt.rgba(0.08, 0.30, 0.48, 0.98) : Qt.rgba(0.07, 0.25, 0.40, 0.88) }
    }

    IconImage {
        id: icon
        anchors.left: parent.left
        anchors.leftMargin: 7
        anchors.verticalCenter: parent.verticalCenter
        width: 24
        height: 24
        implicitSize: 24
        asynchronous: true
        mipmap: true
        source: Quickshell.iconPath(root.appId, "application-x-executable")
    }

    Text {
        anchors.left: icon.right
        anchors.leftMargin: 6
        anchors.right: parent.right
        anchors.rightMargin: 7
        anchors.verticalCenter: parent.verticalCenter
        text: root.toplevel.title.length > 0 ? root.toplevel.title : root.appId
        color: "#f7fcff"
        style: Text.Outline
        styleColor: "#71062c3f"
        font.pixelSize: 12
        elide: Text.ElideRight
        maximumLineCount: 1
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 3
        height: 2
        radius: 1
        visible: root.toplevel.activated
        color: "#d9f5ff"
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onEntered: root.hovered = true
        onExited: root.hovered = false
        onClicked: {
            if (root.toplevel.address.length > 0)
                Hyprland.dispatch("focuswindow address:" + root.toplevel.address)
        }
    }
}
