//! Shared shape library: the pattern enum used by Shape, Tile Generator, Tile Sampler,
//! Tile Random, Splatter Circular and Arc Pavement, in the documented order.

use std::f32::consts::PI;

/// Documented pattern order. Index 0 (Image Input) is only meaningful for nodes with
/// an image input; shape evaluation treats it as Square.
pub const PATTERNS: &[&str] = &[
    "Image Input",
    "Square",
    "Disc",
    "Paraboloid",
    "Bell",
    "Gaussian",
    "Thorn",
    "Pyramid",
    "Brick",
    "Gradation",
    "Waves",
    "Half Bell",
    "Ridged Bell",
    "Crescent",
    "Capsule",
    "Cone",
];

/// Shape node list (no Image Input; Hemisphere appended as documented for Shape).
pub const SHAPE_NODE_PATTERNS: &[&str] = &[
    "Square",
    "Disc",
    "Paraboloid",
    "Bell",
    "Gaussian",
    "Thorn",
    "Pyramid",
    "Brick",
    "Gradation",
    "Waves",
    "Half Bell",
    "Ridged Bell",
    "Crescent",
    "Capsule",
    "Cone",
    "Hemisphere",
];

/// Index of the Hemisphere entry in [`SHAPE_NODE_PATTERNS`].
pub const HEMISPHERE_SHAPE_INDEX: i32 = 15;

/// Evaluates pattern `index` (see [`PATTERNS`]) at local coordinates `x`, `y` in
/// `[-0.5, 0.5]` with pattern-specific amount `p` in `[0, 1]`.
/// Returns `None` outside the shape, otherwise the height/coverage in `[0, 1]`.
pub fn eval(index: i32, x: f32, y: f32, p: f32) -> Option<f32> {
    let p = p.clamp(0.0, 1.0);
    let r2 = (x * x + y * y) * 4.0; // 1.0 at the inscribed circle
    let r = r2.sqrt();
    let v = match index {
        // Disc: pattern specific opens a hole.
        2 => {
            let inner = p * 0.9;
            if r <= 1.0 && r >= inner { 1.0 } else { return None }
        }
        // Paraboloid
        3 => {
            if r2 > 1.0 {
                return None;
            }
            (1.0 - r2).powf(1.0 + p * 3.0)
        }
        // Bell
        4 => {
            if r2 > 1.0 {
                return None;
            }
            (-r2 * (2.0 + p * 6.0)).exp()
        }
        // Gaussian
        5 => {
            if r2 > 1.0 {
                return None;
            }
            let sigma = 0.5 - p * 0.35;
            (-r2 / (2.0 * sigma * sigma)).exp()
        }
        // Thorn
        6 => {
            let e = 0.5 + p * 0.5;
            let v = 1.0 - (x.abs().powf(e) + y.abs().powf(e)) * 1.5;
            if v <= 0.0 {
                return None;
            }
            v
        }
        // Pyramid with plateau
        7 => {
            let d = x.abs().max(y.abs()) * 2.0;
            let plateau = p * 0.8;
            if d <= plateau { 1.0 } else { (1.0 - (d - plateau) / (1.0 - plateau).max(0.001)).max(0.0) }
        }
        // Brick: bevelled square
        8 => {
            let bevel = 0.05 + p * 0.4;
            let bx = ((0.5 - x.abs()) / bevel).clamp(0.0, 1.0);
            let by = ((0.5 - y.abs()) / bevel).clamp(0.0, 1.0);
            bx.min(by)
        }
        // Gradation: linear ramp along an angle
        9 => {
            let a = p * PI * 2.0;
            (x * a.cos() + y * a.sin() + 0.5).clamp(0.0, 1.0)
        }
        // Waves
        10 => {
            let freq = 1.0 + p * 5.0;
            (x * PI * 2.0 * freq).sin() * 0.5 + 0.5
        }
        // Half Bell: bell profile across x only (cylindrical ridge)
        11 => {
            let k = 2.0 + p * 6.0;
            (-(x * 2.0).powi(2) * k).exp() * (1.0 - (y * 2.0).abs().powi(4)).max(0.0)
        }
        // Ridged Bell: sharp-ridged bell profile
        12 => {
            if r2 > 1.0 {
                return None;
            }
            (-r * (2.0 + p * 6.0)).exp() * (1.0 - r).max(0.0).sqrt().max(0.0)
        }
        // Crescent: disc minus an offset disc
        13 => {
            let off = 0.1 + p * 0.5;
            let (ox, oy) = (x * 2.0 - off, y * 2.0);
            if r2 <= 1.0 && ox * ox + oy * oy > 1.0 { 1.0 } else { return None }
        }
        // Capsule
        14 => {
            let cap_r = 0.25 - p * 0.1;
            let hx = (x.abs() - 0.25).max(0.0);
            if (hx * hx + y * y).sqrt() <= cap_r { 1.0 } else { return None }
        }
        // Cone
        15 => {
            if r >= 1.0 {
                return None;
            }
            1.0 - r
        }
        // Hemisphere (Shape node only; index remapped by caller)
        16 => {
            if r2 > 1.0 {
                return None;
            }
            (1.0 - r2).sqrt()
        }
        // Square (default; p rounds the corners)
        _ => {
            if p > 0.0 {
                let rad = p * 0.45;
                let qx = x.abs() - (0.5 - rad);
                let qy = y.abs() - (0.5 - rad);
                let d = qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - rad;
                if d <= 0.0 { 1.0 } else { return None }
            } else if x.abs() <= 0.5 && y.abs() <= 0.5 {
                1.0
            } else {
                return None;
            }
        }
    };
    Some(v.clamp(0.0, 1.0))
}
