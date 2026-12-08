use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("directional_scratches", "Directional Scratches", CATEGORY)
        .desc("High-density directional surface scratches and fine hairline abrasions.")
        .int("scale", "Scale", 16, 1, 64)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .float("pattern_amount", "Pattern Amount", 0.5, 0.0, 1.0)
        .float2("pattern_size", "Pattern Size", [16.0, 1.0], 1.0, 64.0)
        .float2("pattern_size_random", "Pattern Size Random", [0.0, 0.0], 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 128.0);
    let amount = context.f("pattern_amount").clamp(0.0, 1.0);
    let size = context.v2("pattern_size");
    let size_random = context.v2("pattern_size_random");
    let angle = context.f("angle") * PI;
    let angle_random = context.f("angle_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;
    // Pattern size is the scratch length (X) and thickness (Y) in units of the grid
    let length = size[0].clamp(1.0, 64.0);
    let thickness = size[1].clamp(0.25, 16.0);

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let (sin_a, cos_a) = (angle + super::common::angle_jitter(u, v, angle_random, seed) * PI).sin_cos();
        let x = u - 0.5;
        let y = v - 0.5;

        let jitter = super::common::slow_noise(u, v, seed.wrapping_add(31)) - 0.5;
        let rx = (x * cos_a - y * sin_a) / (length * (1.0 + jitter * size_random[0].clamp(0.0, 1.0))) + 0.5;
        let ry = (x * sin_a + y * cos_a) * thickness * (1.0 + jitter * size_random[1].clamp(0.0, 1.0)) + 0.5;

        let base = super::perlin::sample_perlin_fbm(rx, ry, scale, 3, 0.6, 2.5, seed);
        let threshold = 1.0 - amount * 0.4;
        let val = if base > threshold { ((base - threshold) / (1.0 - threshold)).powf(2.0) } else { 0.0 };

        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
