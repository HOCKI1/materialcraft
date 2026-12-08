use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub const SHAPES: &[&str] = super::shape_library::SHAPE_NODE_PATTERNS;

pub(crate) fn definition() -> NodeDefinition {
    node("shape", "Shape", CATEGORY)
        .desc("Generates parametric geometric 2D shapes, forms, and height profiles.")
        .generator()
        .choice("pattern", "Pattern", SHAPES, 1)
        .float("pattern_specific", "Pattern Specific", 0.0, 0.0, 1.0)
        .float("scale", "Scale", 1.0, 0.0, 2.0)
        .float2("size", "Size", [1.0, 1.0], 0.0, 2.0)
        .float("roundness", "Roundness", 0.0, 0.0, 1.0)
        .angle("angle", "Angle", 0.0)
        .int("tiling", "Tiling", 1, 1, 16)
        .boolean("rotate_45", "Rotation 45", false)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let pattern = context.i("pattern");
    let scale = context.f("scale");
    let size = context.v2("size");
    let roundness = context.f("roundness");
    let angle = context.f("angle") * PI;
    let tiling = context.i("tiling").clamp(1, 16) as f32;
    let angle = if context.b("rotate_45") { angle + PI * 0.25 } else { angle };
    let pattern_specific = context.f("pattern_specific");
    let expand = context.b("non_square_expansion");

    let cos_a = angle.cos();
    let sin_a = angle.sin();

    let sx = (scale * size[0]).max(1e-4);
    let sy = (scale * size[1]).max(1e-4);
    let r_round = (roundness * 0.5).clamp(0.0, 0.499);

    let (w_f, h_f) = (context.w as f32, context.h as f32);
    let pixel_radius = 1.0 / (w_f.min(h_f) * scale.max(0.1));

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;

        let (mut dx, mut dy) = if tiling > 1.0 { ((u * tiling).rem_euclid(1.0) - 0.5, (v * tiling).rem_euclid(1.0) - 0.5) } else { (u - 0.5, v - 0.5) };
        if expand {
            let m = w_f.min(h_f);
            dx *= w_f / m;
            dy *= h_f / m;
        }

        // Rotate
        let rx = dx * cos_a - dy * sin_a;
        let ry = dx * sin_a + dy * cos_a;

        // Scale
        let px = rx / sx;
        let py = ry / sy;

        let val = match pattern {
            // Disc
            1 => {
                let dist = (px * px + py * py).sqrt();
                ((0.5 - dist) / pixel_radius).clamp(0.0, 1.0)
            }
            // Square (with optional roundness)
            0 => {
                if r_round <= 1e-4 {
                    let d = px.abs().max(py.abs());
                    ((0.5 - d) / pixel_radius).clamp(0.0, 1.0)
                } else {
                    let qx = px.abs() - (0.5 - r_round);
                    let qy = py.abs() - (0.5 - r_round);
                    let dist = (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0)) - r_round;
                    ((-dist) / pixel_radius).clamp(0.0, 1.0)
                }
            }
            // Hemisphere is stored after the documented patterns; the library indexes it as 16.
            k => {
                let index = if k == super::shape_library::HEMISPHERE_SHAPE_INDEX { 16 } else { k + 1 };
                super::shape_library::eval(index, px, py, pattern_specific).unwrap_or(0.0)
            }
        };

        [val.clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })])
}
