use super::CATEGORY;
use super::common;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("creased", "Creased", CATEGORY)
        .desc("Creased and crumpled paper-like folds and ridges based on multi-frequency Voronoi distance transforms.")
        .int("scale", "Scale", 3, 1, 8)
        .float("warp_intensity", "Warp Intensity", 16.0, 0.0, 128.0)
        .float("disorder", "Disorder", 0.0, 0.0, 100.0)
        .boolean("non_square", "Non-Square Expansion", false)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply_non_square(ctx, cook))
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 64.0);
    let relief = 1.0;
    let warp = context.f("warp_intensity").clamp(0.0, 128.0) / 128.0;
    // Disorder moves the creases to a different arrangement
    let seed = (context.i("seed").max(0) as u32).wrapping_add((context.f("disorder").clamp(0.0, 100.0) * 100.0) as u32);

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let (u, v) = common::warp(u, v, warp * 0.5, seed);
        let mut sum = 0.0f32;
        let mut cur_scale = scale;
        let mut weight = 0.5f32;

        for octave in 0..3 {
            let x = u * cur_scale;
            let y = v * cur_scale;
            let ix = x.floor() as i64;
            let iy = y.floor() as i64;

            let mut d1 = f32::MAX;
            let mut d2 = f32::MAX;

            for dy in -1..=1 {
                for dx in -1..=1 {
                    let cx = ix + dx;
                    let cy = iy + dy;
                    let h0 = (cx as u32).wrapping_mul(0x85eb_ca6b) ^ (cy as u32).wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_add(octave * 101);
                    let h1 = crate::random::hash(h0);
                    let h2 = crate::random::hash(h1);

                    let fx = cx as f32 + (h1 as f32 / 4_294_967_295.0);
                    let fy = cy as f32 + (h2 as f32 / 4_294_967_295.0);

                    let dist = ((x - fx) * (x - fx) + (y - fy) * (y - fy)).sqrt();
                    if dist < d1 {
                        d2 = d1;
                        d1 = dist;
                    } else if dist < d2 {
                        d2 = dist;
                    }
                }
            }

            // Inverted sharp crease along Voronoi cell boundaries
            let edge = (1.0 - (d2 - d1) * 2.0).clamp(0.0, 1.0);
            sum += edge * weight;

            cur_scale *= 2.0;
            weight *= 0.5;
        }

        let val = (sum * relief).clamp(0.0, 1.0);
        [val, 0.0, 0.0, 1.0]
    })])
}
