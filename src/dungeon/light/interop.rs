use super::{field_of_view, globals, light_radius};

/// Mirrors C `coords` in `types.h`.
#[repr(C)]
pub struct Coords {
    pub y: libc::c_long,
    pub x: libc::c_long,
}

#[no_mangle]
pub extern "C" fn C_player_light_radius() -> libc::c_long {
    light_radius(&globals::equipped_light())
}

/// # Safety
/// `out` must point to at least `capacity` writable `coords`.
#[no_mangle]
pub unsafe extern "C" fn C_dungeon_field_of_view(
    y: libc::c_long,
    x: libc::c_long,
    radius: libc::c_long,
    out: *mut Coords,
    capacity: libc::c_long,
) -> libc::c_long {
    if out.is_null() || capacity <= 0 {
        return 0;
    }
    let out = std::slice::from_raw_parts_mut(out, capacity as usize);
    let cells = field_of_view(&globals::is_open, y, x, radius);
    let count = cells.len().min(out.len());
    for (slot, (y, x)) in out.iter_mut().zip(cells) {
        *slot = Coords { y, x };
    }
    count as libc::c_long
}
