use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node, ops};
use craft_texture::{Image, Kind};

const CRITERIA: &[&str] = &["Variance", "Range"];

pub(crate) fn color_definition() -> NodeDefinition {
    node("mlv_color", "MLV Color", CATEGORY)
        .desc("Mean of Least Variance: smooths flat regions by averaging the least varying neighbouring window, preserving edges.")
        .color_in("input", "Input")
        .primary_input("input")
        .float("intensity", "Intensity", 4.0, 0.0, 16.0)
        .float("smoothness", "Smoothness", 0.0, 0.0, 1.0)
        .choice("criterion", "Criterion", CRITERIA, 0)
        .boolean("gaussian", "Gaussian", true)
        .int("iterations", "Iterations", 1, 1, 8)
        .color_out()
        .cook(cook_color)
}

pub(crate) fn grayscale_definition() -> NodeDefinition {
    node("mlv_grayscale", "MLV Grayscale", CATEGORY)
        .desc("Mean of Least Variance: smooths flat regions by averaging the least varying neighbouring window, preserving edges.")
        .gray_in("input", "Input")
        .primary_input("input")
        .float("intensity", "Intensity", 4.0, 0.0, 16.0)
        .float("smoothness", "Smoothness", 0.0, 0.0, 1.0)
        .choice("criterion", "Criterion", CRITERIA, 0)
        .boolean("gaussian", "Gaussian", true)
        .int("iterations", "Iterations", 1, 1, 8)
        .gray_out()
        .cook(cook_gray)
}

fn cook_color(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0, 0.0, 0.0, 1.0]);
    Ok(vec![run(context, input, Kind::Color)])
}

fn cook_gray(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    Ok(vec![run(context, input, Kind::Gray)])
}

fn run(context: &CookContext<'_>, input: Image, kind: Kind) -> Image {
    let intensity = context.f("intensity").clamp(0.0, 16.0);
    let smoothness = context.f("smoothness").clamp(0.0, 1.0);
    let range_criterion = context.i("criterion") == 1;
    let gaussian = context.b("gaussian");
    let iterations = context.i("iterations").clamp(1, 8);
    let tile = context.tile;
    let tiling = context.tiling_axes();
    let radius = ((intensity * context.w.min(context.h) as f32 / 256.0).round() as i64).max(0);
    if radius == 0 {
        return input;
    }
    let colour_channels = if kind == Kind::Color { 3 } else { 1 };

    let mut image = input;
    for _ in 0..iterations {
        // Gaussian mode smooths the window statistics first, so the choice of window is less noisy.
        let reference = if gaussian { ops::gaussian(&image, radius as f32 * 0.25, tile) } else { image.clone() };
        let source = image.clone();
        image = Image::generate(context.w, context.h, kind, |x, y| {
            let (x, y) = (x as i64, y as i64);
            let mut best = f32::MAX;
            let mut best_mean = source.get_axes(x, y, tiling);
            // Four windows that all contain the pixel itself, one per corner.
            for (sx, sy) in [(-1i64, -1i64), (1, -1), (-1, 1), (1, 1)] {
                let (mut sum, mut sum_sq, mut lo, mut hi) = ([0.0f32; 4], 0.0f32, f32::MAX, f32::MIN);
                let mut count = 0.0f32;
                for j in 0..=radius {
                    for i in 0..=radius {
                        let (px, py) = (x + sx * i, y + sy * j);
                        let p = source.get_axes(px, py, tiling);
                        let l = reference.get_axes(px, py, tiling);
                        let lum = if colour_channels == 3 { (l[0] + l[1] + l[2]) / 3.0 } else { l[0] };
                        for c in 0..4 {
                            sum[c] += p[c];
                        }
                        sum_sq += lum * lum;
                        lo = lo.min(lum);
                        hi = hi.max(lum);
                        count += 1.0;
                    }
                }
                let mean_lum = if colour_channels == 3 { (sum[0] + sum[1] + sum[2]) / 3.0 } else { sum[0] } / count;
                let criterion = if range_criterion { hi - lo } else { sum_sq / count - mean_lum * mean_lum };
                if criterion < best {
                    best = criterion;
                    best_mean = [sum[0] / count, sum[1] / count, sum[2] / count, sum[3] / count];
                }
            }
            let own = source.get_axes(x, y, tiling);
            let mut out = own;
            out[..colour_channels].copy_from_slice(&best_mean[..colour_channels]);
            out
        });
    }

    if smoothness > 0.0 {
        let soft = ops::gaussian(&image, smoothness * radius as f32, tile);
        let sharp = image;
        return Image::generate(context.w, context.h, kind, |x, y| {
            let a = sharp.get_axes(x as i64, y as i64, tiling);
            let b = soft.get_axes(x as i64, y as i64, tiling);
            [a[0] + (b[0] - a[0]) * smoothness, a[1] + (b[1] - a[1]) * smoothness, a[2] + (b[2] - a[2]) * smoothness, a[3]]
        });
    }
    image
}
