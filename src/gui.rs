//! Neon PDF Tools, a local PDF toolkit UI.
//!
//! The sunset lives in the header only. The working area is a dense dark
//! workspace with a single interactive accent (cyan); pink is reserved for the
//! sunset and the brand mark.

use eframe::egui;
use eframe::egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontData, FontFamily, FontId, FontInsert,
    FontPriority, Frame, InsertFontFamily, Margin, Rect, RichText, ScrollArea, Stroke, TextEdit,
    TextStyle, Theme,
};
use eframe::App;
use neon_pdf_tools::{
    compress, extract, inspect_pdf, merge, output_path, protect, ranges, rotate, split,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};

type JobOutcome = Result<(Vec<PathBuf>, Option<(u64, u64)>), String>;

const CYAN: Color32 = Color32::from_rgb(0x3F, 0xE0, 0xD5);
const CYAN_DIM: Color32 = Color32::from_rgb(0x2A, 0x8F, 0x8C);
const CYAN_FAINT: Color32 = Color32::from_rgb(0x1B, 0x5C, 0x60);
const PINK: Color32 = Color32::from_rgb(0xFF, 0x63, 0xAE);
const PANEL: Color32 = Color32::from_rgb(0x14, 0x0B, 0x2C);
const PANEL_2: Color32 = Color32::from_rgb(0x1C, 0x10, 0x3A);
const WELL: Color32 = Color32::from_rgb(0x0D, 0x07, 0x1F);
const BORDER: Color32 = Color32::from_rgb(0x39, 0x2B, 0x61);
const TEXT: Color32 = Color32::from_rgb(0xEC, 0xEA, 0xF7);
const MUTED: Color32 = Color32::from_rgb(0xA9, 0xA0, 0xC4);
const ERROR: Color32 = Color32::from_rgb(0xFF, 0x7A, 0x96);

fn orbitron() -> FontFamily {
    FontFamily::Name("Orbitron".into())
}

fn rajdhani() -> FontFamily {
    FontFamily::Name("Rajdhani".into())
}

fn rajdhani_semi() -> FontFamily {
    FontFamily::Name("RajdhaniSemiBold".into())
}

fn mono() -> FontFamily {
    FontFamily::Name("ShareTechMono".into())
}

/// Install the bundled fonts and the restrained neon theme.
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(Theme::Dark);

    let insert = |name: &str, bytes: &'static [u8]| {
        ctx.add_font(FontInsert::new(
            name,
            FontData::from_static(bytes),
            vec![InsertFontFamily {
                family: FontFamily::Name(name.into()),
                priority: FontPriority::Highest,
            }],
        ));
    };
    insert("Orbitron", include_bytes!("../assets/fonts/Orbitron.ttf"));
    insert(
        "Rajdhani",
        include_bytes!("../assets/fonts/Rajdhani-Regular.ttf"),
    );
    insert(
        "RajdhaniMedium",
        include_bytes!("../assets/fonts/Rajdhani-Medium.ttf"),
    );
    insert(
        "RajdhaniSemiBold",
        include_bytes!("../assets/fonts/Rajdhani-SemiBold.ttf"),
    );
    insert(
        "ShareTechMono",
        include_bytes!("../assets/fonts/ShareTechMono-Regular.ttf"),
    );

    let mut style = (*ctx.style_of(Theme::Dark)).clone();
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::new(25.0, orbitron()));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(15.5, rajdhani()));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::new(14.5, rajdhani_semi()));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::new(12.5, rajdhani()));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::new(13.0, mono()));
    style.spacing.item_spacing = vec2(8.0, 7.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    ctx.set_style_of(Theme::Dark, style);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = WELL;
    visuals.text_edit_bg_color = Some(WELL);
    visuals.faint_bg_color = PANEL_2;
    visuals.code_bg_color = WELL;
    visuals.error_fg_color = ERROR;
    visuals.warn_fg_color = Color32::from_rgb(0xF3, 0xC3, 0x70);
    visuals.hyperlink_color = CYAN;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x3F, 0xE0, 0xD5, 64);
    visuals.selection.stroke = Stroke::new(1.0, CYAN_DIM);

    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);

    visuals.widgets.inactive.weak_bg_fill = PANEL_2;
    visuals.widgets.inactive.bg_fill = PANEL_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);

    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x24, 0x16, 0x4C);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x24, 0x16, 0x4C);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, CYAN_DIM);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, CYAN);

    // egui uses `active` for keyboard-focused widgets: this is the focus ring.
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x20, 0x1B, 0x4A);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x20, 0x1B, 0x4A);
    visuals.widgets.active.bg_stroke = Stroke::new(2.0, CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, CYAN);
    visuals.widgets.active.expansion = 0.0;
    visuals.widgets.open = visuals.widgets.active;
    ctx.set_visuals_of(Theme::Dark, visuals);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Split,
    Extract,
    Merge,
    Rotate,
    Compress,
    Protect,
}

