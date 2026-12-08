use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn channel_mixer_definition() -> NodeDefinition {
    node("channel_mixer", "Channel Mixer", CATEGORY)
        .desc("Matrix channel mixer allowing custom linear combinations of RGB channels.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("r_red", "Red -> Red", 1.0, -2.0, 2.0)
        .float("r_green", "Green -> Red", 0.0, -2.0, 2.0)
        .float("r_blue", "Blue -> Red", 0.0, -2.0, 2.0)
        .float("r_const", "Red Constant", 0.0, -1.0, 1.0)
        .float("g_red", "Red -> Green", 0.0, -2.0, 2.0)
        .float("g_green", "Green -> Green", 1.0, -2.0, 2.0)
        .float("g_blue", "Blue -> Green", 0.0, -2.0, 2.0)
        .float("g_const", "Green Constant", 0.0, -1.0, 1.0)
        .float("b_red", "Red -> Blue", 0.0, -2.0, 2.0)
        .float("b_green", "Green -> Blue", 0.0, -2.0, 2.0)
        .float("b_blue", "Blue -> Blue", 1.0, -2.0, 2.0)
        .float("b_const", "Blue Constant", 0.0, -1.0, 1.0)
        .boolean("monochrome", "Monochrome", false)
        .color_out()
        .cook(cook_channel_mixer)
}

pub(crate) fn chrominance_extract_definition() -> NodeDefinition {
    node("chrominance_extract", "Chrominance Extract", CATEGORY)
        .desc("Extracts chrominance color channels (UV in YUV space) separated from luminance.")
        .color_in("input", "Input")
        .primary_input("input")
        .choice("mode", "Mode", &["UV (Color)", "U Channel (Grayscale)", "V Channel (Grayscale)"], 0)
        .color_out()
        .cook(cook_chrominance_extract)
}

pub(crate) fn color_match_definition() -> NodeDefinition {
    node("color_match", "Color Match", CATEGORY)
        .desc("Shifts the input colors so that a source color (average, parameter or image) matches a target color (parameter or image).")
        .color_in("input", "Color Input")
        .primary_input("input")
        .color_in("source_input", "Source Color")
        .color_in("target_input", "Target Color")
        .color_in("mask_input", "Mask Input")
        .choice("source_color_mode", "Source Color Mode", &["Average", "Parameter", "Input"], 0)
        .color("source_color", "Source Color", [0.5, 0.5, 0.5, 1.0])
        .choice("target_color_mode", "Target Color Mode", &["Parameter", "Image Input"], 0)
        .color("target_color", "Target Color", [0.5, 0.5, 0.5, 1.0])
        .boolean("custom_color_variation", "Custom Color Variation", false)
        .float("hue_variation", "Hue Variation", 0.0, -0.5, 0.5)
        .float("chrominance_variation", "Chrominance Variation", 0.0, -1.0, 1.0)
        .float("luminance_variation", "Luminance Variation", 0.0, -1.0, 1.0)
        .boolean("use_mask", "Use Mask", false)
        .choice("mask_mode", "Mask Mode", &["Parameter", "Input"], 0)
        .float("mask_smoothing", "Mask Smoothing", 0.5, 0.0, 1.0)
        .color_out()
        .named_gray_out("mask", "Mask")
        .cook(cook_color_match)
}

pub(crate) fn color_to_mask_definition() -> NodeDefinition {
    node("color_to_mask", "Color To Mask", CATEGORY)
        .desc("Generates a grayscale mask of pixels whose distance to a reference color (uniform or per-pixel) is within a threshold.")
        .color_in("input", "Input")
        .primary_input("input")
        .color_in("color_input", "Color Input")
        .boolean("use_color_input", "Use color input", false)
        .color("color", "Color", [1.0, 0.0, 0.0, 1.0])
        .float("threshold", "Threshold", 0.2, 0.0, 1.0)
        .float("selection_fade", "Selection fade", 0.1, 0.0, 1.0)
        .choice("distance_color_space", "Distance color space", &["RGB (Data)", "Linear sRGB (Color)", "Luminance (Color)", "Lab (Color)", "Angle (Normal)"], 0)
        .float4("distance_weights", "Distance weights", [0.5, 1.0, 1.0, 0.0], 0.0, 2.0)
        .gray_out()
        .cook(cook_color_to_mask)
}

pub(crate) fn convert_to_linear_definition() -> NodeDefinition {
    node("convert_to_linear", "Convert To Linear", CATEGORY)
        .desc("Converts color from standard gamma sRGB to linear photometric color space.")
        .color_in("input", "Input")
        .primary_input("input")
        .color_out()
        .cook(cook_convert_to_linear)
}

pub(crate) fn convert_to_srgb_definition() -> NodeDefinition {
    node("convert_to_srgb", "Convert to sRGB", CATEGORY)
        .desc("Converts color from linear color space to standard sRGB gamma-encoded space.")
        .color_in("input", "Input")
        .primary_input("input")
        .color_out()
        .cook(cook_convert_to_srgb)
}

pub(crate) fn grayscale_conversion_advanced_definition() -> NodeDefinition {
    node("grayscale_conversion_advanced", "Grayscale Conversion Advanced", CATEGORY)
        .desc("Converts color images to grayscale with a selectable method: desaturation, luma, average, max or min.")
        .color_in("input", "Input")
        .primary_input("input")
        .choice("grayscale_type", "Grayscale Type", &["Desaturation", "Luma", "Average", "Max", "Min"], 1)
        .gray_out()
        .cook(cook_grayscale_advanced)
}

pub(crate) fn hald_clut_definition() -> NodeDefinition {
    node("hald_clut", "Hald CLUT", CATEGORY)
        .desc("Applies a Hald CLUT color lookup table (Hald format, 4096x4096 for level 16) to the input.")
        .color_in("input", "Input")
        .primary_input("input")
        .color_in("clut", "LUT")
        .boolean("lut_intensity_by_alpha", "LUT Intensity by Alpha", false)
        .color_out()
        .cook(cook_hald_clut)
}

pub(crate) fn color_temperature_adj_definition() -> NodeDefinition {
    node("color_temperature_adjustment", "Color Temperature Adjustment", CATEGORY)
        .desc("White balance temperature and tint adjustment simulating Blackbody Kelvin spectrums.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("temperature", "Temperature (Kelvin)", 6500.0, 2000.0, 12000.0)
        .float("tint", "Tint (Magenta/Green)", 0.0, -1.0, 1.0)
        .color_out()
        .cook(cook_color_temp_adj)
}

pub(crate) fn replace_color_range_definition() -> NodeDefinition {
    node("replace_color_range", "Replace Color Range", CATEGORY)
        .desc("Replaces all colors falling within an RGB/HSL tolerance ball with a target replacement color.")
        .color_in("input", "Input")
        .primary_input("input")
        .color("source_color", "Source Color", [1.0, 0.0, 0.0, 1.0])
        .color("target_color", "Target Color", [0.0, 1.0, 0.0, 1.0])
        .float("source_range", "Source Range", 0.2, 0.0, 1.0)
        .float("threshold", "Threshold", 0.1, 0.0, 1.0)
        .color_out()
        .cook(cook_replace_color_range)
}

fn cook_channel_mixer(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let rr = context.f("r_red");
    let rg = context.f("r_green");
    let rb = context.f("r_blue");
    let rc = context.f("r_const");

    let gr = context.f("g_red");
    let gg = context.f("g_green");
    let gb = context.f("g_blue");
    let gc = context.f("g_const");

    let br = context.f("b_red");
    let bg = context.f("b_green");
    let bb = context.f("b_blue");
    let bc = context.f("b_const");

    let monochrome = context.b("monochrome");
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        if monochrome {
            // Monochrome: the red mix row alone drives all three output channels.
            let m = (p[0] * rr + p[1] * rg + p[2] * rb + rc).clamp(0.0, 1.0);
            return [m, m, m, p[3]];
        }
        let r = (p[0] * rr + p[1] * rg + p[2] * rb + rc).clamp(0.0, 1.0);
        let g = (p[0] * gr + p[1] * gg + p[2] * gb + gc).clamp(0.0, 1.0);
        let b = (p[0] * br + p[1] * bg + p[2] * bb + bc).clamp(0.0, 1.0);
        [r, g, b, p[3]]
    })])
}

