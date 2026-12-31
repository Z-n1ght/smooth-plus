//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::StartSort;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;
pub const PIN_DRAG: &str = "start-pin:";

pub fn sort_label(sort: StartSort) -> &'static str {
    tr(match sort {
        StartSort::Recommended => "Recommended",
        StartSort::Name => "Name (A–Z)",
        StartSort::RecentlyUsed => "Recently used",
        StartSort::RecentlyInstalled => "Recently installed",
    })
}

/// The Start pins: the user's choice, or else the taskbar's pins.
pub fn pins(st: &State) -> smooth_core::start::StartPins {
    st.cfg.bar.start_pins.clone().unwrap_or_else(|| smooth_core::start::StartPins::from_bar(st.pins()))
}
/// All pinned app ids, including those inside folders.
pub fn pinned(st: &State) -> Vec<String> {
    pins(st)
        .0
        .iter()
        .flat_map(|p| match p {
            smooth_core::start::Pin::App(id) => vec![id.clone()],
            smooth_core::start::Pin::Folder(f) => f.apps.clone(),
        })
        .collect()
}
/// An app Windows remembers running, matched to an entry of the all-apps list.
fn opened_app(apps: &[smooth_platform::apps::App], key: &str) -> Option<usize> {
    let k = key.trim();
    if k.is_empty() {
        return None;
    }
    if let Some(i) = apps.iter().position(|a| a.id.eq_ignore_ascii_case(k)) {
        return Some(i);
    }
    if let Some(i) = apps.iter().position(|a| !a.target.is_empty() && a.target.eq_ignore_ascii_case(k)) {
        return Some(i);
    }
    let base = k.rsplit(['\\', '/']).next().unwrap_or(k);
    let lower = base.to_lowercase();
    let stem = lower.strip_suffix(".lnk").unwrap_or(&lower);
    if let Some(i) = apps.iter().position(|a| a.name.to_lowercase() == stem) {
        return Some(i);
    }
    if lower.ends_with(".exe") {
        if let Some(i) = apps.iter().position(|a| a.target.rsplit(['\\', '/']).next().is_some_and(|t| t.eq_ignore_ascii_case(&lower))) {
            return Some(i);
        }
    }
    None
}
/// The apps listed below the pins: first three installed most recently, then three opened most recently, then the rest.
fn arrange<'a>(apps: &'a [smooth_platform::apps::App], recent_apps: &[(String, i64)], opened_apps: &[(String, i64)]) -> Vec<&'a smooth_platform::apps::App> {
    let mut picked: Vec<&smooth_platform::apps::App> = Vec::with_capacity(apps.len());
    let mut installed: Vec<&smooth_platform::apps::App> = apps.iter().filter(|a| a.added > 0).collect();
    installed.sort_by(|a, b| b.added.cmp(&a.added).then_with(|| a.name.cmp(&b.name)));
    for a in installed.into_iter().take(3) {
        picked.push(a);
    }
    let mut opened: Vec<(usize, i64)> = vec![];
    for (id, t) in recent_apps {
        if let Some(i) = apps.iter().position(|a| a.id == *id) {
            opened.push((i, *t));
        }
    }
    for (key, t) in opened_apps {
        if let Some(i) = opened_app(apps, key) {
            opened.push((i, *t));
        }
    }
    opened.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut count = 0;
    for (i, _) in opened {
        if count >= 3 {
            break;
        }
        let a = &apps[i];
        if picked.iter().any(|p| p.id == a.id) {
            continue;
        }
        picked.push(a);
        count += 1;
    }
    for a in apps {
        if !picked.iter().any(|p| p.id == a.id) {
            picked.push(a);
        }
    }
    picked
}
fn listed(st: &State) -> Vec<&smooth_platform::apps::App> {
    if !st.cfg.search.all_apps {
        return vec![];
    }
    if st.cfg.search.apps_as == smooth_core::config::AppsAs::List {
        let mut apps: Vec<_> = st.apps.iter().collect();
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
        return apps;
    }
    if st.cfg.search.start_sort == StartSort::Recommended {
        return arrange(&st.apps, &st.recent_apps, &st.opened_apps);
    }
    let mut apps: Vec<_> = st.apps.iter().collect();
    let mut used = vec![0i64; st.apps.len()];
    if st.cfg.search.start_sort == StartSort::RecentlyUsed {
        for (key, time) in st.recent_apps.iter().chain(&st.opened_apps) {
            if let Some(i) = opened_app(&st.apps, key) {
                used[i] = used[i].max(*time);
            }
        }
    }
    let by_name = |a: &&smooth_platform::apps::App, b: &&smooth_platform::apps::App| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id));
    match st.cfg.search.start_sort {
        StartSort::Name => apps.sort_by(by_name),
        StartSort::RecentlyInstalled => apps.sort_by(|a, b| b.added.cmp(&a.added).then_with(|| by_name(a, b))),
        StartSort::RecentlyUsed => {
            let times: std::collections::HashMap<_, _> = st.apps.iter().zip(used).map(|(a, t)| (a.id.as_str(), t)).collect();
            apps.sort_by(|a, b| times[b.id.as_str()].cmp(&times[a.id.as_str()]).then_with(|| by_name(a, b)));
        }
        StartSort::Recommended => {}
    }
    apps
}
fn searching(st: &State) -> bool {
    !st.shown_draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let indices = crate::search::indices(st);
        let list = (indices.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = indices.iter().map(|i| CARD + st.results[*i].more.len() as f32 * LINE).fold(list, f32::max);
        let top = if st.bar_search { 0.0 } else { 48.0 + 12.0 };
        return (800.0f32.min(ctx.w - 24.0), PAD + top + 58.0 + list + 12.0 + 20.0 + PAD);
    }
    let pins = pins(st).tiles(st.open_folder).map_or(1, |p| p.len()).div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Give app browsing up to 80% of the monitor height instead of stopping after 2.4 rows.
    // Keep a short menu when there are few apps; the remainder stays scrollable.
    let all = listed(st);
    let apps = if all.is_empty() {
        0.0
    } else if st.cfg.search.apps_as == smooth_core::config::AppsAs::List {
        34.0 + all.len() as f32 * 42.0
    } else {
        34.0 + (all.len().div_ceil(COLS) as f32).max(2.4) * TILE
    };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    let limit = (ctx.h * 0.8).min((ctx.h - 24.0).max(1.0));
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(limit))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if !st.bar_search {
        let top = a.cut_top(48.0);
        ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
        a.cut_top(12.0);
    }
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let all = listed(st);
    let current = pins(st);
    let top = current.tiles(st.open_folder).unwrap_or_default();
    let list = 30.0
        + top.len().div_ceil(COLS).max(1) as f32 * TILE
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if all.is_empty() {
            0.0
        } else if st.cfg.search.apps_as == smooth_core::config::AppsAs::List {
            34.0 + all.len() as f32 * 42.0
        } else {
            34.0 + all.len().div_ceil(COLS) as f32 * TILE
        };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str, pinned: bool) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    let spot = ui.spot(q, &name, 16.0, Act::Launch(id.into()));
    spot.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    if pinned {
        spot.drag = Some(format!("{PIN_DRAG}{id}"));
        spot.tip = Some(tr("Hold and drag to swap pinned apps").into());
        if let Some((source, target)) = &ui.st.start_drag {
            if source == id {
                ui.p.fill(q, 16.0, ui.c.accent.alpha(0.14));
            }
            if target.as_deref() == Some(id) && source != id {
                ui.p.stroke(q.inset(1.0, 1.0), 16.0, 2.0, ui.c.accent);
            }
        }
    }
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let mut head = a.cut_top(30.0);
    ui.icon_button(head.cut_right(30.0), g::MORE, tr("Arrange pinned apps"), Act::Open(What::Menu(Menu::StartPins))).tip = Some(tr("Hold and drag to swap pinned apps").into());
    if st.start_rename.is_some() {
        ui.field(head.inset(2.0, 1.0), Field::FolderName, tr("Folder name"), Some(g::EDIT), 12.0);
    } else if let Some(folder) = st.open_folder {
        ui.icon_button(head.cut_left(30.0), g::BACK, tr("Back"), Act::StartBack);
        ui.text(st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(folder)).map_or(tr("Folder"), |f| f.name.as_str()), head.inset(6.0, 0.0), 13.0, 600, c.dim);
    } else {
        ui.text(tr("Pinned"), head.inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    let pinset = pins(st);
    let tiles = pinset.tiles(st.open_folder).unwrap_or_default();
    if tiles.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in tiles.chunks(COLS) {
        for (item, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            match item {
                smooth_core::start::Tile::App(id) => tile(ui, r, id, true),
                smooth_core::start::Tile::Folder(id) => {
                    let folder = pinset.folder(*id).expect("folder tile came from this pin set");
                    let q = r.inset(4.0, 3.0);
                    let key = format!("folder:{id}");
                    let spot = ui.spot(q, &folder.name, 16.0, Act::StartOpen(*id));
                    spot.alt = Act::Open(What::Menu(Menu::StartFolder(*id)));
                    spot.drag = Some(format!("{PIN_DRAG}{key}"));
                    let icons = folder.apps.iter().take(4).collect::<Vec<_>>();
                    for (i, app) in icons.iter().enumerate() {
                        let x = q.cx() - 18.0 + (i % 2) as f32 * 22.0;
                        let y = q.y + 10.0 + (i / 2) as f32 * 22.0;
                        ui.picture(&IconRef::App((*app).clone()), rect(x, y, 18.0, 18.0));
                    }
                    ui.center(&folder.name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, c.text);
                }
            }
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    let all = listed(st);
    if !all.is_empty() {
        let mut head = a.cut_top(34.0);
        ui.button(head.cut_right(142.0).inset(0.0, 2.0), Some(g::MORE), tr("Sort apps"), Kind::Normal, Act::Open(What::Menu(Menu::StartSort))).tip = Some(sort_label(st.cfg.search.start_sort).into());
        ui.text(tr("All apps"), head.inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    if st.cfg.search.apps_as == smooth_core::config::AppsAs::List {
        let mut last = None;
        for app in all {
            let letter = app.name.trim_start().chars().next().unwrap_or('#').to_uppercase().next().unwrap_or('#');
            if last != Some(letter) {
                last = Some(letter);
                ui.text(&letter.to_string(), a.cut_top(24.0).inset(6.0, 0.0), 12.0, 600, c.accent);
            }
            let r = a.cut_top(42.0).inset(2.0, 1.0);
            ui.spot(r, &app.name, 16.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
            ui.picture(&IconRef::App(app.id.clone()), r.inset(8.0, 0.0).cut_left(32.0).center(26.0, 26.0));
            ui.text(&app.name, r.inset(44.0, 0.0), 13.0, 500, c.text);
        }
    } else {
        for row in all.chunks(COLS) {
            for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
                tile(ui, r, &app.id, false);
            }
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let indices = crate::search::indices(st);
    let pages = indices.len().div_ceil(ROWS).max(1);
    let mut nav = a.cut_top(34.0);
    let mut paging = nav.cut_right(130.0);
    nav.cut_right(10.0);
    let count = st.results.iter().filter(|h| matches!(h.icon, IconRef::File(_))).count();
    let files = format!("{} ({count})", tr("Files and folders"));
    ui.segments(nav, &[(tr("Apps and more").into(), !st.search_files, Act::SearchFiles(false)), (files, st.search_files, Act::SearchFiles(true))]);
    let prev = paging.cut_left(30.0).center(28.0, 28.0);
    let next = paging.cut_right(30.0).center(28.0, 28.0);
    if st.search_page > 0 {
        ui.icon_button(prev, g::LEFT, tr("Previous page"), Act::SearchPage(-1));
    }
    if st.search_page + 1 < pages {
        ui.icon_button(next, g::RIGHT, tr("Next page"), Act::SearchPage(1));
    }
    ui.center(&format!("{}/{}", st.search_page + 1, pages), paging, 11.5, 400, c.dim);
    let status = a.cut_top(30.0);
    if !st.cfg.search.files {
        ui.text(tr("File search is switched off in Settings"), status.inset(4.0, 0.0), 11.5, 400, c.dim);
    } else if st.file_indexing {
        ui.text(&format!("{} · {} {}", tr("Loading search data…"), st.files.visited, tr("items checked")), status.inset(4.0, 0.0), 11.5, 400, c.dim);
    } else if st.files.refreshing {
        ui.text(&format!("{} · {} {}", tr("Searching the saved index; checking folders in background"), st.files.visited, tr("checked")), status.inset(4.0, 0.0), 11.5, 400, c.dim);
    } else if !st.file_indexed {
        ui.button(status.inset(4.0, 1.0).cut_left(190.0), None, tr("Load search data"), Kind::Primary, Act::IndexFiles);
        ui.text(tr("Build the local file-name index once"), status.inset(204.0, 0.0), 11.5, 400, c.dim);
    } else {
        let progress = if st.shown_draft(Field::Search).trim().chars().count() < 2 {
            tr("Type at least two characters to search files").into()
        } else if st.files.limited {
            tr("Showing the first 500 file matches; narrow your search").into()
        } else if st.file_searching || !st.files.finished {
            format!("{} · {} {} · {} {}", tr("Scanning file names…"), st.files.visited, tr("items checked"), st.files.skipped, tr("folders or links skipped"))
        } else {
            format!("{} · {} {} · {} {}", tr("File scan finished"), st.files.visited, tr("items checked"), st.files.skipped, tr("folders or links skipped"))
        };
        ui.text(&progress, status.inset(4.0, 0.0), 11.5, 400, c.dim);
    }
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if indices.is_empty() {
        let title = if st.search_files && st.file_searching { tr("Searching files…") } else { tr("Nothing found") };
        let query = st.shown_draft(Field::Search);
        ui.empty(a, g::SEARCH, title, if st.search_files { tr("Searches names, not file contents") } else { &query });
        return;
    }
    for i in crate::search::page(st) {
        let h = &st.results[i];
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app(id: &str, added: i64) -> smooth_platform::apps::App {
        smooth_platform::apps::App { id: id.into(), name: id.to_uppercase(), target: format!(r"C:\Apps\{id}.exe"), added, ..Default::default() }
    }
    fn example() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.search.all_apps = true;
        st.cfg.search.recent = false;
        st.cfg.bar.start_pins = Some(smooth_core::start::StartPins::default());
        st.apps = (0..180).map(|i| app(&format!("app-{i}"), 0)).collect();
        st
    }

    #[test]
    fn app_browsing_uses_eighty_percent_of_each_monitor_height() {
        let mut st = example();
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for height in [720.0, 768.0, 1080.0, 1440.0, 2160.0] {
                let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0 / scale, h: height / scale };
                assert_eq!(size(&st, ctx).1, ctx.h * 0.8);
                for edge in [smooth_core::config::Edge::Bottom, smooth_core::config::Edge::Top] {
                    st.cfg.bar.edge = edge;
                    let panel = crate::layout::popover(&st, ctx, rect(300.0, 0.0, 40.0, 40.0), size(&st, ctx));
                    assert!(panel.y >= crate::layout::MARGIN && panel.bottom() <= ctx.h - crate::layout::MARGIN);
                    assert!(panel.h > ctx.h * 0.5);
                }
            }
        }
    }

    #[test]
    fn a_small_app_list_does_not_leave_a_screenful_of_empty_space() {
        let mut st = example();
        let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let tall = size(&st, ctx).1;
        st.apps.truncate(8);
        let short = size(&st, ctx).1;
        assert!(short < tall);
        st.cfg.search.all_apps = false;
        assert!(size(&st, ctx).1 < short);
    }

    #[test]
    fn typing_keeps_the_existing_search_result_layout() {
        let mut st = example();
        let ctx = Ctx { wrapped: 0, extra: 0, apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("app"));
        let search = size(&st, ctx);
        assert_eq!(search.0, 800.0);
        assert!(search.1 < ctx.h * 0.5);
        st.apps.clear();
        assert_eq!(size(&st, ctx), search);
    }
    #[test]
    fn all_apps_starts_with_recently_installed_then_recently_opened() {
        let apps = vec![app("i1", 100), app("i2", 400), app("i3", 300), app("i4", 200), app("o1", 0), app("o2", 0), app("o3", 0), app("o4", 0), app("x", 0)];
        let tracked = vec![("o1".to_string(), 50)];
        let opened = vec![("i2".to_string(), 500), (r"C:\Apps\O2.exe".to_string(), 90), (r"{GUID}\O4.lnk".to_string(), 80), ("o3".to_string(), 70)];
        let order: Vec<&str> = arrange(&apps, &tracked, &opened).iter().map(|a| a.id.as_str()).collect();
        assert_eq!(order, ["i2", "i3", "i4", "o2", "o4", "o3", "i1", "o1", "x"]);
    }

    #[test]
    fn sorting_all_apps_never_reorders_the_pins() {
        let mut st = example();
        st.apps = vec![app("zebra", 10), app("beta", 30), app("alpha", 20)];
        st.cfg.bar.start_pins = Some(smooth_core::start::StartPins::from_bar(&["zebra".into(), "alpha".into()]));
        st.recent_apps = vec![("alpha".into(), 50)];
        st.opened_apps = vec![(r"C:\Apps\BETA.exe".into(), 100)];
        for (sort, expected) in [(StartSort::Name, ["alpha", "beta", "zebra"]), (StartSort::RecentlyInstalled, ["beta", "alpha", "zebra"]), (StartSort::RecentlyUsed, ["beta", "alpha", "zebra"])] {
            st.cfg.search.start_sort = sort;
            let ids: Vec<_> = listed(&st).into_iter().map(|a| a.id.as_str()).collect();
            assert_eq!(ids, expected);
            assert_eq!(pinned(&st), ["zebra", "alpha"]);
        }
        st.cfg.search.all_apps = false;
        assert!(listed(&st).is_empty());
    }

    #[test]
    fn dragging_moves_one_pin_across_rows_without_changing_the_rest() {
        let original: Vec<_> = (0..14).map(|i| format!("app-{i}")).collect();
        let mut pins = smooth_core::start::StartPins::from_bar(&original);
        let app0 = smooth_core::start::Tile::App("app-0".into());
        assert!(pins.shift(None, &app0, 13));
        let ids = |pins: &smooth_core::start::StartPins| {
            pins.0
                .iter()
                .map(|p| match p {
                    smooth_core::start::Pin::App(id) => id.clone(),
                    _ => String::new(),
                })
                .collect::<Vec<_>>()
        };
        let mut moved = original.clone();
        let first = moved.remove(0);
        moved.push(first);
        assert_eq!(ids(&pins), moved);
        let saved = pins.clone();
        assert!(!pins.shift(None, &smooth_core::start::Tile::App("missing".into()), 1));
        assert!(!pins.shift(None, &smooth_core::start::Tile::App("app-0".into()), 0));
        assert_eq!(pins, saved);
        assert!(pins.shift(None, &app0, -13));
        assert_eq!(ids(&pins), original);
    }
}
