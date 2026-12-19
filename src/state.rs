use std::{
    collections::HashMap,
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

use anyhow::Result;
use smithay::{
    backend::renderer::damage::OutputDamageTracker,
    desktop::{PopupManager, Space, Window, WindowSurfaceType},
    input::{Seat, SeatState},
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
            DisplayHandle,
        },
    },
    utils::{Logical, Physical, Point, Rectangle, Size, Transform, SERIAL_COUNTER},
    wayland::{
        compositor::{with_states, CompositorClientState, CompositorState},
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        shell::xdg::{ToplevelSurface, XdgShellState, XdgToplevelSurfaceData},
        shm::ShmState,
    },
};

use crate::{
    focus::FocusTarget,
    shell::{
        about_rectangle, start_menu_rectangle, taskbar_rectangle, Shell, ShellAction, WindowInfo,
        TASKBAR_HEIGHT,
    },
};

pub struct Aero {
    pub start_time: Instant,
    pub socket_name: OsString,
    pub display_handle: DisplayHandle,
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub shm_state: ShmState,
    pub output_manager_state: OutputManagerState,
    pub seat_state: SeatState<Self>,
    pub data_device_state: DataDeviceState,
    pub popups: PopupManager,
    pub space: Space<Window>,
    pub seat: Seat<Self>,
    pub shell: Shell,
    pub output: Option<Output>,
    pub output_size: Size<i32, Logical>,
    pub damage_tracker: Option<OutputDamageTracker>,
    pub focused_window: Option<Window>,
    pub restore_locations: HashMap<WlSurface, Point<i32, Logical>>,
    pub pointer_location: Point<f64, Logical>,
    pub next_window_offset: i32,
    pub running: bool,
}

impl Aero {
    pub fn new(
        display_handle: DisplayHandle,
        socket_name: OsString,
        output_size: Size<i32, Physical>,
    ) -> Result<Self> {
        let compositor_state = CompositorState::new::<Self>(&display_handle);
        let xdg_shell_state = XdgShellState::new_with_capabilities::<Self>(
            &display_handle,
            [xdg_toplevel::WmCapabilities::Maximize],
        );
        let shm_state = ShmState::new::<Self>(&display_handle, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&display_handle);
        let data_device_state = DataDeviceState::new::<Self>(&display_handle);
        let popups = PopupManager::default();
        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(&display_handle, "aero");
        seat.add_keyboard(Default::default(), 200, 25)?;
        seat.add_pointer();

        let logical_size = output_size.to_logical(1);
        let output = Output::new(
            "AERO-1".into(),
            PhysicalProperties {
                size: (0, 0).into(),
                subpixel: Subpixel::Unknown,
                make: "Aero on Linux".into(),
                model: "Smithay winit".into(),
            },
        );
        output.create_global::<Self>(&display_handle);
        let mode = Mode {
            size: output_size,
            refresh: 60_000,
        };
        output.change_current_state(
            Some(mode),
            Some(Transform::Flipped180),
            None,
            Some((0, 0).into()),
        );
        output.set_preferred(mode);

        let mut space = Space::default();
        space.map_output(&output, (0, 0));
        let damage_tracker = OutputDamageTracker::from_output(&output);
        let shell = Shell::new(
            Rectangle::from_size(logical_size),
            terminal_program().is_some(),
        );

        Ok(Self {
            start_time: Instant::now(),
            socket_name,
            display_handle,
            compositor_state,
            xdg_shell_state,
            shm_state,
            output_manager_state,
            seat_state,
            data_device_state,
            popups,
            space,
            seat,
            shell,
            output: Some(output),
            output_size: logical_size,
            damage_tracker: Some(damage_tracker),
            focused_window: None,
            restore_locations: HashMap::new(),
            pointer_location: (0.0, 0.0).into(),
            next_window_offset: 0,
            running: true,
        })
    }

    pub fn resize_output(&mut self, size: Size<i32, Physical>) {
        self.output_size = size.to_logical(1);
        if let Some(output) = &self.output {
            let mode = Mode {
                size,
                refresh: 60_000,
            };
            output.change_current_state(Some(mode), None, None, None);
            output.set_preferred(mode);
            self.damage_tracker = Some(OutputDamageTracker::from_output(output));
        }
    }