fn cook_chrominance_extract(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let mode = context.i("mode");
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let y = 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2];
        let u_val = (0.492 * (p[2] - y) + 0.5).clamp(0.0, 1.0);
        let v_val = (0.877 * (p[0] - y) + 0.5).clamp(0.0, 1.0);

        match mode {
            1 => [u_val, u_val, u_val, p[3]],
            2 => [v_val, v_val, v_val, p[3]],
            _ => [u_val, v_val, 0.5, p[3]],
        }
    })])
}

fn cook_color_match(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let source_image = context.sized(1);
    let target_image = context.sized(2);
    let mask_image = context.sized(3);
    let source_mode = context.i("source_color_mode");
    let target_mode = context.i("target_color_mode");
    let source_param = context.v4("source_color");
    let target_param = context.v4("target_color");
    let variation = context.b("custom_color_variation");
    let (hue, chroma, lum) = (context.f("hue_variation"), context.f("chrominance_variation"), context.f("luminance_variation"));
    let use_mask = context.b("use_mask");
    let mask_from_input = context.i("mask_mode") == 1;
    let smoothing = context.f("mask_smoothing").clamp(0.0, 1.0);
    let tiling = context.tiling_axes();

    let mut average = [0.0f32; 3];
    if source_mode == 0 {
        let n = (input.width() * input.height()).max(1) as f32;
        for y in 0..input.height() {
            for x in 0..input.width() {
                let p = input.get(x as i64, y as i64, false);
                for c in 0..3 {
                    average[c] += p[c];
                }
            }
        }
        average = average.map(|v| v / n);
    }

    let (cos_h, sin_h) = {
        let a = hue * std::f32::consts::TAU;
        (a.cos(), a.sin())
    };
    let mut mask_out = Image::filled(context.w, context.h, Kind::Gray, [1.0; 4]);
    let out = Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let source = match source_mode {
            0 => [average[0], average[1], average[2]],
            2 => source_image.as_ref().map_or([p[0], p[1], p[2]], |image| {
                let s = image.sample_axes(u, v, tiling);
                [s[0], s[1], s[2]]
            }),
            _ => [source_param[0], source_param[1], source_param[2]],
        };
        let target = match (target_mode, target_image.as_ref()) {
            (1, Some(image)) => {
                let t = image.sample_axes(u, v, tiling);
                [t[0], t[1], t[2]]
            }
            _ => [target_param[0], target_param[1], target_param[2]],
        };
        let mut shifted = [p[0] + target[0] - source[0], p[1] + target[1] - source[1], p[2] + target[2] - source[2]];
        if variation {
            let y = 0.299 * shifted[0] + 0.587 * shifted[1] + 0.114 * shifted[2];
            let (i, q) = (0.596 * shifted[0] - 0.274 * shifted[1] - 0.322 * shifted[2], 0.211 * shifted[0] - 0.523 * shifted[1] + 0.312 * shifted[2]);
            let (i, q) = ((i * cos_h - q * sin_h) * (1.0 + chroma), (i * sin_h + q * cos_h) * (1.0 + chroma));
            let y = y + lum;
            shifted = [y + 0.956 * i + 0.621 * q, y - 0.272 * i - 0.647 * q, y - 1.106 * i + 1.703 * q];
        }
        let strength = if use_mask && mask_from_input { mask_image.as_ref().map_or(1.0, |image| image.sample_axes(u, v, tiling)[0]) } else { 1.0 };
        [
            (p[0] + (shifted[0] - p[0]) * strength).clamp(0.0, 1.0),
            (p[1] + (shifted[1] - p[1]) * strength).clamp(0.0, 1.0),
            (p[2] + (shifted[2] - p[2]) * strength).clamp(0.0, 1.0),
            p[3],
        ]
    });

    if use_mask && !mask_from_input {
        // Mask of changed areas: how close each pixel is to the source color, widened by smoothing.
        let reach = 0.05 + smoothing * 0.95;
        mask_out = Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
            let p = input.sample_axes(u, v, tiling);
            let source = match source_mode {
                0 => average,
                2 => source_image.as_ref().map_or([p[0], p[1], p[2]], |image| {
                    let s = image.sample_axes(u, v, tiling);
                    [s[0], s[1], s[2]]
                }),
                _ => [source_param[0], source_param[1], source_param[2]],
            };
            let dist = ((p[0] - source[0]).powi(2) + (p[1] - source[1]).powi(2) + (p[2] - source[2]).powi(2)).sqrt();
            [(1.0 - dist / reach).clamp(0.0, 1.0), 0.0, 0.0, 1.0]
        });
    }
    Ok(vec![out, mask_out])
}

