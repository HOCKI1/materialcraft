use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::TAU;

fn common(builder: crate::node_definition_builder::NodeDefinitionBuilder) -> crate::node_definition_builder::NodeDefinitionBuilder {
    builder
        .gray_in("mask", "Mask")
        .gray_in("intensity_map", "Intensity")
        .int("iterations", "Iterations", 16, 0, 64)
        .float("distance", "Distance", 1.0, 0.0, 1.0)
        .boolean("dithering", "Enable Dithering", false)
        .boolean("is_normal_map", "Is Normal Map", false)
        .boolean("use_alpha_as_mask", "Use Alpha as Mask", false)
}

pub(crate) fn definition_diffusion_color() -> NodeDefinition {
    common(
        node("diffusion_color", "Diffusion Color", CATEGORY)
            .desc("Spreads the colours of the white mask area into the black area, up to a maximum distance.")
            .color_in("color", "Source")
            .primary_input("color"),
    )
    .color_out()
    .cook(cook_diffusion_color)
}

pub(crate) fn definition_diffusion_grayscale() -> NodeDefinition {
    common(
        node("diffusion_grayscale", "Diffusion Grayscale", CATEGORY)
            .desc("Spreads the values of the white mask area into the black area, up to a maximum distance.")
            .gray_in("input", "Source")
            .primary_input("input"),
    )
    .gray_out()
    .cook(cook_diffusion_grayscale)
}

pub(crate) fn definition_diffusion_uv() -> NodeDefinition {
    common(
        node("diffusion_uv", "Diffusion UV", CATEGORY)
            .desc("Spreads UV coordinates into the masked-out area, averaging around the 0/1 wrap so seams do not smear.")
            .color_in("uv", "Source")
            .primary_input("uv"),
    )
    .color_out()
    .cook(cook_diffusion_uv)
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Gray,
    Color,
    Uv,
}

fn cook_diffusion_color(context: &CookContext<'_>) -> CookResult {
    diffuse(context, Mode::Color)
}

fn cook_diffusion_grayscale(context: &CookContext<'_>) -> CookResult {
    diffuse(context, Mode::Gray)
}

fn cook_diffusion_uv(context: &CookContext<'_>) -> CookResult {
    diffuse(context, Mode::Uv)
}

fn normalize_normal(c: [f32; 4]) -> [f32; 4] {
    let (x, y, z) = (c[0] * 2.0 - 1.0, c[1] * 2.0 - 1.0, c[2] * 2.0 - 1.0);
    let len = (x * x + y * y + z * z).sqrt();
    if len < 1e-6 {
        return [0.5, 0.5, 1.0, c[3]];
    }
    [x / len * 0.5 + 0.5, y / len * 0.5 + 0.5, z / len * 0.5 + 0.5, c[3]]
}

