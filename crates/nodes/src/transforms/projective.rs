use super::CATEGORY;
use super::common::{SAMPLING, sample_or_bg};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition_trapezoid_transform() -> NodeDefinition {
    node("trapezoid_transform", "Trapezoid Transform", CATEGORY)
        .desc("Pinches or expands the top and bottom edges to simulate a trapezoidal perspective; uncovered areas show the background color.")
        .any_in("input", "Input")
        .primary_input("input")
        .float("top_scale", "Top Edge Scale", 1.0, 0.01, 4.0)
        .float("bottom_scale", "Bottom Edge Scale", 1.0, 0.01, 4.0)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 0.0])
        .choice("sampling", "Sampling", SAMPLING, 0)
        .any_out()
        .cook(cook_trapezoid_transform)
}

pub(crate) fn definition_quad_transform() -> NodeDefinition {
    node("quad_transform", "Quad Transform", CATEGORY)
        .desc("Maps the image onto an arbitrary quadrilateral given by four corners.")
        .any_in("input", "Input")
        .primary_input("input")
        .float2("corner_tl", "Top Left Corner", [0.0, 0.0], -0.5, 1.5)
        .float2("corner_tr", "Top Right Corner", [1.0, 0.0], -0.5, 1.5)
        .float2("corner_br", "Bottom Right Corner", [1.0, 1.0], -0.5, 1.5)
        .float2("corner_bl", "Bottom Left Corner", [0.0, 1.0], -0.5, 1.5)
        .choice("culling", "Culling", &["None", "Front", "Back"], 0)
        .boolean("enable_tiling", "Enable Tiling", false)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 0.0])
        .choice("sampling", "Sampling", SAMPLING, 0)
        .any_out()
        .cook(cook_quad_transform)
}

fn cook_trapezoid_transform(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let top = context.f("top_scale").clamp(0.01, 10.0);
    let bot = context.f("bottom_scale").clamp(0.01, 10.0);
    let bg = context.v4("background_color");
    let nearest = context.i("sampling") == 1;

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let width_at_v = top * (1.0 - v) + bot * v;
        let su = (u - 0.5) / width_at_v + 0.5;
        sample_or_bg(&input, su, v, [false, false], bg, nearest)
    })])
}

fn cook_quad_transform(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let tl = context.v2("corner_tl");
    let tr = context.v2("corner_tr");
    let br = context.v2("corner_br");
    let bl = context.v2("corner_bl");
    let wrap = [context.b("enable_tiling"); 2];
    let bg = context.v4("background_color");
    let nearest = context.i("sampling") == 1;

    // Signed area of the corner polygon: positive when the winding matches the identity quad.
    let area = 0.5 * ((tl[0] * tr[1] - tr[0] * tl[1]) + (tr[0] * br[1] - br[0] * tr[1]) + (br[0] * bl[1] - bl[0] * br[1]) + (bl[0] * tl[1] - tl[0] * bl[1]));
    let culled = match context.i("culling") {
        1 => area > 0.0,
        2 => area < 0.0,
        _ => false,
    };
    if culled {
        return Ok(vec![Image::filled(context.w, context.h, input.kind(), bg)]);
    }

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        // Bilinear interpolation of the corners.
        let top_x = tl[0] * (1.0 - u) + tr[0] * u;
        let top_y = tl[1] * (1.0 - u) + tr[1] * u;
        let bot_x = bl[0] * (1.0 - u) + br[0] * u;
        let bot_y = bl[1] * (1.0 - u) + br[1] * u;

        let su = top_x * (1.0 - v) + bot_x * v;
        let sv = top_y * (1.0 - v) + bot_y * v;
        sample_or_bg(&input, su, sv, wrap, bg, nearest)
    })])
}
