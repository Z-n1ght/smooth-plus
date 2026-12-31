//! Settings pages use a measured list and a fixed header for preview and undo.
use super::bar::{limit, utc};
use crate::editor::{Command, Control, Swatch};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Bitmap;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 960.0;
pub const H: f32 = 680.0;
pub(crate) const NAV: f32 = 228.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

mod appearance;
mod apps;
mod context;
pub(crate) mod find;
mod geometry;
mod tray;
mod widget;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::Overview => (g::SETTINGS, tr("Overview")),
        Page::Appearance => (g::BRUSH, tr("Appearance")),
        Page::Taskbar => (g::APPS, tr("Taskbar")),
        Page::AppVisibility => (g::WINDOW, tr("Hide/show apps")),
        Page::Displays => (g::SCREEN, tr("Displays")),
        Page::AppsWidgets => (g::WINDOW, tr("Apps & widgets")),
        Page::HomeStart => (g::HOME, tr("Home & Start")),
        Page::TrayAlerts => (g::BELL, tr("Tray & notifications")),
        Page::Shortcuts => (g::KEYBOARD, tr("Shortcuts")),
        Page::DataAccounts => (g::SHIELD, tr("Accounts & data")),
        Page::System => (g::INFO, tr("System")),
    }
}

fn group(p: Page) -> &'static str {
    match p {
        Page::Overview => "Overview",
        Page::Appearance | Page::Taskbar | Page::AppVisibility | Page::Displays | Page::AppsWidgets | Page::HomeStart => "Appearance & layout",
        Page::TrayAlerts | Page::Shortcuts => "Controls",
        Page::DataAccounts | Page::System => "Data & system",
    }
}

fn subtitle(p: Page) -> &'static str {
    match p {
        Page::Overview => tr("The settings you use most, in one place"),
        Page::Appearance => tr("Theme, colours, motion and automatic rules"),
        Page::Taskbar => tr("Behaviour, layout and tile order"),
        Page::AppVisibility => tr("Control Dock visibility for each app"),
        Page::Displays => tr("Multiple screens and per-screen overrides"),
        Page::AppsWidgets => tr("Window grouping, click actions and widgets"),
        Page::HomeStart => tr("Home panel, Start and search"),
        Page::TrayAlerts => tr("System tray, quick panel and alerts"),
        Page::Shortcuts => tr("Keys taken over from Windows and app shortcuts"),
        Page::DataAccounts => tr("AI limits, weather, accounts and privacy"),
        Page::System => tr("Language, updates, diagnostics and about"),
    }
}

fn tab_names(p: Page) -> &'static [&'static str] {
    match p {
        Page::Appearance => &["Basic", "Advanced", "Motion", "Automatic rules", "Preset themes"],
        Page::Taskbar => &["Behavior", "Layout", "Tiles and order"],
        Page::AppVisibility => &[],
        Page::Displays => &["Display layout", "Per-screen overrides"],
        Page::AppsWidgets => &["Apps", "Widgets"],
        Page::HomeStart => &["Home panel", "Start and search"],
        Page::TrayAlerts => &["System tray", "Quick panel", "Notifications"],
        Page::DataAccounts => &["AI limits", "Weather & accounts", "Privacy & presentation"],
        Page::System => &["General", "Update & about", "Diagnostics"],
        _ => &[],
    }
}

