use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("brick", "Brick", CATEGORY)
        .desc("Procedural brick and tile generator with customizable rows, bevel width, mortaring gaps, row offsets, and random luminance variation.")
        .int("x_amount", "X Amount", 4, 1, 64)
        .int("y_amount", "Y Amount", 8, 1, 64)
        .float("gap_x", "Gap X", 0.05, 0.0, 0.5)
        .float("gap_y", "Gap Y", 0.05, 0.0, 0.5)
        .float("bevel", "Bevel", 0.1, 0.0, 0.5)
        .float("offset", "Row Offset", 0.5, 0.0, 1.0)
        .float("luminance_random", "Luminance Random", 0.3, 0.0, 1.0)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .named_gray_out("mask", "Mortar Mask")
        .cook(cook)
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("brick_1", "Brick 1", CATEGORY)
        .desc("Simple brick pattern with running-bond rows, edge smoothing and interstice width.")
        .int("tiling", "Tiling", 4, 1, 16)
        .float("edge_smoothness", "Edge Smoothness", 0.3, 0.0, 1.0)
        .float("interstice_width", "Interstice Width", 0.1, 0.0, 1.0)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(|ctx| cook_simple(ctx, false))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("brick_2", "Brick 2", CATEGORY)
        .desc("Brick pattern with a random grey level per brick, edge smoothing and interstice width.")
        .int("tiling", "Tiling", 4, 1, 16)
        .float("edge_smoothness", "Edge Smoothness", 0.3, 0.0, 1.0)
        .float("interstice_width", "Interstice Width", 0.1, 0.0, 1.0)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(|ctx| cook_simple(ctx, true))
}

fn cook_simple(context: &CookContext<'_>, random_levels: bool) -> CookResult {
    let smooth = context.f("edge_smoothness").clamp(0.0, 1.0) * 0.5;
    let gap = context.f("interstice_width").clamp(0.0, 1.0) * 0.5;
    let seed = context.seed;
    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;
        // Bricks are twice as wide as tall.
        let (cu, cv) = super::legacy::tile_coords(context, u, v, 1.0);
        let rows = cv * 2.0;
        let row = rows.floor();
        let lv = rows - row;
        let su = cu - 0.5 * row.rem_euclid(2.0);
        let col = su.floor();
        let lu = su - col;
        let dx = (lu - 0.5).abs();
        let dy = (lv - 0.5).abs();
        let half_w = 0.5 - gap * 0.5;
        let half_h = 0.5 - gap * 0.5;
        if dx > half_w || dy > half_h {
            return [0.0; 4];
        }
        let bx = if smooth > 1e-4 { ((half_w - dx) / smooth).clamp(0.0, 1.0) } else { 1.0 };
        let by = if smooth > 1e-4 { ((half_h - dy) / smooth).clamp(0.0, 1.0) } else { 1.0 };
        let profile = (bx.min(by) * PI * 0.5).sin();
        let level = if random_levels {
            let h0 = (col as i64 as u32).wrapping_mul(0x85eb_ca6b) ^ (row as i64 as u32).wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_mul(0x27d4_eb2d);
            0.6 + 0.4 * (crate::random::hash(h0) as f32 / 4_294_967_295.0)
        } else {
            1.0
        };
        [(profile * level).clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })])
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let x_count = context.i("x_amount").max(1);
    let y_count = context.i("y_amount").max(1);
    let gap_x = context.f("gap_x").clamp(0.0, 0.49);
    let gap_y = context.f("gap_y").clamp(0.0, 0.49);
    let bevel = context.f("bevel").clamp(0.001, 0.5);
    let offset = context.f("offset");
    let lum_rand = context.f("luminance_random").clamp(0.0, 1.0);
    let seed = context.i("seed").max(0) as u32;

    let n_x = x_count as f32;
    let n_y = y_count as f32;
    let inv_nx = 1.0 / n_x;
    let _inv_ny = 1.0 / n_y;

    let mut height_data = vec![0.0f32; (w * h) as usize];
    let mut mask_data = vec![0.0f32; (w * h) as usize];

    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let cy = (v * n_y).floor() as i64;
        let v_cell = (v * n_y).fract();

        let row_offset = (cy.rem_euclid(2)) as f32 * offset;

        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let u_shifted = u - row_offset * inv_nx;
            let cx = (u_shifted * n_x).floor() as i64;
            let u_cell = (u_shifted * n_x).rem_euclid(1.0);

            let idx = (y * w + x) as usize;

            let h0 = (cx as u32).wrapping_mul(0x85eb_ca6b) ^ (cy as u32).wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_mul(0x27d4_eb2d);
            let h1 = crate::random::hash(h0);
            let r_lum = h1 as f32 / 4_294_967_295.0;

            // Distance from brick center [-0.5, 0.5]
            let dx = (u_cell - 0.5).abs();
            let dy = (v_cell - 0.5).abs();

            let half_w = 0.5 - gap_x * 0.5;
            let half_h = 0.5 - gap_y * 0.5;

            if dx > half_w || dy > half_h {
                // In mortar
                height_data[idx] = 0.0;
                mask_data[idx] = 1.0;
            } else {
                let bx = ((half_w - dx) / bevel).clamp(0.0, 1.0);
                let by = ((half_h - dy) / bevel).clamp(0.0, 1.0);
                let shape = bx.min(by);

                // Smooth cosine bevel profile
                let profile = (shape * PI * 0.5).sin();
                let lum = 1.0 - r_lum * lum_rand;

                height_data[idx] = (profile * lum).clamp(0.0, 1.0);
                mask_data[idx] = 0.0;
            }
        }
    }

    let limits = craft_texture::Limits::default();
    Ok(vec![
        Image::from_data(w, h, Kind::Gray, height_data, &limits).map_err(|e| e.to_string())?,
        Image::from_data(w, h, Kind::Gray, mask_data, &limits).map_err(|e| e.to_string())?,
    ])
}
