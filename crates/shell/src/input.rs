//! The mouse and the keyboard.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::overlay::{Cargo, Panel, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke};
use crate::ui::Role;
use crate::uia::Ask;
use crate::views::topic;
use crate::win::{self, Button, Ev};
use smooth_core::config::{Bar, Island};
use smooth_core::edit::{Move, TextBox};
use smooth_core::i18n::tr;
use smooth_core::layout::{drop_index, move_item, IslandDrag};
use smooth_core::{rect, Rect};
use smooth_platform::{audio, clipboard, keys, util, wins};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// What the held mouse button is doing. Screens are given by their input window.
pub enum Grab {
    None,
    /// Pressed on a place; it counts when released on the same one.
    Press {
        win: isize,
        slot: Slot,
        place: Place,
        label: String,
        button: Button,
        x: f32,
        y: f32,
        drag: Option<String>,
        take: Option<u64>,
    },
    /// The physical corner stays usable when the status island has grown into a panel.
    Desktop,
    /// The slider and its box, and whether it is one of the thick ones.
    Slide(Slide, Rect, bool),
    /// Holding the volume button and dragging sideways: left is quieter, right is louder.
    Volume {
        win: isize,
        slot: Slot,
        place: Place,
        x: f32,
        y: f32,
        start: f32,
        muted: bool,
        adjust_only: bool,
        moved: bool,
    },
    Text(Field, Slot),
    /// Reorder Start pins without touching the Dock's pins or launching the app.
    StartPin {
        id: String,
        win: isize,
    },
    /// Reordering equal-sized Quick Settings controls by dragging.
    QuickReorder {
        win: isize,
        source: String,
        target: Option<String>,
    },
    /// An app being moved along the bar.
    App {
        id: String,
        win: isize,
        initial: Vec<String>,
        from_menu: bool,
    },
    Island,
    /// Moving a whole tile by its row in Settings.
    Row(Island, isize),
    Tray {
        key: String,
        opened: bool,
        picture: Option<std::rc::Rc<smooth_compose::Bitmap>>,
    },
    /// A window hanging on the pointer by its picture.
    Window,
    /// The music player dragged between its island and the place beside the search box.
    Media {
        win: isize,
        /// Started from the docked player, so letting go outside it puts the island back.
        docked: bool,
    },
}

/// Pointer travel that turns a click into a drag.
const APP_DRAG: f32 = 5.0;
const ISLAND_DRAG: f32 = 9.0;
/// Sideways travel on the volume button: a few pixels before it counts as a drag, and the full range in pixels.
const VOLUME_DRAG_START: f32 = 16.0;
const VOLUME_DRAG_RANGE: f32 = 200.0;
const TAKE_DRAG: f32 = 6.0;
/// A click on a preview may be a hurried one.
const WINDOW_DRAG: f32 = 14.0;
/// How far one notch of the wheel scrolls.
const NOTCH: f32 = 92.0;
/// Shortest time between steps while Alt+Tab is held down, instead of following the full key repeat rate.
const SWITCH_HOLD: Duration = Duration::from_millis(140);

impl App {
    fn index(&self, win: isize) -> Option<usize> {
        self.screens.iter().position(|s| s.input == win)
    }

    pub fn input(&mut self, e: Ev) {
        match e {
            Ev::Move(h, x, y) => self.moved(h, x, y),
            Ev::Leave(h) => {
                // Automatic checks only pretend to have a pointer, so Windows says it is not here.
                if matches!(self.grab, Grab::None) && !self.run.hands_off {
                    if let Some(n) = self.index(h) {
                        self.point(n, None);
                    }
                }
            }
            Ev::Press(h, b, x, y) => self.press(h, b, x, y),
            Ev::Release(h, b, x, y) => self.release(h, b, x, y),
            // Letting go ourselves also reports this, perhaps after the next press.
            Ev::Lost if !win::captured() => self.let_go(),
            Ev::Wheel(h, d, x, y) => self.wheel(h, d, x, y),
            Ev::Key(k) => self.key_down(k),
            Ev::Char(c) => self.typed(c),
            Ev::Ime(ime) => self.ime(ime),
            _ => {}
        }
    }

    // The mouse.

