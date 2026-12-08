use super::CATEGORY;
use super::perlin::sample_perlin_fbm;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

/// How one grunge map builds its structure from tiling Perlin noise
#[derive(Clone, Copy)]
struct Recipe {
    octaves: usize,
    persistence: f32,
    /// Domain warp: how far low-frequency noise pushes the lookup
    warp: f32,
    /// 0 = blotches, 1 = thin ridges and veins
    ridge: f32,
    /// Whole-number frequency multipliers along u and v; (4, 1) gives vertical streaks and still tiles
    stretch: [f32; 2],
    /// Fine grain added on top
    speckle: f32,
}

const MAP_001: Recipe = Recipe { octaves: 4, persistence: 0.5, warp: 0.10, ridge: 0.3, stretch: [1.0, 1.0], speckle: 0.2 };

/// The signed structure of a map in about -0.5..0.5, before balance and contrast
fn structure(u: f32, v: f32, scale: f32, seed: u32, recipe: Recipe) -> f32 {
    let (u, v) = (u * recipe.stretch[0], v * recipe.stretch[1]);
    let (u, v) = if recipe.warp > 0.0 {
        let half = (scale * 0.5).max(1.0);
        (
            u + recipe.warp * (sample_perlin_fbm(u, v, half, 2, 0.5, 2.0, seed.wrapping_add(77)) - 0.5),
            v + recipe.warp * (sample_perlin_fbm(u, v, half, 2, 0.5, 2.0, seed.wrapping_add(151)) - 0.5),
        )
    } else {
        (u, v)
    };

    let mut s = sample_perlin_fbm(u, v, scale, recipe.octaves, recipe.persistence, 2.0, seed) - 0.5;
    if recipe.ridge > 0.0 {
        // Peaks where the noise crosses zero: thin connected veins instead of blobs
        let ridged = (0.04 - s.abs()) * 1.8;
        s += (ridged - s) * recipe.ridge;
    }
    if recipe.speckle > 0.0 {
        s += recipe.speckle * (sample_perlin_fbm(u, v, scale * 6.0, 2, 0.5, 2.0, seed.wrapping_add(303)) - 0.5);
    }
    s
}

/// Balance moves the black/white split, contrast widens it; the noise alone only spans a narrow grey band
pub(super) fn tone(structure: f32, balance: f32, contrast: f32) -> f32 {
    ((structure * 3.5 - (balance - 0.5) * 2.0) * contrast + 0.5).clamp(0.0, 1.0)
}

fn cook_map(ctx: &CookContext<'_>, recipe: Recipe) -> CookResult {
    let contrast = ctx.f("contrast").max(0.0);
    let balance = ctx.f("balance").clamp(0.0, 1.0);
    let scale = ctx.f("scale").clamp(1.0, 64.0);
    let seed = (ctx.i("seed").max(0) as u32).wrapping_add((ctx.f("disorder").clamp(0.0, 1.0) * 1000.0) as u32);
    let invert = ctx.b("invert");

    Ok(vec![Image::generate_uv(ctx.w, ctx.h, Kind::Gray, |u, v| {
        let value = tone(structure(u, v, scale, seed, recipe), balance, contrast);
        let value = if invert { 1.0 - value } else { value };
        [value, value, value, 1.0]
    })])
}

pub(crate) fn definition() -> NodeDefinition {
    node("grunge_map", "Grunge Map 001", CATEGORY)
        .desc("Organic weathering and dirt map blending multi-scale gradient noise and turbulence.")
        .float("contrast", "Contrast", 1.0, 0.0, 4.0)
        .float("balance", "Balance", 0.5, 0.0, 1.0)
        .float("scale", "Scale", 4.0, 1.0, 16.0)
        .float("disorder", "Disorder", 0.0, 0.0, 1.0)
        .boolean("invert", "Invert", false)
        .int("seed", "Random Seed", 0, 0, 10000)
        .gray_out()
        .cook(|ctx| cook_map(ctx, MAP_001))
}

