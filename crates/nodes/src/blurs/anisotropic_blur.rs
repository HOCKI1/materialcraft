use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("anisotropic_blur", "Anisotropic Blur", CATEGORY)
        .desc("Blurs with an elongated kernel: anisotropy squeezes the kernel into a line along the angle. An optional angle map adds a per-pixel rotation.")
        .any_in("input", "Input")
        .primary_input("input")
        .gray_in("angle_map", "Angle Map")
        .float("intensity", "Intensity", 4.0, 0.0, 16.0)
        .float("anisotropy", "Anisotropy", 0.8, 0.0, 1.0)
        .float("angle", "Angle", 0.0, 0.0, 1.0)
        .float("quality", "Quality", 0.5, 0.0, 1.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    let angle_map = context.sized(1);
    let intensity = context.f("intensity").clamp(0.0, 64.0);
    let anisotropy = context.f("anisotropy").clamp(0.0, 1.0);
    let base_angle = context.f("angle") * PI * 2.0;
    let quality = context.f("quality").clamp(0.0, 1.0);
    let samples = (16.0 + quality * 48.0) as usize;
    let tiling = context.tiling_axes();
    let kind = input.kind();

    if intensity <= 1e-4 {
        return Ok(vec![input]);
    }

    let radius = intensity / 256.0;
    let minor = 1.0 - anisotropy;
    let golden_angle = 2.399_963_2f32;

    Ok(vec![craft_texture::Image::generate_uv(context.w, context.h, kind, |u, v| {
        let angle = base_angle + angle_map.as_ref().map_or(0.0, |m| m.sample_axes(u, v, tiling)[0]) * PI * 2.0;
        let (sin_a, cos_a) = angle.sin_cos();

        let mut accum = [0.0f32; 4];
        let mut total_w = 0.0f32;

        for s in 0..samples {
            let frac = (s as f32 + 0.5) / samples as f32;
            let r = frac.sqrt() * radius;
            let theta = s as f32 * golden_angle;
            let lx = theta.cos() * r;
            let ly = theta.sin() * r * minor;
            let p = input.sample_axes(u + cos_a * lx - sin_a * ly, v + sin_a * lx + cos_a * ly, tiling);
            let weight = (-2.0 * frac * frac).exp();
            for c in 0..4 {
                accum[c] += p[c] * weight;
            }
            total_w += weight;
        }

        let inv_w = 1.0 / total_w.max(1e-5);
        [accum[0] * inv_w, accum[1] * inv_w, accum[2] * inv_w, accum[3] * inv_w]
    })])
}
