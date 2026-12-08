use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use rayon::prelude::*;

pub(crate) fn definition_rtao() -> NodeDefinition {
    node("ambient_occlusion_rtao", "Ambient Occlusion (RTAO)", CATEGORY)
        .desc("Ray-traced ambient occlusion from normal and height with multi-ray cosine-weighted hemisphere sampling.")
        .color_in("normal", "Normal Map")
        .primary_input("normal")
        .gray_in("height", "Height Map")
        .float("radius", "Radius", 0.25, 0.01, 1.0)
        .float("intensity", "Intensity", 1.0, 0.0, 5.0)
        .int("samples", "Sample Count", 16, 4, 64)
        .gray_out()
        .cook(cook_rtao)
}

pub(crate) fn definition_cross_section() -> NodeDefinition {
    node("cross_section", "Cross Section", CATEGORY)
        .desc("Draws the profile of a horizontal or vertical slice through a height map as a plot.")
        .gray_in("height", "Input")
        .primary_input("height")
        .choice("section_axis", "Section Axis", &["Horizontal", "Vertical"], 0)
        .float("section_coordinate", "Cross Section Coordinate", 0.5, 0.0, 1.0)
        .boolean("show_helper", "Show Helper", false)
        .float("helper_scale", "Helper Scale", 0.25, 0.0, 1.0)
        .float2("helper_position", "Helper Position", [1.0, 0.0], 0.0, 1.0)
        .float("height_scale", "Height Scale", 1.0, 0.0, 16.0)
        .float("height_offset", "Height Offset", 0.0, -1.0, 1.0)
        .choice("drawing_style", "Drawing Style", &["Solid", "Line", "Gradient", "Gradient Mirrored"], 0)
        .boolean("invert_gradient", "Invert Gradient", false)
        .boolean("smooth", "Smooth", true)
        .int("segment_amount", "Segment Amount", 16, 2, 256)
        .float("line_thickness", "Line Thickness", 0.2, 0.0, 1.0)
        .choice("line_style", "Line Style", &["Smooth", "Solid"], 0)
        .float("line_smoothness", "Line Smoothness", 0.5, 0.0, 1.0)
        .float("color", "Color", 1.0, 0.0, 1.0)
        .float("background_color", "Background Color", 0.0, 0.0, 1.0)
        .gray_out()
        .cook(cook_cross_section)
}

pub(crate) fn definition_curvature_smooth() -> NodeDefinition {
    node("curvature_smooth", "Curvature Smooth", CATEGORY)
        .desc("Smooth curvature from a normal map, with separate convexity and concavity outputs.")
        .color_in("normal", "Normal")
        .primary_input("normal")
        .choice("normal_format", "Normal Format", &["DirectX", "OpenGL"], 1)
        .float("intensity", "Intensity", 1.0, 0.0, 10.0)
        .named_gray_out("curvature", "Curvature")
        .named_gray_out("convexity", "Convexity")
        .named_gray_out("concavity", "Concavity")
        .cook(cook_curvature_smooth)
}

pub(crate) fn definition_curvature_sobel() -> NodeDefinition {
    node("curvature_sobel", "Curvature Sobel", CATEGORY)
        .desc("Pixel-thin curvature lines from a normal map using a Sobel kernel: bright on convex, dark on concave areas.")
        .color_in("normal", "Normal")
        .primary_input("normal")
        .float("intensity", "Intensity", 0.5, 0.0, 1.0)
        .choice("normal_type", "Normal Type", &["DirectX", "OpenGL"], 1)
        .gray_out()
        .cook(cook_curvature_sobel)
}

pub(crate) fn definition_emboss_with_gloss() -> NodeDefinition {
    node("emboss_with_gloss", "Emboss With Gloss", CATEGORY)
        .desc("Lights a colour image from a height map with a directional emboss: highlights, shadows and a glossy sheen.")
        .color_in("color", "Color")
        .primary_input("color")
        .gray_in("height", "Height")
        .color("highlight_color", "Highlight Color", [1.0, 1.0, 1.0, 1.0])
        .color("shadow_color", "Shadow Color", [0.0, 0.0, 0.0, 1.0])
        .float("gloss", "Gloss", 0.25, 0.0, 0.5)
        .float("intensity", "Intensity", 2.0, 0.0, 10.0)
        .float("light_angle", "Light Angle", 0.125, 0.0, 1.0)
        .color_out()
        .cook(cook_emboss_with_gloss)
}

