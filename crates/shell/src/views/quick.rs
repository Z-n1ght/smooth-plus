//! Quick settings: what the status island grows into.
use super::bar::{battery_glyph, net_glyph, percent, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::BluetoothIcon;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::power::Mode;
use std::rc::Rc;

const W: f32 = 384.0;
const PAD: f32 = 16.0;
const TRAY_COLS: usize = 8;
const QUICK_COLS: usize = 5;
const QUICK_ROW: f32 = 58.0;
const QUICK_GAP: f32 = 6.0;
const QUICK_CARD_ROW: f32 = 62.0;
const QUICK_CARD_GAP: f32 = 8.0;
const QUICK_CARD_COLS: usize = 2;
const MIXER_AREA: f32 = 194.0;

fn tray(st: &State) -> Vec<usize> {
    st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).collect()
}

fn show_grid(st: &State, ctx: Ctx) -> bool {
    !st.cfg.tray.chevron || st.tray_icons(ctx.w).overflow.is_empty()
}

fn quick_rows(count: usize) -> usize {
    count.min(smooth_core::config::QuickTile::ALL.len()).div_ceil(QUICK_COLS)
}

fn quick_tiles_height(count: usize) -> f32 {
    let rows = quick_rows(count);
    if rows == 0 {
        0.0
    } else {
        rows as f32 * QUICK_ROW + (rows - 1) as f32 * QUICK_GAP
    }
}

fn quick_card_rows(count: usize) -> usize {
    count.min(smooth_core::config::QuickCard::ALL.len()).div_ceil(QUICK_CARD_COLS)
}

fn quick_cards_height(count: usize) -> f32 {
    let rows = quick_card_rows(count);
    if rows == 0 {
        0.0
    } else {
        rows as f32 * QUICK_CARD_ROW + (rows - 1) as f32 * QUICK_CARD_GAP
    }
}

fn quick_slider_count(sliders: &[smooth_core::config::QuickSlider], has_brightness: bool) -> usize {
    sliders.iter().filter(|slider| **slider != smooth_core::config::QuickSlider::Brightness || has_brightness).count()
}

fn tiles_area(st: &State) -> f32 {
    if st.mixer {
        MIXER_AREA.max(quick_tiles_height(st.cfg.quick.tiles.len()))
    } else {
        quick_tiles_height(st.cfg.quick.tiles.len())
    }
}

fn tray_label(st: &State, i: usize) -> String {
    let icon = &st.tray[i];
    if !icon.tip.trim().is_empty() {
        return icon.tip.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    if let Some((app, _)) = icon.pin_key.strip_prefix("app:").and_then(|key| key.rsplit_once(':')) {
        return smooth_core::i18n::capital(app);
    }
    tr("App in the background").to_string()
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| {
        cfg.tray.attention.retain(|k| *k != key);
        cfg.bar.toggle_tray_pin(&key);
    }))
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    tray_icon_in(ui, i, q, false);
}
/// A pinned tray icon in the shared status box nudges up on its own while pointed at.
pub(super) fn bar_tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    tray_icon_in(ui, i, q, true);
}
fn tray_icon_in(ui: &mut Ui, i: usize, q: Rect, lift: bool) {
    let tip = tray_label(ui.st, i);
    let key = ui.st.tray[i].pin_key.clone();
    let index = ui.out.spots.len();
    let draw = if lift { ui.lifted(index, q) } else { q };
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.drag = Some(key);
    s.alt = Act::TrayMenu(i);
    s.tip = Some(tip);
    let size = (ui.st.cfg.tray.icon_size as f32).min(q.w - 2.0).min(q.h - 2.0);
    if lift {
        let id = format!("tray:{i}");
        let draw = ui.st.icon(&id).map_or_else(|| Drawn::Letter(ui.st.app_name(&id)), |b| Drawn::Icon(b, 1.0));
        ui.out.sprites.push(Sprite { key: format!("tray-button:{i}"), r: ui.lifted(index, q).center(size, size), draw, magnify: false });
    } else {
        ui.picture(&IconRef::File(format!("tray:{i}")), draw.center(size, size));
    }
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    st.screens.iter().find(|s| s.monitor == ctx.monitor)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
}

#[test]
fn quick_settings_height_tracks_shortcut_rows() {
    assert_eq!(quick_rows(0), 0);
    assert_eq!(quick_tiles_height(0), 0.0);
    assert_eq!(quick_rows(5), 1);
    assert_eq!(quick_tiles_height(5), QUICK_ROW);
    assert_eq!(quick_rows(6), 2);
    assert_eq!(quick_tiles_height(6), QUICK_ROW * 2.0 + QUICK_GAP);
    assert_eq!(quick_rows(10), 2);
    assert_eq!(quick_rows(11), 3);
    assert_eq!(quick_tiles_height(11), QUICK_ROW * 3.0 + QUICK_GAP * 2.0);
    assert_eq!(quick_rows(usize::MAX), smooth_core::config::QuickTile::ALL.len().div_ceil(QUICK_COLS));
}

