use std::time::{Duration, Instant};

use chrono::Local;
use egui::{
    Align, Align2, Area, Color32, Context, CornerRadius, Frame, Id, Layout, Margin, Order, Rect,
    Sense, Stroke, TextEdit, TopBottomPanel, Vec2,
};
use smithay::utils::{Logical, Rectangle};
use smithay_egui::EguiState;

pub const TASKBAR_HEIGHT: i32 = 48;
pub const START_MENU_WIDTH: i32 = 360;
pub const START_MENU_HEIGHT: i32 = 420;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellAction {
    None,
    ToggleStartMenu,
    CloseOverlays,
    FocusWindow(usize),
    LaunchTerminal,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    Terminal,
    About,
    Quit,
}

impl MenuEntry {
    pub fn title(self) -> &'static str {
        match self {
            Self::Terminal => "Terminal",
            Self::About => "Über Aero on Linux",
            Self::Quit => "Compositor beenden",
        }
    }
}

#[derive(Clone, Debug)]
pub struct WindowInfo {
    pub index: usize,
    pub title: String,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct ShellModel {
    pub start_menu_open: bool,
    pub show_about: bool,
    pub search: String,
    pub terminal_available: bool,
    pub status: String,
    status_changed: Option<Instant>,
}

impl ShellModel {
    pub fn new(terminal_available: bool) -> Self {
        Self {
            start_menu_open: false,
            show_about: false,
            search: String::new(),
            terminal_available,
            status: String::new(),
            status_changed: None,
        }
    }

    pub fn toggle_start_menu(&mut self) {
        self.start_menu_open = !self.start_menu_open;
        self.search.clear();
        if self.start_menu_open {
            self.show_about = false;
        }
    }

    pub fn close_overlays(&mut self) {
        self.start_menu_open = false;
        self.show_about = false;
        self.search.clear();
    }

    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
        self.status_changed = Some(Instant::now());
    }

    pub fn clear_expired_status(&mut self) {
        self.clear_status_after(Duration::from_secs(4));
    }

    fn clear_status_after(&mut self, max_age: Duration) {
        if self
            .status_changed
            .map(|changed| changed.elapsed() >= max_age)
            .unwrap_or(false)
        {
            self.status.clear();
            self.status_changed = None;
        }
    }

    pub fn visible_menu_entries(&self) -> Vec<MenuEntry> {
        let needle = self.search.trim().to_lowercase();
        [MenuEntry::Terminal, MenuEntry::About, MenuEntry::Quit]
            .into_iter()
            .filter(|entry| needle.is_empty() || entry.title().to_lowercase().contains(&needle))
            .collect()
    }

    pub fn activate(&mut self, entry: MenuEntry) -> ShellAction {
        match entry {
            MenuEntry::Terminal => {
                self.close_overlays();
                ShellAction::LaunchTerminal
            }
            MenuEntry::About => {
                self.start_menu_open = false;
                self.show_about = true;
                self.search.clear();
                ShellAction::None
            }
            MenuEntry::Quit => ShellAction::Quit,
        }
    }
}

pub struct Shell {
    pub egui: EguiState,
    pub model: ShellModel,
}

impl Shell {
    pub fn new(area: Rectangle<i32, Logical>, terminal_available: bool) -> Self {
        let size = (area.size.w, area.size.h);
        let egui = EguiState::new(area);
        egui.context().set_visuals(egui::Visuals::light());
        let mut model = ShellModel::new(terminal_available);
        prime_egui_layout(egui.context(), &mut model, size);
        Self { egui, model }
    }
}

fn prime_egui_layout(ctx: &Context, model: &mut ShellModel, size: (i32, i32)) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            egui::Pos2::ZERO,
            Vec2::new(size.0.max(1) as f32, size.1.max(1) as f32),
        )),
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        build_ui(ctx, model, size, &[]);
    });
}

pub fn taskbar_rectangle(width: i32, height: i32) -> Rectangle<i32, Logical> {
    Rectangle::new(
        (0, (height - TASKBAR_HEIGHT).max(0)).into(),
        (width, TASKBAR_HEIGHT.min(height)).into(),
    )
}

pub fn start_menu_rectangle(width: i32, height: i32) -> Rectangle<i32, Logical> {
    Rectangle::new(
        (8, (height - TASKBAR_HEIGHT - START_MENU_HEIGHT - 6).max(0)).into(),
        (START_MENU_WIDTH.min(width), START_MENU_HEIGHT.min(height)).into(),
    )
}

pub fn about_rectangle(width: i32, height: i32) -> Rectangle<i32, Logical> {
    let window_width = 440.min(width);
    let window_height = 300.min(height);
    Rectangle::new(
        ((width - window_width) / 2, (height - window_height) / 2).into(),
        (window_width, window_height).into(),
    )
}