impl Task {
    const ALL: [Task; 6] = [
        Task::Split,
        Task::Extract,
        Task::Merge,
        Task::Rotate,
        Task::Compress,
        Task::Protect,
    ];

    fn index(self) -> usize {
        match self {
            Task::Split => 0,
            Task::Extract => 1,
            Task::Merge => 2,
            Task::Rotate => 3,
            Task::Compress => 4,
            Task::Protect => 5,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Task::Split => "Split pages",
            Task::Extract => "Extract ranges",
            Task::Merge => "Merge PDFs",
            Task::Rotate => "Rotate pages",
            Task::Compress => "Compress",
            Task::Protect => "Protect",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Task::Split => "Write one PDF per page beside the source file.",
            Task::Extract => "Keep the pages you name and write a single PDF.",
            Task::Merge => "Concatenate PDFs in the order shown in the list.",
            Task::Rotate => "Set an absolute rotation on the selected pages.",
            Task::Compress => "Recompress streams and prune unused objects.",
            Task::Protect => "Add an AES-256 password to a PDF.",
        }
    }

    fn action(self) -> &'static str {
        match self {
            Task::Split => "Split pages",
            Task::Extract => "Extract pages",
            Task::Merge => "Merge PDFs",
            Task::Rotate => "Rotate pages",
            Task::Compress => "Compress PDF",
            Task::Protect => "Protect PDF",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Task(Task),
}

#[derive(Clone, Default)]
struct TaskState {
    input: Option<PathBuf>,
    inputs: Vec<PathBuf>,
    password: String,
    show_password: bool,
    page_count: Option<usize>,
    encrypted: bool,
    rotations: Vec<i64>,
    range: String,
    angle: i64,
}

impl TaskState {
    fn clear_document(&mut self) {
        self.input = None;
        self.inputs.clear();
        self.page_count = None;
        self.encrypted = false;
        self.rotations.clear();
    }
}

enum JobEvent {
    Inspected(usize, bool, Vec<i64>),
    Progress(usize, usize),
    Finished(Vec<PathBuf>, Option<(u64, u64)>),
    Failed(String),
}

struct Job {
    rx: Receiver<JobEvent>,
    task: Task,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum JobKind {
    Inspect,
    Run,
}

pub struct PdfApp {
    screen: Screen,
    states: [TaskState; 6],
    job: Option<Job>,
    job_kind: Option<JobKind>,
    busy: bool,
    progress: Option<(usize, usize)>,
    error: Option<String>,
    result: Option<Vec<PathBuf>>,
    note: Option<String>,
    reduce_motion: bool,
    time: f64,
}

impl PdfApp {
    pub fn new() -> Self {
        let mut app = Self {
            screen: Screen::Home,
            states: std::array::from_fn(|_| TaskState::default()),
            job: None,
            job_kind: None,
            busy: false,
            progress: None,
            error: None,
            result: None,
            note: None,
            reduce_motion: false,
            time: 0.0,
        };
        if let Some(arg) = std::env::args_os().nth(1) {
            let path = PathBuf::from(arg);
            if path.is_file() {
                app.open_task(Task::Split);
                app.set_file(Task::Split, path);
            }
        }
        app
    }

    fn open_task(&mut self, task: Task) {
        self.screen = Screen::Task(task);
        self.cancel_job();
    }

    fn go_home(&mut self) {
        self.screen = Screen::Home;
        self.cancel_job();
    }

    fn cancel_job(&mut self) {
        self.job = None;
        self.job_kind = None;
        self.busy = false;
        self.progress = None;
        self.error = None;
        self.result = None;
        self.note = None;
    }

    fn set_file(&mut self, task: Task, path: PathBuf) {
        let idx = task.index();
        let password = password_option(&self.states[idx].password);
        let state = &mut self.states[idx];
        state.input = Some(path.clone());
        state.page_count = None;
        state.encrypted = false;
        state.rotations.clear();
        self.error = None;
        self.result = None;
        self.note = None;
        self.progress = None;
        self.start_inspect(task, path, password);
    }

