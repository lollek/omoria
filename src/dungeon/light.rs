//! Player light radius and field of view.

#[cfg(not(test))]
mod globals;
#[cfg(not(test))]
mod interop;

use crate::model::{
    item_subtype::{ItemSubType, LightSourceSubType},
    Item,
};

/// Radius for lit items without a known light-source subtype, matching the legacy 3x3 light.
const DEFAULT_LIGHT_RADIUS: i64 = 1;

/// Returns how far the equipped, burning light source reaches.
pub(crate) fn light_radius(light: &Item) -> i64 {
    match light.item_subtype() {
        Some(ItemSubType::LightSource(subtype)) => match subtype {
            LightSourceSubType::WoodenTorch => 2,
            LightSourceSubType::BrassLantern | LightSourceSubType::MagicTorch => 3,
            LightSourceSubType::MagicLantern => 4,
        },
        _ => DEFAULT_LIGHT_RADIUS,
    }
}

/// Moria's approximate distance: `(2 * (dy + dx) - min(dy, dx)) / 2`.
fn distance(y1: i64, x1: i64, y2: i64, x2: i64) -> i64 {
    let dy = (y1 - y2).abs();
    let dx = (x1 - x2).abs();
    (2 * (dy + dx) - dy.min(dx)) / 2
}

/// Port of C `los()`. `is_open` returns `None` outside the map, which blocks sight.
///
/// Like the C version, it walks from the target towards the origin and never
/// checks the target cell itself, so walls are visible but hide what is behind them.
pub(crate) fn line_of_sight(
    is_open: &impl Fn(i64, i64) -> Option<bool>,
    y1: i64,
    x1: i64,
    mut y2: i64,
    mut x2: i64,
) -> bool {
    let open = |y, x| is_open(y, x).unwrap_or(false);
    let ty = y1 - y2;
    let tx = x1 - x2;
    if ty == 0 && tx == 0 {
        return true;
    }
    let stepy = if ty < 0 { -1 } else { 1 };
    let stepx = if tx < 0 { -1 } else { 1 };
    // C rounds a float slope with +-0.1 slack, so a ray passes if either nearby cell is open.
    let near = |tmp: f32| {
        let tmp = f64::from(tmp);
        ((tmp - 0.1 + 0.5) as i64, (tmp + 0.1 + 0.5) as i64)
    };

    if ty == 0 {
        loop {
            x2 += stepx;
            if !open(y2, x2) {
                return false;
            }
            if x1 == x2 {
                return true;
            }
        }
    } else if tx == 0 {
        loop {
            y2 += stepy;
            if !open(y2, x2) {
                return false;
            }
            if y1 == y2 {
                return true;
            }
        }
    } else if ty.abs() > tx.abs() {
        let slope = tx.abs() as f32 / ty.abs() as f32 * stepx as f32;
        let mut tmp = x2 as f32;
        loop {
            y2 += stepy;
            tmp += slope;
            let (p1, p2) = near(tmp);
            if !(open(y2, p1) || open(y2, p2)) {
                return false;
            }
            if y1 == y2 {
                return true;
            }
        }
    } else {
        let slope = ty.abs() as f32 / tx.abs() as f32 * stepy as f32;
        let mut tmp = y2 as f32;
        loop {
            x2 += stepx;
            tmp += slope;
            let (p1, p2) = near(tmp);
            if !(open(p1, x2) || open(p2, x2)) {
                return false;
            }
            if x1 == x2 {
                return true;
            }
        }
    }
}

