use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub const CYCLES: &[&str] = &["Clamp", "Repeat", "Mirror"];

pub(crate) fn definition() -> NodeDefinition {
    node("gradient_linear", "Gradient Linear", CATEGORY)
        .desc("Generates a linear ramp gradient with angle, repetition, and cycling modes.")
        .generator()
        .angle("angle", "Angle", 0.0)
        .int("tiling", "Tiling", 1, 1, 64)
        .choice("cycle", "Cycle mode", CYCLES, 0)
        .boolean("reverse", "Reverse", false)
        .gray_out()
        .cook(cook)
}

pub const ROTATIONS: &[&str] = &["0", "90", "180", "270"];

pub(crate) fn definition_1() -> NodeDefinition {
    node("gradient_linear_1", "Gradient Linear 1", CATEGORY)
        .desc("Linear ramp from black to white, repeated by Tiling.")
        .generator()
        .int("tiling", "Tiling", 1, 1, 16)
        .choice("rotation", "Rotation", ROTATIONS, 0)
        .gray_out()
        .cook(|ctx| cook_numbered(ctx, 1))
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("gradient_linear_2", "Gradient Linear 2", CATEGORY)
        .desc("Linear gradient with a rounded (sinusoidal) black-white-black profile.")
        .generator()
        .int("tiling", "Tiling", 1, 1, 16)
        .choice("rotation", "Rotation", ROTATIONS, 0)
        .gray_out()
        .cook(|ctx| cook_numbered(ctx, 2))
}

pub(crate) fn definition_3() -> NodeDefinition {
    node("gradient_linear_3", "Gradient Linear 3", CATEGORY)
        .desc("Linear gradient with a sharp straight slope and a controllable peak Position.")
        .generator()
        .int("tiling", "Tiling", 1, 1, 16)
        .float("position", "Position", 0.5, 0.0, 1.0)
        .choice("rotation", "Rotation", ROTATIONS, 0)
        .gray_out()
        .cook(|ctx| cook_numbered(ctx, 3))
}

fn cook_numbered(context: &CookContext<'_>, kind: i32) -> CookResult {
    let tiling = context.i("tiling").clamp(1, 16) as f32;
    let angle = context.i("rotation").clamp(0, 3) as f32 * PI * 0.5;
    let position = if kind == 3 { context.f("position").clamp(0.0, 1.0) } else { 0.5 };
    let (cos_a, sin_a) = (angle.cos(), angle.sin());
    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f - 0.5;
        let v = (y as f32 + 0.5) / h_f - 0.5;
        let t = (u * cos_a + v * sin_a + 0.5) * tiling;
        let f = t.rem_euclid(1.0);
        let val = match kind {
            1 => f,
            2 => 0.5 - 0.5 * (f * 2.0 * PI).cos(),
            _ => {
                if f < position {
                    f / position.max(1e-4)
                } else {
                    (1.0 - f) / (1.0 - position).max(1e-4)
                }
            }
        };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })])
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let angle = context.f("angle") * 2.0 * PI;
    let tiling = context.i("tiling").max(1) as f32;
    let cycle = context.i("cycle");
    let reverse = context.b("reverse");
    cook_internal(context, angle, tiling, cycle, reverse)
}

fn cook_internal(context: &CookContext<'_>, angle: f32, tiling: f32, cycle: i32, reverse: bool) -> CookResult {
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;

        let dx = u - 0.5;
        let dy = v - 0.5;

        let proj = dx * sin_a - dy * cos_a + 0.5;
        let scaled = proj * tiling;

        let val = match cycle {
            // Repeat
            1 => scaled.rem_euclid(1.0),
            // Mirror
            2 => 1.0 - (scaled.rem_euclid(2.0) - 1.0).abs(),
            // Clamp (default)
            _ => scaled.clamp(0.0, 1.0),
        };

        let val = if reverse { 1.0 - val } else { val };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 0.0]
    })])
}