macro_rules! grunge_map {
    ($def_fn:ident, $cook_fn:ident, $id:expr, $label:expr, $desc:expr, $scale:expr, $contrast:expr, $recipe:expr) => {
        pub(crate) fn $def_fn() -> NodeDefinition {
            node($id, $label, CATEGORY)
                .desc($desc)
                .float("contrast", "Contrast", $contrast, 0.0, 4.0)
                .float("balance", "Balance", 0.5, 0.0, 1.0)
                .float("scale", "Scale", $scale, 1.0, 32.0)
                .float("disorder", "Disorder", 0.0, 0.0, 1.0)
                .boolean("invert", "Invert", false)
                .int("seed", "Random Seed", 1234, 0, 100000)
                .gray_out()
                .cook($cook_fn)
        }

        fn $cook_fn(ctx: &CookContext<'_>) -> CookResult {
            cook_map(ctx, $recipe)
        }
    };
}

macro_rules! recipe {
    ($octaves:expr, $persistence:expr, $warp:expr, $ridge:expr, [$su:expr, $sv:expr], $speckle:expr) => {
        Recipe { octaves: $octaves, persistence: $persistence, warp: $warp, ridge: $ridge, stretch: [$su, $sv], speckle: $speckle }
    };
}

grunge_map!(
    def_002,
    cook_002,
    "grunge_map_002",
    "Grunge Map 002",
    "High-contrast blotchy plaster and micro-pores.",
    6.0,
    1.6,
    recipe!(5, 0.55, 0.05, 0.0, [1.0, 1.0], 0.25)
);
grunge_map!(
    def_003,
    cook_003,
    "grunge_map_003",
    "Grunge Map 003",
    "Fine dry dust and subtle chalky streaks.",
    8.0,
    1.2,
    recipe!(4, 0.5, 0.02, 0.2, [1.0, 3.0], 0.15)
);
grunge_map!(
    def_004,
    cook_004,
    "grunge_map_004",
    "Grunge Map 004",
    "Pitted eroded stone and cellular weathering.",
    5.0,
    1.6,
    recipe!(5, 0.6, 0.08, 1.0, [1.0, 1.0], 0.1)
);
grunge_map!(
    def_005,
    cook_005,
    "grunge_map_005",
    "Grunge Map 005",
    "Peeling paint layers and organic edge flecks.",
    4.0,
    2.0,
    recipe!(4, 0.5, 0.15, 0.5, [1.0, 1.0], 0.2)
);
grunge_map!(
    def_006,
    cook_006,
    "grunge_map_006",
    "Grunge Map 006",
    "Water stains and drying condensation marks.",
    3.0,
    1.8,
    recipe!(4, 0.5, 0.20, 0.8, [1.0, 1.0], 0.0)
);
grunge_map!(
    def_007,
    cook_007,
    "grunge_map_007",
    "Grunge Map 007",
    "Greasy oil smudges and fingerprint-like swirls.",
    3.0,
    1.4,
    recipe!(3, 0.5, 0.35, 0.3, [1.0, 1.0], 0.0)
);
grunge_map!(
    def_008,
    cook_008,
    "grunge_map_008",
    "Grunge Map 008",
    "Industrial metal rust pitting and corrosion.",
    8.0,
    2.2,
    recipe!(6, 0.65, 0.05, 0.0, [1.0, 1.0], 0.4)
);
pub(crate) fn def_009() -> NodeDefinition {
    node("grunge_map_009", "Grunge Map 009", CATEGORY)
        .desc("Cracked dried mud flakes and crevice dirt.")
        .float("contrast", "Contrast", 3.5, 0.0, 6.0)
        .float("balance", "Balance", 0.5, 0.0, 1.0)
        .float("scale", "Scale", 4.0, 1.0, 32.0)
        .float("disorder", "Disorder", 0.0, 0.0, 1.0)
        .boolean("invert", "Invert", false)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(cook_009)
}

