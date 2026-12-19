# Aero on Linux

Ein nativer Wayland-Desktop im Stil von Windows 7 Aero. Das Projekt kombiniert Hyprland als Compositor mit einer Quickshell-Shell und wird als Overlay in eine bestehende Hyprland-Konfiguration eingebunden.

## Aktueller Stand

Der erste Prototyp enthält:

- Aero-Glas, Background-Blur, helle Fensterkanten und dezente Schatten
- eine Taskleiste pro Monitor mit Start-Orb, Fensterbuttons, Uhr und Datum
- Fensterfokussierung über die Taskleiste, gefiltert nach Monitor
- ein Startmenü mit Suche über installierte Desktop-Einträge und App-Symbolen
- Start per Maus oder Enter, Schließen per Escape oder Klick außerhalb
- Bestätigungsdialoge für Abmelden, Neustart und Herunterfahren
- einen eigenen generierten Full-HD-Hintergrund
- eine benutzerlokale Installation ohne Root-Rechte

## Voraussetzungen

- eine laufende Hyprland-Wayland-Session mit `hyprctl`
- Quickshell 0.3 oder neuer mit Qt 6, QML und dem Hyprland-Modul
- optional Hyprpaper für den Hintergrund
- `systemctl` für Neustart und Herunterfahren
- Python 3 nur für Tests und das Neugenerieren des Hintergrunds

Für den Background-Blur muss der Compositor `ext-background-effect-v1` unterstützen. Ohne diese Unterstützung bleibt die Shell transparent, zeigt aber keinen Blur.

## Installation

```bash
git clone https://github.com/Lsgserver/aero-on-linux.git
cd aero-on-linux
./scripts/install.sh
```

Das Skript installiert nach `~/.local/share/aero-on-linux`, erstellt `~/.local/bin/aero-on-linux` und schreibt eine Include-Datei nach `~/.config/hypr/aero-on-linux.conf`. Bei abweichenden XDG-Verzeichnissen gelten die vom Skript ausgegebenen Pfade.

Füge anschließend diese Zeile in `~/.config/hypr/hyprland.conf` ein:

```ini
source = ~/.config/hypr/aero-on-linux.conf
```

Die vorhandene Hauptkonfiguration wird vom Installer nicht verändert. Starte Hyprland danach neu. Für die aktuelle Session kannst du die Shell auch einmal manuell starten:

```bash
~/.local/bin/aero-on-linux
```

## Direkter Test ohne Installation

Innerhalb einer bestehenden Hyprland-Session:

```bash
./scripts/run.sh
```

Dieser Modus startet Shell und optional Hyprpaper, wendet aber nicht die Fensterregeln aus `hyprland/aero.conf` an.

## Bedienung

- **Start-Orb**: öffnet oder schließt das Startmenü.
- **Suche**: filtert Name, Beschreibung, generischen Namen und Schlagwörter der installierten Anwendungen.
- **Enter**: startet den ersten Treffer; **Escape** schließt das Menü.
- **Fensterbutton**: fokussiert das zugehörige Fenster über den Hyprland-Dispatcher.
- **Abmelden, Neu starten, Herunterfahren**: zeigen vor der Ausführung einen Bestätigungsdialog.

## Anpassung

- Farben und Taskleistenhöhe: `shell/Theme.qml`
- Blur, Rahmen, Schatten und Animationen: `hyprland/aero.conf`
- Hintergrund: `scripts/generate_wallpaper.py`, danach `make wallpaper`

## Verifikation

```bash
make test
```

Die Tests prüfen die Projektdateien, QML-Delimiter, Shell-Syntax, PNG-Prüfsummen und Scanlines. Ein visueller Laufzeittest muss zusätzlich auf einem System mit Hyprland und Quickshell erfolgen:

```bash
./scripts/run.sh
```

## Grenzen des Prototyps

Dies ist noch keine vollständige Windows-7-Umgebung und kein eigener Compositor. Fenster-Titelleisten werden von den jeweiligen GTK-, Qt- oder XWayland-Toolkits gezeichnet und können daher unterschiedlich aussehen. Fenster-Vorschauen, Jump Lists, Minimieren über die Taskleiste und ein vollständiger System-Tray sind noch nicht enthalten. Desktop-Einträge mit `Terminal=true` werden von Quickshell ohne besonderes Terminal-Programm ausgeführt.

Weitere Details stehen in [docs/architecture.md](docs/architecture.md).

## Marken

Windows und Windows Aero sind Marken der Microsoft Corporation. Dieses Projekt ist eine eigenständige optische Hommage und enthält weder Microsoft-Code noch Microsoft-Bildmaterial.
