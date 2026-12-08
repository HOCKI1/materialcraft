use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::TAU;

pub(crate) fn definition() -> NodeDefinition {
    node("blue_noise_fast", "Blue Noise Fast", CATEGORY)
        .desc("High-frequency blue noise: white noise with its low frequencies removed. Rotation turns the filter.")
        .float("rotation", "Rotation", 1.0, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w.max(1), context.h.max(1));
    let angle = context.f("rotation").clamp(0.0, 1.0) * TAU;
    let seed = context.seed;
    let (sin, cos) = angle.sin_cos();

    let white = |x: i64, y: i64| -> f32 {
        let (px, py) = (x.rem_euclid(w as i64) as u32, y.rem_euclid(h as i64) as u32);
        crate::random::hash(px.wrapping_mul(0xcc9e_2d51) ^ py.wrapping_mul(0x1b87_3593) ^ seed) as f32 / 4_294_967_295.0
    };
    // White noise sampled between pixels, so that a rotated filter still averages smoothly
    let smooth = |x: f32, y: f32| -> f32 {
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let top = white(x0, y0) * (1.0 - fx) + white(x0 + 1, y0) * fx;
        let bottom = white(x0, y0 + 1) * (1.0 - fx) + white(x0 + 1, y0 + 1) * fx;
        top * (1.0 - fy) + bottom * fy
    };

    Ok(vec![Image::generate(w, h, Kind::Gray, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let mut blur = 0.0;
        for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            blur += smooth(fx + dx * cos - dy * sin, fy + dx * sin + dy * cos);
        }
        let value = (white(x as i64, y as i64) - blur * 0.25) * 1.5 + 0.5;
        [value.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
