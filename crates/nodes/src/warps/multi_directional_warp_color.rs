use super::CATEGORY;
use super::multi_directional_warp::{DIRECTION_OPTIONS, MODES};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;

pub(crate) fn definition() -> NodeDefinition {
    node("multi_directional_warp_color", "Multi Directional Warp Color", CATEGORY)
        .desc("Warps a colour image along 1, 2 or 4 directions at once, driven by an intensity map, and combines the results.")
        .color_in("input", "Input")
        .primary_input("input")
        .gray_in("warp", "Intensity Input")
        .choice("directions", "Directions", DIRECTION_OPTIONS, 2)
        .choice("mode", "Mode", MODES, 0)
        .float("warp_angle", "Warp Angle", 0.0, 0.0, 1.0)
        .float("intensity", "Intensity", 10.0, 0.0, 20.0)
        .color_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    Ok(vec![super::multi_directional_warp::warp_image(context, &input)])
}