#[test]
fn quick_settings_height_tracks_visible_wide_cards() {
    assert_eq!(quick_card_rows(0), 0);
    assert_eq!(quick_cards_height(0), 0.0);
    assert_eq!(quick_card_rows(1), 1);
    assert_eq!(quick_cards_height(1), QUICK_CARD_ROW);
    assert_eq!(quick_cards_height(2), QUICK_CARD_ROW);
    assert_eq!(quick_card_rows(3), 2);
    assert_eq!(quick_cards_height(3), QUICK_CARD_ROW * 2.0 + QUICK_CARD_GAP);
    assert_eq!(quick_cards_height(4), QUICK_CARD_ROW * 2.0 + QUICK_CARD_GAP);
}

#[test]
fn quick_settings_height_tracks_visible_sliders() {
    use smooth_core::config::QuickSlider::*;
    assert_eq!(quick_slider_count(&[], true), 0);
    assert_eq!(quick_slider_count(&[Volume], false), 1);
    assert_eq!(quick_slider_count(&[Brightness, Volume], false), 1);
    assert_eq!(quick_slider_count(&[Brightness, Volume], true), 2);
}

fn main_height(st: &State, ctx: Ctx) -> f32 {
    let sliders = quick_slider_count(&st.cfg.quick.sliders, brightness(st, ctx).is_some()) as f32;
    let rows = if show_grid(st, ctx) { tray(st).len().div_ceil(TRAY_COLS).min(2) } else { 0 };
    let icons = if rows > 0 { 28.0 + rows as f32 * 42.0 + 8.0 } else { 0.0 };
    let cards = quick_cards_height(st.cfg.quick.cards.len());
    let cards_gap = if cards > 0.0 { 12.0 } else { 0.0 };
    PAD * 2.0 + cards + cards_gap + sliders * 48.0 + tiles_area(st) + icons + 36.0
}

pub fn size(st: &State, ctx: Ctx, q: Quick) -> (f32, f32) {
    let h = match q {
        Quick::Main => main_height(st, ctx),
        Quick::Wifi | Quick::Bluetooth => 440.0,
        Quick::Vpn => (PAD * 2.0 + 48.0 + 44.0 + st.net.vpns.len().max(1) as f32 * 48.0).min(500.0),
        Quick::Tray => (PAD * 2.0 + 48.0 + tray(st).len().max(1) as f32 * 46.0).min(500.0),
        Quick::Sound => (PAD * 2.0 + 48.0 + 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)).min(620.0),
        Quick::Power => {
            PAD * 2.0
                + 48.0
                + if st.battery.is_some() { 76.0 } else { 0.0 }
                + if st.mode.is_some() { 28.0 + 40.0 + 12.0 } else { 0.0 }
                + 28.0
                + st.plans.len() as f32 * 42.0
                + if st.drives.is_empty() { 0.0 } else { 36.0 + st.drives.len() as f32 * 42.0 }
                + 44.0
        }
    };
    (W, h.min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area().inset(PAD, PAD);
    match q {
        Quick::Main => {
            let height = main_height(ui.st, ui.ctx) - 2.0 * PAD;
            if !ui.st.mixer && height > a.h + 0.5 {
                ui.out.body = Some((a, height));
            } else {
                main(ui, a, false);
            }
        }
        Quick::Tray => {
            let mut a = a;
            head(ui, &mut a, tr("Show on the bar"), None);
            let n = tray(ui.st).len();
            if n == 0 {
                ui.center(tr("No tray icons"), a, 13.0, 400, ui.c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * 46.0));
            }
        }
        Quick::Wifi => wifi(ui, a),
        Quick::Bluetooth => bluetooth(ui, a),
        Quick::Sound => {
            let mut a = a;
            head(ui, &mut a, tr("Sound"), None);
            let st = ui.st;
            ui.out.body = Some((a, 28.0 + st.sound.devices.len() as f32 * 44.0 + 44.0 + session_height(st)));
        }
        Quick::Power => power(ui, a),
        Quick::Vpn => {
            let mut a = a;
            head(ui, &mut a, tr("VPN"), None);
            if ui.st.net.vpns.is_empty() {
                ui.empty(a, g::SHIELD, tr("No VPN connections"), "");
            } else {
                ui.out.body = Some((a, ui.st.net.vpns.len() as f32 * 48.0));
            }
        }
    }
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, switch: Option<(bool, Act)>) {
    let mut h = a.cut_top(36.0);
    a.cut_top(12.0);
    ui.icon_button(h.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::Open(What::Quick(Quick::Main)));
    h.cut_left(8.0);
    if let Some((on, act)) = switch {
        ui.toggle(h.cut_right(46.0), 0.0, 12.0, on, title, act);
    }
    ui.text(title, h, 15.0, 600, ui.c.text);
}

