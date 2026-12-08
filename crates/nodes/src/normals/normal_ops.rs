use super::CATEGORY;
use super::formats::{
    DEFAULT_FORMAT, FORMATS, decode, decode_unit, encode, flat, height_slope, integrate_normals, is_directx, normal_from_slope, normalize_height,
    relief_balance, unit, whiteout,
};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind, Limits};
use std::f32::consts::PI;

pub(crate) fn definition_facing_normal() -> NodeDefinition {
    node("facing_normal", "Facing Normal", CATEGORY)
        .desc("Extracts the frontal alignment (dot product with view vector [0, 0, 1]) from a tangent normal map.")
        .color_in("normal", "Normal Map")
        .primary_input("normal")
        .float("falloff", "Falloff / Contrast", 1.0, 0.1, 10.0)
        .gray_out()
        .cook(cook_facing_normal)
}

pub(crate) fn definition_height_normal_blender() -> NodeDefinition {
    node("height_normal_blender", "Height Normal Blender", CATEGORY)
        .desc("Converts a height map to a normal map and blends it onto an input normal map.")
        .gray_in("height", "Height")
        .color_in("normal", "Normal")
        .primary_input("normal")
        .float("normal_intensity", "Normal Intensity", 1.0, 0.0, 16.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_height_normal_blender)
}

pub(crate) fn definition_height_to_normal_world_units() -> NodeDefinition {
    node("height_to_normal_world_units", "Height to Normal World Units", CATEGORY)
        .desc("Converts a height map to a normal map calibrated to physical world units (centimetres).")
        .gray_in("height", "Height Map")
        .primary_input("height")
        .float("surface_size", "Surface Size (cm)", 100.0, 0.0, 1000.0)
        .float("height_depth", "Height Depth (cm)", 1.0, 0.0, 100.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .choice("sampling", "Sampling", &["Standard", "Sobel"], 0)
        .color_out()
        .cook(cook_height_to_normal_world_units)
}

pub(crate) fn definition_normal_blend() -> NodeDefinition {
    node("normal_blend", "Normal Blend", CATEGORY)
        .desc("Blends a foreground normal map over a background normal map by opacity and optional mask.")
        .color_in("normal_fg", "Normal FG")
        .color_in("normal_bg", "Normal BG")
        .primary_input("normal_bg")
        .gray_in("mask", "Mask")
        .float("opacity", "Opacity", 1.0, 0.0, 1.0)
        .boolean("use_mask", "Use Mask", true)
        .color_out()
        .cook(cook_normal_blend)
}

pub(crate) fn definition_normal_sobel() -> NodeDefinition {
    node("normal_sobel", "Normal Sobel", CATEGORY)
        .desc("High precision 3x3 Sobel kernel gradient operator for height-to-normal conversion.")
        .gray_in("height", "Height Map")
        .primary_input("height")
        .float("intensity", "Intensity", 1.0, 0.0, 3.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_normal_sobel)
}

pub(crate) fn definition_normal_to_height_hq() -> NodeDefinition {
    node("normal_to_height_hq", "Normal To Height HQ", CATEGORY)
        .desc("Multigrid Poisson height integration from normal slopes.")
        .color_in("normal", "Normal Map")
        .primary_input("normal")
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .float("relief_balance", "Relief Balance", 0.5, 0.0, 1.0)
        .float("height_intensity", "Height Intensity", 1.0, 0.0, 16.0)
        .boolean("height_normalize", "Height Normalize", true)
        .choice("quality", "Quality", &["Low", "Medium", "High"], 1)
        .gray_out()
        .cook(cook_normal_to_height_hq)
}

pub(crate) fn definition_normal_transform() -> NodeDefinition {
    node("normal_transform", "Normal Transform", CATEGORY)
        .desc("Applies a 2x2 matrix and offset to a normal map, re-orienting the tangent vectors with it.")
        .color_in("normal", "Normal Map")
        .primary_input("normal")
        .float4("matrix", "Matrix2x2", [1.0, 0.0, 0.0, 1.0], -10.0, 10.0)
        .float2("offset", "Offset", [0.0, 0.0], -1.0, 1.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_normal_transform)
}

pub(crate) fn definition_normal_vector_rotation() -> NodeDefinition {
    node("normal_vector_rotation", "Normal Vector Rotation", CATEGORY)
        .desc("Rotates the 3D vectors of a normal map around the Z axis, uniformly or per pixel with a rotation map.")
        .color_in("normal", "Normal Map")
        .primary_input("normal")
        .gray_in("rotation_map", "Rotation Map")
        .float("rotation_angle", "Rotation Angle", 0.0, 0.0, 1.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_normal_vector_rotation)
}

pub(crate) fn definition_bent_normal() -> NodeDefinition {
    node("bent_normal", "Bent Normal", CATEGORY)
        .desc("Generates a bent normal map from a height map: the mean unoccluded direction, with ambient occlusion embedded in the vector length.")
        .gray_in("height", "Height")
        .primary_input("height")
        .boolean("use_physical_size", "Use Physical Size", false)
        .float4("physical_size", "Physical Size", [100.0, 100.0, 10.0, 0.0], 0.0, 1000.0)
        .float("height_scale", "Height Scale", 1.0, 0.0, 10.0)
        .int("samples", "Samples", 16, 4, 64)
        .choice("distribution", "Distribution", &["Uniform", "Cosine"], 1)
        .float("max_distance", "Maximum Distance", 0.1, 0.0, 1.0)
        .float("spread_angle", "Spread Angle", 1.0, 0.0, 1.0)
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_bent_normal)
}

