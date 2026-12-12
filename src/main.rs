#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hardware;

use eframe::egui;
use egui::{Color32, Pos2, RichText, Sense, Stroke, Vec2};
use hardware::{Hardware, LedEffect, PowerMode, Rgb};

const BLACK: Color32 = Color32::from_rgb(8, 9, 11);
const PANEL: Color32 = Color32::from_rgb(17, 18, 21);
const PANEL_2: Color32 = Color32::from_rgb(27, 28, 32);
const ORANGE: Color32 = Color32::from_rgb(255, 111, 35);
const TEXT: Color32 = Color32::from_rgb(235, 235, 237);
const MUTED: Color32 = Color32::from_rgb(151, 153, 159);
const BORDER: Color32 = Color32::from_rgb(55, 56, 61);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    System,
    Lighting,
}

#[derive(Clone, Copy)]
enum IconKind {
    Brand,
    System,
    Led,
    Static,
    Breath,
    Rainbow,
    Wave,
    Office,
    Gaming,
    Performance,
}

struct ControlCenter {
    hardware: Hardware,
    status: String,
    page: Page,
    selected_zone: usize,
    colors: [Rgb; 3],
    brightness: u8,
    effect: LedEffect,
    led_enabled: bool,
    all_zones: bool,
}

impl Default for ControlCenter {
    fn default() -> Self {
        let hardware = Hardware::connect();
        let status = hardware.status().to_owned();
        Self {
            hardware,
            status,
            page: Page::Lighting,
            selected_zone: 0,
            colors: [Rgb::new(40, 180, 255); 3],
            brightness: 2,
            effect: LedEffect::Static,
            led_enabled: true,
            all_zones: false,
        }
    }
}

impl ControlCenter {
    fn action(&mut self, result: Result<(), String>, success: &str) {
        self.status = result.map(|()| success.to_owned()).unwrap_or_else(|e| e);
    }

    fn apply_lighting(&mut self) {
        let color = self.colors[self.selected_zone];
        let effect = if self.led_enabled && self.brightness > 0 {
            self.effect
        } else {
            LedEffect::Off
        };
        let brightness = if effect == LedEffect::Off {
            0
        } else {
            self.brightness
        };
        let result = if self.all_zones {
            self.hardware.set_all(effect, brightness, color)
        } else {
            self.hardware
                .set_zone(self.selected_zone, effect, brightness, color)
        };
        let message = if self.all_zones {
            "Aydınlatma tüm klavyeye uygulandı."
        } else {
            "Klavye bölgesi güncellendi."
        };
        self.action(result, message);
    }

