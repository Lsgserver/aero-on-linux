mod focus;
mod handlers;
mod input;
mod render;
mod shell;
mod state;

use std::{ffi::OsString, sync::Arc, time::Duration};

use anyhow::{bail, Context, Result};
use smithay::{
    backend::{renderer::glow::GlowRenderer, winit},
    reexports::{
        wayland_server::{Display, ListeningSocket},
        winit::{
            dpi::LogicalSize, platform::pump_events::PumpStatus, window::Window as WinitWindow,
        },
    },
};
use state::ClientState;

pub use state::Aero;

enum Startup {
    Run(Option<Vec<OsString>>),
    Exit,
}

fn main() -> Result<()> {
    init_logging();
    match parse_initial_command(std::env::args_os().skip(1).collect())? {
        Startup::Run(command) => run(command),
        Startup::Exit => {
            print_usage();
            Ok(())
        }
    }
}

fn run(initial_command: Option<Vec<OsString>>) -> Result<()> {
    let mut display: Display<Aero> = Display::new()?;
    let listener = ListeningSocket::bind_auto("aero-", 0..64).context(
        "Wayland-Socket konnte nicht erstellt werden; ist XDG_RUNTIME_DIR korrekt gesetzt?",
    )?;
    let socket_name = listener
        .socket_name()
        .context("Der Wayland-Socket hat keinen Namen")?
        .to_os_string();

    let attributes = WinitWindow::default_attributes()
        .with_title("Aero on Linux")
        .with_inner_size(LogicalSize::new(1280.0, 800.0));
    let (mut backend, mut events) = winit::init_from_attributes::<GlowRenderer>(attributes)
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    let mut state = Aero::new(display.handle(), socket_name, backend.window_size())?;

    unsafe {
        std::env::set_var("WAYLAND_DISPLAY", &state.socket_name);
        std::env::set_var("XDG_CURRENT_DESKTOP", "Aero");
    }
    if let Some(command) = initial_command {
        state.spawn_initial_command(&command)?;
    }

    let mut clients = Vec::new();
    while state.running {
        let status = events.dispatch_new_events(|event| match event {
            winit::WinitEvent::Resized { size, .. } => state.resize_output(size),
            winit::WinitEvent::Input(event) => state.process_input_event(event),
            winit::WinitEvent::CloseRequested => state.running = false,
            winit::WinitEvent::Redraw | winit::WinitEvent::Focus(_) => {}
        });
        if matches!(status, PumpStatus::Exit(_)) {
            break;
        }

        while let Some(stream) = listener.accept()? {
            let client = state
                .display_handle
                .insert_client(stream, Arc::new(ClientState::default()))?;
            clients.push(client);
        }
        display.dispatch_clients(&mut state)?;

        let (damage, action) = render::render_frame(&mut backend, &mut state)?;
        display.flush_clients()?;
        backend.submit(Some(&[damage]))?;
        state.apply_shell_action(action);
        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}

fn parse_initial_command(arguments: Vec<OsString>) -> Result<Startup> {
    let Some(flag) = arguments.first().and_then(|argument| argument.to_str()) else {
        return Ok(Startup::Run(None));
    };
    match flag {
        "-h" | "--help" => Ok(Startup::Exit),
        "-c" | "--command" => {
            if arguments.len() < 2 {
                bail!("--command benötigt ein Programm");
            }
            Ok(Startup::Run(Some(arguments[1..].to_vec())))
        }
        _ => bail!("Unbekanntes Argument: {flag}"),
    }
}

fn print_usage() {
    println!("Aero on Linux\n\nUsage: aero-on-linux [--command PROGRAM [ARG ...]]");
}

fn init_logging() {
    if let Ok(filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    } else {
        tracing_subscriber::fmt().init();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_exits_without_starting_the_compositor() {
        assert!(matches!(
            parse_initial_command(vec!["--help".into()]).unwrap(),
            Startup::Exit
        ));
    }

    #[test]
    fn command_preserves_program_and_arguments() {
        let startup =
            parse_initial_command(vec!["--command".into(), "foot".into(), "-e".into()]).unwrap();
        let Startup::Run(Some(command)) = startup else {
            panic!("expected a command");
        };
        assert_eq!(command, vec![OsString::from("foot"), OsString::from("-e")]);
    }

    #[test]
    fn missing_command_is_rejected() {
        assert!(parse_initial_command(vec!["--command".into()]).is_err());
    }

    #[test]
    fn unknown_argument_is_rejected() {
        assert!(parse_initial_command(vec!["--unknown".into()]).is_err());
    }
}
