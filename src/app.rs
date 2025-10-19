use crate::state::AppState;

/// Main application struct for the egui GUI
pub struct App {
    /// Application state
    state: AppState,
}

impl App {
    /// Creates a new App with initialized state
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Setup Japanese font support
        let mut fonts = egui::FontDefinitions::default();

        // Add Japanese font data (using Noto Sans JP)
        fonts.font_data.insert(
            "noto_sans_jp".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../fonts/NotoSansJP-Regular.ttf"
            ))),
        );

        // Set Japanese font as highest priority for proportional text
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "noto_sans_jp".to_owned());

        // Set Japanese font as highest priority for monospace text
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "noto_sans_jp".to_owned());

        cc.egui_ctx.set_fonts(fonts);

        Self {
            state: AppState::new(),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                // Heading
                ui.heading("数値加算器");
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(16.0);

                // Total display
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("合計:").size(18.0));
                    ui.label(
                        egui::RichText::new(format!("{}", self.state.accumulator.total()))
                            .size(24.0)
                            .strong(),
                    );
                });
                ui.add_space(16.0);
                ui.separator();
                ui.add_space(16.0);

                // Input section
                ui.horizontal(|ui| {
                    ui.label("数値を入力:");
                    let response = ui.text_edit_singleline(&mut self.state.input_text);

                    // Allow Enter key to trigger add
                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Err(e) = self.state.add_from_input() {
                            self.state.error_message = Some(e.to_string());
                        }
                    }

                    if ui.button("Add").clicked() {
                        if let Err(e) = self.state.add_from_input() {
                            self.state.error_message = Some(e.to_string());
                        }
                    }
                });

                // Error message display
                if let Some(error) = &self.state.error_message {
                    ui.colored_label(egui::Color32::RED, error);
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(8.0);

                // History log section
                ui.label(egui::RichText::new("加算履歴:").size(16.0).strong());
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        if self.state.accumulator.entries().is_empty() {
                            ui.label("（履歴なし）");
                        } else {
                            for entry in self.state.accumulator.entries_descending() {
                                let is_selected = self.state.selected_entry_id == Some(entry.id);
                                if ui.selectable_label(is_selected, entry.display()).clicked() {
                                    self.state.selected_entry_id = Some(entry.id);
                                }
                            }
                        }
                    });

                ui.add_space(8.0);

                // Action buttons
                ui.horizontal(|ui| {
                    let delete_enabled = self.state.can_delete();
                    if ui
                        .add_enabled(delete_enabled, egui::Button::new("Delete Selected"))
                        .clicked()
                    {
                        if let Err(e) = self.state.delete_selected() {
                            self.state.error_message = Some(e.to_string());
                        }
                    }

                    ui.add_space(8.0);

                    if ui.button("Reset All").clicked() {
                        self.state.initiate_reset();
                    }
                });
            });
        });

        // Reset confirmation modal
        if self.state.show_reset_confirmation {
            egui::Window::new("確認")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("すべてのデータをリセットしますか?");
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if ui.button("はい").clicked() {
                            self.state.confirm_reset();
                        }

                        if ui.button("いいえ").clicked() {
                            self.state.cancel_reset();
                        }
                    });
                });
        }
    }
}
