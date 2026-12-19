use eframe::egui;

pub struct SelectableList {
    items: Vec<String>,
    selected: Vec<usize>,
    max_selected: usize,
}

impl SelectableList {
    pub fn new(mut items: Vec<String>, max_selected: usize) -> Self {
        items.sort();

        Self {
            items,
            selected: Default::default(),
            max_selected,
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (idx, item) in self.items.iter().enumerate() {
                let is_selected = self.selected.contains(&idx);

                // `selectable_label` highlights the row when `is_selected` is true
                if ui.selectable_label(is_selected, format!("{}. {}", idx, item)).clicked() {
                    if is_selected {
                        self.selected.retain(|&x| x != idx);
                    } else if self.selected.len() < self.max_selected {
                        self.selected.push(idx);
                    }
                }
            }
        });
    }

    pub fn selected_items(&self) -> Vec<String> {
        let mut selected = Vec::new();

        for idx in self.selected.iter() {
            selected.push(self.items[*idx].to_owned());
        }

        selected
    }
}