    fn start_inspect(&mut self, task: Task, path: PathBuf, password: Option<String>) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let event = match inspect_pdf(&path, password.as_deref()) {
                Ok(info) => JobEvent::Inspected(info.pages, info.encrypted, info.rotations),
                Err(error) => JobEvent::Failed(error),
            };
            let _ = tx.send(event);
        });
        self.job = Some(Job { rx, task });
        self.job_kind = Some(JobKind::Inspect);
        self.busy = true;
        self.progress = None;
        self.error = None;
        self.result = None;
        self.note = None;
    }

    fn poll(&mut self) {
        let events: Vec<JobEvent> = match &self.job {
            Some(job) => {
                let mut collected = Vec::new();
                while let Ok(event) = job.rx.try_recv() {
                    collected.push(event);
                }
                collected
            }
            None => Vec::new(),
        };

        for event in events {
            match event {
                JobEvent::Progress(done, total) => self.progress = Some((done, total)),
                JobEvent::Inspected(pages, encrypted, rotations) => {
                    if let Some(job) = &self.job {
                        let state = &mut self.states[job.task.index()];
                        state.page_count = Some(pages);
                        state.encrypted = encrypted;
                        state.rotations = rotations;
                    }
                    self.finish_job();
                }
                JobEvent::Finished(outputs, bytes) => {
                    self.note = bytes.map(|(before, after)| {
                        format!("{} → {}", human_bytes(before), human_bytes(after))
                    });
                    self.result = Some(outputs);
                    self.finish_job();
                }
                JobEvent::Failed(error) => {
                    self.error = Some(error);
                    self.finish_job();
                }
            }
        }
    }

    fn finish_job(&mut self) {
        self.job = None;
        self.job_kind = None;
        self.busy = false;
        self.progress = None;
    }

    fn handle_dropped(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .filter(|path| {
                    path.extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                })
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        if dropped.len() >= 2 {
            self.open_task(Task::Merge);
            let idx = Task::Merge.index();
            self.states[idx].inputs = dropped;
            self.error = None;
            self.result = None;
            self.note = None;
        } else {
            self.open_task(Task::Split);
            self.set_file(Task::Split, dropped.into_iter().next().unwrap());
        }
    }

    fn run(&mut self, task: Task) {
        let idx = task.index();
        let state = self.states[idx].clone();
        let password = password_option(&state.password);

        let mut pages: Vec<u32> = Vec::new();
        if matches!(task, Task::Extract | Task::Rotate) {
            let Some(count) = state.page_count else {
                self.error = Some("Open a PDF first so its page count is known.".to_owned());
                return;
            };
            match ranges::parse_ranges(&state.range, count) {
                Ok(selected) => pages = selected,
                Err(error) => {
                    self.error = Some(error.to_string());
                    return;
                }
            }
        }
        if task == Task::Protect && state.password.trim().is_empty() {
            self.error = Some("Enter a password to protect this PDF.".to_owned());
            return;
        }
        if task == Task::Merge && state.inputs.len() < 2 {
            self.error = Some("Choose at least two PDFs to merge.".to_owned());
            return;
        }
        let input = match state.input.clone() {
            Some(path) => path,
            None => {
                self.error = Some("Choose a PDF first.".to_owned());
                return;
            }
        };

        let (tx, rx) = mpsc::channel();
        let progress_tx = tx.clone();
        let inputs = state.inputs.clone();
        std::thread::spawn(move || {
            let outcome: JobOutcome = match task {
                Task::Split => split(&input, password.as_deref(), |done, total| {
                    let _ = progress_tx.send(JobEvent::Progress(done, total));
                })
                .map(|files| (files, None)),
                Task::Extract => {
                    extract(&input, &pages, password.as_deref()).map(|file| (vec![file], None))
                }
                Task::Merge => merge(&inputs).map(|file| (vec![file], None)),
                Task::Rotate => rotate(&input, &pages, state.angle, password.as_deref())
                    .map(|file| (vec![file], None)),
                Task::Compress => compress(&input, password.as_deref())
                    .map(|(file, before, after)| (vec![file], Some((before, after)))),
                Task::Protect => {
                    protect(&input, state.password.trim()).map(|file| (vec![file], None))
                }
            };
            let event = match outcome {
                Ok((outputs, bytes)) => JobEvent::Finished(outputs, bytes),
                Err(error) => JobEvent::Failed(error),
            };
            let _ = tx.send(event);
        });

        self.job = Some(Job { rx, task });
        self.job_kind = Some(JobKind::Run);
        self.busy = true;
        self.progress = None;
        self.error = None;
        self.result = None;
        self.note = None;
    }

    fn choose_file(&mut self, task: Task) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_file()
        {
            self.set_file(task, path);
        }
    }

    fn add_files(&mut self, task: Task) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_files()
        {
            let idx = task.index();
            self.states[idx].inputs.extend(paths);
            self.result = None;
            self.error = None;
            self.note = None;
        }
    }

    fn handle_action(&mut self, task: Task, action: Action) {
        match action {
            Action::ChooseFile => self.choose_file(task),
            Action::AddFiles => self.add_files(task),
            Action::ClearFiles => {
                let state = &mut self.states[task.index()];
                state.clear_document();
                self.cancel_job();
            }
            Action::MoveUp(index) => {
                let inputs = &mut self.states[task.index()].inputs;
                if index > 0 {
                    inputs.swap(index, index - 1);
                }
                self.result = None;
            }
            Action::MoveDown(index) => {
                let inputs = &mut self.states[task.index()].inputs;
                if index + 1 < inputs.len() {
                    inputs.swap(index, index + 1);
                }
                self.result = None;
            }
            Action::Remove(index) => {
                let inputs = &mut self.states[task.index()].inputs;
                if index < inputs.len() {
                    inputs.remove(index);
                }
                self.result = None;
            }
            Action::Reinspect => {
                let idx = task.index();
                let path = self.states[idx].input.clone();
                let password = password_option(&self.states[idx].password);
                if let Some(path) = path {
                    self.start_inspect(task, path, password);
                }
            }
            Action::Run => self.run(task),
            Action::RunAgain => {
                self.result = None;
                self.error = None;
                self.note = None;
                self.run(task);
            }
            Action::OpenFolder(path) => open_folder(&path),
        }
    }

    fn home_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Choose a tool")
                    .family(orbitron())
                    .size(19.0)
                    .color(TEXT),
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new("Local files only — nothing is uploaded")
                    .size(13.0)
                    .color(MUTED),
            );
        });
        ui.add_space(6.0);

        let mut selected = None;
        if ui.available_width() >= 720.0 {
            ui.columns(2, |columns| {
                let (left, right) = columns.split_at_mut(1);
                for (first, second) in [
                    (Task::Split, Task::Extract),
                    (Task::Merge, Task::Rotate),
                    (Task::Compress, Task::Protect),
                ] {
                    card(&mut left[0], first, &mut selected);
                    card(&mut right[0], second, &mut selected);
                }
            });
        } else {
            for task in Task::ALL {
                card(ui, task, &mut selected);
            }
        }
        if let Some(task) = selected {
            self.open_task(task);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        ui.label(
            RichText::new("Tip: drop a PDF on the window to split it, or drop several to merge them in order.")
                .size(12.5)
                .color(MUTED),
        );
    }

    fn task_ui(&mut self, ui: &mut egui::Ui, task: Task) {
        let mut back = false;
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                back = true;
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(task.title())
                    .family(orbitron())
                    .size(20.0)
                    .color(TEXT),
            );
        });
        if back {
            self.go_home();
            return;
        }
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(8.0);

        let idx = task.index();
        let action = render_task(
            ui,
            task,
            &mut self.states[idx],
            self.busy,
            self.progress,
            &self.error,
            &self.result,
            &self.note,
        );
        if let Some(action) = action {
            self.handle_action(task, action);
        }
    }

    fn paint_backdrop(&self, painter: &egui::Painter, area: Rect, height: f32) {
        let header = Rect::from_min_size(area.min, vec2(area.width(), height));
        let top = Color32::from_rgb(0x1A, 0x0E, 0x3D);
        let middle = Color32::from_rgb(0x5B, 0x24, 0x6E);
        let bottom = Color32::from_rgb(0xD2, 0x5B, 0x87);

        let steps = 32;
        for step in 0..steps {
            let t0 = step as f32 / steps as f32;
            let t1 = (step + 1) as f32 / steps as f32;
            let color = if t0 < 0.55 {
                top.lerp_to_gamma(middle, t0 / 0.55)
            } else {
                middle.lerp_to_gamma(bottom, (t0 - 0.55) / 0.45)
            };
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(header.left(), header.top() + t0 * height),
                    pos2(header.right(), header.top() + t1 * height + 0.5),
                ),
                0.0,
                color,
            );
        }

        let horizon = header.bottom() - 48.0;
        let sun_center = pos2(header.left() + header.width() * 0.68, horizon - 6.0);
        let radius = 54.0;
        painter.circle_filled(sun_center, radius, Color32::from_rgb(0xFF, 0xA8, 0x73));
        for i in 0..8 {
            let y = sun_center.y - radius + 12.0 + i as f32 * 12.0;
            let dy = (y - sun_center.y).abs();
            let half_width = (radius * radius - dy * dy).max(0.0_f32).sqrt() + 1.0;
            let t = ((y - header.top()) / height).clamp(0.0, 1.0);
            let sky = sky_color(top, middle, bottom, t);
            let thickness = 3.0 + i as f32 * 0.6;
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(sun_center.x - half_width, y),
                    pos2(sun_center.x + half_width, y + thickness),
                ),
                0.0,
                sky,
            );
        }

        let grid_color = Color32::from_rgba_unmultiplied(0x4E, 0xE1, 0xD5, 54);
        let vanishing = pos2(header.left() + header.width() * 0.5, horizon);
        for i in -7..=7 {
            let bottom_x = vanishing.x + i as f32 * header.width() * 0.085;
            painter.line_segment(
                [vanishing, pos2(bottom_x, header.bottom())],
                Stroke::new(1.0, grid_color),
            );
        }
        for i in 1..=6 {
            let y = horizon + (i * i) as f32 * 1.6;
            if y >= header.bottom() {
                break;
            }
            painter.line_segment(
                [pos2(header.left(), y), pos2(header.right(), y)],
                Stroke::new(1.0, grid_color),
            );
        }

        draw_palm(painter, header.left() + 42.0, horizon + 6.0, 1.0);
        draw_palm(painter, header.right() - 56.0, horizon + 8.0, 0.78);

        for i in 0..26 {
            let x = header.left() + 18.0 + ((i as f32 * 137.5) % (header.width() - 36.0));
            let y = header.top() + 12.0 + ((i as f32 * 61.7) % (height * 0.52));
            let shimmer = if self.reduce_motion {
                0.5
            } else {
                (self.time as f32 * 1.5 + i as f32 * 0.83).sin() * 0.5 + 0.5
            };
            let alpha = (40.0 + shimmer * 120.0) as u8;
            painter.circle_filled(
                pos2(x, y),
                1.0 + shimmer * 0.9,
                Color32::from_rgba_unmultiplied(0xFF, 0xD8, 0xF0, alpha),
            );
        }

        let brand_x = header.left() + 24.0;
        let brand_y = header.top() + 24.0;
        painter.text(
            pos2(brand_x, brand_y),
            Align2::LEFT_TOP,
            "Neon PDF Tools",
            FontId::new(29.0, orbitron()),
            TEXT,
        );
        painter.rect_filled(
            Rect::from_min_size(pos2(brand_x + 1.0, brand_y + 39.0), vec2(132.0, 2.0)),
            0.0,
            PINK,
        );
        painter.text(
            pos2(brand_x, brand_y + 51.0),
            Align2::LEFT_TOP,
            "LOCAL PDF TOOLKIT  /  NO UPLOADS  /  NO ACCOUNTS",
            FontId::new(13.0, mono()),
            CYAN,
        );
        painter.line_segment(
            [
                pos2(header.left(), header.bottom()),
                pos2(header.right(), header.bottom()),
            ],
            Stroke::new(1.0, CYAN_FAINT),
        );
    }
}