    pub fn map_toplevel(&mut self, surface: ToplevelSurface) {
        let window = Window::new_wayland_window(surface.clone());
        let offset = self.next_window_offset;
        self.next_window_offset = (self.next_window_offset + 32) % 256;
        self.space
            .map_element(window.clone(), (40 + offset, 40 + offset), true);
        self.focused_window = Some(window);
        let serial = SERIAL_COUNTER.next_serial();
        self.seat.get_keyboard().unwrap().set_focus(
            self,
            Some(FocusTarget::Surface(surface.wl_surface().clone())),
            serial,
        );
    }

    pub fn unmap_toplevel(&mut self, surface: &ToplevelSurface) {
        let window = self
            .space
            .elements()
            .find(|window| {
                window.toplevel().map(|toplevel| toplevel.wl_surface())
                    == Some(surface.wl_surface())
            })
            .cloned();
        if let Some(window) = window {
            self.space.unmap_elem(&window);
            self.restore_locations.remove(surface.wl_surface());
            if self.focused_window.as_ref() == Some(&window) {
                self.focused_window = None;
                let next = self.space.elements().last().cloned();
                if let Some(next) = next {
                    self.focus_window(next);
                } else {
                    self.clear_keyboard_focus();
                }
            }
        }
    }

    pub fn set_maximized(&mut self, surface: &ToplevelSurface, maximized: bool) {
        let size = maximized.then(|| {
            Size::from((
                self.output_size.w,
                (self.output_size.h - TASKBAR_HEIGHT).max(1),
            ))
        });
        surface.with_pending_state(|state| {
            state.size = size;
            if maximized {
                state.states.set(xdg_toplevel::State::Maximized);
            } else {
                state.states.unset(xdg_toplevel::State::Maximized);
            }
        });
        surface.send_configure();

        let window = self
            .space
            .elements()
            .find(|window| {
                window.toplevel().map(|toplevel| toplevel.wl_surface())
                    == Some(surface.wl_surface())
            })
            .cloned();
        if let Some(window) = window {
            if maximized {
                let location = self
                    .space
                    .element_location(&window)
                    .unwrap_or((40, 40).into());
                self.restore_locations
                    .insert(surface.wl_surface().clone(), location);
                self.space.map_element(window, (0, 0), false);
            } else if let Some(location) = self.restore_locations.remove(surface.wl_surface()) {
                self.space.map_element(window, location, false);
            }
        }
    }

    pub fn window_infos(&self) -> Vec<WindowInfo> {
        self.space
            .elements()
            .rev()
            .enumerate()
            .filter_map(|(index, window)| {
                let toplevel = window.toplevel()?;
                let (title, app_id) = with_states(toplevel.wl_surface(), |states| {
                    let attributes = states
                        .data_map
                        .get::<XdgToplevelSurfaceData>()
                        .unwrap()
                        .lock()
                        .unwrap();
                    (attributes.title.clone(), attributes.app_id.clone())
                });
                let title = title
                    .filter(|title| !title.is_empty())
                    .or(app_id)
                    .unwrap_or_else(|| "Wayland-Fenster".into());
                let active = self.focused_window.as_ref() == Some(window)
                    && !self.shell.model.start_menu_open
                    && !self.shell.model.show_about;
                Some(WindowInfo {
                    index,
                    title,
                    active,
                })
            })
            .collect()
    }

    pub fn window_at(&self, index: usize) -> Option<Window> {
        self.space.elements().rev().nth(index).cloned()
    }

    pub fn focus_window(&mut self, window: Window) {
        self.shell.model.close_overlays();
        for element in self.space.elements() {
            let active = element == &window;
            element.set_activated(active);
            if let Some(toplevel) = element.toplevel() {
                toplevel.send_pending_configure();
            }
        }
        self.space.raise_element(&window, true);
        self.focused_window = Some(window.clone());
        if let Some(toplevel) = window.toplevel() {
            let serial = SERIAL_COUNTER.next_serial();
            self.seat.get_keyboard().unwrap().set_focus(
                self,
                Some(FocusTarget::Surface(toplevel.wl_surface().clone())),
                serial,
            );
        }
    }

    pub fn focus_shell(&mut self) {
        let serial = SERIAL_COUNTER.next_serial();
        self.seat.get_keyboard().unwrap().set_focus(
            self,
            Some(FocusTarget::Shell(self.shell.egui.clone())),
            serial,
        );
    }

    pub fn restore_window_focus(&mut self) {
        let window = self
            .focused_window
            .clone()
            .filter(|focused| self.space.elements().any(|window| window == focused));
        let serial = SERIAL_COUNTER.next_serial();
        if let Some(window) = window {
            if let Some(toplevel) = window.toplevel() {
                self.seat.get_keyboard().unwrap().set_focus(
                    self,
                    Some(FocusTarget::Surface(toplevel.wl_surface().clone())),
                    serial,
                );
                return;
            }
        }
        self.seat
            .get_keyboard()
            .unwrap()
            .set_focus(self, Option::<FocusTarget>::None, serial);
    }

