#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hardware;

use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use hardware::{Hardware, LedEffect, PowerMode, Rgb};

const BG: Color32 = Color32::from_rgb(11, 13, 17);
const PANEL: Color32 = Color32::from_rgb(19, 22, 28);
const PANEL_RAISED: Color32 = Color32::from_rgb(25, 29, 36);
const ORANGE: Color32 = Color32::from_rgb(255, 121, 44);
const ORANGE_DARK: Color32 = Color32::from_rgb(120, 51, 26);
const TEXT: Color32 = Color32::from_rgb(235, 237, 241);
const MUTED: Color32 = Color32::from_rgb(142, 149, 160);
const BORDER: Color32 = Color32::from_rgb(47, 52, 61);
const GREEN: Color32 = Color32::from_rgb(76, 205, 142);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    System,
    Lighting,
}

struct ControlCenter {
    hardware: Hardware,
    status: String,
    selected_zone: usize,
    colors: [Rgb; 3],
    brightness: u8,
    effect: LedEffect,
    page: Page,
}

impl Default for ControlCenter {
    fn default() -> Self {
        let hardware = Hardware::connect();
        let status = hardware.status().to_owned();
        Self {
            hardware,
            status,
            selected_zone: 0,
            colors: [Rgb::new(40, 180, 255); 3],
            brightness: 2,
            effect: LedEffect::Static,
            page: Page::System,
        }
    }
}

impl ControlCenter {
    fn action(&mut self, result: Result<(), String>, success: &str) {
        self.status = result.map(|()| success.to_owned()).unwrap_or_else(|e| e);
    }

