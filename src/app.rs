use std::{io::Read, ops::Index, process::{Child, Command, Stdio}};

use eframe::{App, CreationContext, egui::{self, CentralPanel, Color32, Panel, TextBuffer}};

const INPUT_BG: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
const INPUT_BG_H: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);

struct PasswordResult {
    domain: String,
    created: std::time::Instant,
}

#[derive(Default)]
pub struct PManApp {
    search: String,
    password_results: Vec<PasswordResult>,
}

impl PManApp {
    pub fn new(_ctx: &CreationContext<'_>) -> PManApp {
        PManApp::default()
    }

    fn password_card(&self, ui: &mut egui::Ui, pres: &PasswordResult) -> egui::InnerResponse<()> {
        let size = egui::vec2(ui.available_width(), PASSWORD_CARD_HEIGHT);
        let (rect, res) = ui.allocate_exact_size(size, egui::Sense::hover() | egui::Sense::click());

        let bg = if res.hovered() {
            INPUT_BG_H
        } else {
            INPUT_BG
        };

        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(*ui.layout())
        );

        egui::Frame::default()
            .fill(bg)
            .inner_margin(PASSWORD_CARD_MARGIN)
            .outer_margin(PASSWORD_CARD_MARGIN)
            .show(&mut child_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    ui.set_max_width(ui.available_width());
                    ui.set_height(PASSWORD_CARD_HEIGHT);
                    ui.heading(pres.domain.clone());
                });
            }
        )
    }

    fn password_card_area(&self, ui: &mut egui::Ui) -> egui::scroll_area::ScrollAreaOutput<()> {
        egui::scroll_area::ScrollArea::new([false, true])
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    for pass_res in self.password_results.iter() {
                        self.password_card(ui, pass_res);
                    }
            });
        })
    }

    fn submit_password(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let domain = self.search.clone();
        self.add_password(domain)?;
        self.search = String::new();
        Ok(())
    }

    fn add_password(&mut self, domain: String) -> Result<(), Box<dyn std::error::Error>> {
        let mut echo_cmd = Command::new("echo").arg(domain).stdout(Stdio::piped()).spawn()?;
        let echo_res = echo_cmd.stdout.take().ok_or("empty domain out")?;

        let hash_cmd = Command::new("openssl")
			.arg("dgst")
			.arg("-sha256")
            .stdin(Stdio::from(echo_res))
            .stdout(Stdio::piped())
            .spawn()?;

        let hash_out = hash_cmd.wait_with_output()?;
        let mut hash_str = String::from_utf8_lossy(&hash_out.stdout).take();

        echo_cmd.wait()?;

        hash_str.find(' ').inspect(|index| {
            hash_str.drain(..=index);
        });

        self.password_results.push(PasswordResult {
            domain: hash_str,
            created: std::time::Instant::now(),
        });

        Ok(())
    }

    fn controls(&mut self, ui: &mut egui::Ui) -> egui::InnerResponse<()> {
        let width = ui.available_width();
        ui.horizontal_centered(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .desired_width(INPUT_WIDTH_P*width)
                    .background_color(INPUT_BG)
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.submit_password().inspect_err(|e| eprintln!("ERROR: {e}"));
            }

            let button = ui.add(egui::Button::new("+").fill(INPUT_BG));

            if button.clicked() {
                self.submit_password().inspect_err(|e| eprintln!("ERROR: {e}"));
            }
        })
    }
}

const INPUT_WIDTH_P: f32 = 0.95;
const INNER_MARGIN: f32 = 50.0;

const PASSWORD_CARD_HEIGHT: f32 = 75.0;
const PASSWORD_CARD_MARGIN: f32 = 10.0;
impl App for PManApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        Panel::top("controls")
            .frame(
                egui::Frame::default()
                .inner_margin(INNER_MARGIN)
            )
            .show(ui, |ui| {
                self.controls(ui);
            }
        );

        CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .inner_margin(INNER_MARGIN)
            )
            .show(ui, |ui| {
                self.password_card_area(ui);
            });
    }
}