pub(crate) fn definition_extend_shape() -> NodeDefinition {
    node("extend_shape", "Extend Shape", CATEGORY)
        .desc("Expands or contracts binary and grayscale shape boundaries outward via Euclidean distance transform.")
        .gray_in("input", "Input Shape")
        .primary_input("input")
        .float("distance", "Extend Distance", 0.05, -0.5, 0.5)
        .float("smoothness", "Edge Smoothness", 0.01, 0.001, 0.2)
        .gray_out()
        .cook(cook_extend_shape)
}

fn cook_rtao(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, [0.5, 0.5, 1.0, 1.0]);
    let height = context.any_or(1, Kind::Gray, [0.5; 4]);
    let (w, h) = (context.w, context.h);
    let radius = context.f("radius").clamp(0.001, 2.0);
    let intensity = context.f("intensity").max(0.0);
    let samples = context.i("samples").clamp(4, 64) as usize;
    let tile = context.tile;

    let rad_px = (radius * (w.min(h) as f32) * 0.5).max(1.0);
    let total = (w * h) as usize;
    let mut out = vec![1.0f32; total];

    out.par_chunks_mut(w as usize).enumerate().for_each(|(y, row)| {
        let yi = y as i64;
        for (x, pix) in row.iter_mut().enumerate() {
            let xi = x as i64;
            let n = normal.get(xi, yi, tile);
            let nx = n[0] * 2.0 - 1.0;
            let ny = n[1] * 2.0 - 1.0;
            let nz = (n[2] * 2.0 - 1.0).max(0.01);
            let h_center = height.get_gray(xi, yi, tile);

            let mut occ = 0.0f32;
            for s in 0..samples {
                let phi = 2.0 * std::f32::consts::PI * ((s as f32 + 0.5) / samples as f32);
                let dist = rad_px * (((s as f32 + 0.3) / samples as f32).sqrt());
                let sx = xi + (phi.cos() * dist).round() as i64;
                let sy = yi + (phi.sin() * dist).round() as i64;

                let h_sample = height.get_gray(sx, sy, tile);
                let dh = h_sample - h_center;
                if dh > 0.0 {
                    let dir_x = phi.cos();
                    let dir_y = phi.sin();
                    let dot = (dir_x * nx + dir_y * ny + 0.1 * nz).max(0.0);
                    let angle_occ = (dh / (dist / rad_px + 0.05)).atan();
                    occ += angle_occ * dot;
                }
            }
            let ao = 1.0 - (occ / (samples as f32) * intensity).clamp(0.0, 1.0);
            *pix = ao.clamp(0.0, 1.0);
        }
    });

    let limits = craft_texture::Limits::default();
    let img = Image::from_data(w, h, Kind::Gray, out, &limits).map_err(|e| e.to_string())?;
    Ok(vec![img])
}