/// A wide tile: the left part switches, the arrow leads further.
#[allow(clippy::too_many_arguments)]
fn wide(ui: &mut Ui, r: Rect, card: smooth_core::config::QuickCard, glyph: char, title: &str, sub: &str, on: bool, act: Act, more: Option<Act>) {
    let c = ui.c;
    let key = format!("quick-card:{card:?}");
    let held = ui.st.quick_drag.as_deref() == Some(key.as_str());
    let draw = if held { r.inset(-3.0, -3.0) } else { r };
    ui.p.fill(draw, 17.0, if on { c.accent.alpha(0.24) } else { c.card });
    let s = ui.spot(r, &format!("{title}: {sub}"), 17.0, act);
    s.drag = Some(key);
    s.role = Role::Toggle(on);
    let mut a = draw.inset(11.0, 0.0);
    let i = a.cut_left(36.0).center(36.0, 36.0);
    ui.p.circle(i.cx(), i.cy(), if held { 20.0 } else { 18.0 }, if on { c.accent } else { c.track });
    ui.p.icon(glyph, i, if held { 20.0 } else { 16.0 }, if on { c.on_accent } else { c.text });
    a.cut_left(10.0);
    if let Some(m) = more {
        let b = a.cut_right(22.0);
        ui.p.icon(g::RIGHT, b, 11.0, c.dim);
        ui.spot(rect(b.x - 6.0, r.y, r.right() - b.x + 6.0, r.h), &format!("{title}: {}", tr("more")), 17.0, m);
    }
    ui.text(title, rect(a.x, a.cy() - 18.0, a.w, 18.0), 13.0, 600, c.text);
    ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 11.5, 400, c.dim);
}

fn small(ui: &mut Ui, r: Rect, tile: smooth_core::config::QuickTile, glyph: char, label: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let lit = on == Some(true);
    let key = format!("quick-tile:{tile:?}");
    let held = ui.st.quick_drag.as_deref() == Some(key.as_str());
    let draw = if held { r.inset(-3.0, -3.0) } else { r };
    ui.p.fill(draw, 15.0, if lit { c.accent } else { c.card });
    ui.p.icon(glyph, rect(draw.x, draw.y + 9.0, draw.w, 24.0), if held { 22.0 } else { 17.0 }, if lit { c.on_accent } else { c.text });
    ui.center(label, rect(draw.x + 3.0, draw.bottom() - 25.0, draw.w - 6.0, 16.0), 10.8, 400, if lit { c.on_accent } else { c.dim });
    let s = ui.spot(r, label, 15.0, act);
    s.drag = Some(format!("quick-tile:{tile:?}"));
    if let Some(v) = on {
        s.role = Role::Toggle(v);
    }
}

pub fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Efficiency => tr("Efficiency"),
        Mode::Balanced => tr("Balanced"),
        Mode::Performance => tr("Performance"),
    }
}

fn draw_card(ui: &mut Ui, r: Rect, card: smooth_core::config::QuickCard) {
    let st = ui.st;
    let n = &st.net;
    match card {
        smooth_core::config::QuickCard::Network => {
            let name = if n.name.is_empty() { tr("Not connected") } else { &n.name };
            match n.wifi {
                Some(on) if n.wireless || n.name.is_empty() => {
                    wide(ui, r, card, if on { net_glyph(st) } else { g::WIFI[0] }, "Wi-Fi", if on { name } else { tr("Off") }, on, Act::Wifi(!on), Some(Act::Open(What::Quick(Quick::Wifi))))
                }
                w => wide(
                    ui,
                    r,
                    card,
                    net_glyph(st),
                    tr("Network"),
                    name,
                    n.online,
                    if w.is_some() { Act::Open(What::Quick(Quick::Wifi)) } else { Act::Url("ms-settings:network".into()) },
                    w.map(|_| Act::Open(What::Quick(Quick::Wifi))),
                ),
            }
        }
        smooth_core::config::QuickCard::Bluetooth => {
            let bt = n.bluetooth.unwrap_or(false);
            let sub = match n.devices.iter().find(|d| d.connected) {
                _ if n.bluetooth.is_none() => tr("Not available"),
                _ if !bt => tr("Off"),
                Some(d) => &d.name,
                None => tr("On"),
            };
            wide(ui, r, card, g::BLUETOOTH, "Bluetooth", sub, bt, Act::Bluetooth(!bt), n.bluetooth.map(|_| Act::Open(What::Quick(Quick::Bluetooth))));
        }
        smooth_core::config::QuickCard::Sound => {
            let out = st.sound.devices.iter().find(|d| d.id == st.sound.device);
            wide(
                ui,
                r,
                card,
                if out.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER },
                tr("Sound"),
                out.map_or(tr("No output"), |d| &d.name),
                !st.sound.muted && out.is_some(),
                Act::Mute,
                Some(Act::Open(What::Quick(Quick::Sound))),
            );
        }
        smooth_core::config::QuickCard::Power => {
            let plan = st.mode.map(mode_name).or(st.plans.iter().find(|p| p.active).map(|p| p.name.as_str())).unwrap_or("");
            let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
            wide(ui, r, card, if saver { g::LEAF } else { g::SPEED }, tr("Power"), plan, saver, Act::Open(What::Quick(Quick::Power)), Some(Act::Open(What::Quick(Quick::Power))));
        }
    }
}

