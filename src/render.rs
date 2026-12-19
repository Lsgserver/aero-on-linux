use std::time::Duration;

use anyhow::{Context as _, Result};
use smithay::{
    backend::{
        renderer::{
            element::{
                solid::{SolidColorBuffer, SolidColorRenderElement},
                Element, Kind, RenderElement,
            },
            glow::GlowRenderer,
            Color32F, Frame, Renderer,
        },
        winit::WinitGraphicsBackend,
    },
    desktop::{space, Window},
    utils::{Physical, Rectangle, Size, Transform},
};

use crate::{
    shell::{build_ui, Shell, ShellAction},
    Aero,
};

const GRADIENT_STRIPS: i32 = 96;

pub fn gradient_color(position: f32) -> Color32F {
    let position = position.clamp(0.0, 1.0);
    let (start, end, local) = if position < 0.55 {
        (
            [0.055, 0.28, 0.48, 1.0],
            [0.12, 0.52, 0.72, 1.0],
            position / 0.55,
        )
    } else {
        (
            [0.12, 0.52, 0.72, 1.0],
            [0.015, 0.08, 0.18, 1.0],
            (position - 0.55) / 0.45,
        )
    };
    Color32F::new(
        start[0] + (end[0] - start[0]) * local,
        start[1] + (end[1] - start[1]) * local,
        start[2] + (end[2] - start[2]) * local,
        1.0,
    )
}

pub fn gradient_elements(size: Size<i32, Physical>) -> Vec<SolidColorRenderElement> {
    let mut elements = Vec::new();
    for index in 0..GRADIENT_STRIPS {
        let y = index * size.h / GRADIENT_STRIPS;
        let next_y = (index + 1) * size.h / GRADIENT_STRIPS;
        let height = next_y - y;
        if height == 0 {
            continue;
        }
        let color = gradient_color(index as f32 / (GRADIENT_STRIPS - 1) as f32);
        let buffer = SolidColorBuffer::new((size.w, height), color);
        elements.push(SolidColorRenderElement::from_buffer(
            &buffer,
            (0, y),
            1.0,
            1.0,
            Kind::Unspecified,
        ));
    }
    elements
}

pub fn render_frame(
    backend: &mut WinitGraphicsBackend<GlowRenderer>,
    state: &mut Aero,
) -> Result<(Rectangle<i32, Physical>, ShellAction)> {
    let size = backend.window_size();
    let damage = Rectangle::from_size(size);
    let output = state
        .output
        .clone()
        .context("Output ist nicht initialisiert")?;
    let windows = state.window_infos();
    let mut action = ShellAction::None;

    let ui_element = {
        let Shell { egui, model } = &mut state.shell;
        egui.render(
            |ctx| {
                action = build_ui(ctx, model, (size.w, size.h), &windows);
            },
            backend.renderer(),
            Rectangle::from_size(size.to_logical(1)),
            1.0,
            1.0,
        )?
    };

    let background = gradient_elements(size);
    let (renderer, mut framebuffer) = backend.bind()?;
    {
        let damage_tracker = state
            .damage_tracker
            .as_mut()
            .context("Damage-Tracker fehlt")?;
        space::render_output::<_, SolidColorRenderElement, Window, _>(
            &output,
            renderer,
            &mut framebuffer,
            1.0,
            0,
            [&state.space],
            &background,
            damage_tracker,
            [0.015, 0.08, 0.18, 1.0],
        )?;
    }

    let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
    RenderElement::<GlowRenderer>::draw(
        &ui_element,
        &mut frame,
        ui_element.src(),
        ui_element.geometry(1.0.into()),
        &[damage],
        &[],
    )?;
    let _ = frame.finish()?;
    drop(framebuffer);

    for window in state.space.elements() {
        window.send_frame(
            &output,
            state.start_time.elapsed(),
            Some(Duration::ZERO),
            |_, _| Some(output.clone()),
        );
    }
    state.space.refresh();
    state.popups.cleanup();

    Ok((damage, action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_has_distinct_endpoints() {
        let top = gradient_color(0.0);
        let bottom = gradient_color(1.0);
        assert_ne!(top, bottom);
        assert_eq!(top.a(), 1.0);
        assert_eq!(bottom.a(), 1.0);
    }

    #[test]
    fn gradient_clamps_positions() {
        assert_eq!(gradient_color(-1.0), gradient_color(0.0));
        assert_eq!(gradient_color(2.0), gradient_color(1.0));
    }

    #[test]
    fn gradient_covers_output() {
        let elements = gradient_elements(Size::from((1280, 800)));
        assert_eq!(elements.len(), GRADIENT_STRIPS as usize);
        let first = elements.first().unwrap().geometry(1.0.into());
        let last = elements.last().unwrap().geometry(1.0.into());
        assert_eq!(first.loc.y, 0);
        assert_eq!(last.loc.y + last.size.h, 800);
    }

    #[test]
    fn gradient_covers_a_single_pixel_output() {
        let elements = gradient_elements(Size::from((1, 1)));
        assert_eq!(elements.len(), 1);
        let geometry = elements[0].geometry(1.0.into());
        assert_eq!(geometry.loc.y, 0);
        assert_eq!(geometry.size.h, 1);
    }
}