impl Default for PdfApp {
    fn default() -> Self {
        Self::new()
    }
}

impl App for PdfApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        self.time = ui.input(|input| input.time);
        if !self.reduce_motion || self.job.is_some() {
            ctx.request_repaint();
        }
        self.poll();
        self.handle_dropped(ctx);

        let viewport = ctx.viewport_rect();
        let header_height = (viewport.height() * 0.22).clamp(140.0, 180.0);

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let area = ui.available_rect_before_wrap();
                ui.painter()
                    .rect_filled(area, 0.0, Color32::from_rgb(0x0C, 0x07, 0x1B));
                self.paint_backdrop(ui.painter(), area, header_height);
                ui.allocate_space(vec2(ui.available_width(), header_height));

                let checkbox_rect = Rect::from_min_size(
                    pos2(area.right() - 174.0, area.top() + 24.0),
                    vec2(158.0, 20.0),
                );
                ui.place(
                    checkbox_rect,
                    egui::Checkbox::new(
                        &mut self.reduce_motion,
                        RichText::new("Reduce motion").size(12.0).color(MUTED),
                    ),
                );
                ui.add_space(4.0);

                ScrollArea::vertical().show(ui, |ui| {
                    Frame::new()
                        .inner_margin(Margin::symmetric(20, 18))
                        .show(ui, |ui| match self.screen {
                            Screen::Home => self.home_ui(ui),
                            Screen::Task(task) => self.task_ui(ui, task),
                        });
                });
            });
    }
}

