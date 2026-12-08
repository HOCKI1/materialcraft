use super::CATEGORY;
use super::common::sample_or_bg;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

fn upscale_definition(id: &'static str, label: &'static str) -> NodeDefinition {
    node(id, label, CATEGORY)
        .desc("Approximates a doubled-resolution noise: two shifted copies of the noise at half scale are cross-faded so tile seams stay hidden and the contrast is restored.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("offset1_x", "Offset1X", 0.0, 0.0, 1.0)
        .float("offset1_y", "Offset1Y", 0.0, 0.0, 1.0)
        .float("offset2_x", "Offset2X", 0.0, 0.0, 1.0)
        .float("offset2_y", "Offset2Y", 0.0, 0.0, 1.0)
        .gray_out()
        .cook(match id {
            "noise_upscale_1" => cook_upscale_1,
            "noise_upscale_2" => cook_upscale_2,
            _ => cook_upscale_3,
        })
}

pub(crate) fn definition_noise_upscale_1() -> NodeDefinition {
    upscale_definition("noise_upscale_1", "Noise Upscale 1")
}

pub(crate) fn definition_noise_upscale_2() -> NodeDefinition {
    upscale_definition("noise_upscale_2", "Noise Upscale 2")
}

pub(crate) fn definition_noise_upscale_3() -> NodeDefinition {
    upscale_definition("noise_upscale_3", "Noise Upscale 3")
}

pub(crate) fn definition_auto_crop() -> NodeDefinition {
    node("auto_crop", "Auto Crop", CATEGORY)
        .desc("Finds the bounding box of the non-black content and centres it, or resizes it to fill the image.")
        .any_in("input", "Input")
        .primary_input("input")
        .choice("mode", "Mode", &["Crop square", "Crop auto", "Fit (Keep ratio)", "Fill (Stretch)"], 2)
        .boolean("use_alpha", "Use alpha", false)
        .choice("filtering_mode", "Filtering Mode", &["Nearest", "Bilinear", "Auto"], 2)
        .any_out()
        .cook(cook_auto_crop)
}

/// Cross-fade weight of the first copy for the three mask shapes (X, plus, radial).
fn mask_weight(variant: u32, fx: f32, fy: f32) -> f32 {
    let tri = |t: f32| 1.0 - (2.0 * t - 1.0).abs();
    match variant {
        1 => {
            // X shaped mask: diagonals of the cell.
            let (a, b) = (tri(fx), tri(fy));
            (0.5 + (a - b) * 0.5).clamp(0.0, 1.0)
        }
        2 => (tri(fx) * tri(fy)).sqrt().clamp(0.0, 1.0),
        _ => (1.0 - 2.0 * ((fx - 0.5).powi(2) + (fy - 0.5).powi(2)).sqrt()).clamp(0.0, 1.0),
    }
}

fn upscale(context: &CookContext<'_>, variant: u32) -> CookResult {
    let input = context.gray_or(0, 0.5);
    let o1 = [context.f("offset1_x"), context.f("offset1_y")];
    let o2 = [context.f("offset2_x"), context.f("offset2_y")];
    let mean = input.mean()[0];

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let (su, sv) = (u * 2.0, v * 2.0);
        let a = input.sample_axes(su + o1[0], sv + o1[1], [true, true])[0];
        let b = input.sample_axes(su + 0.5 + o2[0], sv + 0.5 + o2[1], [true, true])[0];
        let w = mask_weight(variant, su.rem_euclid(1.0), sv.rem_euclid(1.0));
        // Mixing two decorrelated copies loses contrast; scale the deviation back up.
        let norm = (w * w + (1.0 - w) * (1.0 - w)).sqrt().max(1e-3);
        let value = mean + (a * w + b * (1.0 - w) - mean) / norm;
        [value.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

fn cook_upscale_1(context: &CookContext<'_>) -> CookResult {
    upscale(context, 1)
}

fn cook_upscale_2(context: &CookContext<'_>) -> CookResult {
    upscale(context, 2)
}

fn cook_upscale_3(context: &CookContext<'_>) -> CookResult {
    upscale(context, 3)
}

fn cook_auto_crop(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let kind = input.kind();
    let (w, h) = (input.width() as i64, input.height() as i64);
    let use_alpha = context.b("use_alpha") && kind == Kind::Color;
    let mode = context.i("mode");

    let (mut x0, mut y0, mut x1, mut y1) = (w, h, -1i64, -1i64);
    for y in 0..h {
        for x in 0..w {
            let p = input.get(x, y, false);
            let filled = if kind == Kind::Gray { p[0] > 0.0 } else { p[0] > 0.0 || p[1] > 0.0 || p[2] > 0.0 || (use_alpha && p[3] > 0.0) };
            if filled {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    if x1 < 0 {
        return Ok(vec![input]);
    }

    // Bounds in uv units of the content, and its centre.
    let (bw, bh) = ((x1 - x0 + 1) as f32 / w as f32, (y1 - y0 + 1) as f32 / h as f32);
    let (cx, cy) = ((x0 + x1 + 1) as f32 * 0.5 / w as f32, (y0 + y1 + 1) as f32 * 0.5 / h as f32);
    // Source span shown across the output.
    let (span_x, span_y) = match mode {
        2 => {
            let s = bw.max(bh);
            (s, s)
        }
        3 => (bw, bh),
        _ => (1.0, 1.0),
    };
    let nearest = match context.i("filtering_mode") {
        0 => true,
        1 => false,
        _ => mode < 2,
    };
    let bg = if kind == Kind::Color { [0.0; 4] } else { [0.0, 0.0, 0.0, 1.0] };

    Ok(vec![Image::generate_uv(context.w, context.h, kind, |u, v| {
        let su = cx + (u - 0.5) * span_x;
        let sv = cy + (v - 0.5) * span_y;
        sample_or_bg(&input, su, sv, [false, false], bg, nearest)
    })])
}