pub(crate) fn definition_normal_uncombine() -> NodeDefinition {
    node("normal_uncombine", "Normal Uncombine", CATEGORY)
        .desc("Removes the surface detail described by a height map from a normal map. The detail strength is estimated by a least-squares fit.")
        .color_in("combined_normal", "Combined Normal")
        .primary_input("combined_normal")
        .gray_in("height", "Height")
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .color_out()
        .cook(cook_normal_uncombine)
}

fn cook_facing_normal(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, flat());
    let (w, h) = (context.w, context.h);
    let falloff = context.f("falloff").clamp(0.1, 20.0);
    let tile = context.tile;

    Ok(vec![Image::gray(w, h, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let n = normal.get(x, y, tile);
        let nz = (n[2] * 2.0 - 1.0).clamp(0.0, 1.0);
        nz.powf(falloff)
    })])
}

/// Slope scale of the Normal node: intensity 1 at 256 px.
fn slope_scale(intensity: f32, w: u32) -> f32 {
    intensity * w as f32 / 256.0
}

fn cook_height_normal_blender(context: &CookContext<'_>) -> CookResult {
    let height = context.gray_or(0, 0.5);
    let base = context.any_or(1, Kind::Color, flat());
    let (w, h) = (context.w, context.h);
    let scale = slope_scale(context.f("normal_intensity").max(0.0), w);
    let directx = is_directx(context.i("normal_format"));
    let tile = context.tile;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let b = base.get(x, y, tile);
        let (dx, dy) = height_slope(&height, x, y, tile, scale);
        let n = whiteout(decode_unit(b, directx), normal_from_slope(dx, dy));
        encode(n, directx, b[3])
    })])
}

fn cook_height_to_normal_world_units(context: &CookContext<'_>) -> CookResult {
    let height = context.any_or(0, Kind::Gray, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let size_cm = context.f("surface_size").max(1e-4);
    let depth_cm = context.f("height_depth").max(0.0);
    let directx = is_directx(context.i("normal_format"));
    let sobel = context.i("sampling") == 1;
    let tile = context.tile;

    let pixel_size_cm = size_cm / w.max(1) as f32;
    let height_scale = depth_cm / pixel_size_cm;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let (dx, dy) = if sobel { sobel_slope(&height, x, y, tile) } else { height_slope(&height, x, y, tile, 1.0) };
        encode(normal_from_slope(dx * height_scale, dy * height_scale), directx, 1.0)
    })])
}

/// Sobel slopes per pixel, normalised so that a unit ramp gives a slope of 1.
fn sobel_slope(height: &Image, x: i64, y: i64, tile: bool) -> (f32, f32) {
    let g = |dx: i64, dy: i64| height.get_gray(x + dx, y + dy, tile);
    let dx = (g(1, -1) + 2.0 * g(1, 0) + g(1, 1)) - (g(-1, -1) + 2.0 * g(-1, 0) + g(-1, 1));
    let dy = (g(-1, 1) + 2.0 * g(0, 1) + g(1, 1)) - (g(-1, -1) + 2.0 * g(0, -1) + g(1, -1));
    (dx * 0.125, dy * 0.125)
}

