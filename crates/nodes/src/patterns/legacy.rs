//! Shared tiling helpers for the legacy pattern nodes (Tiling, Rotate 45, Non Square Expansion).

use crate::CookContext;

/// Tile-space coordinates for pixel position `u`, `v` in `[0, 1)`.
///
/// Honors the optional `tiling` (integer), `rotate_45` and `non_square_expansion` parameters.
/// `scale` multiplies the tiling (nodes whose pattern has several cells per tile).
/// The rotation uses the lattice-preserving map `(u + v, v - u)` so the result still tiles.
pub(super) fn tile_coords(context: &CookContext<'_>, u: f32, v: f32, scale: f32) -> (f32, f32) {
    let tiling = if context.value("tiling").is_some() { context.i("tiling").clamp(1, 16) as f32 } else { 1.0 } * scale;
    let (mut nx, mut ny) = (tiling, tiling);
    if context.b("non_square_expansion") {
        let (w, h) = (context.w as f32, context.h as f32);
        let m = w.min(h).max(1.0);
        nx *= (w / m).round().max(1.0);
        ny *= (h / m).round().max(1.0);
    }
    if context.b("rotate_45") { ((u + v) * nx, (v - u) * ny) } else { (u * nx, v * ny) }
}
