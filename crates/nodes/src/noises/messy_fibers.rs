use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition_1() -> NodeDefinition {
    node("messy_fibers_1", "Messy Fibers 1", CATEGORY)
        .desc("Sparse entangled thread fibers with natural curlings.")
        .int("scale", "Scale", 16, 1, 64)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.5, 0.0, 1.0)
        .int("lines_number", "Lines Number", 3, 1, 16)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, |ctx| cook_fibers(ctx, 0.4)))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("messy_fibers_2", "Messy Fibers 2", CATEGORY)
        .desc("Dense felted wool and fabric fiber clumps.")
        .int("scale", "Scale", 20, 1, 64)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.5, 0.0, 1.0)
        .int("lines_number", "Lines Number", 4, 1, 16)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, |ctx| cook_fibers(ctx, 0.6)))
}

pub(crate) fn definition_3() -> NodeDefinition {
    node("messy_fibers_3", "Messy Fibers 3", CATEGORY)
        .desc("Chaotic fine fiberglass and lint strands.")
        .int("scale", "Scale", 28, 1, 64)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.5, 0.0, 1.0)
        .int("lines_number", "Lines Number", 5, 1, 16)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, |ctx| cook_fibers(ctx, 0.8)))
}

fn cook_fibers(context: &CookContext<'_>, density: f32) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 128.0);
    let passes = context.i("lines_number").clamp(1, 16).max(1) as usize;
    let angle_base = context.f("angle") * PI;
    let angle_random = context.f("angle_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let mut accum = 0.0f32;

        for p in 0..passes {
            let angle = angle_base
                + (p as f32 * (PI / (passes as f32))) * angle_random
                + super::common::angle_jitter(u, v, angle_random, seed.wrapping_add(p as u32)) * PI;
            let cos_a = angle.cos();
            let sin_a = angle.sin();

            let x = u - 0.5;
            let y = v - 0.5;

            // Stretched coordinate for strand
            let rx = (x * cos_a - y * sin_a) / 12.0 + 0.5;
            let ry = (x * sin_a + y * cos_a) + 0.5;

            let fbm = super::perlin::sample_perlin_fbm(rx, ry, scale, 3, 0.6, 2.0, seed.wrapping_add((p as u32) * 777));
            let threshold = 1.0 - (density * 0.5);
            if fbm > threshold {
                let strand = ((fbm - threshold) / (1.0 - threshold)).powf(2.0);
                accum = accum.max(strand);
            }
        }

        [accum.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
