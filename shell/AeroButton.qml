import QtQuick

Rectangle {
    id: root

    signal clicked()

    property alias text: label.text
    property bool highlighted: false
    property bool hovered: false

    implicitWidth: Math.max(80, label.implicitWidth + 20)
    implicitHeight: 32
    radius: 4
    border.width: 1
    border.color: root.hovered || root.highlighted ? "#f4fbff" : "#6f9eb8"
    gradient: Gradient {
        GradientStop { position: 0.0; color: root.hovered || root.highlighted ? "#f8fdff" : "#e4f3fa" }
        GradientStop { position: 0.5; color: root.hovered || root.highlighted ? "#b9e2f4" : "#b4d5e5" }
        GradientStop { position: 1.0; color: root.hovered || root.highlighted ? "#79b9da" : "#789fb5" }
    }

    Text {
        id: label
        anchors.centerIn: parent
        color: "#12344a"
        font.pixelSize: 12
        font.bold: root.highlighted
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onEntered: root.hovered = true
        onExited: root.hovered = false
        onClicked: root.clicked()
    }
}
