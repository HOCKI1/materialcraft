use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("flood_fill_to_position", "Flood Fill to Position", CATEGORY)
        .desc("Outputs the centre position of each flood-filled island: X in red, Y in green.")
        .color_in("input", "Flood Fill")
        .primary_input("input")
        .color_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let (w, h) = (context.w, context.h);

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let sample = super::texel(&input, x, y, w, h);
        if sample[2] == 0.0 && sample[3] == 0.0 {
            return [0.0, 0.0, 0.0, 1.0];
        }
        [sample[0], sample[1], 0.0, 1.0]
    })])
}