    fn apply_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = BG;
        visuals.panel_fill = BG;
        visuals.extreme_bg_color = Color32::from_rgb(9, 11, 14);
        visuals.faint_bg_color = PANEL_RAISED;
        visuals.override_text_color = Some(TEXT);
        visuals.selection.bg_fill = ORANGE_DARK;
        visuals.selection.stroke = Stroke::new(1.0_f32, ORANGE);
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        visuals.widgets.inactive.bg_fill = PANEL_RAISED;
        visuals.widgets.inactive.weak_bg_fill = PANEL_RAISED;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.inactive.rounding = egui::Rounding::same(8.0);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(55, 38, 31);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ORANGE);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
        visuals.widgets.active.bg_fill = ORANGE_DARK;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ORANGE);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(12.0, 10.0);
        style.spacing.button_padding = Vec2::new(12.0, 9.0);
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(25.0));
        ctx.set_style(style);
    }

    fn section_title(ui: &mut egui::Ui, kicker: &str, title: &str, subtitle: &str) {
        ui.label(RichText::new(kicker).size(10.0).strong().color(ORANGE));
        ui.add_space(2.0);
        ui.label(RichText::new(title).size(19.0).strong().color(TEXT));
        ui.label(RichText::new(subtitle).size(12.0).color(MUTED));
    }

    fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::group(ui.style())
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, add_contents)
            .inner
    }

    fn top_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .exact_height(64.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(17, 19, 24))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();
                for i in 0..8 {
                    let x = rect.right() - 195.0 + i as f32 * 27.0;
                    painter.line_segment(
                        [
                            egui::pos2(x, rect.top()),
                            egui::pos2(x - 34.0, rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 121, 44, 40)),
                    );
                }
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new("◢").size(25.0).strong().color(ORANGE));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("EXCALIBUR").size(17.0).strong().color(TEXT));
                        ui.label(
                            RichText::new("CONTROL CENTER")
                                .size(9.0)
                                .strong()
                                .color(ORANGE),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::none()
                            .fill(PANEL_RAISED)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .rounding(egui::Rounding::same(20.0))
                            .inner_margin(egui::Margin::symmetric(13.0, 7.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("G770  /  WINDOWS")
                                        .size(10.0)
                                        .strong()
                                        .color(MUTED),
                                );
                            });
                    });
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .exact_width(168.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(14, 16, 20))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(12.0, 18.0)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("WORKSPACE").size(9.0).strong().color(MUTED));
                ui.add_space(12.0);
                for (page, index, title, subtitle) in [
                    (Page::System, "01", "Sistem modu", "Güç profilleri"),
                    (Page::Lighting, "02", "LED kontrol", "RGB aydınlatma"),
                ] {
                    let selected = self.page == page;
                    let fill = if selected {
                        Color32::from_rgb(46, 30, 24)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if selected {
                        Stroke::new(1.0_f32, ORANGE_DARK)
                    } else {
                        Stroke::new(1.0_f32, Color32::TRANSPARENT)
                    };
                    let response = egui::Frame::none()
                        .fill(fill)
                        .stroke(stroke)
                        .rounding(egui::Rounding::same(9.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 11.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(index).size(11.0).strong().color(if selected {
                                        ORANGE
                                    } else {
                                        MUTED
                                    }),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(title)
                                            .size(12.0)
                                            .strong()
                                            .color(if selected { TEXT } else { MUTED }),
                                    );
                                    ui.label(RichText::new(subtitle).size(10.0).color(MUTED));
                                });
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if response.clicked() {
                        self.page = page;
                    }
                    ui.add_space(7.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label(RichText::new("BETA 0.1").size(9.0).strong().color(ORANGE));
                    ui.label(RichText::new("CASPER EXCALIBUR").size(8.0).color(MUTED));
                });
            });
    }

    fn mode_page(&mut self, ui: &mut egui::Ui) {
        Self::section_title(
            ui,
            "SYSTEM / PERFORMANCE",
            "Sistem modu",
            "İhtiyacına uygun güç profilini seç.",
        );
        ui.add_space(16.0);

        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("PERFORMANS PROFİLLERİ")
                            .size(10.0)
                            .strong()
                            .color(ORANGE),
                    );
                    ui.label(
                        RichText::new("Çalışma şeklini belirle")
                            .size(16.0)
                            .strong()
                            .color(TEXT),
                    );
                });
            });
            ui.add_space(14.0);
            ui.columns(3, |columns| {
                for (column, (mode, index, title, detail)) in columns.iter_mut().zip([
                    (
                        PowerMode::Performance,
                        "01",
                        "Yüksek Performans",
                        "Maksimum güç",
                    ),
                    (PowerMode::Gaming, "02", "Oyun", "Dengeli oyun"),
                    (PowerMode::Office, "03", "Ofis", "Sessiz ve verimli"),
                ]) {
                    Self::card(column, |ui| {
                        ui.label(RichText::new(index).size(10.0).strong().color(ORANGE));
                        ui.add_space(5.0);
                        ui.label(RichText::new(title).size(13.0).strong().color(TEXT));
                        ui.label(RichText::new(detail).size(10.0).color(MUTED));
                        ui.add_space(10.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 34.0],
                                egui::Button::new(
                                    RichText::new("Profili uygula").size(10.0).strong(),
                                )
                                .fill(Color32::from_rgb(55, 34, 26))
                                .stroke(Stroke::new(1.0_f32, ORANGE_DARK))
                                .rounding(egui::Rounding::same(7.0)),
                            )
                            .clicked()
                        {
                            let result = self.hardware.set_power_mode(mode);
                            self.action(result, &format!("{} modu uygulandı.", title));
                        }
                    });
                }
            });
        });

        ui.add_space(14.0);
        ui.columns(2, |columns| {
            Self::card(&mut columns[0], |ui| {
                ui.label(
                    RichText::new("G770 CONTROL LINK")
                        .size(10.0)
                        .strong()
                        .color(ORANGE),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.painter()
                        .circle_filled(ui.cursor().min + Vec2::new(5.0, 8.0), 4.0, GREEN);
                    ui.add_space(16.0);
                    ui.label(RichText::new("ACPI / WMI").size(14.0).strong().color(TEXT));
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(RichText::new(&self.status).size(11.0).color(MUTED)).wrap(),
                );
            });
            Self::card(&mut columns[1], |ui| {
                ui.label(
                    RichText::new("CONTROL CENTER")
                        .size(10.0)
                        .strong()
                        .color(ORANGE),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Casper Excalibur G770")
                        .size(14.0)
                        .strong()
                        .color(TEXT),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new("Güç profili ve klavye aydınlatması")
                            .size(11.0)
                            .color(MUTED),
                    )
                    .wrap(),
                );
            });
        });
    }

    fn lighting_page(&mut self, ui: &mut egui::Ui) {
        Self::section_title(
            ui,
            "LIGHTING / KEYBOARD",
            "LED kontrol",
            "Üç bölgenin rengini ve efektini ayrı ayrı ayarla.",
        );
        ui.add_space(16.0);

        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("3-ZONE RGB")
                            .size(10.0)
                            .strong()
                            .color(ORANGE),
                    );
                    ui.label(
                        RichText::new("Klavye bölgeleri")
                            .size(15.0)
                            .strong()
                            .color(TEXT),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("SOL  ·  ORTA  ·  SAĞ")
                            .size(9.0)
                            .strong()
                            .color(MUTED),
                    );
                });
            });
            ui.add_space(14.0);
            ui.columns(3, |columns| {
                for (i, (column, name)) in
                    columns.iter_mut().zip(["Sol", "Orta", "Sağ"]).enumerate()
                {
                    let color = self.colors[i];
                    let egui_color = Color32::from_rgb(color.r, color.g, color.b);
                    let is_selected = self.selected_zone == i;
                    let outline = if is_selected { ORANGE } else { BORDER };
                    let response = column.add_sized(
                        [column.available_width(), 88.0],
                        egui::Button::new(
                            RichText::new(format!("ZONE 0{}\n{}", i + 1, name))
                                .size(13.0)
                                .strong()
                                .color(Color32::from_rgb(12, 15, 18)),
                        )
                        .fill(egui_color)
                        .stroke(Stroke::new(if is_selected { 2.0 } else { 1.0 }, outline))
                        .rounding(egui::Rounding::same(10.0)),
                    );
                    if response.clicked() {
                        self.selected_zone = i;
                    }
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("SEÇİLİ BÖLGE")
                        .size(9.0)
                        .strong()
                        .color(MUTED),
                );
                ui.label(
                    RichText::new(["Sol", "Orta", "Sağ"][self.selected_zone])
                        .size(11.0)
                        .strong()
                        .color(TEXT),
                );
            });
        });

        ui.add_space(14.0);
        Self::card(ui, |ui| {
            ui.label(
                RichText::new("AYDINLATMA AYARLARI")
                    .size(10.0)
                    .strong()
                    .color(ORANGE),
            );
            ui.add_space(12.0);
            let zone = self.selected_zone;
            let mut rgb = [
                self.colors[zone].r,
                self.colors[zone].g,
                self.colors[zone].b,
            ];

            ui.columns(2, |columns| {
                columns[0].label(RichText::new("RENK").size(9.0).strong().color(MUTED));
                columns[0].horizontal(|ui| {
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        self.colors[zone] = Rgb::new(rgb[0], rgb[1], rgb[2]);
                    }
                    ui.label(
                        RichText::new(format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]))
                            .monospace()
                            .size(12.0)
                            .color(TEXT),
                    );
                });

                columns[1].label(RichText::new("PARLAKLIK").size(9.0).strong().color(MUTED));
                columns[1].horizontal(|ui| {
                    for (value, label) in [(0, "Kapalı"), (1, "%50"), (2, "%100")] {
                        ui.selectable_value(&mut self.brightness, value, label);
                    }
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("EFEKT").size(9.0).strong().color(MUTED));
                egui::ComboBox::from_id_salt("effect")
                    .selected_text(self.effect.label())
                    .show_ui(ui, |ui| {
                        for effect in LedEffect::ALL {
                            ui.selectable_value(&mut self.effect, effect, effect.label());
                        }
                    });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui
                    .add_sized(
                        [ui.available_width() * 0.48, 40.0],
                        egui::Button::new(RichText::new("Seçili bölgeye uygula").strong())
                            .fill(Color32::from_rgb(55, 34, 26))
                            .stroke(Stroke::new(1.0_f32, ORANGE_DARK))
                            .rounding(egui::Rounding::same(8.0)),
                    )
                    .clicked()
                {
                    let result = self.hardware.set_zone(
                        zone,
                        self.effect,
                        self.brightness,
                        self.colors[zone],
                    );
                    self.action(result, "Klavye bölgesi güncellendi.");
                }
                if ui
                    .add_sized(
                        [ui.available_width(), 40.0],
                        egui::Button::new(RichText::new("Tüm klavyeye uygula").strong())
                            .rounding(egui::Rounding::same(8.0)),
                    )
                    .clicked()
                {
                    let result =
                        self.hardware
                            .set_all(self.effect, self.brightness, self.colors[zone]);
                    self.action(result, "Aydınlatma tüm klavyeye uygulandı.");
                }
            });
        });

        ui.add_space(14.0);
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("G770 / LED LINK")
                        .size(9.0)
                        .strong()
                        .color(ORANGE),
                );
                ui.separator();
                ui.add(
                    egui::Label::new(RichText::new(&self.status).size(10.0).color(MUTED)).wrap(),
                );
            });
        });
    }
}

impl eframe::App for ControlCenter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_theme(ctx);
        self.top_bar(ctx);
        self.sidebar(ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(22.0, 20.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(900.0);
                        match self.page {
                            Page::System => self.mode_page(ui),
                            Page::Lighting => self.lighting_page(ui),
                        }
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([990.0, 720.0])
            .with_min_inner_size([820.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Excalibur Control Center",
        options,
        Box::new(|_cc| Ok(Box::<ControlCenter>::default())),
    )
}