fn card(ui: &mut egui::Ui, task: Task, selected: &mut Option<Task>) {
    Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(104.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{:02}", task.index() + 1))
                        .family(mono())
                        .size(13.0)
                        .color(CYAN),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(task.title())
                        .family(rajdhani_semi())
                        .size(17.0)
                        .color(TEXT),
                );
            });
            ui.add_space(2.0);
            ui.label(RichText::new(task.description()).size(13.5).color(MUTED));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_sized([96.0, 24.0], egui::Button::new("Open"))
                    .clicked()
                {
                    *selected = Some(task);
                }
            });
        });
    ui.add_space(6.0);
}

enum Action {
    ChooseFile,
    AddFiles,
    ClearFiles,
    MoveUp(usize),
    MoveDown(usize),
    Remove(usize),
    Reinspect,
    Run,
    RunAgain,
    OpenFolder(PathBuf),
}

fn range_field(ui: &mut egui::Ui, state: &mut TaskState) {
    ui.label(RichText::new("Pages to keep").size(13.0).color(MUTED));
    ui.add_sized(
        [280.0, 22.0],
        TextEdit::singleline(&mut state.range).hint_text("1-3,5,7-"),
    );
    if let Some(count) = state.page_count {
        if !state.range.trim().is_empty() {
            match ranges::parse_ranges(&state.range, count) {
                Ok(pages) => {
                    ui.label(
                        RichText::new(format!("{} pages selected", pages.len()))
                            .size(12.0)
                            .color(CYAN_DIM),
                    );
                }
                Err(problem) => {
                    ui.colored_label(ERROR, RichText::new(problem.to_string()).size(12.0));
                }
            };
        }
    }
    ui.add_space(6.0);
}

