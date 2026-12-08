use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::TAU;

pub const DIRECTION_OPTIONS: &[&str] = &["1 Direction", "2 Directions", "4 Directions"];
pub const MODES: &[&str] = &["Average", "Max", "Min", "Chain"];

pub(crate) fn definition() -> NodeDefinition {
    node("multi_directional_warp", "Multi Directional Warp Grayscale", CATEGORY)
        .desc("Warps an image along 1, 2 or 4 directions at once, driven by an intensity map, and combines the results.")
        .gray_in("input", "Input")
        .primary_input("input")
        .gray_in("warp", "Intensity Input")
        .choice("directions", "Directions", DIRECTION_OPTIONS, 2)
        .choice("mode", "Mode", MODES, 0)
        .float("warp_angle", "Warp Angle", 0.0, 0.0, 1.0)
        .float("intensity", "Intensity", 10.0, 0.0, 20.0)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    Ok(vec![warp_image(context, &input)])
}

/// Shared by the grayscale and colour variants: input 1 is the intensity map.
pub(super) fn warp_image(context: &CookContext<'_>, input: &Image) -> Image {
    let intensity_map = context.sized(1);
    let num_dirs = match context.i("directions") {
        0 => 1,
        1 => 2,
        _ => 4,
    };
    let mode = context.i("mode");
    let base_angle = context.f("warp_angle") * TAU;
    let scale = context.w.min(context.h) as f32 / 256.0;
    let intensity = (context.f("intensity") * scale).max(0.0);
    let tiling = context.tiling_axes();
    let (w, h) = (context.w, context.h);
    let (inv_w, inv_h) = (1.0 / w as f32, 1.0 / h as f32);
    let channels = input.channels().clamp(1, 4);
    // Directions are spread over a half turn for 2, a full turn for 4.
    let step = match num_dirs {
        1 => 0.0,
        2 => TAU / 2.0,
        _ => TAU / 4.0,
    };

    Image::generate(w, h, input.kind(), |x, y| {
        let (u0, v0) = ((x as f32 + 0.5) * inv_w, (y as f32 + 0.5) * inv_h);
        let strength = intensity_map.as_ref().map_or(1.0, |m| m.get_gray(x as i64, y as i64, tiling[0] && tiling[1]));
        let dist = strength * intensity;
        if dist <= 1e-4 {
            return input.sample_axes(u0, v0, tiling);
        }

        if mode == 3 {
            // Chain: each direction displaces the sampling position from where the last ended.
            let (mut u, mut v) = (u0, v0);
            for d in 0..num_dirs {
                let angle = base_angle + d as f32 * step;
                u += angle.cos() * dist * inv_w;
                v += angle.sin() * dist * inv_h;
            }
            return input.sample_axes(u, v, tiling);
        }

        let mut accum = [0.0f32; 4];
        let mut min_val = [f32::MAX; 4];
        let mut max_val = [f32::MIN; 4];
        for d in 0..num_dirs {
            let angle = base_angle + d as f32 * step;
            let s = input.sample_axes(u0 + angle.cos() * dist * inv_w, v0 + angle.sin() * dist * inv_h, tiling);
            for c in 0..channels {
                accum[c] += s[c];
                min_val[c] = min_val[c].min(s[c]);
                max_val[c] = max_val[c].max(s[c]);
            }
        }
        let mut res = [0.0f32; 4];
        for c in 0..channels {
            res[c] = match mode {
                1 => max_val[c],
                2 => min_val[c],
                _ => accum[c] / num_dirs as f32,
            };
        }
        if channels == 1 { [res[0], 0.0, 0.0, 1.0] } else { res }
    })
}