pub fn build_ui(
    ctx: &Context,
    model: &mut ShellModel,
    size: (i32, i32),
    windows: &[WindowInfo],
) -> ShellAction {
    model.clear_expired_status();
    let mut action = ShellAction::None;
    let screen = Rect::from_min_size(
        egui::Pos2::ZERO,
        Vec2::new(size.0.max(1) as f32, size.1.max(1) as f32),
    );

    TopBottomPanel::bottom("aero_taskbar")
        .exact_height(TASKBAR_HEIGHT as f32)
        .frame(Frame::new().fill(Color32::TRANSPARENT))
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_premultiplied(95, 174, 214, 224))
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_premultiplied(220, 246, 255, 230),
                ))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(
                        screen.width() - 12.0,
                        TASKBAR_HEIGHT as f32 - 8.0,
                    ));
                    ui.set_max_size(Vec2::new(
                        screen.width() - 12.0,
                        TASKBAR_HEIGHT as f32 - 8.0,
                    ));
                    ui.horizontal(|ui| {
                        if start_orb(ui, model.start_menu_open).clicked() {
                            action = ShellAction::ToggleStartMenu;
                        }
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        for window in windows.iter().take(6) {
                            let fill = if window.active {
                                Color32::from_rgba_premultiplied(225, 246, 255, 235)
                            } else {
                                Color32::from_rgba_premultiplied(55, 116, 158, 210)
                            };
                            let text_color = if window.active {
                                Color32::from_rgb(12, 48, 72)
                            } else {
                                Color32::WHITE
                            };
                            let button = egui::Button::new(
                                egui::RichText::new(&window.title).color(text_color),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_premultiplied(225, 246, 255, 180),
                            ))
                            .corner_radius(CornerRadius::same(4))
                            .min_size(Vec2::new(150.0, 34.0));
                            if ui.add_sized([150.0, 34.0], button).clicked() {
                                action = ShellAction::FocusWindow(window.index);
                            }
                        }

                        let clock_width = 80.0;
                        ui.add_space((ui.available_width() - clock_width).max(0.0));
                        let now = Local::now();
                        ui.vertical(|ui| {
                            ui.strong(now.format("%H:%M").to_string());
                            ui.small(now.format("%d.%m.%Y").to_string());
                        });
                    });
                });
        });

    if model.start_menu_open {
        Area::new(Id::new("aero_start_menu"))
            .order(Order::Foreground)
            .anchor(
                Align2::LEFT_BOTTOM,
                Vec2::new(8.0, TASKBAR_HEIGHT as f32 + 6.0),
            )
            .default_size(Vec2::new(START_MENU_WIDTH as f32, START_MENU_HEIGHT as f32))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(218, 239, 249, 246))
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_premultiplied(255, 255, 255, 245),
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 2,
                        color: Color32::from_rgba_premultiplied(0, 20, 35, 90),
                    })
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(
                            START_MENU_WIDTH as f32 - 30.0,
                            START_MENU_HEIGHT as f32 - 30.0,
                        ));
                        ui.set_max_size(Vec2::new(
                            START_MENU_WIDTH as f32 - 30.0,
                            START_MENU_HEIGHT as f32 - 30.0,
                        ));
                        ui.vertical(|ui| {
                            ui.heading("Aero on Linux");
                            ui.label("Eigener Wayland-Compositor mit Smithay");
                            ui.add_space(10.0);
                            ui.add(
                                TextEdit::singleline(&mut model.search)
                                    .hint_text("Aktionen suchen")
                                    .desired_width(START_MENU_WIDTH as f32 - 30.0),
                            );
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);

                            let entries = model.visible_menu_entries();
                            if entries.is_empty() {
                                ui.label("Keine passende Aktion");
                            }
                            for entry in entries {
                                let enabled =
                                    entry != MenuEntry::Terminal || model.terminal_available;
                                let label =
                                    if entry == MenuEntry::Terminal && !model.terminal_available {
                                        "Terminal (kein Terminalprogramm gefunden)"
                                    } else {
                                        entry.title()
                                    };
                                if ui
                                    .add_enabled(
                                        enabled,
                                        egui::Button::new(label).min_size(Vec2::new(300.0, 38.0)),
                                    )
                                    .clicked()
                                {
                                    action = model.activate(entry);
                                }
                                ui.add_space(4.0);
                            }

                            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                                if ui.button("Schließen").clicked() {
                                    action = ShellAction::CloseOverlays;
                                }
                            });
                        });
                    });
            });
    }

    if model.show_about {
        egui::Window::new("Über Aero on Linux")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.heading("Aero on Linux");
                ui.label("Ein eigener Wayland-Compositor in Rust.");
                ui.label("Smithay stellt Protokolle und Backend bereit.");
                ui.label("Fensterverwaltung, Shell und Aero-Rendering sind eigener Code.");
                ui.add_space(12.0);
                if ui.button("Schließen").clicked() {
                    action = ShellAction::CloseOverlays;
                }
            });
    }

    if !model.status.is_empty() {
        Area::new(Id::new("aero_status"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 12.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(10, 45, 70, 220))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.colored_label(Color32::WHITE, model.status.clone());
                    });
            });
    }

    action
}

