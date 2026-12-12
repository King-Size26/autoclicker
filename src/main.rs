#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clicker;
mod mouse_hotkey;

use clicker::{Settings, Settings2};
use eframe::egui::{self, Color32, RichText};
use mouse_hotkey::MouseHotkeyManager;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

const BG: Color32 = Color32::from_rgb(24, 24, 28);
const CARD: Color32 = Color32::from_rgb(34, 34, 41);
const TEXT: Color32 = Color32::from_rgb(232, 232, 238);
const MUTED: Color32 = Color32::from_rgb(152, 152, 165);
const ACCENT: Color32 = Color32::from_rgb(86, 148, 255);
const GREEN: Color32 = Color32::from_rgb(40, 158, 92);
const RED: Color32 = Color32::from_rgb(202, 62, 62);
const AMBER: Color32 = Color32::from_rgb(232, 176, 84);

struct App {
    settings: Arc<Settings>,
    settings2: Arc<Settings2>,
    cps: u32,
    duty: u32,
    button: u32,
    cps2: u32,
    duty2: u32,
    mouse_hotkey_manager: MouseHotkeyManager,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Arc::new(Settings::new());
        clicker::spawn_worker(settings.clone());

        let settings2 = Arc::new(Settings2::new());
        clicker::spawn_worker2(settings2.clone());

        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.slider_width = 260.0;
            style.visuals.override_text_color = Some(TEXT);
            style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(52, 52, 62);
            style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(52, 52, 62);
            style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(64, 64, 78);
            style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(64, 64, 78);
            style.visuals.widgets.active.bg_fill = ACCENT;
            style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.55);
            style.visuals.slider_trailing_fill = true;
        });

        Self {
            settings,
            settings2,
            cps: 10,
            duty: 50,
            button: 0,
            cps2: 10,
            duty2: 50,
            mouse_hotkey_manager: MouseHotkeyManager::new(),
        }
    }

    fn toggle1(&mut self) {
        if self.settings.running.load(Ordering::Relaxed) {
            self.settings.running.store(false, Ordering::Relaxed);
        } else {
            self.settings.clicks.store(0, Ordering::Relaxed);
            self.settings.running.store(true, Ordering::Relaxed);
        }
    }

    fn toggle2(&mut self) {
        if self.settings2.running.load(Ordering::Relaxed) {
            self.settings2.running.store(false, Ordering::Relaxed);
        } else {
            self.settings2.clicks.store(0, Ordering::Relaxed);
            self.settings2.running.store(true, Ordering::Relaxed);
        }
    }

    fn push_settings(&self) {
        self.settings.cps_x10.store(self.cps * 10, Ordering::Relaxed);
        self.settings.duty.store(self.duty, Ordering::Relaxed);
        self.settings.button.store(self.button, Ordering::Relaxed);
        
        self.settings2.cps_x10.store(self.cps2 * 10, Ordering::Relaxed);
        self.settings2.duty.store(self.duty2, Ordering::Relaxed);
        // settings2 button her zaman 1 (sağ tık)
    }

    fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::default()
            .fill(CARD)
            .corner_radius(10.0)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui)
            })
            .inner
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Mouse hotkey event'lerini dinle
        while let Some(button) = self.mouse_hotkey_manager.try_recv() {
            match button {
                mouse_hotkey::MouseButton::Back => {
                    // XButton1 = Sol tık - toggle1
                    self.toggle1();
                }
                mouse_hotkey::MouseButton::Forward => {
                    // XButton2 = Sağ tık - toggle2
                    self.toggle2();
                }
            }
        }

        root.ctx().request_repaint_after(Duration::from_millis(50));

        self.push_settings();
        let running1 = self.settings.running.load(Ordering::Relaxed);
        let running2 = self.settings2.running.load(Ordering::Relaxed);

        egui::Frame::default()
            .fill(BG)
            .inner_margin(egui::Margin::same(18))
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        ui.heading(RichText::new("AutoClicker - Çift Tuş").size(26.0).strong());
                        ui.label(
                            RichText::new("XButton1 = Sol Tık  •  XButton2 = Sağ Tık")
                                .size(12.0)
                                .color(MUTED),
                        );
                        ui.add_space(12.0);

                        // === SOL TIK BÖLÜMÜ (XButton1) ===
                        Self::card(ui, |ui| {
                            ui.label(RichText::new("SOL TIK  (XButton1 ile)").size(13.0).strong().color(GREEN));
                            ui.add_space(4.0);

                            ui.horizontal(|ui| {
                                ui.label(RichText::new("CPS:").size(12.0).color(MUTED));
                                ui.label(RichText::new(self.cps.to_string()).size(20.0).strong().color(ACCENT));
                            });
                            if ui.add(egui::Slider::new(&mut self.cps, 1..=100).show_value(false)).changed() {
                                self.push_settings();
                            }

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Basma:").size(12.0).color(MUTED));
                                ui.label(RichText::new(format!("{}%", self.duty)).size(20.0).strong().color(ACCENT));
                            });
                            ui.add(egui::Slider::new(&mut self.duty, 1..=100).show_value(false));

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Toplam tık:").size(11.0).color(MUTED));
                                ui.label(RichText::new(self.settings.clicks.load(Ordering::Relaxed).to_string()).size(14.0).strong().color(TEXT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if running1 {
                                        ui.label(RichText::new("Aktif").size(11.0).color(GREEN));
                                    } else {
                                        ui.label(RichText::new("Hazır").size(11.0).color(MUTED));
                                    }
                                });
                            });

                            let (label, fill) = if running1 { ("DURDUR", RED) } else { ("BAŞLAT", GREEN) };
                            let button = egui::Button::new(RichText::new(label).size(15.0).strong().color(Color32::WHITE))
                                .fill(fill)
                                .min_size(egui::vec2(ui.available_width(), 35.0));
                            if ui.add(button).clicked() {
                                self.toggle1();
                            }
                        });

                        ui.add_space(8.0);

                        // === SAĞ TIK BÖLÜMÜ (XButton2) ===
                        Self::card(ui, |ui| {
                            ui.label(RichText::new("SAĞ TIK  (XButton2 ile)").size(13.0).strong().color(ACCENT));
                            ui.add_space(4.0);

                            ui.horizontal(|ui| {
                                ui.label(RichText::new("CPS:").size(12.0).color(MUTED));
                                ui.label(RichText::new(self.cps2.to_string()).size(20.0).strong().color(ACCENT));
                            });
                            if ui.add(egui::Slider::new(&mut self.cps2, 1..=100).show_value(false)).changed() {
                                self.push_settings();
                            }

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Basma:").size(12.0).color(MUTED));
                                ui.label(RichText::new(format!("{}%", self.duty2)).size(20.0).strong().color(ACCENT));
                            });
                            ui.add(egui::Slider::new(&mut self.duty2, 1..=100).show_value(false));

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Toplam tık:").size(11.0).color(MUTED));
                                ui.label(RichText::new(self.settings2.clicks.load(Ordering::Relaxed).to_string()).size(14.0).strong().color(TEXT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if running2 {
                                        ui.label(RichText::new("Aktif").size(11.0).color(GREEN));
                                    } else {
                                        ui.label(RichText::new("Hazır").size(11.0).color(MUTED));
                                    }
                                });
                            });

                            let (label, fill) = if running2 { ("DURDUR", RED) } else { ("BAŞLAT", GREEN) };
                            let button = egui::Button::new(RichText::new(label).size(15.0).strong().color(Color32::WHITE))
                                .fill(fill)
                                .min_size(egui::vec2(ui.available_width(), 35.0));
                            if ui.add(button).clicked() {
                                self.toggle2();
                            }
                        });
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 660.0])
            .with_min_inner_size([420.0, 660.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "AutoClicker",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
