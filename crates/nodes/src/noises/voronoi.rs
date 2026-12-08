use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("cells", "Cells", CATEGORY)
        .desc("Cellular / Voronoi noise with distance metrics, cracks, and cell color modes.")
        .generator()
        .float("scale", "Scale", 8.0, 1.0, 64.0)
        .float("disorder", "Disorder", 1.0, 0.0, 1.0)
        .choice("mode", "Mode", &["Distance (F1)", "Second Distance (F2)", "Cracks (F2 - F1)", "Cell Color", "Manhattan (F1)"], 0)
        .gray_out()
        .cook(cook)
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("cells_1", "Cells 1", CATEGORY)
        .desc("A pattern scattered once per grid cell, rotated and darkened at random and combined with Max.")
        .generator()
        .int("scale", "Scale", 8, 1, 64)
        .choice("pattern", "Pattern", &["Disc", "Square", "Diamond", "Cone", "Dome"], 0)
        .float2("pattern_size", "Pattern Size", [1.0, 1.0], 0.0, 2.0)
        .float("pattern_scale", "Pattern Scale", 1.0, 0.0, 2.0)
        .float("luminance_random", "Luminance Random", 0.0, 0.0, 1.0)
        .angle("angle", "Angle", 0.0)
        .float("angle_random", "Angle Random", 0.0, 0.0, 1.0)
        .common(common::FULL)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook_pattern_cells))
}

fn cook_pattern_cells(context: &CookContext<'_>) -> CookResult {
    let period = context.i("scale").clamp(1, 64) as i64;
    let pattern = context.i("pattern").clamp(0, 4);
    let size = context.v2("pattern_size");
    let half = [
        (size[0].clamp(0.0, 2.0) * context.f("pattern_scale").clamp(0.0, 2.0) * 0.5).max(1e-3),
        (size[1].clamp(0.0, 2.0) * context.f("pattern_scale").clamp(0.0, 2.0) * 0.5).max(1e-3),
    ];
    let luminance_random = context.f("luminance_random").clamp(0.0, 1.0);
    let angle = context.f("angle") * std::f32::consts::TAU;
    let angle_random = context.f("angle_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let (x, y) = (u * period as f32, v * period as f32);
        let (cell_x, cell_y) = (x.floor() as i64, y.floor() as i64);
        let mut value = 0.0f32;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy) = (cell_x + dx, cell_y + dy);
                let (wx, wy) = (cx.rem_euclid(period), cy.rem_euclid(period));
                let turns = angle + (common::cell_value(wx, wy, seed ^ 0x1111) - 0.5) * 2.0 * angle_random * std::f32::consts::TAU;
                let (sin, cos) = turns.sin_cos();
                // Position in the cell's own frame, in units of half the pattern size
                let (px, py) = (x - (cx as f32 + 0.5), y - (cy as f32 + 0.5));
                let (lx, ly) = ((px * cos + py * sin) / half[0], (-px * sin + py * cos) / half[1]);
                let shade = match pattern {
                    0 => f32::from(lx * lx + ly * ly <= 1.0),
                    1 => f32::from(lx.abs() <= 1.0 && ly.abs() <= 1.0),
                    2 => f32::from(lx.abs() + ly.abs() <= 1.0),
                    3 => (1.0 - (lx * lx + ly * ly).sqrt()).max(0.0),
                    _ => (1.0 - lx * lx - ly * ly).max(0.0).sqrt(),
                };
                let level = 1.0 - luminance_random * common::cell_value(wx, wy, seed ^ 0x2222);
                value = value.max(shade * level);
            }
        }
        [value.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("cells_2", "Cells 2", CATEGORY)
        .desc("Voronoi F2 - F1 cell boundary ridges and crack network.")
        .generator()
        .int("scale", "Scale", 8, 1, 64)
        .common(common::FULL)
        .gray_out()
        .cook(|ctx| common::apply(ctx, |ctx| cook_fixed_mode(ctx, 2)))
}

pub(crate) fn definition_3() -> NodeDefinition {
    node("cells_3", "Cells 3", CATEGORY)
        .desc("Voronoi F2 second closest distance rounded pebble shapes.")
        .generator()
        .int("scale", "Scale", 8, 1, 64)
        .common(common::FULL)
        .gray_out()
        .cook(|ctx| common::apply(ctx, |ctx| cook_fixed_mode(ctx, 1)))
}

