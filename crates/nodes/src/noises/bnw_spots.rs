use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("bnw_spots", "BnW Spots", CATEGORY)
        .desc("High-contrast spot noise generator for dust, plaster, rust pitting, and speckled surface variations.")
        .int("scale", "Scale", 16, 1, 128)
        .float("roughness", "Roughness", 0.5, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("bnw_spots_1", "BnW Spots 1", CATEGORY)
        .desc("Fine high-frequency speckle and rust pitting spot variation.")
        .int("scale", "Scale", 32, 1, 128)
        .float("roughness", "Roughness", 0.5, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("bnw_spots_2", "BnW Spots 2", CATEGORY)
        .desc("Medium clustered spot clumps with organic distribution.")
        .int("scale", "Scale", 16, 1, 128)
        .float("roughness", "Roughness", 0.5, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_3() -> NodeDefinition {
    node("bnw_spots_3", "BnW Spots 3", CATEGORY)
        .desc("Multi-scale spots with broad soft patches and fine micro-speckles.")
        .int("scale", "Scale", 8, 1, 128)
        .float("roughness", "Roughness", 0.5, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 256.0);
    let roughness = context.f("roughness").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let fbm = super::perlin::sample_perlin_fbm(u, v, scale, 4, 0.3 + 0.5 * roughness, 2.1, seed);
        // A steep threshold around the middle gives black and white spots
        let t = (fbm - 0.5) * 6.0 + 0.5;
        let val = t.clamp(0.0, 1.0);

        [val, 0.0, 0.0, 1.0]
    })])
}
