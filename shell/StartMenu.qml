import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import Quickshell.Widgets
import QtQuick
import QtQuick.Layouts

PopupWindow {
    id: root

    signal dismissed()

    property bool open: false
    property string pendingAction: ""
    property alias query: searchInput.text
    property string pendingActionText: pendingAction === "logout" ? "Möchtest du dich wirklich abmelden?" : pendingAction === "reboot" ? "Möchtest du wirklich neu starten?" : "Möchtest du wirklich herunterfahren?"
    property var filteredApplications: {
        var needle = query.trim().toLowerCase()
        var apps = Array.from(DesktopEntries.applications.values)
        apps.sort(function(a, b) { return a.name.localeCompare(b.name) })
        return apps.filter(function(entry) {
            var haystack = (entry.name + " " + (entry.comment || "") + " " + (entry.genericName || "") + " " + entry.keywords.join(" ")).toLowerCase()
            return needle.length === 0 || haystack.indexOf(needle) >= 0
        }).slice(0, 6)
    }

    implicitWidth: 420
    implicitHeight: 500
    visible: open
    grabFocus: true
    color: "transparent"
    anchor.rect.x: 4
    anchor.rect.y: -root.implicitHeight - 6
    BackgroundEffect.blurRegion: Region { item: root.contentItem }

    onVisibleChanged: {
        if (!visible)
            root.dismissed()
    }

    onOpenChanged: {
        pendingAction = ""
        if (open) {
            searchInput.text = ""
            Qt.callLater(function() {
                if (root.open)
                    searchInput.forceActiveFocus()
            })
        }
    }

    Theme {
        id: theme
    }

    function launch(entry) {
        if (entry === null || entry === undefined)
            return
        entry.execute()
        root.dismissed()
    }

    function launchFirst() {
        if (filteredApplications.length > 0)
            launch(filteredApplications[0])
    }

    function executePendingAction() {
        var action = pendingAction
        pendingAction = ""
        if (action === "logout")
            Hyprland.dispatch("exit")
        else if (action === "reboot")
            Quickshell.execDetached(["systemctl", "reboot"])
        else if (action === "poweroff")
            Quickshell.execDetached(["systemctl", "poweroff"])
        root.dismissed()
    }

    Rectangle {
        anchors.fill: parent
        radius: 8
        border.width: 1
        border.color: Qt.rgba(1.0, 1.0, 1.0, 0.95)
        gradient: Gradient {
            GradientStop { position: 0.0; color: theme.menuTop }
            GradientStop { position: 1.0; color: theme.menuBottom }
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        height: 92
        radius: 8
        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(1.0, 1.0, 1.0, 0.65) }
            GradientStop { position: 1.0; color: Qt.rgba(1.0, 1.0, 1.0, 0.0) }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 10
        spacing: 8

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 48
            spacing: 10

            StartOrb {
                Layout.preferredWidth: 42
                Layout.preferredHeight: 42
                enabled: false
            }

            Column {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: "Aero on Linux"
                    color: theme.menuText
                    font.pixelSize: 21
                    font.bold: true
                }

                Text {
                    text: Quickshell.env("USER") || "Wayland-Benutzer"
                    color: theme.menuMutedText
                    font.pixelSize: 11
                    elide: Text.ElideRight
                    width: parent.width
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            radius: 4
            color: Qt.rgba(1.0, 1.0, 1.0, 0.88)
            border.width: 1
            border.color: searchInput.activeFocus ? theme.accentHover : "#6f9eb8"

            Text {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                anchors.margins: 9
                visible: searchInput.text.length === 0
                text: "Programme suchen"
                color: "#66899d"
                font.pixelSize: 13
            }

            TextInput {
                id: searchInput
                anchors.fill: parent
                anchors.margins: 8
                color: theme.menuText
                selectionColor: theme.accent
                selectedTextColor: "#ffffff"
                font.pixelSize: 13
                verticalAlignment: TextInput.AlignVCenter
                selectByMouse: true
                clip: true
                Keys.onEscapePressed: root.dismissed()
                Keys.onReturnPressed: root.launchFirst()
                Keys.onEnterPressed: root.launchFirst()
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ListView {
                id: appList
                anchors.fill: parent
                model: root.filteredApplications
                spacing: 2
                clip: true
                visible: count > 0
                boundsBehavior: Flickable.StopAtBounds

                delegate: Rectangle {
                    required property var modelData

                    width: appList.width
                    height: 44
                    radius: 4
                    color: entryMouse.containsMouse ? Qt.rgba(1.0, 1.0, 1.0, 0.72) : "transparent"
                    border.width: entryMouse.containsMouse ? 1 : 0
                    border.color: Qt.rgba(1.0, 1.0, 1.0, 0.85)

                    IconImage {
                        id: entryIcon
                        anchors.left: parent.left
                        anchors.leftMargin: 7
                        anchors.verticalCenter: parent.verticalCenter
                        width: 30
                        height: 30
                        implicitSize: 30
                        asynchronous: true
                        mipmap: true
                        source: Quickshell.iconPath(modelData.icon, "application-x-executable")
                    }

                    Column {
                        anchors.left: entryIcon.right
                        anchors.leftMargin: 9
                        anchors.right: parent.right
                        anchors.rightMargin: 8
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 1

                        Text {
                            width: parent.width
                            text: modelData.name
                            color: theme.menuText
                            font.pixelSize: 13
                            font.bold: true
                            elide: Text.ElideRight
                        }

                        Text {
                            width: parent.width
                            text: modelData.genericName || modelData.comment
                            visible: text.length > 0
                            color: theme.menuMutedText
                            font.pixelSize: 10
                            elide: Text.ElideRight
                        }
                    }

                    MouseArea {
                        id: entryMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.launch(modelData)
                    }
                }
            }

            Text {
                anchors.centerIn: parent
                visible: appList.count === 0
                text: "Keine Anwendung gefunden"
                color: theme.menuMutedText
                font.pixelSize: 13
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 32
            spacing: 6

            AeroButton {
                Layout.fillWidth: true
                text: "Abmelden"
                onClicked: root.pendingAction = "logout"
            }

            AeroButton {
                Layout.fillWidth: true
                text: "Neu starten"
                onClicked: root.pendingAction = "reboot"
            }

            AeroButton {
                Layout.fillWidth: true
                text: "Herunterfahren"
                onClicked: root.pendingAction = "poweroff"
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: root.pendingAction.length > 0
        enabled: visible
        radius: 8
        color: Qt.rgba(0.02, 0.12, 0.18, 0.78)

        MouseArea {
            anchors.fill: parent
        }

        ColumnLayout {
            anchors.centerIn: parent
            width: parent.width - 48
            spacing: 18

            Text {
                Layout.fillWidth: true
                text: root.pendingActionText
                color: "#ffffff"
                font.pixelSize: 16
                font.bold: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 10

                AeroButton {
                    Layout.fillWidth: true
                    text: "Abbrechen"
                    onClicked: root.pendingAction = ""
                }

                AeroButton {
                    Layout.fillWidth: true
                    text: "Ausführen"
                    highlighted: true
                    onClicked: root.executePendingAction()
                }
            }
        }
    }
}
