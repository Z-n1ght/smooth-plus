use super::*;
use smooth_core::context::{Display, Schedule};

/// Automatic appearance rules, shown on the Rules tab of Appearance.
pub(super) fn rules(l: &mut List) {
    let st = l.ui.st;
    let r = &st.cfg.context;
    l.section(tr("Automatic appearance"));
    l.toggle(tr("Pause rules"), "", r.paused, |c| c.context.paused ^= true);
    if !r.paused {
        if let Some(night) = st.scheduled {
            let key = if night { &r.dark } else { &r.light };
            if st.cfg.presets.contains_key(key) {
                l.note(&format!("{} · {key}", tr("Active rule")));
            }
        }
        if r.maximized && !st.maximized.is_empty() {
            l.note(&format!("{} · {}", tr("Active rule"), tr("Maximized window")));
        }
        if st.on_battery() && (r.battery_wallpaper || r.battery_calm) {
            l.note(&format!("{} · {}", tr("Active rule"), tr("On battery")));
        }
    }
    let schedule = |v| Rc::new(move |c: &mut Config| c.context.schedule = v) as Change;
    l.pick(
        tr("Appearance"),
        "",
        &[
            (tr("Manual"), r.schedule == Schedule::Manual, schedule(Schedule::Manual)),
            ("Windows", r.schedule == Schedule::Windows, schedule(Schedule::Windows)),
            (tr("Hours"), r.schedule == Schedule::Hours, schedule(Schedule::Hours)),
        ],
    );
    if r.schedule == Schedule::Hours {
        l.adjust(tr("Day starts"), "", r.day.into(), Control::Day, " h");
        l.adjust(tr("Night starts"), "", r.night.into(), Control::Night, " h");
        if r.day == r.night {
            l.note(tr("Choose different start times."));
        }
    }
    if r.schedule != Schedule::Manual {
        l.button(tr("My presets"), tr("Save a copy for day and night"), tr("Presets"), Command::Tab(crate::editor::Tab::Presets).into());
        for key in std::iter::once("").chain(st.cfg.presets.keys().map(String::as_str)) {
            let choose = |night| {
                let key = key.to_owned();
                Act::Set(Rc::new(move |c| {
                    if night {
                        c.context.dark.clone_from(&key);
                    } else {
                        c.context.light.clone_from(&key);
                    }
                }))
            };
            if let Some(mut q) = l.row(if key.is_empty() { tr("Use shared style") } else { key }, "", 240.0) {
                for (label, on, night) in [(tr("Night"), key == r.dark, true), (tr("Day"), key == r.light, false)] {
                    l.ui.button(q.cut_right(116.0).center(110.0, 32.0), on.then_some(g::CHECK), label, if on { Kind::Primary } else { Kind::Normal }, choose(night)).role = Role::Radio(on);
                }
            }
        }
    }
    l.toggle(tr("Maximized window"), tr("Wait 350 ms before changing opacity"), r.maximized, |c| c.context.maximized ^= true);
    if r.maximized {
        l.adjust(tr("Maximized window opacity"), "", r.max_opacity.into(), Control::MaxOpacity, "%");
    }
    l.toggle(tr("Wallpaper on battery"), "", r.battery_wallpaper, |c| c.context.battery_wallpaper ^= true);
    l.toggle(tr("Disable magnification on battery"), "", r.battery_calm, |c| c.context.battery_calm ^= true);
}