fn cards(ui: &mut Ui, mut area: Rect) {
    let order = ui.st.cfg.quick.cards.clone();
    let rows = quick_card_rows(order.len());
    for (index, row) in order.chunks(QUICK_CARD_COLS).enumerate() {
        for (card, r) in row.iter().zip(area.cut_top(QUICK_CARD_ROW).columns(QUICK_CARD_COLS, QUICK_CARD_GAP)) {
            draw_card(ui, r, *card);
        }
        if index + 1 < rows {
            area.cut_top(QUICK_CARD_GAP);
        }
    }
}

fn main(ui: &mut Ui, mut a: Rect, scrolled: bool) {
    let (st, c) = (ui.st, ui.c);
    let card_height = quick_cards_height(st.cfg.quick.cards.len());
    if card_height > 0.0 {
        cards(ui, a.cut_top(card_height));
        a.cut_top(12.0);
    }
    let label = tr("Volume mixer");
    for slider in st.cfg.quick.sliders.iter().copied() {
        match slider {
            smooth_core::config::QuickSlider::Brightness => {
                if let Some(screen) = brightness(st, ui.ctx) {
                    ui.slider_with_value(a.cut_top(38.0), screen.level, Some(g::SUN), tr("Brightness"), Slide::Brightness(screen.monitor), Some(&percent(screen.level)));
                    a.cut_top(10.0);
                }
            }
            smooth_core::config::QuickSlider::Volume => {
                let mut volume = a.cut_top(38.0);
                let button = volume.cut_right(38.0);
                volume.cut_right(6.0);
                let level = if st.sound.muted { 0.0 } else { st.sound.volume };
                ui.slider_with_value(volume, level, Some(volume_glyph(st)), tr("Volume"), Slide::Volume, Some(&percent(level)));
                // A short screen needs the scrolling surface for the whole page. Use the full mixer there.
                let mixer = if scrolled { Act::Open(What::Quick(Quick::Sound)) } else { Act::Mixer };
                let toggle = ui.icon_button(button, if st.mixer { g::UP } else { g::DOWN }, label, mixer);
                toggle.role = Role::Toggle(st.mixer);
                toggle.tip = Some(label.into());
                a.cut_top(10.0);
            }
        }
    }

    // Use the tile area so the volume control and the tray stay under the pointer.
    let mut tiles = a.cut_top(tiles_area(st).min((a.h - 36.0).max(0.0)));
    if st.mixer {
        ui.text(label, tiles.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        tiles.cut_bottom(12.0);
        ui.out.body = Some((tiles, session_height(st)));
    } else {
        shortcuts(ui, tiles);
    }
    let icons = tray(st);
    let grid = show_grid(st, ui.ctx) && a.h >= 36.0 + 28.0 + 8.0 + icons.len().div_ceil(TRAY_COLS).min(2) as f32 * 42.0 - 0.5;
    if !icons.is_empty() && grid {
        let mut heading = a.cut_top(28.0).inset(4.0, 0.0);
        let label = tr("Pin icons");
        let width = ui.p.measure(label, 13.0, 600) + 40.0;
        ui.button(heading.cut_right(width), Some(g::PIN), label, Kind::Normal, Act::Open(What::Quick(Quick::Tray)));
        ui.text(tr("In the background"), heading, 12.5, 600, c.dim);
        for row in icons.chunks(TRAY_COLS).take(2) {
            for (i, r) in row.iter().zip(a.cut_top(42.0).columns(TRAY_COLS, 0.0)) {
                tray_icon(ui, *i, r.center(38.0, 38.0));
            }
        }
        a.cut_top(8.0);
    }
    let mut foot = a.cut_top(36.0);
    ui.icon_button(foot.cut_right(36.0), g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power)));
    // Check the update server and open the update panel; a dot marks a newer version (or one being looked for).
    let ur = foot.cut_right(36.0);
    let upd = ui.icon_button(ur, g::UPDATE, tr("New version"), Act::Open(What::Update));
    upd.tip = Some(tr("New version").into());
    if st.update.newer().is_some() || st.update.stage == Stage::Looking {
        ui.p.circle(ur.right() - 10.0, ur.y + 10.0, 2.8, c.accent);
    }
    ui.icon_button(foot.cut_right(36.0), g::SETTINGS, tr("Settings"), Act::Goto(Page::System, 0));
    ui.icon_button(foot.cut_right(36.0), g::LOCK, tr("Lock"), Act::Session(Session::Lock));
    if !icons.is_empty() && !grid {
        ui.icon_button(foot.cut_right(36.0), g::PIN, tr("Pin icons"), Act::Open(What::Quick(Quick::Tray))).tip = Some(tr("Pin icons").into());
    }
    // The three dots collapse Quick settings back to the bar; a right click still opens the hidden icons.
    let more = ui.icon_button(foot.cut_right(36.0), g::MORE, tr("Close"), Act::Close);
    more.tip = Some(tr("Close").into());
    more.alt = Act::Open(What::Overflow);
    if let Some(b) = &st.battery {
        ui.p.icon(battery_glyph(b), foot.cut_left(24.0), 18.0, c.text);
        foot.cut_left(6.0);
        let left = b.minutes.map(|m| format!(" · {}", smooth_core::date::span(m as i64 * 60))).unwrap_or_default();
        ui.text(&format!("{}%{left}", b.percent), foot, 12.5, 400, c.dim);
    } else if let Some(m) = st.in_use.microphone.first() {
        ui.p.icon(g::MIC, foot.cut_left(20.0), 14.0, c.warn);
        foot.cut_left(6.0);
        ui.text(&format!("{} {}", st.app_name(m), tr("is listening")), foot, 12.5, 400, c.dim);
    }
}

