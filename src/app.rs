use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufReader},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Duration,
};

use eframe::egui;

use crate::{
    data_types::Recording,
    parser::{SimulatorFileLogParser, SimulatorLogParser},
    ui::{chart, list::SelectableList, timeline::StepWindow},
};

/// A document owns all state associated with a single recording. Reopening a
/// file creates a fresh document, including its selection and timeline.
struct Document {
    path: PathBuf,
    recording: Recording,
    signals: SelectableList,
    timeline: StepWindow,
    has_servos: bool,
    show_servos: bool,
    servo_channels: [bool; 5],
    signal_components: BTreeMap<String, Vec<bool>>,
}

impl Document {
    fn new(path: PathBuf, recording: Recording) -> Self {
        let has_servos = recording.servos.iter().any(Option::is_some);
        let mut signals = SelectableList::new(recording.signals.keys().cloned().collect());
        if !has_servos {
            signals.select_first();
        }

        // Each signal has its own persistent component selection.
        let signal_components = recording
            .signals
            .iter()
            .map(|(name, signal)| (name.clone(), vec![true; signal.components]))
            .collect();

        Self {
            timeline: StepWindow::new(recording.step_count),
            path,
            recording,
            signals,
            has_servos,
            show_servos: has_servos,
            servo_channels: [true; 5],
            signal_components,
        }
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.heading("Сигналы");
        ui.label(format!("{} сигналов", self.recording.signals.len()));

        if self.has_servos {
            ui.checkbox(&mut self.show_servos, "Сервоприводы");
            ui.separator();
        }

        self.signals.draw(ui);
    }

    fn draw_charts(&mut self, ui: &mut egui::Ui) {
        if self.recording.step_count == 0 {
            ui.label("В файле нет завершённых шагов");
            return;
        }

        self.timeline.draw(ui);
        let range = self.timeline.range();

        if !self.show_servos && self.signals.is_empty() {
            ui.label("Выберите сигналы для отображения");
            return;
        }

        egui::ScrollArea::vertical()
            .id_salt("charts")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.show_servos {
                    chart::draw_servos(
                        ui,
                        &self.recording.servos,
                        &mut self.servo_channels,
                        range.clone(),
                    );
                }

                for name in self.signals.selected_items() {
                    if let (Some(signal), Some(visible)) = (
                        self.recording.signals.get(name),
                        self.signal_components.get_mut(name),
                    ) {
                        chart::draw_signal(ui, name, signal, visible, range.clone());
                    }
                }
            });
    }
}

/// A short-lived worker parses a file and returns ownership of its recording.
struct Loading {
    path: PathBuf,
    result: Receiver<io::Result<Recording>>,
}

#[derive(Default)]
pub struct AppState {
    path_input: String,
    document: Option<Document>,
    loading: Option<Loading>,
    error: Option<String>,
}

impl AppState {
    pub fn new(ctx: &egui::Context, initial_path: Option<PathBuf>) -> Self {
        let mut app = Self::default();
        if let Some(path) = initial_path {
            app.open_file(path, ctx);
        }
        app
    }

    fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        if self.loading.is_some() {
            return;
        }

        self.path_input = path.to_string_lossy().into_owned();
        self.error = None;

        let (tx, rx) = mpsc::channel();
        let worker_path = path.clone();
        let ctx = ctx.clone();

        // No shared mutable recording and no UI calls from the worker.
        // The channel transfers the result; request_repaint wakes egui.
        match thread::Builder::new()
            .name("log-parser".to_owned())
            .spawn(move || {
                let result = read_recording(&worker_path);
                let _ = tx.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => self.loading = Some(Loading { path, result: rx }),
            Err(error) => self.error = Some(format!("Не удалось запустить загрузку: {error}")),
        }
    }

    fn poll_loading(&mut self, ctx: &egui::Context) {
        let Some(loading) = &self.loading else {
            return;
        };

        // Poll, never block the UI thread. The periodic wakeup also lets us
        // detect a disconnected worker if it panics before sending a result.
        let result = match loading.result.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
                return;
            }
            Err(TryRecvError::Disconnected) => Err(io::Error::other("Parser worker disconnected")),
        };

        if let Some(loading) = self.loading.take() {
            match result {
                Ok(recording) => {
                    self.document = Some(Document::new(loading.path, recording));
                    self.error = None;
                }
                Err(error) => {
                    self.error = Some(format!("{}: {error}", loading.path.display()));
                }
            }
        }
    }

    fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("LogViewer");
            if let Some(document) = &self.document {
                ui.separator();
                ui.label(
                    document
                        .path
                        .file_name()
                        .unwrap_or(document.path.as_os_str())
                        .to_string_lossy()
                        .into_owned(),
                );
                ui.label(format!("{} шагов", document.recording.step_count));
            }
        });

        let is_loading = self.loading.is_some();
        let mut open = false;

        ui.horizontal(|ui| {
            ui.add_enabled_ui(!is_loading, |ui| {
                let text_response = ui.add(
                    egui::TextEdit::singleline(&mut self.path_input)
                        .hint_text("Путь к лог-файлу (или перетащите файл в окно)")
                        .desired_width((ui.available_width() - 100.0).max(40.0)),
                );
                let enter = text_response.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                open = ui.button("Открыть").clicked() || enter;
            });
        });

        if open {
            let path_text = self.path_input.trim().trim_matches('"');
            if path_text.is_empty() {
                self.error = Some("Укажите путь к файлу".to_owned());
            } else {
                let path = PathBuf::from(path_text);
                self.open_file(path, ui.ctx());
            }
        }

        if let Some(loading) = &self.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Загрузка: {}", loading.path.display()));
            });
        }

        if let Some(error) = &self.error {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ui.visuals().error_fg_color, error);
            });
        }
    }
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_loading(ui.ctx());

        if self.loading.is_none() {
            let dropped_file = ui.input(|input| {
                input.raw.dropped_files.iter().find_map(|file| Some(file.path().to_path_buf()))
            });
            if let Some(path) = dropped_file {
                self.open_file(path, ui.ctx());
            }
        }

        egui::Panel::top("toolbar").show(ui, |ui| self.draw_toolbar(ui));

        if let Some(document) = &mut self.document {
            egui::Panel::left("signals")
                .default_size(300.0)
                .size_range(180.0..=560.0)
                .show(ui, |ui| document.draw_sidebar(ui));

            egui::CentralPanel::default().show(ui, |ui| document.draw_charts(ui));
        } else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(if self.loading.is_some() {
                        "Чтение лог-файла…"
                    } else {
                        "Перетащите лог-файл сюда или укажите его путь сверху"
                    });
                });
            });
        }
    }
}

fn read_recording(path: &Path) -> io::Result<Recording> {
    let mut reader = BufReader::new(File::open(path)?);
    let recording = SimulatorFileLogParser::new().parse(&mut reader)?;
    if recording.step_count == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "No complete BEGIN STEP / END STEP blocks found",
        ));
    }
    Ok(recording)
}
