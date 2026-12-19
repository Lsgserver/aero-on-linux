# Architektur

## Komponenten

- **Hyprland**: Wayland-Compositor, Fensterverwaltung, Animationen, Transparenz und Blur.
- **Quickshell**: native QML-Shell für Taskleiste, Startmenü, Anwendungssuche und Uhr.
- **Hyprpaper**: Darstellung des mitgelieferten Desktop-Hintergrunds.
- **Desktop Entries**: vorhandene `.desktop`-Dateien liefern Anwendungen, Symbole und Startbefehle.

## Grenzen des ersten Meilensteins

Das Projekt schreibt keinen eigenen Compositor und emuliert keine Windows-API. Fensterrahmen werden durch Hyprland und die jeweiligen Toolkits der Anwendungen gezeichnet; ihr Aussehen kann daher zwischen GTK-, Qt- und XWayland-Anwendungen variieren. Der Aero-Look ist eine moderne Nachbildung, keine pixelgenaue Windows-7-Kopie.

## Installationsmodell

Die Installation erfolgt ausschließlich im Benutzerverzeichnis. Die vorhandene Hyprland-Hauptkonfiguration wird nicht überschrieben; sie muss die Aero-Konfiguration einmalig per `source` einbinden.