fn diffuse(context: &CookContext<'_>, mode: Mode) -> CookResult {
    let kind = if mode == Mode::Gray { Kind::Gray } else { Kind::Color };
    let source = context.any_or(0, kind, [0.0, 0.0, 0.0, 1.0]);
    let mask = context.sized(1).map(|m| m.to_gray());
    let intensity_map = context.sized(2).map(|m| m.to_gray());
    let (w, h) = (context.w as usize, context.h as usize);
    let iterations = context.i("iterations").clamp(0, 64) as usize;
    let max_dist = context.f("distance").clamp(0.0, 1.0) * context.w.max(context.h) as f32;
    let dithering = context.b("dithering");
    let is_normal = context.b("is_normal_map") && mode != Mode::Gray;
    let alpha_mask = context.b("use_alpha_as_mask") && mode != Mode::Gray;
    let tile = context.tile;

    let mut original = vec![[0.0f32; 4]; w * h];
    let mut buf = vec![[0.0f32; 4]; w * h];
    let mut dist = vec![f32::MAX; w * h];
    let mut occ = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xi, yi) = (x as i64, y as i64);
            let c = source.get(xi, yi, tile);
            let c = if mode == Mode::Gray { [c[0], 0.0, 0.0, 1.0] } else { c };
            let m = if alpha_mask { c[3] } else { mask.as_ref().map_or(1.0, |m| m.get_gray(xi, yi, tile)) };
            let idx = y * w + x;
            original[idx] = c;
            buf[idx] = c;
            if m > 0.5 {
                occ[idx] = true;
                dist[idx] = 0.0;
            }
        }
    }

    const NEIGHBOURS: [(i64, i64, f32); 8] =
        [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (-1, 1, 1.414), (1, -1, 1.414), (-1, -1, 1.414)];
    // Each pass reaches a wider neighbourhood so few passes cover the distance; dithering
    // jitters which neighbours are used, trading banding for noise.
    for pass in 0..iterations {
        let reach = 1i64 << (pass.min(6));
        let mut next_buf = buf.clone();
        let mut next_occ = occ.clone();
        let mut next_dist = dist.clone();
        let mut changed = false;
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if occ[idx] {
                    continue;
                }
                let mut sum = [0.0f32; 4];
                let (mut sin_sum, mut cos_sum) = ([0.0f32; 2], [0.0f32; 2]);
                let mut count = 0.0f32;
                let mut best = f32::MAX;
                let jitter = if dithering { crate::random::hash((idx as u32).wrapping_add(pass as u32 * 7919)) as usize } else { 0 };
                for (k, &(dx, dy, len)) in NEIGHBOURS.iter().enumerate() {
                    if dithering && (k + jitter) % 3 == 0 {
                        continue;
                    }
                    let (nx, ny) = (x as i64 + dx * reach, y as i64 + dy * reach);
                    let (nx, ny) = if tile {
                        (nx.rem_euclid(w as i64) as usize, ny.rem_euclid(h as i64) as usize)
                    } else if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue;
                    } else {
                        (nx as usize, ny as usize)
                    };
                    let n_idx = ny * w + nx;
                    if !occ[n_idx] {
                        continue;
                    }
                    let d = dist[n_idx] + len * reach as f32;
                    if d > max_dist {
                        continue;
                    }
                    best = best.min(d);
                    let nc = buf[n_idx];
                    for (s, v) in sum.iter_mut().zip(nc) {
                        *s += v;
                    }
                    if mode == Mode::Uv {
                        for ch in 0..2 {
                            let a = nc[ch] * TAU;
                            sin_sum[ch] += a.sin();
                            cos_sum[ch] += a.cos();
                        }
                    }
                    count += 1.0;
                }
                if count > 0.0 {
                    let mut c = [sum[0] / count, sum[1] / count, sum[2] / count, sum[3] / count];
                    if mode == Mode::Uv {
                        for ch in 0..2 {
                            c[ch] = (sin_sum[ch].atan2(cos_sum[ch]) / TAU).rem_euclid(1.0);
                        }
                    }
                    if is_normal {
                        c = normalize_normal(c);
                    }
                    next_buf[idx] = c;
                    next_occ[idx] = true;
                    next_dist[idx] = best;
                    changed = true;
                }
            }
        }
        buf = next_buf;
        occ = next_occ;
        dist = next_dist;
        if !changed {
            break;
        }
    }

    let mut data = Vec::with_capacity(w * h * kind.channels());
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let k = intensity_map.as_ref().map_or(1.0, |m| m.get_gray(x as i64, y as i64, tile).clamp(0.0, 1.0));
            let (o, d) = (original[idx], buf[idx]);
            let c = [
                o[0] + (d[0] - o[0]) * k,
                o[1] + (d[1] - o[1]) * k,
                o[2] + (d[2] - o[2]) * k,
                if mode == Mode::Color && occ[idx] { 1.0 } else { o[3] + (d[3] - o[3]) * k },
            ];
            if mode == Mode::Gray {
                data.push(c[0]);
            } else {
                data.extend_from_slice(&c);
            }
        }
    }
    let img = Image::from_data(context.w, context.h, kind, data, &craft_texture::Limits::default()).map_err(|e| e.to_string())?;
    Ok(vec![img])
}
