use super::CATEGORY;
use super::common;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind, linear_to_srgb};
use materialcraft_core::Value;
use std::f32::consts::TAU;

const GRID_SIZES: &[&str] = &["Auto", "512", "1024", "2048", "4096"];

pub(crate) fn definition() -> NodeDefinition {
    node("caustics", "Caustics", CATEGORY)
        .desc("Light focused by a refracting height surface onto a plane behind it: photons are traced from a point light and gathered.")
        .gray_in("height", "Height")
        .choice("output_color_space", "Output Color Space", &["Raw", "sRGB"], 0)
        .choice("photon_grid_size", "Photon Grid Size", GRID_SIZES, 0)
        .float("surface_height_scale", "Surface Height Scale", 0.5, 0.0, 1.0)
        .float("surface_height_position", "Surface Height Position", 0.5, 0.0, 1.0)
        .float("surface_ior", "Surface IOR", 1.33, 1.0, 2.0)
        .float("photon_size", "Photon Size", 10.0, 1.0, 50.0)
        .float("dispersion", "Dispersion", 0.0, 0.0, 0.01)
        .float("jittering", "Jittering", 0.0, 0.0, 1.0)
        .float3("light_position", "Light Position", [0.5, 0.5, 2.0], -4.0, 4.0)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 1.0])
        .boolean("non_square", "Non-Square Expansion", false)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .color_out()
        .cook(|ctx| common::apply_non_square(ctx, cook))
}

/// A smooth stand-in surface for when no height map is connected
fn default_height(u: f32, v: f32, seed: u32) -> f32 {
    super::perlin::sample_perlin_fbm(u, v, 3.0, 3, 0.5, 2.0, seed)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w.max(1) as usize, context.h.max(1) as usize);
    let seed = context.i("seed").max(0) as u32;
    let linear = context.i("output_color_space") != 1;
    let grid_choice = context.i("photon_grid_size").clamp(0, 4);
    let height_scale = context.f("surface_height_scale").clamp(0.0, 1.0);
    let height_position = context.f("surface_height_position").clamp(0.0, 1.0);
    let ior = context.f("surface_ior").clamp(1.0, 2.0);
    let photon_size = context.f("photon_size").clamp(1.0, 50.0);
    let dispersion = context.f("dispersion").clamp(0.0, 0.01);
    let jitter = context.f("jittering").clamp(0.0, 1.0);
    let light = match context.value("light_position") {
        Some(Value::Float3(v)) => [v[0].clamp(-8.0, 8.0), v[1].clamp(-8.0, 8.0), v[2].clamp(0.25, 8.0)],
        _ => [0.5, 0.5, 2.0],
    };
    let background = context.v4("background_color");
    let height_map = context.input(0);

    // Photons are traced on a grid, at most 256 by 256 so that the cost stays bounded
    let wanted = [0usize, 512, 1024, 2048, 4096][grid_choice as usize];
    let grid = if wanted == 0 { w.max(h) } else { wanted }.clamp(8, 256);
    // Radius of one photon's footprint in pixels, and the weight each deposits
    let radius = (((photon_size / 50.0) * 5.0 + 1.0) * (w.max(h) as f32 / 256.0).max(1.0)).clamp(1.0, 8.0);
    let reach = radius.ceil() as i64;
    let sigma2 = (radius * 0.5) * (radius * 0.5);

    let height_at = |u: f32, v: f32| -> f32 {
        match height_map {
            Some(map) => map.sample_gray(u, v, true),
            None => default_height(u, v, seed),
        }
    };

    let mut accum = vec![0.0f32; w * h * 3];
    let step = 1.0 / grid as f32;
    let slope_scale = height_scale * 12.0 * height_position;
    for gy in 0..grid {
        for gx in 0..grid {
            let jx = (common::cell_value(gx as i64, gy as i64, seed) - 0.5) * jitter;
            let jy = (common::cell_value(gx as i64, gy as i64, seed ^ 0x5a5a) - 0.5) * jitter;
            let (u, v) = ((gx as f32 + 0.5 + jx) * step, (gy as f32 + 0.5 + jy) * step);
            let (dx, dy) = ((height_at(u + step, v) - height_at(u - step, v)) / (2.0 * step), (height_at(u, v + step) - height_at(u, v - step)) / (2.0 * step));
            // Light from a point: rays fan out from it and hit the surface at an angle
            let fan = [(u - light[0]) / light[2], (v - light[1]) / light[2]];
            for channel in 0..3 {
                // Blue bends most, red least
                let channel_ior = ior + (channel as f32 - 1.0) * dispersion * 20.0;
                let bend = (channel_ior - 1.0) * slope_scale;
                let tu = u + fan[0] * height_position * 0.25 - dx * bend * step * 8.0;
                let tv = v + fan[1] * height_position * 0.25 - dy * bend * step * 8.0;
                let (px, py) = (tu.rem_euclid(1.0) * w as f32, tv.rem_euclid(1.0) * h as f32);
                let (cx, cy) = (px.floor() as i64, py.floor() as i64);
                for oy in -reach..=reach {
                    for ox in -reach..=reach {
                        let (qx, qy) = (cx + ox, cy + oy);
                        let (ddx, ddy) = (qx as f32 + 0.5 - px, qy as f32 + 0.5 - py);
                        let weight = (-(ddx * ddx + ddy * ddy) / (2.0 * sigma2)).exp();
                        let index = ((qy.rem_euclid(h as i64) as usize) * w + qx.rem_euclid(w as i64) as usize) * 3 + channel;
                        accum[index] += weight;
                    }
                }
            }
        }
    }

    // One photon per grid cell would give an even field of this brightness
    let even = (grid * grid) as f32 / (w * h) as f32 * TAU * sigma2;
    let norm = 0.5 / even.max(1e-6);
    let mut data = Vec::with_capacity(w * h * 4);
    for pixel in accum.as_chunks::<3>().0 {
        for (channel, value) in pixel.iter().enumerate() {
            let mut out = (background[channel] + value * norm).clamp(0.0, 1.0);
            if !linear {
                out = linear_to_srgb(out);
            }
            data.push(out);
        }
        data.push(1.0);
    }
    Image::from_data(w as u32, h as u32, Kind::Color, data, &craft_texture::Limits::default()).map(|image| vec![image]).map_err(|error| error.to_string())
}
