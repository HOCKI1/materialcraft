use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("swirl", "Swirl", CATEGORY)
        .desc("Twists the image around a centre: the matrix moves and scales the swirl area, Amount sets the twist.")
        .any_in("input", "Input")
        .primary_input("input")
        .float4("matrix", "Matrix", [0.5, 0.5, 0.5, 0.5], 0.0, 4.0)
        .float("offset", "Offset", 0.0, 0.0, 1.0)
        .float("amount", "Amount", 2.0, -16.0, 16.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    // Matrix: centre x, centre y, radius x, radius y of the swirl ellipse in canvas units.
    let m = context.v4("matrix");
    let (center, radius) = ([m[0], m[1]], [m[2].max(1e-3), m[3].max(1e-3)]);
    let amount = context.f("amount").clamp(-16.0, 16.0) * PI;
    let offset = context.f("offset").clamp(0.0, 1.0);
    let tiling = context.tiling_axes();
    let kind = input.kind();

    Ok(vec![craft_texture::Image::generate_uv(context.w, context.h, kind, |u, v| {
        let dx = (u - center[0]) / radius[0];
        let dy = (v - center[1]) / radius[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if dist >= 1.0 {
            return input.sample_axes(u, v, tiling);
        }
        // Offset keeps a rigidly rotating core before the twist falls off.
        let falloff = ((1.0 - dist) / (1.0 - offset * 0.999)).clamp(0.0, 1.0);
        let theta = falloff * falloff * amount;
        let (sin_t, cos_t) = theta.sin_cos();
        let rx = (dx * cos_t - dy * sin_t) * radius[0];
        let ry = (dx * sin_t + dy * cos_t) * radius[1];
        input.sample_axes(center[0] + rx, center[1] + ry, tiling)
    })])
}
