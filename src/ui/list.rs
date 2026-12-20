use std::collections::BTreeSet;

use eframe::egui;

#[derive(Default)]
pub struct SelectableList {
    items: Vec<String>,
    selected: BTreeSet<usize>,
    filter: String,
}

impl SelectableList {
    pub fn new(mut items: Vec<String>) -> Self {
        items.sort();

        Self {
            items,
            ..Default::default()
        }
    }

    pub fn select_first(&mut self) {
        if !self.items.is_empty() {
            self.selected.insert(0);
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("Поиск сигналов…")
                .desired_width(f32::INFINITY),
        );

        ui.horizontal(|ui| {
            ui.label(format!("Выбрано: {}", self.selected.len()));
            if ui.button("Сбросить").clicked() {
                self.selected.clear();
            }
        });

        let filter = self.filter.to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("signal_list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (idx, item) in self.items.iter().enumerate() {
                    if !filter.is_empty() && !item.to_lowercase().contains(&filter) {
                        continue;
                    }

                    let mut selected = self.selected.contains(&idx);
                    ui.push_id(idx, |ui| {
                        if ui.checkbox(&mut selected, item.as_str()).changed() {
                            if selected {
                                self.selected.insert(idx);
                            } else {
                                self.selected.remove(&idx);
                            }
                        }
                    });
                }
            });
    }

    pub fn selected_items(&self) -> impl Iterator<Item = &str> {
        self.selected.iter().map(|&idx| self.items[idx].as_str())
    }

    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }
}