/// Returns every map cell within `radius` of the origin that the origin can see.
pub(crate) fn field_of_view(
    is_open: &impl Fn(i64, i64) -> Option<bool>,
    y: i64,
    x: i64,
    radius: i64,
) -> Vec<(i64, i64)> {
    let mut cells = Vec::new();
    for ty in y - radius..=y + radius {
        for tx in x - radius..=x + radius {
            if distance(y, x, ty, tx) <= radius
                && is_open(ty, tx).is_some()
                && line_of_sight(is_open, y, x, ty, tx)
            {
                cells.push((ty, tx));
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::item_subtype::light_source;
    use crate::model::ItemType;
    use std::convert::TryFrom;

    fn light_item(subtype: LightSourceSubType) -> Item {
        let mut item = crate::dungeon::cell::test_support::blank_item();
        item.tval = ItemType::LightSource.into();
        item.subval = light_source::to_usize(&subtype) as i64;
        item
    }

    /// Parses rows of `#` (wall) and `.` (floor) into an `is_open` lookup.
    fn grid(rows: &'static [&'static str]) -> impl Fn(i64, i64) -> Option<bool> {
        move |y, x| {
            let row = rows.get(usize::try_from(y).ok()?)?;
            let cell = row.as_bytes().get(usize::try_from(x).ok()?)?;
            Some(*cell == b'.')
        }
    }

    const OPEN: &[&str] = &[
        "###########",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "#.........#",
        "###########",
    ];

    #[test]
    fn light_radius_grows_with_better_light_sources() {
        let radius = |subtype| light_radius(&light_item(subtype));
        assert_eq!(radius(LightSourceSubType::WoodenTorch), 2);
        assert_eq!(radius(LightSourceSubType::BrassLantern), 3);
        assert_eq!(radius(LightSourceSubType::MagicTorch), 3);
        assert_eq!(radius(LightSourceSubType::MagicLantern), 4);
    }

    #[test]
    fn light_radius_of_unknown_light_matches_legacy_three_by_three() {
        let mut item = light_item(LightSourceSubType::WoodenTorch);
        item.subval = 999;
        assert_eq!(light_radius(&item), DEFAULT_LIGHT_RADIUS);
    }

    #[test]
    fn distance_matches_moria_approximation() {
        assert_eq!(distance(5, 5, 5, 5), 0);
        assert_eq!(distance(5, 5, 6, 6), 1);
        assert_eq!(distance(5, 5, 7, 6), 2);
        assert_eq!(distance(5, 5, 3, 3), 3);
        assert_eq!(distance(0, 0, 0, -4), 4);
    }

    #[test]
    fn line_of_sight_sees_walls_but_not_past_them() {
        let map = grid(&["#######", "#..#..#", "#######"]);
        assert!(
            line_of_sight(&map, 1, 1, 1, 3),
            "the blocking wall itself is visible"
        );
        assert!(
            !line_of_sight(&map, 1, 1, 1, 4),
            "cells behind a wall are hidden"
        );
    }

    #[test]
    fn line_of_sight_is_blocked_by_diagonal_walls_and_map_edge() {
        let map = grid(&["#####", "#.###", "#####", "###.#", "#####"]);
        assert!(
            line_of_sight(&map, 1, 1, 2, 2),
            "the diagonal wall itself is visible"
        );
        assert!(
            !line_of_sight(&map, 1, 1, 3, 3),
            "a wall between diagonal steps blocks"
        );
        assert!(
            !line_of_sight(&map, 1, 1, -3, 1),
            "outside the map is opaque"
        );
    }

    #[test]
    fn field_of_view_with_radius_one_is_the_legacy_three_by_three() {
        let mut cells = field_of_view(&grid(OPEN), 5, 5, 1);
        cells.sort();
        let expected: Vec<_> = (4..=6).flat_map(|y| (4..=6).map(move |x| (y, x))).collect();
        assert_eq!(cells, expected);
    }

    #[test]
    fn field_of_view_covers_the_radius_in_open_space() {
        let cells = field_of_view(&grid(OPEN), 5, 5, 3);
        assert!(cells.contains(&(5, 8)) && cells.contains(&(2, 5)));
        assert!(
            cells.contains(&(7, 6)),
            "distance 2 diagonal-ish step is lit"
        );
        assert!(
            !cells.contains(&(8, 8)),
            "corner beyond the radius stays dark"
        );
        assert!(cells.iter().all(|&(y, x)| distance(5, 5, y, x) <= 3));
    }

    #[test]
    fn field_of_view_includes_walls_but_not_cells_behind_them() {
        let map = grid(&[
            "#########",
            "#...#...#",
            "#...#...#",
            "#...#...#",
            "#########",
        ]);
        let cells = field_of_view(&map, 2, 2, 4);
        assert!(cells.contains(&(2, 4)), "the wall is lit");
        assert!(!cells.contains(&(2, 5)) && !cells.contains(&(2, 6)));
        assert!(cells.contains(&(0, 2)), "the outer boundary wall is lit");
    }

    #[test]
    fn field_of_view_skips_cells_outside_the_map() {
        let map = grid(&["###", "#.#", "###"]);
        let mut cells = field_of_view(&map, 1, 1, 3);
        cells.sort();
        let expected: Vec<_> = (0..=2).flat_map(|y| (0..=2).map(move |x| (y, x))).collect();
        assert_eq!(cells, expected);
    }
}
