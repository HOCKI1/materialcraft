use super::CATEGORY;
use super::gradient_axial::aspect;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub const RADIAL_SHAPES: &[&str] = &["Cone", "Hemisphere"];

/// Gradient Circular: an angular sweep around Point 1 that starts at the direction of Point 2.
pub(crate) fn definition() -> NodeDefinition {
    node("gradient_circular", "Gradient Circular", CATEGORY)
        .desc("Angular sweep gradient around Point 1, starting at the direction of Point 2.")
        .generator()
        .float2("point_1", "Point 1", [0.5, 0.5], 0.0, 1.0)
        .float2("point_2", "Point 2", [1.0, 0.5], 0.0, 1.0)
        .boolean("clockwise", "Clockwise", true)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(cook_circular)
}

/// Gradient Radial: white at Point 1 falling to black at the distance of Point 2.
pub(crate) fn definition_radial() -> NodeDefinition {
    node("gradient_radial", "Gradient Radial", CATEGORY)
        .desc("Radial gradient from white at Point 1 (centre) to black at Point 2 (radius), as a cone or hemisphere.")
        .generator()
        .choice("shape", "Shape", RADIAL_SHAPES, 0)
        .float2("point_1", "Point 1", [0.5, 0.5], 0.0, 1.0)
        .float2("point_2", "Point 2", [1.0, 0.5], 0.0, 1.0)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(cook_radial)
}

fn cook_circular(context: &CookContext<'_>) -> CookResult {
    let p1 = context.v2("point_1");
    let p2 = context.v2("point_2");
    let clockwise = context.b("clockwise");
    let (ax, ay) = aspect(context);
    let start = (-(p2[1] - p1[1]) * ay).atan2((p2[0] - p1[0]) * ax);
    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;
        let dx = (u - p1[0]) * ax;
        let dy = -(v - p1[1]) * ay;
        let mut theta = dy.atan2(dx) - start;
        if clockwise {
            theta = -theta;
        }
        [(theta / (2.0 * PI)).rem_euclid(1.0), 0.0, 0.0, 0.0]
    })])
}

fn cook_radial(context: &CookContext<'_>) -> CookResult {
    let p1 = context.v2("point_1");
    let p2 = context.v2("point_2");
    let hemisphere = context.i("shape") == 1;
    let (ax, ay) = aspect(context);
    let radius = (((p2[0] - p1[0]) * ax).powi(2) + ((p2[1] - p1[1]) * ay).powi(2)).sqrt().max(1e-5);
    let (w_f, h_f) = (context.w as f32, context.h as f32);

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let u = (x as f32 + 0.5) / w_f;
        let v = (y as f32 + 0.5) / h_f;
        let d = ((((u - p1[0]) * ax).powi(2) + ((v - p1[1]) * ay).powi(2)).sqrt() / radius).clamp(0.0, 1.0);
        let val = if hemisphere { (1.0 - d * d).sqrt() } else { 1.0 - d };
        [val, 0.0, 0.0, 0.0]
    })])
}
