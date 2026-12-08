use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn quantize_color_simple_definition() -> NodeDefinition {
    node("quantize_color_simple", "Quantize Color Simple", CATEGORY)
        .desc("Reduces each channel to its own number of steps, which introduces visible banding.")
        .color_in("input", "Input")
        .primary_input("input")
        .int("steps_red", "Quantize Red Channel", 8, 1, 256)
        .int("steps_green", "Quantize Green Channel", 8, 1, 256)
        .int("steps_blue", "Quantize Blue Channel", 8, 1, 256)
        .int("steps_alpha", "Quantize Alpha Channel", 256, 1, 256)
        .color_out()
        .cook(cook_quantize_color_simple)
}

pub(crate) fn histogram_equalize_definition() -> NodeDefinition {
    node("histogram_equalize", "Histogram Equalize", CATEGORY)
        .desc("Flattens the histogram of a grayscale input so values spread evenly over the full range.")
        .gray_in("input", "Input")
        .primary_input("input")
        .gray_out()
        .cook(cook_histogram_equalize)
}

fn cook_quantize_color_simple(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let steps = [context.i("steps_red"), context.i("steps_green"), context.i("steps_blue"), context.i("steps_alpha")].map(|s| s.clamp(1, 256) as f32);
    let quantize = |v: f32, n: f32| if n <= 1.0 { 0.0 } else { (v.clamp(0.0, 1.0) * (n - 1.0)).round() / (n - 1.0) };
    Ok(vec![input.map(Kind::Color, |p| [quantize(p[0], steps[0]), quantize(p[1], steps[1]), quantize(p[2], steps[2]), quantize(p[3], steps[3])])])
}

fn cook_histogram_equalize(context: &CookContext<'_>) -> CookResult {
    const BINS: usize = 1024;
    let input = context.gray_or(0, 0.0);
    let (w, h) = (context.w, context.h);
    let bin = |v: f32| ((v.clamp(0.0, 1.0) * (BINS - 1) as f32).round() as usize).min(BINS - 1);
    let mut cdf = vec![0.0f32; BINS];
    for y in 0..h {
        for x in 0..w {
            let v = input.get(x as i64, y as i64, false)[0];
            if v.is_finite() {
                cdf[bin(v)] += 1.0;
            }
        }
    }
    let mut running = 0.0;
    for count in &mut cdf {
        running += *count;
        *count = running;
    }
    let total = running.max(1.0);
    Ok(vec![Image::generate(w, h, Kind::Gray, |x, y| {
        let v = input.get(x as i64, y as i64, false)[0];
        [if v.is_finite() { cdf[bin(v)] / total } else { 0.0 }, 0.0, 0.0, 1.0]
    })])
}
