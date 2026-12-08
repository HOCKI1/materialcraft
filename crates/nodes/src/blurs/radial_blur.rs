use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("radial_blur", "Radial Blur", CATEGORY)
        .desc("Spins the image around a centre point and averages the result into a rotational (spin) blur.")
        .any_in("input", "Input")
        .primary_input("input")
        .int("samples", "Samples", 32, 1, 128)
        .float("angle", "Angle", 0.1, 0.0, 0.5)
        .float2("center", "Center Position", [0.5, 0.5], 0.0, 1.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    let angle = context.f("angle").clamp(0.0, 0.5) * 2.0 * PI;
    let samples = context.i("samples").clamp(1, 128) as usize;
    let center = context.v2("center");
    let tiling = context.tiling_axes();
    let kind = input.kind();
    let aspect = context.w as f32 / context.h as f32;

    if angle <= 1e-5 || samples <= 1 {
        return Ok(vec![input]);
    }

    let inv_samples = 1.0 / samples as f32;

    Ok(vec![craft_texture::Image::generate_uv(context.w, context.h, kind, |u, v| {
        let dx = (u - center[0]) * aspect;
        let dy = v - center[1];

        let mut accum = [0.0f32; 4];
        for s in 0..samples {
            // Sweep symmetrically around the pixel's own angle.
            let t = ((s as f32 + 0.5) * inv_samples - 0.5) * angle;
            let (sin_t, cos_t) = t.sin_cos();
            let rx = dx * cos_t - dy * sin_t;
            let ry = dx * sin_t + dy * cos_t;
            let p = input.sample_axes(center[0] + rx / aspect, center[1] + ry, tiling);
            for c in 0..4 {
                accum[c] += p[c];
            }
        }

        [accum[0] * inv_samples, accum[1] * inv_samples, accum[2] * inv_samples, accum[3] * inv_samples]
    })])
}
