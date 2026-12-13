//! Geometry and block update masks, independent of game handles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AABB {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl AABB {
    pub fn new(a: [f64; 3], b: [f64; 3]) -> Self {
        Self {
            min: std::array::from_fn(|i| a[i].min(b[i])),
            max: std::array::from_fn(|i| a[i].max(b[i])),
        }
    }

    /// Touching faces do not intersect.
    pub fn intersects(self, other: Self) -> bool {
        (0..3).all(|i| self.min[i] < other.max[i] && other.min[i] < self.max[i])
    }
}

pub fn block_center(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}

pub fn offset(pos: [i32; 3], delta: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| pos[i].wrapping_add(delta[i]))
}

pub const UPDATE_NEIGHBORS: i32 = 1;
pub const UPDATE_CLIENTS: i32 = 2;
pub const UPDATE_ALL: i32 = UPDATE_NEIGHBORS | UPDATE_CLIENTS;
pub const UPDATE_INVISIBLE: i32 = 4;
pub const UPDATE_KNOWN_SHAPE: i32 = 16;
pub const UPDATE_SUPPRESS_DROPS: i32 = 32;
pub const UPDATE_MOVE_BY_PISTON: i32 = 64;
pub const UPDATE_SKIP_SHAPE_UPDATE_ON_WIRE: i32 = 128;
pub const UPDATE_SKIP_BLOCK_ENTITY_SIDE_EFFECTS: i32 = 256;
pub const UPDATE_SKIP_ON_PLACE: i32 = 512;

/// Reject flags that the SDK cannot represent instead of silently changing the write.
pub fn supported_flags(bits: i32) -> bool {
    let mask = UPDATE_ALL | UPDATE_INVISIBLE | UPDATE_KNOWN_SHAPE | UPDATE_SUPPRESS_DROPS
        | UPDATE_MOVE_BY_PISTON | UPDATE_SKIP_SHAPE_UPDATE_ON_WIRE
        | UPDATE_SKIP_BLOCK_ENTITY_SIDE_EFFECTS | UPDATE_SKIP_ON_PLACE;
    bits & !mask == 0
}
/// Apply an attachment update to a snapshot; the second copy is for the
/// caller, while the first can be committed to storage.
pub fn prepare_attachment_update<T: Clone>(value: T, update: impl FnOnce(T) -> T) -> (T, T) {
    let value = update(value);
    (value.clone(), value)
}
