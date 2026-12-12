#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hardware;

use eframe::egui;
use hardware::{Hardware, LedEffect, PowerMode, Rgb};

struct ControlCenter {
    hardware: Hardware,
    status: String,
    selected_zone: usize,
    colors: [Rgb; 3],
    brightness: u8,
    effect: LedEffect,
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
        }
    }
}

impl ControlCenter {
    fn action(&mut self, result: Result<(), String>, success: &str) {
        self.status = result.map(|()| success.to_owned()).unwrap_or_else(|e| e);
    }
}

impl eframe::App for ControlCenter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("EXCALIBUR");
                ui.label(
                    egui::RichText::new("CONTROL CENTER")
                        .color(egui::Color32::from_rgb(66, 201, 255)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("G770 · Windows");
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.label(egui::RichText::new("PERFORMANS MODU").strong().size(16.0));
            ui.label("Güç modunu anında değiştir");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (mode, title, detail) in [
                    (PowerMode::Performance, "Yüksek Performans", "Maksimum güç"),
                    (PowerMode::Gaming, "Oyun", "Dengeli oyun"),
                    (PowerMode::Office, "Ofis", "Sessiz ve verimli"),
                ] {
                    if ui
                        .add_sized(
                            [175.0, 66.0],
                            egui::Button::new(format!("{title}\n{detail}")),
                        )
                        .clicked()
                    {
                        let result = self.hardware.set_power_mode(mode);
                        self.action(result, &format!("{} modu uygulandı.", title));
                    }
                }
            });

            ui.add_space(25.0);
            ui.separator();
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("KLAVYE RGB").strong().size(16.0));
                ui.label("3 bölge · Sol / Orta / Sağ");
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (i, name) in ["Sol", "Orta", "Sağ"].iter().enumerate() {
                    let color = self.colors[i];
                    let frame = egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_rgb(color.r, color.g, color.b));
                    let response = frame
                        .show(ui, |ui| {
                            ui.add_sized(
                                [140.0, 54.0],
                                egui::Label::new(
                                    egui::RichText::new(*name)
                                        .color(egui::Color32::BLACK)
                                        .strong(),
                                )
                                .halign(egui::Align::Center),
                            );
                        })
                        .response;
                    if response.clicked() {
                        self.selected_zone = i;
                    }
                }
            });
            ui.horizontal(|ui| {
                for (i, name) in ["Sol", "Orta", "Sağ"].iter().enumerate() {
                    ui.radio_value(&mut self.selected_zone, i, *name);
                }
            });

            let zone = self.selected_zone;
            let mut rgb = [
                self.colors[zone].r,
                self.colors[zone].g,
                self.colors[zone].b,
            ];
            ui.horizontal(|ui| {
                ui.label("Renk");
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    self.colors[zone] = Rgb::new(rgb[0], rgb[1], rgb[2]);
                }
                ui.label(format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]));
                ui.separator();
                ui.label("Parlaklık");
                ui.selectable_value(&mut self.brightness, 0, "Kapalı");
                ui.selectable_value(&mut self.brightness, 1, "%50");
                ui.selectable_value(&mut self.brightness, 2, "%100");
            });
            ui.horizontal(|ui| {
                ui.label("Efekt");
                egui::ComboBox::from_id_salt("effect")
                    .selected_text(self.effect.label())
                    .show_ui(ui, |ui| {
                        for effect in LedEffect::ALL {
                            ui.selectable_value(&mut self.effect, effect, effect.label());
                        }
                    });
                if ui.button("Seçili bölgeye uygula").clicked() {
                    let result = self.hardware.set_zone(
                        zone,
                        self.effect,
                        self.brightness,
                        self.colors[zone],
                    );
                    self.action(result, "Klavye bölgesi güncellendi.");
                }
                if ui.button("Tüm klavyeye uygula").clicked() {
                    let result =
                        self.hardware
                            .set_all(self.effect, self.brightness, self.colors[zone]);
                    self.action(result, "Aydınlatma tüm klavyeye uygulandı.");
                }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.label(egui::RichText::new("DURUM").strong());
            ui.label(&self.status);
            ui.label(
                egui::RichText::new(
                    "Donanım komutları yalnızca doğrulanmış G770 WMI arayüzünde etkinleşir.",
                )
                .small()
                .weak(),
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([660.0, 520.0])
            .with_min_inner_size([620.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Excalibur Control Center",
        options,
        Box::new(|_cc| Ok(Box::<ControlCenter>::default())),
    )
}
