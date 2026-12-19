# Aero on Linux

Ein eigener Wayland-Compositor und eine Desktop-Shell im Stil von Windows 7 Aero. Das Projekt ist in Rust geschrieben und verwendet Smithay für Wayland-Protokolle, Input und Rendering. Hyprland, Quickshell und deren Konfigurationsdateien werden nicht verwendet.

## Aktueller Stand

Der erste lauffähige Meilenstein enthält:

- einen eigenen verschachtelten Wayland-Compositor mit eigenem Client-Socket
- XDG-Toplevel-Fenster mit Fokuswechsel und Maximieren
- Tastatur-, Mauszeiger- und Scroll-Input für Wayland-Fenster und die interne Shell
- einen eigenen blauen Aero-Verlauf als Desktop-Hintergrund
- eine Taskleiste mit Start-Orb, Fensterbuttons, Uhr und Datum
- ein Startmenü mit Suche über die bisher vorhandenen Aktionen
- Terminalstart, Über-Dialog und Beenden des Compositors
- Shm-Buffer, XDG-Popups und Data-Device-Unterstützung über Smithay

Die Shell und ihre Abläufe gehören zu diesem Projekt. Smithay stellt die Wayland- und Backend-Infrastruktur bereit, aber keine fertige Desktop-Umgebung.

## Voraussetzungen

- Rust 1.81 oder neuer inklusive Cargo
- eine C-Toolchain und `pkg-config`
- Wayland-, xkbcommon-, EGL- und GLES-Entwicklungsbibliotheken
- eine bestehende grafische Linux-Session für den verschachtelten winit-Betrieb

Unter Debian/Ubuntu werden typischerweise diese Entwicklungspakete benötigt:

```bash
sudo apt install cargo rustc pkg-config build-essential libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgles2-mesa-dev
```

Die Paketnamen können je nach Distribution abweichen.

## Bauen und starten

```bash
git clone https://github.com/Lsgserver/aero-on-linux.git
cd aero-on-linux
make build
./target/debug/aero-on-linux
```

Alternativ genügt `cargo run`. Der Compositor öffnet ein Fenster in der vorhandenen grafischen Session und stellt darunter einen eigenen Wayland-Socket bereit. Für direkt gestartete Wayland-Clients gilt:

```bash
./target/debug/aero-on-linux --command foot
```

`--command` übergibt alle folgenden Argumente an das Programm. Der Compositor setzt für diesen Prozess `WAYLAND_DISPLAY` und `XDG_CURRENT_DESKTOP=Aero` automatisch passend.

Für den Terminal-Eintrag im Startmenü wird eines der Programme `foot`, `kitty`, `alacritty`, `wezterm`, `kgx`, `gnome-terminal`, `konsole` oder `xterm` gesucht. Ein eigenes Programm lässt sich als Name oder absoluter Pfad festlegen:

```bash
AERO_TERMINAL=/usr/bin/foot ./target/debug/aero-on-linux
```

## Bedienung

- **Super/Tux-Taste** oder **Start-Orb**: Startmenü öffnen und schließen
- **Suche im Startmenü**: vorhandene Aktionen nach ihrem Namen filtern
- **Escape**: Startmenü oder Über-Dialog schließen
- **Fensterbutton**: das zugehörige Fenster in den Vordergrund holen
- **Klick auf ein Fenster**: dieses Fenster fokussieren
- **Compositor beenden**: beendet die aktuelle Aero-Session

## Entwicklung und Tests

```bash
make fmt       # Formatierung prüfen
make clippy    # Clippy mit Warnungen als Fehler
make test      # Unit-Tests
make check     # cargo check
make build     # Debug-Build
```

Die Tests decken unter anderem Startargumente, Menüaktionen, Suchfilter, Shell-Geometrie, den ersten egui-Frame und die Hintergrundgeometrie ab.

## Grenzen des Prototyps

Dies ist noch keine vollständige Desktop-Umgebung und kein direkter Ersatz für die momentan laufende Linux-Session:

- Derzeit existiert nur das verschachtelte winit-Backend, kein DRM/KMS-Backend für den direkten Start auf der Konsole.
- Echter Aero-Background-Blur, eigene Fensterdekorationen sowie interaktives Verschieben und Skalieren fehlen noch.
- Das Startmenü durchsucht noch keine installierten `.desktop`-Dateien.
- Multi-Monitor-Betrieb, XWayland, Minimieren, Fenster-Vorschauen, Jump Lists und ein System-Tray sind nicht implementiert.
- Es gibt noch keine Display-Manager-, Sitzungs- oder Systemeinstellungsintegration.

Weitere Details stehen in [docs/architecture.md](docs/architecture.md).

## Marken

Windows und Windows Aero sind Marken der Microsoft Corporation. Dieses Projekt ist eine eigenständige optische Hommage und enthält weder Microsoft-Code noch Microsoft-Bildmaterial.
