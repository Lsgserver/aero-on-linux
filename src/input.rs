use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent,
        KeyState, KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent,
    },
    input::{
        keyboard::{FilterResult, Keysym},
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
    },
    utils::SERIAL_COUNTER,
};

use crate::{shell::ShellAction, Aero};

impl Aero {
    pub fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>) {
        match event {
            InputEvent::DeviceAdded { device } => self.shell.egui.handle_device_added(&device),
            InputEvent::DeviceRemoved { device } => self.shell.egui.handle_device_removed(&device),
            InputEvent::Keyboard { event, .. } => {
                let serial = SERIAL_COUNTER.next_serial();
                let key_state = event.state();
                let mut action = None;
                let keyboard = self.seat.get_keyboard().unwrap();
                let _ = keyboard.input::<(), _>(
                    self,
                    event.key_code(),
                    key_state,
                    serial,
                    event.time_msec(),
                    |data, _, handle| {
                        let symbols = handle.raw_syms();
                        let super_pressed = symbols.contains(&Keysym::Super_L)
                            || symbols.contains(&Keysym::Super_R);
                        if super_pressed {
                            if key_state == KeyState::Pressed {
                                action = Some(ShellAction::ToggleStartMenu);
                            }
                            return FilterResult::Intercept(());
                        }
                        if symbols.contains(&Keysym::Escape)
                            && (data.shell.model.start_menu_open || data.shell.model.show_about)
                        {
                            if key_state == KeyState::Pressed {
                                action = Some(ShellAction::CloseOverlays);
                            }
                            return FilterResult::Intercept(());
                        }
                        FilterResult::Forward
                    },
                );
                if let Some(action) = action {
                    self.apply_shell_action(action);
                }
            }
            InputEvent::PointerMotionAbsolute { event, .. } => {
                let position = event.position_transformed(self.output_size);
                self.pointer_location = position;
                let target = self.pointer_target(position);
                let pointer = self.seat.get_pointer().unwrap();
                pointer.motion(
                    self,
                    target,
                    &MotionEvent {
                        location: position,
                        serial: SERIAL_COUNTER.next_serial(),
                        time: event.time_msec(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerButton { event, .. } => {
                let pointer = self.seat.get_pointer().unwrap();
                let position = pointer.current_location();
                let button_state = event.state();
                if button_state == ButtonState::Pressed
                    && event.button_code() == 0x110
                    && !self.pointer_in_shell(position)
                {
                    let window = self
                        .space
                        .element_under(position)
                        .map(|(window, _)| window.clone());
                    self.apply_shell_action(ShellAction::CloseOverlays);
                    if let Some(window) = window {
                        self.focus_window(window);
                    } else {
                        self.clear_keyboard_focus();
                    }
                }
                pointer.button(
                    self,
                    &ButtonEvent {
                        button: event.button_code(),
                        state: button_state,
                        serial: SERIAL_COUNTER.next_serial(),
                        time: event.time_msec(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerAxis { event, .. } => {
                let horizontal = event.amount(Axis::Horizontal).unwrap_or_else(|| {
                    event.amount_v120(Axis::Horizontal).unwrap_or(0.0) * 15.0 / 120.0
                });
                let vertical = event.amount(Axis::Vertical).unwrap_or_else(|| {
                    event.amount_v120(Axis::Vertical).unwrap_or(0.0) * 15.0 / 120.0
                });
                if self.pointer_in_shell(self.pointer_location) {
                    self.shell.egui.handle_pointer_axis(horizontal, vertical);
                } else {
                    let mut frame = AxisFrame::new(event.time_msec()).source(event.source());
                    if horizontal != 0.0 {
                        frame = frame.value(Axis::Horizontal, horizontal);
                        if let Some(discrete) = event.amount_v120(Axis::Horizontal) {
                            frame = frame.v120(Axis::Horizontal, discrete as i32);
                        }
                    } else if event.source() == AxisSource::Finger {
                        frame = frame.stop(Axis::Horizontal);
                    }
                    if vertical != 0.0 {
                        frame = frame.value(Axis::Vertical, vertical);
                        if let Some(discrete) = event.amount_v120(Axis::Vertical) {
                            frame = frame.v120(Axis::Vertical, discrete as i32);
                        }
                    } else if event.source() == AxisSource::Finger {
                        frame = frame.stop(Axis::Vertical);
                    }
                    let pointer = self.seat.get_pointer().unwrap();
                    pointer.axis(self, frame);
                }
                self.seat.get_pointer().unwrap().frame(self);
            }
            _ => {}
        }
    }
}
