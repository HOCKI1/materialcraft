use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("moisture_noise", "Moisture Noise", CATEGORY)
        .desc("Moisture, humidity, and condensation noise generator simulating liquid spots and wet blotches.")
        .int("scale", "Scale", 8, 1, 64)
        .float("pattern_size", "Pattern Size", 8.0, 1.0, 64.0)
        .angle("pattern_angle", "Pattern Angle", 0.0)
        .float("pattern_angle_random", "Pattern Angle Random", 0.0, 0.0, 1.0)
        .float("global_opacity", "Global Opacity", 1.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 128.0);
    let (humidity, contrast) = (0.5, 2.0);
    let pattern_size = context.f("pattern_size").clamp(1.0, 64.0);
    let opacity = context.f("global_opacity").clamp(0.0, 1.0);
    let angle = context.f("pattern_angle") * std::f32::consts::PI;
    let angle_random = context.f("pattern_angle_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        // Multi-layered blotches with porous droplet clusters
        let (s, c) = (angle + super::common::angle_jitter(u, v, angle_random, seed) * std::f32::consts::PI).sin_cos();
        let (pu, pv) = (u - 0.5, v - 0.5);
        let (ru, rv) = ((pu * c - pv * s) + 0.5, (pu * s + pv * c) + 0.5);
        let base = super::perlin::sample_perlin_fbm(u, v, scale, 3, 0.5, 2.0, seed);
        let micro = super::perlin::sample_perlin_fbm(ru, rv, pattern_size * 4.0, 4, 0.6, 2.2, seed.wrapping_add(888));

        // Porous clustering
        let wet_factor = base * 0.6 + micro * 0.4;
        let threshold = 1.0 - humidity;
        let t = ((wet_factor - threshold) * contrast + 0.5).clamp(0.0, 1.0);
        let val = (t * t * (3.0 - 2.0 * t)) * opacity + 0.5 * (1.0 - opacity);

        [val, 0.0, 0.0, 1.0]
    })])
}
