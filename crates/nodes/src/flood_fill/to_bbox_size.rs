use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("flood_fill_to_bbox_size", "Flood Fill to BBox Size", CATEGORY)
        .desc("Outputs the bounding box size of each flood-filled island, relative to the canvas.")
        .color_in("input", "Flood Fill")
        .choice("output_mode", "Output", &["max(X,Y)", "X", "Y"], 0)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let mode = context.i("output_mode");
    let (w, h) = (context.w, context.h);

    Ok(vec![Image::generate(w, h, Kind::Gray, |x, y| {
        let sample = super::texel(&input, x, y, w, h);
        let (bw, bh) = (sample[2], sample[3]);
        if bw == 0.0 && bh == 0.0 {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let val = match mode {
            1 => bw,
            2 => bh,
            _ => bw.max(bh),
        };
        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
