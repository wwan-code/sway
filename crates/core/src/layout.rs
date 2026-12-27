//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::config::{BarAlign, BarBalance};
use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement<K> {
    pub placed: Vec<Placed<K>>,
    pub hidden: Vec<K>,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// Đặt pill và các đảo xung quanh. Ở bố cục cân đối, đảo không vừa bị bỏ từ hai đầu ngoài trước,
/// để các đảo còn lại mỗi bên vẫn liền nhau cạnh pill.
pub fn arrange<K: Copy + PartialEq>(items: &[Item<K>], pivot: K, width: f32, gap: f32, margin: f32, align: BarAlign, balance: BarBalance) -> Arrangement<K> {
    let Some(pivot_at) = items.iter().position(|i| i.kind == pivot) else {
        return arrange_row(items, pivot, width, gap, margin, align);
    };
    if balance == BarBalance::Row {
        return arrange_row(items, pivot, width, gap, margin, align);
    }

    let pivot_item = items[pivot_at];
    let pivot_x = ((width - pivot_item.w) / 2.0).max(0.0).round();
    let left_room = pivot_x - margin - gap;
    let right_room = width - margin - pivot_x - pivot_item.w - gap;
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut hidden = Vec::new();
    let mut left_total = 0.0;
    for i in (0..pivot_at).rev() {
        let next = items[i].w + if left.is_empty() { 0.0 } else { gap };
        if left_total + next > left_room {
            hidden.extend(items[..=i].iter().map(|item| item.kind));
            break;
        }
        left_total += next;
        left.push(items[i]);
    }
    left.reverse();
    let mut right_total = 0.0;
    for i in pivot_at + 1..items.len() {
        let next = items[i].w + if right.is_empty() { 0.0 } else { gap };
        if right_total + next > right_room {
            hidden.extend(items[i..].iter().map(|item| item.kind));
            break;
        }
        right_total += next;
        right.push(items[i]);
    }

    let left_x = if balance == BarBalance::Edges { margin } else { pivot_x - gap - left_total };
    let right_x = if balance == BarBalance::Edges { width - margin - right_total } else { pivot_x + pivot_item.w + gap };
    let mut placed = Vec::with_capacity(left.len() + right.len() + 1);
    let mut x = left_x;
    for item in left {
        placed.push(Placed { kind: item.kind, x, w: item.w });
        x += item.w + gap;
    }
    placed.push(Placed { kind: pivot_item.kind, x: pivot_x, w: pivot_item.w });
    x = right_x;
    for item in right {
        placed.push(Placed { kind: item.kind, x, w: item.w });
        x += item.w + gap;
    }
    Arrangement { placed, hidden }
}

fn arrange_row<K: Copy + PartialEq>(items: &[Item<K>], pivot: K, width: f32, gap: f32, margin: f32, align: BarAlign) -> Arrangement<K> {
    let mut kept = items.to_vec();
    let mut hidden = Vec::new();
    let mut pivot_at = kept.iter().position(|i| i.kind == pivot).unwrap_or(kept.len().saturating_sub(1));
    while kept.len() > 1 && total(&kept, gap) > width {
        let left = pivot_at;
        let right = kept.len() - 1 - pivot_at;
        if right >= left {
            hidden.push(kept.pop().unwrap().kind);
        } else {
            hidden.push(kept.remove(0).kind);
            pivot_at = pivot_at.saturating_sub(1);
        }
    }
    let all = total(&kept, gap);
    let room = (width - all).max(0.0);
    let start = match align {
        BarAlign::Left => margin.min(room),
        BarAlign::Center => ((width - all) / 2.0).round().clamp(0.0, room),
        BarAlign::Right => (width - margin - all).clamp(0.0, room),
    };
    let mut placed = Vec::with_capacity(kept.len());
    let mut x = start;
    for item in kept {
        placed.push(Placed { kind: item.kind, x, w: item.w });
        x += item.w + gap;
    }
    Arrangement { placed, hidden }
}

fn total<K>(items: &[Item<K>], gap: f32) -> f32 {
    items.iter().map(|i| i.w).sum::<f32>() + gap * items.len().saturating_sub(1) as f32
}

/// Khoảng rộng còn lại cho một đảo, tính theo phía của pill mà đảo nằm trên đó.
pub fn app_room<K: Copy + PartialEq>(items: &[Item<K>], item: K, pivot: K, width: f32, gap: f32, margin: f32, balance: BarBalance) -> f32 {
    let Some(at) = items.iter().position(|i| i.kind == item) else { return 0.0 };
    if balance == BarBalance::Row {
        return width - margin * 2.0 - items.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, i)| i.w + gap).sum::<f32>();
    }
    let Some(pivot_at) = items.iter().position(|i| i.kind == pivot) else { return 0.0 };
    if at == pivot_at {
        return width - margin * 2.0;
    }
    let side_count = if at < pivot_at { pivot_at } else { items.len() - pivot_at - 1 };
    let room = (width - items[pivot_at].w) / 2.0 - margin - gap;
    let other_width = items.iter().enumerate().filter(|(i, _)| *i != pivot_at && *i != at && ((*i < pivot_at) == (at < pivot_at))).map(|(_, i)| i.w).sum::<f32>();
    room - other_width - gap * side_count.saturating_sub(1) as f32
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let old = row[at];
    let widths: Vec<_> = row.iter().map(|p| Item { kind: p.kind, w: if p.kind == who { w } else { p.w } }).collect();
    let total = total(&widths, gap);
    if total <= width {
        let before = widths[..at].iter().map(|p| p.w + gap).sum::<f32>();
        let x = old.x + (old.w - w) * hold - before;
        let start = if total <= width - 2.0 * margin { x.clamp(margin, (width - margin - total).max(margin)) } else { x.clamp(0.0, (width - total).max(0.0)) };
        let mut out = Vec::with_capacity(widths.len());
        let mut x = start;
        for item in widths {
            out.push(Placed { kind: item.kind, x, w: item.w });
            x += item.w + gap;
        }
        return out;
    }
    let panel_margin = if w <= width - 2.0 * margin { margin } else { 0.0 };
    let last = (width - panel_margin - w).max(panel_margin);
    let new_x = (old.x + (old.w - w) * hold).round().clamp(panel_margin, last);
    let mut kept = vec![Placed { kind: who, x: new_x, w }];
    let mut x = new_x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < 0.0 {
            break;
        }
        kept.insert(0, Placed { x, ..*p });
    }
    let mut x = new_x + w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width {
            break;
        }
        kept.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    kept
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BarAlign, BarBalance};
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn the_default_arrangement_is_the_old_centred_row() {
        let items = [it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)];
        let old = row(&items, 1920.0, 8.0);
        let placed = arrange(&items, 'p', 1920.0, 8.0, 8.0, BarAlign::Center, BarBalance::Row).placed;
        assert_eq!(placed, old);
    }
    #[test]
    fn row_alignment_uses_the_requested_edge() {
        let items = [it('a', 100.0), it('p', 200.0), it('b', 100.0)];
        let left = arrange(&items, 'p', 1000.0, 8.0, 8.0, BarAlign::Left, BarBalance::Row).placed;
        let center = arrange(&items, 'p', 1000.0, 8.0, 8.0, BarAlign::Center, BarBalance::Row).placed;
        let right = arrange(&items, 'p', 1000.0, 8.0, 8.0, BarAlign::Right, BarBalance::Row).placed;
        assert_eq!(left[0].x, 8.0);
        assert_eq!(center, row(&items, 1000.0, 8.0));
        assert_eq!(right.last().unwrap().x + right.last().unwrap().w, 992.0);
    }
    #[test]
    fn the_pill_stays_centre_and_its_groups_stay_beside_it() {
        let items = [it('a', 100.0), it('p', 200.0), it('b', 120.0)];
        let placed = arrange(&items, 'p', 1000.0, 8.0, 8.0, BarAlign::Left, BarBalance::Pill).placed;
        assert_eq!(placed[1].x + placed[1].w / 2.0, 500.0);
        assert_eq!(placed[0].x + placed[0].w + 8.0, placed[1].x);
        assert_eq!(placed[1].x + placed[1].w + 8.0, placed[2].x);
    }
    #[test]
    fn edge_groups_keep_their_own_half_screen() {
        let items = [it('a', 100.0), it('p', 200.0), it('b', 120.0)];
        let placed = arrange(&items, 'p', 1000.0, 8.0, 8.0, BarAlign::Center, BarBalance::Edges).placed;
        assert_eq!(placed[0].x, 8.0);
        assert_eq!(placed[1].x + placed[1].w / 2.0, 500.0);
        assert_eq!(placed[2].x + placed[2].w, 992.0);
        assert!(placed[0].x + placed[0].w + 8.0 < placed[1].x);
        assert!(placed[1].x + placed[1].w + 8.0 < placed[2].x);
    }
    #[test]
    fn every_balance_keeps_the_configured_drag_order() {
        let items = [it('a', 80.0), it('b', 90.0), it('p', 180.0), it('c', 100.0), it('d', 70.0)];
        for balance in [BarBalance::Row, BarBalance::Pill, BarBalance::Edges] {
            for align in [BarAlign::Left, BarAlign::Center, BarAlign::Right] {
                let placed = arrange(&items, 'p', 1000.0, 8.0, 8.0, align, balance).placed;
                assert!(placed.windows(2).all(|pair| pair[0].x < pair[1].x), "{balance:?}/{align:?}: {placed:?}");
            }
        }
    }
    #[test]
    fn each_balanced_side_reports_its_own_app_room() {
        let items = [it('a', 100.0), it('x', 0.0), it('p', 200.0), it('b', 160.0), it('y', 0.0)];
        let left = app_room(&items, 'x', 'p', 1000.0, 8.0, 8.0, BarBalance::Pill);
        let right = app_room(&items, 'y', 'p', 1000.0, 8.0, 8.0, BarBalance::Pill);
        assert!(left > right, "left={left} right={right}");
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn growing_a_row_shifts_it_before_dropping_neighbours() {
        let r = row(&[it('a', 200.0), it('p', 200.0), it('b', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 'b', 500.0, 0.0, 1000.0, 8.0, 8.0);
        assert_eq!(p.len(), 3, "the row fits after shifting");
        assert!(even(&p));
        assert!(p[0].x >= 0.0 && p.last().unwrap().x + p.last().unwrap().w <= 1000.0);
        assert!(p[0].x < r[0].x, "the whole row moves left");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