#[allow(clippy::too_many_arguments)]
fn render_task(
    ui: &mut egui::Ui,
    task: Task,
    state: &mut TaskState,
    busy: bool,
    progress: Option<(usize, usize)>,
    error: &Option<String>,
    result: &Option<Vec<PathBuf>>,
    note: &Option<String>,
) -> Option<Action> {
    let mut action = None;

    Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(13, 11))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                if task == Task::Merge {
                    if ui.button("Add PDFs…").clicked() {
                        action = Some(Action::AddFiles);
                    }
                    if ui.button("Clear").clicked() {
                        action = Some(Action::ClearFiles);
                    }
                    ui.label(
                        RichText::new("Choose at least two PDFs — order is preserved")
                            .size(12.5)
                            .color(MUTED),
                    );
                } else if ui.button("Choose PDF…").clicked() {
                    action = Some(Action::ChooseFile);
                }
            });

            if task == Task::Merge {
                if state.inputs.is_empty() {
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("No files yet. Use Add PDFs… or drop several PDFs here.")
                            .size(13.0)
                            .color(MUTED),
                    );
                } else {
                    ScrollArea::vertical().max_height(170.0).show(ui, |ui| {
                        for (index, path) in state.inputs.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.add_enabled(index > 0, egui::Button::new("Up")).clicked() {
                                    action = Some(Action::MoveUp(index));
                                }
                                if ui
                                    .add_enabled(
                                        index + 1 < state.inputs.len(),
                                        egui::Button::new("Down"),
                                    )
                                    .clicked()
                                {
                                    action = Some(Action::MoveDown(index));
                                }
                                if ui.button("Remove").clicked() {
                                    action = Some(Action::Remove(index));
                                }
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "{:>2}. {}",
                                        index + 1,
                                        display_path(path, 74)
                                    ))
                                    .family(mono())
                                    .size(12.0)
                                    .color(TEXT),
                                );
                            });
                        }
                    });
                }
            } else if let Some(path) = &state.input {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(display_path(path, 96))
                        .family(mono())
                        .size(13.0)
                        .color(CYAN),
                );
            } else {
                ui.add_space(5.0);
                ui.label(
                    RichText::new("No PDF selected yet.")
                        .size(13.0)
                        .color(MUTED),
                );
            }

            if let Some(count) = state.page_count {
                ui.add_space(3.0);
                let label = if state.encrypted {
                    format!("{count} pages · password protected")
                } else {
                    format!("{count} pages")
                };
                ui.label(RichText::new(label).size(12.5).color(MUTED));
            } else if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Inspecting PDF…").size(12.5).color(MUTED));
                });
            }
        });

    ui.add_space(8.0);

    // Options
    Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(13, 11))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Options")
                    .family(rajdhani_semi())
                    .size(15.0)
                    .color(TEXT),
            );
            ui.add_space(5.0);

            if matches!(
                task,
                Task::Split | Task::Extract | Task::Rotate | Task::Compress
            ) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Password").size(13.0).color(MUTED));
                    ui.add_sized(
                        [280.0, 22.0],
                        TextEdit::singleline(&mut state.password)
                            .password(!state.show_password)
                            .hint_text("optional, for encrypted PDFs"),
                    );
                    ui.checkbox(&mut state.show_password, "Show");
                    if state.input.is_some() && ui.button("Re-check").clicked() {
                        action = Some(Action::Reinspect);
                    }
                });
                ui.add_space(5.0);
            }

            match task {
                Task::Extract => range_field(ui, state),
                Task::Rotate => {
                    range_field(ui, state);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Set angle").size(13.0).color(MUTED));
                        for angle in [0_i64, 90, 180, 270] {
                            let selected = state.angle == angle;
                            let button = egui::Button::new(
                                RichText::new(format!("{angle}°")).color(if selected {
                                    CYAN
                                } else {
                                    TEXT
                                }),
                            );
                            if ui.add(button).clicked() {
                                state.angle = angle;
                            }
                        }
                    });
                    ui.add_space(6.0);
                    if state.input.is_some() && !state.rotations.is_empty() {
                        ui.label(
                            RichText::new("Current page rotations")
                                .size(12.5)
                                .color(MUTED),
                        );
                        ScrollArea::vertical().max_height(132.0).show(ui, |ui| {
                            for (index, rotation) in state.rotations.iter().enumerate() {
                                ui.label(
                                    RichText::new(format!(
                                        "page {:>3}    current rotation {}°",
                                        index + 1,
                                        rotation
                                    ))
                                    .family(mono())
                                    .size(12.0)
                                    .color(MUTED),
                                );
                            }
                        });
                    }
                }
                Task::Protect => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Password").size(13.0).color(MUTED));
                        ui.add_sized(
                            [280.0, 22.0],
                            TextEdit::singleline(&mut state.password)
                                .password(!state.show_password)
                                .hint_text("required (AES-256)"),
                        );
                        ui.checkbox(&mut state.show_password, "Show");
                    });
                    ui.label(
                        RichText::new("The password is used as both user and owner password.")
                            .size(12.0)
                            .color(MUTED),
                    );
                }
                Task::Split => {
                    ui.label(
                        RichText::new("Creates one file per page next to the source PDF.")
                            .size(12.5)
                            .color(MUTED),
                    );
                }
                Task::Compress => {
                    ui.label(
                        RichText::new(
                            "Lossless stream recompression; no pages or quality are removed.",
                        )
                        .size(12.5)
                        .color(MUTED),
                    );
                }
                Task::Merge => {
                    ui.label(
                        RichText::new("Pages are appended in list order, top to bottom.")
                            .size(12.5)
                            .color(MUTED),
                    );
                }
            }
        });

    ui.add_space(8.0);

    if let Some(output) = computed_output(task, state) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Output").size(12.0).color(MUTED));
            ui.label(
                RichText::new(display_path(&output, 92))
                    .family(mono())
                    .size(12.0)
                    .color(CYAN_DIM),
            );
        });
        if task == Task::Split {
            ui.label(
                RichText::new("…and one _page_N.pdf file per page")
                    .size(11.5)
                    .color(MUTED),
            );
        }
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let enabled = !busy && can_run(task, state);
        if ui
            .add_enabled(enabled, egui::Button::new(task.action()))
            .clicked()
        {
            action = Some(Action::Run);
        }
        if busy {
            ui.spinner();
            if let Some((done, total)) = progress {
                ui.label(
                    RichText::new(format!("Working… {done}/{total}"))
                        .size(12.0)
                        .color(MUTED),
                );
            } else {
                ui.label(RichText::new("Working…").size(12.0).color(MUTED));
            }
        }
    });
    if busy && task == Task::Split {
        let fraction = match progress {
            Some((done, total)) if total > 0 => done as f32 / total as f32,
            _ => 0.0,
        };
        ui.add(egui::ProgressBar::new(fraction).desired_width(280.0));
    }

    if let Some(error) = error {
        ui.add_space(8.0);
        Frame::new()
            .fill(WELL)
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(0xFF, 0x7A, 0x96, 90),
            ))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.colored_label(ERROR, RichText::new(format!("Error: {error}")).size(13.0));
            });
    }

    if let Some(outputs) = result {
        ui.add_space(8.0);
        Frame::new()
            .fill(PANEL_2)
            .stroke(Stroke::new(1.0, CYAN_FAINT))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new("Done")
                        .family(rajdhani_semi())
                        .size(15.0)
                        .color(CYAN),
                );
                if outputs.len() == 1 {
                    ui.label(
                        RichText::new(display_path(&outputs[0], 96))
                            .family(mono())
                            .size(12.0)
                            .color(TEXT),
                    );
                } else {
                    ui.label(
                        RichText::new(format!("{} files written beside the source", outputs.len()))
                            .size(12.5)
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(display_path(&outputs[0], 92))
                            .family(mono())
                            .size(12.0)
                            .color(TEXT),
                    );
                }
                if let Some(note) = note {
                    ui.label(RichText::new(note).size(12.5).color(CYAN_DIM));
                }
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    if ui.button("Open folder").clicked() {
                        action = Some(Action::OpenFolder(outputs[0].clone()));
                    }
                    if ui.button("Run again").clicked() {
                        action = Some(Action::RunAgain);
                    }
                });
            });
    }

    action
}

