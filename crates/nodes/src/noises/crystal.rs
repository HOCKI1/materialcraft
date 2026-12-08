use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("crystal", "Crystal", CATEGORY)
        .desc("Faceted crystalline cellular noise generator based on 3D distance field intersections.")
        .int("scale", "Scale", 8, 1, 256)
        .common(common::DISORDER_ONLY)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("crystal_1", "Crystal 1", CATEGORY)
        .desc("Faceted crystalline geometric crystal planes.")
        .int("scale", "Scale", 8, 1, 256)
        .common(common::DISORDER_ONLY)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("crystal_2", "Crystal 2", CATEGORY)
        .desc("Needle and clustered quartz crystalline shards.")
        .int("scale", "Scale", 4, 1, 16)
        .common(common::DISORDER_ONLY)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook_crystal_2))
}

/// Flat angular facets, each tilted along its own direction, with sharp creases between them
fn cook_crystal_2(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = (context.f("scale").clamp(1.0, 16.0) * 2.0).round();
    let seed = context.i("seed").max(0) as u32;
    let period = scale as i64;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = u * scale;
        let y = v * scale;
        let ix = x.floor() as i64;
        let iy = y.floor() as i64;

        let (mut d1, mut d2) = (f32::MAX, f32::MAX);
        let mut facet = [0.0f32; 3];
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy) = ((ix + dx).rem_euclid(period) as u32, (iy + dy).rem_euclid(period) as u32);
                let h0 = cx.wrapping_mul(0x85eb_ca6b) ^ cy.wrapping_mul(0xc2b2_ae35) ^ seed;
                let (h1, h2, h3) = (crate::random::hash(h0), crate::random::hash(h0 ^ 0x1234_5678), crate::random::hash(h0 ^ 0x9e37_79b9));
                let to_unit = |h: u32| h as f32 / 4_294_967_295.0;
                let (fx, fy) = ((ix + dx) as f32 + to_unit(h1), (iy + dy) as f32 + to_unit(h2));
                // Chebyshev-style distance gives straight, angular cell borders
                let dist = (x - fx).abs().max((y - fy).abs()) + 0.35 * ((x - fx).abs() + (y - fy).abs());
                if dist < d1 {
                    d2 = d1;
                    d1 = dist;
                    let a = to_unit(h3) * std::f32::consts::TAU;
                    let tilt = ((x - fx) * a.cos() + (y - fy) * a.sin()) * 0.35 + 0.5;
                    facet = [to_unit(h3 ^ 0x55aa_55aa), tilt, 0.0];
                } else if dist < d2 {
                    d2 = dist;
                }
            }
        }
        let crease = ((d2 - d1) * 4.0).clamp(0.0, 1.0);
        let val = (facet[0] * 0.5 + facet[1].clamp(0.0, 1.0) * 0.5) * (0.6 + 0.4 * crease);
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let scale = context.f("scale").clamp(1.0, 256.0);
    let roughness = 0.5;
    let seed = context.i("seed").max(0) as u32;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = u * scale;
        let y = v * scale;

        let ix = x.floor() as i64;
        let iy = y.floor() as i64;

        let mut d1 = f32::MAX;
        let mut d2 = f32::MAX;
        let mut f_val = 0.0f32;

        for dy in -1..=1 {
            for dx in -1..=1 {
                let cx = ix + dx;
                let cy = iy + dy;

                let h0 = (cx as u32).wrapping_mul(0x85eb_ca6b) ^ (cy as u32).wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_mul(0x27d4_eb2d);
                let h1 = crate::random::hash(h0);
                let h2 = crate::random::hash(h1);
                let h3 = crate::random::hash(h2);

                let fx = cx as f32 + (h1 as f32 / 4_294_967_295.0);
                let fy = cy as f32 + (h2 as f32 / 4_294_967_295.0);
                let fz = h3 as f32 / 4_294_967_295.0;

                let dist = ((x - fx) * (x - fx) + (y - fy) * (y - fy)).sqrt();

                if dist < d1 {
                    d2 = d1;
                    d1 = dist;
                    f_val = fz;
                } else if dist < d2 {
                    d2 = dist;
                }
            }
        }

        // Crystal facet height is a mix of cell height and slope to edge
        let edge_slope = (d2 - d1).clamp(0.0, 1.0);
        let val = (edge_slope * (1.0 - roughness * 0.5) + f_val * (roughness * 0.5)).clamp(0.0, 1.0);

        [val, 0.0, 0.0, 1.0]
    })])
}
