use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;
use std::f32::consts::TAU;

const TRAIL_SAMPLES: usize = 16;

pub(crate) fn definition() -> NodeDefinition {
    node("non_uniform_directional_warp", "Non Uniform Directional Warp", CATEGORY)
        .desc("Directional warp whose distance and direction vary per pixel, with optional trails behind the displacement.")
        .any_in("input", "Input")
        .primary_input("input")
        .gray_in("intensity_map", "Intensity Input")
        .gray_in("angle_map", "Warp Angle Input")
        .float("intensity", "Intensity", 10.0, 0.0, 20.0)
        .float("warp_angle", "Warp Angle", 0.0, 0.0, 1.0)
        .float("angle_input_multiplier", "Warp Angle Input Multiplier", 1.0, 0.0, 1.0)
        .choice("trail_mode", "Trail Mode", &["Min", "Max", "Average"], 2)
        .float("trail_length", "Trail Length", 0.0, 0.0, 1.0)
        .float("trail_fade", "Trail Fade", 0.0, 0.0, 1.0)
        .float("trail_curve", "Trail Curve", 0.0, -1.0, 1.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    let intensity_map = context.sized(1);
    let angle_map = context.sized(2);
    let base_angle = context.f("warp_angle") * TAU;
    let angle_mul = context.f("angle_input_multiplier").clamp(0.0, 1.0);
    let trail_mode = context.i("trail_mode");
    let trail_length = context.f("trail_length").clamp(0.0, 1.0);
    let trail_fade = context.f("trail_fade").clamp(0.0, 1.0);
    let exponent = 4.0f32.powf(context.f("trail_curve").clamp(-1.0, 1.0));
    let tiling = context.tiling_axes();
    let tile = tiling[0] && tiling[1];
    let (w, h) = (context.w, context.h);
    let (inv_w, inv_h) = (1.0 / w as f32, 1.0 / h as f32);
    let intensity = context.f("intensity").max(0.0) * (w.min(h) as f32 / 256.0);
    let kind = input.kind();
    let channels = input.channels().clamp(1, 4);

    Ok(vec![craft_texture::Image::generate(w, h, kind, |x, y| {
        let (xi, yi) = (x as i64, y as i64);
        let strength = intensity_map.as_ref().map_or(1.0, |m| m.get_gray(xi, yi, tile).clamp(0.0, 1.0));
        let angle = base_angle + angle_map.as_ref().map_or(0.0, |m| m.get_gray(xi, yi, tile)) * angle_mul * TAU;
        let (sin_a, cos_a) = angle.sin_cos();
        let disp = strength * intensity;
        let (u0, v0) = ((x as f32 + 0.5) * inv_w, (y as f32 + 0.5) * inv_h);
        let at = |extra: f32| input.sample_axes(u0 - cos_a * (disp + extra) * inv_w, v0 - sin_a * (disp + extra) * inv_h, tiling);

        if trail_length <= 0.0 || disp <= 1e-4 {
            return at(0.0);
        }

        let length = disp * trail_length * 8.0;
        let mut accum = [0.0f32; 4];
        let mut best = if trail_mode == 0 { [f32::MAX; 4] } else { [f32::MIN; 4] };
        let mut weight_sum = 0.0;
        for i in 0..TRAIL_SAMPLES {
            let t = i as f32 / (TRAIL_SAMPLES - 1) as f32;
            let weight = 1.0 - trail_fade * t.powf(exponent);
            let s = at(t * length);
            weight_sum += weight;
            for c in 0..channels {
                accum[c] += s[c] * weight;
                match trail_mode {
                    0 => best[c] = best[c].min(1.0 - (1.0 - s[c]) * weight),
                    1 => best[c] = best[c].max(s[c] * weight),
                    _ => {}
                }
            }
        }
        let mut res = [0.0f32; 4];
        for c in 0..channels {
            res[c] = if trail_mode == 2 { accum[c] / weight_sum.max(1e-6) } else { best[c] };
        }
        if channels == 1 { [res[0], 0.0, 0.0, 1.0] } else { res }
    })])
}