    /// The pointer moved on screen `n`; if the bar is away, see whether it is being called.
    fn at_the_edge(&mut self, n: usize) {
        // A full-screen game or app keeps the edge to itself. Only over a movie does the edge bring the dock out.
        if self.screens[n].side == Side::Here || self.waiting(Tick::Reveal) || !self.edge_ok(self.screens[n].m.id) {
            return;
        }
        let (x, y) = self.screens[n].point(self.last.0 - self.screens[n].m.x, self.last.1 - self.screens[n].m.y);
        let along = if self.st.edge(self.screens[n].m.id).vertical() { y } else { x };
        self.screens[n].touched(&self.st, self.motion, along);
        self.after(Tick::Reveal, 30);
    }
    fn track_quick_reorder(&mut self, n: usize, x: f32, y: f32) {
        let source = match &self.grab {
            Grab::QuickReorder { source, .. } => source.clone(),
            _ => return,
        };
        let target = self.screens[n]
            .hit(&self.st, x, y)
            .filter(|(slot, _)| *slot == Slot::Pop)
            .and_then(|(slot, place)| place.and_then(|p| self.screens[n].spot(slot, p)))
            .and_then(|(spot, _)| spot.drag.clone())
            .filter(|key| can_reorder_quick(&source, key));
        if let Grab::QuickReorder { target: current, .. } = &mut self.grab {
            *current = target;
        }
    }
    fn reorder_quick(&mut self, source: &str, target: &str) {
        if source == target || !same_quick_size(source, target) {
            return;
        }
        if let (Some(from), Some(to)) = (quick_tile(source), quick_tile(target)) {
            self.set(|c| {
                if let (Some(a), Some(b)) = (c.quick.tiles.iter().position(|t| *t == from), c.quick.tiles.iter().position(|t| *t == to)) {
                    c.quick.tiles.swap(a, b);
                }
            });
        } else if let (Some(from), Some(to)) = (quick_slider(source), quick_slider(target)) {
            self.set(|c| {
                if let (Some(a), Some(b)) = (c.quick.sliders.iter().position(|t| *t == from), c.quick.sliders.iter().position(|t| *t == to)) {
                    c.quick.sliders.swap(a, b);
                }
            });
        } else if let (Some(from), Some(to)) = (quick_card(source), quick_card(target)) {
            self.set(|c| {
                if let (Some(a), Some(b)) = (c.quick.cards.iter().position(|t| *t == from), c.quick.cards.iter().position(|t| *t == to)) {
                    c.quick.cards.swap(a, b);
                }
            });
        }
    }
    fn moved(&mut self, h: isize, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        let pos = (self.screens[n].m.x + x, self.screens[n].m.y + y);
        self.last = pos;
        if self.switch_cursor.is_some() && pointer_moved(&mut self.switch_cursor, pos) && matches!(self.hover, Some((_, Slot::Sheet, _))) {
            // Re-evaluate hover if a synthetic move already cached the spot under the still cursor.
            self.hover = None;
        }
        if matches!(self.grab, Grab::Window) {
            return self.haul();
        }
        self.at_the_edge(n);
        let (x, y) = self.screens[n].point(x, y);
        match &self.grab {
            Grab::None => {
                self.point(n, Some((x, y)));
                self.point_clip();
            }
            Grab::Press { slot, place, x: px, y: py, take: Some(id), button: Button::Left, .. } => {
                if (x - px).hypot(y - py) > TAKE_DRAG {
                    let (id, slot, place, scale) = (*id, *slot, *place, self.screens[n].scale);
                    self.grab = Grab::None;
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                    self.point(n, None);
                    self.take_out(id, scale);
                }
            }
            Grab::Press { slot, place, x: px, y: py, drag, button, .. } => {
                let far = (x - px).hypot(y - py);
                if *button != Button::Left {
                    return;
                }
                match (slot, drag.clone()) {
                    (Slot::Sheet | Slot::Pop, Some(key)) if far > APP_DRAG && key.starts_with(crate::views::start::PIN_DRAG) && self.panel() == Some(&What::Start) => {
                        let (slot, place) = (*slot, *place);
                        let id = key[crate::views::start::PIN_DRAG.len()..].to_string();
                        self.hide_tip();
                        self.feel(n, slot, place, None);
                        util::pressed(VK_ESCAPE);
                        self.grab = Grab::StartPin { id: id.clone(), win: h };
                        self.st.start_drag = Some((id, None));
                        self.drag_start_pin(n, x, y);
                    }
                    (Slot::Pop, Some(key)) if far > APP_DRAG && self.panel() == Some(&What::Widget(Island::Apps)) => {
                        let place = *place;
                        self.feel(n, Slot::Pop, place, None);
                        self.hide_tip();
                        self.grab = Grab::App { id: key, win: h, initial: self.st.order.clone(), from_menu: true };
                    }
                    (Slot::Pop, Some(key))
                        if far > APP_DRAG
                            && self.panel() == Some(&What::Quick(Quick::Main))
                            && (key.starts_with("quick-tile:") || key.starts_with("quick-slider:") || key.starts_with("quick-card:")) =>
                    {
                        let (slot, place) = (*slot, *place);
                        self.hide_tip();
                        self.feel(n, slot, place, None);
                        self.grab = Grab::QuickReorder { win: h, source: key, target: None };
                        self.track_quick_reorder(n, x, y);
                    }
                    (Slot::Bar(Island::Status | Island::Tray) | Slot::Pop, Some(key)) if far > APP_DRAG => {
                        let (slot, place) = (*slot, *place);
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        let opened = matches!(slot, Slot::Bar(Island::Status | Island::Tray)) && self.panel() != Some(&What::Overflow);
                        if opened {
                            self.open(What::Overflow, Some(self.screens[n].m.id), None);
                        }
                        self.grab = Grab::Tray { key, opened, picture: None };
                        self.drag_tray(n, x, y);
                    }
                    (Slot::Bar(Island::Apps), Some(key)) if key == crate::views::bar::MEDIA_DRAG && far > APP_DRAG => {
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Bar(Island::Apps), place, None);
                        self.grab = Grab::Media { win: h, docked: true };
                        self.dirty |= topic::VIEW;
                    }
                    (Slot::Bar(Island::Apps), Some(key)) if far > APP_DRAG => {
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Bar(Island::Apps), place, None);
                        self.grab = Grab::App { id: key, win: h, initial: self.st.order.clone(), from_menu: false };
                        self.drag_app(n, x);
                    }
                    (Slot::Sheet, None) if far > APP_DRAG => {
                        let place = *place;
                        let Some(Act::Arrange(item)) = self.screens[n].spot(Slot::Sheet, place).map(|s| &s.0.act) else { return };
                        let item = *item;
                        self.hide_tip();
                        self.feel(n, Slot::Sheet, place, None);
                        self.grab = Grab::Row(item, h);
                        self.drag_row(n, item, x, y);
                    }
                    (Slot::Bar(Island::Media), None) if far > ISLAND_DRAG && self.pressed_media() == Some(h) && self.pressed_tile() != Some(h) => {
                        let (slot, place) = (*slot, *place);
                        let screen = &self.screens[n];
                        let row = screen.bar.iter().filter(|(kind, _)| *kind != Island::Pill || self.st.home_in_row()).map(|(kind, s)| (*kind, s.rect));
                        let Some(mut drag) = IslandDrag::new(Island::Media, row, *px, self.st.tray_right(screen.m.id)) else { return };
                        drag.move_pointer(x);
                        self.st.arranging = None;
                        self.shown.held = Some((screen.m.id, drag));
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        if self.soft {
                            self.close(false);
                        }
                        self.grab = Grab::Media { win: h, docked: false };
                        self.dirty |= topic::VIEW;
                    }
                    (Slot::Bar(i), None) if far > ISLAND_DRAG && self.pressed_tile() == Some(h) => {
                        let (slot, place) = (*slot, *place);
                        let screen = &self.screens[n];
                        let second = screen.ctx.second_row(*i);
                        let row = screen.bar.iter().filter(|(kind, _)| screen.ctx.second_row(*kind) == second && (*kind != Island::Pill || self.st.home_in_row())).map(|(kind, s)| (*kind, s.rect));
                        let vertical = self.st.edge(screen.m.id).vertical();
                        let Some(mut drag) =
                            (if vertical { IslandDrag::new_vertical(*i, row, *py, self.st.tray_right(screen.m.id)) } else { IslandDrag::new(*i, row, *px, self.st.tray_right(screen.m.id)) })
                        else {
                            return;
                        };
                        drag.move_pointer(if vertical { y } else { x });
                        self.st.arranging = None;
                        self.shown.held = Some((screen.m.id, drag));
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        if self.soft {
                            self.close(false);
                        }
                        self.grab = Grab::Island;
                        self.dirty |= topic::VIEW;
                    }
                    (Slot::Pop, None) if far > WINDOW_DRAG && matches!(self.panel(), Some(What::Windows(_))) => {
                        let (place, px, py) = (*place, *px, *py);
                        let Some((Act::Window(win), r)) = self.screens[n].spot(Slot::Pop, place).map(|(s, r)| (s.act.clone(), r)) else { return };
                        let home = self.screens[n].nest(&self.st).unwrap_or_default();
                        self.feel(n, Slot::Pop, place, None);
                        self.close(false);
                        self.point(n, None);
                        // An earlier press does not count.
                        util::pressed(VK_ESCAPE);
                        self.grab = Grab::Window;
                        self.shown.cargo = Some(Cargo { win, at: self.last, grip: (px - r.x, py - r.y), home, to: None });
                        self.haul();
                    }
                    _ => {}
                }
            }
            Grab::QuickReorder { win, .. } if *win == h => self.track_quick_reorder(n, x, y),
            Grab::Slide(s, r, thick) => {
                let source = quick_slider_key(s);
                let target = self.screens[n]
                    .hit(&self.st, x, y)
                    .filter(|(slot, _)| *slot == Slot::Pop)
                    .and_then(|(slot, place)| place.and_then(|p| self.screens[n].spot(slot, p)))
                    .and_then(|(spot, _)| spot.drag.clone());
                if let (Some(source), Some(target)) = (source, target) {
                    if can_reorder_quick(&source, &target) {
                        self.grab = Grab::QuickReorder { win: h, source, target: Some(target) };
                        self.track_quick_reorder(n, x, y);
                        return;
                    }
                }
                let (s, r, thick) = (s.clone(), *r, *thick);
                self.slide(&s, r, thick, x);
            }
            Grab::Volume { .. } => {
                let (win, slot, place, px, py, start, muted, adjust_only, moved) = match &self.grab {
                    Grab::Volume { win, slot, place, x, y, start, muted, adjust_only, moved } => (*win, *slot, *place, *x, *y, *start, *muted, *adjust_only, *moved),
                    _ => return,
                };
                if win != h {
                    return;
                }
                let (dx, dy) = (x - px, y - py);
                let over_target = self.screens[n].hit(&self.st, x, y).is_some_and(|(slot, place)| {
                    slot == Slot::Pop && self.panel() == Some(&What::Overflow)
                        || place
                            .and_then(|p| self.screens[n].spot(slot, p))
                            .and_then(|(s, _)| s.drag.as_deref())
                            .and_then(crate::views::system_tray::status_from_drag)
                            .is_some_and(|item| item != smooth_core::config::StatusItem::Volume)
                });
                if volume_moves_icon(dx, dy, self.st.edge(self.screens[n].m.id), over_target, adjust_only) {
                    // Moving a button must not leave behind an accidental volume/mute change.
                    self.restore_drag_volume(start, muted);
                    self.hide_tip();
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                    let key = crate::views::system_tray::status_drag(smooth_core::config::StatusItem::Volume);
                    let opened = self.panel() != Some(&What::Overflow);
                    if opened {
                        self.open(What::Overflow, Some(self.screens[n].m.id), None);
                    }
                    self.grab = Grab::Tray { key, opened, picture: None };
                    self.drag_tray(n, x, y);
                    return;
                }
                if !moved && dx.abs() < VOLUME_DRAG_START {
                    return;
                }
                if let Grab::Volume { moved: m, .. } = &mut self.grab {
                    *m = true;
                }
                // Relative to where the press started: left from there is quieter, right is louder.
                let v = (((start + dx / VOLUME_DRAG_RANGE).clamp(0.0, 1.0)) * 100.0).round() / 100.0;
                if (v - self.st.sound.volume).abs() > 0.004 || (v > 0.0 && self.st.sound.muted) {
                    self.slide_to(&Slide::Volume, v);
                    self.volume_shown();
                }
            }
            Grab::Text(f, slot) => {
                let (f, slot) = (*f, *slot);
                self.place_caret(n, slot, f, x, true);
            }
            Grab::StartPin { .. } => self.drag_start_pin(n, x, y),
            Grab::QuickReorder { .. } => {}
            Grab::Tray { .. } => self.drag_tray(n, x, y),
            Grab::App { from_menu: true, .. } => {
                if self.screens[n].island(Island::Apps).is_some_and(|r| r.contains(x, y)) {
                    self.drag_app(n, x);
                }
            }
            Grab::App { .. } => self.drag_app(n, x),
            Grab::Row(item, _) => self.drag_row(n, *item, x, y),
            Grab::Island => {
                if util::pressed(VK_ESCAPE) {
                    win::capture(None);
                    return self.let_go();
                }
                if let Some((_, drag)) = self.shown.held.as_mut() {
                    let along = if self.st.edge(self.screens[n].m.id).vertical() { y } else { x };
                    drag.move_pointer(along);
                    self.dirty |= topic::VIEW;
                }
            }
            Grab::Window | Grab::Desktop => {}
            Grab::Media { docked, .. } => {
                if !docked {
                    if util::pressed(VK_ESCAPE) {
                        win::capture(None);
                        return self.let_go();
                    }
                    if let Some((_, drag)) = self.shown.held.as_mut() {
                        drag.move_pointer(x);
                        self.dirty |= topic::VIEW;
                    }
                }
            }
        }
    }

    fn drag_start_pin(&mut self, n: usize, x: f32, y: f32) {
        if util::pressed(VK_ESCAPE) || self.panel() != Some(&What::Start) {
            win::capture(None);
            self.let_go();
            return;
        }
        let target = self.screens[n]
            .hit(&self.st, x, y)
            .and_then(|(slot, place)| self.screens[n].spot(slot, place?))
            .and_then(|(spot, _)| spot.drag.as_deref()?.strip_prefix(crate::views::start::PIN_DRAG).map(str::to_string));
        if let Some((_, over)) = &mut self.st.start_drag {
            if *over != target {
                *over = target;
                self.dirty |= topic::VIEW;
            }
        }
    }

    fn pressed_tile(&self) -> Option<isize> {
        let Grab::Press { win, slot: slot @ Slot::Bar(i), button: Button::Left, drag: None, take: None, .. } = self.grab else { return None };
        if self.st.cfg.bar.lock_order || self.st.cfg.bar.locked(i) || (i.system() && self.index(win).is_some_and(|n| self.st.tray_right(self.screens[n].m.id))) {
            return None;
        }
        self.is_island(self.index(win)?, slot).then_some(win)
    }

    /// The music player can always be dragged to the search box, even while the bar order is locked.
    fn pressed_media(&self) -> Option<isize> {
        let Grab::Press { win, slot: Slot::Bar(Island::Media), button: Button::Left, drag: None, take: None, .. } = self.grab else { return None };
        let n = self.index(win)?;
        if self.st.edge(self.screens[n].m.id).vertical() || !self.st.cfg.bar.search_shown(self.screens[n].ctx.w) || !self.is_island(n, Slot::Bar(Island::Media)) {
            return None;
        }
        Some(win)
    }

    /// A non-activating bar can miss mouse messages in a gap even before the first move.
    pub fn track_tile_drag(&mut self) {
        if let Grab::Row(item, win) = self.grab {
            return self.scroll_rows(item, win);
        }
        let win = match &self.grab {
            Grab::Media { win, docked: true } => Some(*win),
            _ => match &self.shown.held {
                Some((id, _)) => self.screen(*id).map(|s| s.input),
                None => self.pressed_tile().or_else(|| self.pressed_media()),
            },
        };
        let Some(win) = win else { return };
        let Some(n) = self.index(win) else { return self.let_go() };
        let screen = &self.screens[n];
        let (x, y) = self.pointer();
        let (dx, dy) = (x - screen.m.x, y - screen.m.y);
        if util::pressed(VK_ESCAPE) {
            win::capture(None);
            self.let_go();
        } else if !win::primary_down() {
            self.release(win, Button::Left, dx, dy);
        } else {
            if self.last != (x, y) {
                self.moved(win, dx, dy);
            }
            self.after(Tick::TileDrag, 32);
        }
    }

    /// The full width of a row is a drop target, including its arrows and switch.
    /// Only scroll as far as the first or last movable row.
    fn row_at(&self, n: usize, x: f32, y: f32) -> Option<(Island, f32)> {
        let s = self.screens[n].surface(Slot::Sheet)?;
        let (area, _) = s.page.out.body?;
        let (x, y) = (x - s.rect.x, y - s.rect.y);
        if s.what != What::Settings(Page::Taskbar) || !area.contains(x, y) {
            return None;
        }
        let mut target = None;
        let mut by = 0.0;
        for p in s.page.order() {
            let Act::Arrange(item) = s.page.spot(p)?.act else { continue };
            let row = s.page.place(p)?;
            if row.contains(row.cx(), y) {
                target = Some(item);
            }
            if y < area.y + 24.0 && row.cy() < area.y {
                by = -12.0;
            } else if y > area.bottom() - 24.0 && row.cy() > area.bottom() {
                by = 12.0;
            }
        }
        target.map(|i| (i, by))
    }

    fn drag_row(&mut self, n: usize, item: Island, x: f32, y: f32) {
        let (target, by) = self.row_at(n, x, y).unwrap_or((item, 0.0));
        if by != 0.0 {
            self.after(Tick::TileDrag, 60);
        } else {
            self.cancel(Tick::TileDrag);
        }
        if self.st.arranging != Some((item, target)) {
            self.st.arranging = Some((item, target));
            self.dirty |= topic::VIEW;
        }
    }

    fn scroll_rows(&mut self, item: Island, win: isize) {
        let Some(n) = self.index(win) else { return self.let_go() };
        let screen = &self.screens[n];
        let (x, y) = screen.point(self.last.0 - screen.m.x, self.last.1 - screen.m.y);
        let Some((_, by)) = self.row_at(n, x, y) else { return };
        if by != 0.0 {
            let _ = self.screens[n].with(&self.st, self.motion, Slot::Sheet, |cx, s| s.page.scroll(cx, &s.what, by));
            self.drag_row(n, item, x, y);
        }
    }

    /// The window on the pointer follows it, and where it would go is marked.
    pub fn haul(&mut self) {
        let Some(mut c) = self.shown.cargo else { return };
        // The keyboard belongs to another program, so nobody tells us about its keys.
        self.later(Tick::Haul, 60);
        if util::pressed(VK_ESCAPE) || !wins::exists(c.win) {
            win::capture(None);
            return self.let_go();
        }
        c.at = self.last;
        let (x, y) = c.at;
        let glass = |s: &crate::overlay::Overlay| {
            let (x, y) = s.point(x - s.m.x, y - s.m.y);
            s.hit(&self.st, x, y).is_some()
        };
        let back = c.home.contains(x as f32, y as f32) || self.screens.iter().any(glass);
        c.to = if back { None } else { wins::landing(c.win, x, y) };
        self.shown.cargo = Some(c);
        if self.dirty == 0 {
            // Nothing else has changed, so there is no need to look at everything.
            self.aside();
            for s in &mut self.screens {
                if s.haul(&self.st, self.motion, Some(&c), 0).is_err() {
                    self.dirty |= topic::VIEW;
                }
            }
        }
    }
    fn drop_window(&mut self) {
        self.dirty |= topic::VIEW;
        let Some((win, to)) = self.shown.cargo.take().and_then(|c| Some((c.win, c.to?))) else { return };
        if wins::move_to(win, &to) {
            if !self.run.hands_off {
                wins::front(win);
            }
            self.after(Tick::Windows, 200);
        } else {
            self.say(tr("This window stays where it is"), tr("It runs as administrator, so Windows does not let others move it."));
        }
    }

    /// The pointer is at a point of screen `n`, or has left it.
    pub fn point(&mut self, n: usize, at: Option<(f32, f32)>) {
        let win = self.screens[n].input;
        let hit = at.and_then(|(x, y)| self.screens[n].hit(&self.st, x, y)).map(|(s, p)| (win, s, p));
        self.pointer = at.map(|(x, y)| (win, x, y));
        let over_apps = matches!(hit, Some((_, Slot::Bar(Island::Apps), _)));
        if hit == self.hover {
            if let (true, Some((x, y))) = (over_apps, at) {
                self.screens[n].lens_to(if self.st.edge(self.screens[n].m.id).vertical() { y } else { x });
            }
            return;
        }
        let was = std::mem::replace(&mut self.hover, hit);
        let spot = hit.and_then(|(_, s, p)| self.screens[n].spot(s, p?)).map(|(s, _)| s.clone());
        // Pointing at a window thumbnail switches to that window, so moving across the previews switches between them.
        if let Some(hwnd) = preview_switch(self.panel(), hit, spot.as_ref().map(|s| &s.act)) {
            if hwnd != self.st.active && wins::exists(hwnd) {
                wins::activate(hwnd);
                self.st.active = hwnd;
                self.dirty |= topic::APPS;
                self.after(Tick::Windows, 80);
            }
        }
        // The shared status box paints the pointed-at button lifted, so hovering between its buttons repaints it.
        let shared = |h: &Option<(isize, Slot, Option<Place>)>| matches!(h, Some((_, Slot::Bar(Island::Status | Island::Tray), _)));
        if shared(&was) || shared(&hit) {
            self.dirty |= topic::VIEW;
        }
        // Another surface than before: that one loses its highlight.
        if let Some((w, slot, _)) = was.filter(|w| hit.is_none_or(|h| (h.0, h.1) != (w.0, w.1))) {
            if let Some(k) = self.index(w) {
                let _ = self.screens[k].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, None));
                if let Slot::Bar(i) = slot {
                    self.screens[k].lift(&self.st, i, false, self.motion);
                }
                if slot == Slot::Bar(Island::Apps) {
                    self.screens[k].magnify(None, self.motion);
                }
            }
        }
        if let Some((_, slot, place)) = hit {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
            if let (Slot::Bar(i), true) = (slot, was.is_none_or(|w| (w.0, w.1) != (win, slot))) {
                self.screens[n].lift(&self.st, i, true, self.motion);
            }
            if over_apps && !matches!(was, Some((w, Slot::Bar(Island::Apps), _)) if w == win) {
                let vertical = self.st.edge(self.screens[n].m.id).vertical();
                self.screens[n].magnify(at.map(|a| if vertical { a.1 } else { a.0 }), self.motion);
            }
        }
        win::text_cursor(spot.as_ref().is_some_and(|s| s.role == Role::Field));
        // Pointing chooses in the switcher only after the cursor has moved.
        if let (Some(What::Switcher), Some(Act::Window(w))) = (self.panel(), spot.as_ref().map(|s| &s.act)) {
            if self.switch_cursor.is_none() {
                if let Some(i) = self.st.switch.iter().position(|x| x == w) {
                    self.switch_mouse = true;
                    if i != self.st.selected {
                        self.st.selected = i;
                        self.dirty |= topic::VIEW;
                    }
                }
            }
        }
        self.previews(hit, spot.map(|s| (s.act, s.tip)));
    }

    /// Enable Ctrl+Space while a track is available, except while Smooth itself has
    /// a text field or another keyboard control focused.
    pub(crate) fn sync_media_shortcut(&self) {
        let enabled = self.st.track.is_some() && self.st.field.is_none() && !self.st.bar_search && self.focus.is_none() && !self.run.trial;
        keys::MEDIA_CTRL_SPACE.store(enabled, Relaxed);
    }

    /// Tooltips, and pictures of an app's windows when pointing at it.
    fn previews(&mut self, hit: Option<(isize, Slot, Option<Place>)>, spot: Option<(Act, Option<String>)>) {
        self.hide_tip();
        if self.soft && capture_preserves_popup(spot.as_ref().map(|s| &s.0)) {
            self.cancel(Tick::Unhover);
            return;
        }
        // Whoever has just called the bar is still looking for something, not pointing at it.
        let calling = self.revealed.is_some() && self.screens.iter().any(|s| self.at_edge(s));
        let on_home = is_home_button(hit.map(|(_, slot, _)| slot), spot.as_ref().map(|s| &s.0));
        let rest = if calling {
            1000
        } else if on_home {
            HOME_HOVER_MS
        } else if matches!(spot, Some((Act::App(_), _))) {
            self.st.cfg.bar.buttons.hover_ms as u64
        } else {
            450
        };
        let windows = match &spot {
            Some((Act::App(id), _)) if matches!(hit, Some((_, Slot::Bar(_), _))) => self.st.tasks.iter().find(|t| t.id == *id).filter(|t| !t.windows.is_empty()).map(|t| t.id.clone()),
            _ => None,
        };
        if self.soft {
            let over_home = self.panel() == Some(&What::Home) && is_home_button(hit.map(|(_, slot, _)| slot), spot.as_ref().map(|s| &s.0));
            let over_it = over_home || matches!(hit, Some((_, s, _)) if s == Slot::Pop || matches!(s, Slot::Bar(i) if self.panel().and_then(crate::overlay::panel_owner) == Some(i)));
            match (&windows, self.panel()) {
                (Some(a), Some(What::Windows(b))) if a == b => self.cancel(Tick::Unhover),
                // From one app to the next without waiting.
                (Some(_), Some(What::Windows(_))) => {
                    self.cancel(Tick::Unhover);
                    self.after(Tick::Tip, 60);
                }
                _ if over_it => self.cancel(Tick::Unhover),
                _ => self.after(Tick::Unhover, 260),
            }
            if windows.is_none() && spot.as_ref().is_some_and(|s| s.1.is_some()) {
                self.after(Tick::Tip, rest);
            }
        } else if self.shown.panel.is_none() && matches!(spot, Some((Act::Open(What::Shot), _))) {
            // Long enough for a pointer that only passes by.
            self.after(Tick::Tip, 140);
        } else if windows.is_some() && self.shown.panel.is_none() || windows.is_none() && spot.is_some_and(|s| s.1.is_some()) {
            self.after(Tick::Tip, rest);
        }
    }
    fn hide_tip(&mut self) {
        self.cancel(Tick::Tip);
        if self.shown.tip.take().is_some() {
            self.dirty |= topic::VIEW;
        }
    }
    pub fn hide_capture_tip(&mut self) {
        self.hide_tip();
    }
    /// The pointer has rested on something long enough.
    pub fn show_tip(&mut self) {
        let Some((win, slot, Some(place))) = self.hover else { return };
        let Some(n) = self.index(win) else { return };
        if !matches!(self.grab, Grab::None) || self.shown.menu.is_some() {
            return;
        }
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        let mon = self.screens[n].m.id;
        // The Home button at the end of the status box opens the Home panel when hovered, so the
        // separate Home tile on the left is no longer needed; clicking it still shows the desktop.
        // Overlay::hit also maps the extended Show desktop corner to the Home spot. Do not
        // require that point to be inside the visible button rectangle a second time.
        if is_home_button(Some(slot), Some(&s.act)) && self.pointer.is_some_and(|(w, _, _)| w == win) {
            if self.panel() == Some(&What::Home) {
                if self.soft {
                    self.cancel(Tick::Unhover);
                }
                return;
            }
            if self.soft || self.shown.panel.is_none() {
                self.cancel(Tick::Unhover);
                self.st.now = util::local_now();
                self.st.day = self.st.today();
                self.open_soft(What::Home, mon, r);
                return;
            }
        }
        if let (Act::App(id), Slot::Bar(_)) = (&s.act, slot) {
            if !self.st.cfg.context.presentation && self.st.cfg.bar.buttons.previews && !self.st.windows_on(id, mon).is_empty() {
                if self.soft || self.shown.panel.is_none() {
                    self.open_soft(What::Windows(id.clone()), mon, r);
                }
                return;
            }
        }
        if matches!(s.act, Act::Open(What::Shot)) && self.shown.panel.is_none() {
            return self.open_soft(What::Shot, mon, r);
        }
        if let Some(t) = s.tip.filter(|t| !t.is_empty()) {
            if self.soft {
                self.close(false);
            }
            self.shown.tip = Some(Panel { what: What::Tip(t), monitor: mon, from: r });
            self.dirty |= topic::VIEW;
        }
    }

    fn press(&mut self, h: isize, button: Button, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window | Grab::Island | Grab::Row(..) | Grab::StartPin { .. }) {
            // Any other button means "never mind".
            win::capture(None);
            return self.let_go();
        }
        self.cancel(Tick::TileDrag);
        let (x, y) = self.screens[n].point(x, y);
        self.point(n, Some((x, y)));
        self.hide_tip();
        self.show_focus(None);
        let hit = self.screens[n].hit(&self.st, x, y);
        if self.shown.menu.is_some() && !matches!(hit, Some((Slot::Menu, _))) {
            self.close_menu();
            // The menu was in the way of whatever is under it: this click only closed it.
            return;
        }
        if hit.is_none() && self.screens[n].desktop_corner(&self.st).is_some_and(|r| r.contains(x, y)) {
            if button == Button::Left {
                win::capture(Some(h));
                self.grab = Grab::Desktop;
            } else if button == Button::Right {
                self.open_menu(What::Menu(Menu::Bar), self.screens[n].m.id, x, y);
            }
            return;
        }
        let Some((slot, place)) = hit else { return };
        let Some((spot, r)) = place.and_then(|p| self.screens[n].spot(slot, p)).map(|(s, r)| (s.clone(), r)) else {
            // On an empty part of the bar the right button still means the bar's menu.
            if self.is_island(n, slot) && button == Button::Right {
                self.open_menu(What::Menu(Menu::Bar), self.screens[n].m.id, x, y);
            } else {
                self.set_field(self.home_field());
            }
            return;
        };
        let place = place.unwrap();
        // A tray right-click hands focus over on release, after the click is confirmed.
        if button != Button::Right || !matches!(spot.alt, Act::TrayMenu(_)) {
            self.resume_tray_input(h);
        }
        // Using a panel that opened by itself makes it stay, and gives it the keyboard.
        if self.soft && button == Button::Left && matches!(spot.act, Act::Field(_)) {
            self.keep_open(h);
        }
        win::capture(Some(h));
        self.grab = match (&spot.act, button) {
            // The volume button on the bar can be held and dragged left or right to change the volume.
            (_, Button::Left) if slot == Slot::Bar(Island::Status) && matches!(spot.alt, Act::Open(What::Menu(Menu::Volume))) => {
                self.squeeze(n, slot, true);
                self.feel(n, slot, place, Some((x, y)));
                Grab::Volume { win: h, slot, place, x, y, start: self.st.sound.volume, muted: self.st.sound.muted, adjust_only: win::held(VK_CONTROL), moved: false }
            }
            (Act::Slide(s), Button::Left) => {
                self.set_field(None);
                let thick = spot.r.h > 26.0;
                self.slide(s, r, thick, x);
                self.st.editor.sliding = true;
                Grab::Slide(s.clone(), r, thick)
            }
            (Act::Field(f), Button::Left) => {
                self.set_field(Some(*f));
                self.place_caret(n, slot, *f, x, win::held(VK_SHIFT));
                Grab::Text(*f, slot)
            }
            _ => {
                if button == Button::Left && self.is_island(n, slot) {
                    let screen = &self.screens[n];
                    let places = screen.bar.iter().filter(|(i, _)| *i != Island::Pill || self.st.home_in_row()).map(|(i, s)| (*i, s.rect)).collect();
                    self.shown.pressed_row = Some((screen.m.id, places));
                    self.squeeze(n, slot, true);
                }
                self.feel(n, slot, place, Some((x, y)));
                Grab::Press { win: h, slot, place, label: spot.label.clone(), button, x, y, drag: spot.drag.clone(), take: spot.take }
            }
        };
        if self.pressed_tile().is_some() || self.pressed_media().is_some() {
            util::pressed(VK_ESCAPE);
            if !self.run.hands_off {
                self.after(Tick::TileDrag, 32);
            }
        }
        if button == Button::Left {
            if let Some(key) = spot.drag.filter(|key| key.starts_with("quick-tile:") || key.starts_with("quick-slider:") || key.starts_with("quick-card:")) {
                self.st.quick_drag = Some(key);
                self.dirty |= topic::VIEW;
            }
        }
    }
    /// What was pressed gives way and lights up at that point; `None` when it is let go.
    fn feel(&mut self, n: usize, slot: Slot, place: Place, at: Option<(f32, f32)>) {
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            s.page.press(cx, place, at.map(|(x, y)| (x - s.rect.x, y - s.rect.y)))?;
            match s.page.spot(place).and_then(|p| p.pic.as_ref()) {
                Some(key) => s.page.poke(cx, key, if at.is_some() { Poke::Down } else { Poke::Up }),
                None => Ok(()),
            }
        });
    }
    /// A panel that has grown out of an island takes its place, but is not the bar.
    fn is_island(&self, n: usize, slot: Slot) -> bool {
        matches!(slot, Slot::Bar(_)) && matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(_)))
    }
    /// The glass gives way a little under the finger.
    fn squeeze(&mut self, n: usize, slot: Slot, down: bool) {
        // The status box shares one glass between many buttons; the pressed button gives way on its own in the page.
        if matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(Island::Status | Island::Tray))) {
            return;
        }
        let on = if down { self.motion.feedback() } else { self.motion.bounce() };
        let island = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(i)) if *i != Island::Apps);
        // Letting go always counts, whatever the island has become since.
        if !down || island && !self.motion.reduced {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |_, s| s.glass.press(down, on));
        }
    }

    fn release(&mut self, h: isize, button: Button, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        // A fast drag may arrive as a press and a release without a mouse move in between.
        let start_pin = matches!(&self.grab, Grab::StartPin { .. }) || matches!(&self.grab, Grab::Press { drag: Some(key), .. } if key.starts_with(crate::views::start::PIN_DRAG));
        if matches!(self.grab, Grab::Window) || (button == Button::Left && (start_pin || self.pressed_tile() == Some(h) || self.pressed_media() == Some(h))) {
            self.moved(h, x, y);
        }
        self.cancel(Tick::TileDrag);
        let (x, y) = self.screens[n].point(x, y);
        let monitor = self.screens[n].m.id;
        if self.shown.pressed_row.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        let grab = std::mem::replace(&mut self.grab, Grab::None);
        if self.st.quick_drag.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        win::capture(None);
        match grab {
            Grab::Press { win, slot, place, label, button: b, drag, .. } if win == h && b == button => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                let hit = self.screens[n].hit(&self.st, x, y);
                let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
                // The page may have changed in the meantime; then this is a different button.
                if hit != Some((slot, Some(place))) || spot.drag != drag || (drag.is_none() && spot.label != label) {
                    return;
                }
                let at = At { monitor, slot, from, x, y };
                match button {
                    Button::Left => self.act(spot.act, at),
                    Button::Right => {
                        // The menu is about this one, so the card next to the results should be too.
                        if let Act::Result(i) = spot.act {
                            self.st.selected = i;
                            self.dirty |= topic::SEARCH;
                        }
                        let act = match (&spot.alt, slot) {
                            (Act::None, _) if self.is_island(n, slot) => Act::Open(What::Menu(Menu::Bar)),
                            (Act::TrayMenu(i), _) if win::held(VK_SHIFT) => {
                                let Some(icon) = self.st.tray.get(*i) else { return };
                                let pid = smooth_platform::tray::owner_pid(icon);
                                let end = (pid != 0 && !wins::is_shell(pid)).then_some(pid);
                                Act::Open(What::Menu(Menu::Tray(end, icon.pin_key.clone())))
                            }
                            _ => spot.alt,
                        };
                        self.act(act, at);
                    }
                    Button::Middle => match spot.act {
                        Act::App(_) if self.st.cfg.bar.buttons.middle_disabled => {}
                        Act::App(id) if self.st.cfg.bar.buttons.middle_current => {
                            let win = self.st.windows_on(&id, at.monitor).first().map(|w| w.hwnd);
                            if let Some(h) = win {
                                self.act(Act::CloseWindow(h), at);
                            }
                        }
                        Act::App(id) if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.middle_click_closes => self.act(Act::CloseApp(id), at),
                        Act::App(id) => self.act(Act::NewWindow(id), at),
                        Act::Window(w) => self.act(Act::CloseWindow(w), at),
                        Act::Tray(i) => self.tray_icon(i, at, smooth_platform::tray::Click::Middle),
                        _ if matches!(spot.alt, Act::Open(What::Menu(Menu::Volume))) => self.act(Act::Mute, at),
                        _ => {}
                    },
                }
            }
            Grab::Press { slot, place, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::Volume { win, slot, place, moved, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                // A plain click without dragging still opens Quick settings as before.
                if win == h && button == Button::Left && !moved && self.screens[n].hit(&self.st, x, y) == Some((slot, Some(place))) {
                    if let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) {
                        let at = At { monitor, slot, from, x, y };
                        self.act(spot.act, at);
                    }
                }
            }
            Grab::StartPin { id, win } => {
                let target = self.st.start_drag.take().and_then(|(_, target)| target);
                self.dirty |= topic::VIEW;
                if button == Button::Left && win == h && self.panel() == Some(&What::Start) {
                    if let Some(target) = target {
                        self.act(Act::StartSwap(id, target), At { monitor, slot: Slot::Sheet, from: Rect::default(), x, y });
                    }
                }
            }
            Grab::QuickReorder { win, source, target } => {
                if button == Button::Left && win == h {
                    if let Some(target) = target {
                        self.reorder_quick(&source, &target);
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::App { id, win, initial, from_menu } => {
                let valid = button == Button::Left && win == h && self.screens[n].island(Island::Apps).is_some_and(|r| r.inset(-8.0, -14.0).contains(x, y));
                if valid {
                    self.drop_app(n, &id);
                    if from_menu {
                        self.close(true);
                    }
                } else {
                    self.cancel_app_drag(win, initial);
                }
            }
            Grab::Desktop if button == Button::Left => {
                if let Some(from) = self.screens[n].desktop_corner(&self.st).filter(|r| r.contains(x, y)) {
                    self.act(Act::Desktop, At { monitor, slot: Slot::Bar(Island::Status), from, x, y });
                }
            }
            Grab::Tray { key, opened, .. } => {
                if button == Button::Left {
                    self.drop_tray(n, x, y, &key);
                }
                self.end_tray_drag(opened);
            }
            Grab::Row(item, win) => {
                self.st.arranging = None;
                if button == Button::Left && win == h {
                    if let Some((target, _)) = self.row_at(n, x, y) {
                        self.set(|c| c.bar.move_to(item, target));
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::Island => {
                if let Some((source, mut drag)) = self.shown.held.take() {
                    if button == Button::Left && source == monitor && !util::pressed(VK_ESCAPE) && !self.st.cfg.bar.lock_order {
                        let along = if self.st.edge(self.screens[n].m.id).vertical() { y } else { x };
                        drag.move_pointer(along);
                        let (item, target) = (drag.item(), drag.target());
                        if item == Island::Media && self.screens[n].media_dock_target(x, y) {
                            self.set(|c| c.bar.media_after_search = true);
                        } else if item != target {
                            self.set(|c| c.bar.move_to(item, target));
                        }
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::Media { win, docked } => {
                if docked {
                    if button == Button::Left && win == h {
                        let still = self.screens[n]
                            .surface(Slot::Bar(Island::Apps))
                            .is_some_and(|s| s.page.out.spots.iter().any(|spot| spot.drag.as_deref() == Some(crate::views::bar::MEDIA_DRAG) && spot.r.offset(s.rect.x, s.rect.y).contains(x, y)));
                        if !still {
                            self.set(|c| c.bar.media_after_search = false);
                        }
                    }
                } else {
                    self.shown.held = None;
                    if button == Button::Left && win == h && !util::pressed(VK_ESCAPE) && self.screens[n].media_dock_target(x, y) {
                        self.set(|c| c.bar.media_after_search = true);
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::Window => self.drop_window(),
            _ => {}
        }
        // What was pressed may have taken the bar off this screen.
        if let Some(n) = self.screens.iter().position(|s| s.m.id == monitor) {
            self.point(n, Some((x, y)));
        }
    }
    /// The button was released where we could not see it.
    pub fn let_go(&mut self) {
        if self.shown.pressed_row.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        self.cancel(Tick::TileDrag);
        if self.st.quick_drag.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::None | Grab::Desktop => {}
            Grab::Press { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::Volume { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Tray { opened, .. } => self.end_tray_drag(opened),
            Grab::StartPin { .. } => {
                self.st.start_drag = None;
                self.dirty |= topic::VIEW;
            }
            Grab::QuickReorder { .. } => self.dirty |= topic::VIEW,
            Grab::App { win, initial, .. } => self.cancel_app_drag(win, initial),
            Grab::Row(..) => {
                self.st.arranging = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Island => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Window => {
                self.shown.cargo = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Text(..) | Grab::Media { docked: true, .. } => {}
            Grab::Media { docked: false, .. } => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
        }
    }

    fn slide(&mut self, s: &Slide, r: Rect, thick: bool, x: f32) {
        let v = if thick { (x - r.x - r.h / 2.0) / (r.w - r.h) } else { (x - r.x) / r.w };
        self.slide_to(s, v.clamp(0.0, 1.0));
    }
    pub fn slide_to(&mut self, s: &Slide, v: f32) {
        match s {
            Slide::Volume => {
                if self.st.sound.muted && v > 0.0 {
                    let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                }
                (self.st.sound.volume, self.st.sound.muted) = (v, false);
                let _ = self.to.audio.send(audio::Cmd::Volume(v));
                self.dirty |= topic::SOUND;
            }
            Slide::App(exe) => {
                for x in self.st.sound.sessions.iter_mut().filter(|x| x.exe == *exe) {
                    (x.volume, x.muted) = (v, false);
                }
                let _ = self.to.audio.send(audio::Cmd::Session(exe.clone(), v));
                self.dirty |= topic::SOUND;
            }
            Slide::Brightness(m) => {
                for x in self.st.screens.iter_mut().filter(|x| x.monitor == *m) {
                    x.level = v;
                }
                let _ = self.to.light.send(smooth_platform::power::Cmd::Set(*m, v));
                self.dirty |= topic::SOUND;
            }
            Slide::Seek => {
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (t.duration * v as f64, Instant::now());
                    self.dirty |= topic::MEDIA;
                }
            }
            Slide::HoverDelay => self.set(|c| c.bar.buttons.hover_ms = (80.0 + 1420.0 * v).round() as u16),
            Slide::IndicatorWidth => self.set(|c| c.bar.buttons.indicator_width = (4.0 + 24.0 * v).round() as u8),
            Slide::IndicatorHeight => self.set(|c| c.bar.buttons.indicator_height = (1.0 + 5.0 * v).round() as u8),
            Slide::Thumbnail => self.set(|c| c.bar.buttons.thumbnail_size = (144.0 + 176.0 * v).round() as u16),
            Slide::Adjust(k) => {
                let (lo, hi) = k.bounds();
                let value = lo + ((hi - lo) as f32 * v).round() as i32;
                self.set(k.assign(&self.st, Some(value)));
            }
            Slide::Spacing => self.set(|c| c.bar.spacing = Bar::SPACING_MIN + ((Bar::SPACING_MAX - Bar::SPACING_MIN) as f32 * v).round() as u8),
            Slide::IconSize => self.set(|c| c.bar.icon_size = (Bar::ICON_SIZE_MIN + (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN) * v).round()),
        }
    }
    fn slide_end(&mut self, s: &Slide) {
        self.st.editor.sliding = false;
        // A song is moved once, when the finger lifts.
        if let (Slide::Seek, Some(t)) = (s, &self.st.track) {
            let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(t.position));
        }
    }

    fn drag_tray(&mut self, n: usize, x: f32, y: f32) {
        let Grab::Tray { key, picture, .. } = &self.grab else { return };
        let bitmap = picture.clone().or_else(|| {
            if let Some(item) = crate::views::system_tray::status_from_drag(key) {
                let screen = &self.screens[n];
                let scale = screen.scale;
                let side = (24.0 * scale).round().max(1.0) as u32;
                let pixels = self
                    .gfx
                    .offscreen(side, side, scale, |p| {
                        let area = p.area();
                        let mut ui = crate::ui::Ui::new(p, &self.st, screen.ctx);
                        crate::views::system_tray::status_cell(&mut ui, item, area);
                    })
                    .ok()?;
                Some(smooth_compose::Bitmap::new(side, side, pixels))
            } else {
                let i = self.st.tray.iter().position(|t| t.pin_key == *key && t.available())?;
                self.st.icon(&format!("tray:{i}"))
            }
        });
        if let Some(bitmap) = bitmap {
            if let Grab::Tray { picture, .. } = &mut self.grab {
                *picture = Some(bitmap.clone());
            }
            for s in &mut self.screens {
                let _ = s.hold(self.motion, &bitmap, (24.0, 24.0), self.last, 0.0);
            }
        }
        self.point(n, Some((x, y)));
        self.hide_tip();
    }

    fn restore_drag_volume(&mut self, volume: f32, muted: bool) {
        if self.st.sound.volume != volume {
            self.st.sound.volume = volume;
            let _ = self.to.audio.send(audio::Cmd::Volume(volume));
        }
        if self.st.sound.muted != muted {
            self.st.sound.muted = muted;
            let _ = self.to.audio.send(audio::Cmd::ToggleMute);
        }
        self.st.volume_until = None;
        self.dirty |= topic::SOUND | topic::PILL;
    }

    fn end_tray_drag(&mut self, opened: bool) {
        for s in &mut self.screens {
            s.let_go(self.motion, true);
        }
        let empty = self.screen(self.st.monitor).is_none_or(|s| crate::views::tray::count(&self.st, s.ctx) == 0);
        if (opened || empty) && self.panel() == Some(&What::Overflow) {
            self.close(true);
        }
        self.dirty |= topic::TRAY;
    }

    fn drop_tray(&mut self, n: usize, x: f32, y: f32, key: &str) {
        // Captured coordinates belong to the source monitor. A second screen can have a different DPI.
        let source = &self.screens[n];
        let px = source.m.x + (x * source.scale).round() as i32;
        let py = source.m.y + (y * source.scale).round() as i32;
        let Some(screen) = self.screen(util::monitor_at(px, py)) else { return };
        let (x, y) = screen.point(px - screen.m.x, py - screen.m.y);
        let edge = self.st.edge(screen.ctx.monitor);
        let vertical = edge.vertical();
        let along = if vertical { y } else { x };
        let center = |r: Rect| if vertical { r.cy() } else { r.cx() };
        let hit = screen.hit(&self.st, x, y);
        let mut row: Vec<_> = [Island::Status, Island::Tray]
            .into_iter()
            .filter_map(|i| screen.surface(Slot::Bar(i)))
            .flat_map(|surface| surface.page.out.spots.iter().filter_map(|spot| Some((spot.drag.clone()?, spot.r.offset(surface.rect.x, surface.rect.y)))))
            .collect();
        row.sort_by(|a, b| if vertical { a.1.y.total_cmp(&b.1.y) } else { a.1.x.total_cmp(&b.1.x) });
        let mut dock_live = vec![];
        for (key, _) in &row {
            if !dock_live.contains(key) {
                dock_live.push(key.clone());
            }
        }
        let dock_target = match hit {
            Some((slot @ Slot::Bar(Island::Status | Island::Tray), Some(place))) => screen.spot(slot, place).and_then(|(spot, r)| Some((spot.drag.clone()?, along > center(r)))),
            _ => None,
        }
        .or_else(|| row.iter().find(|(_, r)| along < center(*r)).map(|(key, _)| (key.clone(), false)).or_else(|| row.last().map(|(key, _)| (key.clone(), true))));
        let strip = crate::layout::strip(&self.st, screen.ctx);
        let on_bar = match edge {
            smooth_core::config::Edge::Top => (0.0..strip).contains(&y),
            smooth_core::config::Edge::Bottom => (screen.ctx.h - strip..screen.ctx.h).contains(&y),
            smooth_core::config::Edge::Left => (0.0..strip).contains(&x),
            smooth_core::config::Edge::Right => (screen.ctx.w - strip..screen.ctx.w).contains(&x),
        };
        if let Some(item) = crate::views::system_tray::status_from_drag(key) {
            let into_panel = matches!(hit, Some((Slot::Pop, _))) && self.panel() == Some(&What::Overflow);
            let onto_bar = on_bar || matches!(hit, Some((Slot::Bar(_), _)));
            if !into_panel && !onto_bar {
                return;
            }
            let target = match hit {
                Some((slot, Some(place))) => screen.spot(slot, place).and_then(|(s, r)| {
                    let item = crate::views::system_tray::status_from_drag(s.drag.as_deref()?)?;
                    Some((item, along > center(r)))
                }),
                _ => None,
            };
            self.set(|cfg| {
                smooth_core::tray::place_status(cfg, item, into_panel, target);
                if !into_panel {
                    smooth_core::tray::place_dock(cfg, key, &dock_live, dock_target.as_ref().map(|(key, after)| (key.as_str(), *after)));
                }
            });
            return;
        }
        let pinned = match hit {
            Some((Slot::Pop, _)) if self.panel() == Some(&What::Overflow) => false,
            Some((Slot::Bar(i), _)) if screen.surface(Slot::Bar(i)).is_some_and(|s| matches!(s.what, What::Island(_))) => true,
            None if on_bar && (if vertical { (0.0..screen.ctx.h).contains(&y) } else { (0.0..screen.ctx.w).contains(&x) }) => true,
            _ => return,
        };
        if !self.st.tray.iter().any(|t| t.available() && t.pin_key == key) {
            return;
        }
        let icons = self.st.tray_icons(screen.ctx.w);
        let group = if pinned { &icons.visible } else { &icons.overflow };
        let live: Vec<_> = group.iter().map(|i| self.st.tray[*i].pin_key.clone()).collect();
        let mut before = None;
        if let Some((slot, Some(place))) = hit {
            let Some((s, r)) = screen.spot(slot, place) else { return };
            if let Act::Tray(i) = s.act {
                let Some(at) = group.iter().position(|&id| id == i) else { return };
                before = live.get(at + usize::from(along > center(r)));
            } else if slot == Slot::Bar(Island::Status) {
                before = live.first();
            }
        }
        self.set(|cfg| {
            smooth_core::tray::place(cfg, key, pinned, &live, before.map(String::as_str));
            if pinned {
                smooth_core::tray::place_dock(cfg, key, &dock_live, dock_target.as_ref().map(|(key, after)| (key.as_str(), *after)));
            }
        });
    }

    fn drag_app(&mut self, n: usize, x: f32) {
        let Grab::App { id, from_menu, .. } = &self.grab else { return };
        let id = id.clone();
        let scale = self.screens[n].scale;
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| {
            s.page.held = Some(id.clone());
            s.page.carry(&id, x - s.rect.x, scale)
        });
        // The others make room.
        let Some(s) = self.screens[n].surface(Slot::Bar(Island::Apps)) else { return };
        let centres: Vec<(String, f32)> = s.page.out.spots.iter().filter_map(|p| Some((p.drag.clone()?, p.r.cx() + s.rect.x))).collect();
        let from = centres.iter().position(|c| c.0 == id);
        if from.is_none() && *from_menu {
            if let Some(target) = centres.iter().find(|c| x <= c.1).or_else(|| centres.last()) {
                let at = |key: &str| self.st.order.iter().position(|o| o == key);
                if let (Some(from), Some(to)) = (at(&id), at(&target.0)) {
                    move_item(&mut self.st.order, from, to);
                    self.reproject();
                }
            }
            return;
        }
        let Some(from) = from else { return };
        let to = drop_index(&centres.iter().map(|c| c.1).collect::<Vec<_>>(), from, x);
        if to != from {
            let place = |st: &State, k: &str| st.order.iter().position(|o| o == k);
            if let (Some(a), Some(b)) = (place(&self.st, &id), place(&self.st, &centres[to].0)) {
                move_item(&mut self.st.order, a, b);
                self.reproject();
            }
        }
    }
    fn cancel_app_drag(&mut self, win: isize, initial: Vec<String>) {
        if let Some(n) = self.index(win) {
            let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        }
        self.st.order = initial;
        self.reproject();
        self.dirty |= topic::APPS;
    }
    fn drop_app(&mut self, n: usize, _id: &str) {
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        self.dirty |= topic::APPS;
        let pins = self.st.groups.saved_pins(&self.st.order);
        let order = self.st.groups.saved_order(&self.st.order, &self.st.cfg.bar.grouping.order);
        let pins_changed = pins != self.st.pins();
        self.set(|c| {
            if pins_changed {
                c.bar.pins = Some(pins);
            }
            c.bar.grouping.order = order;
        });
    }
    fn wheel(&mut self, h: isize, delta: i32, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        let (x, y) = self.screens[n].point(x, y);
        if self.panel() == Some(&What::Start) && !self.st.search_query().is_empty() && self.screens[n].result_list().is_some_and(|r| r.contains(x, y)) {
            let by = if delta > 0 { -1 } else { 1 };
            self.act(Act::SearchPage(by), self.keyboard());
            return;
        }
        let Some((slot, place)) = self.screens[n].hit(&self.st, x, y) else { return };
        let on_music = matches!(slot, Slot::Bar(Island::Apps | Island::Media))
            && self.screens[n].surface(slot).is_some_and(|surface| {
                surface.page.out.spots.iter().any(|spot| spot.drag.as_deref() == Some(crate::views::bar::MEDIA_DRAG) && spot.r.offset(surface.rect.x, surface.rect.y).contains(x, y))
            });
        if on_music {
            let steps = volume_wheel_steps(&mut self.turned, delta, self.st.cfg.tray.volume_step);
            if steps != 0 {
                self.volume(steps);
            }
            return;
        }
        let slider = place.and_then(|p| self.screens[n].spot(slot, p)).and_then(|(spot, _)| match &spot.act {
            Act::Slide(slide @ (Slide::Volume | Slide::Brightness(_))) => Some(slide.clone()),
            _ => None,
        });
        if let Some(slide) = slider {
            let steps = volume_wheel_steps(&mut self.turned, delta, 5);
            if steps != 0 {
                match slide {
                    Slide::Volume => self.volume(steps),
                    Slide::Brightness(monitor) => {
                        if let Some(level) = self.st.screens.iter().find(|screen| screen.monitor == monitor).map(|screen| screen.level) {
                            self.slide_to(&Slide::Brightness(monitor), nudge_slider(level, steps));
                        }
                    }
                    _ => unreachable!(),
                }
            }
            return;
        }
        if let Some(What::Windows(id)) = self.panel() {
            let on_preview = slot == Slot::Pop;
            let on_owner = slot == Slot::Bar(Island::Apps) && place.and_then(|p| self.screens[n].spot(slot, p)).is_some_and(|(s, _)| matches!(&s.act, Act::App(app) if app == id));
            if on_preview || on_owner {
                let windows: Vec<_> = self.st.preview_windows_on(id, self.screens[n].m.id).iter().map(|w| w.hwnd).collect();
                if let Some(hwnd) = wheel_window(&windows, self.st.active, delta) {
                    wins::activate(hwnd);
                    self.st.active = hwnd;
                    self.dirty |= topic::APPS;
                    self.after(Tick::Windows, 80);
                    return;
                }
            }
        }
        if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.buttons.wheel {
            if let Some((spot, _)) = place.and_then(|p| self.screens[n].spot(slot, p)) {
                if let Act::App(id) = &spot.act {
                    let windows = self.st.windows_on(id, self.screens[n].m.id);
                    if !windows.is_empty() {
                        let active = windows[0].hwnd == self.st.active;
                        let next = if !active {
                            0
                        } else if delta > 0 {
                            windows.len() - 1
                        } else {
                            1 % windows.len()
                        };
                        let hwnd = windows[next].hwnd;
                        self.act(Act::Window(hwnd), self.keyboard());
                        return;
                    }
                }
            }
        }
        let surface = self.screens[n].surface(slot).map(|s| &s.what);
        let alt = place.and_then(|p| self.screens[n].spot(slot, p)).map(|(s, _)| &s.alt);
        if wheel_adjusts_volume(surface, alt) {
            let steps = volume_wheel_steps(&mut self.turned, delta, self.st.cfg.tray.volume_step);
            if steps != 0 {
                self.volume(steps);
            }
            return;
        }
        self.turned = 0;
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            let what = s.what.clone();
            s.page.scroll(cx, &what, -delta as f32 / 120.0 * NOTCH)
        });
        if let Some(surface) = self.screens[n].surface(slot) {
            if let (What::Settings(page), Some(at)) = (&surface.what, surface.scroll_offset()) {
                self.remember_settings_position(*page, at);
            }
        }
        if let Grab::Row(item, win) = self.grab {
            if win == h {
                self.drag_row(n, item, x, y);
            }
            return;
        }
        self.hover = None;
        self.point(n, Some((x, y)));
        self.point_clip();
    }
    /// Louder or quieter, and show how much.
    pub fn volume(&mut self, steps: i32) {
        self.adjust_volume(steps);
    }
    fn adjust_volume(&mut self, steps: i32) {
        let _ = self.to.audio.send(audio::Cmd::Step(steps));
        self.st.sound.volume = (self.st.sound.volume + steps as f32 / 100.0).clamp(0.0, 1.0);
        if steps > 0 {
            self.st.sound.muted = false;
        }
        self.volume_shown();
    }
    fn volume_shown(&mut self) {
        self.st.volume_until = Some(Instant::now() + Duration::from_millis(self.st.cfg.bar.home_tile.volume_ms.into()));
        self.dirty |= topic::SOUND | topic::PILL;
    }

    // Text.

    /// The field that has the caret when nothing else does.
    fn home_field(&self) -> Option<Field> {
        match self.panel()? {
            What::Start => Some(Field::Search),
            What::Widget(Island::Apps) => Some(Field::FindApp),
            What::Clips => Some(Field::Clips),
            _ => None,
        }
    }
    fn composing(&self) -> bool {
        self.st.field.and_then(|f| self.st.drafts.get(&f)).is_some_and(TextBox::composing)
    }
    fn cancel_ime(&mut self) {
        if let Some(f) = self.st.field {
            if let Some(t) = self.st.drafts.get_mut(&f) {
                if t.preedit.take().is_some() {
                    self.dirty |= topic::EDIT;
                }
            }
        }
        if let Some((n, _)) = self.front() {
            win::cancel_ime(self.screens[n].input);
        }
    }
    pub fn set_field(&mut self, f: Option<Field>) {
        if self.st.field == f {
            return;
        }
        self.cancel_ime();
        self.commit_field();
        self.st.field = f;
        if let Some(f) = f {
            if let Field::DisplayColor(id) = f {
                let color = self.st.display(id).and_then(|d| d.finish.color.as_deref()).unwrap_or_default();
                self.st.drafts.insert(f, smooth_core::edit::TextBox::new(color));
            } else {
                self.st.drafts.entry(f).or_default();
            }
        }
        self.dirty |= topic::EDIT;
        self.sync_media_shortcut();
    }
    fn place_caret(&mut self, n: usize, slot: Slot, f: Field, x: f32, select: bool) {
        if self.composing() {
            self.cancel_ime();
        }
        let Some((left, size)) = self.screens[n].surface(slot).and_then(|s| s.page.edit(f).map(|(r, q)| (r.x + s.rect.x, q))) else { return };
        let sh = self.gfx.shared.clone();
        let Some(t) = self.st.drafts.get_mut(&f) else { return };
        let shown = if f == Field::WifiPassword { "•".repeat(t.len()) } else { t.text.clone() };
        t.place(sh.char_at(&shown, size, 400, x - left), select);
        self.dirty |= topic::EDIT;
    }
    /// Typing into a field; `true` when it changed the text.
    fn edit_key(&mut self, f: Field, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let host = self.link_host();
        let t = self.st.drafts.entry(f).or_default();
        let before = t.text.clone();
        match k {
            VK_LEFT => t.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            VK_RIGHT => t.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            VK_HOME => t.go(Move::Start, shift),
            VK_END => t.go(Move::End, shift),
            VK_BACK => t.delete(if ctrl { Move::WordLeft } else { Move::Left }),
            VK_DELETE => t.delete(if ctrl { Move::WordRight } else { Move::Right }),
            VK_A if ctrl => t.select_all(),
            VK_C | VK_X | VK_INSERT if ctrl => {
                let s = t.selected();
                // A password is never copied out.
                if !s.is_empty() && f != Field::WifiPassword {
                    clipboard::write(host, &clipboard::Clip::Text(s));
                    if k == VK_X {
                        t.insert("");
                    }
                }
            }
            VK_V if ctrl => {
                if let Some(clipboard::Clip::Text(s)) = clipboard::read(host) {
                    t.insert(&s);
                }
            }
            _ => return false,
        }
        self.dirty |= topic::EDIT;
        self.st.drafts[&f].text != before
    }
    pub fn ime(&mut self, ime: win::Ime) {
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        match ime {
            win::Ime::Preedit(s, cursor) => {
                self.st.drafts.entry(f).or_default().set_preedit(&s, cursor);
                self.dirty |= topic::EDIT;
                // Suggestions follow what is being composed, as if it were already in the field.
                if f == Field::Search {
                    self.edited(f);
                }
            }
            win::Ime::Commit(s) => {
                let changed = !s.is_empty();
                self.st.drafts.entry(f).or_default().commit_preedit(&s);
                self.dirty |= topic::EDIT;
                if changed || f == Field::Search {
                    self.edited(f);
                }
            }
            win::Ime::End => {
                let had = self.st.drafts.get_mut(&f).is_some_and(|t| t.preedit.take().is_some());
                if had {
                    self.dirty |= topic::EDIT;
                    if f == Field::Search {
                        self.edited(f);
                    }
                }
            }
        }
    }
    pub fn typed(&mut self, c: char) {
        if c.is_control() || win::held(VK_CONTROL) && !win::held(VK_MENU) {
            return;
        }
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        self.st.drafts.entry(f).or_default().insert(c.encode_utf8(&mut [0; 4]));
        self.dirty |= topic::EDIT;
        self.edited(f);
    }
    /// The text of a field is different now.
    pub fn edited(&mut self, f: Field) {
        match f {
            Field::Search => {
                let q = self.st.search_query();
                (self.st.results, self.st.selected) = (crate::search::results(&self.st, &q), 0);
                self.st.file_turn = crate::jobs::cancel_files();
                self.st.files = Default::default();
                self.st.file_searching = self.st.cfg.search.files && !q.trim().is_empty();
                crate::search::select_page(&mut self.st, 0);
                self.cancel(Tick::Files);
                if self.st.file_searching {
                    self.later(Tick::Files, 150);
                }
                self.dirty |= topic::SEARCH;
                self.sync_bar_search();
            }
            Field::Town => self.later(Tick::Towns, 350),
            Field::Filter => self.filter_switcher(),
            Field::Clips => self.first_clip(),
            _ => {}
        }
    }
    /// Show the results panel above the bar while its search field has text.
    fn sync_bar_search(&mut self) {
        if !self.st.bar_search {
            return;
        }
        // While an input method is composing, the letters are still in its preedit.
        if self.st.shown_draft(Field::Search).trim().is_empty() {
            self.hide_search_panel();
        } else if self.panel() != Some(&What::Start) && self.shown.menu.is_none() {
            let monitor = self.st.monitor;
            self.bar_search_open = true;
            self.open(What::Start, Some(monitor), None);
        }
    }

    // The keyboard.

    fn key_down(&mut self, k: u16) {
        let k = VIRTUAL_KEY(k);
        if self.composing() {
            return;
        }
        if k == VK_ESCAPE && (matches!(self.grab, Grab::App { .. } | Grab::Tray { .. } | Grab::Island | Grab::Row(..)) || self.pressed_tile().is_some()) {
            win::capture(None);
            return self.let_go();
        }
        if k == VK_ESCAPE && self.st.arranging.take().is_some() {
            self.dirty |= topic::VIEW;
            return;
        }
        let (ctrl, shift) = (win::held(VK_CONTROL), win::held(VK_SHIFT));
        let bar = self.st.bar_search;
        if self.shown.panel.is_none() && self.shown.menu.is_none() && !bar {
            return;
        }
        let menu = self.shown.menu.is_some();
        let searching = (self.panel() == Some(&What::Start) || bar) && !self.st.search_query().is_empty();
        match k {
            VK_ESCAPE if bar => {
                if self.st.draft(Field::Search).is_empty() {
                    self.end_bar_search(true);
                } else {
                    self.st.drafts.insert(Field::Search, TextBox::default());
                    self.edited(Field::Search);
                }
                return;
            }
            VK_ESCAPE if menu => return self.close_menu(),
            VK_F if ctrl && matches!(self.panel(), Some(What::Settings(_))) => {
                self.show_focus(None);
                self.set_field(Some(Field::FindSetting));
                self.st.drafts.entry(Field::FindSetting).or_default().select_all();
                self.dirty |= topic::EDIT;
                return;
            }
            VK_ESCAPE if self.st.field == Some(Field::FindSetting) => {
                self.st.drafts.remove(&Field::FindSetting);
                self.set_field(None);
                return;
            }
            VK_ESCAPE if self.st.editor.previewing() => return self.cancel_design(),
            VK_Z if ctrl && self.st.field.is_none() && matches!(self.panel(), Some(What::Settings(_))) => return self.design(crate::editor::Command::Undo, self.st.monitor),
            VK_ESCAPE => {
                match self.st.field {
                    Some(f) if !self.st.draft(f).is_empty() && matches!(f, Field::FindApp | Field::Search | Field::Filter | Field::Clips) => {
                        self.st.drafts.insert(f, TextBox::default());
                        self.dirty |= topic::EDIT;
                        self.edited(f);
                    }
                    Some(Field::WifiPassword) => {
                        self.set_field(None);
                        self.forget_password();
                        self.dirty |= topic::VIEW;
                    }
                    _ => self.close(true),
                }
                return;
            }
            _ if self.clips_key(k, ctrl) => return,
            VK_TAB if ctrl && searching => {
                let files = !self.st.search_files;
                self.act(Act::SearchFiles(files), self.keyboard());
                return;
            }
            VK_TAB if bar => return,
            VK_TAB => return self.step(if shift { -1 } else { 1 }),
            VK_UP | VK_DOWN if menu => return self.step(if k == VK_UP { -1 } else { 1 }),
            VK_UP | VK_DOWN if searching && self.focus.is_none() => {
                let indices = crate::search::indices(&self.st);
                if !indices.is_empty() {
                    let here = indices.iter().position(|i| *i == self.st.selected).unwrap_or(0);
                    let next = (here + if k == VK_UP { indices.len() - 1 } else { 1 }) % indices.len();
                    self.st.selected = indices[next];
                    self.st.search_page = next / crate::views::start::ROWS;
                    self.dirty |= topic::SEARCH;
                }
                return;
            }
            VK_RETURN if self.focus.is_none() => {
                if searching {
                    let hit = self.st.results.get(self.st.selected).cloned();
                    if let Some(h) = hit {
                        let admin = h.more.iter().find(|m| ctrl && matches!(m.2, Act::Admin(_))).map(|m| m.2.clone());
                        self.act(admin.unwrap_or(h.act), self.keyboard());
                    }
                } else if let Some(f) = self.st.field {
                    self.submit(f);
                } else if let Some(What::Welcome(n)) = self.panel() {
                    let next = if *n < 2 { Act::Open(What::Welcome(n + 1)) } else { Act::Close };
                    self.act(next, self.keyboard());
                }
                return;
            }
            VK_RETURN | VK_SPACE if self.focus.is_some() => return self.press_focus(false),
            VK_APPS | VK_F10 if (k == VK_APPS || shift) && !menu => return self.press_focus(true),
            _ => {}
        }
        if let (Some(f), None) = (self.st.field, self.focus) {
            if self.edit_key(f, k, ctrl, shift) {
                self.edited(f);
            }
            if !matches!(k, VK_UP | VK_DOWN) {
                return;
            }
        }
        match k {
            VK_LEFT | VK_RIGHT if self.nudge(if k == VK_LEFT { -0.05 } else { 0.05 }) => {}
            VK_LEFT => self.go(-1.0, 0.0),
            VK_RIGHT => self.go(1.0, 0.0),
            VK_UP => self.go(0.0, -1.0),
            VK_DOWN => self.go(0.0, 1.0),
            _ => {}
        }
    }
    /// An action started from the keyboard happens on the open panel.
    pub fn keyboard(&self) -> At {
        let monitor = self.shown.panel.as_ref().map_or(self.st.monitor, |p| p.monitor);
        let r = self.screens.iter().find(|s| s.m.id == monitor).and_then(|s| s.island(Island::Pill)).unwrap_or_default();
        At { monitor, slot: Slot::Pop, from: r, x: r.cx(), y: r.y }
    }
    /// The surface that has the keyboard.
    pub fn front(&self) -> Option<(usize, Slot)> {
        if self.st.bar_search {
            if let Some(n) = self.screens.iter().position(|s| s.m.id == self.st.monitor) {
                if self.screens[n].surface(Slot::Bar(Island::Apps)).is_some() {
                    return Some((n, Slot::Bar(Island::Apps)));
                }
            }
        }
        let p = self.shown.menu.as_ref().or(self.shown.panel.as_ref())?;
        let n = self.screens.iter().position(|s| s.m.id == p.monitor)?;
        let slot = [Slot::Menu, Slot::Sheet, Slot::Pop].into_iter().find(|s| self.screens[n].surface(*s).is_some());
        Some((n, slot.or_else(|| crate::overlay::grows_from(&self.st, &p.what).map(Slot::Bar))?))
    }
    /// Move the focus along the reading order.
    fn step(&mut self, by: isize) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all = s.page.order();
        if all.is_empty() {
            return;
        }
        let now = self.focus.filter(|f| f.1 == slot).and_then(|f| all.iter().position(|p| *p == f.2));
        let next = match now {
            Some(i) => (i as isize + by).rem_euclid(all.len() as isize) as usize,
            None if by < 0 => all.len() - 1,
            // From a field to what comes after it.
            None => {
                let field = self.st.field.and_then(|f| all.iter().position(|p| matches!(s.page.spot(*p).map(|s| &s.act), Some(Act::Field(g)) if *g == f)));
                field.map_or(0, |i| (i + 1) % all.len())
            }
        };
        self.focus_on(n, slot, all[next]);
    }
    /// Move the focus to the nearest place in a direction.
    fn go(&mut self, dx: f32, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all: Vec<(Place, Rect)> = s.page.order().into_iter().filter_map(|p| Some((p, s.page.place(p)?))).collect();
        let here = match self.focus.filter(|f| f.1 == slot).and_then(|f| s.page.place(f.2)) {
            Some(r) => r,
            None => match self.st.field.and_then(|f| s.page.edit(f)) {
                Some((r, _)) => r,
                None => return self.step(1),
            },
        };
        let best = all
            .into_iter()
            .filter_map(|(p, r)| {
                let (ox, oy) = (r.cx() - here.cx(), r.cy() - here.cy());
                let (along, across) = if dx != 0.0 { (ox * dx, (oy.abs() - (r.h + here.h) / 2.0).max(0.0)) } else { (oy * dy, (ox.abs() - (r.w + here.w) / 2.0).max(0.0)) };
                let edge = if dx != 0.0 { along - (r.w + here.w) / 2.0 } else { along - (r.h + here.h) / 2.0 };
                (edge > -4.0 && along > 1.0).then(|| (p, edge.max(0.0) + across * 3.0 + if dx != 0.0 { oy.abs() } else { ox.abs() } * 0.2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = best {
            self.focus_on(n, slot, p);
        }
    }
    fn focus_on(&mut self, n: usize, slot: Slot, p: Place) {
        let act = self.screens[n].spot(slot, p).map(|s| s.0.act.clone());
        if let Some(Act::Field(f)) = act {
            // A field shows its own caret.
            self.show_focus(None);
            self.set_field(Some(f));
            return;
        }
        if self.st.field.is_some() && self.st.field != self.home_field() {
            self.set_field(None);
        }
        self.show_focus(Some((self.screens[n].input, slot, p)));
    }
    pub fn show_focus(&mut self, f: Option<(isize, Slot, Place)>) {
        if f.is_none() && self.focus.is_none() {
            return;
        }
        if let Some((w, slot, _)) = self.focus.filter(|o| f.is_none_or(|n| (n.0, n.1) != (o.0, o.1))) {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), None));
            }
        }
        self.focus = f;
        if let Some((w, slot, p)) = f {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), Some(p)));
                self.focus_name = self.screens[n].spot(slot, p).map(|s| s.0.label.clone()).unwrap_or_default();
            }
        }
        crate::uia::focused(self);
    }
    fn press_focus(&mut self, menu: bool) {
        let Some((w, slot, p)) = self.focus else { return };
        let Some(n) = self.index(w) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, p).map(|(s, r)| (s.clone(), r)) else { return };
        // Shift+F10 opens the normal menu, never the Shift+right click action (End task).
        let act = if menu { s.alt } else { s.act };
        let (x, y) = if matches!(act, Act::Tray(_) | Act::TrayMenu(_)) { r.center_point() } else { (r.x, r.bottom()) };
        self.act(act, At { monitor: self.screens[n].m.id, slot, from: r, x, y });
    }
    /// Arrow keys on a slider change it.
    fn nudge(&mut self, by: f32) -> bool {
        let Some((w, slot, p)) = self.focus else { return false };
        let Some(n) = self.index(w) else { return false };
        let Some((Act::Slide(s), v)) = self.screens[n].spot(slot, p).map(|(s, _)| (s.act.clone(), s.value)) else { return false };
        let step = match s {
            Slide::Adjust(k) => {
                let (min, max) = k.bounds();
                by.signum() / (max - min) as f32
            }
            Slide::IconSize => by.signum() / (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN),
            Slide::Spacing => by.signum() / (Bar::SPACING_MAX - Bar::SPACING_MIN) as f32,
            _ => by,
        };
        self.slide_to(&s, (v + step).clamp(0.0, 1.0));
        self.slide_end(&s);
        true
    }
    /// After repainting: places have new numbers or are gone, and pages may be new.
    pub fn check_focus(&mut self) {
        // A list changed under its chrome: a place kept by number would be another control.
        let swapped: Vec<(isize, Slot)> = self.screens.iter_mut().flat_map(|s| s.swapped().into_iter().map(move |slot| (s.input, slot))).collect();
        if let Some((w, slot, p)) = self.focus.filter(|f| swapped.contains(&(f.0, f.1))) {
            // The tab that was pressed is still there, and the keyboard goes on from it.
            let name = self.index(w).and_then(|n| self.screens[n].spot(slot, p)).map(|s| s.0.label.as_str());
            if name != Some(self.focus_name.as_str()) {
                self.show_focus(None);
            }
        }
        if self.hover.is_some_and(|h| swapped.contains(&(h.0, h.1))) {
            self.hover = None;
        }
        if std::mem::take(&mut self.focus_tray) && matches!(self.panel(), Some(What::Quick(Quick::Main) | What::Overflow)) && self.shown.menu.is_none() {
            if let Some((n, slot)) = self.front() {
                let p = self.screens[n].surface(slot).and_then(|s| first_tray(s.page.order().into_iter().filter_map(|p| Some((p, &s.page.spot(p)?.act)))));
                if let Some(p) = p {
                    self.focus_on(n, slot, p);
                }
            }
        } else if let Some((w, slot, p)) = self.focus {
            let there = self.index(w).is_some_and(|n| self.screens[n].spot(slot, p).is_some());
            self.show_focus(there.then_some((w, slot, p)));
        }
        if let (Some((w, x, y)), Grab::None) = (self.pointer, &self.grab) {
            if let Some(n) = self.index(w) {
                let over = self.hover;
                let hit = self.screens[n].hit(&self.st, x, y).map(|(s, p)| (w, s, p));
                if hit == over {
                    if let Some((_, slot, place)) = over {
                        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
                    }
                } else {
                    self.point(n, Some((x, y)));
                }
            }
        }
        if self.st.field.is_some() {
            if let Some((n, slot)) = self.front() {
                let s = &self.screens[n];
                if let Some(r) = s.surface(slot).and_then(|f| Some(f.page.caret()?.offset(f.rect.x, f.rect.y))) {
                    let r = crate::surface::px(r, s.scale);
                    win::caret(s.input, r.x as i32, r.y as i32, r.h as i32);
                }
            }
        }
    }

    // Keys pressed anywhere, from the hook.

    pub fn key(&mut self, k: keys::Key) {
        use keys::Key;
        let toggle = |a: &mut App, w: What| {
            if a.panel() == Some(&w) && !a.soft {
                a.close(true)
            } else {
                a.open(w, Some(a.here()), None)
            }
        };
        match k {
            Key::Win => {
                if self.shown.panel.is_some() && !self.soft && self.panel() != Some(&What::Start) {
                    self.close(true)
                } else {
                    toggle(self, What::Start)
                }
            }
            Key::Search => toggle(self, What::Start),
            Key::Clips => toggle(self, What::Clips),
            Key::Sound => toggle(self, What::Quick(Quick::Sound)),
            Key::Quick => toggle(self, What::Quick(Quick::Main)),
            Key::Calendar => toggle(self, What::Notifications),
            Key::LayoutChanged => self.later(Tick::InputLanguage, 80),
            Key::Tray => {
                let monitor = self.here();
                let overflow = self.screen(monitor).is_some_and(|s| !self.st.tray_icons(s.ctx.w).overflow.is_empty());
                let panel = if overflow { What::Overflow } else { What::Quick(Quick::Main) };
                self.open(panel, Some(monitor), None);
                // The grid is available once its surface has been painted.
                self.focus_tray = true;
            }
            Key::App(n, new) => {
                let at = At { monitor: self.here(), ..self.keyboard() };
                if let Some(id) = self.st.tasks_on(at.monitor).get(n).map(|t| t.id.clone()) {
                    self.act(if new { Act::NewWindow(id) } else { Act::App(id) }, at);
                }
            }
            Key::VolumeUp => self.volume(2),
            Key::VolumeDown => self.volume(-2),
            Key::MediaToggle => {
                if self.st.track.is_some() {
                    self.act(Act::Media(smooth_platform::media::Cmd::Toggle), self.keyboard());
                }
            }
            Key::Lock(num, on) => self.say(if num { "Num Lock" } else { "Caps Lock" }, if on { tr("On") } else { tr("Off") }),
            Key::System => {
                let at = crate::acts::At { monitor: self.screens.first().map_or(0, |s| s.m.id), slot: Slot::Bar(Island::Status), from: Rect::default(), x: 0.0, y: 0.0 };
                self.act(Act::WinX, at);
            }
            Key::Mute => {
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.st.sound.muted ^= true;
                self.volume_shown();
            }
            Key::Switch(back, repeat) => {
                if self.st.switch.is_empty() {
                    self.windows();
                    self.switch_all = self.st.wins.iter().map(|w| w.hwnd).collect();
                    self.st.switch = self.switch_all.clone();
                    self.st.selected = 0;
                    self.st.drafts.remove(&Field::Filter);
                    self.switch_mouse = false;
                    self.switch_step = None;
                    // A quick press switches at once, without showing anything.
                    self.after(Tick::Switcher, 90);
                }
                let now = Instant::now();
                if switch_step(self.switch_step, repeat, self.switch_mouse, now) {
                    self.switch_step = Some(now);
                    if !repeat {
                        self.switch_mouse = false;
                    }
                    self.choose(if back { -1 } else { 1 });
                }
            }
            Key::SwitchKey(k) => self.switch_key(VIRTUAL_KEY(k)),
            Key::SwitchDone => {
                let to = self.st.switch.get(self.st.selected).copied();
                self.end_switch();
                if let Some(h) = to {
                    wins::activate(h);
                }
            }
        }
    }
    fn choose(&mut self, by: isize) {
        let n = self.st.switch.len();
        if n > 0 {
            self.st.selected = (self.st.selected as isize + by).rem_euclid(n as isize) as usize;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_switcher(&mut self) {
        if keys::SWITCHING.load(Relaxed) && !self.switch_all.is_empty() {
            self.open(What::Switcher, Some(self.here()), None);
        }
    }
    pub fn end_switch(&mut self) {
        self.cancel(Tick::Switcher);
        keys::SWITCHING.store(false, Relaxed);
        self.st.switch.clear();
        self.switch_all.clear();
        self.switch_mouse = false;
        self.switch_step = None;
        if self.panel() == Some(&What::Switcher) {
            self.close(false);
        }
    }
    fn switch_key(&mut self, k: VIRTUAL_KEY) {
        let filter = !self.st.draft(Field::Filter).is_empty();
        if switcher_close_all_key(k, filter) {
            return self.close_all_switcher();
        }
        match k {
            VK_ESCAPE => return self.end_switch(),
            VK_LEFT => return self.choose(-1),
            VK_RIGHT => return self.choose(1),
            VK_UP | VK_DOWN => return self.go_switcher(if k == VK_UP { -1.0 } else { 1.0 }),
            VK_DELETE => {
                if let Some(h) = self.st.switch.get(self.st.selected).copied() {
                    wins::close(h);
                    self.switcher_closed(h);
                }
                return;
            }
            VK_RETURN => return self.key(keys::Key::SwitchDone),
            VIRTUAL_KEY(0x31..=0x39) if !filter => {
                let i = (k.0 - VK_1.0) as usize;
                if i < self.st.switch.len() {
                    self.st.selected = i;
                    self.key(keys::Key::SwitchDone);
                }
                return;
            }
            VK_BACK => self.st.drafts.entry(Field::Filter).or_default().delete(Move::Left),
            _ => {
                let c = unsafe { char::from_u32(MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_CHAR) & 0xffff) };
                let Some(c) = c.filter(|c| c.is_alphanumeric() || *c == ' ') else { return };
                self.st.drafts.entry(Field::Filter).or_default().insert(&c.to_lowercase().to_string());
            }
        }
        self.filter_switcher();
    }
    pub(crate) fn switcher_closed(&mut self, h: isize) {
        self.st.switch.retain(|x| *x != h);
        self.switch_all.retain(|x| *x != h);
        self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
        self.dirty |= topic::VIEW;
        if self.st.switch.is_empty() && self.switch_all.is_empty() {
            self.end_switch();
        }
    }
    pub(crate) fn close_all_switcher(&mut self) {
        let targets = std::mem::take(&mut self.switch_all);
        for h in &targets {
            wins::close(*h);
        }
        self.st.switch.clear();
        self.st.selected = 0;
        self.end_switch();
        self.after(Tick::Windows, 200);
    }
    /// One row up or down.
    fn go_switcher(&mut self, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let Some(here) = s.page.out.spots.get(self.st.selected).map(|s| s.r) else { return };
        let best = s.page.out.spots.iter().enumerate().filter(|(_, s)| (s.r.y - here.y) * dy > 1.0).min_by(|a, b| {
            let d = |r: &Rect| (r.y - here.y).abs() * 10.0 + (r.cx() - here.cx()).abs();
            d(&a.1.r).total_cmp(&d(&b.1.r))
        });
        if let Some((i, _)) = best {
            self.st.selected = i;
            self.dirty |= topic::VIEW;
        }
    }
    fn filter_switcher(&mut self) {
        let q = self.st.draft(Field::Filter).trim().to_string();
        let st = &self.st;
        let fits = |h: &isize| {
            let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) else { return false };
            let app = st.owner.get(h).map(|o| st.app_name(o)).unwrap_or_default();
            q.is_empty() || smooth_core::search::score(&q, &app).max(smooth_core::search::score(&q, &w.title)).is_some()
        };
        let v: Vec<isize> = self.switch_all.iter().filter(|h| fits(h)).copied().collect();
        self.st.switch = v;
        self.st.selected = 0;
        self.dirty |= topic::VIEW | topic::EDIT;
        if self.waiting(Tick::Switcher) {
            self.later(Tick::Switcher, 0);
        }
    }

    /// Put a panel that opened by itself under the user's control.
    fn keep_open(&mut self, h: isize) {
        self.soft = false;
        self.cancel(Tick::Unhover);
        if !self.run.hands_off {
            win::focus(h);
        }
    }

    // Dragging from other programs.

    /// The app button on the bar under a point of screen `n`.
    fn app_under(&self, n: usize, x: f32, y: f32) -> Option<String> {
        let (slot, place) = self.screens[n].hit(&self.st, x, y)?;
        if slot != Slot::Bar(Island::Apps) {
            return None;
        }
        let (spot, _) = self.screens[n].spot(slot, place?)?;
        match &spot.act {
            Act::App(id) if !id.starts_with("folder:") => Some(id.clone()),
            _ => None,
        }
    }
    pub fn dragged(&mut self, h: isize, at: Option<(i32, i32)>) {
        let Some(n) = self.index(h) else { return };
        match at {
            Some((x, y)) => {
                self.at_the_edge(n);
                let (x, y) = self.screens[n].point(x, y);
                let monitor = self.screens[n].m.id;
                // Resting on an app on the bar brings its window forward, like the Windows taskbar,
                // so the file can be dropped onto the window.
                let target = self.app_under(n, x, y).map(|id| (id, monitor));
                if self.drag_raised.as_ref() != target.as_ref() {
                    self.drag_raised = None;
                }
                match &target {
                    Some(t) if self.drag_raised.is_none() => {
                        if self.drag_app.as_ref() != Some(t) {
                            self.drag_app = Some(t.clone());
                            self.later(Tick::DragApp, 250);
                        }
                    }
                    _ => {
                        self.drag_app = None;
                        self.cancel(Tick::DragApp);
                    }
                }
                let on_pill = matches!(self.screens[n].hit(&self.st, x, y), Some((Slot::Bar(Island::Pill), _)));
                if on_pill && self.shown.panel.is_none() && self.st.cfg.home.stash {
                    (self.st.tab, self.st.day) = (Tab::Stash, self.st.today());
                    if let (m, Some(r)) = (self.screens[n].m.id, self.screens[n].island(Island::Pill)) {
                        self.open_soft(What::Home, m, r);
                    }
                }
                self.cancel(Tick::Unhover);
            }
            None => {
                self.drag_app = None;
                self.drag_raised = None;
                self.cancel(Tick::DragApp);
                self.after(Tick::Unhover, 350);
            }
        }
    }
    pub fn dropped(&mut self, _h: isize, files: Vec<String>, text: Option<String>) {
        use smooth_core::stash::StashKind;
        self.drag_app = None;
        self.drag_raised = None;
        self.cancel(Tick::DragApp);
        if !files.is_empty() {
            // A drop straight on an app button opens the files with that app; they also stay in the stash.
            let (cx, cy) = util::cursor();
            let monitor = util::monitor_at(cx, cy);
            let app = self.screens.iter().position(|s| s.m.id == monitor).and_then(|n| {
                let (x, y) = self.screens[n].point(cx - self.screens[n].m.x, cy - self.screens[n].m.y);
                self.app_under(n, x, y)
            });
            if let Some(id) = app {
                if let Some(hwnd) = crate::app::app_window(&self.st.windows_on(&id, monitor), self.st.active) {
                    wins::activate(hwnd);
                    self.st.active = hwnd;
                    self.dirty |= topic::APPS;
                    self.after(Tick::Windows, 80);
                }
                if let Some(target) = self.st.app(&id).map(|a| a.target.clone()).filter(|t| !t.is_empty()) {
                    let args = files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(" ");
                    util::thread("launch", move || {
                        util::run(&target, &args, false);
                    });
                }
            }
            self.keep(StashKind::Files(files));
        } else if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
            self.keep(StashKind::Text(t));
        }
        self.after(Tick::Unhover, 1200);
    }
    /// Asked for by a screen reader.
    pub fn asked(&mut self, h: isize, id: usize, what: Ask) {
        let Some((slot, place)) = crate::uia::decode(id) else { return };
        let Some(n) = self.index(h) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        match (what, &s.act) {
            (Ask::Focus, _) => self.focus_on(n, slot, place),
            (Ask::Value(v), Act::Slide(x)) => {
                self.slide_to(x, v);
                self.slide_end(x);
            }
            (Ask::Text(t), Act::Field(f)) => {
                self.set_field(Some(*f));
                self.st.drafts.insert(*f, TextBox::new(&t));
                self.dirty |= topic::EDIT;
                self.edited(*f);
            }
            _ => self.act(s.act, At { monitor: self.screens[n].m.id, slot, from: r, x: r.x, y: r.bottom() }),
        }
    }

    /// Beside the pointer, far enough for its shadow not to change the colour being picked.
    pub fn cursor_tip(&mut self, text: String, x: i32, y: i32) {
        let id = util::monitor_at(x, y);
        let Some(s) = self.screens.iter().find(|s| s.m.id == id) else { return };
        let (ux, uy) = s.point(x - s.m.x, y - s.m.y);
        let side = if ux + 180.0 > s.ctx.w { -90.0 } else { 90.0 };
        self.shown.picker = Some(Panel { what: What::Tip(text), monitor: id, from: rect(ux + side - 20.0, uy + 10.0, 40.0, 20.0) });
        self.dirty |= topic::VIEW;
    }
}

/// Keep the bar shortcut, and also recognize the volume button in hidden icons.
fn same_quick_size(a: &str, b: &str) -> bool {
    (a.starts_with("quick-tile:") && b.starts_with("quick-tile:"))
        || (a.starts_with("quick-slider:") && b.starts_with("quick-slider:"))
        || (a.starts_with("quick-card:") && b.starts_with("quick-card:"))
}

fn can_reorder_quick(source: &str, target: &str) -> bool {
    source != target && same_quick_size(source, target)
}

fn quick_tile(key: &str) -> Option<smooth_core::config::QuickTile> {
    smooth_core::config::QuickTile::ALL.iter().copied().find(|tile| key == format!("quick-tile:{tile:?}"))
}

fn quick_slider(key: &str) -> Option<smooth_core::config::QuickSlider> {
    smooth_core::config::QuickSlider::ALL.iter().copied().find(|slider| key == format!("quick-slider:{slider:?}"))
}

fn quick_card(key: &str) -> Option<smooth_core::config::QuickCard> {
    smooth_core::config::QuickCard::ALL.iter().copied().find(|card| key == format!("quick-card:{card:?}"))
}

fn quick_slider_key(slide: &Slide) -> Option<String> {
    match slide {
        Slide::Brightness(_) => Some("quick-slider:Brightness".into()),
        Slide::Volume => Some("quick-slider:Volume".into()),
        _ => None,
    }
}

fn wheel_adjusts_volume(surface: Option<&What>, alt: Option<&Act>) -> bool {
    matches!(surface, Some(What::Island(Island::Pill | Island::Status))) || matches!(alt, Some(Act::Open(What::Menu(Menu::Volume))))
}

fn nudge_slider(value: f32, steps: i32) -> f32 {
    (value + steps as f32 / 100.0).clamp(0.0, 1.0)
}

/// Pick the next or previous window in a hovered app's preview list.
fn wheel_window(windows: &[isize], active: isize, delta: i32) -> Option<isize> {
    if windows.len() < 2 || delta == 0 {
        return None;
    }
    let current = windows.iter().position(|h| *h == active);
    let next = match (current, delta > 0) {
        (Some(i), true) => (i + windows.len() - 1) % windows.len(),
        (Some(i), false) => (i + 1) % windows.len(),
        (None, true) => windows.len() - 1,
        (None, false) => 0,
    };
    Some(windows[next])
}

fn volume_wheel_steps(turned: &mut i32, delta: i32, step: u8) -> i32 {
    // Fine wheels send many small steps; retain fractions of a percentage point.
    *turned += delta * i32::from(step);
    let steps = *turned / 120;
    *turned -= steps * 120;
    steps
}

fn capture_preserves_popup(act: Option<&Act>) -> bool {
    matches!(act, Some(Act::Screenshot)) || matches!(act, Some(Act::Url(url)) if url.starts_with("ms-screenclip:"))
}

/// How long the pointer rests on the Home button before its panel opens.
const HOME_HOVER_MS: u64 = 200;

/// The merged Home button: the Show desktop button at the end of the status box. Clicking it shows
/// the desktop, while hovering it opens the Home panel.
fn is_home_button(slot: Option<Slot>, act: Option<&Act>) -> bool {
    slot == Some(Slot::Bar(Island::Status)) && matches!(act, Some(Act::Desktop))
}

fn volume_moves_icon(dx: f32, dy: f32, edge: smooth_core::config::Edge, over_target: bool, adjust_only: bool) -> bool {
    if adjust_only || dx.hypot(dy) <= APP_DRAG {
        return false;
    }
    let inward = if edge == smooth_core::config::Edge::Bottom { -dy } else { dy };
    over_target || inward > 14.0 && dy.abs() > dx.abs() * 0.5
}

#[test]
fn volume_can_move_to_neighbors_or_towards_overflow_without_losing_ctrl_adjustment() {
    use smooth_core::config::Edge;
    assert!(volume_moves_icon(-30.0, 0.0, Edge::Bottom, true, false));
    assert!(volume_moves_icon(30.0, 0.0, Edge::Bottom, true, false));
    assert!(volume_moves_icon(8.0, -30.0, Edge::Bottom, false, false));
    assert!(volume_moves_icon(8.0, 30.0, Edge::Top, false, false));
    assert!(!volume_moves_icon(30.0, 0.0, Edge::Bottom, false, false));
    assert!(!volume_moves_icon(1.0, 1.0, Edge::Bottom, true, false));
    assert!(!volume_moves_icon(-30.0, -30.0, Edge::Bottom, true, true));
}

fn first_tray<'a>(mut spots: impl Iterator<Item = (Place, &'a Act)>) -> Option<Place> {
    spots.find_map(|(p, a)| matches!(a, Act::Tray(_)).then_some(p))
}