pub fn tab_index(st: &State, p: Page) -> usize {
    let n = tab_names(p).len();
    if n == 0 {
        return 0;
    }
    if p == Page::Appearance {
        st.editor.tab.index().min(n - 1)
    } else {
        st.editor.section.min(n - 1)
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let top = nav.cut_top(44.0).inset(0.0, 4.0);
    ui.field(top, Field::FindSetting, tr("Find settings"), Some(g::SEARCH), 13.0);
    if let Some(s) = ui.out.spots.last_mut() {
        s.detail = "Ctrl + F".into();
    }
    nav.cut_top(6.0);
    let mut last = "";
    for x in Page::ALL {
        let g = group(x);
        if g != last {
            let r = nav.cut_top(22.0);
            if !nav.w.is_finite() {
                break;
            }
            ui.text(&tr(g).to_uppercase(), r.inset(10.0, 0.0), 10.5, 700, c.faint);
            last = g;
        }
        let r = nav.cut_top(34.0).inset(0.0, 1.5);
        if r.h <= 0.0 {
            break;
        }
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::System && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(46.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    let e = &ui.st.editor;
    let mut action = |label: &str, kind, cmd: Command| {
        let width = ui.p.measure(label, 12.5, 600) + 26.0;
        ui.button(head.cut_right(width).center(width, 30.0), None, label, kind, cmd.into());
        head.cut_right(6.0);
    };
    if e.failed {
        action(tr("Not saved · Retry"), Kind::Primary, Command::Retry);
    } else if e.previewing() {
        action(if e.deadline.is_some() { tr("Keep changes") } else { tr("Apply") }, Kind::Primary, Command::Apply);
        action(tr("Cancel"), Kind::Normal, Command::Cancel);
    }
    if e.can_undo() && (e.previewing() || matches!(p, Page::Appearance | Page::Taskbar | Page::Displays | Page::AppsWidgets | Page::HomeStart | Page::TrayAlerts | Page::DataAccounts)) {
        action(tr("Undo"), Kind::Quiet, Command::Undo);
    }
    if let Some(due) = e.deadline {
        let sec = due.saturating_duration_since(std::time::Instant::now()).as_secs_f32().ceil();
        ui.right(&format!("{sec:.0} s"), head.cut_right(42.0), 12.0, 600, c.dim);
    }
    let title = if find::active(ui.st) { tr("Search results") } else { page(p).1 };
    ui.text(title, rect(head.x, head.y + 1.0, head.w, 25.0), 21.0, 650, c.text);
    if !find::active(ui.st) {
        ui.text(subtitle(p), rect(head.x, head.y + 29.0, head.w, 16.0), 11.5, 400, c.dim);
    }
    a.cut_top(6.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn highlight(&mut self, label: &str, r: Rect) {
        if self.ui.st.editor.highlight.is_some_and(|(_, target)| tr(target) == label) {
            self.ui.out.ring = Some((r.inset(1.0, 1.0), ROW_RADIUS));
        }
    }
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.highlight(s, r);
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.highlight(title, r);
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn pick_icon(&mut self, title: &str, sub: &str, items: &[Pick], icon: Option<Rc<Bitmap>>) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let r = self.a.cut_top(62.0).inset(0.0, 3.0);
        if self.dry {
            return;
        }
        let c = self.ui.c;
        self.highlight(title, r);
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let icon_area = rect(q.x, q.cy() - 15.0, 30.0, 30.0);
        if let Some(icon) = icon {
            self.ui.p.image_fit(&icon, icon_area, 1.0);
        } else {
            self.ui.p.icon(g::WINDOW, icon_area.inset(5.0, 5.0), 17.0, c.dim);
        }
        let text_x = icon_area.right() + 8.0;
        let text_w = (q.right() - w - 14.0 - text_x).max(20.0);
        self.ui.text(title, rect(text_x, q.y + 9.0, text_w, 20.0), 13.5, 400, c.text);
        self.ui.text(sub, rect(text_x, q.y + 29.0, text_w, 18.0), 12.0, 400, c.faint);
        let buttons = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let values: Vec<_> = items.iter().map(|(label, on, change)| (label.to_string(), *on, Act::Set(change.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(buttons, &values);
        self.ui.out.spots[from..].iter_mut().for_each(|spot| spot.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(action_button_rect(q, sub, w), None, label, Kind::Normal, act).detail = [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    /// A button-shaped progress bar for an update being downloaded.
    fn progress(&mut self, title: &str, label: &str, v: f32) {
        let w = (self.ui.p.measure(label, 13.0, 600) + 36.0).max(92.0);
        let Some(q) = self.row(title, label, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        let c = self.ui.c;
        let done = r.w * v.clamp(0.0, 1.0);
        for (x, width, back, ink) in [(done, r.w - done, c.track, c.text), (0.0, done, c.accent, c.on_accent)] {
            self.ui.p.clip(rect(r.x + x, r.y, width, r.h));
            self.ui.p.fill(r, 14.0, back);
            self.ui.center(label, r, 13.0, 600, ink);
            self.ui.p.unclip();
        }
        self.ui.spot(r, label, 14.0, Act::None).glow = None;
    }
    fn pixels(&mut self, title: &str, value: f32, min: f32, max: f32, slide: Slide) {
        self.range(title, value, min, max, slide, "px");
    }
    fn range(&mut self, title: &str, value: f32, min: f32, max: f32, slide: Slide, unit: &str) {
        if let Some(q) = self.row(title, "", 212.0) {
            let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
            self.ui.slider(slider, (value - min) / (max - min), None, title, slide);
            self.ui.right(&format!("{} {unit}", value.round() as i32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, self.ui.c.text);
        }
    }
    fn adjust(&mut self, title: &str, sub: &str, value: i32, knob: Control, unit: &str) {
        let (min, max) = knob.bounds();
        let w = (self.a.w * 0.49).clamp(182.0, 280.0);
        let Some(mut q) = self.row(title, sub, w) else { return };
        let reset = q.cut_right(28.0).center(26.0, 26.0);
        self.ui.icon_button(reset, g::RESTART, tr("Reset"), Command::ResetValue(knob).into()).detail = title.to_owned();
        let label = format!("{value}{unit}");
        let input = q.cut_right(74.0).center(68.0, 32.0);
        let field = Field::Number(knob);
        if self.ui.st.field == Some(field) {
            self.ui.field(input, field, &label, None, 12.5);
        } else {
            self.ui.button(input, None, &label, Kind::Normal, Act::Field(field)).role = Role::Field;
        }
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = title.into();
        }
        let track = q.cut_right(w - 102.0).inset(6.0, 0.0);
        self.ui.slider(track.center(track.w, 28.0), (value - min) as f32 / (max - min) as f32, None, title, Slide::Adjust(knob));
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = label;
        }
    }
    fn swatch(&mut self, title: &str, sw: Swatch, hint: &str) {
        use smooth_core::color::{rgb, Color};
        let st = self.ui.st;
        let scope = st.editor.scope;
        let cur = sw.value(&st.cfg, scope);
        let Some(mut q) = self.row(title, "", 286.0) else {
            return;
        };
        self.ui.icon_button(q.cut_right(28.0).center(26.0, 26.0), g::RESTART, tr("Reset"), Command::Color(sw, String::new()).into()).detail = title.to_owned();
        self.ui.field(q.cut_right(121.0).center(116.0, 34.0), Field::Hex(sw), hint, None, 13.0);
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = title.into();
        }
        let color = Color::parse(cur).or_else(|| Color::parse(hint)).unwrap_or(self.ui.c.accent);
        let r = q.cut_right(32.0);
        self.ui.p.circle(r.cx(), r.cy(), 10.0, color);
        self.ui.p.ring(r.cx(), r.cy(), 10.5, 1.0, 1.0, self.ui.c.dim, self.ui.c.dim);
        for hex in ["#83ABFF", "#B78CF3", "#46C9B2", "#FFB55F"] {
            let r = q.cut_right(26.0).center(24.0, 24.0);
            let color = Color::parse(hex).unwrap_or(rgb(0x83abff));
            self.ui.p.circle(r.cx(), r.cy(), 8.5, color);
            self.ui.spot(r, hex, 12.0, Command::Color(sw, hex.into()).into()).detail = title.to_owned();
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

/// Keep action buttons anchored to the nominal row even when the final row is
/// clipped by the visible body area. Using `q.bottom()` there moves the button
/// up into the preceding row while its label is still laid out below.
fn action_button_rect(q: Rect, sub: &str, width: f32) -> Rect {
    let nominal_height = if sub.is_empty() { 44.0 } else { 56.0 };
    rect(q.right() - width, q.y + (nominal_height - 32.0) / 2.0, width, 32.0)
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Gpu => tr("GPU"),
        Island::Resources => tr("Resources"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Media => tr("Music"),
        Island::Timer => tr("Timer"),
        Island::Wallpaper => tr("Wallpaper"),
    }
}

pub(super) fn tile(i: Island) -> (char, &'static str) {
    match i {
        Island::Pill => (g::HOME, tr("Home")),
        Island::Apps => (g::APPS, tr("Start + apps")),
        Island::Cpu => (g::CPU, "CPU"),
        Island::Memory => (g::MEMORY, "RAM"),
        Island::Disk => (g::DISK, tr("Disk")),
        Island::Network => (g::NETWORK, island_name(i)),
        Island::Gpu => (g::SPEED, island_name(i)),
        Island::Resources => (g::SPEED, island_name(i)),
        Island::Ai => (g::BOLT, island_name(i)),
        Island::Github => (g::CODE, island_name(i)),
        Island::ScreenTime => (g::TIMER, island_name(i)),
        Island::Media => (g::PLAY, tr("Music")),
        Island::Timer => (g::TIMER, tr("Timer")),
        Island::Wallpaper => (g::PICTURE, island_name(i)),
        Island::Tray => (g::UP, island_name(i)),
        Island::Status => (g::CLOCK, island_name(i)),
    }
}

pub(super) fn move_tile(item: Island, target: Island) -> Act {
    Act::Set(Rc::new(move |c| c.bar.move_to(item, target)))
}

fn order_rows(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    let pinned = cfg.tray.align_right;
    let order: Vec<Island> = cfg.bar.arranged(pinned).into_iter().filter(|&i| i != Island::Tray).collect();
    let movable = order.iter().take_while(|i| !pinned || !i.system()).count();
    let mut head = l.a.cut_top(46.0).inset(4.0, 0.0);
    if !l.dry {
        let reset = tr("Reset order");
        let w = l.ui.p.measure(reset, 13.0, 600) + 28.0;
        l.ui.button(head.cut_right(w).center(w, 30.0), None, reset, Kind::Normal, Act::Set(Rc::new(|c| c.bar.reset_order())));
        l.ui.text(tr("Order from left to right"), head, 13.0, 600, l.ui.c.text);
    }
    let selected = l.ui.st.arranging;
    let hint;
    l.note(if let Some((item, _)) = selected {
        hint = tr("Move {} to another row. Esc cancels.").replace("{}", tile(item).1);
        &hint
    } else if cfg.bar.lock_order {
        tr("Taskbar dragging is locked. You can still drag rows or use the arrows here.")
    } else {
        tr("Drag tiles on the taskbar, drag rows here or use the arrows.")
    });
    for (index, &i) in order.iter().enumerate() {
        let row = l.a.cut_top(44.0).inset(0.0, 2.0);
        if l.dry {
            continue;
        }
        let (glyph, name) = tile(i);
        let ui = &mut *l.ui;
        let c = ui.c;
        let picked = selected.is_some_and(|(source, _)| source == i);
        ui.p.fill(row, 12.0, if picked { c.accent.alpha(0.22) } else { c.card });
        let mut q = row.inset(ROW_PAD, 0.0);
        let grip = q.cut_left(22.0);
        if index < movable && !cfg.bar.locked(i) {
            for y in [-5.0, 0.0, 5.0] {
                for x in [0.0, 5.0] {
                    ui.p.circle(grip.x + x + 1.5, grip.cy() + y, 1.25, c.faint);
                }
            }
            let action = tr("Move {}").replace("{}", name);
            ui.spot(rect(row.x, row.y - 2.0, row.w - 235.0, row.h + 4.0), &action, 12.0, Act::Arrange(i)).detail = tr("Select a row to move it").into();
            if let Some((source, target)) = selected.filter(|(source, target)| source != target && *target == i) {
                let before = order.iter().position(|v| *v == source) > order.iter().position(|v| *v == target);
                let y = if before { row.y - 3.0 } else { row.bottom() + 1.0 };
                ui.p.fill(rect(row.x + 10.0, y, row.w - 20.0, 2.0), 1.0, c.accent);
            }
        }
        ui.p.icon(glyph, q.cut_left(18.0), 15.0, c.accent);
        q.cut_left(12.0);
        ui.icon_button(q.cut_right(36.0).center(30.0, 30.0), g::BRUSH, tr("Tile appearance"), Command::Scope(smooth_core::appearance::Scope::Tile(i)).into()).detail = name.into();
        if index < movable {
            let locked = cfg.bar.locked(i);
            let act = Act::Set(Rc::new(move |c| {
                if locked {
                    c.bar.geometry.locked.retain(|key| *key != i);
                } else {
                    c.bar.geometry.locked.push(i);
                }
            }));
            let title = if locked { tr("Unlock position") } else { tr("Lock position") };
            let r = q.cut_right(36.0).center(30.0, 30.0);
            ui.icon_button(r, if locked { g::LOCK } else { g::PIN }, title, act).detail = name.into();
        }
        if index < movable && !cfg.bar.locked(i) {
            let down = q.cut_right(38.0).center(32.0, 32.0);
            let up = q.cut_right(38.0).center(32.0, 32.0);
            let before = (0..index).rev().find(|&k| !cfg.bar.locked(order[k]));
            let after = (index + 1..movable).find(|&k| !cfg.bar.locked(order[k]));
            for (r, glyph, next, title) in [(up, g::UP, before, tr("Move left")), (down, g::DOWN, after, tr("Move right"))] {
                if let Some(to) = next {
                    let s = ui.icon_button(r, glyph, &format!("{name} · {title}"), move_tile(i, order[to]));
                    s.tip = Some(title.into());
                } else {
                    ui.p.icon(glyph, r, 15.0, c.faint.alpha(0.35));
                }
            }
        } else {
            ui.right(if cfg.bar.locked(i) { tr("Locked") } else { tr("Right edge") }, q.cut_right(130.0), 12.0, 400, c.faint);
        }
        let name = if i == Island::Pill && cfg.bar.home_tile.mode == HomeMode::Hidden { tr("Home (hidden)") } else { name };
        ui.text(name, q, 13.5, 400, c.text);
    }
    l.toggle(tr("Lock dragging on the taskbar"), "", cfg.bar.lock_order, |c| c.bar.lock_order ^= true);
    l.note(tr("Show or hide widgets in Apps & widgets."));
}

/// The keys whose settings are on a page.
fn keys_of(p: Page) -> &'static [&'static str] {
    match p {
        Page::Overview => &[],
        Page::Appearance => &[
            "look.theme",
            "look.glass",
            "look.surfaces",
            "look.tint",
            "look.accent",
            "look.font",
            "look.style",
            "look.speed",
            "look.panel_ms",
            "look.marquee",
            "look.album_colour",
            "context.paused",
            "context.schedule",
            "context.day",
            "context.night",
            "context.light",
            "context.dark",
            "context.maximized",
            "context.max_opacity",
            "context.battery_wallpaper",
            "context.battery_calm",
        ],
        Page::Taskbar => &[
            "general.replace_taskbar",
            "games.step_aside",
            "bar.hide",
            "bar.reserve_space",
            "bar.floating_panels",
            "bar.search_box",
            "bar.edge",
            "bar.alignment",
            "bar.center_apps",
            "bar.geometry",
            "bar.icon_size",
            "bar.spacing",
            "bar.compact_widgets",
            "bar.lock_order",
            "bar.order",
        ],
        Page::AppVisibility => &["bar.app_visibility", "bar.extra_apps"],
        Page::Displays => &["bar.all_screens", "bar.apps_on", "context.screens"],
        Page::AppsWidgets => &["bar.grouping", "bar.buttons", "bar.magnify", "bar.middle_click_closes", "bar.pins", "bar.labels", "bar.hidden_apps", "bar.widgets", "bar.disk", "bar.hidden_widgets"],
        Page::HomeStart => &[
            "bar.home_tile",
            "home.media",
            "home.timer",
            "home.stash",
            "home.todo",
            "home.notifications",
            "home.calendar",
            "home.focus_minutes",
            "home.ring",
            "home.break_minutes",
            "home.timers",
            "search.engine",
            "search.files",
            "search.recent",
            "search.all_apps",
            "search.start_sort",
            "search.apps_as",
            "search.settings",
        ],
        Page::TrayAlerts => &[
            "tray",
            "general.clock",
            "quick.tiles",
            "bluetooth.devices",
            "alerts.do_not_disturb",
            "alerts.in_pill",
            "alerts.codes",
            "alerts.seconds",
            "alerts.shots",
            "alerts.downloads",
            "alerts.muted",
        ],
        Page::Shortcuts => &["general.win_key", "general.alt_tab", "general.media_keys", "general.clips_key", "context.home_key", "context.shortcuts"],
        Page::DataAccounts => &[
            "ai",
            "bar.widgets.reset_time",
            "bar.widgets.hide_ai",
            "alerts.agents",
            "weather.units",
            "weather.town",
            "feeds.calendars",
            "feeds.github",
            "feeds.clipboard",
            "feeds.forget_days",
            "context.presentation",
        ],
        Page::System => &["general.language", "general.name", "general.size", "general.week_starts_monday", "general.updates"],
    }
}

fn all_keys() -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = Page::ALL.into_iter().flat_map(|p| keys_of(p).iter().copied()).collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// What starts over with a page and what that is called. Overview resets everything.
pub fn reset(p: Page) -> (&'static str, Vec<&'static str>) {
    if p == Page::Overview {
        return (tr("Reset all settings"), all_keys());
    }
    (tr("Reset this page"), keys_of(p).into())
}

fn tabs(l: &mut List, p: Page) {
    let names = tab_names(p);
    if names.is_empty() || p == Page::Appearance {
        return;
    }
    let current = tab_index(l.ui.st, p);
    let row = l.a.cut_top(43.0).inset(0.0, 4.0);
    if !l.dry {
        let items: Vec<_> = names.iter().enumerate().map(|(i, name)| (tr(name).to_string(), i == current, Act::Section(i))).collect();
        l.ui.segments(row, &items);
    }
}

fn rows(l: &mut List, p: Page) {
    if find::active(l.ui.st) {
        return find::rows(l);
    }
    tabs(l, p);
    page_rows(l, p);
    if p == Page::Overview {
        return;
    }
    let (what, keys) = reset(p);
    let cfg = &l.ui.st.cfg;
    if cfg.reset(&keys) != *cfg {
        l.a = l.a.cut_top(8.0);
        l.button(what, tr("What you pinned, hid or named stays"), tr("Reset"), Act::Open(What::Menu(Menu::Reset(p))));
    }
}

fn page_rows(l: &mut List, p: Page) {
    let section = tab_index(l.ui.st, p);
    match p {
        Page::Overview => overview(l),
        Page::Appearance => appearance::rows(l),
        Page::Taskbar => match section {
            0 => taskbar_behavior(l),
            1 => {
                geometry::preview(l);
                geometry::rows(l);
            }
            _ => order_rows(l),
        },
        Page::AppVisibility => apps::visibility_rows(l),
        Page::Displays => match section {
            0 => displays_layout(l),
            _ => context::screens(l),
        },
        Page::AppsWidgets => match section {
            0 => apps::rows(l),
            _ => widget::rows(l),
        },
        Page::HomeStart => match section {
            0 => home_rows(l),
            _ => search_rows(l),
        },
        Page::TrayAlerts => match section {
            0 => tray_rows(l),
            1 => quick_rows(l),
            _ => alerts_rows(l),
        },
        Page::Shortcuts => keys_rows(l),
        Page::DataAccounts => match section {
            0 => ai_rows(l),
            1 => feeds_rows(l),
            _ => privacy_rows(l),
        },
        Page::System => match section {
            0 => general_rows(l),
            1 => about_rows(l),
            _ => diagnostics_rows(l),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn quick_card(ui: &mut Ui, r: Rect, glyph: char, title: &str, sub: &str, on: Option<bool>, act: Act, value: &str) {
    let c = ui.c;
    ui.p.fill(r, ROW_RADIUS, c.card);
    let icon = rect(r.x + 14.0, r.y + 12.0, 30.0, 30.0);
    ui.p.fill(icon, 9.0, c.track);
    ui.p.icon(glyph, icon, 16.0, c.accent);
    if let Some(on) = on {
        let t = rect(r.right() - 14.0 - 40.0, r.y + 14.0, 40.0, 23.0);
        ui.p.fill(t, 11.5, if on { c.accent } else { c.track });
        ui.p.circle(if on { t.right() - 11.5 } else { t.x + 11.5 }, t.cy(), 8.0, if on { c.on_accent } else { c.dim });
        ui.spot(r, title, ROW_RADIUS, act).role = Role::Toggle(on);
    } else {
        if !value.is_empty() {
            ui.right(value, rect(r.x + r.w * 0.42, r.y + 12.0, r.w * 0.58 - 14.0, 26.0), 11.0, 600, c.dim);
        }
        ui.spot(r, title, ROW_RADIUS, act);
    }
    ui.text(title, rect(r.x + 14.0, r.y + 50.0, r.w - 28.0, 20.0), 13.0, 600, c.text);
    ui.text(sub, rect(r.x + 14.0, r.y + 69.0, r.w - 28.0, 28.0), 11.0, 400, c.faint);
}

fn info_card(ui: &mut Ui, r: Rect, glyph: char, label: &str, value: &str) {
    let c = ui.c;
    ui.p.fill(r, ROW_RADIUS, c.card);
    let icon = rect(r.x + 14.0, r.cy() - 17.0, 34.0, 34.0);
    ui.p.fill(icon, 10.0, c.accent.alpha(0.14));
    ui.p.icon(glyph, icon, 16.0, c.accent);
    ui.text(label, rect(r.x + 60.0, r.y + 11.0, r.w - 72.0, 16.0), 10.5, 400, c.faint);
    ui.text(value, rect(r.x + 60.0, r.y + 29.0, r.w - 72.0, 24.0), 12.5, 600, c.text);
}

fn overview(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    let head1 = l.a.cut_top(28.0);
    let quick = l.a.cut_top(212.0);
    l.a.cut_top(6.0);
    let head2 = l.a.cut_top(28.0);
    let status = l.a.cut_top(70.0);
    l.a.cut_top(6.0);
    let head3 = l.a.cut_top(28.0);
    // These cards use the same icon/title/description stack as the 100px
    // frequently-used cards above. A 70px slot clipped their descriptions.
    let shortcuts = l.a.cut_top(100.0);
    if l.dry {
        return;
    }
    let c = l.ui.c;
    l.ui.text(&tr("Frequently used").to_uppercase(), head1.inset(2.0, 4.0), 11.0, 650, c.dim);
    l.ui.right(tr("The settings you use most"), head1.inset(2.0, 4.0), 11.0, 400, c.faint);
    let gap = 12.0;
    let w = (quick.w - 2.0 * gap) / 3.0;
    let h = 100.0;
    let hide_name = match cfg.bar.hide {
        Hide::Never => tr("Never"),
        Hide::Covered => tr("When in the way"),
        Hide::Always => tr("Always"),
    };
    let look_name = format!(
        "{} · {}",
        match cfg.look.theme {
            Theme::Dark => tr("Dark"),
            Theme::Light => tr("Light"),
            Theme::Auto => tr("Automatic"),
        },
        match cfg.look.glass {
            Glass::Live => tr("Live"),
            Glass::Wallpaper => tr("Wallpaper"),
            Glass::Solid => tr("Solid"),
        }
    );
    let quick_cards: Vec<(char, String, String, Option<bool>, Act, String)> = vec![
        (g::SCREEN, tr("On every screen").into(), tr("Show the bar on all screens").into(), Some(cfg.bar.all_screens), Act::Set(Rc::new(|c: &mut Config| c.bar.all_screens ^= true)), String::new()),
        (
            g::APPS,
            tr("Replace the taskbar").into(),
            tr("Hide the Windows taskbar while running").into(),
            Some(cfg.general.replace_taskbar),
            Act::Set(Rc::new(|c: &mut Config| c.general.replace_taskbar ^= true)),
            String::new(),
        ),
        (g::LEFT, tr("Hide by itself").into(), tr("Come back when the pointer touches the edge").into(), None, Act::Goto(Page::Taskbar, 0), hide_name.into()),
        (g::DOWNLOAD, tr("Start with Windows").into(), tr("Launch directly when your account signs in").into(), Some(st.autostart), Act::Autostart(!st.autostart), String::new()),
        (
            g::SCREEN,
            tr("Presentation mode").into(),
            tr("Hide names, previews, alerts and codes").into(),
            Some(cfg.context.presentation),
            Act::Set(Rc::new(|c: &mut Config| c.context.presentation ^= true)),
            String::new(),
        ),
        (g::BRUSH, tr("Appearance").into(), tr("Theme, material and accent colour").into(), None, Act::Goto(Page::Appearance, 0), look_name),
    ];
    for (i, (glyph, title, sub, on, act, value)) in quick_cards.into_iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let r = rect(quick.x + col as f32 * (w + gap), quick.y + row as f32 * (h + gap), w, h);
        quick_card(l.ui, r, glyph, &title, &sub, on, act, &value);
    }
    l.ui.text(&tr("System status").to_uppercase(), head2.inset(2.0, 4.0), 11.0, 650, c.dim);
    let displays = if st.displays.is_empty() {
        tr("No displays").to_string()
    } else if st.displays.len() == 1 {
        format!("1 {} · {} × {}", tr("screen"), st.displays[0].screen.w, st.displays[0].screen.h)
    } else {
        format!("{} {} · {}", st.displays.len(), tr("screens"), st.displays.iter().map(|d| format!("{}×{}", d.screen.w, d.screen.h)).collect::<Vec<_>>().join(", "))
    };
    let version = format!("{} · {}", Version::own(), if st.update.newer().is_some() { tr("New version available") } else { tr("Up to date") });
    let task = if cfg.general.replace_taskbar { tr("Replacing the Windows taskbar") } else { tr("Windows taskbar is in use") };
    let stats = [(g::SCREEN, tr("Displays"), displays), (g::INFO, tr("Version"), version), (g::APPS, tr("Taskbar"), task.to_string())];
    for (i, (glyph, label, value)) in stats.into_iter().enumerate() {
        let col = i;
        let r = rect(status.x + col as f32 * (w + gap), status.y, w, 70.0);
        info_card(l.ui, r, glyph, label, &value);
    }
    l.ui.text(&tr("Go to settings").to_uppercase(), head3.inset(2.0, 4.0), 11.0, 650, c.dim);
    let links = [
        (g::APPS, tr("Taskbar"), tr("Behavior, layout, tile order"), Page::Taskbar, 0),
        (g::SCREEN, tr("Displays"), tr("Layout, multiple screens, overrides"), Page::Displays, 0),
        (g::WINDOW, tr("Apps & widgets"), tr("Window groups, widgets, tile style"), Page::AppsWidgets, 0),
    ];
    for (i, (glyph, title, sub, page, sec)) in links.into_iter().enumerate() {
        let r = rect(shortcuts.x + i as f32 * (w + gap), shortcuts.y, w, 100.0);
        quick_card(l.ui, r, glyph, title, sub, None, Act::Goto(page, sec), "");
        l.ui.p.icon(g::RIGHT, rect(r.right() - 28.0, r.y + 17.0, 16.0, 16.0), 13.0, c.faint);
    }
}

fn taskbar_behavior(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Behavior"));
    l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
    l.pick(
        tr("Hide by itself"),
        tr("Touch the edge of the screen to bring it back"),
        picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
    );
    match cfg.bar.hide {
        Hide::Never => {
            l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true);
            l.note(tr("Full-screen windows and videos still hide the bar."));
        }
        Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
        Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
    }
    l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
    l.toggle(tr("Step aside for games"), tr("Hides the Dock while a game is full screen; press Win to open Smooth Plus's Dock and Start menu"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
    l.toggle(tr("Search box on the taskbar"), tr("Next to Start, ready for typing"), cfg.bar.search_box, |c| c.bar.search_box ^= true);
    l.button(tr("Screens"), tr("Multiple screens and per-screen overrides"), tr("Configure"), Act::Goto(Page::Displays, 0));
    l.button(tr("Apps & widgets"), tr("Grouping, widgets and click actions"), tr("Configure"), Act::Goto(Page::AppsWidgets, 0));
}

fn displays_layout(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Screens"));
    l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
    let on_screens = |v| {
        Rc::new(move |c: &mut Config| {
            c.bar.apps_on = v;
            c.bar.all_screens = true;
        }) as Change
    };
    l.pick(
        tr("App icons across screens"),
        tr("On the bar of each screen"),
        &[
            (tr("All taskbars"), cfg.bar.apps_on == AppsOn::Everywhere, on_screens(AppsOn::Everywhere)),
            (tr("Main taskbar + open window"), cfg.bar.apps_on == AppsOn::MainAndOwn, on_screens(AppsOn::MainAndOwn)),
            (tr("Only the open window's taskbar"), cfg.bar.apps_on == AppsOn::Own, on_screens(AppsOn::Own)),
        ],
    );
    l.note(tr("Per-screen position, size, margins, colour and open apps are on the Per-screen overrides tab."));
    l.section(tr("Displays and DPI"));
    if st.displays.is_empty() {
        l.note(tr("No display information available"));
    } else {
        for display in &st.displays {
            l.note(&format!("{} · {} × {} · {}%", display.name, display.screen.w, display.screen.h, (display.screen.scale * 100.0).round() as u32));
        }
    }
}

fn home_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    let tile = &cfg.bar.home_tile;
    l.section(tr("Home tile on the taskbar"));
    l.switch(tr("Show Home tile"), "", tile.mode != HomeMode::Hidden, Act::Set(Rc::new(|c| c.bar.home_tile.toggle())));
    if tile.mode != HomeMode::Hidden {
        l.pick(
            tr("Home display"),
            "",
            &[
                (tr("Greeting"), tile.mode == HomeMode::Greeting, Rc::new(|c| c.bar.home_tile.select(HomeMode::Greeting))),
                (tr("Icon only"), tile.mode == HomeMode::Icon, Rc::new(|c| c.bar.home_tile.select(HomeMode::Icon))),
                (tr("Hide when idle"), tile.mode == HomeMode::Activity, Rc::new(|c| c.bar.home_tile.select(HomeMode::Activity))),
            ],
        );
        if tile.mode == HomeMode::Greeting {
            l.pick(
                tr("When idle"),
                "",
                &[
                    (tr("Greeting"), tile.idle == HomeIdle::Greeting, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Greeting)),
                    (tr("Date"), tile.idle == HomeIdle::Date, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Date)),
                    (tr("Clock"), tile.idle == HomeIdle::Clock, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Clock)),
                    (tr("Text"), tile.idle == HomeIdle::Custom, Rc::new(|c| c.bar.home_tile.idle = HomeIdle::Custom)),
                ],
            );
            if tile.idle == HomeIdle::Custom {
                l.field(tr("Custom text"), "", Field::HomeText, tr("Home"));
            }
            l.toggle(tr("Show name in greeting"), "", tile.show_name, |c| c.bar.home_tile.show_name ^= true);
        }
    } else {
        l.note(tr("Right-click Start to open Home. The row uses the space of the hidden tile."));
    }
    if matches!(tile.mode, HomeMode::Hidden | HomeMode::Activity) {
        l.pick(
            tr("Short alerts"),
            tr("Volume, codes and notifications"),
            &[
                (tr("System tray"), tile.transient == Popups::Tray, Rc::new(|c| c.bar.home_tile.transient = Popups::Tray)),
                (tr("Center"), tile.transient == Popups::Center, Rc::new(|c| c.bar.home_tile.transient = Popups::Center)),
                (tr("Off"), tile.transient == Popups::Off, Rc::new(|c| c.bar.home_tile.transient = Popups::Off)),
            ],
        );
    }
    if !matches!(tile.mode, HomeMode::Activity | HomeMode::Hidden) || tile.transient != Popups::Off {
        l.adjust(tr("Volume popup"), "", tile.volume_ms.into(), Control::VolumeTime, " ms");
    }
    l.toggle(tr("Show name in Home panel"), "", tile.panel_name, |c| c.bar.home_tile.panel_name ^= true);
    l.section(tr("Home activity on the bar"));
    l.toggle(tr("Music on the bar"), "", tile.player, |c| c.bar.home_tile.player ^= true);
    if tile.player && tile.mode != HomeMode::Activity {
        l.toggle(tr("Keep paused music"), "", tile.paused, |c| c.bar.home_tile.paused ^= true);
    }
    l.toggle(tr("Timer and focus on the bar"), "", tile.timer, |c| c.bar.home_tile.timer ^= true);
    l.toggle(tr("Upcoming events on the bar"), "", tile.events, |c| c.bar.home_tile.events ^= true);
    l.toggle(tr("T3 Code on the bar"), "", tile.agents, |c| c.bar.home_tile.agents ^= true);
    l.toggle(tr("Small changes"), tr("Caps Lock, Num Lock and another sound output show for a moment"), tile.changes, |c| c.bar.home_tile.changes ^= true);
    l.section(tr("What the pill opens"));
    l.toggle(tr("Music in Home panel"), "", cfg.home.media, |c| c.home.media ^= true);
    l.toggle(tr("Timer and focus in Home panel"), "", cfg.home.timer, |c| c.home.timer ^= true);
    l.toggle(tr("Stash in Home panel"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
    l.toggle(tr("To do in Home panel"), "", cfg.home.todo, |c| c.home.todo ^= true);
    l.toggle(tr("Notifications in Home panel"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
    l.toggle(tr("Calendar in Home panel"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
    l.section(tr("Timer and focus"));
    l.toggle(tr("Ring when the time is up"), "", cfg.home.ring, |c| c.home.ring ^= true);
    l.pick(tr("Quick timers"), tr("Minutes"), picks!(cfg.home.timers, home.timers; "3 – 10" => [3, 10], "5 – 15" => [5, 15], "10 – 30" => [10, 30], "20 – 60" => [20, 60]));
    l.pick(tr("Focus"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
    l.pick(tr("Break after focus"), tr("Starts by itself"), picks!(cfg.home.break_minutes, home.break_minutes; tr("Off") => 0, "5" => 5, "10" => 10, "15" => 15));
}

fn search_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Search"));
    l.pick(tr("Search the web with"), "", picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave));
    l.toggle(tr("Find files"), tr("Search file and folder names on local drives; no extra software"), cfg.search.files, |c| c.search.files ^= true);
    l.section(tr("Windows settings"));
    l.note(tr("Choose which Windows Settings groups appear in search results."));
    l.toggle(tr("System"), "", cfg.search.settings.system, |c| c.search.settings.system ^= true);
    l.toggle(tr("Bluetooth and devices"), "", cfg.search.settings.devices, |c| c.search.settings.devices ^= true);
    l.toggle(tr("Network and internet"), "", cfg.search.settings.network, |c| c.search.settings.network ^= true);
    l.toggle(tr("Personalization"), "", cfg.search.settings.personalization, |c| c.search.settings.personalization ^= true);
    l.toggle(tr("Apps"), "", cfg.search.settings.apps, |c| c.search.settings.apps ^= true);
    l.toggle(tr("Accounts"), "", cfg.search.settings.accounts, |c| c.search.settings.accounts ^= true);
    l.toggle(tr("Time & language"), "", cfg.search.settings.time, |c| c.search.settings.time ^= true);
    l.toggle(tr("Gaming"), "", cfg.search.settings.gaming, |c| c.search.settings.gaming ^= true);
    l.toggle(tr("Accessibility"), "", cfg.search.settings.accessibility, |c| c.search.settings.accessibility ^= true);
    l.toggle(tr("Privacy and security"), "", cfg.search.settings.privacy, |c| c.search.settings.privacy ^= true);
    l.toggle("Windows Update", "", cfg.search.settings.update, |c| c.search.settings.update ^= true);
    l.section(tr("Start"));
    l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
    l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
    l.pick(tr("App view"), "", picks!(cfg.search.apps_as, search.apps_as; tr("Grid") => AppsAs::Grid, tr("A–Z list") => AppsAs::List));
    l.section(tr("Good to know"));
    l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
}

fn tray_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    let t = &cfg.tray;
    l.section(tr("Tray icons"));
    l.pick(tr("Position"), "", picks!(t.align_right, tray.align_right; tr("With taskbar") => false, tr("Right edge") => true));
    l.toggle(tr("Show hidden icons button"), "Win + B", t.chevron, |c| c.tray.chevron ^= true);
    l.pick(tr("Columns"), "", picks!(t.columns, tray.columns; "3" => 3, "4" => 4, "5" => 5, "6" => 6, "7" => 7, "8" => 8));
    l.button(tr("Show on the bar"), tr("Drag icons between the panel and the bar"), tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
    tray::icons(l);
    l.section(tr("Tray buttons"));
    l.toggle(tr("Keyboard layout"), "Win + Space", t.language, |c| c.tray.language ^= true);
    l.toggle(tr("Touch keyboard"), "", t.touch_keyboard, |c| c.tray.touch_keyboard ^= true);
    l.toggle(tr("Network"), "", t.network, |c| c.tray.network ^= true);
    l.toggle(tr("Volume"), tr("Middle-click to mute"), t.volume, |c| c.tray.volume ^= true);
    if t.volume {
        l.adjust(tr("Volume per scroll"), "", t.volume_step.into(), Control::VolumeStep, "%");
    }
    l.toggle(tr("Battery"), "", t.battery, |c| c.tray.battery ^= true);
    if t.battery {
        l.toggle(tr("Battery percentage"), "", t.battery_percent, |c| c.tray.battery_percent ^= true);
    }
    l.toggle(tr("Privacy indicators"), tr("Microphone, camera and location"), t.privacy, |c| c.tray.privacy ^= true);
    l.section(tr("Calendar and notifications"));
    l.toggle(tr("Date and time"), "", t.clock, |c| c.tray.clock ^= true);
    if t.clock {
        l.pick(tr("Clock layout"), "", picks!(t.two_rows, tray.two_rows; tr("One row") => false, tr("Two rows") => true));
        l.toggle(tr("Show seconds"), "", t.seconds, |c| c.tray.seconds ^= true);
        tray::clock(l);
    }
    l.toggle(tr("Notification bell"), "Win + N", t.bell, |c| c.tray.bell ^= true);
    l.toggle(tr("Show desktop"), tr("Home button at the end of the status box"), t.show_desktop, |c| c.tray.show_desktop ^= true);
    if t.show_desktop {
        l.adjust(tr("Desktop corner width"), "", t.corner.into(), Control::Corner, " px");
    }
}

fn quick_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Quick settings tiles"));
    l.note(tr("Turn a tile off to remove it from Quick Settings. Turn it back on here to add it again."));
    l.note(tr("Hold and drag equal-sized Quick Settings controls to rearrange them."));
    for t in smooth_core::config::QuickTile::ALL {
        let label = match t {
            QuickTile::Quiet => tr("Quiet"),
            QuickTile::Focus => tr("Focus"),
            QuickTile::Theme => tr("Theme"),
            QuickTile::Screenshot => tr("Screenshot"),
            QuickTile::ColorPicker => tr("Colour picker"),
            QuickTile::NightLight => tr("Night light"),
            QuickTile::Cast => tr("Cast"),
            QuickTile::Accessibility => tr("Accessibility"),
            QuickTile::DarkMode => tr("System dark mode"),
            QuickTile::Airplane => tr("Airplane mode"),
            QuickTile::Hotspot => tr("Mobile hotspot"),
            QuickTile::Vpn => tr("VPN"),
            QuickTile::BatterySaver => tr("Battery saver"),
            QuickTile::Microphones => tr("Microphone mute"),
            QuickTile::Project => tr("Project"),
        };
        let t = *t;
        let on = cfg.quick.tiles.contains(&t);
        l.switch(label, "", on, Act::Set(Rc::new(move |c| c.quick.toggle(t))));
    }
    l.section(tr("Bluetooth devices"));
    if st.net.devices.is_empty() {
        l.note(tr("Pair a device in Windows to customize its name and icon."));
    } else {
        for device in &st.net.devices {
            let selected = st.editing_bluetooth.as_deref() == Some(device.id.as_str());
            l.button(
                device.name.as_str(),
                if device.connected { tr("Connected") } else { tr("Paired") },
                if selected { tr("Selected") } else { tr("Customize") },
                Act::BluetoothEdit(device.id.clone()),
            );
        }
        if let Some(id) = st.editing_bluetooth.as_deref() {
            let device = st.net.devices.iter().find(|d| d.id == id);
            let name = device.map_or_else(|| tr("Selected device").to_string(), |d| d.name.clone());
            let override_cfg = cfg.bluetooth.devices.get(id).cloned().unwrap_or_default();
            let placeholder = if override_cfg.label.is_empty() { name.as_str() } else { override_cfg.label.as_str() };
            l.field(&format!("{} · {}", tr("Custom name"), name), tr("Leave blank to use the Windows name"), Field::BluetoothLabel, placeholder);
            let icon = override_cfg.icon;
            let pick_icon = |i: BluetoothIcon| {
                let id = id.to_owned();
                Rc::new(move |c: &mut Config| c.bluetooth.devices.entry(id.clone()).or_default().icon = i) as Change
            };
            l.pick(
                tr("Device icon"),
                "",
                &[
                    (tr("Automatic"), icon == BluetoothIcon::Auto, pick_icon(BluetoothIcon::Auto)),
                    (tr("Mouse"), icon == BluetoothIcon::Mouse, pick_icon(BluetoothIcon::Mouse)),
                    (tr("Keyboard"), icon == BluetoothIcon::Keyboard, pick_icon(BluetoothIcon::Keyboard)),
                    (tr("Headphones"), icon == BluetoothIcon::Headphones, pick_icon(BluetoothIcon::Headphones)),
                    (tr("Speaker"), icon == BluetoothIcon::Speaker, pick_icon(BluetoothIcon::Speaker)),
                    (tr("Gamepad"), icon == BluetoothIcon::Gamepad, pick_icon(BluetoothIcon::Gamepad)),
                    (tr("Phone"), icon == BluetoothIcon::Phone, pick_icon(BluetoothIcon::Phone)),
                ],
            );
            let id = id.to_owned();
            let pin = |on| {
                let id = id.clone();
                Rc::new(move |c: &mut Config| c.bluetooth.devices.entry(id.clone()).or_default().pinned = on) as Change
            };
            l.pick(tr("Pin device"), tr("Keep it at the top of the Bluetooth list"), &[(tr("Off"), !override_cfg.pinned, pin(false)), (tr("On"), override_cfg.pinned, pin(true))]);
        }
    }
}

fn alerts_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Notifications"));
    l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
    l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
    l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
    l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
    l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
    l.toggle(tr("Downloads"), tr("A file waits in the pill once it is complete, to be opened or dragged away"), cfg.alerts.downloads, |c| c.alerts.downloads ^= true);
    l.section(tr("From other programs"));
    for id in &cfg.alerts.muted {
        let k = id.clone();
        l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
    }
    if st.notes_denied {
        l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
    }
    l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
}

fn keys_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Taken over from Windows"));
    l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+N, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
    l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
    l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
    l.toggle("Win+V", if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") }, cfg.general.clips_key, |c| {
        c.general.clips_key ^= true
    });
    // Ctrl + Alt + a number used to live on the old Rules page; it belongs with shortcuts.
    l.section(tr("Ctrl + Alt shortcuts"));
    l.note(tr("Ctrl + Alt + a number. 0 turns the shortcut off."));
    if !st.missed_keys.is_empty() {
        l.note(&format!("{} · {:?}", tr("Shortcut in use"), st.missed_keys));
    }
    let r = &cfg.context;
    for name in std::iter::once("").chain(cfg.presets.keys().map(String::as_str)) {
        let current = if name.is_empty() { r.home_key } else { r.shortcuts.get(name).copied().unwrap_or_default() };
        let Some(mut q) = l.row(if name.is_empty() { "Home" } else { name }, "", 365.0) else {
            continue;
        };
        let choices: Vec<_> = (0..=9)
            .map(|k| {
                let key = name.to_owned();
                let act = Act::Set(Rc::new(move |c| {
                    let rule = &mut c.context;
                    if rule.home_key == k {
                        rule.home_key = 0;
                    }
                    rule.shortcuts.retain(|_, v| *v != k);
                    if key.is_empty() {
                        rule.home_key = k;
                    } else {
                        rule.shortcuts.insert(key.clone(), k);
                    }
                }));
                (k.to_string(), current == k, act)
            })
            .collect();
        l.ui.segments(q.cut_right(360.0).center(360.0, 32.0), &choices);
    }
    l.section(tr("All shortcuts"));
    for (k, t) in [
        ("Win", tr("Start and search")),
        ("Win + 1…9", tr("Open or switch to an app on the bar")),
        ("Win + Shift + 1…9", tr("New window of that app")),
        ("Win + A", tr("Quick settings")),
        ("Win + B", tr("Apps in the background")),
        ("Win + N", tr("Notifications")),
        ("Win + Space", tr("Keyboard layout")),
        ("Win + V", tr("What you copied")),
        ("Win + Ctrl + V", tr("Sound")),
        ("Alt + Tab", tr("Switch windows")),
        ("Ctrl + ↵", tr("Open a result as administrator")),
        ("Esc", tr("Close")),
    ] {
        if let Some(q) = l.row(t, "", 190.0) {
            let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
            let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
            l.ui.p.fill(r, 8.0, l.ui.c.track);
            l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
        }
    }
    l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
}

fn ai_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Where the numbers come from"));
    match st.found.t3 {
        Some(n) => {
            let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
            l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
        }
        None => {
            l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
        }
    }
    if st.claude_ready {
        l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
    } else {
        l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
    }
    l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
    l.section("Antigravity");
    l.switch(tr("Antigravity limits"), tr("Read model quotas with the installed agy CLI"), cfg.ai.antigravity, Act::Antigravity(!cfg.ai.antigravity));
    if cfg.ai.antigravity {
        let status = if st.antigravity_busy {
            tr("Checking Antigravity quotas")
        } else if let Some(error) = st.antigravity_error.as_deref() {
            error
        } else if st.antigravity_plan.is_some() {
            tr("Antigravity quotas updated")
        } else {
            tr("Waiting for a quota check")
        };
        l.button("Antigravity", status, tr("Refresh"), Act::RefreshAntigravity);
    }
    for (i, s) in cfg.ai.sources.iter().enumerate() {
        let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
        let sub = match st.found.own.get(i) {
            Some(0) => tr("No limits in there").to_string(),
            Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
            None => String::new(),
        };
        let gone = s.clone();
        l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
    }
    l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
    l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
    if !st.accounts.is_empty() {
        l.section(tr("Accounts"));
        for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
            let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
            let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
            let to = |s: Seat| -> Change {
                let id = p.id.clone();
                Rc::new(move |c: &mut Config| {
                    c.ai.accounts.insert(id.clone(), s);
                })
            };
            l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
        }
    }
    l.section(tr("On the bar"));
    l.pick(
        tr("How much to show"),
        tr("A click always shows everything"),
        picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
    );
    l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
    l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
    if cfg.ai.detail != Detail::Rings {
        l.toggle(tr("Time until reset"), "", cfg.bar.widgets.reset_time, |c| c.bar.widgets.reset_time ^= true);
    }
    l.toggle(tr("Hide without data"), "", cfg.bar.widgets.hide_ai, |c| c.bar.widgets.hide_ai ^= true);
    l.button(tr("Tile on the bar"), tr("Visibility, size and placement of the AI tile"), tr("Configure"), Command::Widget(Island::Ai).into());
    l.section(tr("Notifications"));
    l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
    l.pick(
        tr("Agents"),
        if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
        picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
    );
}

fn feeds_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Weather"));
    match &cfg.weather.town {
        Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
        None => {
            l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
            for t in st.towns.iter().take(6) {
                l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
            }
        }
    }
    l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
    l.section(tr("Calendars"));
    for (i, u) in cfg.feeds.calendars.iter().enumerate() {
        l.button(
            &short_url(u),
            tr("Refreshes every half hour"),
            tr("Remove"),
            Act::Set(Rc::new(move |c| {
                if i < c.feeds.calendars.len() {
                    c.feeds.calendars.remove(i);
                }
            })),
        );
    }
    l.field(tr("Add a calendar"), tr("Private .ics address or local .ics file path"), Field::Calendar, "https://… or C:\\calendar.ics");
    l.section(tr("Accounts"));
    l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
}

fn privacy_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Presentation"));
    l.toggle(tr("Presentation mode"), tr("Hide names, previews, alerts and codes"), cfg.context.presentation, |c| c.context.presentation ^= true);
    if !cfg.context.presentation {
        l.button(tr("Presentation mode"), "15 s", tr("Preview"), Command::TestPresentation.into());
    }
    l.section(tr("What stays here"));
    l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere. Login codes are forgotten when Smooth Plus closes, unless you pin one."));
    l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
    // Things can also be dragged there while copying is not remembered.
    l.pick(tr("Forget copied things after"), tr("What you keep stays"), picks!(cfg.feeds.forget_days, feeds.forget_days; tr("Never") => 0, tr("1 day") => 1, tr("1 week") => 7, tr("1 month") => 30));
    l.section(tr("What goes online"));
    if cfg!(feature = "msi") {
        l.note(tr("Optional online features include weather, calendars, GitHub activity, web searches and custom usage limits."));
    } else {
        l.note(tr("The update server is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
    }
    l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
}

fn general_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Basics"));
    l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Tiếng Việt" => Lang::Vi, "Polski" => Lang::Pl));
    if !cfg.context.presentation {
        l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
    }
    l.pick(tr("Interface size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
    l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
    l.section("Windows");
    l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
}

fn about_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(smooth_core::APP);
    let u = &st.update;
    let title = format!("{} {}", tr("Version"), Version::own());
    let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
    match (&u.stage, u.newer()) {
        (Stage::Fetching(v), _) => l.progress(&title, &format!("{} {}%", tr("Fetching the new version"), (v * 100.0).round() as i32), *v),
        (Stage::Ready, _) => l.progress(&title, tr("Starting it"), 1.0),
        (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
        (Stage::Failed(e), None) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
        (Stage::Failed(e), Some(_)) => l.button(&title, e, tr("Try again"), Act::Update),
        (_, Some(r)) => l.button(&title, &tr("Smooth Plus {} is here").replace("{}", &r.version.to_string()), tr("Update now"), Act::Update),
        (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
        (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
    }
    if !cfg!(feature = "msi") {
        l.toggle(tr("Look for new versions"), tr("Asks the update server a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
    }
    l.button("GitHub Releases", tr("Download the latest installer directly if updating fails"), tr("Download"), Act::Url("https://github.com/Z-n1ght/smooth-plus/releases".into()));
    l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
    l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
    l.button(tr("Uninstall"), tr("Remove Smooth Plus from this computer"), tr("Uninstall"), Act::UninstallSelf);
    l.section(tr("Reset"));
    l.button(tr("Reset all settings"), tr("Appearance, layout, tray and rules"), tr("Reset"), Act::Open(What::Menu(Menu::Reset(Page::Overview))));
}

fn diagnostics_rows(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Startup"));
    l.note(if st.autostart { tr("Enabled") } else { tr("Disabled") });
    l.section(tr("Taskbar reservation"));
    let reserve = if cfg.bar.hide == Hide::Never && cfg.bar.reserve_space { tr("Reserved") } else { tr("Not reserved") };
    l.note(reserve);
    l.section(tr("Displays and DPI"));
    if st.displays.is_empty() {
        l.note(tr("No display information available"));
    } else {
        for display in &st.displays {
            l.note(&format!("{} · {} × {} · {}%", display.name, display.screen.w, display.screen.h, (display.screen.scale * 100.0).round() as u32));
        }
    }
    l.section(tr("Resource sampling"));
    let ram = if st.stats.mem_total > 0 { format!("{:.0}%", st.stats.mem_used as f64 * 100.0 / st.stats.mem_total as f64) } else { tr("Unavailable").to_string() };
    l.note(&format!("CPU {:.0}% · RAM {ram}", st.stats.cpu * 100.0));
    l.note(&format!("{} {}", tr("Sample interval"), cfg.bar.widgets.interval));
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn action_buttons_stay_aligned_when_the_row_is_clipped() {
        let full = action_button_rect(rect(10.0, 100.0, 300.0, 56.0), "subtitle", 80.0);
        let clipped = action_button_rect(rect(10.0, 100.0, 300.0, 8.0), "subtitle", 80.0);
        assert_eq!(full, rect(230.0, 112.0, 80.0, 32.0));
        assert_eq!(clipped, full);
    }
    #[test]
    fn reset_keys_belong_to_one_page() {
        let mut seen = std::collections::HashMap::new();
        for p in Page::ALL {
            for key in keys_of(p) {
                if let Some(other) = seen.insert(*key, p) {
                    panic!("{key} is reset by both {other:?} and {p:?}");
                }
            }
        }
    }
    #[test]
    fn nested_reset_keys_only_change_their_field() {
        let cfg = Config::default();
        let mut changed = cfg.clone();
        changed.bar.widgets.reset_time = !cfg.bar.widgets.reset_time;
        changed.bar.widgets.hide_ai = !cfg.bar.widgets.hide_ai;
        changed.bar.widgets.interval = cfg.bar.widgets.interval.wrapping_add(1);
        let reset = changed.reset(&["bar.widgets.reset_time", "bar.widgets.hide_ai"]);
        assert_eq!(reset.bar.widgets.reset_time, cfg.bar.widgets.reset_time);
        assert_eq!(reset.bar.widgets.hide_ai, cfg.bar.widgets.hide_ai);
        assert_eq!(reset.bar.widgets.interval, changed.bar.widgets.interval);
    }
}