    fn theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = BLACK;
        visuals.panel_fill = BLACK;
        visuals.extreme_bg_color = Color32::from_rgb(10, 10, 12);
        visuals.faint_bg_color = PANEL_2;
        visuals.override_text_color = Some(TEXT);
        visuals.selection.bg_fill = Color32::from_rgb(84, 39, 21);
        visuals.selection.stroke = Stroke::new(1.0_f32, ORANGE);
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.inactive.bg_fill = PANEL_2;
        visuals.widgets.inactive.weak_bg_fill = PANEL_2;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(60, 36, 25);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ORANGE);
        visuals.widgets.active.bg_fill = Color32::from_rgb(91, 42, 22);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ORANGE);
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(9.0, 7.0);
        ctx.set_style(style);
    }

    fn header(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .exact_height(58.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(48, 28, 25))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(87, 53, 42))),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();
                for i in 0..14 {
                    let x = rect.right() - 280.0 + i as f32 * 20.0;
                    let color = Color32::from_rgba_unmultiplied(255, 105, 39, 65);
                    painter.line_segment(
                        [Pos2::new(x, rect.top()), Pos2::new(x - 34.0, rect.bottom())],
                        Stroke::new(1.0_f32, color),
                    );
                    painter.circle_filled(Pos2::new(x, rect.top() + 8.0), 2.0, ORANGE);
                }
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    let (logo, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    paint_icon(ui.painter(), logo, IconKind::Brand, TEXT);
                    ui.label(
                        RichText::new("CONTROL CENTER")
                            .size(19.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(RichText::new("×").size(25.0).color(TEXT))
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        ui.add_space(10.0);
                        if ui
                            .button(RichText::new("—").size(20.0).color(MUTED))
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        ui.add_space(20.0);
                    });
                });
            });
    }

    fn navigation(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("navigation")
            .exact_width(138.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(13, 14, 17))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                ui.add_space(58.0);
                for (page, icon, title) in [
                    (Page::System, IconKind::System, "Sistem Modu"),
                    (Page::Lighting, IconKind::Led, "LED Kontrol"),
                ] {
                    let active = self.page == page;
                    let t = ctx.animate_bool_with_time(ui.id().with(("nav", title)), active, 0.22);
                    let color = mix_color(MUTED, ORANGE, t);
                    let tile = egui::Frame::none()
                        .fill(mix_color(
                            Color32::TRANSPARENT,
                            Color32::from_rgb(32, 20, 16),
                            t,
                        ))
                        .inner_margin(egui::Margin::symmetric(8.0, 17.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                let (icon_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(42.0, 38.0), Sense::hover());
                                paint_icon(ui.painter(), icon_rect, icon, color);
                                ui.add_space(4.0);
                                ui.label(RichText::new(title).size(11.0).color(color));
                            });
                        });
                    if ui
                        .interact(tile.response.rect, ui.id().with(title), Sense::click())
                        .clicked()
                    {
                        self.page = page;
                    }
                    if page == Page::System {
                        ui.add_space(55.0);
                        ui.separator();
                        ui.add_space(55.0);
                    } else {
                        ui.add_space(8.0);
                    }
                }
            });
    }

    fn lighting_controls(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("lighting_controls")
            .exact_width(326.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(15, 16, 19))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(14.0, 12.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("LED kontrolü")
                                    .size(12.0)
                                    .strong()
                                    .color(TEXT),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.selectable_label(self.all_zones, "Hepsini seç").clicked()
                                    {
                                        self.all_zones = !self.all_zones;
                                    }
                                },
                            );
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let toggle_text = if self.led_enabled {
                                "LED açık"
                            } else {
                                "LED kapalı"
                            };
                            if ui.selectable_label(self.led_enabled, toggle_text).clicked() {
                                self.led_enabled = !self.led_enabled;
                                self.apply_lighting();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Yenile").clicked() {
                                        self.apply_lighting();
                                    }
                                },
                            );
                        });
                        ui.add_space(12.0);
                        ui.columns(4, |columns| {
                            for (column, (effect, icon, title)) in columns.iter_mut().zip([
                                (LedEffect::Static, IconKind::Static, "Statik"),
                                (LedEffect::Breathing, IconKind::Breath, "Nefes"),
                                (LedEffect::Rainbow, IconKind::Rainbow, "Renkli\ndöngü"),
                                (LedEffect::Cycle, IconKind::Wave, "Dinamik\nışık"),
                            ]) {
                                let selected = self.effect == effect;
                                let t = column.ctx().animate_bool_with_time(
                                    column.id().with(("effect", title)),
                                    selected,
                                    0.2,
                                );
                                let frame = egui::Frame::none()
                                    .fill(mix_color(
                                        Color32::TRANSPARENT,
                                        Color32::from_rgb(47, 31, 25),
                                        t,
                                    ))
                                    .rounding(egui::Rounding::same(7.0))
                                    .inner_margin(egui::Margin::symmetric(3.0, 7.0))
                                    .show(column, |ui| {
                                        ui.vertical_centered(|ui| {
                                            let (icon_rect, _) = ui.allocate_exact_size(
                                                Vec2::new(34.0, 30.0),
                                                Sense::hover(),
                                            );
                                            paint_icon(
                                                ui.painter(),
                                                icon_rect,
                                                icon,
                                                mix_color(MUTED, ORANGE, t),
                                            );
                                            ui.label(
                                                RichText::new(title)
                                                    .size(9.0)
                                                    .color(mix_color(MUTED, TEXT, t)),
                                            );
                                        });
                                    });
                                if column
                                    .interact(
                                        frame.response.rect,
                                        column.id().with(title),
                                        Sense::click(),
                                    )
                                    .clicked()
                                {
                                    self.effect = effect;
                                }
                            }
                        });

                        ui.add_space(12.0);
                        let zone = self.selected_zone;
                        let mut rgb = [
                            self.colors[zone].r,
                            self.colors[zone].g,
                            self.colors[zone].b,
                        ];
                        let response = color_wheel(ui, &mut rgb, 212.0);
                        if response.changed {
                            self.colors[zone] = Rgb::new(rgb[0], rgb[1], rgb[2]);
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Parlaklık").size(11.0).color(TEXT));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(
                                            ["0%", "50%", "100%"][self.brightness.min(2) as usize],
                                        )
                                        .size(22.0)
                                        .strong()
                                        .color(TEXT),
                                    );
                                },
                            );
                        });
                        let mut level = self.brightness.min(2) as i32;
                        if ui
                            .add(egui::Slider::new(&mut level, 0..=2).show_value(false))
                            .changed()
                        {
                            self.brightness = level as u8;
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("0%").size(9.0).color(MUTED));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new("100%").size(9.0).color(MUTED));
                                },
                            );
                            ui.add_space(70.0);
                            ui.label(RichText::new("50%").size(9.0).color(MUTED));
                        });
                        ui.add_space(12.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 39.0],
                                egui::Button::new(
                                    RichText::new(if self.all_zones {
                                        "Tüm klavyeye uygula"
                                    } else {
                                        "Seçili bölgeye uygula"
                                    })
                                    .strong(),
                                )
                                .fill(Color32::from_rgb(77, 39, 24))
                                .stroke(Stroke::new(1.0_f32, ORANGE))
                                .rounding(egui::Rounding::same(7.0)),
                            )
                            .clicked()
                        {
                            self.apply_lighting();
                        }
                        ui.add_space(7.0);
                        ui.label(RichText::new(&self.status).size(9.0).color(MUTED));
                    });
            });
    }

    fn keyboard_stage(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, name) in ["Bölge A", "Bölge B", "Bölge C"].iter().enumerate() {
                let active = self.selected_zone == i;
                let t = ui
                    .ctx()
                    .animate_bool_with_time(ui.id().with(("zone-tab", i)), active, 0.2);
                let response = ui.add_sized(
                    [86.0, 29.0],
                    egui::Button::new(RichText::new(*name).size(12.0).color(if active {
                        TEXT
                    } else {
                        MUTED
                    }))
                    .fill(mix_color(BLACK, Color32::from_rgb(48, 33, 27), t))
                    .stroke(Stroke::new(0.8_f32, mix_color(BORDER, ORANGE, t)))
                    .rounding(egui::Rounding::same(5.0)),
                );
                if response.clicked() {
                    self.selected_zone = i;
                    self.all_zones = false;
                }
            }
        });
        ui.add_space(10.0);
        let remaining = ui.available_height();
        let keyboard_height = (remaining - 8.0).clamp(360.0, 760.0);
        ui.add_space(((remaining - keyboard_height).max(0.0)) * 0.5);
        draw_keyboard(ui, self.selected_zone, self.colors, keyboard_height);
    }

    fn mode_strip(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(Color32::from_rgb(23, 24, 27))
            .stroke(Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
            .show(ui, |ui| {
                ui.columns(3, |columns| {
                    for (column, (mode, icon, title, detail)) in columns.iter_mut().zip([
                        (
                            PowerMode::Office,
                            IconKind::Office,
                            "Ofis",
                            "Sessiz çalışma",
                        ),
                        (PowerMode::Gaming, IconKind::Gaming, "Oyun", "Dengeli güç"),
                        (
                            PowerMode::Performance,
                            IconKind::Performance,
                            "Verim",
                            "Yüksek performans",
                        ),
                    ]) {
                        let (rect, response) = column.allocate_exact_size(
                            Vec2::new(column.available_width(), 78.0),
                            Sense::click(),
                        );
                        let t = column.ctx().animate_bool_with_time(
                            response.id.with("hover"),
                            response.hovered(),
                            0.18,
                        );
                        column.painter().rect_filled(
                            rect,
                            egui::Rounding::same(7.0),
                            mix_color(
                                Color32::from_rgb(29, 30, 34),
                                Color32::from_rgb(54, 36, 28),
                                t,
                            ),
                        );
                        column.painter().rect_stroke(
                            rect,
                            egui::Rounding::same(7.0),
                            Stroke::new(1.0, mix_color(BORDER, ORANGE, t)),
                        );
                        let icon_rect = egui::Rect::from_center_size(
                            Pos2::new(rect.center().x, rect.top() + 24.0),
                            Vec2::splat(30.0),
                        );
                        paint_icon(
                            column.painter(),
                            icon_rect,
                            icon,
                            mix_color(MUTED, ORANGE, t),
                        );
                        column.painter().text(
                            Pos2::new(rect.center().x, rect.top() + 51.0),
                            egui::Align2::CENTER_CENTER,
                            title,
                            egui::FontId::proportional(12.0),
                            TEXT,
                        );
                        column.painter().text(
                            Pos2::new(rect.center().x, rect.top() + 66.0),
                            egui::Align2::CENTER_CENTER,
                            detail,
                            egui::FontId::proportional(10.0),
                            MUTED,
                        );
                        if response.clicked() {
                            let result = self.hardware.set_power_mode(mode);
                            self.action(result, &format!("{} modu uygulandı.", title));
                        }
                    }
                });
            });
    }

    fn system_page(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("SİSTEM MODU")
                .size(10.0)
                .strong()
                .color(ORANGE),
        );
        ui.add_space(3.0);
        ui.label(
            RichText::new("Güç profilini seç")
                .size(22.0)
                .strong()
                .color(TEXT),
        );
        ui.label(
            RichText::new("Casper Excalibur G770 için performans seçenekleri")
                .size(12.0)
                .color(MUTED),
        );
        ui.add_space(24.0);
        let rect = ui.available_rect_before_wrap();
        let center = Pos2::new(rect.center().x, rect.top() + 165.0);
        let painter = ui.painter();
        for radius in [112.0, 88.0, 64.0] {
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(1.0_f32, Color32::from_rgb(63, 42, 32)),
            );
        }
        painter.circle_filled(center, 46.0, Color32::from_rgb(34, 25, 21));
        painter.circle_stroke(center, 46.0, Stroke::new(2.0_f32, ORANGE));
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            "G770",
            egui::FontId::proportional(18.0),
            TEXT,
        );
        painter.text(
            Pos2::new(center.x, center.y + 25.0),
            egui::Align2::CENTER_CENTER,
            "CONTROL",
            egui::FontId::proportional(8.0),
            MUTED,
        );
        ui.add_space(300.0);
        ui.add_space(12.0);
        ui.label(RichText::new(&self.status).size(10.0).color(MUTED));
    }
}

