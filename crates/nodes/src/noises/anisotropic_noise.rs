use super::CATEGORY;
use super::common::{self, CommonBlock};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("anisotropic_noise", "Anisotropic Noise", CATEGORY)
        .desc("Random values in a grid of strips, stretched along Y and smoothed between rows.")
        .int("x_amount", "X Amount", 16, 1, 256)
        .int("y_amount", "Y Amount", 64, 1, 1024)
        .boolean("y_amount_by_resolution", "Y Amount By Resolution", false)
        .angle("rotate", "Rotate", 0.0)
        .float("smoothness", "Smoothness", 0.5, 0.0, 1.0)
        .choice("smoothness_interpolation", "Smoothness Interpolation", &["Linear", "Smoothstep", "Quintic"], 1)
        .common(common::SPEED_ONLY)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(|ctx| common::apply(ctx, cook))
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let columns = context.i("x_amount").clamp(1, 256);
    let mut rows = context.i("y_amount").clamp(1, 1024);
    if context.b("y_amount_by_resolution") {
        // One row of strips per 256 pixels of height for each unit
        rows = ((rows as f32 * h as f32 / 256.0).round() as i32).clamp(1, 4096);
    }
    let angle = context.f("rotate") * PI;
    let smoothness = context.f("smoothness").clamp(0.0, 1.0);
    let interpolation = context.i("smoothness_interpolation").clamp(0, 2);
    let seed = context.i("seed").max(0) as u32;
    let (sin, cos) = angle.sin_cos();

    let value = |column: i32, row: i32| -> f32 { common::cell_value(column.rem_euclid(columns) as i64, row.rem_euclid(rows) as i64, seed) };

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let (x, y) = (u - 0.5, v - 0.5);
        let ru = (x * cos - y * sin + 0.5).rem_euclid(1.0);
        let rv = (x * sin + y * cos + 0.5).rem_euclid(1.0);
        let (px, py) = (ru * columns as f32, rv * rows as f32);
        let (column, row) = (px.floor() as i32, py.floor() as i32);
        let t = py - row as f32;
        let eased = match interpolation {
            0 => t,
            1 => t * t * (3.0 - 2.0 * t),
            _ => t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
        };
        let (a, b) = (value(column, row), value(column, row + 1));
        [a + (b - a) * eased * smoothness, 0.0, 0.0, 1.0]
    })])
}