/// Per-screen overrides. Global choices live on the Layout tab and on Taskbar.
pub(super) fn screens(l: &mut List) {
    let st = l.ui.st;
    let displays = &st.displays;
    let selected = st.editor.display.unwrap_or(l.ui.ctx.monitor);
    let Some(target) = displays.iter().find(|m| m.screen.id == selected).or_else(|| displays.first()) else {
        return;
    };
    let id = target.screen.id;
    let bounds = l.a.cut_top(126.0).inset(0.0, 5.0);
    if !l.dry {
        let min_x = displays.iter().map(|d| d.screen.x).min().unwrap_or(0);
        let min_y = displays.iter().map(|d| d.screen.y).min().unwrap_or(0);
        let max_x = displays.iter().map(|d| d.screen.x + d.screen.w).max().unwrap_or(1);
        let max_y = displays.iter().map(|d| d.screen.y + d.screen.h).max().unwrap_or(1);
        let k = (bounds.w / (max_x - min_x).max(1) as f32).min(bounds.h / (max_y - min_y).max(1) as f32);
        let group = bounds.center((max_x - min_x) as f32 * k, (max_y - min_y) as f32 * k);
        let c = l.ui.c;
        for (index, m) in displays.iter().enumerate() {
            let s = &m.screen;
            let r = rect(group.x + (s.x - min_x) as f32 * k, group.y + (s.y - min_y) as f32 * k, s.w as f32 * k, s.h as f32 * k).inset(3.0, 3.0);
            let on = s.id == id;
            l.ui.p.fill(r, 10.0, if on { c.accent.alpha(0.24) } else { c.card });
            l.ui.p.stroke(r, 10.0, 1.5, if on { c.accent } else { c.line });
            l.ui.center(&(index + 1).to_string(), r, 18.0, 600, c.text);
            l.ui.spot(r, &m.name, 10.0, Command::Display(s.id).into()).role = Role::Radio(on);
        }
    }
    let key = &target.key;
    let cfg = st.cfg.context.screens.get(key).cloned().unwrap_or_default();
    let label = format!("{} × {} · {:.0}%", target.screen.w, target.screen.h, target.screen.scale * 100.0);
    let change = |f: Rc<dyn Fn(&mut Display)>| {
        let key = key.to_owned();
        Rc::new(move |c: &mut Config| f(c.context.screens.entry(key.clone()).or_default())) as Change
    };
    l.button(&target.name, &label, tr("Reset"), Act::Set(change(Rc::new(|d| *d = Default::default()))));
    let edge = |v| change(Rc::new(move |d| d.edge = v));
    l.pick(
        tr("Screen position"),
        "",
        &[
            (tr("Auto"), cfg.edge.is_none(), edge(None)),
            (tr("Top"), cfg.edge == Some(Edge::Top), edge(Some(Edge::Top))),
            (tr("Bottom"), cfg.edge == Some(Edge::Bottom), edge(Some(Edge::Bottom))),
            (tr("Left"), cfg.edge == Some(Edge::Left), edge(Some(Edge::Left))),
            (tr("Right"), cfg.edge == Some(Edge::Right), edge(Some(Edge::Right))),
        ],
    );
    let size = |v| change(Rc::new(move |d| d.size = v));
    l.pick(
        tr("Taskbar size on this screen"),
        "",
        &[
            (tr("Auto"), cfg.size.is_none(), size(None)),
            ("88%", cfg.size == Some(Size::Small), size(Some(Size::Small))),
            ("100%", cfg.size == Some(Size::Normal), size(Some(Size::Normal))),
            ("114%", cfg.size == Some(Size::Large), size(Some(Size::Large))),
            ("130%", cfg.size == Some(Size::Larger), size(Some(Size::Larger))),
        ],
    );
    let align = |v| change(Rc::new(move |d| d.alignment = v));
    l.pick(
        tr("Taskbar alignment on this screen"),
        "",
        &[
            (tr("Auto"), cfg.alignment.is_none(), align(None)),
            (tr("Left"), cfg.alignment == Some(Alignment::Left), align(Some(Alignment::Left))),
            (tr("Center"), cfg.alignment == Some(Alignment::Center), align(Some(Alignment::Center))),
            (tr("Right"), cfg.alignment == Some(Alignment::Right), align(Some(Alignment::Right))),
        ],
    );
    l.adjust(tr("Edge margin on this screen"), "", st.margin(id) as i32, Control::ScreenMargin(id), " px");
    l.adjust(tr("Tile spacing on this screen"), "", st.gap(id) as i32, Control::ScreenGap(id), " px");
    let f = st.finish(smooth_core::appearance::Scope::Taskbar, id);
    l.adjust(tr("Background opacity on this screen"), "", f.opacity.unwrap_or((st.cfg.look.tint * 100.0) as u8).into(), Control::ScreenOpacity(id), "%");
    l.field(tr("Background colour on this screen"), tr("Clear HEX to inherit the Taskbar colour"), Field::DisplayColor(id), cfg.finish.color.as_deref().unwrap_or_else(|| tr("Auto")));
    if !st.editor.message.is_empty() {
        l.note(&st.editor.message);
    }
    let material = |v| change(Rc::new(move |d| d.finish.material = v));
    l.pick(
        tr("Material on this screen"),
        "",
        &[
            (tr("Auto"), cfg.finish.material.is_none(), material(None)),
            (tr("Live"), cfg.finish.material == Some(Glass::Live), material(Some(Glass::Live))),
            (tr("Wallpaper"), cfg.finish.material == Some(Glass::Wallpaper), material(Some(Glass::Wallpaper))),
            (tr("Solid"), cfg.finish.material == Some(Glass::Solid), material(Some(Glass::Solid))),
        ],
    );
    let apps = |v| change(Rc::new(move |d| d.local_apps = v));
    l.pick(
        tr("Open apps on this screen"),
        "",
        &[(tr("Auto"), cfg.local_apps.is_none(), apps(None)), (tr("All"), cfg.local_apps == Some(false), apps(Some(false))), (tr("Only its own"), cfg.local_apps == Some(true), apps(Some(true)))],
    );
    let tray = |v| change(Rc::new(move |d| d.tray_right = v));
    l.pick(
        tr("System tray on this screen"),
        "",
        &[
            (tr("Auto"), cfg.tray_right.is_none(), tray(None)),
            (tr("With taskbar"), cfg.tray_right == Some(false), tray(Some(false))),
            (tr("Right edge"), cfg.tray_right == Some(true), tray(Some(true))),
        ],
    );
    for &i in widget::TILES.iter() {
        let show = |v| {
            change(Rc::new(move |d| {
                if let Some(on) = v {
                    d.enabled.insert(i, on);
                } else {
                    d.enabled.remove(&i);
                }
            }))
        };
        let cur = cfg.enabled.get(&i).copied();
        l.pick(tile(i).1, "", &[(tr("Auto"), cur.is_none(), show(None)), (tr("Show"), cur == Some(true), show(Some(true))), (tr("Hide"), cur == Some(false), show(Some(false)))]);
    }
}