struct WheelChange {
    changed: bool,
}

fn color_wheel(ui: &mut egui::Ui, rgb: &mut [u8; 3], diameter: f32) -> WheelChange {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = diameter * 0.46;
    let segments = 180;
    for i in 0..segments {
        let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let p0 = center + Vec2::new(a0.cos(), a0.sin()) * radius;
        let p1 = center + Vec2::new(a1.cos(), a1.sin()) * radius;
        let color = hsv_to_color(i as f32 / segments as f32, 1.0, 1.0);
        painter.add(egui::Shape::convex_polygon(
            vec![center, p0, p1],
            color,
            Stroke::NONE,
        ));
    }
    painter.circle_filled(
        center,
        radius * 0.57,
        Color32::from_rgba_unmultiplied(245, 245, 245, 70),
    );
    painter.circle_stroke(
        center,
        radius + 4.0,
        Stroke::new(2.0_f32, Color32::from_rgb(67, 68, 72)),
    );

    let (hue, saturation) = rgb_to_hs(rgb[0], rgb[1], rgb[2]);
    let marker_angle = hue * std::f32::consts::TAU;
    let marker = center + Vec2::new(marker_angle.cos(), marker_angle.sin()) * radius * saturation;
    painter.circle_filled(marker, 6.0, Color32::WHITE);
    painter.circle_stroke(
        marker,
        7.0,
        Stroke::new(2.0_f32, Color32::from_rgb(35, 36, 39)),
    );

    let mut changed = false;
    if response.clicked() || response.dragged() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let delta = pointer - center;
            let distance = delta.length();
            if distance <= radius {
                let hue = (delta.y.atan2(delta.x) / std::f32::consts::TAU).rem_euclid(1.0);
                let saturation = (distance / radius).clamp(0.0, 1.0);
                *rgb = hsv_bytes(hue, saturation, 1.0);
                changed = true;
            }
        }
    }
    WheelChange { changed }
}