fn shortcuts(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let focus = st.timer.as_ref().is_some_and(|t| t.focus);
    let available: [(smooth_core::config::QuickTile, char, &str, Option<bool>, Act); 15] = [
        (smooth_core::config::QuickTile::Quiet, g::BELL, tr("Quiet"), Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true))),
        (smooth_core::config::QuickTile::Focus, g::FOCUS, tr("Focus"), Some(focus), if focus { Act::TimerStop } else { Act::Focus }),
        (smooth_core::config::QuickTile::Theme, g::BRUSH, if c.dark { tr("Dark") } else { tr("Light") }, Some(c.dark), {
            let dark = c.dark;
            Act::Set(Rc::new(move |c| c.look.theme = if dark { smooth_core::config::Theme::Light } else { smooth_core::config::Theme::Dark }))
        }),
        (smooth_core::config::QuickTile::Screenshot, g::PICTURE, tr("Screenshot"), None, Act::Url("ms-screenclip:".into())),
        (smooth_core::config::QuickTile::ColorPicker, g::PICKER, tr("Colour picker"), None, Act::ColorPicker),
        (smooth_core::config::QuickTile::NightLight, g::NIGHT, tr("Night light"), smooth_platform::night_light::active(), Act::NightLight),
        (smooth_core::config::QuickTile::Cast, g::CAST, tr("Cast"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
        (smooth_core::config::QuickTile::Accessibility, g::ACCESS, tr("Accessibility"), None, Act::Url("ms-settings:easeofaccess".into())),
        (smooth_core::config::QuickTile::DarkMode, g::BRUSH, tr("Dark mode"), Some(st.all_dark), Act::AllDark(!st.all_dark)),
        (smooth_core::config::QuickTile::Airplane, g::WIFI[0], tr("Airplane"), st.net.airplane, Act::Airplane(!st.net.airplane.unwrap_or(false))),
        (smooth_core::config::QuickTile::Hotspot, g::WIFI[0], tr("Hotspot"), st.net.hotspot, Act::Hotspot(!st.net.hotspot.unwrap_or(false))),
        (smooth_core::config::QuickTile::Vpn, g::SHIELD, tr("VPN"), Some(st.net.vpns.iter().any(|v| v.connected)), Act::Open(What::Quick(Quick::Vpn))),
        (smooth_core::config::QuickTile::BatterySaver, g::LEAF, tr("Battery saver"), Some(st.battery.is_some_and(|b| b.saver)), Act::Url("ms-settings:batterysaver".into())),
        (smooth_core::config::QuickTile::Microphones, g::MIC, tr("Microphone mute"), st.sound.quiet, Act::Quiet(!st.sound.quiet.unwrap_or(false))),
        (smooth_core::config::QuickTile::Project, g::SCREEN, tr("Project"), None, Act::Url("ms-settings-connectabledevices:devicediscovery".into())),
    ];
    let tiles: Vec<_> =
        st.cfg.quick.tiles.iter().filter_map(|tile| available.iter().find(|(candidate, ..)| candidate == tile).map(|(_, glyph, label, on, act)| (*tile, *glyph, *label, *on, act.clone()))).collect();
    let mut it = tiles.into_iter();
    let rows = quick_rows(st.cfg.quick.tiles.len());
    for row in 0..rows {
        for r in a.cut_top(QUICK_ROW).columns(QUICK_COLS, QUICK_GAP) {
            if let Some((tile, gl, l, on, act)) = it.next() {
                small(ui, r, tile, gl, l, on, act);
            }
        }
        if row + 1 < rows {
            a.cut_top(QUICK_GAP);
        }
    }
}

