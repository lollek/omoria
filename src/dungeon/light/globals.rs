use crate::{
    constants, equipment,
    model::{Cave, Item},
};

extern "C" {
    static mut cave: [[Cave; constants::MAX_WIDTH + 1]; constants::MAX_HEIGHT + 1];
    static mut cur_height: libc::c_long;
    static mut cur_width: libc::c_long;
}

pub(super) fn equipped_light() -> Item {
    unsafe { *equipment::get_item(equipment::Slot::Light) }
}

/// Map cells span `1..=cur_height` and `1..=cur_width`, including the boundary walls.
pub(super) fn is_open(y: i64, x: i64) -> Option<bool> {
    let (height, width) = unsafe { (cur_height, cur_width) };
    if y < 1 || x < 1 || y > height || x > width {
        return None;
    }
    let map = unsafe { &*std::ptr::addr_of!(cave) };
    map.get(y as usize)?.get(x as usize).map(Cave::is_open)
}
