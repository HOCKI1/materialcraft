use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, atomic::box_filter_axis, node};
use craft_texture::{Image, Kind};

pub(crate) fn height_map_frequencies_mapper_definition() -> NodeDefinition {
    node("height_map_frequencies_mapper", "Height Map Frequencies Mapper", CATEGORY)
        .desc("Splits a height map into a large-scale map and a small-scale displacement map; Relief sets the detail size.")
        .gray_in("input", "Height Map")
        .primary_input("input")
        .float("relief", "Relief", 8.0, 0.0, 32.0)
        .named_gray_out("large_scale", "Large Scale")
        .named_gray_out("displacement", "Displacement")
        .cook(cook_frequencies_mapper)
}

pub(crate) fn lighting_cancel_high_definition() -> NodeDefinition {
    node("lighting_cancel_high_frequencies", "Lighting Cancel High Frequencies", CATEGORY)
        .desc("Removes sharp specular highlights and high-frequency directional lighting artifacts.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("intensity", "Intensity", 1.0, 0.0, 1.0)
        .float("radius", "Radius", 3.0, 0.0, 10.0)
        .color_out()
        .cook(cook_lighting_cancel_high)
}

pub(crate) fn lighting_cancel_low_definition() -> NodeDefinition {
    node("lighting_cancel_low_frequencies", "Lighting Cancel Low Frequencies", CATEGORY)
        .desc("Removes macro gradients, uneven illumination, and vignetting across texture maps.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("radius", "Cancellation Radius", 16.0, 0.0, 64.0)
        .color_out()
        .cook(cook_lighting_cancel_low)
}

pub(crate) fn luminance_highpass_definition() -> NodeDefinition {
    node("luminance_highpass", "Luminance Highpass", CATEGORY)
        .desc("Extracts and enhances high-pass surface relief exclusively on the luminance channel.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("radius", "Radius", 8.0, 0.0, 64.0)
        .float("contrast", "Contrast", 1.0, 0.1, 4.0)
        .color_out()
        .cook(cook_luminance_highpass)
}

fn cook_frequencies_mapper(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let relief = context.f("relief").clamp(0.0, 32.0) * context.w as f32 / 256.0;
    let tiling = context.tiling_axes();

    let (w, h) = (context.w, context.h);
    let low = blur(&input, relief, tiling);
    let large = Image::generate(w, h, Kind::Gray, |x, y| [low.get((y * w + x) as usize).map_or(0.0, |p| p[0]), 0.0, 0.0, 1.0]);
    let small = Image::generate(w, h, Kind::Gray, |x, y| {
        let orig = input.get(x as i64, y as i64, false)[0];
        let lo = low.get((y * w + x) as usize).map_or(orig, |p| p[0]);
        [(0.5 + orig - lo).clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    });
    Ok(vec![large, small])
}

fn cook_lighting_cancel_high(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let intensity = context.f("intensity").clamp(0.0, 1.0);
    let radius = context.f("radius").clamp(0.0, 10.0) * context.w as f32 / 256.0;
    let (w, h) = (context.w, context.h);
    let tiling = context.tiling_axes();

    let lowpass = blur(&input, radius, tiling);

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let u = (x as f32 + 0.5) / w as f32;
        let v = (y as f32 + 0.5) / h as f32;
        let orig = input.sample_axes(u, v, tiling);
        let idx = (y * w + x) as usize;
        let lp = lowpass.get(idx).copied().unwrap_or(orig);

        let mut out = [0.0f32; 4];
        for c in 0..3 {
            let high = orig[c] - lp[c];
            out[c] = (orig[c] - high * intensity).clamp(0.0, 1.0);
        }
        out[3] = orig[3];
        out
    })])
}

fn cook_lighting_cancel_low(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let radius = context.f("radius").clamp(0.0, 64.0);
    let (w, h) = (context.w, context.h);
    let tiling = context.tiling_axes();

    let lowpass = blur(&input, radius, tiling);
    let mean_lum = {
        let n = (w * h).max(1) as f32;
        lowpass.iter().map(|p| 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]).sum::<f32>() / n
    };

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let u = (x as f32 + 0.5) / w as f32;
        let v = (y as f32 + 0.5) / h as f32;
        let orig = input.sample_axes(u, v, tiling);
        let idx = (y * w + x) as usize;
        let lp = lowpass.get(idx).copied().unwrap_or(orig);

        // Divide out the low-frequency lighting, keep the average color so chroma is not lost.
        let lp_lum = (0.299 * lp[0] + 0.587 * lp[1] + 0.114 * lp[2]).max(0.02);
        let gain = mean_lum / lp_lum;
        [(orig[0] * gain).clamp(0.0, 1.0), (orig[1] * gain).clamp(0.0, 1.0), (orig[2] * gain).clamp(0.0, 1.0), orig[3]]
    })])
}

fn cook_luminance_highpass(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let radius = context.f("radius").clamp(0.0, 64.0);
    let contrast = context.f("contrast").clamp(0.1, 4.0);
    let (w, h) = (context.w, context.h);
    let tiling = context.tiling_axes();

    let lowpass = blur(&input, radius, tiling);

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let u = (x as f32 + 0.5) / w as f32;
        let v = (y as f32 + 0.5) / h as f32;
        let orig = input.sample_axes(u, v, tiling);
        let idx = (y * w + x) as usize;
        let lp = lowpass.get(idx).copied().unwrap_or(orig);

        let orig_lum = 0.299 * orig[0] + 0.587 * orig[1] + 0.114 * orig[2];
        let lp_lum = 0.299 * lp[0] + 0.587 * lp[1] + 0.114 * lp[2];
        let hp_lum = (orig_lum - lp_lum) * contrast;

        [(orig[0] + hp_lum).clamp(0.0, 1.0), (orig[1] + hp_lum).clamp(0.0, 1.0), (orig[2] + hp_lum).clamp(0.0, 1.0), orig[3]]
    })])
}

/// Two-pass box blur of `img` returned as per-pixel RGBA (gray images fill channel 0).
fn blur(img: &Image, radius: f32, tiling: [bool; 2]) -> Vec<[f32; 4]> {
    let blurred = box_filter_axis(&box_filter_axis(img, radius, true, tiling[0]), radius, false, tiling[1]);
    (0..blurred.height()).flat_map(|y| (0..blurred.width()).map(move |x| (x, y))).map(|(x, y)| blurred.get(x as i64, y as i64, false)).collect()
}
