use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Vec2};
use makudon_shuttle::{
    archive::{self, DirectoryPlan, Inventory, Kind, Output},
    state::{self, Settings, Store, Theme},
};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};
use std::thread::JoinHandle;

#[derive(Clone, Copy, PartialEq, Hash)]
enum Page {
    Files,
    Records,
    Settings,
}

const TRANSITION_MS: f64 = 240.0;

fn transition_start(ctx: &egui::Context) -> f64 {
    #[cfg(windows)]
    if !crate::window::animations_enabled() {
        return -1.0;
    }
    ctx.input(|i| i.time)
}

fn transition_progress(ctx: &egui::Context, started: f64) -> f32 {
    let elapsed = ctx.input(|i| i.time) - started;
    let progress = (elapsed * 1000.0 / TRANSITION_MS).clamp(0.0, 1.0) as f32;
    if progress < 1.0 {
        ctx.request_repaint();
    }
    progress
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
struct PageFrame {
    page: Page,
    opacity: f32,
    row: f32,
}

struct Navigation {
    target: Page,
    from: PageFrame,
    started: f64,
}

impl Navigation {
    fn new(page: Page) -> Self {
        Self {
            target: page,
            from: PageFrame {
                page,
                opacity: 1.0,
                row: page as u8 as f32,
            },
            started: -1.0,
        }
    }

    fn select(&mut self, page: Page, ctx: &egui::Context) {
        if self.target != page {
            self.from = self.frame(ctx);
            self.target = page;
            self.started = transition_start(ctx);
        }
    }

    fn frame(&self, ctx: &egui::Context) -> PageFrame {
        const FADE_OUT_END: f32 = 90.0 / TRANSITION_MS as f32;
        let t = transition_progress(ctx, self.started);
        let row = egui::lerp(self.from.row..=self.target as u8 as f32, smoothstep(t));
        // Fade through the page background so text and controls from two pages never overlap.
        let (page, opacity) = if self.from.page == self.target {
            (
                self.target,
                egui::lerp(self.from.opacity..=1.0, smoothstep(t)),
            )
        } else if t < FADE_OUT_END {
            (
                self.from.page,
                self.from.opacity * (1.0 - smoothstep(t / FADE_OUT_END)),
            )
        } else {
            (
                self.target,
                smoothstep((t - FADE_OUT_END) / (1.0 - FADE_OUT_END)),
            )
        };
        PageFrame { page, opacity, row }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    surface: Color32,
    fg: Color32,
    muted: Color32,
    line: Color32,
    selected: Color32,
    error: Color32,
}
impl Palette {
    fn of(theme: Theme, dark: bool) -> Self {
        let colors = match theme {
            Theme::Cream => [0xF3E9DA, 0xFFF9F0, 0x39312A, 0x74675B, 0xD8C5AE, 0xE9D7C0],
            Theme::Mist => [0xE3EDF1, 0xF7FCFD, 0x29373D, 0x5C7078, 0xC0D4DC, 0xCADDE5],
            Theme::Sage => [0xE5ECE0, 0xF9FCF5, 0x303B2D, 0x60705B, 0xC3D3BC, 0xCFDEC8],
            Theme::Ink => [0x1E201F, 0x272A28, 0xE0E3DD, 0xA4ADA3, 0x3B423C, 0x303731],
            Theme::System if dark => return Self::of(Theme::Ink, false),
            _ => [0xF7F7F5, 0xFFFFFF, 0x272827, 0x686B67, 0xE3E4DF, 0xEEEFEA],
        };
        let c = colors.map(|v| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8));
        Self {
            bg: c[0],
            surface: c[1],
            fg: c[2],
            muted: c[3],
            line: c[4],
            selected: c[5],
            error: if c[0].r() < 80 {
                Color32::from_rgb(241, 173, 165)
            } else {
                Color32::from_rgb(164, 56, 56)
            },
        }
    }
    fn mix(self, to: Self, t: f32) -> Self {
        let c = |a: Color32, b: Color32| {
            Color32::from_rgb(
                egui::lerp((a.r() as f32)..=(b.r() as f32), t) as u8,
                egui::lerp((a.g() as f32)..=(b.g() as f32), t) as u8,
                egui::lerp((a.b() as f32)..=(b.b() as f32), t) as u8,
            )
        };
        Self {
            bg: c(self.bg, to.bg),
            surface: c(self.surface, to.surface),
            fg: c(self.fg, to.fg),
            muted: c(self.muted, to.muted),
            line: c(self.line, to.line),
            selected: c(self.selected, to.selected),
            error: c(self.error, to.error),
        }
    }
}
fn icon(name: &str, color: Color32, size: f32) -> egui::Image<'static> {
    let svg = match name {
        "folder" => include_str!("../assets/ui/folder.svg"),
        "open" => include_str!("../assets/ui/folder-open.svg"),
        "pack" => include_str!("../assets/ui/folder-plus.svg"),
        "settings" => include_str!("../assets/ui/settings.svg"),
        "image" => include_str!("../assets/ui/image.svg"),
        "check" => include_str!("../assets/ui/check.svg"),
        "close" => include_str!("../assets/ui/close.svg"),
        #[cfg(windows)]
        "minimize" => include_str!("../assets/ui/window/minus.svg"),
        #[cfg(windows)]
        "maximize" => include_str!("../assets/ui/window/square.svg"),
        #[cfg(windows)]
        "restore" => include_str!("../assets/ui/window/copy.svg"),
        _ => include_str!("../assets/ui/file-text.svg"),
    };
    let hex = format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
    egui::Image::from_bytes(
        format!("bytes://{name}-{hex}.svg"),
        svg.replace("currentColor", &hex).into_bytes(),
    )
    .fit_to_exact_size(Vec2::splat(size))
}
fn brand(color: Color32, width: f32) -> egui::Image<'static> {
    let hex = format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
    egui::Image::from_bytes(
        format!("bytes://brand-{hex}.svg"),
        include_str!("../assets/brand/makudon-shuttle-lockup.svg")
            .replace("currentColor", &hex)
            .into_bytes(),
    )
    .fit_to_exact_size(Vec2::new(width, width * 56.0 / 565.748))
    .alt_text("Makudon Shuttle")
}
fn button(ui: &mut egui::Ui, p: Palette, name: &str, label: &str, primary: bool) -> bool {
    let fg = if primary { p.bg } else { p.fg };
    ui.add(
        egui::Button::image_and_text(icon(name, fg, 19.0), RichText::new(label).color(fg))
            .fill(if primary { p.fg } else { p.surface })
            .stroke(egui::Stroke::new(1.0, if primary { p.fg } else { p.line }))
            .corner_radius(22)
            .min_size(Vec2::new(0.0, 40.0)),
    )
    .clicked()
}
fn card(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .corner_radius(18)
        .inner_margin(18)
}