fn cook_color_to_mask(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let color_input = if context.b("use_color_input") { context.sized(1) } else { None };
    let target = context.v4("color");
    let threshold = context.f("threshold").clamp(0.0, 1.0);
    let fade = context.f("selection_fade").clamp(0.0, 1.0);
    let space = context.i("distance_color_space");
    let weights = context.v4("distance_weights");
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let reference = color_input.as_ref().map_or(target, |image| image.sample_axes(u, v, tiling));
        let dist = color_distance(space, p, reference, weights);
        let val = if dist <= threshold {
            1.0
        } else if fade > 1e-6 && dist <= threshold + fade {
            1.0 - (dist - threshold) / fade
        } else {
            0.0
        };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn rgb_to_lab(p: [f32; 4]) -> [f32; 3] {
    let (r, g, b) = (srgb_to_linear(p[0].clamp(0.0, 1.0)), srgb_to_linear(p[1].clamp(0.0, 1.0)), srgb_to_linear(p[2].clamp(0.0, 1.0)));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Distance between two colors in the chosen space, normalised so a full range is about 1.
fn color_distance(space: i32, a: [f32; 4], b: [f32; 4], weights: [f32; 4]) -> f32 {
    match space {
        1 => {
            let d = [0, 1, 2].map(|c| srgb_to_linear(a[c].clamp(0.0, 1.0)) - srgb_to_linear(b[c].clamp(0.0, 1.0)));
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        }
        2 => {
            let lum = |p: [f32; 4]| 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
            (lum(a) - lum(b)).abs()
        }
        3 => {
            let (la, lb) = (rgb_to_lab(a), rgb_to_lab(b));
            let dl = la[0] - lb[0];
            let (ca, cb) = (la[1].hypot(la[2]), lb[1].hypot(lb[2]));
            let dc = ca - cb;
            let da = la[1] - lb[1];
            let db = la[2] - lb[2];
            let dh = (da * da + db * db - dc * dc).max(0.0).sqrt();
            ((dl * weights[0]).powi(2) + (dc * weights[1]).powi(2) + (dh * weights[2]).powi(2)).sqrt() / 100.0
        }
        4 => {
            let decode = |p: [f32; 4]| {
                let n = [p[0] * 2.0 - 1.0, p[1] * 2.0 - 1.0, p[2] * 2.0 - 1.0];
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                [n[0] / len, n[1] / len, n[2] / len]
            };
            let (na, nb) = (decode(a), decode(b));
            let dot = (na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]).clamp(-1.0, 1.0);
            dot.acos() / std::f32::consts::PI
        }
        _ => ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt(),
    }
}

fn cook_convert_to_linear(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let tiling = context.tiling_axes();

    let to_linear = |c: f32| -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        [to_linear(p[0]).clamp(0.0, 1.0), to_linear(p[1]).clamp(0.0, 1.0), to_linear(p[2]).clamp(0.0, 1.0), p[3]]
    })])
}

