//! Helpers shared by the transform nodes.

use craft_texture::Image;

pub(super) const SAMPLING: &[&str] = &["Bilinear", "Nearest"];

/// Samples `image`; coordinates outside `0..1` wrap on axes that may wrap and give `bg` on the others.
pub(super) fn sample_or_bg(image: &Image, u: f32, v: f32, wrap: [bool; 2], bg: [f32; 4], nearest: bool) -> [f32; 4] {
    if (!wrap[0] && !(0.0..=1.0).contains(&u)) || (!wrap[1] && !(0.0..=1.0).contains(&v)) || !u.is_finite() || !v.is_finite() {
        return bg;
    }
    if nearest { image.sample_nearest_axes(u, v, wrap) } else { image.sample_axes(u, v, wrap) }
}

/// Hash of a seed and a slot into `0..1`.
pub(super) fn hash01(seed: u32, slot: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ slot.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Mirrored repetition of `t` into `0..1`.
pub(super) fn mirror_repeat(t: f32) -> f32 {
    let m = t.rem_euclid(2.0);
    if m > 1.0 { 2.0 - m } else { m }
}

/// Snaps a rotation in turns to a quarter turn, the rotations that keep a tile seamless.
pub(super) fn snap_quarter(turns: f32) -> f32 {
    (turns * 4.0).round() / 4.0
}