fn hsv_to_color(h: f32, s: f32, v: f32) -> Color32 {
    let rgb = hsv_bytes(h, s, v);
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

fn hsv_bytes(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let c = v * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as u8 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}

fn rgb_to_hs(rgb: u8, g: u8, b: u8) -> (f32, f32) {
    let r = rgb as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta == 0.0 {
        return (0.0, 0.0);
    }
    let hue = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    } / 6.0;
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    (hue.rem_euclid(1.0), saturation)
}

fn paint_icon(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.07).clamp(1.4, 2.4), color);
    let line = |a: Pos2, b: Pos2| painter.line_segment([a, b], stroke);
    match kind {
        IconKind::Brand => {
            let pts = vec![
                Pos2::new(c.x, rect.top() + 2.0),
                Pos2::new(rect.right() - 3.0, rect.bottom() - 2.0),
                Pos2::new(rect.left() + 3.0, rect.bottom() - 2.0),
            ];
            painter.add(egui::Shape::closed_line(pts.clone(), stroke));
            line(
                Pos2::new(c.x, rect.top() + 9.0),
                Pos2::new(c.x + 7.0, rect.bottom() - 8.0),
            );
        }
        IconKind::System => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, Vec2::new(s * 0.68, s * 0.48)),
                egui::Rounding::same(3.0),
                stroke,
            );
            line(
                Pos2::new(c.x, c.y + s * 0.24),
                Pos2::new(c.x, c.y + s * 0.39),
            );
            line(
                Pos2::new(c.x - s * 0.16, c.y + s * 0.4),
                Pos2::new(c.x + s * 0.16, c.y + s * 0.4),
            );
            painter.circle_stroke(Pos2::new(c.x, c.y - s * 0.01), s * 0.12, stroke);
            line(
                Pos2::new(c.x, c.y - s * 0.01),
                Pos2::new(c.x + s * 0.07, c.y - s * 0.09),
            );
        }
        IconKind::Led | IconKind::Static => {
            painter.circle_stroke(c, s * 0.2, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                line(
                    c + Vec2::angled(a) * s * 0.3,
                    c + Vec2::angled(a) * s * 0.43,
                );
            }
        }
        IconKind::Breath | IconKind::Wave => {
            for row in -1..=1 {
                let y = c.y + row as f32 * s * 0.2;
                let mut last = None;
                for i in 0..=20 {
                    let x = rect.left() + s * 0.12 + i as f32 * s * 0.038;
                    let p = Pos2::new(x, y + (i as f32 * 0.45).sin() * s * 0.09);
                    if let Some(prev) = last {
                        line(prev, p);
                    }
                    last = Some(p);
                }
            }
        }
        IconKind::Rainbow => {
            for (n, col) in [
                Color32::from_rgb(255, 90, 70),
                Color32::from_rgb(255, 190, 60),
                Color32::from_rgb(80, 210, 130),
                Color32::from_rgb(80, 170, 255),
                Color32::from_rgb(190, 100, 255),
            ]
            .iter()
            .enumerate()
            {
                let r = s * (0.16 + n as f32 * 0.047);
                let pts = (0..=18)
                    .map(|i| {
                        let a = std::f32::consts::PI + (i as f32 / 18.0) * std::f32::consts::PI;
                        Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r)
                    })
                    .collect::<Vec<_>>();
                painter.add(egui::Shape::line(pts, Stroke::new(stroke.width, *col)));
            }
        }
        IconKind::Office => {
            let screen = egui::Rect::from_center_size(
                Pos2::new(c.x, c.y - s * 0.05),
                Vec2::new(s * 0.65, s * 0.46),
            );
            painter.rect_stroke(screen, egui::Rounding::same(2.0), stroke);
            line(
                Pos2::new(c.x, c.y + s * 0.19),
                Pos2::new(c.x, c.y + s * 0.34),
            );
            line(
                Pos2::new(c.x - s * 0.18, c.y + s * 0.35),
                Pos2::new(c.x + s * 0.18, c.y + s * 0.35),
            );
        }
        IconKind::Gaming => {
            let body = egui::Rect::from_center_size(c, Vec2::new(s * 0.76, s * 0.42));
            painter.rect_stroke(body, egui::Rounding::same(s * 0.16), stroke);
            line(
                Pos2::new(c.x - s * 0.22, c.y),
                Pos2::new(c.x - s * 0.08, c.y),
            );
            line(
                Pos2::new(c.x - s * 0.15, c.y - s * 0.07),
                Pos2::new(c.x - s * 0.15, c.y + s * 0.07),
            );
            painter.circle_filled(Pos2::new(c.x + s * 0.17, c.y - s * 0.04), s * 0.035, color);
            painter.circle_filled(Pos2::new(c.x + s * 0.27, c.y + s * 0.06), s * 0.035, color);
        }
        IconKind::Performance => {
            painter.circle_stroke(c, s * 0.36, stroke);
            painter.circle_filled(c, s * 0.045, color);
            line(c, Pos2::new(c.x + s * 0.23, c.y - s * 0.2));
            line(
                Pos2::new(c.x - s * 0.25, c.y + s * 0.2),
                Pos2::new(c.x + s * 0.25, c.y + s * 0.2),
            );
        }
    }
}

fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

fn draw_keyboard(ui: &mut egui::Ui, selected_zone: usize, colors: [Rgb; 3], height: f32) {
    let available = ui.available_width();
    let desired = Vec2::new(available, height);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(rect);
    let time = ui.ctx().input(|input| input.time);
    let pulse = (0.5 + 0.5 * (time * 2.8).sin()) as f32;
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(40));
    painter.rect_filled(
        rect,
        egui::Rounding::same(8.0),
        Color32::from_rgb(12, 13, 15),
    );

    let laptop = egui::Rect::from_min_max(
        Pos2::new(rect.left() + 18.0, rect.top() + 28.0),
        Pos2::new(rect.right() - 18.0, rect.bottom() - 13.0),
    );
    painter.rect_filled(
        laptop,
        egui::Rounding::same(8.0),
        Color32::from_rgb(54, 56, 60),
    );
    painter.rect_stroke(
        laptop,
        egui::Rounding::same(8.0),
        Stroke::new(1.0_f32, Color32::from_rgb(89, 91, 96)),
    );
    let deck = laptop.shrink2(Vec2::new(13.0, 14.0));
    painter.rect_filled(
        deck,
        egui::Rounding::same(5.0),
        Color32::from_rgb(35, 37, 41),
    );

    let rows: Vec<Vec<(&str, f32)>> = vec![
        vec![
            ("esc", 1.0),
            ("F1", 1.0),
            ("F2", 1.0),
            ("F3", 1.0),
            ("F4", 1.0),
            ("F5", 1.0),
            ("F6", 1.0),
            ("F7", 1.0),
            ("F8", 1.0),
            ("F9", 1.0),
            ("F10", 1.0),
            ("F11", 1.0),
            ("F12", 1.0),
        ],
        vec![
            ("~", 1.0),
            ("1", 1.0),
            ("2", 1.0),
            ("3", 1.0),
            ("4", 1.0),
            ("5", 1.0),
            ("6", 1.0),
            ("7", 1.0),
            ("8", 1.0),
            ("9", 1.0),
            ("0", 1.0),
            ("-", 1.0),
            ("=", 1.0),
            ("Bksp", 1.6),
        ],
        vec![
            ("Tab", 1.4),
            ("Q", 1.0),
            ("W", 1.0),
            ("E", 1.0),
            ("R", 1.0),
            ("T", 1.0),
            ("Y", 1.0),
            ("U", 1.0),
            ("I", 1.0),
            ("O", 1.0),
            ("P", 1.0),
            ("[", 1.0),
            ("]", 1.0),
            ("\\", 1.3),
        ],
        vec![
            ("Caps", 1.7),
            ("A", 1.0),
            ("S", 1.0),
            ("D", 1.0),
            ("F", 1.0),
            ("G", 1.0),
            ("H", 1.0),
            ("J", 1.0),
            ("K", 1.0),
            ("L", 1.0),
            (";", 1.0),
            ("'", 1.0),
            ("Enter", 1.8),
        ],
        vec![
            ("Shift", 2.0),
            ("Z", 1.0),
            ("X", 1.0),
            ("C", 1.0),
            ("V", 1.0),
            ("B", 1.0),
            ("N", 1.0),
            ("M", 1.0),
            (",", 1.0),
            (".", 1.0),
            ("/", 1.0),
            ("Shift", 2.0),
        ],
        vec![
            ("Ctrl", 1.2),
            ("Fn", 1.0),
            ("Win", 1.0),
            ("Alt", 1.2),
            ("SPACE", 5.1),
            ("Alt", 1.2),
            ("L", 1.0),
            ("Dn", 1.0),
            ("Rt", 1.0),
        ],
    ];
    let keyboard = egui::Rect::from_min_max(
        Pos2::new(deck.left() + 10.0, deck.top() + 13.0),
        Pos2::new(deck.right() - 10.0, deck.bottom() - 54.0),
    );
    let row_gap = 5.0;
    let key_gap = 3.0;
    let row_height =
        ((keyboard.height() - row_gap * (rows.len() as f32 - 1.0)) / rows.len() as f32).max(15.0);
    for (row_index, row) in rows.iter().enumerate() {
        let total_units: f32 = row.iter().map(|(_, units)| units).sum();
        let unit_width = (keyboard.width() - key_gap * (row.len() as f32 - 1.0)) / total_units;
        let mut x = keyboard.left();
        let y = keyboard.top() + row_index as f32 * (row_height + row_gap);
        for (label, units) in row {
            let key_rect = egui::Rect::from_min_size(
                Pos2::new(x, y),
                Vec2::new(unit_width * units, row_height),
            );
            let zone = (((key_rect.center().x - keyboard.left()) / keyboard.width()) * 3.0)
                .floor()
                .clamp(0.0, 2.0) as usize;
            let zone_rgb = colors[zone];
            let mut fill = Color32::from_rgb(
                (zone_rgb.r / 5).saturating_add(19),
                (zone_rgb.g / 5).saturating_add(19),
                (zone_rgb.b / 5).saturating_add(19),
            );
            if selected_zone == zone {
                fill = Color32::from_rgb(
                    fill.r().saturating_add(10),
                    fill.g().saturating_add(10),
                    fill.b().saturating_add(10),
                );
            }
            let outline = Color32::from_rgb(
                (zone_rgb.r / 2 + 50).saturating_add(if selected_zone == zone {
                    (pulse * 22.0) as u8
                } else {
                    0
                }),
                (zone_rgb.g / 2 + 45).saturating_add(if selected_zone == zone {
                    (pulse * 12.0) as u8
                } else {
                    0
                }),
                (zone_rgb.b / 2 + 45).saturating_add(if selected_zone == zone {
                    (pulse * 4.0) as u8
                } else {
                    0
                }),
            );
            painter.rect_filled(key_rect, egui::Rounding::same(2.0), fill);
            painter.rect_stroke(
                key_rect,
                egui::Rounding::same(2.0),
                Stroke::new(
                    if selected_zone == zone {
                        1.1_f32
                    } else {
                        0.7_f32
                    },
                    outline,
                ),
            );
            if key_rect.width() > 17.0 {
                painter.text(
                    key_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    *label,
                    egui::FontId::proportional(if key_rect.width() > 34.0 { 7.0 } else { 6.0 }),
                    Color32::from_rgb(222, 220, 213),
                );
            }
            x += unit_width * units + key_gap;
        }
    }
    let trackpad = egui::Rect::from_min_size(
        Pos2::new(laptop.center().x - 75.0, keyboard.bottom() + 22.0),
        Vec2::new(150.0, 36.0),
    );
    painter.rect_stroke(
        trackpad,
        egui::Rounding::same(3.0),
        Stroke::new(1.0_f32, Color32::from_rgb(71, 73, 78)),
    );
}

impl eframe::App for ControlCenter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::theme(ctx);
        self.header(ctx);
        self.navigation(ctx);
        if self.page == Page::Lighting {
            self.lighting_controls(ctx);
        }

        egui::TopBottomPanel::bottom("profile_strip")
            .exact_height(90.0)
            .frame(
                egui::Frame::none()
                    .fill(BLACK)
                    .inner_margin(egui::Margin::symmetric(14.0, 7.0)),
            )
            .show(ctx, |ui| self.mode_strip(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BLACK)
                    .inner_margin(egui::Margin::symmetric(16.0, 14.0)),
            )
            .show(ctx, |ui| {
                if self.page == Page::Lighting {
                    self.keyboard_stage(ui);
                } else {
                    self.system_page(ui);
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1110.0, 700.0])
            .with_min_inner_size([960.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Excalibur Control Center",
        options,
        Box::new(|_cc| Ok(Box::<ControlCenter>::default())),
    )
}
