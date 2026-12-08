use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("gradient_axial", "Gradient Axial", CATEGORY)
        .desc("Gradient from black at Point 1 to white at Point 2 along the axis between them.")
        .generator()
        .float2("point_1", "Point 1", [0.0, 0.5], 0.0, 1.0)
        .float2("point_2", "Point 2", [1.0, 0.5], 0.0, 1.0)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(|ctx| cook_axial(ctx, false))
}

pub(crate) fn definition_reflected() -> NodeDefinition {
    node("gradient_axial_reflected", "Gradient Axial Reflected", CATEGORY)
        .desc("Gradient that starts and ends black and peaks white halfway between Point 1 and Point 2.")
        .generator()
        .float2("point_1", "Point 1", [0.0, 0.5], 0.0, 1.0)
        .float2("point_2", "Point 2", [1.0, 0.5], 0.0, 1.0)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(|ctx| cook_axial(ctx, true))
}

/// Aspect compensation factors for "Non Square Expansion".
pub(super) fn aspect(context: &CookContext<'_>) -> (f32, f32) {
    if !context.b("non_square_expansion") {
        return (1.0, 1.0);
    }
    let (w, h) = (context.w as f32, context.h as f32);
    let m = w.min(h).max(1.0);
    (w / m, h / m)
}

fn cook_axial(context: &CookContext<'_>, reflected: bool) -> CookResult {
    let p1 = context.v2("point_1");
    let p2 = context.v2("point_2");
    let (ax, ay) = aspect(context);
    let dir = [(p2[0] - p1[0]) * ax, (p2[1] - p1[1]) * ay];
    let len2 = (dir[0] * dir[0] + dir[1] * dir[1]).max(1e-8);
    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;
        let t = (((u - p1[0]) * ax) * dir[0] + ((v - p1[1]) * ay) * dir[1]) / len2;
        let t = t.clamp(0.0, 1.0);
        let val = if reflected { 1.0 - (2.0 * t - 1.0).abs() } else { t };
        [val, 0.0, 0.0, 0.0]
    })])
}