fn cook_normal_blend(context: &CookContext<'_>) -> CookResult {
    let fg = context.any_or(0, Kind::Color, flat());
    let bg = context.any_or(1, Kind::Color, flat());
    let mask = if context.b("use_mask") { context.sized(2).map(|img| img.to_gray()) } else { None };
    let (w, h) = (context.w, context.h);
    let opacity = context.f("opacity").clamp(0.0, 1.0);
    let tile = context.tile;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let b = bg.get(x, y, tile);
        let t = fg.get(x, y, tile);
        let m = mask.as_ref().map_or(1.0, |img| img.get_gray(x, y, tile).clamp(0.0, 1.0)) * opacity;

        let bv = decode(b, false);
        let tv = decode(t, false);
        let r = unit([bv[0] + (tv[0] - bv[0]) * m, bv[1] + (tv[1] - bv[1]) * m, bv[2] + (tv[2] - bv[2]) * m]);
        [r[0] * 0.5 + 0.5, r[1] * 0.5 + 0.5, r[2] * 0.5 + 0.5, b[3]]
    })])
}

fn cook_normal_sobel(context: &CookContext<'_>) -> CookResult {
    let height = context.any_or(0, Kind::Gray, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let scale = slope_scale(context.f("intensity").clamp(0.0, 3.0), w);
    let directx = is_directx(context.i("normal_format"));
    let tile = context.tile;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (dx, dy) = sobel_slope(&height, x as i64, y as i64, tile);
        encode(normal_from_slope(dx * scale, dy * scale), directx, 1.0)
    })])
}

fn cook_normal_to_height_hq(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, flat());
    let (w, h) = (context.w, context.h);
    let directx = is_directx(context.i("normal_format"));
    let balance = context.f("relief_balance").clamp(0.0, 1.0);
    let intensity = context.f("height_intensity").max(0.0);
    let normalize = context.b("height_normalize");
    let iterations = match context.i("quality") {
        0 => 8,
        2 => 64,
        _ => 24,
    };
    let tile = context.tile;

    let solved = integrate_normals(&normal, directx, tile, iterations);
    let mut height = relief_balance(solved, w, h, balance, tile)?;
    if normalize {
        normalize_height(&mut height);
        for v in &mut height {
            *v = (0.5 + (*v - 0.5) * intensity).clamp(0.0, 1.0);
        }
    } else {
        // Pixel units back to the height scale of the Normal node at intensity 1.
        let to_unit = 256.0 / w as f32;
        for v in &mut height {
            *v = (0.5 + *v * to_unit * intensity).clamp(0.0, 1.0);
        }
    }
    Ok(vec![Image::from_data(w, h, Kind::Gray, height, &Limits::default()).map_err(|e| e.to_string())?])
}

fn cook_normal_transform(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, flat());
    let (w, h) = (context.w, context.h);
    let m = context.v4("matrix");
    let offset = context.v2("offset");
    let directx = is_directx(context.i("normal_format"));
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(w, h, Kind::Color, |u, v| {
        let (x, y) = (u - 0.5, v - 0.5);
        let su = m[0] * x + m[1] * y + 0.5 + offset[0];
        let sv = m[2] * x + m[3] * y + 0.5 + offset[1];
        let n = normal.sample_axes(su, sv, tiling);
        let d = decode(n, directx);
        // The tangent vectors follow the same linear map, then the vector is renormalised.
        let r = unit([m[0] * d[0] + m[1] * d[1], m[2] * d[0] + m[3] * d[1], d[2].max(0.0)]);
        encode(r, directx, n[3])
    })])
}

fn cook_normal_vector_rotation(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, flat());
    let map = context.sized(1).map(|img| img.to_gray());
    let (w, h) = (context.w, context.h);
    let base = context.f("rotation_angle");
    let directx = is_directx(context.i("normal_format"));
    let tile = context.tile;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let n = normal.get(x, y, tile);
        let turn = base + map.as_ref().map_or(0.0, |m| m.get_gray(x, y, tile));
        let (sin_r, cos_r) = (turn * 2.0 * PI).sin_cos();
        let d = decode(n, directx);
        encode([cos_r * d[0] - sin_r * d[1], sin_r * d[0] + cos_r * d[1], d[2]], directx, n[3])
    })])
}

