import QtQuick

Rectangle {
    id: root

    signal activated()

    property bool active: false
    property bool hovered: false
    property var tileColors: ["#ef5b4c", "#78b843", "#4b9fd8", "#f2c94c"]

    radius: width / 2
    scale: hovered ? 1.06 : 1.0
    border.width: 1
    border.color: active ? "#ffffff" : Qt.rgba(0.75, 0.93, 1.0, 0.95)
    gradient: Gradient {
        GradientStop { position: 0.0; color: root.hovered || root.active ? "#d9f5ff" : "#a9e2f7" }
        GradientStop { position: 0.45; color: root.hovered || root.active ? "#54b5e6" : "#277eaf" }
        GradientStop { position: 1.0; color: "#073d67" }
    }

    Behavior on scale {
        NumberAnimation { duration: 100; easing.type: Easing.OutQuad }
    }

    Rectangle {
        anchors.fill: parent
        anchors.margins: 2
        radius: width / 2
        color: "transparent"
        border.width: 1
        border.color: Qt.rgba(1.0, 1.0, 1.0, 0.38)
    }

    Grid {
        anchors.centerIn: parent
        width: 21
        height: 17
        columns: 2
        rows: 2
        columnSpacing: 2
        rowSpacing: 2

        Repeater {
            model: 4

            Rectangle {
                width: 9
                height: 7
                radius: 1
                color: root.tileColors[index]
                border.width: 1
                border.color: Qt.rgba(1.0, 1.0, 1.0, 0.65)
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onEntered: root.hovered = true
        onExited: root.hovered = false
        onClicked: root.activated()
    }
}
