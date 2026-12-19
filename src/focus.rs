use std::borrow::Cow;

use smithay::{
    backend::input::KeyState,
    input::{
        keyboard::{KeyboardTarget, KeysymHandle, ModifiersState},
        pointer::{
            AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent,
            GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
            GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, MotionEvent,
            PointerTarget, RelativeMotionEvent,
        },
        Seat,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{IsAlive, Serial},
    wayland::seat::WaylandFocus,
};
use smithay_egui::EguiState;

use crate::Aero;

#[derive(Clone, Debug)]
pub enum FocusTarget {
    Surface(WlSurface),
    Shell(EguiState),
}

impl FocusTarget {
    pub fn surface(&self) -> Option<&WlSurface> {
        match self {
            Self::Surface(surface) => Some(surface),
            Self::Shell(_) => None,
        }
    }
}

impl WaylandFocus for FocusTarget {
    fn wl_surface(&self) -> Option<Cow<'_, WlSurface>> {
        match self {
            Self::Surface(surface) => Some(Cow::Borrowed(surface)),
            Self::Shell(_) => None,
        }
    }
}

impl From<WlSurface> for FocusTarget {
    fn from(surface: WlSurface) -> Self {
        Self::Surface(surface)
    }
}

impl From<EguiState> for FocusTarget {
    fn from(shell: EguiState) -> Self {
        Self::Shell(shell)
    }
}

impl PartialEq for FocusTarget {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Surface(left), Self::Surface(right)) => left == right,
            (Self::Shell(left), Self::Shell(right)) => left == right,
            _ => false,
        }
    }
}

impl IsAlive for FocusTarget {
    fn alive(&self) -> bool {
        match self {
            Self::Surface(surface) => surface.alive(),
            Self::Shell(shell) => shell.alive(),
        }
    }
}

impl PointerTarget<Aero> for FocusTarget {
    fn enter(&self, seat: &Seat<Aero>, data: &mut Aero, event: &MotionEvent) {
        match self {
            Self::Surface(target) => PointerTarget::enter(target, seat, data, event),
            Self::Shell(target) => PointerTarget::enter(target, seat, data, event),
        }
    }

    fn motion(&self, seat: &Seat<Aero>, data: &mut Aero, event: &MotionEvent) {
        match self {
            Self::Surface(target) => PointerTarget::motion(target, seat, data, event),
            Self::Shell(target) => PointerTarget::motion(target, seat, data, event),
        }
    }

    fn relative_motion(&self, seat: &Seat<Aero>, data: &mut Aero, event: &RelativeMotionEvent) {
        match self {
            Self::Surface(target) => PointerTarget::relative_motion(target, seat, data, event),
            Self::Shell(target) => PointerTarget::relative_motion(target, seat, data, event),
        }
    }

    fn button(&self, seat: &Seat<Aero>, data: &mut Aero, event: &ButtonEvent) {
        match self {
            Self::Surface(target) => PointerTarget::button(target, seat, data, event),
            Self::Shell(target) => PointerTarget::button(target, seat, data, event),
        }
    }

    fn axis(&self, seat: &Seat<Aero>, data: &mut Aero, frame: AxisFrame) {
        match self {
            Self::Surface(target) => PointerTarget::axis(target, seat, data, frame),
            Self::Shell(target) => PointerTarget::axis(target, seat, data, frame),
        }
    }

    fn frame(&self, seat: &Seat<Aero>, data: &mut Aero) {
        match self {
            Self::Surface(target) => PointerTarget::frame(target, seat, data),
            Self::Shell(target) => PointerTarget::frame(target, seat, data),
        }
    }

    fn gesture_swipe_begin(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        event: &GestureSwipeBeginEvent,
    ) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_swipe_begin(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_swipe_begin(target, seat, data, event),
        }
    }

    fn gesture_swipe_update(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        event: &GestureSwipeUpdateEvent,
    ) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_swipe_update(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_swipe_update(target, seat, data, event),
        }
    }

    fn gesture_swipe_end(&self, seat: &Seat<Aero>, data: &mut Aero, event: &GestureSwipeEndEvent) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_swipe_end(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_swipe_end(target, seat, data, event),
        }
    }

    fn gesture_pinch_begin(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        event: &GesturePinchBeginEvent,
    ) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_pinch_begin(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_pinch_begin(target, seat, data, event),
        }
    }

    fn gesture_pinch_update(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        event: &GesturePinchUpdateEvent,
    ) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_pinch_update(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_pinch_update(target, seat, data, event),
        }
    }

    fn gesture_pinch_end(&self, seat: &Seat<Aero>, data: &mut Aero, event: &GesturePinchEndEvent) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_pinch_end(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_pinch_end(target, seat, data, event),
        }
    }

    fn gesture_hold_begin(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        event: &GestureHoldBeginEvent,
    ) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_hold_begin(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_hold_begin(target, seat, data, event),
        }
    }

    fn gesture_hold_end(&self, seat: &Seat<Aero>, data: &mut Aero, event: &GestureHoldEndEvent) {
        match self {
            Self::Surface(target) => PointerTarget::gesture_hold_end(target, seat, data, event),
            Self::Shell(target) => PointerTarget::gesture_hold_end(target, seat, data, event),
        }
    }

    fn leave(&self, seat: &Seat<Aero>, data: &mut Aero, serial: Serial, time: u32) {
        match self {
            Self::Surface(target) => PointerTarget::leave(target, seat, data, serial, time),
            Self::Shell(target) => PointerTarget::leave(target, seat, data, serial, time),
        }
    }
}

impl KeyboardTarget<Aero> for FocusTarget {
    fn enter(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        keys: Vec<KeysymHandle<'_>>,
        serial: Serial,
    ) {
        match self {
            Self::Surface(target) => KeyboardTarget::enter(target, seat, data, keys, serial),
            Self::Shell(target) => KeyboardTarget::enter(target, seat, data, keys, serial),
        }
    }

    fn leave(&self, seat: &Seat<Aero>, data: &mut Aero, serial: Serial) {
        match self {
            Self::Surface(target) => KeyboardTarget::leave(target, seat, data, serial),
            Self::Shell(target) => KeyboardTarget::leave(target, seat, data, serial),
        }
    }

    fn key(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        key: KeysymHandle<'_>,
        state: KeyState,
        serial: Serial,
        time: u32,
    ) {
        match self {
            Self::Surface(target) => {
                KeyboardTarget::key(target, seat, data, key, state, serial, time)
            }
            Self::Shell(target) => {
                KeyboardTarget::key(target, seat, data, key, state, serial, time)
            }
        }
    }

    fn modifiers(
        &self,
        seat: &Seat<Aero>,
        data: &mut Aero,
        modifiers: ModifiersState,
        serial: Serial,
    ) {
        match self {
            Self::Surface(target) => {
                KeyboardTarget::modifiers(target, seat, data, modifiers, serial)
            }
            Self::Shell(target) => KeyboardTarget::modifiers(target, seat, data, modifiers, serial),
        }
    }
}