/// A window preview the pointer has landed on: only the previews of an app switch windows on hover.
fn preview_switch(panel: Option<&What>, hit: Option<(isize, Slot, Option<Place>)>, act: Option<&Act>) -> Option<isize> {
    match (panel, hit, act) {
        (Some(What::Windows(_)), Some((_, Slot::Pop, Some(_))), Some(Act::Window(h))) => Some(*h),
        _ => None,
    }
}

fn pointer_moved(origin: &mut Option<(i32, i32)>, at: (i32, i32)) -> bool {
    match *origin {
        Some(start) if (at.0 - start.0).abs().max((at.1 - start.1).abs()) <= 4 => false,
        Some(_) => {
            *origin = None;
            true
        }
        None => true,
    }
}

/// Whether a press or held repeat should move the Alt+Tab choice. Auto-repeat is paced so the
/// ring stays readable, and a pointer that has chosen a tile wins over held Tab.
fn switch_step(last: Option<Instant>, repeat: bool, mouse: bool, now: Instant) -> bool {
    !(repeat && (mouse || last.is_some_and(|t| now.saturating_duration_since(t) < SWITCH_HOLD)))
}

fn switcher_close_all_key(k: VIRTUAL_KEY, filtering: bool) -> bool {
    k == VK_P && !filtering
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_nudges_quick_settings_sliders_without_leaving_their_range() {
        assert_eq!(nudge_slider(0.5, 5), 0.55);
        assert_eq!(nudge_slider(0.5, -5), 0.45);
        assert_eq!(nudge_slider(0.98, 5), 1.0);
        assert_eq!(nudge_slider(0.02, -5), 0.0);
    }

    #[test]
    fn quick_reordering_requires_a_different_control_of_the_same_size() {
        assert!(!can_reorder_quick("quick-slider:Brightness", "quick-slider:Brightness"));
        assert!(can_reorder_quick("quick-slider:Brightness", "quick-slider:Volume"));
        assert!(can_reorder_quick("quick-tile:Quiet", "quick-tile:Focus"));
        assert!(!can_reorder_quick("quick-slider:Brightness", "quick-card:Sound"));
    }

    #[test]
    fn wheel_cycles_windows_in_the_preview_order() {
        let windows = [10, 20, 30];
        assert_eq!(wheel_window(&windows, 20, -120), Some(30));
        assert_eq!(wheel_window(&windows, 20, 120), Some(10));
        assert_eq!(wheel_window(&windows, 30, -120), Some(10));
        assert_eq!(wheel_window(&windows, 10, 120), Some(30));
        assert_eq!(wheel_window(&windows, 99, -120), Some(10));
        assert_eq!(wheel_window(&windows, 99, 120), Some(30));
        assert_eq!(wheel_window(&windows[..1], 10, -120), None);
        assert_eq!(wheel_window(&windows, 20, 0), None);
    }

    #[test]
    fn hovering_the_status_desktop_button_is_the_merged_home_button() {
        assert!(is_home_button(Some(Slot::Bar(Island::Status)), Some(&Act::Desktop)));
        assert!(!is_home_button(Some(Slot::Bar(Island::Apps)), Some(&Act::Desktop)));
        assert!(!is_home_button(Some(Slot::Bar(Island::Status)), Some(&Act::Screenshot)));
        assert!(!is_home_button(Some(Slot::Pop), Some(&Act::Desktop)));
        assert!(!is_home_button(None, Some(&Act::Desktop)));
    }

    #[test]
    fn screenshot_hover_keeps_the_current_popup() {
        assert!(capture_preserves_popup(Some(&Act::Screenshot)));
        assert!(capture_preserves_popup(Some(&Act::Url("ms-screenclip:".into()))));
        assert!(!capture_preserves_popup(Some(&Act::Url("https://example.com".into()))));
        assert!(!capture_preserves_popup(None));
        assert!(!capture_preserves_popup(Some(&Act::Desktop)));
    }

    #[test]
    fn wheel_finds_volume_in_hidden_icons_without_changing_other_buttons() {
        let volume = Act::Open(What::Menu(Menu::Volume));
        let network = Act::Open(What::Menu(Menu::Network));
        assert!(wheel_adjusts_volume(Some(&What::Overflow), Some(&volume)));
        assert!(!wheel_adjusts_volume(Some(&What::Overflow), Some(&network)));
        assert!(!wheel_adjusts_volume(Some(&What::Overflow), None));
        assert!(!wheel_adjusts_volume(None, None));
        assert!(wheel_adjusts_volume(Some(&What::Island(Island::Status)), None));
        assert!(wheel_adjusts_volume(Some(&What::Island(Island::Pill)), None));
        assert!(!wheel_adjusts_volume(Some(&What::Island(Island::Apps)), None));
    }

    #[test]
    fn volume_wheel_handles_both_directions_and_fine_steps() {
        let mut turned = 0;
        assert_eq!(volume_wheel_steps(&mut turned, 120, 2), 2);
        assert_eq!(volume_wheel_steps(&mut turned, -120, 2), -2);
        assert_eq!(volume_wheel_steps(&mut turned, 15, 2), 0);
        assert_eq!(volume_wheel_steps(&mut turned, 15, 2), 0);
        assert_eq!(volume_wheel_steps(&mut turned, 15, 2), 0);
        assert_eq!(volume_wheel_steps(&mut turned, 15, 2), 1);
        assert_eq!(turned, 0);
        assert_eq!(volume_wheel_steps(&mut turned, -30, 2), 0);
        assert_eq!(volume_wheel_steps(&mut turned, -30, 2), -1);
        assert_eq!(volume_wheel_steps(&mut turned, 120, 10), 10);
        assert_eq!(turned, 0);
    }

    #[test]
    fn win_b_skips_controls_and_hidden_icons() {
        let controls = [(Place::Chrome(0), &Act::Wifi(true))];
        assert_eq!(first_tray(controls.into_iter()), None);
        let icons = [(Place::Chrome(1), &Act::Tray(3)), (Place::Chrome(2), &Act::Tray(6))];
        assert_eq!(first_tray(controls.into_iter().chain(icons)), Some(Place::Chrome(1)));
    }

    #[test]
    fn pointing_at_a_window_preview_switches_to_it() {
        let windows = Some(What::Windows("chrome".into()));
        let hit = Some((1, Slot::Pop, Some(Place::Chrome(0))));
        assert_eq!(preview_switch(windows.as_ref(), hit, Some(&Act::Window(42))), Some(42));
        // The Alt+Tab switcher and the close button do not switch on hover.
        assert_eq!(preview_switch(Some(&What::Switcher), hit, Some(&Act::Window(42))), None);
        assert_eq!(preview_switch(windows.as_ref(), hit, Some(&Act::CloseWindow(42))), None);
        assert_eq!(preview_switch(windows.as_ref(), Some((1, Slot::Pop, None)), Some(&Act::Window(42))), None);
    }

    #[test]
    fn switcher_ignores_still_cursor_until_it_moves() {
        let mut origin = Some((500, 300));
        assert!(!pointer_moved(&mut origin, (500, 300)));
        assert!(!pointer_moved(&mut origin, (504, 297)));
        assert_eq!(origin, Some((500, 300)));
        assert!(pointer_moved(&mut origin, (505, 300)));
        assert_eq!(origin, None);
        assert!(pointer_moved(&mut origin, (500, 300)));
    }

    #[test]
    fn switcher_p_closes_all_only_before_filtering_begins() {
        assert!(switcher_close_all_key(VK_P, false));
        assert!(!switcher_close_all_key(VK_P, true));
        assert!(!switcher_close_all_key(VK_DELETE, false));
        assert!(!switcher_close_all_key(VK_ESCAPE, false));
    }

    #[test]
    fn held_alt_tab_is_paced_and_yields_to_the_pointer() {
        let t = Instant::now();
        assert!(switch_step(None, false, false, t));
        assert!(!switch_step(Some(t), true, false, t + Duration::from_millis(80)));
        assert!(switch_step(Some(t), true, false, t + SWITCH_HOLD));
        assert!(!switch_step(Some(t), true, true, t + Duration::from_secs(2)));
        // A fresh Tab press takes the choice back from the pointer.
        assert!(switch_step(Some(t), false, true, t + Duration::from_millis(20)));
    }
}
