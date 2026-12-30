use super::*;

pub(super) fn preview(l: &mut List) {
    let st = l.ui.st;
    let r = l.a.cut_top(58.0).inset(0.0, 4.0);
    if l.dry {
        return;
    }
    let mut ctx = l.ui.ctx;
    let list = crate::layout::islands(st, l.ui.p.shared(), &mut ctx, None);
    let pal = l.ui.c;
    let p = &mut l.ui.p;
    p.fill(r, 14.0, pal.well);
    let track = r.inset(12.0, 0.0);
    if st.edge(ctx.monitor).vertical() {
        let k = track.h / ctx.h;
        for (i, tile) in &list {
            let w = if *i == Island::Apps { 16.0 } else { 12.0 };
            let bar = rect(track.cx() - w / 2.0, track.y + tile.y * k, w, (tile.h * k - 1.0).max(3.0));
            p.fill(bar, 5.0, if *i == Island::Apps { pal.accent } else { pal.dim });
        }
        p.fill(rect(track.x + 4.0, track.cy(), track.w - 8.0, 1.0), 0.5, pal.text.alpha(0.7));
        if let Some((_, apps)) = list.iter().find(|(i, _)| *i == Island::Apps && st.cfg.bar.center_apps) {
            p.circle(track.right() - 6.0, track.y + apps.cy() * k, 3.0, pal.accent);
        }
        return;
    }
    let k = track.w / ctx.w;
    for (i, tile) in &list {
        let h = if *i == Island::Apps { 18.0 } else { 14.0 };
        let y = if ctx.wrapped == 0 {
            r.cy()
        } else if ctx.second_row(*i) == (st.edge(ctx.monitor) == Edge::Bottom) {
            r.cy() - 10.0
        } else {
            r.cy() + 10.0
        };
        let bar = rect(track.x + tile.x * k, y - h * 0.5, (tile.w * k - 1.0).max(3.0), h);
        p.fill(bar, 5.0, if *i == Island::Apps { pal.accent } else { pal.dim });
    }
    p.fill(rect(track.cx(), track.y + 4.0, 1.0, track.h - 8.0), 0.5, pal.text.alpha(0.7));
    if let (Some((_, first)), Some((_, last))) = (list.first(), list.iter().rev().find(|(i, _)| !ctx.second_row(*i) && (!st.tray_right(ctx.monitor) || !i.system()))) {
        let mid = list.iter().find(|(i, _)| *i == Island::Apps && st.cfg.bar.center_apps).map_or((first.x + last.right()) / 2.0, |(_, r)| r.cx());
        p.circle(track.x + mid * k, track.bottom() - 6.0, 3.0, pal.accent);
    }
}
pub(super) fn rows(l: &mut List) {
    let bar = &l.ui.st.cfg.bar;
    let g = &bar.geometry;
    l.section(tr("Size and shape"));
    let shape = |v| Rc::new(move |c: &mut Config| c.bar.geometry.shape = v) as Change;
    l.pick(
        tr("Taskbar style"),
        "",
        &[
            (tr("Separate tiles"), g.shape == BarShape::Islands, shape(BarShape::Islands)),
            (tr("Joined"), g.shape == BarShape::Joined, shape(BarShape::Joined)),
            (tr("Dividers"), g.shape == BarShape::Divided, shape(BarShape::Divided)),
        ],
    );
    if g.shape != BarShape::Islands {
        l.toggle(tr("Full-width background"), tr("Panels open above the joined bar"), g.stretch, |c| c.bar.geometry.stretch ^= true);
        l.toggle(tr("Square corners"), "", g.square_corners, |c| c.bar.geometry.square_corners ^= true);
    }
    let active = format!("{}  ·  {} px", tr("Effective height"), bar.height());
    l.adjust(tr("Bar height"), &active, g.height.into(), Control::Height, " px");
    l.pixels(tr("App icon size"), bar.icon_size, Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX, Slide::IconSize);
    l.toggle(tr("Touch screen edges"), tr("Remove the gap between the taskbar and the screen edge"), g.touch_edges, |c| c.bar.geometry.touch_edges ^= true);
    l.adjust(tr("Edge margin"), "", g.margin.into(), Control::Margin, " px");
    l.adjust(tr("App padding"), "", g.padding.into(), Control::Padding, " px");
    l.adjust(tr("App icon spacing"), "", g.icon_gap.into(), Control::IconGap, " px");
    l.pixels(tr("Space between tiles"), bar.spacing as f32, Bar::SPACING_MIN as f32, Bar::SPACING_MAX as f32, Slide::Spacing);
    l.toggle(tr("Compact widgets"), tr("Shorter CPU, RAM and disk readings"), bar.compact_widgets, |c| c.bar.compact_widgets ^= true);
    l.adjust(tr("Start size"), "", g.start_size.into(), Control::StartSize, " px");
    l.adjust(tr("Horizontal offset"), tr("Stops at the tray or screen edge"), g.offset.into(), Control::Shift, " px");
    l.adjust(tr("Maximum width"), tr("Keeps room for Start and system buttons"), g.width.into(), Control::Width, "%");
    if g.shape == BarShape::Islands {
        l.toggle(tr("Second row for widgets"), tr("Move widgets to a second row when space runs out"), g.wrap_widgets, |c| c.bar.geometry.wrap_widgets ^= true);
        let vertical = |v| Rc::new(move |c: &mut Config| c.bar.geometry.vertical = v) as Change;
        l.pick(
            tr("Vertical alignment"),
            "",
            &[
                (tr("Top"), g.vertical == Vertical::Top, vertical(Vertical::Top)),
                (tr("Center"), g.vertical == Vertical::Center, vertical(Vertical::Center)),
                (tr("Bottom"), g.vertical == Vertical::Bottom, vertical(Vertical::Bottom)),
            ],
        );
    }
    l.section(tr("Taskbar alignment"));
    l.pick(tr("Alignment"), "", picks!(bar.alignment, bar.alignment; tr("Left") => Alignment::Left, tr("Center") => Alignment::Center, tr("Right") => Alignment::Right));
    if bar.alignment == Alignment::Center {
        let row = if l.ui.st.cfg.tray.align_right { tr("Main group") } else { tr("Whole row") };
        l.pick(tr("Center on"), "", picks!(bar.center_apps, bar.center_apps; row => false, tr("Start + apps") => true));
        if bar.center_apps {
            l.button(tr("Start + apps position"), tr("Move the app group and keep the other tiles in order"), tr("Balance sides"), Act::BalanceApps);
        }
    }
    l.section(tr("Anchor"));
    for i in [Island::Pill, Island::Apps, Island::Status] {
        if !l.ui.st.cfg.tray.align_right || !i.system() {
            widget::anchor(l, i);
        }
    }
    l.button(tr("Anchor"), "", tr("Reset"), Act::Set(Rc::new(|c| c.bar.geometry.anchors.clear())));
    l.button(
        tr("Size and shape"),
        "",
        tr("Reset"),
        Act::Set(Rc::new(|c| {
            let g = &mut c.bar.geometry;
            *g = Geometry {
                anchors: std::mem::take(&mut g.anchors),
                priority: std::mem::take(&mut g.priority),
                locked: std::mem::take(&mut g.locked),
                min_width: std::mem::take(&mut g.min_width),
                max_width: std::mem::take(&mut g.max_width),
                ..Default::default()
            };
        })),
    );
}
