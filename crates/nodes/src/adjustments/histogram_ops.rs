use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn histogram_scan_non_uniform_definition() -> NodeDefinition {
    node("histogram_scan_non_uniform", "Histogram Scan Non-Uniform", CATEGORY)
        .desc("Performs histogram threshold remapping driven by a spatial position map.")
        .gray_in("input", "Input")
        .primary_input("input")
        .gray_in("position_map", "Position Map")
        .gray_in("contrast_map", "Contrast Map")
        .boolean("use_position_input", "Use Position Input", false)
        .float("position", "Position", 0.5, 0.0, 1.0)
        .boolean("use_contrast_input", "Use Contrast Input", false)
        .float("contrast", "Contrast", 0.5, 0.0, 1.0)
        .gray_out()
        .cook(cook_histogram_scan_non_uniform)
}

pub(crate) fn histogram_select_definition() -> NodeDefinition {
    node("histogram_select", "Histogram Select", CATEGORY)
        .desc("Isolates and masks a specific histogram range around a central position with width and contrast.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("position", "Position", 0.5, 0.0, 1.0)
        .float("range", "Range", 0.2, 0.0, 1.0)
        .float("contrast", "Contrast", 1.0, 0.0, 1.0)
        .gray_out()
        .cook(cook_histogram_select)
}

pub(crate) fn histogram_shift_definition() -> NodeDefinition {
    node("histogram_shift", "Histogram Shift", CATEGORY)
        .desc("Shifts histogram levels by a positive or negative offset with clamp or wrap.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("position", "Position", 0.0, 0.0, 1.0)
        .choice("mode", "Mode", &["Clamp", "Wrap/Modulo"], 1)
        .gray_out()
        .cook(cook_histogram_shift)
}

pub(crate) fn hdr_range_viewer_definition() -> NodeDefinition {
    node("hdr_range_viewer", "HDR Range Viewer", CATEGORY)
        .desc("Visual diagnostic tool displaying values below 0.0 in blue and above 1.0 in saturated red.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("range_min", "Range Min", 0.0, -2.0, 0.0)
        .float("range_max", "Range Max", 1.0, 1.0, 3.0)
        .color_out()
        .cook(cook_hdr_range_viewer)
}

pub(crate) fn pow_definition() -> NodeDefinition {
    node("pow", "Pow", CATEGORY)
        .desc("Applies an exponential power curve to pixel values: pow(x, exponent).")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("exponent", "Exponent", 1.0, 0.01, 10.0)
        .gray_out()
        .cook(cook_pow)
}

fn cook_histogram_scan_non_uniform(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let pos_map = context.gray_or(1, 0.5);
    let contrast_map = context.gray_or(2, 0.5);
    let use_pos = context.b("use_position_input") && context.input(1).is_some();
    let use_contrast = context.b("use_contrast_input") && context.input(2).is_some();
    let base_pos = context.f("position").clamp(0.0, 1.0);
    let base_contrast = context.f("contrast").clamp(0.0, 1.0);
    let tiling = context.tiling_axes();

    // With a map connected, the parameter offsets the map value around its neutral 0.5.
    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let val = input.sample_axes(u, v, tiling)[0];
        let pos = if use_pos { (pos_map.sample_axes(u, v, tiling)[0] + base_pos - 0.5).clamp(0.0, 1.0) } else { base_pos };
        let contrast = if use_contrast { (contrast_map.sample_axes(u, v, tiling)[0] + base_contrast - 0.5).clamp(0.0, 1.0) } else { base_contrast };
        let inv_width = 1.0 / (1.0 - contrast * 0.9999).max(1e-5);
        let scanned = ((val - pos) * inv_width + 0.5).clamp(0.0, 1.0);
        [scanned, 0.0, 0.0, 1.0]
    })])
}

fn cook_histogram_select(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let pos = context.f("position").clamp(0.0, 1.0);
    let width = context.f("range").clamp(0.0, 1.0) * 0.5;
    let contrast = context.f("contrast").clamp(0.0, 1.0);
    let tiling = context.tiling_axes();

    let k = 1.0 / (1.0 - contrast * 0.999);

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let val = input.sample_axes(u, v, tiling)[0];
        let dist = (val - pos).abs();
        let selected = if dist <= width { 1.0 } else { 1.0 - (dist - width) * k };
        [selected.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_histogram_shift(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let shift = context.f("position").clamp(0.0, 1.0);
    let mode = context.i("mode");
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let val = input.sample_axes(u, v, tiling)[0] + shift;
        let out = match mode {
            1 => val.rem_euclid(1.0),
            _ => val.clamp(0.0, 1.0),
        };
        [out, 0.0, 0.0, 1.0]
    })])
}

fn cook_hdr_range_viewer(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let range_min = context.f("range_min").clamp(-2.0, 0.0);
    let range_max = context.f("range_max").clamp(1.0, 3.0);
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let max_val = p[0].max(p[1]).max(p[2]);
        let min_val = p[0].min(p[1]).min(p[2]);

        if min_val < range_min {
            // Negative out-of-range: Blue/Cyan
            let neg = (range_min - min_val).clamp(0.0, 1.0) * 0.5 + 0.5;
            [0.0, neg * 0.5, neg, 1.0]
        } else if max_val > range_max {
            // Over-range HDR: Saturated Yellow/Red
            let over = (max_val - range_max).min(1.0);
            [1.0, 1.0 - over * 0.8, 0.0, 1.0]
        } else {
            p
        }
    })])
}

fn cook_pow(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let exp = context.f("exponent").clamp(0.001, 20.0);
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let val = input.sample_axes(u, v, tiling)[0].max(0.0);
        [val.powf(exp).clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