/// Mostly white, with a few large dark patches whose edges are eaten into grain, fine dust over the
/// whole field and smeared horizontal streaks inside the dark areas
fn cook_009(ctx: &CookContext<'_>) -> CookResult {
    let contrast = ctx.f("contrast").max(0.0);
    let balance = ctx.f("balance").clamp(0.0, 1.0);
    let scale = ctx.f("scale").clamp(1.0, 64.0);
    let seed = (ctx.i("seed").max(0) as u32).wrapping_add((ctx.f("disorder").clamp(0.0, 1.0) * 1000.0) as u32);
    let invert = ctx.b("invert");

    Ok(vec![Image::generate_uv(ctx.w, ctx.h, Kind::Gray, |u, v| {
        let wu = u + 0.12 * (sample_perlin_fbm(u, v, scale, 2, 0.5, 2.0, seed.wrapping_add(5)) - 0.5);
        let wv = v + 0.12 * (sample_perlin_fbm(u, v, scale, 2, 0.5, 2.0, seed.wrapping_add(6)) - 0.5);

        // A few big patches
        let big = sample_perlin_fbm(wu, wv, (scale * 0.5).max(1.0), 3, 0.5, 2.0, seed) - 0.5;
        // Grain that roughens every edge
        let grit = sample_perlin_fbm(u, v, scale * 6.0, 5, 0.7, 2.0, seed.wrapping_add(11)) - 0.5;
        // Streaks smeared along u: whole-number v stretch keeps the tile
        let streak = sample_perlin_fbm(u, v * 6.0, scale * 1.5, 4, 0.6, 2.0, seed.wrapping_add(21)) - 0.5;
        // Dust stays fine whatever the scale, smeared a little along u so it never forms round clots
        let dust = sample_perlin_fbm(u, v * 3.0, (scale * 8.0).max(48.0), 3, 0.6, 2.0, seed.wrapping_add(31)) - 0.5;

        // Near and inside the patches the grain and streaks bite hardest
        let dark = (0.5 - big * 3.0).clamp(0.0, 1.0);
        let mut s = big + 0.07 + grit * (0.3 + 0.45 * dark) + streak * 0.5 * dark;
        // Black cores: connected, streaky and grainy, not separate blobs
        let core = ((-big - 0.04 + grit * 0.15 + streak * 0.06) / 0.07).clamp(0.0, 1.0);
        s -= core * (0.14 + 0.48 * (streak * 1.2 + grit * 0.7 + 0.5).clamp(0.0, 1.0));
        s -= (dust - 0.1).max(0.0) * 1.0;

        let value = tone(s, balance, contrast);
        let value = if invert { 1.0 - value } else { value };
        [value, value, value, 1.0]
    })])
}

grunge_map!(
    def_010,
    cook_010,
    "grunge_map_010",
    "Grunge Map 010",
    "Coarse asphalt, tarmac and concrete grit.",
    12.0,
    1.8,
    recipe!(3, 0.7, 0.0, 0.0, [1.0, 1.0], 0.5)
);
grunge_map!(
    def_011,
    cook_011,
    "grunge_map_011",
    "Grunge Map 011",
    "Delicate marble-like weathering veins.",
    3.0,
    3.0,
    recipe!(4, 0.5, 0.25, 1.0, [1.0, 1.0], 0.0)
);
grunge_map!(
    def_012,
    cook_012,
    "grunge_map_012",
    "Grunge Map 012",
    "Heavy wall moisture and mildew spots.",
    3.0,
    1.6,
    recipe!(5, 0.6, 0.12, 0.0, [1.0, 2.0], 0.1)
);
grunge_map!(
    def_013,
    cook_013,
    "grunge_map_013",
    "Grunge Map 013",
    "Floor scuff marks and mechanical abrasions.",
    6.0,
    2.0,
    recipe!(3, 0.5, 0.05, 0.6, [3.0, 1.0], 0.1)
);
grunge_map!(
    def_014,
    cook_014,
    "grunge_map_014",
    "Grunge Map 014",
    "Directional rain wash and wall runoff streaks.",
    5.0,
    2.0,
    recipe!(4, 0.55, 0.05, 0.2, [4.0, 1.0], 0.1)
);
grunge_map!(
    def_015,
    cook_015,
    "grunge_map_015",
    "Grunge Map 015",
    "Organic lichen and moss-like cluster patches.",
    8.0,
    2.5,
    recipe!(5, 0.6, 0.10, 0.0, [1.0, 1.0], 0.3)
);
