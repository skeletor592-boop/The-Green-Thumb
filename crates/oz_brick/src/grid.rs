//! The stud grid: whole-number cells, and the 24 ways a part can sit in them.

use glam::{IVec3, Mat3, Quat, Vec3};
use std::sync::LazyLock;

/// The six directions a cell has neighbours in.
pub const DIRS: [IVec3; 6] = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z];

static ORIENTS: LazyLock<Vec<[IVec3; 3]>> = LazyLock::new(|| {
    let mut all = Vec::new();
    for x in DIRS {
        for y in DIRS {
            if x.dot(y) == 0 {
                all.push([x, y, x.cross(y)]);
            }
        }
    }
    all
});

/// One of the 24 right-angle orientations. 0 is "as designed".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Orient(pub u8);

impl Orient {
    pub const COUNT: u8 = 24;

    /// Where the part's own x, y and z axes point.
    pub fn axes(self) -> [IVec3; 3] {
        ORIENTS[self.0 as usize % 24]
    }

    fn from_axes(axes: [IVec3; 3]) -> Self {
        Self(ORIENTS.iter().position(|a| *a == axes).expect("a right-handed set of axes") as u8)
    }

    pub fn apply(self, v: IVec3) -> IVec3 {
        let [x, y, z] = self.axes();
        x * v.x + y * v.y + z * v.z
    }

    pub fn applyf(self, v: Vec3) -> Vec3 {
        let [x, y, z] = self.axes().map(|a| a.as_vec3());
        x * v.x + y * v.y + z * v.z
    }

    pub fn quat(self) -> Quat {
        let [x, y, z] = self.axes().map(|a| a.as_vec3());
        Quat::from_mat3(&Mat3::from_cols(x, y, z))
    }

    /// This orientation, then a quarter turn about a world axis (0 x, 1 y, 2 z).
    pub fn turned(self, axis: usize, quarters: i32) -> Self {
        let mut axes = self.axes();
        for _ in 0..quarters.rem_euclid(4) {
            axes = axes.map(|v| turn(v, axis));
        }
        Self::from_axes(axes)
    }

    /// `self` applied after `first`.
    pub fn after(self, first: Self) -> Self {
        Self::from_axes(first.axes().map(|v| self.apply(v)))
    }

    /// The orientation whose own `axis` points along `to`, turned as little as possible from `self`.
    pub fn pointing(self, axis: IVec3, to: IVec3) -> Self {
        (0..24).map(Orient).filter(|o| o.apply(axis) == to).max_by_key(|o| { let (a, b) = (o.axes(), self.axes()); a[0].dot(b[0]) + a[1].dot(b[1]) + a[2].dot(b[2]) }).unwrap_or(self)
    }

    /// The best stand-in for this orientation seen in a mirror across the z = 0 plane, for a part
    /// that is itself symmetric in `own` (0 x, 1 y, 2 z).
    pub fn mirrored_z(self, own: usize) -> Self {
        self.mirrored(2, own)
    }

    /// The same across any world axis: 0 swaps front and back, 2 swaps the sides.
    pub fn mirrored(self, across: usize, own: usize) -> Self {
        let flip = |mut v: IVec3| { v[across] = -v[across]; v };
        let mut axes = self.axes().map(flip);
        axes[own] = -axes[own];
        Self::from_axes(axes)
    }
}

/// A quarter turn (counter-clockwise looking down the axis).
pub fn turn(v: IVec3, axis: usize) -> IVec3 {
    match axis {
        0 => IVec3::new(v.x, -v.z, v.y),
        1 => IVec3::new(v.z, v.y, -v.x),
        _ => IVec3::new(-v.y, v.x, v.z),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_24_orientations_and_they_agree_with_their_rotations() {
        assert_eq!(ORIENTS.len(), 24);
        assert_eq!(Orient(0).axes(), [IVec3::X, IVec3::Y, IVec3::Z]);
        for o in (0..24).map(Orient) {
            for v in [IVec3::new(1, 2, 3), IVec3::X, IVec3::NEG_Z] {
                assert!((o.quat() * v.as_vec3()).distance(o.apply(v).as_vec3()) < 1e-4);
            }
            for axis in 0..3 {
                assert_eq!(o.turned(axis, 4), o);
                assert_eq!(o.turned(axis, 1).turned(axis, -1), o);
            }
        }
    }

    #[test]
    fn mirroring_twice_changes_nothing() {
        for o in (0..24).map(Orient) {
            for own in 0..3 {
                assert_eq!(o.mirrored_z(own).mirrored_z(own), o);
            }
        }
    }
}