fn start_orb(ui: &mut egui::Ui, active: bool) -> egui::Response {
    let (response, painter) = ui.allocate_painter(Vec2::new(40.0, 40.0), Sense::click());
    let rect = response.rect;
    let center = rect.center();
    let radius = rect.width() * 0.48;
    let outer = if response.hovered() || active {
        Color32::from_rgb(105, 205, 245)
    } else {
        Color32::from_rgb(35, 125, 180)
    };
    painter.circle_filled(center, radius, outer);
    painter.circle_stroke(
        center,
        radius - 1.0,
        Stroke::new(
            1.5_f32,
            Color32::from_rgba_premultiplied(230, 250, 255, 230),
        ),
    );
    painter.circle_filled(
        center - Vec2::new(5.0, 7.0),
        radius * 0.55,
        Color32::from_rgba_premultiplied(190, 235, 255, 65),
    );

    let colors = [
        Color32::from_rgb(239, 91, 76),
        Color32::from_rgb(120, 184, 67),
        Color32::from_rgb(75, 159, 216),
        Color32::from_rgb(242, 201, 76),
    ];
    for (index, color) in colors.into_iter().enumerate() {
        let x = center.x - 10.0 + (index % 2) as f32 * 11.0;
        let y = center.y - 8.0 + (index / 2) as f32 * 9.0;
        painter.rect_filled(
            Rect::from_min_size(egui::pos2(x, y), Vec2::new(9.0, 7.0)),
            1.0,
            color,
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_menu_toggles_and_clears_search() {
        let mut model = ShellModel::new(true);
        model.search = "terminal".into();
        model.toggle_start_menu();
        assert!(model.start_menu_open);
        assert!(model.search.is_empty());
        model.toggle_start_menu();
        assert!(!model.start_menu_open);
    }

    #[test]
    fn search_filters_menu_entries_case_insensitively() {
        let mut model = ShellModel::new(true);
        model.search = "BEENDEN".into();
        assert_eq!(model.visible_menu_entries(), vec![MenuEntry::Quit]);
        model.search = "nicht vorhanden".into();
        assert!(model.visible_menu_entries().is_empty());
    }

    #[test]
    fn terminal_activation_closes_menu_and_requests_launch() {
        let mut model = ShellModel::new(true);
        model.start_menu_open = true;
        assert_eq!(
            model.activate(MenuEntry::Terminal),
            ShellAction::LaunchTerminal
        );
        assert!(!model.start_menu_open);
    }

    #[test]
    fn about_activation_opens_internal_dialog() {
        let mut model = ShellModel::new(true);
        model.start_menu_open = true;
        assert_eq!(model.activate(MenuEntry::About), ShellAction::None);
        assert!(model.show_about);
        assert!(!model.start_menu_open);
    }

    #[test]
    fn expired_status_is_cleared() {
        let mut model = ShellModel::new(true);
        model.set_status("Terminal gestartet");
        model.status_changed = Some(Instant::now() - Duration::from_secs(5));
        model.clear_expired_status();
        assert!(model.status.is_empty());
        assert!(model.status_changed.is_none());
    }

    #[test]
    fn shell_regions_stay_inside_screen() {
        let taskbar = taskbar_rectangle(1280, 800);
        let menu = start_menu_rectangle(1280, 800);
        let about = about_rectangle(1280, 800);
        assert_eq!(taskbar.loc.y, 752);
        assert!(menu.loc.y >= 0);
        assert!(about.loc.x >= 0);
        assert!(about.loc.y >= 0);
    }

    #[test]
    fn first_frame_has_a_finite_used_rect() {
        let context = Context::default();
        let mut model = ShellModel::new(true);
        prime_egui_layout(&context, &mut model, (1280, 800));
        let windows = vec![WindowInfo {
            index: 0,
            title: "Testfenster".into(),
            active: true,
        }];
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };
        let _ = context.run(input, |ctx| {
            build_ui(ctx, &mut model, (1280, 800), &windows);
        });
        let used = context.used_rect();
        assert!(used.is_finite());
        assert!(used.is_positive());
        assert!(used.width() >= 1.0);
        assert!(used.height() >= 1.0);
    }

    #[test]
    fn clock_is_placed_on_the_right_side_of_the_taskbar() {
        let context = Context::default();
        let mut model = ShellModel::new(true);
        prime_egui_layout(&context, &mut model, (1280, 800));
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };
        let output = context.run(input, |ctx| {
            build_ui(ctx, &mut model, (1280, 800), &[]);
        });
        let mut shapes: Vec<&egui::Shape> =
            output.shapes.iter().map(|clipped| &clipped.shape).collect();
        let mut clock_found = false;
        while let Some(shape) = shapes.pop() {
            match shape {
                egui::Shape::Text(text) if text.galley.text().contains(':') => {
                    clock_found = true;
                    assert!(text.pos.x > 1000.0, "Uhr liegt bei x={}", text.pos.x);
                }
                egui::Shape::Vec(children) => shapes.extend(children.iter()),
                _ => {}
            }
        }
        assert!(clock_found);
    }
}
