use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("directional_noise", "Directional Noise", CATEGORY)
        .desc("Anisotropic stretched noise generator oriented along a customizable angle with stretching and roughness.")
        .int("scale", "Scale", 16, 1, 64)
        .float("stretch", "Stretch", 8.0, 1.0, 64.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("directional_noise_1", "Directional Noise 1", CATEGORY)
        .desc("Fine linear stretched directional noise streaks.")
        .int("scale", "Scale", 32, 1, 64)
        .float("stretch", "Stretch", 16.0, 1.0, 64.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("directional_noise_2", "Directional Noise 2", CATEGORY)
        .desc("Multi-frequency directional noise with subtle lateral fluttering.")
        .int("scale", "Scale", 16, 1, 64)
        .float("stretch", "Stretch", 8.0, 1.0, 64.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_3() -> NodeDefinition {
    node("directional_noise_3", "Directional Noise 3", CATEGORY)
        .desc("Heavy high-contrast directional brush and comb streaks.")
        .int("scale", "Scale", 12, 1, 64)
        .float("stretch", "Stretch", 12.0, 1.0, 64.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook_brush))
}

pub(crate) fn definition_4() -> NodeDefinition {
    node("directional_noise_4", "Directional Noise 4", CATEGORY)
        .desc("Flowing wavy directional noise distorted by orthogonal sine waves.")
        .int("scale", "Scale", 16, 1, 64)
        .float("stretch", "Stretch", 8.0, 1.0, 64.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook_wavy))
}

/// Which flavour of directional noise to draw
#[derive(Clone, Copy)]
enum Style {
    Plain,
    Brush,
    Wavy,
}

fn cook_brush(context: &CookContext<'_>) -> CookResult {
    cook_style(context, Style::Brush)
}

fn cook_wavy(context: &CookContext<'_>) -> CookResult {
    cook_style(context, Style::Wavy)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    cook_style(context, Style::Plain)
}

fn cook_style(context: &CookContext<'_>, style: Style) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 128.0);
    let stretch = context.f("stretch").clamp(1.0, 128.0);
    let angle = context.f("angle") * PI;
    let angle_random = context.f("angle_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;
    let (octaves, persistence) = match style {
        Style::Plain => (4, 0.5),
        Style::Brush => (3, 0.7),
        Style::Wavy => (4, 0.5),
    };

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let (sin_a, cos_a) = (angle + super::common::angle_jitter(u, v, angle_random, seed) * PI).sin_cos();
        let x = u - 0.5;
        let y = v - 0.5;

        // Rotate and stretch along the major axis
        let mut rx = (x * cos_a - y * sin_a) / stretch + 0.5;
        let ry = (x * sin_a + y * cos_a) + 0.5;
        if let Style::Wavy = style {
            rx += (ry * PI * 6.0).sin() * 0.01;
        }

        let raw = super::perlin::sample_perlin_fbm(rx, ry, scale, octaves, persistence, 2.0, seed);
        let val = if let Style::Brush = style { (raw - 0.5) * 2.0 + 0.5 } else { raw };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
