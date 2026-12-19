import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import QtQuick
import QtQuick.Layouts

PanelWindow {
    id: root

    required property var modelData
    required property string timeText
    required property string dateText

    property bool startMenuOpen: false
    property var screenToplevels: {
        var monitors = Hyprland.monitors.values
        var monitor = monitors.length > 0 ? Hyprland.monitorFor(modelData) : null
        return Hyprland.toplevels.values.filter(function(toplevel) {
            if (!monitor || !toplevel.monitor)
                return true
            return toplevel.monitor === monitor
        })
    }

    screen: modelData
    anchors {
        left: true
        right: true
        bottom: true
    }
    implicitHeight: theme.taskbarHeight
    exclusiveZone: theme.taskbarHeight
    color: "transparent"
    WlrLayershell.namespace: "aero-on-linux-taskbar"
    BackgroundEffect.blurRegion: Region { item: root.contentItem }

    Theme {
        id: theme
    }

    Rectangle {
        anchors.fill: parent
        border.width: 1
        border.color: theme.glassBorder
        gradient: Gradient {
            GradientStop { position: 0.0; color: theme.glassTop }
            GradientStop { position: 0.48; color: theme.glassMiddle }
            GradientStop { position: 1.0; color: theme.glassBottom }
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        height: 1
        color: Qt.rgba(1.0, 1.0, 1.0, 0.75)
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 3
        anchors.rightMargin: 6
        anchors.topMargin: 3
        anchors.bottomMargin: 3
        spacing: 5

        StartOrb {
            Layout.preferredWidth: 42
            Layout.preferredHeight: 36
            Layout.alignment: Qt.AlignVCenter
            active: root.startMenuOpen
            onActivated: root.startMenuOpen = !root.startMenuOpen
        }

        Rectangle {
            Layout.preferredWidth: 1
            Layout.fillHeight: true
            color: Qt.rgba(1.0, 1.0, 1.0, 0.38)
        }

        ListView {
            id: taskList
            Layout.fillWidth: true
            Layout.fillHeight: true
            orientation: ListView.Horizontal
            model: root.screenToplevels
            spacing: 4
            clip: true
            interactive: contentWidth > width
            boundsBehavior: Flickable.StopAtBounds

            delegate: TaskButton {
                required property var modelData

                toplevel: modelData
                height: taskList.height
                width: Math.max(132, Math.min(248, (taskList.width - Math.max(0, taskList.count - 1) * taskList.spacing) / Math.max(1, taskList.count)))
            }
        }

        Rectangle {
            Layout.preferredWidth: 106
            Layout.fillHeight: true
            radius: 4
            border.width: 1
            border.color: Qt.rgba(0.85, 0.96, 1.0, 0.55)
            gradient: Gradient {
                GradientStop { position: 0.0; color: Qt.rgba(0.75, 0.92, 1.0, 0.48) }
                GradientStop { position: 1.0; color: Qt.rgba(0.05, 0.25, 0.40, 0.60) }
            }

            Column {
                anchors.centerIn: parent
                spacing: 0

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.timeText
                    color: theme.whiteText
                    style: Text.Outline
                    styleColor: theme.textShadow
                    font.pixelSize: 14
                    font.bold: true
                }

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.dateText
                    color: theme.whiteText
                    style: Text.Outline
                    styleColor: theme.textShadow
                    font.pixelSize: 10
                }
            }
        }
    }

    StartMenu {
        open: root.startMenuOpen
        anchor.window: root
        onDismissed: root.startMenuOpen = false
    }
}
