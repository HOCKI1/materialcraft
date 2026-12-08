use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::TAU;

pub(crate) fn definition() -> NodeDefinition {
    node("flood_fill_to_gradient", "Flood Fill to Gradient", CATEGORY)
        .desc("Creates a linear gradient across each flood-filled island, with optional per-island angle and slope inputs.")
        .color_in("input", "Flood Fill")
        .primary_input("input")
        .gray_in("angle_map", "Angle Input")
        .gray_in("slope_map", "Slope Input")
        .float("angle", "Angle", 0.0, 0.0, 1.0)
        .float("angle_variation", "Angle Variation", 0.0, 0.0, 1.0)
        .float("multiply_bbox_size", "Multiply by Bounding Box Size", 0.0, 0.0, 1.0)
        .float("angle_input_multiplier", "Angle Image Input Multiplier", 1.0, 0.0, 1.0)
        .float("slope_input_multiplier", "Slope Image Input Multiplier", 1.0, 0.0, 1.0)
        .float("multiply_slope_intensity", "Multiply by Slope Intensity", 0.0, 0.0, 1.0)
        .float("flat_slope_color", "Flat Slope Color", 0.5, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let angle_map = context.sized(1);
    let slope_map = context.sized(2);
    let (w, h) = (context.w, context.h);

    let base_angle = context.f("angle") * TAU;
    let variation = context.f("angle_variation").clamp(0.0, 1.0);
    let bbox_mul = context.f("multiply_bbox_size").clamp(0.0, 1.0);
    let angle_mul = context.f("angle_input_multiplier").clamp(0.0, 1.0);
    let slope_mul = context.f("slope_input_multiplier").clamp(0.0, 1.0);
    let slope_intensity = context.f("multiply_slope_intensity").clamp(0.0, 1.0);
    let flat = context.f("flat_slope_color");

    Ok(vec![Image::generate(w, h, Kind::Gray, |x, y| {
        let sample = super::texel(&input, x, y, w, h);
        if super::is_background(sample) {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let (cu, cv, bw, bh) = (sample[0], sample[1], sample[2], sample[3]);
        let px = ((cu * w as f32) as i64).clamp(0, i64::from(w) - 1);
        let py = ((cv * h as f32) as i64).clamp(0, i64::from(h) - 1);

        let du = ((x as f32 + 0.5) / w as f32 - cu + 0.5).rem_euclid(1.0) - 0.5;
        let dv = ((y as f32 + 0.5) / h as f32 - cv + 0.5).rem_euclid(1.0) - 0.5;

        let u_bits = (cu * 65536.0).round() as u32;
        let v_bits = (cv * 65536.0).round() as u32;
        let hash = crate::random::hash(u_bits.wrapping_mul(0x85eb_ca6b) ^ v_bits.wrapping_mul(0xc2b2_ae35));
        let rand = (hash as f32 / 4_294_967_295.0) * 2.0 - 1.0;

        let ext_angle = angle_map.as_ref().map_or(0.0, |m| m.get_gray(px, py, false)) * angle_mul * TAU;
        let slope_sample = slope_map.as_ref().map_or(1.0, |m| m.get_gray(px, py, false));
        let strength = 1.0 + (slope_sample - 1.0) * slope_mul;

        let angle = base_angle + ext_angle + variation * rand * TAU * 0.5;
        let (sin_a, cos_a) = angle.sin_cos();
        let half_extent = (bw.max(1e-4) * cos_a.abs() + bh.max(1e-4) * sin_a.abs()) * 0.5;
        let t = (0.5 + 0.5 * (du * cos_a + dv * sin_a) / half_extent.max(1e-4)).clamp(0.0, 1.0);

        let mut val = flat + (t - flat) * strength;
        val += (val * strength - val) * slope_intensity;
        val *= 1.0 + (bw.max(bh) - 1.0) * bbox_mul;
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