    pub fn clear_keyboard_focus(&mut self) {
        let serial = SERIAL_COUNTER.next_serial();
        self.seat
            .get_keyboard()
            .unwrap()
            .set_focus(self, Option::<FocusTarget>::None, serial);
    }

    pub fn apply_shell_action(&mut self, action: ShellAction) {
        match action {
            ShellAction::None => {}
            ShellAction::ToggleStartMenu => {
                self.shell.model.toggle_start_menu();
                if self.shell.model.start_menu_open {
                    self.focus_shell();
                } else {
                    self.restore_window_focus();
                }
            }
            ShellAction::CloseOverlays => {
                let had_overlays = self.shell.model.start_menu_open || self.shell.model.show_about;
                self.shell.model.close_overlays();
                if had_overlays {
                    self.restore_window_focus();
                }
            }
            ShellAction::FocusWindow(index) => {
                if let Some(window) = self.window_at(index) {
                    self.focus_window(window);
                }
            }
            ShellAction::LaunchTerminal => {
                self.shell.model.close_overlays();
                self.launch_terminal();
                self.restore_window_focus();
            }
            ShellAction::Quit => self.running = false,
        }
    }

    pub fn launch_terminal(&mut self) {
        match terminal_program() {
            Some(program) => match self.spawn(&program, &[]) {
                Ok(_) => self.shell.model.set_status("Terminal gestartet"),
                Err(error) => self
                    .shell
                    .model
                    .set_status(format!("Terminal konnte nicht starten: {error}")),
            },
            None => self
                .shell
                .model
                .set_status("Kein Terminalprogramm gefunden"),
        }
    }

    pub fn spawn_initial_command(&mut self, command: &[OsString]) -> Result<()> {
        let Some((program, args)) = command.split_first() else {
            return Ok(());
        };
        self.spawn(program, args)?;
        Ok(())
    }

    fn spawn(&self, program: &OsStr, args: &[OsString]) -> std::io::Result<()> {
        Command::new(program)
            .args(args)
            .env("WAYLAND_DISPLAY", &self.socket_name)
            .env("XDG_CURRENT_DESKTOP", "Aero")
            .spawn()?;
        Ok(())
    }

    pub fn surface_under(
        &self,
        position: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.space
            .element_under(position)
            .and_then(|(window, location)| {
                window
                    .surface_under(position - location.to_f64(), WindowSurfaceType::ALL)
                    .map(|(surface, point)| (surface, (point + location).to_f64()))
            })
    }

    pub fn pointer_in_shell(&self, position: Point<f64, Logical>) -> bool {
        let point = position.to_i32_round();
        let (width, height) = (self.output_size.w, self.output_size.h);
        taskbar_rectangle(width, height).contains(point)
            || (self.shell.model.start_menu_open
                && start_menu_rectangle(width, height).contains(point))
            || (self.shell.model.show_about && about_rectangle(width, height).contains(point))
    }

    pub fn pointer_target(
        &self,
        position: Point<f64, Logical>,
    ) -> Option<(FocusTarget, Point<f64, Logical>)> {
        if self.pointer_in_shell(position) {
            Some((
                FocusTarget::Shell(self.shell.egui.clone()),
                (0.0, 0.0).into(),
            ))
        } else {
            self.surface_under(position)
                .map(|(surface, location)| (FocusTarget::Surface(surface), location))
        }
    }
}

#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}

    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

fn terminal_program() -> Option<OsString> {
    if let Some(configured) = env::var_os("AERO_TERMINAL") {
        return find_executable(Path::new(&configured)).map(PathBuf::into_os_string);
    }
    [
        "foot",
        "kitty",
        "alacritty",
        "wezterm",
        "kgx",
        "gnome-terminal",
        "konsole",
        "xterm",
    ]
    .into_iter()
    .find_map(|candidate| find_executable(Path::new(candidate)).map(PathBuf::into_os_string))
}

fn find_executable(candidate: &Path) -> Option<PathBuf> {
    if candidate.components().count() > 1 {
        return executable_file(candidate).then(|| candidate.to_path_buf());
    }
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|directory| directory.join(candidate))
            .find(|path| executable_file(path))
    })
}

fn executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