fn cook_bent_normal(context: &CookContext<'_>) -> CookResult {
    let height = context.any_or(0, Kind::Gray, [0.5; 4]);
    let (w, h) = (context.w, context.h);
    let samples = context.i("samples").clamp(4, 64) as usize;
    let cosine = context.i("distribution") == 1;
    let max_distance = context.f("max_distance").clamp(0.0, 1.0);
    let spread = context.f("spread_angle").clamp(0.0, 1.0);
    let directx = is_directx(context.i("normal_format"));
    let tile = context.tile;

    // Height expressed in units of the texture width.
    let height_scale = if context.b("use_physical_size") {
        let size = context.v4("physical_size");
        size[2] / size[0].max(1e-4)
    } else {
        context.f("height_scale") * 0.2
    };

    const STEPS: usize = 8;
    let golden = 2.399_963_2f32;
    // Ray directions are the same for every pixel.
    let rays: Vec<[f32; 3]> = (0..samples)
        .map(|i| {
            let u = (i as f32 + 0.5) / samples as f32;
            let cos_polar = if cosine { (1.0 - u).sqrt() } else { 1.0 - u };
            let polar = cos_polar.clamp(0.0, 1.0).acos() * spread;
            let phi = i as f32 * golden;
            [polar.sin() * phi.cos(), polar.sin() * phi.sin(), polar.cos()]
        })
        .collect();
    let width = w as f32;

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (xi, yi) = (x as i64, y as i64);
        let h0 = height.get_gray(xi, yi, tile) * height_scale;
        let mut sum = [0.0f32; 3];
        for ray in &rays {
            let horizontal = (ray[0] * ray[0] + ray[1] * ray[1]).sqrt();
            let mut occluded = false;
            if horizontal > 1e-4 && max_distance > 0.0 {
                let rise = ray[2] / horizontal;
                for step in 1..=STEPS {
                    let t = max_distance * step as f32 / STEPS as f32;
                    let sx = xi + (ray[0] / horizontal * t * width).round() as i64;
                    let sy = yi + (ray[1] / horizontal * t * width).round() as i64;
                    if height.get_gray(sx, sy, tile) * height_scale > h0 + t * rise {
                        occluded = true;
                        break;
                    }
                }
            }
            if !occluded {
                for c in 0..3 {
                    sum[c] += ray[c];
                }
            }
        }
        let inv = 1.0 / samples as f32;
        // Rays march in image coordinates (y down); the stored vector has y up.
        let v = [sum[0] * inv, -sum[1] * inv, (sum[2] * inv).max(0.0)];
        encode(v, directx, 1.0)
    })])
}

fn cook_normal_uncombine(context: &CookContext<'_>) -> CookResult {
    let combined = context.any_or(0, Kind::Color, flat());
    let height = context.gray_or(1, 0.5);
    let (w, h) = (context.w, context.h);
    let directx = is_directx(context.i("normal_format"));
    let tile = context.tile;

    let slopes_of = |x: i64, y: i64| {
        let n = decode_unit(combined.get(x, y, tile), directx);
        let nz = n[2].max(0.05);
        (-n[0] / nz, n[1] / nz)
    };

    // Least-squares fit of the height slopes to the slopes of the combined normal.
    let (mut num, mut den) = (0.0f64, 0.0f64);
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let (gx, gy) = slopes_of(x, y);
            let (hx, hy) = height_slope(&height, x, y, tile, 1.0);
            num += (gx * hx + gy * hy) as f64;
            den += (hx * hx + hy * hy) as f64;
        }
    }
    let k = if den > 1e-12 { (num / den) as f32 } else { 0.0 };

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (xi, yi) = (x as i64, y as i64);
        let (gx, gy) = slopes_of(xi, yi);
        let (hx, hy) = height_slope(&height, xi, yi, tile, k);
        encode(normal_from_slope(gx - hx, gy - hy), directx, combined.get(xi, yi, tile)[3])
    })])
}