fn cook_convert_to_srgb(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let tiling = context.tiling_axes();

    let to_srgb = |c: f32| -> f32 { if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        [to_srgb(p[0]).clamp(0.0, 1.0), to_srgb(p[1]).clamp(0.0, 1.0), to_srgb(p[2]).clamp(0.0, 1.0), p[3]]
    })])
}

fn cook_grayscale_advanced(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let kind = context.i("grayscale_type");
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let hi = p[0].max(p[1]).max(p[2]);
        let lo = p[0].min(p[1]).min(p[2]);
        let val = match kind {
            0 => (hi + lo) * 0.5,
            2 => (p[0] + p[1] + p[2]) / 3.0,
            3 => hi,
            4 => lo,
            _ => 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2],
        };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_hald_clut(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let clut = context.input(1).cloned();
    let by_alpha = context.b("lut_intensity_by_alpha");
    let tiling = context.tiling_axes();

    // A Hald CLUT of level L is a square image of side L^3 holding an L^2 x L^2 x L^2 color cube, red fastest.
    let side = clut.as_ref().map_or(0, |image| image.width().min(image.height())) as usize;
    let level = (side as f32).cbrt().round() as usize;
    let valid = clut.is_some() && level >= 2 && level * level * level == side;
    let cube = level * level;

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let Some(clut) = clut.as_ref().filter(|_| valid) else { return p };
        let max_index = (cube - 1) as f32;
        let pos = [p[0].clamp(0.0, 1.0) * max_index, p[1].clamp(0.0, 1.0) * max_index, p[2].clamp(0.0, 1.0) * max_index];
        let base = pos.map(|x| (x.floor() as usize).min(cube - 1));
        let frac = [0, 1, 2].map(|c| pos[c] - base[c] as f32);
        let fetch = |r: usize, g: usize, b: usize| {
            let index = r.min(cube - 1) + g.min(cube - 1) * cube + b.min(cube - 1) * cube * cube;
            clut.get((index % side) as i64, (index / side) as i64, false)
        };
        let mut graded = [0.0f32; 3];
        for corner in 0..8usize {
            let (dr, dg, db) = (corner & 1, (corner >> 1) & 1, (corner >> 2) & 1);
            let weight = (if dr == 1 { frac[0] } else { 1.0 - frac[0] })
                * (if dg == 1 { frac[1] } else { 1.0 - frac[1] })
                * (if db == 1 { frac[2] } else { 1.0 - frac[2] });
            if weight <= 0.0 {
                continue;
            }
            let c = fetch(base[0] + dr, base[1] + dg, base[2] + db);
            for k in 0..3 {
                graded[k] += c[k] * weight;
            }
        }
        let amount = if by_alpha { p[3].clamp(0.0, 1.0) } else { 1.0 };
        [p[0] + (graded[0] - p[0]) * amount, p[1] + (graded[1] - p[1]) * amount, p[2] + (graded[2] - p[2]) * amount, p[3]]
    })])
}