fn can_run(task: Task, state: &TaskState) -> bool {
    match task {
        Task::Merge => state.inputs.len() >= 2,
        Task::Protect => state.input.is_some() && !state.password.trim().is_empty(),
        Task::Extract | Task::Rotate => {
            state.input.is_some()
                && state.page_count.is_some()
                && ranges::parse_ranges(&state.range, state.page_count.unwrap_or(0)).is_ok()
        }
        _ => state.input.is_some(),
    }
}

fn computed_output(task: Task, state: &TaskState) -> Option<PathBuf> {
    match task {
        Task::Merge => {
            let first = state.inputs.first()?;
            Some(output_path(first, "merged"))
        }
        _ => {
            let input = state.input.as_ref()?;
            let suffix = match task {
                Task::Split => "page_1".to_owned(),
                Task::Extract => {
                    let count = state.page_count?;
                    let pages = ranges::parse_ranges(&state.range, count).ok()?;
                    format!("pages_{}", ranges::compress_label(&pages))
                }
                Task::Rotate => "rotated".to_owned(),
                Task::Compress => "compressed".to_owned(),
                Task::Protect => "protected".to_owned(),
                Task::Merge => unreachable!(),
            };
            Some(output_path(input, &suffix))
        }
    }
}

fn password_option(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

fn display_path(path: &Path, max_chars: usize) -> String {
    let text = path.to_string_lossy();
    if text.chars().count() <= max_chars {
        return text.into_owned();
    }
    let tail: String = text
        .chars()
        .skip(text.chars().count() - max_chars + 3)
        .collect();
    format!("…{tail}")
}

fn human_bytes(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < units.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

fn sky_color(top: Color32, middle: Color32, bottom: Color32, t: f32) -> Color32 {
    if t < 0.55 {
        top.lerp_to_gamma(middle, t / 0.55)
    } else {
        middle.lerp_to_gamma(bottom, (t - 0.55) / 0.45)
    }
}

fn draw_palm(painter: &egui::Painter, x: f32, ground_y: f32, scale: f32) {
    let ink = Color32::from_rgba_unmultiplied(0x0A, 0x06, 0x1A, 220);
    let top = pos2(x + 12.0 * scale, ground_y - 64.0 * scale);
    let trunk = [
        pos2(x, ground_y),
        pos2(x + 4.0 * scale, ground_y - 26.0 * scale),
        top,
    ];
    painter.line(trunk.to_vec(), Stroke::new(3.0 * scale, ink));
    for angle in [-2.5_f32, -1.7, -0.8, 0.2, 1.1, 2.1] {
        let length = 30.0 * scale;
        painter.line_segment(
            [
                top,
                pos2(
                    top.x + angle.cos() * length,
                    top.y + angle.sin() * length * 0.5 - 8.0 * scale,
                ),
            ],
            Stroke::new(2.0 * scale, ink),
        );
    }
}

fn open_folder(path: &Path) {
    let target = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    #[cfg(windows)]
    let result = Command::new("explorer").arg(target).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(target).spawn();
    #[cfg(not(any(windows, target_os = "macos")))]
    let result = Command::new("xdg-open").arg(target).spawn();
    if let Err(error) = result {
        eprintln!("Could not open folder: {error}");
    }
}