fn cook_cross_section(context: &CookContext<'_>) -> CookResult {
    let height = context.any_or(0, Kind::Gray, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let vertical = context.i("section_axis") == 1;
    let coord = context.f("section_coordinate").clamp(0.0, 1.0);
    let show_helper = context.b("show_helper");
    let helper_scale = context.f("helper_scale").clamp(0.0, 1.0);
    let helper_pos = context.v2("helper_position");
    let scale = context.f("height_scale");
    let offset = context.f("height_offset");
    let style = context.i("drawing_style");
    let invert_gradient = context.b("invert_gradient");
    let smooth = context.b("smooth");
    let segments = context.i("segment_amount").clamp(2, 256) as usize;
    let thickness = context.f("line_thickness").clamp(0.0, 1.0) * 0.05;
    let soft_line = context.i("line_style") == 0;
    let line_smooth = context.f("line_smoothness").clamp(0.0, 1.0);
    let color = context.f("color");
    let bg = context.f("background_color");
    let tile = context.tile;

    // Profile sampled at `s` along the slice, as a plot height in 0..1 canvas units (0 = top).
    let raw = |s: f32| {
        let (u, v) = if vertical { (coord, s) } else { (s, coord) };
        height.sample_axes(u, v, [tile, tile])[0]
    };
    let profile = |s: f32| {
        let hv = if smooth {
            raw(s)
        } else {
            let f = s.clamp(0.0, 1.0) * segments as f32;
            let i = f.floor().min(segments as f32 - 1.0);
            let t = f - i;
            raw(i / segments as f32) * (1.0 - t) + raw((i + 1.0) / segments as f32) * t
        };
        1.0 - (hv * scale + offset)
    };

    let (rx0, ry0) = (helper_pos[0] * (1.0 - helper_scale), helper_pos[1] * (1.0 - helper_scale));

    Ok(vec![Image::gray(w, h, |x, y| {
        let u = (x as f32 + 0.5) / w as f32;
        let v = (y as f32 + 0.5) / h as f32;

        if show_helper && helper_scale > 0.0 && (rx0..rx0 + helper_scale).contains(&u) && (ry0..ry0 + helper_scale).contains(&v) {
            let (lu, lv) = ((u - rx0) / helper_scale, (v - ry0) / helper_scale);
            let on_line = if vertical { (lu - coord).abs() < 1.0 / (w as f32 * helper_scale) } else { (lv - coord).abs() < 1.0 / (h as f32 * helper_scale) };
            return if on_line { 1.0 - color.clamp(0.0, 1.0).min(0.5) } else { height.sample_axes(lu, lv, [tile, tile])[0] };
        }

        let py = profile(u);
        match style {
            1 => {
                // Distance to the curve measured perpendicular to its local slope.
                let slope = (profile(u + 0.5 / w as f32) - profile(u - 0.5 / w as f32)) * w as f32;
                let d = (v - py).abs() / (1.0 + slope * slope).sqrt();
                let half = thickness.max(0.5 / h as f32);
                let a = if soft_line {
                    1.0 - ((d - half * (1.0 - line_smooth)) / (half * line_smooth).max(1e-6)).clamp(0.0, 1.0)
                } else {
                    (d <= half) as u8 as f32
                };
                bg + (color - bg) * a
            }
            2 | 3 => {
                let below = v >= py;
                if style == 2 && !below {
                    return bg;
                }
                let span = if style == 2 { (1.0 - py).max(1e-4) } else { py.max(1.0 - py).max(1e-4) };
                let mut t = ((v - py).abs() / span).clamp(0.0, 1.0);
                if invert_gradient {
                    t = 1.0 - t;
                }
                bg + (color - bg) * (1.0 - t)
            }
            _ => {
                if v >= py {
                    color
                } else {
                    bg
                }
            }
        }
    })])
}

fn decode_normal(c: [f32; 4], directx: bool) -> (f32, f32) {
    let nx = c[0] * 2.0 - 1.0;
    let ny = c[1] * 2.0 - 1.0;
    (nx, if directx { -ny } else { ny })
}

/// Divergence of the normal field (positive on convex areas) with central differences `step` apart.
fn normal_divergence(normal: &Image, x: i64, y: i64, tile: bool, directx: bool, step: i64) -> f32 {
    let (rx, _) = decode_normal(normal.get(x + step, y, tile), directx);
    let (lx, _) = decode_normal(normal.get(x - step, y, tile), directx);
    let (_, dy) = decode_normal(normal.get(x, y + step, tile), directx);
    let (_, uy) = decode_normal(normal.get(x, y - step, tile), directx);
    ((rx - lx) - (dy - uy)) / (2.0 * step as f32)
}

fn cook_curvature_smooth(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, [0.5, 0.5, 1.0, 1.0]);
    let (w, h) = (context.w, context.h);
    let intensity = context.f("intensity").max(0.0);
    let directx = context.i("normal_format") == 0;
    let tile = context.tile;
    let step = ((w.min(h) as f32 / 256.0).round() as i64).max(1) * 2;

    let curvature = Image::generate(w, h, Kind::Gray, |x, y| {
        let c = normal_divergence(&normal, i64::from(x), i64::from(y), tile, directx, step);
        [(0.5 + c * intensity * 2.0).clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    });
    let convexity =
        Image::generate(w, h, Kind::Gray, |x, y| [((curvature.get_gray(i64::from(x), i64::from(y), tile) - 0.5) * 2.0).clamp(0.0, 1.0), 0.0, 0.0, 1.0]);
    let concavity =
        Image::generate(w, h, Kind::Gray, |x, y| [((0.5 - curvature.get_gray(i64::from(x), i64::from(y), tile)) * 2.0).clamp(0.0, 1.0), 0.0, 0.0, 1.0]);
    Ok(vec![curvature, convexity, concavity])
}

fn cook_curvature_sobel(context: &CookContext<'_>) -> CookResult {
    let normal = context.any_or(0, Kind::Color, [0.5, 0.5, 1.0, 1.0]);
    let (w, h) = (context.w, context.h);
    let intensity = context.f("intensity").clamp(0.0, 1.0);
    let directx = context.i("normal_type") == 0;
    let tile = context.tile;

    Ok(vec![Image::gray(w, h, |x, y| {
        let (x, y) = (i64::from(x), i64::from(y));
        let n = |dx: i64, dy: i64| decode_normal(normal.get(x + dx, y + dy, tile), directx);
        // Sobel derivative of nx along x and of ny along y.
        let gx = (n(1, -1).0 + 2.0 * n(1, 0).0 + n(1, 1).0) - (n(-1, -1).0 + 2.0 * n(-1, 0).0 + n(-1, 1).0);
        let gy = (n(-1, 1).1 + 2.0 * n(0, 1).1 + n(1, 1).1) - (n(-1, -1).1 + 2.0 * n(0, -1).1 + n(1, -1).1);
        let c = (gx - gy) / 8.0;
        (0.5 + c * intensity * 20.0).clamp(0.0, 1.0)
    })])
}

fn cook_emboss_with_gloss(context: &CookContext<'_>) -> CookResult {
    let color = context.any_or(0, Kind::Color, [0.5, 0.5, 0.5, 1.0]);
    let height = context.gray_or(1, 0.5);
    let (w, h) = (context.w, context.h);
    let angle = context.f("light_angle") * std::f32::consts::TAU;
    let intensity = context.f("intensity").max(0.0);
    let gloss = context.f("gloss").clamp(0.0, 0.5);
    let highlight = context.v4("highlight_color");
    let shadow = context.v4("shadow_color");
    let tile = context.tile;
    // A larger gloss widens the highlight; a small one makes it a tight sheen.
    let sharpness = 1.0 + (0.5 - gloss) * 8.0;
    let (lx, ly) = (angle.cos(), -angle.sin());

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let (xi, yi) = (i64::from(x), i64::from(y));
        let dx = height.get_gray(xi + 1, yi, tile) - height.get_gray(xi - 1, yi, tile);
        let dy = height.get_gray(xi, yi + 1, tile) - height.get_gray(xi, yi - 1, tile);
        // Slope facing the light brightens, slope facing away darkens.
        let lit = (dx * lx + dy * ly) * intensity * 8.0;
        let hl = lit.clamp(0.0, 1.0).powf(1.0 / sharpness);
        let sh = (-lit).clamp(0.0, 1.0);
        let base = color.get(xi, yi, tile);
        let mut out = [0.0f32; 4];
        for c in 0..3 {
            let lit_c = base[c] + (highlight[c] - base[c]) * hl * highlight[3];
            out[c] = lit_c + (shadow[c] - lit_c) * sh * shadow[3];
        }
        out[3] = base[3];
        out
    })])
}

fn cook_extend_shape(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let dist = context.f("distance");
    let smooth = context.f("smoothness").clamp(0.001, 1.0);
    let tile = context.tile;
    let dist_px = (dist * (w.min(h) as f32)).round() as i64;

    Ok(vec![Image::gray(w, h, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let center = input.get_gray(x, y, tile);
        if dist_px == 0 {
            return center;
        }

        let rad = dist_px.abs();
        let mut best = center;
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                if dx * dx + dy * dy <= rad * rad {
                    let v = input.get_gray(x + dx, y + dy, tile);
                    if dist_px > 0 {
                        best = best.max(v);
                    } else {
                        best = best.min(v);
                    }
                }
            }
        }

        let t = (best - center) * (1.0 - smooth);
        (center + t).clamp(0.0, 1.0)
    })])
}
