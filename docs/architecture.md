# Architektur

## Ziel und Abgrenzung

Aero on Linux besteht aus einem eigenen Compositor und einer eigenen Shell. Smithay liefert die Wayland-Protokollimplementierung, den winit-/EGL-Hintergrund und Rendering-Bausteine. Fensterverwaltung, Fokusregeln, Tastenkürzel, Shell-Zustand, Aero-Darstellung und Anwendungsstarts werden im Code dieses Projekts implementiert.

Es gibt keine Abhängigkeit zu Hyprland, Quickshell, QML oder einer Hyprland-Konfiguration.

## Komponenten

- `src/main.rs`: Startargumente, Wayland-Socket, winit-Eventloop, Client-Annahme und Frame-Submission
- `src/state.rs`: Compositor-Zustand, Output, `Space`, Fensterfokus, Maximieren und Prozessstarts
- `src/handlers.rs`: Smithay-Handler und Delegates für Compositor, XDG-Shell, Seat, Shm, Output und Data Device
- `src/focus.rs`: `FocusTarget` als gemeinsame Tastatur- und Pointer-Route für `WlSurface` und die egui-Shell
- `src/input.rs`: Übersetzung der winit-Inputereignisse sowie globale Super- und Escape-Kürzel
- `src/shell.rs`: egui-Oberfläche, Shell-Modell, Suchfilter, Aktionen und Bildschirmbereiche
- `src/render.rs`: Aero-Verlauf, Rendering der Wayland-Fenster und Überlagerung der Shell

## Start und Client-Verbindung

`main.rs` erzeugt zunächst ein `Display<Aero>` und bindet automatisch einen freien Wayland-Socket. Danach initialisiert Smithay den winit-Graphics-Backend mit einem `GlowRenderer`. `Aero::new` registriert die Wayland-Globals, erzeugt Output und Seat und initialisiert die interne Shell.

Prozesse aus `--command` oder dem Terminal-Eintrag erben nicht den Socket der äußeren Session. `Aero::spawn` setzt ausdrücklich `WAYLAND_DISPLAY` auf den eigenen Socket und `XDG_CURRENT_DESKTOP` auf `Aero`.

Neue Clients werden in die Eventloop aufgenommen. `display.dispatch_clients` verarbeitet ihre Wayland-Anfragen; anschließend wird ein Frame gezeichnet und an den winit-Backend übergeben.

## Fenster und Fokus

`XdgShellHandler::new_toplevel` übergibt neue Toplevels an `Aero::map_toplevel`. Dort erzeugt das Projekt ein Smithay-`Window`, mappt es mit versetzter Startposition in den eigenen `Space` und setzt den Tastaturfokus.

`FocusTarget` besitzt zwei Varianten:

- `Surface(WlSurface)` leitet Input an einen Wayland-Client weiter.
- `Shell(EguiState)` leitet Input an die interne Desktop-Shell weiter.

Dadurch können Wayland-Fenster und egui-Widgets dieselbe Seat-Infrastruktur verwenden, ohne die Shell als zusätzliches Wayland-Fenster zu betreiben. Ein Klick auf ein Fenster hebt es an und aktiviert es. Beim Öffnen der Shell wird der Fokus auf die Shell gelegt; beim Schließen erhält das vorherige Fenster den Fokus zurück.

Maximieren konfiguriert die Fläche oberhalb der Taskleiste. Die vorherige Position wird für das spätere Wiederherstellen gespeichert.

## Shell

`ShellModel` hält Startmenü, Über-Dialog, Suchtext, Terminalverfügbarkeit und Statusmeldungen. `build_ui` erzeugt daraus die egui-Oberfläche und liefert eine `ShellAction` zurück. Erst `Aero::apply_shell_action` führt seiteneffektbehaftete Aktionen wie Fokuswechsel, Prozessstart oder Beenden aus.

Die derzeitigen Aktionen sind Terminal, Über und Beenden. Die Suche filtert diese Einträge; sie durchsucht noch keine Desktop-Einträge des Systems.

Für Pointer-Hit-Tests besitzt das Projekt eigene Rechtecke für Taskleiste, Startmenü und Über-Dialog. Diese Geometrie wird mit den Unit-Tests gegen die Output-Grenzen geprüft.

`smithay-egui 0.2.0` wertet `used_rect` nach dem egui-Passwechsel aus. `prime_egui_layout` führt deshalb beim Shell-Start einen verworfenen Layoutpass aus, damit bereits der erste echte Renderframe eine endliche Damage-Geometrie besitzt.

## Rendering

Pro Frame entsteht folgende Reihenfolge:

1. `gradient_elements` erzeugt horizontale Farbstreifen für den eigenen blauen Hintergrund.
2. `space::render_output` zeichnet Hintergrund und XDG-Fenster über den `OutputDamageTracker`.
3. Die egui-Shell wird als transparentes Texturelement über dem Ergebnis gezeichnet.
4. Wayland-Fenster erhalten Frame-Callbacks; Space und Popups werden aktualisiert.

Die Shell ist damit eine echte interne Overlay-Ebene und kein QML-Fenster eines externen Programms.

## Backend und Grenzen

Der aktuelle Meilenstein verwendet ausschließlich `backend_winit`. Er läuft daher in einem Fenster einer vorhandenen Session und ist noch kein DRM/KMS-Compositor für einen direkten Konsolenstart.

Ebenso fehlen bisher echte Glas-/Blur-Effekte, Server-Side-Decorations, interaktives Verschieben und Skalieren, Multi-Monitor-Unterstützung, XWayland und eine vollständige Anwendungs- oder Systemeinstellungsverwaltung.