fn cook_color_temp_adj(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let temp = context.f("temperature").clamp(2000.0, 12000.0);
    let tint = context.f("tint").clamp(-1.0, 1.0);
    let tiling = context.tiling_axes();

    // Approximate Kelvin to RGB shift (relative to 6500K neutral)
    let t = (temp - 6500.0) / 5500.0;
    let r_factor = 1.0 - t * 0.3;
    let b_factor = 1.0 + t * 0.3;
    let g_factor = 1.0 + tint * 0.2;

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        [(p[0] * r_factor).clamp(0.0, 1.0), (p[1] * g_factor).clamp(0.0, 1.0), (p[2] * b_factor).clamp(0.0, 1.0), p[3]]
    })])
}

fn cook_replace_color_range(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let source = context.v4("source_color");
    let target = context.v4("target_color");
    let range = context.f("source_range").clamp(0.001, 2.0);
    let feather = context.f("threshold").clamp(0.001, 1.0);
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Color, |u, v| {
        let p = input.sample_axes(u, v, tiling);
        let dist = ((p[0] - source[0]).powi(2) + (p[1] - source[1]).powi(2) + (p[2] - source[2]).powi(2)).sqrt();
        let blend = if dist <= range {
            1.0
        } else if dist <= range + feather {
            1.0 - (dist - range) / feather
        } else {
            0.0
        };

        [p[0] * (1.0 - blend) + target[0] * blend, p[1] * (1.0 - blend) + target[1] * blend, p[2] * (1.0 - blend) + target[2] * blend, p[3]]
    })])
}
