use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Stroke, Vec2};
use orbit_core::{
    actions::{self, Outcome, Params},
    config::{Config, History, Mode, Sector},
    context::Context,
    io::Cancellation,
    workflow::Step,
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
const THEMES: [&str; 7] = [
    "Orbit Dark",
    "Orbit Light",
    "Graphite",
    "AMOLED",
    "Frost",
    "Minimal",
    "Soft Pastel",
];
enum Event {
    Progress(usize, usize),
    Done(Result<Outcome, String>),
}
struct Job {
    receiver: Receiver<Event>,
    cancel: Cancellation,
    progress: (usize, usize),
}
pub struct Orbit {
    config: Config,
    path: PathBuf,
    context: Context,
    native: orbit_platform::Native,
    history: History,
    settings: bool,
    tab: usize,
    selected: usize,
    search: String,
    action_search: String,
    category: String,
    status: String,
    result: Option<Outcome>,
    job: Option<Job>,
    pending: Option<Sector>,
    error: bool,
    opened: Instant,
    closing: Option<Instant>,
    keyboard: usize,
    hover: Option<usize>,
    hover_start: Instant,
    menu: Vec<String>,
    command_name: String,
    workflow_name: String,
    applications: Vec<(String, PathBuf)>,
    palette_index: usize,
    export_path: String,
    import_preview: Option<Config>,
    auto_close: bool,
}
impl Orbit {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        path: PathBuf,
        context: Context,
        native: orbit_platform::Native,
        settings: bool,
        error: Option<String>,
    ) -> Self {
        cc.egui_ctx.set_zoom_factor(config.ui_scale);
        Self::state(config, path, context, native, settings, error)
    }
    fn state(
        config: Config,
        path: PathBuf,
        context: Context,
        native: orbit_platform::Native,
        settings: bool,
        error: Option<String>,
    ) -> Self {
        Self {
            export_path: path
                .with_file_name("orbit-export.json")
                .to_string_lossy()
                .into_owned(),
            config,
            path,
            context,
            native,
            history: History::default(),
            settings,
            tab: 0,
            selected: 0,
            search: String::new(),
            action_search: String::new(),
            category: "All".into(),
            status: error.clone().unwrap_or_else(|| "Ready when you are".into()),
            result: None,
            job: None,
            pending: None,
            error: error.is_some(),
            opened: Instant::now(),
            closing: None,
            keyboard: 0,
            hover: None,
            hover_start: Instant::now(),
            menu: vec![],
            command_name: "My command".into(),
            workflow_name: "My workflow".into(),
            applications: vec![],
            palette_index: 0,
            import_preview: None,
            auto_close: false,
        }
    }
    fn sectors(&self) -> Vec<Sector> {
        self.menu
            .last()
            .and_then(|n| self.config.menus.get(n))
            .cloned()
            .unwrap_or_else(|| self.config.profiles[self.config.active].sectors.clone())
    }
    fn message(&mut self, result: anyhow::Result<impl Into<String>>) {
        match result {
            Ok(s) => {
                self.status = s.into();
                self.error = false;
            }
            Err(e) => {
                self.status = format!("{e:#}");
                self.error = true;
            }
        }
    }
    fn save(&mut self) {
        self.message(
            self.config
                .save(&self.path)
                .map(|_| "Settings saved; previous version backed up"),
        );
    }
    fn show_settings(&mut self, ctx: &egui::Context) {
        self.settings = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(1180., 800.)));
    }
    fn close(&mut self, ctx: &egui::Context) {
        if self.job.is_some() {
            self.status = "An operation is running. Cancel it before closing.".into();
            return;
        }
        self.closing = Some(Instant::now());
        ctx.request_repaint();
    }
    fn invoke(&mut self, sector: Sector, confirmed: bool, ctx: &egui::Context) {
        if self.job.is_some() {
            return;
        }
        if sector.action == "orbit.settings" {
            self.show_settings(ctx);
            return;
        }
        if let Some(name) = sector.action.strip_prefix("menu:") {
            if self.config.menus.contains_key(name) && self.menu.len() < 8 {
                self.menu.push(name.into());
                self.keyboard = 0;
                self.opened = Instant::now();
            } else {
                self.status = "Submenu unavailable or depth limit reached".into();
            }
            return;
        }
        if let Some(name) = sector.action.strip_prefix("profile:") {
            if let Some(i) = self.config.profiles.iter().position(|p| p.name == name) {
                self.config.active = i;
                self.menu.clear();
            }
            return;
        }
        if sector.condition.is_some_and(|k| k != self.context.kind()) {
            self.status = "This action needs a different selection type".into();
            return;
        }
        let requires = sector.action.starts_with("command:")
            || sector.action.starts_with("workflow:")
            || actions::find(&sector.action).is_some_and(|a| a.confirmation);
        if requires && !confirmed {
            self.pending = Some(sector);
            return;
        }
        if actions::find(&sector.action).is_some_and(|a| a.files) && self.context.files.is_empty() {
            self.status = "Select files using + Files, Explorer, or drag and drop.".into();
            return;
        }
        let (tx, rx) = mpsc::channel();
        let cancel = Cancellation::default();
        let stop = cancel.clone();
        let config = self.config.clone();
        let context = self.context.clone();
        let native = self.native.clone();
        let repaint = ctx.clone();
        let id = sector.action.clone();
        self.config.remember(&id);
        self.result = None;
        self.error = false;
        self.status = format!("Running {}…", sector.label);
        self.auto_close = id.starts_with("launch.")
            || id.starts_with("system.")
            || id.starts_with("window.")
            || id == "file.open"
            || id == "file.reveal";
        std::thread::spawn(move || {
            let result = actions::Engine {
                config: &config,
                platform: &native,
            }
            .run(&id, &context, &sector.params, &stop, confirmed, |a, b| {
                let _ = tx.send(Event::Progress(a, b));
                repaint.request_repaint();
            })
            .map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Done(result));
            repaint.request_repaint();
        });
        self.job = Some(Job {
            receiver: rx,
            cancel,
            progress: (0, 0),
        });
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let mut done = None;
        if let Some(job) = &mut self.job {
            while let Ok(event) = job.receiver.try_recv() {
                match event {
                    Event::Progress(a, b) => job.progress = (a, b),
                    Event::Done(r) => done = Some(r),
                }
            }
        }
        if let Some(result) = done {
            self.job = None;
            match result {
                Ok(out) => {
                    self.error = !out.failures.is_empty() || out.cancelled;
                    self.status = out.message.clone();
                    if out.clipboard.is_none()
                        && out.outputs.is_empty()
                        && !self.error
                        && self.auto_close
                        && !self.settings
                    {
                        self.close(ctx);
                    }
                    self.result = Some(out);
                }
                Err(e) => {
                    self.status = e;
                    self.error = true;
                }
            }
        }
    }
    fn theme(&self, ctx: &egui::Context) -> (Color32, Color32, Color32) {
        let (bg, fg, accent) = match self.config.theme.as_str() {
            "Orbit Light" => (
                Color32::from_rgb(243, 245, 250),
                Color32::from_rgb(31, 37, 56),
                Color32::from_rgb(72, 79, 209),
            ),
            "Graphite" => (
                Color32::from_rgb(31, 33, 36),
                Color32::from_rgb(233, 234, 238),
                Color32::from_rgb(167, 193, 197),
            ),
            "AMOLED" => (
                Color32::BLACK,
                Color32::WHITE,
                Color32::from_rgb(190, 171, 255),
            ),
            "Frost" => (
                Color32::from_rgb(223, 239, 245),
                Color32::from_rgb(28, 58, 75),
                Color32::from_rgb(14, 114, 159),
            ),
            "Minimal" => (
                Color32::from_rgb(245, 244, 239),
                Color32::from_rgb(27, 27, 27),
                Color32::from_rgb(67, 96, 84),
            ),
            "Soft Pastel" => (
                Color32::from_rgb(40, 36, 52),
                Color32::from_rgb(244, 232, 245),
                Color32::from_rgb(221, 177, 199),
            ),
            _ => (
                Color32::from_rgb(18, 21, 33),
                Color32::from_rgb(225, 230, 245),
                Color32::from_rgb(160, 146, 255),
            ),
        };
        let mut v = if ["Orbit Light", "Frost", "Minimal"].contains(&self.config.theme.as_str()) {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        v.panel_fill = bg;
        v.window_fill = bg;
        v.override_text_color = Some(fg);
        v.selection.bg_fill = accent.gamma_multiply(0.35);
        v.widgets.active.bg_fill = accent.gamma_multiply(0.5);
        ctx.set_visuals(v);
        (bg, fg, accent)
    }
    fn header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, accent: Color32) {
        ui.horizontal(|ui| {
            let brand = ui.add(
                egui::Label::new(RichText::new("O  O R B I T").size(20.).color(accent))
                    .sense(Sense::drag()),
            );
            if brand.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            ui.label(
                RichText::new(if self.settings {
                    " /  Studio"
                } else {
                    " /  Your next move"
                })
                .weak(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("×").on_hover_text("Close · Escape").clicked() {
                    self.close(ctx);
                }
                if self.settings {
                    if ui.button("Save changes").clicked() {
                        self.save();
                    }
                    if ui.button("Try menu").clicked() {
                        self.settings = false;
                        self.menu.clear();
                        self.opened = Instant::now();
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
                            560., 630.,
                        )));
                    }
                } else if ui.button("Customize").clicked() {
                    self.show_settings(ctx);
                }
            });
        });
        ui.add_space(12.);
    }
    fn profile_picker(&mut self, ui: &mut egui::Ui) {
        let old = self.config.active;
        egui::ComboBox::from_id_salt("profile")
            .selected_text(&self.config.profiles[self.config.active].name)
            .show_ui(ui, |ui| {
                for (i, p) in self.config.profiles.iter().enumerate() {
                    ui.selectable_value(&mut self.config.active, i, &p.name);
                }
            });
        if old != self.config.active {
            self.selected = 0;
            self.keyboard = 0;
            self.menu.clear();
            self.opened = Instant::now();
        }
    }
    fn radial(
        &mut self,
        ui: &mut egui::Ui,
        preview: bool,
        accent: Color32,
        fg: Color32,
    ) -> Option<usize> {
        let sectors = if preview {
            self.config.profiles[self.config.active].sectors.clone()
        } else {
            self.sectors()
        };
        let available = ui.available_width().min(if preview { 480. } else { 520. });
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(available, available.min(460.)), Sense::click());
        let center = rect.center();
        let mut geometry = self.config.radial;
        let fit = (available.min(460.) / 2. - 20.) / geometry.outer;
        geometry.outer *= fit;
        geometry.inner *= fit;
        geometry.gap *= fit;
        let motion = !(self.config.reduced_motion || orbit_platform::reduced_motion());
        let elapsed = self.opened.elapsed().as_secs_f32();
        let t = if motion {
            (elapsed / (self.config.animation_ms.max(1) as f32 / 1000.)).min(1.)
        } else {
            1.
        };
        if t < 1. {
            ui.ctx().request_repaint();
        }
        let close_scale = self
            .closing
            .map(|i| 1. - 0.06 * (i.elapsed().as_secs_f32() / 0.1).min(1.))
            .unwrap_or(1.);
        let scale = (0.94 + 0.06 * (1. - (1. - t).powi(3))) * close_scale;
        geometry.outer *= scale;
        geometry.inner *= scale;
        let pointer = ui.ctx().pointer_hover_pos();
        let hit = pointer
            .filter(|p| rect.contains(*p))
            .and_then(|p| geometry.hit(p.x - center.x, p.y - center.y, sectors.len()));
        if hit != self.hover {
            self.hover = hit;
            self.hover_start = Instant::now();
        }
        let hovered = hit.unwrap_or(self.keyboard.min(sectors.len() - 1));
        let hover_t = if motion {
            (self.hover_start.elapsed().as_secs_f32()
                / (self.config.hover_ms.max(1) as f32 / 1000.))
                .min(1.)
        } else {
            1.
        };
        if hover_t < 1. {
            ui.ctx().request_repaint();
        }
        let painter = ui.painter_at(rect);
        for (i, sector) in sectors.iter().enumerate() {
            let selected = if preview {
                i == self.selected
            } else {
                i == hovered
            };
            let disabled = sector.condition.is_some_and(|k| k != self.context.kind())
                || (!preview
                    && actions::find(&sector.action).is_some_and(|a| a.files)
                    && self.context.files.is_empty());
            let base = sector
                .color
                .map(|c| Color32::from_rgb(c[0], c[1], c[2]))
                .unwrap_or(accent);
            let alpha = if selected { 0.36 } else { 0.1 };
            let color = base.gamma_multiply(alpha * self.config.opacity * t);
            let offset = if selected { 5. * hover_t } else { 0. };
            let strip = geometry.strip(i, sectors.len(), offset);
            let mut mesh = egui::Mesh::default();
            for p in strip {
                mesh.colored_vertex(center + Vec2::new(p[0], p[1]), color);
            }
            for j in 0..32 {
                let k = j * 2;
                mesh.add_triangle(k, k + 1, k + 2);
                mesh.add_triangle(k + 1, k + 3, k + 2);
            }
            painter.add(egui::Shape::mesh(mesh));
            let a = geometry.rotation + i as f32 * std::f32::consts::TAU / sectors.len() as f32;
            let r = (geometry.inner + geometry.outer) * 0.5 + offset;
            let pos = center + Vec2::angled(a) * r;
            let c = if disabled {
                fg.gamma_multiply(0.35)
            } else if selected {
                base
            } else {
                fg.gamma_multiply(0.85)
            };
            painter.text(
                pos - Vec2::new(0., 14.),
                Align2::CENTER_CENTER,
                &sector.icon,
                FontId::proportional(23.),
                c,
            );
            painter.text(
                pos + Vec2::new(0., 15.),
                Align2::CENTER_CENTER,
                truncate(&sector.label, 18),
                FontId::proportional(12.),
                c,
            );
            painter.text(
                pos + Vec2::new(0., 33.),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                FontId::monospace(9.),
                fg.gamma_multiply(0.28),
            );
        }
        painter.circle_stroke(
            center,
            geometry.inner - 8.,
            Stroke::new(1., accent.gamma_multiply(0.2)),
        );
        painter.text(
            center - Vec2::new(0., 22.),
            Align2::CENTER_CENTER,
            if preview { "LIVE PREVIEW" } else { "O R B I T" },
            FontId::proportional(10.),
            accent,
        );
        painter.text(
            center,
            Align2::CENTER_CENTER,
            if preview {
                "Your layout"
            } else {
                &sectors[hovered].label
            },
            FontId::proportional(15.),
            fg,
        );
        painter.text(
            center + Vec2::new(0., 23.),
            Align2::CENTER_CENTER,
            if preview {
                "Drop an action"
            } else if self.menu.is_empty() {
                "Enter to run"
            } else {
                "Hub to go back"
            },
            FontId::proportional(10.),
            fg.gamma_multiply(0.45),
        );
        if let Some(payload) = response.dnd_release_payload::<String>() {
            let point = ui.ctx().pointer_interact_pos();
            if let Some(index) =
                point.and_then(|p| geometry.hit(p.x - center.x, p.y - center.y, sectors.len()))
                && preview
            {
                self.assign(index, &payload);
            }
        }
        if hit.is_some() {
            response.clone().on_hover_text(&sectors[hovered].tooltip);
        }
        if response.clicked() {
            if !preview
                && hit.is_none()
                && pointer.is_some_and(|p| p.distance(center) > geometry.outer + 8.)
            {
                self.close(ui.ctx());
            }
            if let Some(index) = hit {
                return Some(index);
            }
            if pointer.is_some_and(|p| p.distance(center) < geometry.inner) {
                if !self.menu.is_empty() {
                    self.menu.pop();
                } else if !preview {
                    self.show_settings(ui.ctx());
                }
            }
        }
        None
    }
    fn assign(&mut self, index: usize, id: &str) {
        self.history.record(&self.config);
        if let Some(from) = id
            .strip_prefix("sector:")
            .and_then(|n| n.parse::<usize>().ok())
        {
            if from < self.config.profiles[self.config.active].sectors.len() {
                self.config.profiles[self.config.active]
                    .sectors
                    .swap(index, from);
            }
        } else {
            self.config.profiles[self.config.active].sectors[index].action = id.into();
            if let Some(a) = actions::find(id) {
                self.config.profiles[self.config.active].sectors[index].label = a.name.into();
                self.config.profiles[self.config.active].sectors[index].tooltip =
                    a.description.into();
            }
        }
        self.selected = index;
    }
    fn all_actions(&self) -> Vec<Sector> {
        let mut list: Vec<_> = actions::registry()
            .into_iter()
            .map(|a| {
                let mut s = Sector::new(a.name, "•", a.id);
                s.tooltip = a.description.into();
                s
            })
            .collect();
        for name in self.config.commands.keys() {
            list.push(Sector::new(name, ">_", &format!("command:{name}")));
        }
        for name in self.config.workflows.keys() {
            list.push(Sector::new(name, "↳", &format!("workflow:{name}")));
        }
        for name in self.config.menus.keys() {
            list.push(Sector::new(name, "+", &format!("menu:{name}")));
        }
        for p in &self.config.profiles {
            list.push(Sector::new(&p.name, "◉", &format!("profile:{}", p.name)));
        }
        list
    }
    fn palette(&mut self, ui: &mut egui::Ui) {
        let response = ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search actions, apps, workflows, profiles…")
                .desired_width(f32::INFINITY),
        );
        if self.opened.elapsed() < Duration::from_millis(200) {
            response.request_focus();
        }
        if response.changed() {
            self.palette_index = 0;
        }
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("category")
                .selected_text(&self.category)
                .show_ui(ui, |ui| {
                    for c in [
                        "All",
                        "Favorites",
                        "Recent",
                        "Files",
                        "Images",
                        "Text",
                        "Launch",
                        "System",
                        "Windows",
                        "Custom",
                    ] {
                        ui.selectable_value(&mut self.category, c.into(), c);
                    }
                });
            if ui.button("Refresh apps").clicked() {
                self.applications = orbit_platform::applications();
                self.status = format!("{} Start Menu shortcuts indexed", self.applications.len());
            }
        });
        let mut list = self.all_actions();
        for (name, path) in &self.applications {
            let mut s = Sector::new(name, "A", "launch.app");
            s.params
                .insert("program".into(), path.to_string_lossy().into_owned());
            list.push(s);
        }
        list.retain(|s| match self.category.as_str() {
            "All" => true,
            "Favorites" => self.config.favorites.contains(&s.action),
            "Recent" => self.config.recent.contains(&s.action),
            "Custom" => s.action.contains(':'),
            c => actions::find(&s.action).is_some_and(|a| a.category == c),
        });
        let mut matches: Vec<_> = list
            .into_iter()
            .filter_map(|s| actions::fuzzy_score(&self.search, &s.label).map(|score| (score, s)))
            .collect();
        matches.sort_by(|a, b| b.0.cmp(&a.0));
        self.palette_index = self.palette_index.min(matches.len().saturating_sub(1));
        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            self.palette_index = (self.palette_index + 1).min(matches.len().saturating_sub(1));
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            self.palette_index = self.palette_index.saturating_sub(1);
        }
        let mut clicked = None;
        egui::ScrollArea::vertical()
            .max_height(350.)
            .show(ui, |ui| {
                for (i, (_, s)) in matches.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let favorite = self.config.favorites.contains(&s.action);
                        if ui.small_button(if favorite { "★" } else { "☆" }).clicked() {
                            if favorite {
                                self.config.favorites.retain(|a| a != &s.action);
                            } else {
                                self.config.favorites.push(s.action.clone());
                            }
                        }
                        if ui
                            .selectable_label(
                                self.palette_index == i,
                                format!("{}  {}", s.icon, s.label),
                            )
                            .on_hover_text(&s.tooltip)
                            .clicked()
                        {
                            clicked = Some(s.clone());
                        }
                    });
                }
            });
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !matches.is_empty() {
            clicked = Some(matches[self.palette_index].1.clone());
        }
        if let Some(s) = clicked {
            self.invoke(s, false, ui.ctx());
        }
    }
    fn launcher(&mut self, ui: &mut egui::Ui, mode: Mode, accent: Color32, fg: Color32) {
        let sectors = self.sectors();
        let mut clicked = None;
        match mode {
            Mode::Radial => {
                if let Some(i) = self.radial(ui, false, accent, fg) {
                    clicked = Some(i);
                }
            }
            Mode::Palette => self.palette(ui),
            Mode::Dock => {
                ui.add_space(80.);
                let vertical = self.config.dock_vertical;
                let layout = if vertical {
                    egui::Layout::top_down(egui::Align::Center)
                } else {
                    egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
                };
                ui.with_layout(layout, |ui| {
                    for (i, s) in sectors.iter().enumerate() {
                        let hover = ui.rect_contains_pointer(ui.available_rect_before_wrap());
                        let size = self.config.dock_size
                            + if hover && !self.config.reduced_motion {
                                4.
                            } else {
                                0.
                            };
                        let source = drag_button(
                            ui,
                            &format!("{}\n{}", s.icon, truncate(&s.label, 12)),
                            [size, size],
                            format!("sector:{i}"),
                            i == self.keyboard,
                        );
                        if source.clicked() {
                            clicked = Some(i);
                        }
                        if let Some(payload) = source.dnd_release_payload::<String>() {
                            self.assign(i, &payload);
                        }
                        source.on_hover_text(&s.tooltip);
                    }
                });
                ui.add_space(80.);
                ui.label(RichText::new("Drag to reorder · available on demand").weak());
            }
            Mode::Compact => {
                ui.add_space(20.);
                for (i, s) in sectors.iter().enumerate() {
                    if ui
                        .add_sized(
                            [ui.available_width(), 42.],
                            egui::Button::new(format!("{}   {}     {}", s.icon, s.label, i + 1)),
                        )
                        .on_hover_text(&s.tooltip)
                        .clicked()
                    {
                        clicked = Some(i);
                    }
                }
            }
        }
        if mode != Mode::Palette {
            if ui.input(|i| {
                i.key_pressed(egui::Key::ArrowRight)
                    || i.key_pressed(egui::Key::ArrowDown)
                    || i.key_pressed(egui::Key::Tab)
            }) {
                self.keyboard = (self.keyboard + 1) % sectors.len();
            }
            if ui
                .input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowUp))
            {
                self.keyboard = (self.keyboard + sectors.len() - 1) % sectors.len();
            }
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !ui.ctx().wants_keyboard_input() {
                clicked = Some(self.keyboard);
            }
            if !ui.ctx().wants_keyboard_input() {
                for (i, key) in [
                    egui::Key::Num1,
                    egui::Key::Num2,
                    egui::Key::Num3,
                    egui::Key::Num4,
                    egui::Key::Num5,
                    egui::Key::Num6,
                    egui::Key::Num7,
                    egui::Key::Num8,
                    egui::Key::Num9,
                ]
                .iter()
                .enumerate()
                {
                    if ui.input(|input| input.key_pressed(*key)) && i < sectors.len() {
                        clicked = Some(i);
                    }
                }
            }
        }
        if let Some(i) = clicked {
            self.invoke(sectors[i].clone(), false, ui.ctx());
        }
    }
    fn editor(&mut self, ui: &mut egui::Ui, accent: Color32, fg: Color32) {
        ui.horizontal(|ui| {
            ui.heading("Make it yours.");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Redo").clicked() {
                    self.history.redo(&mut self.config);
                }
                if ui.button("Undo").clicked() {
                    self.history.undo(&mut self.config);
                }
                self.profile_picker(ui);
            });
        });
        ui.label(
            RichText::new("Drag an action onto a sector. Every layout uses the same actions.")
                .weak(),
        );
        ui.add_space(18.);
        ui.columns(3, |cols| {
            cols[0].heading("Action library");
            cols[0].add(
                egui::TextEdit::singleline(&mut self.action_search).hint_text("Find an action…"),
            );
            egui::ScrollArea::vertical()
                .id_salt("library")
                .max_height(550.)
                .show(&mut cols[0], |ui| {
                    for s in self
                        .all_actions()
                        .into_iter()
                        .filter(|s| actions::fuzzy_score(&self.action_search, &s.label).is_some())
                        .collect::<Vec<_>>()
                    {
                        let source = drag_button(
                            ui,
                            &s.label,
                            [ui.available_width(), 35.],
                            s.action.clone(),
                            false,
                        );
                        if source.clicked() {
                            self.assign(self.selected, &s.action);
                        }
                        source.on_hover_text(format!("{}\n{}", s.action, s.tooltip));
                    }
                });
            cols[1].heading("Your menu");
            if let Some(i) = self.radial(&mut cols[1], true, accent, fg) {
                self.selected = i;
            }
            cols[1].horizontal(|ui| {
                let len = self.config.profiles[self.config.active].sectors.len();
                if ui
                    .add_enabled(len < 12, egui::Button::new("+ Sector"))
                    .clicked()
                {
                    self.history.record(&self.config);
                    self.config.profiles[self.config.active]
                        .sectors
                        .push(Sector::new("Settings", "+", "orbit.settings"));
                    self.selected = len;
                }
                if ui
                    .add_enabled(len < 12, egui::Button::new("Duplicate"))
                    .clicked()
                {
                    self.history.record(&self.config);
                    let s = self.config.profiles[self.config.active].sectors
                        [self.selected.min(len - 1)]
                    .clone();
                    self.config.profiles[self.config.active].sectors.push(s);
                }
                if ui
                    .add_enabled(len > 1, egui::Button::new("Remove"))
                    .clicked()
                {
                    self.history.record(&self.config);
                    self.config.profiles[self.config.active]
                        .sectors
                        .remove(self.selected.min(len - 1));
                    self.selected = 0;
                }
            });
            let sectors = self.config.profiles[self.config.active].sectors.clone();
            for (i, s) in sectors.iter().enumerate() {
                let width = cols[1].available_width();
                let src = drag_button(
                    &mut cols[1],
                    &format!("{}   {}", i + 1, s.label),
                    [width, 20.],
                    format!("sector:{i}"),
                    i == self.selected,
                );
                if src.clicked() {
                    self.selected = i;
                }
                if let Some(payload) = src.dnd_release_payload::<String>() {
                    self.assign(i, &payload);
                }
            }
            cols[2].heading("Sector details");
            self.selected = self
                .selected
                .min(self.config.profiles[self.config.active].sectors.len() - 1);
            let before = self.config.clone();
            let list = self.all_actions();
            let mut make_submenu = false;
            egui::ScrollArea::vertical()
                .id_salt("details")
                .max_height(600.)
                .show(&mut cols[2], |ui| {
                    let sector =
                        &mut self.config.profiles[self.config.active].sectors[self.selected];
                    ui.label("Label");
                    ui.text_edit_singleline(&mut sector.label);
                    ui.label("Icon / monogram");
                    ui.text_edit_singleline(&mut sector.icon);
                    ui.label("Tooltip");
                    ui.text_edit_multiline(&mut sector.tooltip);
                    ui.add_space(12.);
                    ui.label("Action");
                    egui::ComboBox::from_id_salt("sector-action")
                        .selected_text(&sector.action)
                        .width(220.)
                        .show_ui(ui, |ui| {
                            for s in &list {
                                ui.selectable_value(&mut sector.action, s.action.clone(), &s.label);
                            }
                        });
                    if let Some(a) = actions::find(&sector.action) {
                        ui.label(RichText::new(a.description).small().weak());
                        if a.files && self.context.files.is_empty() {
                            ui.label(
                                RichText::new("Needs selected files at invocation")
                                    .color(Color32::from_rgb(226, 183, 104)),
                            );
                        }
                    }
                    ui.add_space(10.);
                    edit_params(ui, &mut sector.params, &sector.action);
                    ui.separator();
                    let mut color = sector.color.unwrap_or([160, 146, 255]);
                    ui.horizontal(|ui| {
                        ui.label("Sector accent");
                        if ui.color_edit_button_srgb(&mut color).changed() {
                            sector.color = Some(color);
                        }
                        if ui.small_button("Reset").clicked() {
                            sector.color = None;
                        }
                    });
                    let mut condition = sector
                        .condition
                        .map(|k| format!("{k:?}"))
                        .unwrap_or("Any".into());
                    egui::ComboBox::from_id_salt("condition")
                        .selected_text(&condition)
                        .show_ui(ui, |ui| {
                            for name in ["Any", "Image", "Text", "Folder", "File", "Empty"] {
                                ui.selectable_value(&mut condition, name.into(), name);
                            }
                        });
                    sector.condition = match condition.as_str() {
                        "Image" => Some(orbit_core::context::Kind::Image),
                        "Text" => Some(orbit_core::context::Kind::Text),
                        "Folder" => Some(orbit_core::context::Kind::Folder),
                        "File" => Some(orbit_core::context::Kind::File),
                        "Empty" => Some(orbit_core::context::Kind::Empty),
                        _ => None,
                    };
                    ui.add_space(12.);
                    make_submenu = ui.button("Create submenu from this sector").clicked();
                    ui.label(
                        RichText::new("Submenus are editable in the Profiles tab.")
                            .small()
                            .weak(),
                    );
                });
            if make_submenu {
                let key = format!("Menu {}", self.config.menus.len() + 1);
                self.config.menus.insert(
                    key.clone(),
                    vec![Sector::new("Settings", "+", "orbit.settings")],
                );
                self.config.profiles[self.config.active].sectors[self.selected].action =
                    format!("menu:{key}");
            }
            if self.config != before {
                self.history.record(&before);
            }
        });
    }
    fn profiles(&mut self, ui: &mut egui::Ui) {
        ui.heading("A workspace for every context");
        ui.label(
            "Independent layouts and actions. Rename, reorder, duplicate or export them together.",
        );
        ui.add_space(15.);
        let mut remove = None;
        let mut swap = None;
        let count = self.config.profiles.len();
        for (i, p) in self.config.profiles.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.config.active, i, "");
                        ui.text_edit_singleline(&mut p.name);
                        egui::ComboBox::from_id_salt("mode")
                            .selected_text(format!("{:?}", p.mode))
                            .show_ui(ui, |ui| {
                                for m in [Mode::Radial, Mode::Dock, Mode::Palette, Mode::Compact] {
                                    ui.selectable_value(&mut p.mode, m, format!("{m:?}"));
                                }
                            });
                        if i > 0 && ui.small_button("↑").clicked() {
                            swap = Some((i, i - 1));
                        }
                        if i + 1 < count && ui.small_button("↓").clicked() {
                            swap = Some((i, i + 1));
                        }
                        if count > 1 && ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                });
            });
        }
        if let Some((a, b)) = swap {
            self.config.profiles.swap(a, b);
            if self.config.active == a {
                self.config.active = b;
            } else if self.config.active == b {
                self.config.active = a;
            }
        }
        if let Some(i) = remove {
            self.config.profiles.remove(i);
            self.config.active = self.config.active.min(self.config.profiles.len() - 1);
        }
        ui.horizontal(|ui| {
            if ui.button("+ New profile").clicked() && self.config.profiles.len() < 64 {
                let mut p = self.config.profiles[0].clone();
                p.name = format!("Custom {}", self.config.profiles.len() + 1);
                self.config.profiles.push(p);
            }
            if ui.button("Duplicate active").clicked() && self.config.profiles.len() < 64 {
                let mut p = self.config.profiles[self.config.active].clone();
                p.name = format!("{} copy {}", p.name, self.config.profiles.len() + 1);
                self.config.profiles.push(p);
            }
        });
        ui.add_space(25.);
        ui.heading("Nested menus");
        let list = self.all_actions();
        let mut delete = None;
        for (name, sectors) in &mut self.config.menus {
            ui.push_id(name, |ui| {
                ui.collapsing(name, |ui| {
                    let mut remove = None;
                    for (i, s) in sectors.iter_mut().enumerate() {
                        ui.push_id(i, |ui| {
                            ui.horizontal(|ui| {
                                ui.text_edit_singleline(&mut s.label);
                                egui::ComboBox::from_id_salt("submenu-action")
                                    .selected_text(&s.action)
                                    .show_ui(ui, |ui| {
                                        for a in &list {
                                            ui.selectable_value(
                                                &mut s.action,
                                                a.action.clone(),
                                                &a.label,
                                            );
                                        }
                                    });
                                if ui.small_button("×").clicked() {
                                    remove = Some(i);
                                }
                            });
                            edit_params(ui, &mut s.params, &s.action);
                        });
                    }
                    if let Some(i) = remove
                        && sectors.len() > 1
                    {
                        sectors.remove(i);
                    }
                    if sectors.len() < 12 && ui.button("+ Sector").clicked() {
                        sectors.push(Sector::new("Settings", "+", "orbit.settings"));
                    }
                    if ui.button("Delete submenu").clicked() {
                        delete = Some(name.clone());
                    }
                });
            });
        }
        if let Some(key) = delete {
            self.config.menus.remove(&key);
        }
    }
    fn appearance(&mut self, ui: &mut egui::Ui) {
        ui.heading("Quiet by design.");
        ui.label("Choose a theme, tune the geometry, and keep only the motion you want.");
        ui.add_space(20.);
        ui.horizontal_wrapped(|ui| {
            for name in THEMES {
                ui.selectable_value(&mut self.config.theme, name.into(), name);
            }
        });
        ui.add_space(20.);
        egui::Grid::new("appearance")
            .spacing([25., 14.])
            .show(ui, |ui| {
                ui.label("Interface scale");
                if ui
                    .add(egui::Slider::new(&mut self.config.ui_scale, 0.75..=2.))
                    .changed()
                {
                    ui.ctx().set_zoom_factor(self.config.ui_scale);
                }
                ui.end_row();
                ui.label("Sector opacity");
                ui.add(egui::Slider::new(&mut self.config.opacity, 0.3..=1.));
                ui.end_row();
                ui.label("Inner radius");
                ui.add(egui::Slider::new(
                    &mut self.config.radial.inner,
                    35. ..=160.,
                ));
                ui.end_row();
                ui.label("Outer radius");
                ui.add(egui::Slider::new(
                    &mut self.config.radial.outer,
                    205. ..=350.,
                ));
                ui.end_row();
                ui.label("Sector gap");
                ui.add(egui::Slider::new(&mut self.config.radial.gap, 0. ..=12.));
                ui.end_row();
                ui.label("Rotation (radians)");
                ui.add(egui::Slider::new(
                    &mut self.config.radial.rotation,
                    -std::f32::consts::PI..=std::f32::consts::PI,
                ));
                ui.end_row();
                ui.label("Opening (ms)");
                ui.add(egui::Slider::new(&mut self.config.animation_ms, 0..=500));
                ui.end_row();
                ui.label("Hover (ms)");
                ui.add(egui::Slider::new(&mut self.config.hover_ms, 0..=500));
                ui.end_row();
                ui.label("Dock icon size");
                ui.add(egui::Slider::new(&mut self.config.dock_size, 32. ..=100.));
                ui.end_row();
            });
        ui.checkbox(
            &mut self.config.reduced_motion,
            "Reduce motion (also respects Windows client-area animation setting)",
        );
        ui.checkbox(&mut self.config.dock_vertical, "Vertical dock");
        ui.add_space(20.);
        if ui.button("Preview opening animation").clicked() {
            self.opened = Instant::now();
        }
        self.radial(
            ui,
            true,
            Color32::from_rgb(160, 146, 255),
            ui.visuals().text_color(),
        );
    }
    fn commands(&mut self, ui: &mut egui::Ui) {
        ui.heading("Your tools, one action away.");
        ui.label("Commands execute directly with argument boundaries intact. No implicit shell.");
        ui.colored_label(
            Color32::from_rgb(226, 183, 104),
            "Commands are NOT sandboxed. Trust only programs and arguments you understand.",
        );
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.command_name);
            if ui.button("+ Create command").clicked() && !self.command_name.is_empty() {
                self.config
                    .commands
                    .entry(self.command_name.clone())
                    .or_default();
            }
        });
        let mut remove = None;
        for (name, c) in &mut self.config.commands {
            ui.push_id(name,|ui|{ui.collapsing(name,|ui|{
            let mut path=c.program.to_string_lossy().into_owned();ui.label("Program / interpreter (full path)");ui.horizontal(|ui|{if ui.text_edit_singleline(&mut path).changed(){c.program=PathBuf::from(&path);c.trusted=false;}
if ui.button("Browse").clicked()&& let Some(p)=rfd::FileDialog::new().pick_file(){c.program=p;c.trusted=false;}});
            ui.label("Arguments · one per line; no quote escaping needed");let mut args=c.args.join("\n");if ui.add(egui::TextEdit::multiline(&mut args).desired_width(650.).desired_rows(3)).changed(){c.args=args.lines().map(String::from).collect();c.trusted=false;}
            ui.label(RichText::new("{file}  {files} (whole argument)  {directory}  {filename}  {extension}  {timestamp}  {clipboard}").small().weak());
            let mut dir=c.directory.as_ref().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default();ui.horizontal(|ui|{ui.label("Working directory");if ui.text_edit_singleline(&mut dir).changed(){c.directory=if dir.is_empty(){None}else{Some(PathBuf::from(dir))};c.trusted=false;}});
            ui.horizontal(|ui|{ui.label("Timeout (seconds)");ui.add(egui::Slider::new(&mut c.timeout_secs,1..=600));});
            ui.label("Environment overrides (never place secrets in exported configuration)");edit_map(ui,&mut c.env);
            ui.checkbox(&mut c.trusted,"I explicitly trust this command and its arguments");if ui.button("Delete command").clicked(){remove=Some(name.clone());}
        });});
        }
        if let Some(n) = remove {
            self.config.commands.remove(&n);
        }
        ui.add_space(20.);
        ui.label("Assign commands through the action library or find them in the palette. Each execution still requires confirmation.");
    }
    fn workflows(&mut self, ui: &mut egui::Ui) {
        ui.heading("Small steps. Useful routines.");
        ui.label("A local sequence of real actions, with conditional file checks and explicit error handling.");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.workflow_name);
            if ui.button("+ Create workflow").clicked() && !self.workflow_name.is_empty() {
                self.config
                    .workflows
                    .entry(self.workflow_name.clone())
                    .or_default();
            }
        });
        let list: Vec<_> = self
            .all_actions()
            .into_iter()
            .filter(|a| {
                !a.action.starts_with("workflow:")
                    && !a.action.starts_with("menu:")
                    && !a.action.starts_with("profile:")
                    && a.action != "orbit.settings"
            })
            .collect();
        let mut remove = None;
        let mut execute = None;
        for (name, w) in &mut self.config.workflows {
            ui.push_id(name, |ui| {
                ui.collapsing(name, |ui| {
                    let mut delete = None;
                    let mut swap = None;
                    let len = w.steps.len();
                    for (i, s) in w.steps.iter_mut().enumerate() {
                        ui.push_id(i, |ui| {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{:02}", i + 1)).strong());
                                    egui::ComboBox::from_id_salt("step")
                                        .selected_text(&s.action)
                                        .width(260.)
                                        .show_ui(ui, |ui| {
                                            for a in &list {
                                                ui.selectable_value(
                                                    &mut s.action,
                                                    a.action.clone(),
                                                    &a.label,
                                                );
                                            }
                                        });
                                    if i > 0 && ui.small_button("↑").clicked() {
                                        swap = Some((i, i - 1));
                                    }
                                    if i + 1 < len && ui.small_button("↓").clicked() {
                                        swap = Some((i, i + 1));
                                    }
                                    if ui.small_button("×").clicked() {
                                        delete = Some(i);
                                    }
                                });
                                edit_params(ui, &mut s.params, &s.action);
                                ui.horizontal_wrapped(|ui| {
                                    ui.checkbox(&mut s.use_outputs, "Next step uses output files");
                                    ui.checkbox(&mut s.only_if_files_exist, "Only if files exist");
                                    ui.checkbox(&mut s.continue_on_error, "Continue on failure");
                                });
                            });
                        });
                    }
                    if let Some(i) = delete {
                        w.steps.remove(i);
                    }
                    if let Some((a, b)) = swap {
                        w.steps.swap(a, b);
                    }
                    if w.steps.len() < 64 && ui.button("+ Add step").clicked() {
                        w.steps.push(Step {
                            action: "file.duplicate".into(),
                            params: Params::new(),
                            continue_on_error: false,
                            use_outputs: true,
                            only_if_files_exist: false,
                        });
                    }
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                !w.steps.is_empty(),
                                egui::Button::new("Run with current selection…"),
                            )
                            .clicked()
                        {
                            execute = Some(name.clone());
                        }
                        if ui.button("Delete workflow").clicked() {
                            remove = Some(name.clone());
                        }
                    });
                });
            });
        }
        if let Some(n) = remove {
            self.config.workflows.remove(&n);
        }
        if let Some(n) = execute {
            self.invoke(
                Sector::new(&n, "↳", &format!("workflow:{n}")),
                false,
                ui.ctx(),
            );
        }
    }
    fn portability(&mut self, ui: &mut egui::Ui) {
        ui.heading("Keep your setup with you.");
        ui.label("Versioned JSON. Import previews profiles and disables every custom command until explicitly trusted.");
        ui.add_space(20.);
        ui.horizontal(|ui| {
            ui.label("Export path");
            ui.text_edit_singleline(&mut self.export_path);
        });
        if ui.button("Export configuration").clicked() {
            let p = PathBuf::from(&self.export_path);
            if p.exists() {
                self.status =
                    "Export path already exists. Choose a new name to preserve it.".into();
            } else {
                self.message(self.config.save(&p).map(|_| "Exported configuration"));
            }
        }
        if ui.button("Choose configuration to import…").clicked()
            && let Some(p) = rfd::FileDialog::new()
                .add_filter("Orbit configuration", &["json"])
                .pick_file()
        {
            match Config::import(&p) {
                Ok(c) => {
                    self.import_preview = Some(c);
                    self.status = "Review import below".into();
                }
                Err(e) => self.message(Err::<String, _>(e)),
            }
        }
        if let Some(c) = self.import_preview.clone() {
            ui.separator();
            ui.label(format!(
                "Import: {} profiles, {} commands (disabled), {} workflows",
                c.profiles.len(),
                c.commands.len(),
                c.workflows.len()
            ));
            for p in &c.profiles {
                ui.label(format!(
                    "{} · {:?} · {} sectors",
                    p.name,
                    p.mode,
                    p.sectors.len()
                ));
            }
            ui.horizontal(|ui| {
                if ui.button("Apply preview to editor").clicked() {
                    self.history.record(&self.config);
                    self.config = c;
                    self.selected = 0;
                    self.menu.clear();
                    self.import_preview = None;
                    self.status = "Imported to editor. Save to persist.".into();
                }
                if ui.button("Cancel import").clicked() {
                    self.import_preview = None;
                }
            });
        }
        ui.add_space(25.);
        if ui.button("Restore last saved backup into editor").clicked() {
            let p = self.path.with_extension("backup.json");
            match Config::import(&p) {
                Ok(c) => {
                    self.history.record(&self.config);
                    self.config = c;
                    self.selected = 0;
                    self.status = "Backup restored in editor; save to persist".into();
                }
                Err(e) => self.message(Err::<String, _>(e)),
            }
        }
        if ui
            .button("Reset editor to defaults (undo available)")
            .clicked()
        {
            self.history.record(&self.config);
            self.config = Config::default();
            self.selected = 0;
            self.menu.clear();
        }
        ui.label(
            RichText::new(format!("Settings: {}", self.path.display()))
                .small()
                .weak(),
        );
    }
    fn diagnostics(&mut self, ui: &mut egui::Ui) {
        ui.heading("Local. On demand. In your control.");
        ui.label("Orbit 0.1.0-alpha.1 · MIT · Native Rust desktop");
        ui.add_space(15.);
        ui.label("No telemetry, account, automatic clipboard reading, or background service.");
        ui.checkbox(
            &mut self.config.history,
            "Remember recent action IDs locally (no parameters or filenames)",
        );
        if ui.button("Clear action history").clicked() {
            self.config.recent.clear();
        }
        ui.separator();
        ui.heading("Invocation");
        ui.label("Explorer: use the optional per-user installer task. On Windows 11, the classic context-menu entry may be under ‘Show more options’.");
        ui.label("Keyboard: assign a Windows shortcut hotkey, or explicitly run `orbit helper`. The optional helper defaults to Ctrl+Alt+Space; Ctrl+Alt+End exits. No helper is started by the installer.");
        ui.separator();
        ui.heading("Current context");
        ui.label(format!(
            "{} selected paths · {:?}",
            self.context.files.len(),
            self.context.kind()
        ));
        ui.label(format!(
            "{} registered built-ins · {} commands · {} workflows",
            actions::registry().len(),
            self.config.commands.len(),
            self.config.workflows.len()
        ));
        ui.separator();
        ui.heading("Known alpha limitations");
        ui.label("Office/PDF/XLSX engines, multi-ring menus, marking gestures, automatic Explorer selection capture, arbitrary workflow branches, and full Windows accessibility/performance verification are not implemented. Supply paths through Explorer invocation, CLI, + Files, or drag and drop. See docs/validation.md for the complete status.");
        if ui.button("Validate current configuration").clicked() {
            self.message(self.config.validate().map(|_| "Configuration is valid"));
        }
    }
    fn studio(&mut self, ui: &mut egui::Ui, accent: Color32, fg: Color32) {
        ui.horizontal(|ui| {
            for (i, name) in [
                "Menu editor",
                "Profiles",
                "Appearance",
                "Commands",
                "Workflows",
                "Import / export",
                "Privacy / about",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *name);
            }
        });
        ui.add_space(20.);
        egui::ScrollArea::vertical()
            .id_salt("studio")
            .show(ui, |ui| match self.tab {
                0 => self.editor(ui, accent, fg),
                1 => self.profiles(ui),
                2 => self.appearance(ui),
                3 => self.commands(ui),
                4 => self.workflows(ui),
                5 => self.portability(ui),
                _ => self.diagnostics(ui),
            });
    }
    fn context_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("+ Files").clicked()
                && let Some(paths) = rfd::FileDialog::new().pick_files()
            {
                self.context.files = paths;
            }
            if ui.button("+ Folder").clicked()
                && let Some(path) = rfd::FileDialog::new().pick_folder()
            {
                self.context.files = vec![path];
            }
            ui.label(RichText::new(format!("{} selected", self.context.files.len())).weak());
            if !self.context.files.is_empty() && ui.small_button("Clear").clicked() {
                self.context.files.clear();
            }
        });
        if !self.context.files.is_empty() {
            ui.collapsing("Selected paths", |ui| {
                for p in &self.context.files {
                    ui.label(p.to_string_lossy());
                }
            });
        }
        ui.collapsing("Text input", |ui| {
            if ui.button("Read clipboard explicitly").clicked() {
                match orbit_platform::read_clipboard() {
                    Ok(s) => self.context.text = s,
                    Err(e) => self.message(Err::<String, _>(e)),
                }
            }
            ui.add(
                egui::TextEdit::multiline(&mut self.context.text)
                    .hint_text("Paste text for text actions or {clipboard} substitution")
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        });
    }
    fn confirmation(&mut self, ctx: &egui::Context) {
        if let Some(sector) = self.pending.clone() {
            let mut accept = false;
            let mut dismiss = false;
            egui::Window::new("Review before running").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER,[0.,0.]).show(ctx,|ui|{
                ui.heading(&sector.label);ui.label(&sector.action);ui.label(format!("{} selected path(s)",self.context.files.len()));egui::ScrollArea::vertical().max_height(180.).show(ui,|ui|{for p in &self.context.files{ui.label(p.to_string_lossy());}});
                for (k,v) in &sector.params{ui.label(format!("{k}: {v}"));}
                if let Some(name)=sector.action.strip_prefix("command:")&& let Some(c)=self.config.commands.get(name){ui.colored_label(Color32::from_rgb(226,183,104),"Runs with your user permissions. This is not a sandbox.");ui.label(format!("Program: {}",c.program.display()));match c.expand(&self.context){Ok(args)=>for arg in args{ui.label(format!("Argument: {arg}"));},Err(e)=>{ui.label(e.to_string());}}if !c.trusted{ui.label("Disabled: trust it in Commands settings before running.");}}
                if let Some(name)=sector.action.strip_prefix("workflow:")&& let Some(w)=self.config.workflows.get(name){ui.label("This confirmation authorizes the following sequence, including any destructive steps:");for (i,s) in w.steps.iter().enumerate(){ui.label(format!("{}. {} {:?}",i+1,s.action,s.params));}}
                ui.horizontal(|ui|{accept=ui.button("Confirm and run").clicked();dismiss=ui.button("Cancel").clicked();});
            });
            if dismiss {
                self.pending = None;
            }
            if accept {
                self.pending = None;
                self.invoke(sector, true, ctx);
            }
        }
    }
}
impl eframe::App for Orbit {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0., 0., 0., 0.]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        let (bg, fg, accent) = self.theme(ctx);
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect::<Vec<_>>()
        });
        if !dropped.is_empty() {
            self.context.files = dropped;
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.job.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if let Some(j) = &self.job {
                j.cancel.cancel();
            }
            self.status = "Cancelling operation before exit…".into();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.pending.is_some() {
                self.pending = None;
            } else if !self.menu.is_empty() {
                self.menu.pop();
            } else {
                self.close(ctx);
            }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save();
        }
        if self.settings && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) {
            self.history.undo(&mut self.config);
        }
        if let Some(start) = self.closing {
            let duration = if self.config.reduced_motion { 0. } else { 0.1 };
            if start.elapsed().as_secs_f32() >= duration {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint();
            }
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .corner_radius(18)
                    .inner_margin(20)
                    .stroke(Stroke::new(1., accent.gamma_multiply(0.18))),
            )
            .show(ctx, |ui| {
                if let Some(start) = self.closing {
                    ui.set_opacity((1. - start.elapsed().as_secs_f32() / 0.1).max(0.));
                }
                self.header(ui, ctx, accent);
                if self.settings {
                    self.studio(ui, accent, fg);
                } else {
                    ui.horizontal(|ui| {
                        self.profile_picker(ui);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let m = &mut self.config.profiles[self.config.active].mode;
                            for mode in [Mode::Compact, Mode::Palette, Mode::Dock, Mode::Radial] {
                                ui.selectable_value(m, mode, format!("{mode:?}"));
                            }
                        });
                    });
                    let mode = self.config.profiles[self.config.active].mode;
                    egui::ScrollArea::vertical()
                        .id_salt("menu-body")
                        .max_height(ui.available_height() - 95.)
                        .show(ui, |ui| {
                            self.launcher(ui, mode, accent, fg);
                            self.context_bar(ui);
                        });
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let color = if self.error {
                        Color32::from_rgb(243, 151, 139)
                    } else {
                        fg.gamma_multiply(0.65)
                    };
                    ui.label(RichText::new(&self.status).color(color).size(12.));
                    if let Some(job) = &self.job {
                        if job.progress.1 > 0 {
                            ui.label(format!("{}/{}", job.progress.0, job.progress.1));
                        }
                        if ui.button("Cancel operation").clicked() {
                            job.cancel.cancel();
                        }
                    }
                });
                if let Some(out) = self.result.clone() {
                    if let Some(text) = out.clipboard {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Text result · {} characters",
                                    text.chars().count()
                                ))
                                .small(),
                            );
                            if ui.button("Copy result").clicked() {
                                ctx.copy_text(text.clone());
                                self.status = "Copied result".into();
                            }
                        });
                        ui.collapsing("Show text result (may contain sensitive data)", |ui| {
                            let mut t = text;
                            ui.add(
                                egui::TextEdit::multiline(&mut t)
                                    .desired_rows(3)
                                    .interactive(false),
                            );
                        });
                    }
                    if !out.outputs.is_empty() {
                        ui.collapsing(format!("{} output file(s)", out.outputs.len()), |ui| {
                            for path in &out.outputs {
                                ui.label(path.to_string_lossy());
                            }
                            if ui.button("Use outputs as selection").clicked() {
                                self.context.files = out.outputs.clone();
                            }
                        });
                    }
                    if !out.failures.is_empty() {
                        ui.collapsing(format!("{} failure(s)", out.failures.len()), |ui| {
                            for failure in out.failures {
                                ui.label(failure);
                            }
                        });
                    }
                }
            });
        self.confirmation(ctx);
    }
}
fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    } else {
        s.into()
    }
}
fn edit_params(ui: &mut egui::Ui, params: &mut Params, action: &str) {
    let fields: &[&str] = match action {
        "image.resize" => &["width", "height"],
        "image.jpeg" => &["quality"],
        "file.copy" | "file.create" | "file.mkdir" => &["destination"],
        "file.rename" => &["name"],
        "launch.url" => &["url"],
        "launch.app" => &["program"],
        _ => &[],
    };
    for field in fields {
        ui.horizontal(|ui| {
            ui.label(*field);
            ui.text_edit_singleline(params.entry((*field).into()).or_default());
        });
    }
}
fn edit_map(ui: &mut egui::Ui, map: &mut std::collections::BTreeMap<String, String>) {
    let mut replace = None;
    let mut remove = None;
    for (key, value) in map.iter_mut() {
        ui.horizontal(|ui| {
            let mut name = key.clone();
            if ui.text_edit_singleline(&mut name).changed() {
                replace = Some((key.clone(), name));
            }
            ui.text_edit_singleline(value);
            if ui.small_button("×").clicked() {
                remove = Some(key.clone());
            }
        });
    }
    if let Some((old, new)) = replace
        && !new.is_empty()
        && let Some(v) = map.remove(&old)
    {
        map.insert(new, v);
    }
    if let Some(key) = remove {
        map.remove(&key);
    }
    if ui.small_button("+ Environment variable").clicked() {
        map.entry("ENV_NAME".into()).or_default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> Orbit {
        Orbit::state(
            Config::default(),
            "/tmp/orbit-tests/settings.json".into(),
            Context::default(),
            orbit_platform::Native::default(),
            false,
            None,
        )
    }
    fn input() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1180., 800.),
            )),
            ..Default::default()
        }
    }
    #[test]
    fn every_layout_and_studio_tab_produces_geometry() {
        let ctx = egui::Context::default();
        let mut app = app();
        app.config.reduced_motion = true;
        for mode in [Mode::Radial, Mode::Dock, Mode::Palette, Mode::Compact] {
            let output = ctx.run(input(), |ctx| {
                let (_, fg, accent) = app.theme(ctx);
                egui::CentralPanel::default().show(ctx, |ui| app.launcher(ui, mode, accent, fg));
            });
            assert!(!output.shapes.is_empty(), "{mode:?}");
        }
        for tab in 0..7 {
            app.tab = tab;
            let output = ctx.run(input(), |ctx| {
                let (_, fg, accent) = app.theme(ctx);
                egui::CentralPanel::default().show(ctx, |ui| app.studio(ui, accent, fg));
            });
            assert!(!output.shapes.is_empty(), "Tab {tab}");
        }
    }
    #[test]
    fn editor_assignment_reordering_and_undo_change_real_configuration() {
        let mut app = app();
        let original = app.config.clone();
        app.assign(0, "text.uuid");
        assert_eq!(app.config.profiles[0].sectors[0].action, "text.uuid");
        app.assign(1, "sector:0");
        assert_eq!(app.config.profiles[0].sectors[1].action, "text.uuid");
        app.history.undo(&mut app.config);
        assert_eq!(app.config.profiles[0].sectors[0].action, "text.uuid");
        app.history.undo(&mut app.config);
        assert_eq!(app.config, original);
    }
    #[test]
    fn keyboard_navigation_and_activation_use_the_dispatcher() {
        let ctx = egui::Context::default();
        let mut app = app();
        let mut i = input();
        i.events.push(egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        });
        let _ = ctx.run(i, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                app.launcher(ui, Mode::Radial, Color32::LIGHT_BLUE, Color32::WHITE)
            });
        });
        assert_eq!(app.keyboard, 1);
        app.invoke(Sector::new("UUID", "#", "text.uuid"), false, &ctx);
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.job.is_some() && Instant::now() < deadline {
            app.poll(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(app.job.is_none());
        assert_eq!(app.result.unwrap().clipboard.unwrap().len(), 36);
    }
    #[test]
    fn themes_reduced_motion_confirmation_and_menu_lifecycle() {
        let ctx = egui::Context::default();
        let mut app = app();
        for theme in THEMES {
            app.config.theme = theme.into();
            let (bg, fg, _) = app.theme(&ctx);
            assert_ne!(bg, fg);
        }
        app.invoke(Sector::new("Delete", "X", "file.delete"), false, &ctx);
        assert!(app.pending.is_some());
        assert!(app.job.is_none());
        app.config.reduced_motion = true;
        app.pending = None;
        app.close(&ctx);
        assert!(app.closing.is_some());
        app.config
            .menus
            .insert("Child".into(), vec![Sector::new("UUID", "#", "text.uuid")]);
        app.invoke(Sector::new("Child", "+", "menu:Child"), false, &ctx);
        assert_eq!(app.sectors()[0].action, "text.uuid");
    }
}

fn drag_button(
    ui: &mut egui::Ui,
    label: &str,
    size: [f32; 2],
    payload: String,
    selected: bool,
) -> egui::Response {
    let response = ui.add_sized(
        size,
        egui::Button::new(label)
            .selected(selected)
            .sense(Sense::click_and_drag()),
    );
    response.dnd_set_drag_payload(payload);
    response
}

#[cfg(test)]
mod pointer_tests {
    use super::*;
    #[test]
    fn draggable_actions_still_accept_clicks() {
        let ctx = egui::Context::default();
        let mut clicked = false;
        // Separate frames emulate press/release; this catches overlapping drag-only widgets stealing clicks.
        for pressed in [None, Some(true), Some(false)] {
            let pos = egui::pos2(40., 25.);
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(400., 200.),
                )),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::default(),
                });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    clicked |=
                        drag_button(ui, "UUID", [200., 35.], "text.uuid".into(), false).clicked();
                });
            });
        }
        assert!(clicked, "Drag-enabled action must remain clickable");
    }
}
