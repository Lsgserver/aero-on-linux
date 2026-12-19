# Architektur

## Komponenten

- **Hyprland**: Wayland-Compositor, Fensterverwaltung, Animationen, Transparenz und Blur.
- **Quickshell**: native QML-Shell für Taskleiste, Startmenü, Anwendungssuche und Uhr.
- **Hyprpaper**: Darstellung des mitgelieferten Desktop-Hintergrunds; zur Laufzeit optional.
- **Desktop Entries**: vorhandene `.desktop`-Dateien liefern Anwendungen, Symbole und Startbefehle.

## Datenfluss

`shell/shell.qml` erzeugt über `Variants` für jeden verbundenen Bildschirm eine `AeroBar`. Die Uhr kommt aus `SystemClock`. Hyprland-Ereignisse aktualisieren Fenster-, Workspace- und Monitorinformationen.

`AeroBar` filtert `Hyprland.toplevels` nach dem eigenen Monitor. Ein Klick auf einen Fensterbutton ruft `focuswindow address:...` auf. `StartMenu` ist ein an die Taskleiste verankertes `PopupWindow`; `grabFocus` schließt es bei einem Klick außerhalb.

Das Startmenü liest `DesktopEntries.applications`, sortiert die Einträge und filtert sie reaktiv nach dem Suchtext. Das Starten erfolgt über `DesktopEntry.execute()`. Energieaktionen werden über Hyprland beziehungsweise `systemctl` erst nach einer Bestätigung ausgegeben.

`PanelWindow` und `PopupWindow` verwenden `BackgroundEffect.blurRegion` für nativen Background-Blur. Die halbtransparenten Gradienten und Lichtkanten liegen in `Theme.qml` und den jeweiligen Komponenten.

## Dateistruktur

- `hyprland/aero.conf`: Compositor-Effekte und Autostart
- `shell/`: QML-Shell und wiederverwendbare Aero-Komponenten
- `assets/`: generierter Original-Hintergrund
- `scripts/run.sh`: Start in einer vorhandenen Hyprland-Session
- `scripts/install.sh`: benutzerlokale Installation und Include-Datei
- `scripts/generate_wallpaper.py`: deterministischer PNG-Generator ohne Bildbibliotheken
- `scripts/validate.py` und `tests/`: statische Projekt- und Asset-Prüfungen

## Installationsmodell

Die Installation erfolgt ausschließlich im Benutzerverzeichnis. Sie überschreibt die vorhandene Hyprland-Hauptkonfiguration nicht. Der Installer erzeugt eine separate Include-Datei; Nutzer binden diese einmalig per `source` ein.

Der Launcher erzeugt seine Hyprpaper-Konfiguration zur Laufzeit unter `$XDG_RUNTIME_DIR` und verwendet absolute Pfade. Dadurch sind keine Expandierungen von `~` durch Hyprpaper erforderlich.

## Grenzen des ersten Meilensteins

Das Projekt schreibt keinen eigenen Compositor und emuliert keine Windows-API. Fensterrahmen werden durch Hyprland und die jeweiligen Toolkits der Anwendungen gezeichnet; ihr Aussehen kann daher zwischen GTK-, Qt- und XWayland-Anwendungen variieren. Der Aero-Look ist eine moderne Nachbildung, keine pixelgenaue Windows-7-Kopie.

Nicht enthalten sind derzeit Fenster-Vorschauen, Jump Lists, Taskleisten-Minimieren und ein vollständiger System-Tray. Quickshell führt Desktop-Einträge mit `Terminal=true` laut eigener API ohne spezielles Terminal-Programm aus.
