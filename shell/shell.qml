import Quickshell
import Quickshell.Hyprland
import QtQuick

Scope {
    id: root

    property string timeText: Qt.formatDateTime(clock.date, "hh:mm")
    property string dateText: Qt.formatDateTime(clock.date, "dd.MM.yyyy")

    SystemClock {
        id: clock
        precision: SystemClock.Minutes
    }

    Connections {
        target: Hyprland

        function onRawEvent(event) {
            var refreshEvents = ["openwindow", "closewindow", "activewindow", "windowtitle", "windowtitlev2", "movewindow", "workspace", "focusedmon", "monitoradded", "monitorremoved"]
            if (refreshEvents.indexOf(event.name) >= 0) {
                Hyprland.refreshToplevels()
                Hyprland.refreshWorkspaces()
                Hyprland.refreshMonitors()
            }
        }
    }

    Variants {
        model: Quickshell.screens

        AeroBar {
            screen: modelData
            timeText: root.timeText
            dateText: root.dateText
        }
    }
}
