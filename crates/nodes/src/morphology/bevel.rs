use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, PortKind, node, ops};
use craft_texture::{Image, Kind, Limits};
use rayon::prelude::*;

pub const CORNER_TYPES: &[&str] = &["Round", "Angular"];

pub(crate) fn definition() -> NodeDefinition {
    node("bevel", "Bevel", CATEGORY)
        .desc("Creates a beveled edge profile inwards from the boundaries of a mask or height shape, outputting both beveled height and normal map.")
        .gray_in("input", "Input")
        .primary_input("input")
        .gray_in("curve", "Custom Curve")
        .float("distance", "Distance", 0.1, -1.0, 1.0)
        .choice("corner_type", "Corner Type", CORNER_TYPES, 0)
        .float("smoothing", "Smoothing", 0.0, 0.0, 5.0)
        .boolean("non_uniform_blur", "Use Non-Uniform Blur", false)
        .boolean("use_custom_curve", "Use Custom Curve", false)
        .float("normal_intensity", "Normal Intensity", 10.0, 0.0, 50.0)
        .choice("normal_format", "Normal Format", &["DirectX", "OpenGL"], 1)
        .output("output", "Height", PortKind::Gray)
        .output("normal", "Normal", PortKind::Color)
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    let (w, h) = (context.w, context.h);
    let tile = context.tile;

    let dist_param = context.f("distance").clamp(-1.0, 1.0);
    let smoothing_param = context.f("smoothing").clamp(0.0, 5.0);
    let corner_type = context.i("corner_type");
    // A negative distance bevels outwards, from the background side of the shape.
    let invert = dist_param < 0.0;
    let non_uniform = context.b("non_uniform_blur");
    let curve = if context.b("use_custom_curve") { context.sized(1) } else { None };
    let normal_intensity = context.f("normal_intensity").clamp(0.0, 50.0);
    let directx = context.i("normal_format") == 0;

    let scale = (w.min(h) as f32) / 256.0;
    let dist_pixels = dist_param.abs() * 64.0 * scale;
    let smoothing_pixels = smoothing_param * 2.0 * scale;
    let to_normal = |height: &Image| crate::atomic::height_to_normal(height, normal_intensity, directx, tile, false);
    let smooth = |height: Image| -> Image {
        if smoothing_pixels <= 0.05 {
            return height;
        }
        let blurred = ops::gaussian(&height, smoothing_pixels, tile);
        if !non_uniform {
            return blurred;
        }
        // Non-uniform: smooth only the sloped band, leaving flat plateaus and the background alone.
        Image::generate(w, h, Kind::Gray, |x, y| {
            let v = height.get_gray(x as i64, y as i64, tile);
            let slope = (4.0 * v * (1.0 - v)).clamp(0.0, 1.0);
            [v + (blurred.get_gray(x as i64, y as i64, tile) - v) * slope, 0.0, 0.0, 1.0]
        })
    };

    let src_data = input.data();
    let total_pixels = (w as usize) * (h as usize);

    if dist_pixels <= 1e-4 {
        let out = smooth(input);
        let normal = to_normal(&out);
        return Ok(vec![out, normal]);
    }

    // Determine boundaries: pixels where mask is considered outside/background
    let is_outside = |idx: usize| -> bool {
        let val = src_data.get(idx).copied().unwrap_or(0.0);
        if invert { val > 0.5 } else { val <= 0.5 }
    };

    let (dist_sq, nearest_sites) = ops::distance_sq_with_sites(w, h, is_outside, tile);

    let mut out_data = vec![0.0f32; total_pixels];
    let inv_dist = 1.0 / dist_pixels;

    out_data.par_chunks_mut(w as usize).enumerate().for_each(|(y, row)| {
        let row_offset = y * (w as usize);
        for (x, pixel) in row.iter_mut().enumerate() {
            let idx = row_offset + x;
            let m_val = src_data.get(idx).copied().unwrap_or(0.0);
            let inside = if invert { m_val <= 0.5 } else { m_val > 0.5 };

            if !inside {
                *pixel = 0.0;
                continue;
            }

            let d = if corner_type == 1 {
                // Angular (L-infinity Chebychev distance to boundary site)
                let site_idx = nearest_sites.get(idx).copied().unwrap_or(usize::MAX);
                if site_idx != usize::MAX {
                    let sx = (site_idx % (w as usize)) as f32;
                    let sy = (site_idx / (w as usize)) as f32;
                    let mut dx = (x as f32 - sx).abs();
                    let mut dy = (y as f32 - sy).abs();
                    if tile {
                        dx = dx.min(w as f32 - dx);
                        dy = dy.min(h as f32 - dy);
                    }
                    dx.max(dy)
                } else {
                    dist_sq.get(idx).copied().unwrap_or(0.0).sqrt()
                }
            } else {
                dist_sq.get(idx).copied().unwrap_or(0.0).sqrt()
            };

            let t = (d * inv_dist).clamp(0.0, 1.0);

            let profile = match &curve {
                Some(c) => {
                    let cx = (t * (c.width().saturating_sub(1)) as f32).round() as i64;
                    c.get_gray(cx, i64::from(c.height() / 2), false)
                }
                None => t,
            };

            let height_scale = if invert { 1.0 - m_val } else { m_val };
            *pixel = (profile * height_scale).clamp(0.0, 1.0);
        }
    });

    let mut height_result = Image::from_data(w, h, Kind::Gray, out_data, &Limits::default()).unwrap_or_else(|_| input.clone());

    height_result = smooth(height_result);

    let normal_result = to_normal(&height_result);

    Ok(vec![height_result, normal_result])
}