fn theme_sample(painter: &egui::Painter, rect: egui::Rect, theme: Theme) {
    if theme == Theme::System {
        let (light, dark) = rect.split_left_right_at_fraction(0.5);
        for (half, palette, radius) in [
            (
                light,
                Palette::of(Theme::Paper, false),
                egui::CornerRadius {
                    nw: 9,
                    sw: 9,
                    ..Default::default()
                },
            ),
            (
                dark,
                Palette::of(Theme::Ink, false),
                egui::CornerRadius {
                    ne: 9,
                    se: 9,
                    ..Default::default()
                },
            ),
        ] {
            painter.rect_filled(half, radius, palette.bg);
            let surface = half.shrink(8.0);
            painter.rect_filled(surface, 6, palette.surface);
            let inner = surface.shrink(6.0);
            let line = egui::Rect::from_min_size(inner.min, Vec2::new(inner.width() * 0.65, 4.0));
            painter.rect_filled(line, 2, palette.fg);
        }
    } else {
        let palette = Palette::of(theme, false);
        painter.rect_filled(rect, 9, palette.bg);
        let surface = rect.shrink(8.0);
        painter.rect_filled(surface, 6, palette.surface);
        let inner = surface.shrink(7.0);
        let title = egui::Rect::from_min_size(inner.min, Vec2::new(inner.width().min(46.0), 4.0));
        let line = egui::Rect::from_min_size(
            inner.min + Vec2::new(0.0, 8.0),
            Vec2::new(inner.width() * 0.8, 3.0),
        );
        painter.rect_filled(title, 2, palette.fg);
        painter.rect_filled(line, 2, palette.selected);
    }
}

fn theme_option(ui: &mut egui::Ui, p: Palette, theme: Theme, selected: bool) -> egui::Response {
    let size = Vec2::new(ui.available_width(), 96.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            theme.label(),
        )
    });
    let outline = if selected {
        (2.0, p.fg)
    } else if response.hovered() || response.has_focus() {
        (1.5, p.muted)
    } else {
        (1.0, p.line)
    };
    let painter = ui.painter();
    let fill = if response.is_pointer_button_down_on() {
        p.selected
    } else {
        p.surface
    };
    painter.rect(rect, 16, fill, outline, egui::StrokeKind::Inside);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(3.0),
            19,
            (1.0, p.muted),
            egui::StrokeKind::Inside,
        );
    }
    let preview = rect.shrink(8.0);
    theme_sample(
        painter,
        egui::Rect::from_min_size(preview.min, Vec2::new(preview.width(), 48.0)),
        theme,
    );
    let label_y = rect.bottom() - 21.0;
    painter.text(
        egui::pos2(rect.left() + 11.0, label_y),
        egui::Align2::LEFT_CENTER,
        theme.label(),
        egui::TextStyle::Button.resolve(ui.style()),
        p.fg,
    );
    if selected {
        let center = egui::pos2(rect.right() - 19.0, label_y);
        icon("check", p.fg, 18.0)
            .paint_at(ui, egui::Rect::from_center_size(center, Vec2::splat(18.0)));
    }
    response
}

fn theme_picker(ui: &mut egui::Ui, p: Palette, current: Theme) -> Option<Theme> {
    const GAP: f32 = 10.0;
    const MIN_WIDTH: f32 = 112.0;
    let columns = [6, 3, 2]
        .into_iter()
        .find(|&n| (MIN_WIDTH + GAP) * n as f32 <= ui.available_width() + GAP)
        .unwrap_or(1);
    let mut choice = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        for row in Theme::ALL.chunks(columns) {
            ui.columns(columns, |cells| {
                for (cell, &theme) in cells.iter_mut().zip(row) {
                    if theme_option(cell, p, theme, theme == current).clicked() && theme != current
                    {
                        choice = Some(theme);
                    }
                }
            });
        }
    });
    choice
}

