//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{BarAlign, BarBalance, Edge, Island};
use smooth_core::layout::{app_room, arrange, fit_apps, grow, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let cfg = &st.cfg.bar;
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    let mut corner = if items.last().is_some_and(|i| i.kind == Island::ShowDesktop) && !(cfg.balance == BarBalance::Row && cfg.align == BarAlign::Right) {
        items.pop().map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w })
    } else {
        None
    };
    let n = st.bar_cells(ctx.monitor).len();
    let mut hidden = Vec::new();
    let mut arranged = arrange(&items, Island::Pill, ctx.w, GAP, MARGIN, cfg.align, cfg.balance);
    for _ in 0..=order.len() {
        if let Some(status) = items.iter_mut().find(|i| i.kind == Island::Status) {
            status.w = bar::size(st, sh, *ctx, Island::Status).0 + if hidden.is_empty() { 0.0 } else { bar::MORE_WIDTH };
        }
        if let Some(apps) = items.iter_mut().find(|i| i.kind == Island::Apps) {
            apps.w = 0.0;
        }
        let slot = bar::app_slot(st);
        let least = 10.0 + slot;
        let room = app_room(&items, Island::Apps, Island::Pill, ctx.w, GAP, MARGIN, cfg.balance);
        ctx.apps = fit_apps(n, slot, least, room);
        if let Some(apps) = items.iter_mut().find(|i| i.kind == Island::Apps) {
            apps.w = bar::size(st, sh, *ctx, Island::Apps).0;
        }
        arranged = arrange(&items, Island::Pill, ctx.w, GAP, MARGIN, cfg.align, cfg.balance);
        let corner_crowded = corner.is_some_and(|c| arranged.placed.iter().any(|p| p.x + p.w + GAP > c.x));
        let enough_apps = ctx.apps >= n.min(4) && room >= least;
        if enough_apps && arranged.hidden.is_empty() && !corner_crowded {
            break;
        }
        if !arranged.hidden.is_empty() {
            hidden.extend(arranged.hidden.iter().copied());
        }
        // Chật thì bỏ đảo xa pill trước, giữ hai đảo chính và vị trí của nút tràn.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else {
            if corner_crowded {
                let Some(corner_item) = corner.take() else { break };
                items.push(Item { kind: corner_item.kind, w: corner_item.w });
                continue;
            }
            break;
        };
        if !hidden.contains(&out) {
            hidden.push(out);
        }
        items.retain(|i| i.kind != out);
    }
    for i in arranged.hidden.iter().copied() {
        if !hidden.contains(&i) {
            hidden.push(i);
        }
    }
    let mut placed = arranged.placed;
    let corner = corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x));
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        if cfg.balance == BarBalance::Row {
            placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
        } else {
            let mut expanded: Vec<_> = items.iter().map(|item| Item { kind: item.kind, w: if item.kind == i { s.0 } else { item.w } }).collect();
            if let Some(pill) = placed.iter().find(|p| p.kind == Island::Pill) {
                if cfg.balance == BarBalance::Edges && i != Island::Pill {
                    let left = at < mid;
                    let offset = if left { 0.0 } else { pill.x + pill.w + GAP };
                    let limit = if left { pill.x - GAP } else { ctx.w - offset };
                    let side_kinds: Vec<_> = placed
                        .iter()
                        .filter(|p| if left { order.iter().position(|o| *o == p.kind).unwrap_or(mid) < mid } else { order.iter().position(|o| *o == p.kind).unwrap_or(mid) > mid })
                        .map(|p| p.kind)
                        .collect();
                    let side: Vec<_> = placed.iter().filter(|p| side_kinds.contains(&p.kind)).map(|p| Placed { x: p.x - offset, ..*p }).collect();
                    let side = grow(&side, i, s.0, if left { 1.0 } else { 0.0 }, limit, GAP, 0.0);
                    placed.retain(|p| !side_kinds.contains(&p.kind));
                    placed.extend(side.into_iter().map(|p| Placed { x: p.x + offset, ..p }));
                } else {
                    expanded.iter_mut().for_each(|item| {
                        if item.kind == Island::Apps {
                            item.w = bar::size(st, sh, *ctx, Island::Apps).0;
                        }
                    });
                    placed = arrange(&expanded, Island::Pill, ctx.w, GAP, MARGIN, cfg.align, cfg.balance).placed;
                }
            }
        }
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::PILL_H / 2.0 } else { MARGIN + bar::PILL_H / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::PILL_H } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Các đảo không vừa màn hình này, theo thứ tự đã cấu hình.
pub fn hidden_islands(st: &State, sh: &Shared, ctx: Ctx) -> Vec<Island> {
    let mut ctx = ctx;
    let visible: Vec<_> = islands(st, sh, &mut ctx, None).into_iter().map(|(i, _)| i).collect();
    st.cfg.bar.order.iter().copied().filter(|i| bar::size(st, sh, ctx, *i).0 > 0.0 && !visible.contains(i)).collect()
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = MARGIN + bar::pill_height(st) + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    use smooth_core::config::{BarAlign, BarBalance};
    use smooth_core::layout::{row, Item};
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn default_positions_match_the_old_centered_row() {
        let sh = shared();
        let (mut ctx, st) = screen(1920.0, 1080.0);
        let items: Vec<_> = st.cfg.bar.order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(&st, &sh, ctx, *i).0 } }).collect();
        ctx.apps = 0;
        let mut items = items;
        for item in &mut items {
            if item.kind == Island::Apps {
                item.w = bar::size(&st, &sh, ctx, Island::Apps).0;
            }
        }
        let old = row(&items, ctx.w, GAP)
            .into_iter()
            .map(|p| {
                let h = if p.kind == Island::Pill { bar::pill_height(&st) } else { bar::H };
                let y = ctx.h - MARGIN - bar::PILL_H / 2.0 + (if p.kind == Island::Pill { bar::PILL_H } else { bar::H }) / 2.0 - h;
                (p.kind, rect(p.x, y, p.w, h))
            })
            .collect::<Vec<_>>();
        assert_eq!(islands(&st, &sh, &mut ctx, None), old);
    }

    #[test]
    fn compact_density_and_collapsed_islands_reduce_their_width() {
        let sh = shared();
        let (ctx, mut st) = screen(1920.0, 1080.0);
        let normal_apps = bar::app_slot(&st);
        let normal_memory = bar::size(&st, &sh, ctx, Island::Memory).0;
        st.cfg.bar.density = smooth_core::config::BarDensity::Compact;
        assert!(bar::app_slot(&st) < normal_apps);
        assert!(bar::size(&st, &sh, ctx, Island::Memory).0 < normal_memory);
        st.cfg.bar.collapsed.push(Island::Memory);
        assert!(bar::size(&st, &sh, ctx, Island::Memory).0 < normal_memory);
    }

    #[test]
    fn hidden_islands_are_listed_when_a_screen_cannot_fit_them() {
        let sh = shared();
        let (ctx, mut st) = screen(800.0, 600.0);
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::Tray).collect();
        let hidden = hidden_islands(&st, &sh, ctx);
        assert!(!hidden.is_empty());
        assert!(hidden.iter().all(|i| st.cfg.bar.order.contains(i)));
        let mut ctx = ctx;
        let placed = islands(&st, &sh, &mut ctx, None);
        assert!(placed.iter().any(|(i, _)| *i == Island::Status));
    }

    #[test]
    fn alignments_and_balances_stay_inside_both_screen_edges() {
        let sh = shared();
        let sizes = [(1366.0, 768.0), (1920.0, 1080.0), (2560.0, 1440.0), (1080.0, 1920.0)];
        for (w, h) in sizes {
            for edge in [Edge::Top, Edge::Bottom] {
                for balance in [BarBalance::Row, BarBalance::Pill, BarBalance::Edges] {
                    for align in [BarAlign::Left, BarAlign::Center, BarAlign::Right] {
                        let (mut ctx, mut st) = screen(w, h);
                        st.cfg.bar.edge = edge;
                        st.cfg.bar.align = align;
                        st.cfg.bar.balance = balance;
                        st.cfg.bar.order =
                            [Island::Disk, Island::Memory, Island::Cpu, Island::Status, Island::Pill, Island::Apps, Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper].into();
                        for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                            let placed = islands(&st, &sh, &mut ctx, grown);
                            let mut horizontal = placed.clone();
                            horizontal.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
                            for (i, r) in &horizontal {
                                assert!(r.x >= -0.1 && r.right() <= w + 0.1 && r.y >= -0.1 && r.bottom() <= h + 0.1, "{i:?} {r:?} on {w}x{h}, {balance:?}/{align:?}/{edge:?}");
                            }
                            for pair in horizontal.windows(2) {
                                assert!(pair[0].1.right() <= pair[1].1.x + 0.1, "{pair:?} on {w}x{h}, {balance:?}/{align:?}/{edge:?}");
                            }
                            if balance != BarBalance::Row {
                                if let Some((_, pill)) = placed.iter().find(|p| p.0 == Island::Pill) {
                                    assert!((pill.cx() - w / 2.0).abs() <= 0.5, "{pill:?} on {w}x{h}, {balance:?}/{align:?}/{edge:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Nếu không đủ chỗ đứng riêng ở góc, đảo nhập vào hàng.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        let desktop = v.last().unwrap();
        assert_eq!(desktop.0, Island::ShowDesktop);
        if (w - MARGIN - desktop.1.right()).abs() <= 1.0 {
            assert!(v[v.len() - 2].1.right() + GAP <= desktop.1.x);
        } else {
            assert!((v[v.len() - 2].1.right() + GAP - desktop.1.x).abs() <= 1.0);
        }
    }

    #[test]
    fn show_desktop_joins_the_end_of_a_right_aligned_row() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.align = BarAlign::Right;
        st.cfg.bar.order = [Island::Disk, Island::Memory, Island::Cpu, Island::Status, Island::Pill, Island::Apps, Island::Ai, Island::ShowDesktop].into();
        let placed = islands(&st, &sh, &mut ctx, None);
        let desktop = placed.iter().find(|p| p.0 == Island::ShowDesktop).unwrap().1;
        let before = placed.iter().find(|p| p.0 == Island::Ai).unwrap().1;
        assert!((desktop.right() - (ctx.w - MARGIN)).abs() <= 0.5);
        assert!((before.right() + GAP - desktop.x).abs() <= 0.5);
    }

    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