fn wifi(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.wifi.unwrap_or(false);
    head(ui, &mut a, "Wi-Fi", st.net.wifi.map(|on| (on, Act::Wifi(!on))));
    let foot = a.cut_bottom(36.0);
    let buttons = foot.columns(2, 8.0);
    ui.button(buttons[0], None, tr("Refresh"), Kind::Normal, Act::WifiScan);
    ui.button(buttons[1], None, tr("Network settings"), Kind::Normal, Act::Url("ms-settings:network-wifi".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
    } else if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        ui.button(rect(a.cx() - 90.0, a.bottom() - 110.0, 180.0, 34.0), None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-location".into()));
    } else if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else {
        let ask = st.wifi_ask.is_some() as u8 as f32 * 46.0;
        ui.out.body = Some((a, st.net.networks.len() as f32 * 48.0 + ask));
    }
}

fn bluetooth(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.bluetooth.unwrap_or(false);
    head(ui, &mut a, "Bluetooth", st.net.bluetooth.map(|on| (on, Act::Bluetooth(!on))));
    let foot = a.cut_bottom(36.0);
    ui.button(foot, Some(g::ADD), tr("Devices"), Kind::Normal, Act::Url("ms-settings:bluetooth".into()));
    a.cut_bottom(10.0);
    if !on {
        ui.empty(a, g::BLUETOOTH, tr("Bluetooth is off"), "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, tr("No paired devices"), "");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * 48.0));
    }
}

fn power(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    head(ui, &mut a, tr("Power"), None);
    if let Some(b) = &st.battery {
        let mut r = a.cut_top(64.0);
        a.cut_top(12.0);
        ui.card(r);
        r = r.inset(16.0, 0.0);
        let ring = r.cut_left(44.0);
        let col = if b.percent <= 15 && !b.plugged { c.bad } else { c.good };
        ui.p.ring(ring.cx(), ring.cy(), 18.0, 4.5, b.percent as f32 / 100.0, col, c.track);
        r.cut_left(12.0);
        ui.text(&format!("{}%", b.percent), rect(r.x, r.cy() - 21.0, r.w, 22.0), 17.0, 600, c.text);
        let sub = if b.charging {
            tr("Charging").to_string()
        } else if b.plugged {
            tr("Plugged in").to_string()
        } else {
            b.minutes.map_or(tr("On battery").to_string(), |m| format!("{} {}", smooth_core::date::span(m as i64 * 60), tr("left")))
        };
        ui.text(&sub, rect(r.x, r.cy() + 2.0, r.w, 18.0), 12.5, 400, c.dim);
    }
    if let Some(m) = st.mode {
        ui.text(tr("Mode"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        let items: Vec<_> = [Mode::Efficiency, Mode::Balanced, Mode::Performance].into_iter().map(|x| (mode_name(x).to_string(), x == m, Act::Mode(x))).collect();
        ui.segments(a.cut_top(40.0), &items);
        a.cut_top(12.0);
    }
    ui.text(tr("Plan"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    for p in &st.plans {
        let r = a.cut_top(42.0).inset(0.0, 2.0);
        choice(ui, r, &p.name, p.active, Act::Plan(p.id));
    }
    if !st.drives.is_empty() {
        ui.text(tr("Removable drives"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
        for drive in &st.drives {
            let mut r = a.cut_top(42.0).inset(0.0, 2.0);
            ui.text(&drive.name, r.inset(12.0, 0.0), 12.5, 500, c.text);
            ui.button(r.cut_right(86.0), None, tr("Eject"), Kind::Normal, Act::Eject(drive.letter));
        }
    }
    a.cut_top(8.0);
    ui.button(a.cut_top(36.0), None, tr("Power settings"), Kind::Normal, Act::Url("ms-settings:powersleep".into()));
}

fn choice(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
    let mut a = r.inset(14.0, 0.0);
    if on {
        ui.p.icon(g::CHECK, a.cut_right(20.0), 13.0, c.accent);
    }
    ui.text(label, a, 13.0, if on { 600 } else { 400 }, c.text);
    ui.spot(r, label, 12.0, act).role = Role::Radio(on);
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in tray(st) {
                let r = a.cut_top(46.0).inset(0.0, 2.0);
                let key = st.tray[i].pin_key.clone();
                let label = tray_label(st, i);
                let on = st.cfg.bar.tray_pins.contains(&key);
                ui.p.fill(r, 13.0, c.card);
                let alerts = st.cfg.tray.attention.contains(&key);
                let mut area = r.inset(12.0, 0.0);
                let options = area.cut_right(155.0).center(155.0, 32.0);
                let select = |pin, alert| {
                    let key = key.clone();
                    Act::Set(Rc::new(move |cfg| {
                        if cfg.bar.tray_pins.contains(&key) != pin {
                            cfg.bar.toggle_tray_pin(&key);
                        }
                        cfg.tray.attention.retain(|k| *k != key);
                        if alert {
                            cfg.tray.attention.push(key.clone());
                        }
                    }))
                };
                let from = ui.out.spots.len();
                ui.segments(options, &[(tr("Pin").into(), on, select(true, false)), (tr("Menu").into(), !on && !alerts, select(false, false)), (tr("Alert").into(), alerts, select(false, true))]);
                for s in &mut ui.out.spots[from..] {
                    s.detail = label.clone();
                }
                let mut row = r.inset(12.0, 0.0);
                ui.picture(&IconRef::File(format!("tray:{i}")), row.cut_left(22.0).center(16.0, 16.0));
                row.cut_left(10.0);
                row.cut_right(162.0);
                ui.text(&label, row, 13.0, 500, c.text);
            }
        }
        Quick::Wifi => {
            if let Some(ssid) = &st.wifi_forget {
                let r = a.cut_top(40.0).inset(0.0, 2.0);
                ui.text(&format!("{} “{ssid}”?", tr("Forget")), r, 12.5, 500, c.text);
                ui.button(a.cut_top(40.0), None, tr("Forget network"), Kind::Normal, Act::Forget(ssid.clone()));
                ui.button(a.cut_top(36.0), None, tr("Cancel"), Kind::Normal, Act::AskForget(None));
            }
            for w in &st.net.networks {
                let r = a.cut_top(48.0).inset(0.0, 2.0);
                let ask = w.secure && !w.known;
                let spot = ui.spot(r, &w.ssid, 12.0, if w.connected { Act::Disconnect } else { Act::Connect(w.ssid.clone(), ask) });
                spot.role = Role::Radio(w.connected);
                spot.alt = Act::Open(What::Menu(Menu::ForgetWifi(w.ssid.clone())));
                let mut r = r.inset(12.0, 0.0);
                ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(20.0), 16.0, if w.connected { c.accent } else { c.text });
                r.cut_left(12.0);
                if w.secure {
                    ui.p.icon(g::LOCK, r.cut_right(18.0), 11.0, c.faint);
                }
                if w.connected {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                    ui.text(tr("Connected"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
                } else if st.net.failed.as_deref() == Some(&w.ssid) {
                    ui.text(&w.ssid, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 400, c.text);
                    ui.text(tr("Could not connect"), rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.warn);
                } else {
                    ui.text(&w.ssid, r, 13.0, 400, c.text);
                }
                if st.wifi_ask.as_deref() == Some(&w.ssid) {
                    let mut f = a.cut_top(46.0).inset(0.0, 4.0);
                    ui.button(f.cut_right(90.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(8.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            let mut devices: Vec<_> = st.net.devices.iter().collect();
            devices.sort_by_key(|d| !st.cfg.bluetooth.devices.get(&d.id).is_some_and(|v| v.pinned));
            for d in devices {
                let custom = st.cfg.bluetooth.devices.get(&d.id);
                let label = custom.filter(|v| !v.label.is_empty()).map_or(d.name.as_str(), |v| v.label.as_str());
                let glyph = custom.map_or(BluetoothIcon::Auto, |v| v.icon);
                let glyph = match glyph {
                    BluetoothIcon::Mouse => g::MOUSE,
                    BluetoothIcon::Keyboard => g::KEYBOARD,
                    BluetoothIcon::Headphones => g::HEADPHONES,
                    BluetoothIcon::Speaker => g::SPEAKER,
                    BluetoothIcon::Gamepad => g::GAMEPAD,
                    BluetoothIcon::Phone => g::PHONE,
                    BluetoothIcon::Bluetooth => g::BLUETOOTH,
                    BluetoothIcon::Auto if d.name.to_lowercase().contains("head") || d.name.to_lowercase().contains("bud") => g::HEADPHONES,
                    BluetoothIcon::Auto if d.name.to_lowercase().contains("keyboard") => g::KEYBOARD,
                    BluetoothIcon::Auto if d.name.to_lowercase().contains("mouse") => g::MOUSE,
                    BluetoothIcon::Auto if d.name.to_lowercase().contains("speaker") => g::SPEAKER,
                    _ => g::BLUETOOTH,
                };
                let mut r = a.cut_top(48.0).inset(12.0, 2.0);
                ui.spot(r, label, 12.0, Act::BluetoothDevice(d.name.clone(), !d.connected)).role = Role::Toggle(d.connected);
                ui.p.icon(glyph, r.cut_left(20.0), 15.0, if d.connected { c.accent } else { c.dim });
                r.cut_left(12.0);
                if let Some(b) = d.battery {
                    ui.right(&format!("{b}%"), r.cut_right(44.0), 12.5, 600, c.dim);
                }
                ui.text(label, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
                ui.text(if d.connected { tr("Disconnect") } else { tr("Connect") }, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
            }
        }
        Quick::Vpn => {
            for vpn in &st.net.vpns {
                let r = a.cut_top(48.0).inset(0.0, 2.0);
                let on = vpn.connected;
                ui.spot(r, &vpn.name, 12.0, Act::Vpn(vpn.name.clone(), !on)).role = Role::Toggle(on);
                ui.p.icon(g::SHIELD, r.inset(12.0, 0.0).cut_left(20.0), 15.0, if on { c.accent } else { c.dim });
                ui.text(&vpn.name, r.inset(44.0, 0.0), 13.0, 500, c.text);
            }
        }
        Quick::Sound => {
            ui.text(tr("Play through"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            for d in &st.sound.devices {
                let r = a.cut_top(44.0).inset(0.0, 2.0);
                choice(ui, r, &d.name, d.id == st.sound.device, Act::Output(d.id.clone()));
            }
            a.cut_top(12.0);
            ui.text(tr("Apps"), a.cut_top(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
            a.cut_top(4.0);
            sessions(ui, a);
        }
        Quick::Main if st.mixer => sessions(ui, a),
        Quick::Main => main(ui, a, true),
        _ => {}
    }
}

fn session_height(st: &State) -> f32 {
    st.sound.sessions.len().max(1) as f32 * 56.0
}

fn sessions(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    if st.sound.sessions.is_empty() {
        ui.text(tr("Nothing is playing"), a.cut_top(40.0).inset(4.0, 0.0), 13.0, 400, c.faint);
    }
    for s in &st.sound.sessions {
        let mut r = a.cut_top(56.0).inset(4.0, 2.0);
        let name = if s.exe.is_empty() { tr("System sounds").to_string() } else { st.app_name(&s.exe) };
        let i = r.cut_left(32.0).center(30.0, 30.0);
        if s.exe.is_empty() {
            ui.p.icon(g::SPEAKER, i, 18.0, c.dim);
        } else {
            ui.picture(&IconRef::App(s.exe.clone()), i);
        }
        ui.spot(i, &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
        r.cut_left(12.0);
        let mut top = r.cut_top(24.0);
        ui.right(&if s.muted { tr("Muted").to_string() } else { percent(s.volume) }, top.cut_right(64.0), 11.5, 400, c.dim);
        ui.text(&name, top, 12.5, 600, c.text);
        let line = r.cut_top(18.0);
        let v = if s.muted { 0.0 } else { s.volume };
        let b = rect(line.x, line.cy() - 3.0, line.w, 6.0);
        ui.p.fill(b, 3.0, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(6.0), 6.0), 3.0, c.accent);
        ui.p.circle(b.x + 6.0 + (b.w - 12.0) * v, b.cy(), 7.0, c.accent.mix(c.text, 0.35));
        let s = ui.spot(line, &name, 0.0, Act::Slide(Slide::App(s.exe.clone())));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_keeps_volume_and_tray_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let closed = size(&st, ctx, Quick::Main);
        st.mixer = true;
        assert!(size(&st, ctx, Quick::Main).1 > closed.1);
        assert_eq!(session_height(&st), 56.0);
        st.sound.sessions = vec![smooth_platform::audio::Session { exe: String::new(), volume: 0.5, muted: false, playing: true }; 10];
        assert_eq!(size(&st, ctx, Quick::Main).1, closed.1 + MIXER_AREA - quick_tiles_height(st.cfg.quick.tiles.len()));
        assert_eq!(session_height(&st), 560.0);
    }
}