fn size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MiB", n as f64 / 1_048_576.0)
    } else if n >= 1024 {
        format!("{:.1} KiB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}
fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
fn display_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
    }
}

enum Done {
    Inspected(Inventory),
    Scanned(DirectoryPlan),
    Written(Output, &'static str),
    Preview(String),
}
struct Job {
    label: &'static str,
    cancel: Arc<AtomicBool>,
    current: Arc<AtomicUsize>,
    total: Arc<AtomicUsize>,
    rx: mpsc::Receiver<anyhow::Result<Done>>,
    handle: JoinHandle<()>,
}
struct Saver {
    tx: Option<mpsc::Sender<Settings>>,
    errors: mpsc::Receiver<String>,
    handle: Option<JoinHandle<()>>,
}
impl Drop for Saver {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
pub struct Shuttle {
    #[cfg(windows)]
    window: crate::window::Window,
    store: Arc<Store>,
    settings: Settings,
    saver: Saver,
    navigation: Navigation,
    inventory: Option<Inventory>,
    plan: Option<DirectoryPlan>,
    selected: Option<String>,
    preview: String,
    search: String,
    job: Option<Job>,
    message: Option<(bool, String)>,
    confirm: Option<&'static str>,
    close_after: bool,
    output: Option<PathBuf>,
    about: bool,
    license_page: usize,
    palette: Palette,
    from: Palette,
    target: Theme,
    system_dark: bool,
    transition: f64,
}
impl Shuttle {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        store: Store,
        settings: Settings,
        warning: Option<String>,
    ) -> anyhow::Result<Self> {
        #[cfg(windows)]
        let window = crate::window::Window::attach(cc)?;
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut fonts = egui::FontDefinitions::default();
        for (name, bytes) in [
            (
                "medium",
                include_bytes!("../assets/fonts/noto-sans-sc-medium.ttf.zlib").as_slice(),
            ),
            (
                "regular",
                include_bytes!("../assets/fonts/noto-sans-sc-regular.ttf.zlib").as_slice(),
            ),
        ] {
            let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(bytes)
                .map_err(|e| anyhow::anyhow!("无法载入字体：{e:?}"))?;
            fonts
                .font_data
                .insert(name.into(), Arc::new(egui::FontData::from_owned(bytes)));
        }
        let fallbacks = fonts.families[&FontFamily::Proportional].clone();
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "medium".into());
        fonts.families.insert(
            FontFamily::Name("body".into()),
            std::iter::once("regular".into()).chain(fallbacks).collect(),
        );
        cc.egui_ctx.set_fonts(fonts);
        let store = Arc::new(store);
        let copy = store.clone();
        let (tx, rx) = mpsc::channel::<Settings>();
        let (errtx, errors) = mpsc::channel();
        let ctx = cc.egui_ctx.clone();
        let handle = std::thread::spawn(move || {
            while let Ok(mut settings) = rx.recv() {
                while let Ok(next) = rx.try_recv() {
                    settings = next;
                }
                if let Err(e) = copy.save(&settings) {
                    let _ = errtx.send(format!("{e:#}"));
                    ctx.request_repaint();
                }
            }
        });
        let dark = cc.egui_ctx.system_theme() == Some(egui::Theme::Dark);
        let palette = Palette::of(settings.theme, dark);
        let mut app = Self {
            #[cfg(windows)]
            window,
            store,
            target: settings.theme,
            system_dark: dark,
            settings,
            saver: Saver {
                tx: Some(tx),
                errors,
                handle: Some(handle),
            },
            navigation: Navigation::new(Page::Files),
            inventory: None,
            plan: None,
            selected: None,
            preview: String::new(),
            search: String::new(),
            job: None,
            message: warning.map(|s| (true, s)),
            confirm: None,
            close_after: false,
            output: None,
            about: false,
            license_page: 0,
            palette,
            from: palette,
            transition: -1.0,
        };
        if let Some(path) = std::env::args_os().nth(1) {
            app.open(PathBuf::from(path), &cc.egui_ctx);
        }
        Ok(app)
    }
    fn save(&self) {
        if let Some(tx) = &self.saver.tx {
            let _ = tx.send(self.settings.clone());
        }
    }
    fn fail(&mut self, error: impl std::fmt::Display) {
        let text = error.to_string();
        let message: String = text.chars().take(1500).collect();
        self.message = Some((
            true,
            if text.chars().count() > 1500 {
                format!("{message}…（过长内容已截取）")
            } else {
                message
            },
        ));
    }
    fn start(
        &mut self,
        label: &'static str,
        ctx: &egui::Context,
        run: impl FnOnce(&AtomicBool, &dyn Fn(usize, usize)) -> anyhow::Result<Done> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let current = Arc::new(AtomicUsize::new(0));
        let total = Arc::new(AtomicUsize::new(0));
        let (c, a, b) = (cancel.clone(), current.clone(), total.clone());
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let result = run(&c, &|n, t| {
                a.store(n, Ordering::Relaxed);
                b.store(t, Ordering::Relaxed);
                ctx.request_repaint();
            });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        self.message = None;
        self.job = Some(Job {
            label,
            cancel,
            current,
            total,
            rx,
            handle,
        });
    }
    fn open(&mut self, path: PathBuf, ctx: &egui::Context) {
        if self.job.is_some() {
            return;
        }
        if path.is_dir() {
            self.scan(path, ctx);
            return;
        }
        self.start("正在检查 ZIP", ctx, move |c, p| {
            Ok(Done::Inspected(archive::inspect(&path, c, p)?))
        });
    }
    fn scan(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.start("正在扫描文稿目录", ctx, move |c, p| {
            Ok(Done::Scanned(archive::scan_directory(&path, c, p)?))
        });
    }
    fn choose_zip(&mut self, ctx: &egui::Context) {
        let mut picker = rfd::FileDialog::new()
            .set_title("打开 Makudon ZIP")
            .add_filter("ZIP 文稿库", &["zip"]);
        if let Some(w) = &self.settings.work {
            picker = picker.set_directory(w);
        }
        if let Some(path) = picker.pick_file() {
            self.open(path, ctx);
        }
    }
    fn choose_folder(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("选择要打包的文稿目录")
            .pick_folder()
        {
            self.scan(path, ctx);
        }
    }
    fn choose_work(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("选择工作目录")
            .pick_folder()
        {
            match state::validate_work(&path, &self.store.root) {
                Ok(path) => {
                    self.settings.work = Some(path);
                    self.save();
                }
                Err(e) => self.fail(e),
            }
        }
    }
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(error) = self.saver.errors.try_recv() {
            self.fail(format!("配置保存失败：{error}"));
        }
        let result = self.job.as_ref().and_then(|j| match j.rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err(anyhow::anyhow!("操作意外终止，请重新尝试")))
            }
            Err(_) => None,
        });
        if let Some(result) = result {
            if let Some(job) = self.job.take() {
                let _ = job.handle.join();
            }
            match result {
                Ok(Done::Inspected(inv)) => {
                    state::remember(&mut self.settings, &inv.source);
                    state::record(&mut self.settings, "检查 ZIP", &inv.source, &inv.sha256);
                    self.save();
                    self.inventory = Some(inv);
                    self.plan = None;
                    self.selected = None;
                    self.preview.clear();
                    self.search.clear();
                    self.navigation.select(Page::Files, ctx);
                    self.output = None;
                }
                Ok(Done::Scanned(plan)) => {
                    self.plan = Some(plan);
                    self.inventory = None;
                    self.selected = None;
                    self.preview.clear();
                    self.search.clear();
                    self.navigation.select(Page::Files, ctx);
                    self.output = None;
                }
                Ok(Done::Preview(text)) => self.preview = text,
                Ok(Done::Written(out, action)) => {
                    state::record(&mut self.settings, action, &out.path, &out.sha256);
                    if out.path.is_file() {
                        state::remember(&mut self.settings, &out.path);
                    }
                    self.save();
                    self.message = Some((false, format!("{action}完成 · {} 个条目", out.files)));
                    self.output = Some(out.path);
                }
                Err(e) => {
                    self.preview.clear();
                    self.fail(format!("{e:#}"));
                }
            }
            if self.close_after {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    fn style(&mut self, ctx: &egui::Context) {
        let dark = ctx.system_theme() == Some(egui::Theme::Dark);
        if self.target != self.settings.theme || dark != self.system_dark {
            self.from = self.palette;
            self.target = self.settings.theme;
            self.system_dark = dark;
            self.transition = transition_start(ctx);
        }
        let t = smoothstep(transition_progress(ctx, self.transition));
        self.palette = self.from.mix(Palette::of(self.target, dark), t);
        let p = self.palette;
        let mut style = (*ctx.style()).clone();
        let mut v = if p.bg.r() < 80 {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.panel_fill = p.bg;
        v.window_fill = p.surface;
        v.faint_bg_color = p.selected;
        v.extreme_bg_color = p.surface;
        v.override_text_color = Some(p.fg);
        v.hyperlink_color = p.fg;
        v.text_edit_bg_color = Some(p.surface);
        v.window_corner_radius = 18.into();
        v.window_stroke = egui::Stroke::new(1.0, p.line);
        v.selection.bg_fill = p.selected;
        v.selection.stroke = egui::Stroke::new(1.0, p.fg);
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.noninteractive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.bg_fill = p.surface;
            w.weak_bg_fill = Color32::TRANSPARENT;
            w.fg_stroke.color = p.fg;
            w.bg_stroke = egui::Stroke::new(1.0, p.line);
            w.corner_radius = 18.into();
        }
        v.widgets.hovered.weak_bg_fill = p.selected;
        v.widgets.active.weak_bg_fill = p.selected;
        style.visuals = v;
        style.spacing.item_spacing = Vec2::new(12.0, 12.0);
        style.spacing.button_padding = Vec2::new(16.0, 8.0);
        style.spacing.interact_size.y = 36.0;
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::new(14.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            FontId::new(12.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            FontId::new(22.0, FontFamily::Proportional),
        );
        ctx.set_style(style);
    }
    #[cfg(windows)]
    fn title_bar(&mut self, ctx: &egui::Context) {
        const BUTTON_WIDTH: f32 = 38.0;
        const BUTTON_HEIGHT: f32 = 36.0;
        const GAP: f32 = 4.0;

        let p = self.palette;
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let (toggle_icon, toggle_label) = if maximized {
            ("restore", "还原窗口")
        } else {
            ("maximize", "最大化")
        };
        let bar = egui::TopBottomPanel::top("title_bar")
            .exact_height(54.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::symmetric(16, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    ui.spacing_mut().button_padding = Vec2::new(7.0, 5.0);
                    let row_width = 3.0 * BUTTON_WIDTH + 2.0 * GAP;
                    ui.add_space((ui.available_width() - row_width).max(0.0));
                    let mut controls_left = 0.0;
                    for (name, label, command) in [
                        (
                            "minimize",
                            "最小化",
                            Some(egui::ViewportCommand::Minimized(true)),
                        ),
                        (
                            toggle_icon,
                            toggle_label,
                            Some(egui::ViewportCommand::Maximized(!maximized)),
                        ),
                        ("close", "关闭", None),
                    ] {
                        if name == "close" {
                            let widgets = &mut ui.visuals_mut().widgets;
                            let fill = p.bg.lerp_to_gamma(p.error, 0.16);
                            widgets.hovered.weak_bg_fill = fill;
                            widgets.active.weak_bg_fill = fill;
                            widgets.hovered.fg_stroke.color = p.error;
                            widgets.active.fg_stroke.color = p.error;
                        }
                        let response = ui
                            .add(
                                egui::Button::new(icon(name, Color32::WHITE, 16.0).alt_text(label))
                                    .image_tint_follows_text_color(true)
                                    .frame_when_inactive(false)
                                    .corner_radius(11)
                                    .min_size(Vec2::new(BUTTON_WIDTH, BUTTON_HEIGHT)),
                            )
                            .on_hover_text(label);
                        if name == "minimize" {
                            controls_left = response.rect.left();
                        }
                        if response.clicked() {
                            if let Some(command) = command {
                                ctx.send_viewport_cmd(command);
                            } else if let Err(error) = self.window.request_close() {
                                self.fail(format!("无法关闭窗口：{error}"));
                            }
                        }
                    }
                    controls_left
                })
                .inner
            });
        self.window.layout(
            bar.response.rect.height(),
            bar.response.rect.right() - bar.inner,
            ctx.pixels_per_point(),
            ctx.native_pixels_per_point().unwrap_or(1.0),
        );
    }
    fn sidebar(&mut self, ctx: &egui::Context) -> PageFrame {
        let p = self.palette;
        egui::SidePanel::left("sidebar")
            .exact_width(280.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.bg).inner_margin(20))
            .show(ctx, |ui| {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| ui.add(brand(p.fg, 220.0)));
                ui.add_space(22.0);
                let origin = ui.cursor().min;
                let size = Vec2::new(ui.available_width(), 48.0);
                let selection = ui.painter().add(egui::Shape::Noop);
                for (page, name, label) in [
                    (Page::Files, "folder", "文件"),
                    (Page::Records, "file", "操作记录"),
                    (Page::Settings, "settings", "设置"),
                ] {
                    let response = ui.add(
                        egui::Button::image_and_text(icon(name, p.fg, 21.0), label)
                            .fill(Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE)
                            .min_size(size)
                            .corner_radius(24),
                    );
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            response.rect,
                            24,
                            (1.0, p.muted),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if response.clicked() {
                        self.navigation.select(page, ctx);
                    }
                }
                let frame = self.navigation.frame(ctx);
                let offset = frame.row * (size.y + ui.spacing().item_spacing.y);
                let rect = egui::Rect::from_min_size(origin + Vec2::new(0.0, offset), size);
                ui.painter()
                    .set(selection, egui::Shape::rect_filled(rect, 24, p.selected));
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label(
                        RichText::new("0.1.0 · 离线验证版")
                            .size(12.0)
                            .color(p.muted),
                    );
                    ui.label(RichText::new("让文稿，自由往返。").color(p.muted));
                });
                frame
            })
            .inner
    }
    fn files(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let busy = self.job.is_some();
        ui.horizontal(|ui| {
            ui.heading("文件");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if button(ui, p, "pack", "打包目录", false) {
                        self.choose_folder(ctx);
                    }
                    if button(ui, p, "open", "打开 ZIP", true) {
                        self.choose_zip(ctx);
                    }
                });
            });
        });
        ui.add_space(8.0);
        card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(icon("folder", p.muted, 20.0));
                ui.vertical(|ui| {
                    ui.label("工作目录");
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.settings.work.as_ref().map_or_else(
                                || "选择 ZIP 与解压文稿的保存位置".into(),
                                |w| display_path(w),
                            ))
                            .size(12.0)
                            .color(p.muted),
                        )
                        .truncate(),
                    )
                    .on_hover_text(
                        self.settings
                            .work
                            .as_ref()
                            .map_or(String::new(), |w| display_path(w)),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!busy, egui::Button::new("选择目录"))
                        .clicked()
                    {
                        self.choose_work();
                    }
                });
            });
        });
        ui.add_space(8.0);
        if self.inventory.is_none() && self.plan.is_none() {
            card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.add(icon("folder", p.muted, 48.0));
                    ui.add_space(12.0);
                    ui.label(RichText::new("文稿的下一站").size(20.0));
                    ui.label(
                        RichText::new("打开 Makudon 导出的 ZIP，或把电脑上的文稿目录打包。")
                            .color(p.muted),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("也可以将 ZIP 或文稿目录拖入窗口")
                            .size(12.0)
                            .color(p.muted),
                    );
                });
                ui.add_space(24.0);
            });
            if !self.settings.recent.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new("最近打开").color(p.muted));
                let mut open = None;
                egui::ScrollArea::vertical()
                    .id_salt("recent")
                    .show(ui, |ui| {
                        for path in &self.settings.recent {
                            if ui
                                .add_enabled(
                                    !busy,
                                    egui::Button::image_and_text(
                                        icon("file", p.fg, 18.0),
                                        filename(path),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text(display_path(path))
                                .clicked()
                            {
                                open = Some(path.clone());
                            }
                        }
                    });
                if let Some(path) = open {
                    self.open(path, ctx);
                }
            }
            return;
        }
        let (title, subtitle, entries, warnings, skipped) = if let Some(inv) = &self.inventory {
            (
                filename(&inv.source),
                format!(
                    "{} 篇文稿 · {} 张图片 · {} 个文件夹 · {}",
                    inv.documents,
                    inv.images,
                    inv.folders,
                    size(inv.expanded)
                ),
                inv.entries.clone(),
                inv.warnings.clone(),
                inv.skipped.clone(),
            )
        } else {
            let plan = self.plan.as_ref().unwrap();
            (
                filename(&plan.root),
                format!(
                    "待打包 · {} 个条目 · {}",
                    plan.files.len(),
                    size(plan.expanded)
                ),
                plan.files.iter().map(|s| s.entry.clone()).collect(),
                Vec::new(),
                plan.skipped.clone(),
            )
        };
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(18.0));
                ui.label(RichText::new(subtitle).size(12.0).color(p.muted));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if self.inventory.is_some() {
                        if button(ui, p, "folder", "解压到工作目录", true) {
                            if self.store.work(&self.settings).is_ok() {
                                self.confirm = Some("extract");
                            } else {
                                self.fail("请先选择可用的工作目录");
                            }
                        }
                    } else if button(ui, p, "pack", "生成 ZIP", true) {
                        if self.store.work(&self.settings).is_ok() {
                            self.confirm = Some("pack");
                        } else {
                            self.fail("请先选择可用的工作目录");
                        }
                    }
                });
            });
        });
        if !warnings.is_empty() || !skipped.is_empty() {
            egui::CollapsingHeader::new(format!(
                "检查提示 · {}",
                warnings.len() + usize::from(!skipped.is_empty())
            ))
            .default_open(true)
            .show(ui, |ui| {
                for w in &warnings {
                    ui.label(RichText::new(w).size(12.0).color(p.muted));
                }
                if !skipped.is_empty() {
                    ui.label(
                        RichText::new(if self.plan.is_some() {
                            format!("打包将跳过 {} 项", skipped.len())
                        } else {
                            format!("Makudon 导入会跳过 {} 项，电脑解压仍保留", skipped.len())
                        })
                        .color(p.muted),
                    );
                    egui::ScrollArea::vertical()
                        .id_salt("skipped")
                        .max_height(80.0)
                        .show(ui, |ui| {
                            for path in &skipped {
                                ui.label(RichText::new(path).size(12.0));
                            }
                        });
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("文件清单").color(p.muted));
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("搜索路径")
                    .desired_width(220.0),
            );
        });
        let query = self.search.to_lowercase();
        let filtered: Vec<_> = entries
            .iter()
            .filter(|e| query.is_empty() || e.path.to_lowercase().contains(&query))
            .collect();
        let mut chosen = None;
        let list_height = (ui.available_height() - 30.0).max(120.0);
        ui.columns(2, |cols| {
            egui::ScrollArea::vertical()
                .id_salt("inventory")
                .max_height(list_height)
                .show_rows(&mut cols[0], 40.0, filtered.len(), |ui, range| {
                    for i in range {
                        let e = filtered[i];
                        ui.horizontal(|ui| {
                            ui.add(icon(
                                if e.kind == Kind::Folder {
                                    "folder"
                                } else if e.kind == Kind::Image {
                                    "image"
                                } else {
                                    "file"
                                },
                                p.muted,
                                18.0,
                            ));
                            let response = ui.add_enabled(
                                !busy,
                                egui::Button::new(RichText::new(&e.path).size(13.0))
                                    .selected(self.selected.as_ref() == Some(&e.path))
                                    .frame(self.selected.as_ref() == Some(&e.path))
                                    .truncate(),
                            );
                            if response
                                .on_hover_text(format!("{} · {}", e.kind.label(), size(e.size)))
                                .clicked()
                            {
                                chosen = Some(e.path.clone());
                            }
                        });
                    }
                });
            card(p).show(&mut cols[1], |ui| {
                ui.set_min_height(list_height - 36.0);
                ui.set_width(ui.available_width());
                if let Some(selected) = &self.selected {
                    ui.label(RichText::new(selected).size(13.0));
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("preview")
                        .max_height(list_height - 100.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&self.preview)
                                        .font(FontId::new(14.0, FontFamily::Name("body".into()))),
                                )
                                .wrap()
                                .selectable(true),
                            );
                        });
                } else {
                    ui.label(RichText::new("选择文稿以预览正文").color(p.muted));
                    ui.label(
                        RichText::new("UTF-8 · Markdown / TXT")
                            .size(12.0)
                            .color(p.muted),
                    );
                }
            });
        });
        if let Some(path) = chosen {
            self.selected = Some(path.clone());
            if let Some(inv) = &self.inventory {
                if inv
                    .entries
                    .iter()
                    .any(|e| e.path == path && matches!(e.kind, Kind::Text | Kind::Markdown))
                {
                    let inv = inv.clone();
                    self.preview = "正在读取正文…".into();
                    self.start("正在读取正文", ctx, move |c, _| {
                        Ok(Done::Preview(archive::preview_text_cancellable(
                            &inv, &path, c,
                        )?))
                    });
                } else {
                    self.preview = "此条目不提供正文预览。".into();
                }
            } else {
                self.preview = "打包目录的清单已完成检查；生成 ZIP 后可查看正文。".into();
            }
        }
    }
    fn records(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.heading("操作记录");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("清空记录").clicked() {
                    self.confirm = Some("clear");
                }
            });
        });
        ui.label(RichText::new("最近 50 次本地操作").color(p.muted));
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .id_salt("records")
            .show(ui, |ui| {
                if self.settings.history.is_empty() {
                    ui.label("还没有操作记录");
                }
                for record in &self.settings.history {
                    card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(&record.action);
                            let seconds = state::now().saturating_sub(record.time);
                            ui.label(
                                RichText::new(if seconds < 60 {
                                    "刚刚".into()
                                } else if seconds < 3600 {
                                    format!("{} 分钟前", seconds / 60)
                                } else if seconds < 86400 {
                                    format!("{} 小时前", seconds / 3600)
                                } else {
                                    format!("{} 天前", seconds / 86400)
                                })
                                .size(12.0)
                                .color(p.muted),
                            );
                        });
                        ui.add(
                            egui::Label::new(display_path(&record.path))
                                .wrap()
                                .selectable(true),
                        );
                        ui.label(
                            RichText::new(format!("SHA-256  {}", record.sha256))
                                .size(11.0)
                                .color(p.muted),
                        );
                    });
                }
            });
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.heading("设置");
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .id_salt("settings")
            .show(ui, |ui| {
                ui.label(RichText::new("外观").color(p.muted));
                card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label("主题");
                    if let Some(theme) = theme_picker(ui, p, self.settings.theme) {
                        self.settings.theme = theme;
                        self.save();
                        ui.ctx().request_repaint();
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("语言");
                        ui.label(RichText::new("简体中文").color(p.muted));
                    });
                });
                ui.add_space(12.0);
                ui.label(RichText::new("文件").color(p.muted));
                card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label("工作目录");
                        if ui
                            .add_enabled(self.job.is_none(), egui::Button::new("选择目录"))
                            .clicked()
                        {
                            self.choose_work();
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            self.settings
                                .work
                                .as_ref()
                                .map_or_else(|| "尚未选择".into(), |p| display_path(p)),
                        )
                        .wrap()
                        .selectable(true),
                    );
                    ui.separator();
                    ui.label(RichText::new("备份与文稿保存在你选择的位置。").color(p.muted));
                });
                ui.add_space(12.0);
                ui.label(RichText::new("关于").color(p.muted));
                card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(brand(p.fg, 320.0));
                    ui.label("0.1.0 · Windows x64 离线验证版");
                    ui.label(RichText::new("免费开源 · 本地优先").color(p.muted));
                    if ui.button("许可与第三方组件").clicked() {
                        self.about = true;
                    }
                });
            });
    }
    fn modals(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        if let Some(kind) = self.confirm {
            let mut yes = false;
            let mut no = false;
            egui::Modal::new(egui::Id::new("confirm"))
                .frame(card(p).inner_margin(24))
                .show(ctx, |ui| {
                    ui.set_width(430.0);
                    ui.heading(match kind {
                        "pack" => "生成文稿库 ZIP？",
                        "extract" => "解压文稿库？",
                        "clear" => "清空操作记录？",
                        _ => "取消操作并退出？",
                    });
                    match kind {
                        "pack" => {
                            ui.label("将受支持的文稿、图片与目录写入新的 ZIP。");
                            if let Some(plan) = &self.plan
                                && !plan.skipped.is_empty()
                            {
                                ui.label(format!("将跳过清单中的 {} 项。", plan.skipped.len()));
                            }
                        }
                        "extract" => {
                            ui.label("在工作目录中新建文件夹，保留 ZIP 内的目录结构。");
                            ui.label("同名目标会自动改名，已有文件保持不变。");
                        }
                        "clear" => {
                            ui.label("仅清空应用中的记录，已生成的 ZIP 和文稿保持不变。");
                        }
                        _ => {
                            ui.label("等待当前操作安全停止后关闭窗口。");
                        }
                    };
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if button(
                            ui,
                            p,
                            "check",
                            if kind == "close" {
                                "取消并退出"
                            } else {
                                "确认"
                            },
                            true,
                        ) {
                            yes = true;
                        }
                        if ui.button("返回").clicked() {
                            no = true;
                        }
                    });
                });
            if no {
                self.confirm = None;
            }
            if yes {
                self.confirm = None;
                match kind {
                    "clear" => {
                        self.settings.history.clear();
                        self.save();
                    }
                    "close" => {
                        self.close_after = true;
                        if let Some(j) = &self.job {
                            j.cancel.store(true, Ordering::Relaxed);
                        } else {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                    "pack" | "extract" => match self.store.work(&self.settings) {
                        Ok(work) => {
                            if kind == "pack" {
                                if let Some(plan) = self.plan.clone() {
                                    self.start("正在生成 ZIP", ctx, move |c, p| {
                                        Ok(Done::Written(
                                            archive::pack(&plan, &work, c, p)?,
                                            "打包目录",
                                        ))
                                    });
                                }
                            } else if let Some(inv) = self.inventory.clone() {
                                self.start("正在解压 ZIP", ctx, move |c, p| {
                                    Ok(Done::Written(
                                        archive::extract(&inv, &work, c, p)?,
                                        "解压 ZIP",
                                    ))
                                });
                            }
                        }
                        Err(e) => self.fail(e),
                    },
                    _ => {}
                }
            }
        }
        if self.about {
            egui::Window::new("许可与第三方组件")
                .open(&mut self.about)
                .default_size([660.0, 480.0])
                .show(ctx, |ui| {
                    let documents = [
                        ("Makudon Shuttle", include_str!("../LICENSE")),
                        ("第三方说明", include_str!("../THIRD_PARTY_NOTICES.md")),
                        (
                            "Noto Sans SC",
                            include_str!("../docs/licenses/notosanssc-OFL.txt"),
                        ),
                        (
                            "Lucide",
                            include_str!("../docs/licenses/lucide-LICENSE.txt"),
                        ),
                        ("Fredoka", include_str!("../docs/licenses/fredoka-OFL.txt")),
                        (
                            "Rust 组件与回退字体",
                            include_str!("../docs/licenses/rust-dependencies.txt"),
                        ),
                    ];
                    egui::ComboBox::from_label("许可文档")
                        .selected_text(documents[self.license_page].0)
                        .show_ui(ui, |ui| {
                            for (i, (name, _)) in documents.iter().enumerate() {
                                ui.selectable_value(&mut self.license_page, i, *name);
                            }
                        });
                    let lines: Vec<_> = documents[self.license_page].1.lines().collect();
                    egui::ScrollArea::both()
                        .id_salt(self.license_page)
                        .auto_shrink([false, false])
                        .show_rows(ui, 20.0, lines.len(), |ui, range| {
                            for i in range {
                                ui.add(
                                    egui::Label::new(RichText::new(lines[i]).size(13.0))
                                        .extend()
                                        .selectable(true),
                                );
                            }
                        });
                });
        }
    }
}
impl eframe::App for Shuttle {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        self.style(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && self.job.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.close_after {
                self.confirm = Some("close");
            }
        }
        if self.job.is_none() {
            let paths: Vec<_> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            });
            if let Some(path) = paths.first() {
                self.open(path.clone(), ctx);
            }
        }
        let frame = self.sidebar(ctx);
        #[cfg(windows)]
        self.title_bar(ctx);
        let p = self.palette;
        egui::TopBottomPanel::bottom("status")
            .max_height(190.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::symmetric(24, 12)),
            )
            .show(ctx, |ui| {
                let mut dismiss = false;
                if self.message.is_some() || self.output.is_some() {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            dismiss = ui.small_button("收起结果").clicked();
                        });
                    });
                }
                egui::ScrollArea::vertical()
                    .id_salt("operation_status")
                    .max_height(120.0)
                    .show(ui, |ui| {
                        if let Some(j) = &self.job {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(j.label);
                                let n = j.current.load(Ordering::Relaxed);
                                let total = j.total.load(Ordering::Relaxed);
                                if total > 0 {
                                    ui.add(
                                        egui::ProgressBar::new(n as f32 / total as f32)
                                            .desired_width(140.0),
                                    );
                                    ui.label(format!("{n} / {total}"));
                                }
                                if ui.button("取消").clicked() {
                                    j.cancel.store(true, Ordering::Relaxed);
                                }
                            });
                        }
                        if let Some((error, message)) = &self.message {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(message).color(if *error {
                                    p.error
                                } else {
                                    p.fg
                                }));
                            });
                        }
                        if let Some(path) = &self.output {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("已保存");
                                ui.add(
                                    egui::Label::new(display_path(path)).selectable(true).wrap(),
                                );
                                if ui.button("复制路径").clicked() {
                                    ctx.copy_text(display_path(path));
                                }
                            });
                        }
                    });
                if dismiss {
                    self.message = None;
                    self.output = None;
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(24))
            .show(ctx, |ui| {
                ui.push_id(frame.page, |ui| {
                    if frame.page != self.navigation.target {
                        // Block input on the outgoing page. The animation sets its own opacity.
                        ui.disable();
                    }
                    ui.set_opacity(frame.opacity);
                    match frame.page {
                        Page::Files => self.files(ui, ctx),
                        Page::Records => self.records(ui),
                        Page::Settings => self.settings(ui),
                    }
                });
            });
        self.modals(ctx);
    }
}
