//! Notification icons on the bar and their standalone, scrollable overflow.
use super::bar::Flow;
use super::quick::tray_icon;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Edge, StatusItem};
use smooth_core::i18n::tr;

const CELL: f32 = 40.0;
const PAD: f32 = 8.0;

/// Hidden system buttons keep the overflow reachable even when every native tray icon is pinned.
pub(super) fn arrow(st: &State, ctx: Ctx) -> bool {
    st.cfg.tray.chevron && (!super::system_tray::hidden_status(st).is_empty() || !st.tray_icons(ctx.w).overflow.is_empty())
}

/// The button that opens the hidden icons. It lives at the start of the status box.
pub(super) fn chevron(f: &mut Flow, st: &State, ctx: Ctx) {
    let icons = st.tray_icons(ctx.w);
    let draw = |ui: &mut Ui, r: smooth_core::Rect| {
        let title = tr("Hidden icons");
        let index = ui.out.spots.len();
        let at = ui.lifted(index, r.center(18.0, 18.0));
        let s = ui.spot(r.center(32.0, 32.0), title, 12.0, Act::Toggle(What::Overflow));
        s.tip = Some(title.into());
        s.detail = icons.overflow.len().to_string();
        s.alt = Act::Goto(Page::TrayAlerts, 0);
        s.drag = Some(super::system_tray::status_drag(StatusItem::Overflow));
        let draw = match st.edge(ctx.monitor) {
            Edge::Bottom => Drawn::Chevron(true),
            Edge::Top => Drawn::Chevron(false),
            Edge::Left => Drawn::Glyph(g::RIGHT, 12.0, ui.c.text),
            Edge::Right => Drawn::Glyph(g::LEFT, 12.0, ui.c.text),
        };
        ui.out.sprites.push(Sprite { key: "overflow".into(), r: at, draw, magnify: false });
    };
    f.add(32.0, draw);
}

/// Pinned notification icons shown on the bar.
pub(super) fn pins(f: &mut Flow, st: &State, ctx: Ctx) {
    let icons = st.tray_icons(ctx.w);
    let cell = st.cfg.tray.cell();
    for i in icons.visible {
        f.add(cell, |ui, r| super::quick::bar_tray_icon(ui, i, r.center(cell, 32.0)));
    }
}

/// The tray as an island of its own (kept for the views that still show it on its own).
pub(super) fn bar(f: &mut Flow, st: &State, ctx: Ctx) {
    let icons = st.tray_icons(ctx.w);
    let arrow = arrow(st, ctx);
    if !arrow && icons.visible.is_empty() {
        return;
    }
    f.gap(5.0);
    if arrow && !st.cfg.tray.arrow_last {
        chevron(f, st, ctx);
    }
    pins(f, st, ctx);
    if arrow && st.cfg.tray.arrow_last {
        chevron(f, st, ctx);
    }
    f.gap(5.0);
}

pub(crate) fn count(st: &State, ctx: Ctx) -> usize {
    st.tray_icons(ctx.w).overflow.len() + super::system_tray::hidden_status(st).len()
}

fn grid(st: &State, ctx: Ctx) -> (usize, f32) {
    let count = count(st, ctx);
    let columns = st.cfg.tray.columns.min(count.max(1)).min(((ctx.w - 32.0) / CELL) as usize).max(1);
    (columns, count.div_ceil(columns) as f32 * CELL)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let (columns, height) = grid(st, ctx);
    if height == 0.0 {
        return (188.0, 60.0);
    }
    (2.0 * PAD + CELL * columns as f32, (2.0 * PAD + height.min(st.cfg.tray.rows as f32 * CELL)).min((ctx.h - 100.0).max(56.0)))
}

pub fn draw(ui: &mut Ui) {
    let (_, height) = grid(ui.st, ui.ctx);
    let a = ui.p.area().inset(PAD, PAD);
    if height == 0.0 {
        ui.center(tr("Drop an icon here"), a, 13.0, 400, ui.c.dim);
    } else {
        ui.out.body = Some((a, height));
    }
}

pub fn body(ui: &mut Ui) {
    let mut a = ui.p.area();
    let (columns, _) = grid(ui.st, ui.ctx);
    let overflow = ui.st.tray_icons(ui.ctx.w).overflow.clone();
    let hidden = super::system_tray::hidden_status(ui.st);
    let total = overflow.len() + hidden.len();
    let mut k = 0;
    while k < total {
        let row = a.cut_top(CELL);
        for cell in row.columns(columns, 0.0) {
            if k >= total {
                break;
            }
            if k < overflow.len() {
                tray_icon(ui, overflow[k], cell.center(38.0, 38.0));
            } else {
                let at = k - overflow.len();
                super::system_tray::status_cell(ui, hidden[at], cell.center(38.0, 38.0));
            }
            k += 1;
        }
    }
}
