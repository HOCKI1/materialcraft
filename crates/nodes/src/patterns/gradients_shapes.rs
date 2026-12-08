use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn starburst_definition() -> NodeDefinition {
    node("starburst", "Starburst", CATEGORY)
        .desc("Radiating tapered branches around the centre with blur, random rotation and random branch sizes.")
        .int("branches", "Branches", 12, 3, 512)
        .float("blur_amount", "Blur Amount", 0.0, 0.0, 32.0)
        .float("randomness", "Randomness", 0.0, 0.0, 1.0)
        .float("size_min", "Size Min", 0.5, 0.0, 1.0)
        .float("size_max", "Size Max", 1.0, 0.0, 2.0)
        .float("size_variation", "Size Variation", 0.0, 0.0, 1.0)
        .int("tiling", "Tiling", 1, 1, 16)
        .float("beam_width", "Beam Width", 0.5, 0.05, 1.0)
        .gray_out()
        .cook(cook_starburst)
}

pub(crate) fn height_extrude_definition() -> NodeDefinition {
    node("height_extrude", "Height Extrude", CATEGORY)
        .desc("Extrudes and expands input shape boundaries proportional to a height ramp.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("distance", "Extrude Distance", 0.1, 0.0, 1.0)
        .angle("direction", "Direction", 0.0)
        .gray_out()
        .cook(cook_height_extrude)
}

pub(crate) fn shape_extrude_definition() -> NodeDefinition {
    node("shape_extrude", "Shape Extrude", CATEGORY)
        .desc("Extrudes 2D shapes into 3D isometric/directional depth bevels.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("depth", "Depth", 0.2, 0.0, 1.0)
        .angle("angle", "Light/Extrude Angle", 0.25)
        .gray_out()
        .cook(cook_shape_extrude)
}

pub(crate) fn shape_mapper_definition() -> NodeDefinition {
    node("shape_mapper", "Shape Mapper", CATEGORY)
        .desc("Transforms input pattern coordinates along polar, spiral, or custom path mappings.")
        .color_in("input", "Pattern")
        .primary_input("input")
        .choice("mapping", "Mapping Mode", &["Polar (Circle)", "Spiral", "Kaleidoscope"], 0)
        .int("repeats", "Repeats", 4, 1, 32)
        .color_out()
        .cook(cook_shape_mapper)
}

fn cook_starburst(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let branches = context.i("branches").clamp(3, 512);
    let blur = context.f("blur_amount").clamp(0.0, 32.0) / 32.0;
    let randomness = context.f("randomness").clamp(0.0, 1.0);
    let size_min = context.f("size_min").clamp(0.0, 1.0);
    let size_max = context.f("size_max").clamp(0.0, 2.0);
    let variation = context.f("size_variation").clamp(0.0, 1.0);
    let width = context.f("beam_width").clamp(0.01, 1.0);
    let tiling = context.i("tiling").clamp(1, 16) as f32;
    let seed = context.seed;
    let step = 2.0 * PI / branches as f32;

    let rand = |k: i32, salt: u32| -> f32 {
        let h0 = (k as u32).wrapping_mul(0x85eb_ca6b) ^ salt.wrapping_mul(0xc2b2_ae35) ^ seed.wrapping_mul(0x27d4_eb2d);
        crate::random::hash(h0) as f32 / 4_294_967_295.0
    };

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = (u * tiling).rem_euclid(1.0) - 0.5;
        let y = (v * tiling).rem_euclid(1.0) - 0.5;
        let dist = (x * x + y * y).sqrt();
        let theta = y.atan2(x);
        let nearest = (theta / step).round() as i32;
        let mut best = 0.0f32;
        for k in (nearest - 1)..=(nearest + 1) {
            let jitter = (rand(k, 1) - 0.5) * randomness * step;
            let size = (size_max * (1.0 - variation * rand(k, 2) * (1.0 - size_min))).max(0.0) * 0.5;
            if size <= 1e-5 || dist >= size {
                continue;
            }
            let mut dth = theta - (k as f32 * step + jitter);
            dth = (dth + PI).rem_euclid(2.0 * PI) - PI;
            let along = dist / size;
            // Perpendicular distance to the branch axis relative to its tapering half width.
            let half_w = (width * step * 0.5 * dist.max(1e-4) * (1.0 - along) + 1e-4).max(1e-4);
            let perp = (dth.abs().sin() * dist).abs();
            let soft = (blur * 0.25 * dist.max(0.02)).max(1e-4);
            let cover = ((half_w - perp) / soft + 0.5).clamp(0.0, 1.0);
            let val = cover * (1.0 - along);
            best = best.max(val);
        }
        [best.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_height_extrude(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let dist = context.f("distance").clamp(0.0, 1.0);
    let angle = context.f("direction") * PI;
    let (w, h) = (context.w, context.h);
    let tiling = context.tiling_axes();

    let dx = angle.cos() * dist * 0.1;
    let dy = angle.sin() * dist * 0.1;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let mut max_val = 0.0f32;
        for step in 0..8 {
            let t = step as f32 / 7.0;
            let s = input.sample_axes(u - dx * t, v - dy * t, tiling)[0];
            max_val = max_val.max(s * (1.0 - t * 0.3));
        }
        [max_val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_shape_extrude(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let depth = context.f("depth").clamp(0.0, 1.0);
    let angle = context.f("angle") * PI;
    let (w, h) = (context.w, context.h);
    let tiling = context.tiling_axes();

    let dx = angle.cos() * depth * 0.05;
    let dy = angle.sin() * depth * 0.05;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let top = input.sample_axes(u, v, tiling)[0];
        let mut shadow = 0.0f32;
        for step in 1..=6 {
            let t = step as f32 / 6.0;
            let s = input.sample_axes(u - dx * t, v - dy * t, tiling)[0];
            shadow = shadow.max(s * (1.0 - t * 0.5));
        }
        let val = top.max(shadow * 0.6);
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_shape_mapper(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [1.0; 4]);
    let mode = context.i("mapping");
    let repeats = context.i("repeats").clamp(1, 32) as f32;

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let x = u - 0.5;
        let y = -(v - 0.5);

        let r = (x * x + y * y).sqrt() * 2.0;
        let theta = y.atan2(x);

        let (map_u, map_v) = match mode {
            // Spiral
            1 => {
                let su = (theta / (2.0 * PI)).rem_euclid(1.0);
                let sv = (r + su * 0.5).rem_euclid(1.0);
                (su * repeats, sv)
            }
            // Kaleidoscope
            2 => {
                let sector = (2.0 * PI) / repeats;
                let folded = (theta.rem_euclid(sector) - sector * 0.5).abs();
                let su = (folded / (sector * 0.5)).clamp(0.0, 1.0);
                (su, r.min(1.0))
            }
            // Polar (Circle)
            _ => {
                let su = ((theta / (2.0 * PI)) * repeats).rem_euclid(1.0);
                (su, r.min(1.0))
            }
        };

        input.sample_axes(map_u.rem_euclid(1.0), map_v.clamp(0.0, 1.0), [true, false])
    })])
}
