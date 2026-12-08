use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("flood_fill_to_index", "Flood Fill to Index", CATEGORY)
        .desc("Outputs a deterministic row-major index for each flood-filled island, normalised or as an integer.")
        .color_in("input", "Flood Fill")
        .primary_input("input")
        .choice("output_mode", "Output", &["Normalised", "Integer"], 0)
        .float("ignore_smaller_than", "Ignore Shape Smaller Than", 0.0, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

fn key(s: [f32; 4]) -> [u32; 4] {
    [s[0].to_bits(), s[1].to_bits(), s[2].to_bits(), s[3].to_bits()]
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let integer = context.i("output_mode") == 1;
    let min_size = context.f("ignore_smaller_than").clamp(0.0, 1.0);
    let (w, h) = (context.w, context.h);

    // Collect distinct islands (flood fill data is constant per island) and order them row-major
    // by their centre, so indices are stable and need no seed.
    let mut islands: Vec<[f32; 4]> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let s = super::texel(&input, x, y, w, h);
            if (s[2] == 0.0 && s[3] == 0.0) || s[2].max(s[3]) < min_size {
                continue;
            }
            islands.push(s);
        }
    }
    islands.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])).then(a[2].total_cmp(&b[2])).then(a[3].total_cmp(&b[3])));
    islands.dedup_by(|a, b| key(*a) == key(*b));
    let count = islands.len().max(1) as f32;

    Ok(vec![Image::generate(w, h, Kind::Gray, |x, y| {
        let s = super::texel(&input, x, y, w, h);
        let found = islands.binary_search_by(|p| p[1].total_cmp(&s[1]).then(p[0].total_cmp(&s[0])).then(p[2].total_cmp(&s[2])).then(p[3].total_cmp(&s[3])));
        match found {
            Ok(i) if integer => [i as f32 + 1.0, 0.0, 0.0, 1.0],
            Ok(i) => [(i as f32 + 1.0) / count, 0.0, 0.0, 1.0],
            Err(_) => [0.0, 0.0, 0.0, 1.0],
        }
    })])
}