pub(crate) fn definition_4() -> NodeDefinition {
    node("cells_4", "Cells 4", CATEGORY)
        .desc("Voronoi cells with a flat value each: random, pseudorandom or read from an input image.")
        .gray_in("input", "Input")
        .int("scale", "Scale", 8, 1, 64)
        .choice("color_source", "Color Source", &["Random", "Pseudorandom", "Image input"], 0)
        .int("pseudorandom_seed", "Pseudorandom Seed", 0, 0, 100000)
        .common(common::SPEED_ONLY)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook_flat_cells))
}

fn cook_flat_cells(context: &CookContext<'_>) -> CookResult {
    let period = context.i("scale").clamp(1, 64);
    let source = context.i("color_source").clamp(0, 2);
    let seed = context.i("seed").max(0) as u32;
    let color_seed = if source == 1 { context.i("pseudorandom_seed").max(0) as u32 } else { seed };
    let input = if source == 2 { context.input(0) } else { None };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let (x, y) = (u * period as f32, v * period as f32);
        let (gx, gy) = (x.floor() as i32, y.floor() as i32);
        let mut best = (f32::MAX, 0.0f32, 0.0f32, 0u32);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy) = ((gx + dx).rem_euclid(period) as u32, (gy + dy).rem_euclid(period) as u32);
                let h1 = crate::random::hash(cx.wrapping_mul(0x85eb_ca6b) ^ cy ^ seed);
                let h2 = crate::random::hash(cy.wrapping_mul(0xc2b2_ae35) ^ cx ^ seed);
                let fx = (gx + dx) as f32 + h1 as f32 / 4_294_967_295.0;
                let fy = (gy + dy) as f32 + h2 as f32 / 4_294_967_295.0;
                let d = (x - fx) * (x - fx) + (y - fy) * (y - fy);
                if d < best.0 {
                    best = (d, fx, fy, cx.wrapping_mul(0x9e37_79b9) ^ cy.wrapping_mul(0x85eb_ca6b));
                }
            }
        }
        let value = match input {
            Some(image) => image.sample_gray(best.1 / period as f32, best.2 / period as f32, true),
            None => crate::random::hash(best.3 ^ color_seed.wrapping_mul(0x27d4_eb2d)) as f32 / 4_294_967_295.0,
        };
        [value.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_fixed_mode(context: &CookContext<'_>, mode: i32) -> CookResult {
    let scale = context.f("scale").clamp(1.0, 64.0);
    cook_internal(context, scale, 1.0, mode)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let scale = context.f("scale").clamp(1.0, 64.0);
    let disorder = context.f("disorder").clamp(0.0, 1.0);
    let mode = context.i("mode");
    cook_internal(context, scale, disorder, mode)
}

fn cook_internal(context: &CookContext<'_>, scale: f32, disorder: f32, mode: i32) -> CookResult {
    let period = scale.round().max(1.0) as i32;

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let u_scaled = u * period as f32;
        let v_scaled = v * period as f32;

        let gx = u_scaled.floor() as i32;
        let gy = v_scaled.floor() as i32;

        let fx = u_scaled - gx as f32;
        let fy = v_scaled - gy as f32;

        let mut min_d1 = f32::MAX;
        let mut min_d2 = f32::MAX;
        let mut min_manhattan_d1 = f32::MAX;
        let mut closest_cell_hash = 0u32;

        for dy in -1..=1 {
            for dx in -1..=1 {
                let cx = (gx + dx).rem_euclid(period) as u32;
                let cy = (gy + dy).rem_euclid(period) as u32;

                let h1 = crate::random::hash(cx.wrapping_mul(0x85eb_ca6b) ^ cy);
                let h2 = crate::random::hash(cy.wrapping_mul(0xc2b2_ae35) ^ cx);

                let jx = 0.5 + disorder * ((h1 as f32 / 4_294_967_295.0) - 0.5);
                let jy = 0.5 + disorder * ((h2 as f32 / 4_294_967_295.0) - 0.5);

                let px = dx as f32 + jx - fx;
                let py = dy as f32 + jy - fy;

                let dist_sq = px * px + py * py;
                let dist = dist_sq.sqrt();
                let manhattan = px.abs() + py.abs();

                if dist < min_d1 {
                    min_d2 = min_d1;
                    min_d1 = dist;
                    closest_cell_hash = h1 ^ h2;
                } else if dist < min_d2 {
                    min_d2 = dist;
                }

                if manhattan < min_manhattan_d1 {
                    min_manhattan_d1 = manhattan;
                }
            }
        }

        let val = match mode {
            0 => min_d1,
            1 => min_d2,
            2 => (min_d2 - min_d1) * 2.0,
            3 => crate::random::hash(closest_cell_hash) as f32 / 4_294_967_295.0,
            4 => min_manhattan_d1,
            _ => min_d1,
        };

        [val.clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })])
}
