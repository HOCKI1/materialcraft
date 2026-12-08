use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

const KERNELS: &[&str] = &["3x3", "5x5"];
const MODES: &[&str] = &["Median", "MLMAD"];

pub(crate) fn color_definition() -> NodeDefinition {
    node("median_filter_color", "Median Filter Color", CATEGORY)
        .desc("Replaces each pixel by the median of its neighbourhood (or by the mean of the values closest to the median with MLMAD), removing speckle while keeping edges.")
        .color_in("input", "Input")
        .primary_input("input")
        .choice("kernel", "Kernel", KERNELS, 0)
        .choice("mode", "Mode", MODES, 0)
        .color_out()
        .cook(cook_color)
}

pub(crate) fn grayscale_definition() -> NodeDefinition {
    node("median_filter_grayscale", "Median Filter Grayscale", CATEGORY)
        .desc("Replaces each pixel by the median of its neighbourhood (or by the mean of the values closest to the median with MLMAD), removing speckle while keeping edges.")
        .gray_in("input", "Input")
        .primary_input("input")
        .choice("kernel", "Kernel", KERNELS, 0)
        .choice("mode", "Mode", MODES, 0)
        .gray_out()
        .cook(cook_gray)
}

fn cook_color(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0, 0.0, 0.0, 1.0]);
    Ok(vec![filter(context, &input, Kind::Color)])
}

fn cook_gray(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    Ok(vec![filter(context, &input, Kind::Gray)])
}

fn filter(context: &CookContext<'_>, input: &Image, kind: Kind) -> Image {
    let radius: i64 = if context.i("kernel") == 1 { 2 } else { 1 };
    let mlmad = context.i("mode") == 1;
    let tiling = context.tiling_axes();
    let colour_channels = if kind == Kind::Color { 3 } else { 1 };
    Image::generate(context.w, context.h, kind, |x, y| {
        let mut out = input.get_axes(x as i64, y as i64, tiling);
        let mut window = [0.0f32; 25];
        for (c, slot) in out.iter_mut().enumerate().take(colour_channels) {
            let mut n = 0;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    window[n] = input.get_axes(x as i64 + dx, y as i64 + dy, tiling)[c];
                    n += 1;
                }
            }
            *slot = reduce(&mut window[..n], mlmad);
        }
        out
    })
}

fn reduce(values: &mut [f32], mlmad: bool) -> f32 {
    values.sort_by(f32::total_cmp);
    let median = values[values.len() / 2];
    if !mlmad {
        return median;
    }
    let mut deviations: Vec<f32> = values.iter().map(|v| (v - median).abs()).collect();
    deviations.sort_by(f32::total_cmp);
    let mad = deviations[deviations.len() / 2];
    let (sum, count) = values.iter().filter(|v| (**v - median).abs() <= mad).fold((0.0, 0), |(s, n), v| (s + v, n + 1));
    if count == 0 { median } else { sum / count as f32 }
}
