use std::ops::Range;

use eframe::egui;

/// Internally all indexes are zero-based. The UI displays one-based steps.
pub struct StepWindow {
    start_step: usize,
    count: usize,
    total: usize,
}

impl StepWindow {
    pub fn new(total: usize) -> Self {
        Self {
            start_step: 1,
            count: total.min(200),
            total,
        }
    }

    pub fn range(&self) -> Range<usize> {
        if self.total == 0 {
            return 0..0;
        }
        let start = self.start_step - 1;
        start..start + self.count
    }

    fn max_start(&self) -> usize {
        self.total.saturating_sub(self.count) + 1
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        if self.total == 0 {
            ui.label("Нет завершённых шагов");
            return;
        }

        ui.horizontal_wrapped(|ui| {
            ui.label("Шагов на графике:");
            ui.add(egui::DragValue::new(&mut self.count).range(1..=self.total));
            if ui.button("Все").clicked() {
                self.count = self.total;
            }

            let max_start = self.max_start();
            self.start_step = self.start_step.clamp(1, max_start);

            if ui.button("◀").clicked() {
                self.start_step = self.start_step.saturating_sub(self.count).max(1);
            }
            if ui.button("▶").clicked() {
                self.start_step = self.start_step.saturating_add(self.count).min(max_start);
            }

            let range = self.range();
            ui.label(format!("{}–{} / {}", range.start + 1, range.end, self.total));
        });

        let max_start = self.max_start();
        if max_start > 1 {
            ui.horizontal(|ui| {
                ui.label("Начальный шаг:");
                ui.spacing_mut().slider_width = (ui.available_width() - 90.0).max(40.0);
                ui.add(egui::Slider::new(&mut self.start_step, 1..=max_start));
            });
        }
        ui.separator();
    }
}
