use super::CATEGORY;
use super::formats::{DEFAULT_FORMAT, FORMATS, integrate_normals, is_directx, normalize_height, relief_balance};
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind, Limits};

pub(crate) fn definition() -> NodeDefinition {
    node("normal_to_height", "Normal to Height", CATEGORY)
        .desc("Reconstructs an estimated height map from a tangent-space normal map by integrating its slopes.")
        .color_in("input", "Normal Map")
        .primary_input("input")
        .choice("normal_format", "Normal Format", FORMATS, DEFAULT_FORMAT)
        .float("relief_balance", "Relief Balance", 0.5, 0.0, 1.0)
        .float("global_opacity", "Global Opacity", 1.0, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.5, 0.5, 1.0, 1.0]);
    let directx = is_directx(context.i("normal_format"));
    let balance = context.f("relief_balance").clamp(0.0, 1.0);
    let opacity = context.f("global_opacity").clamp(0.0, 1.0);
    let tile = context.tile;

    let solved = integrate_normals(&input, directx, tile, 24);
    let mut height = relief_balance(solved, context.w, context.h, balance, tile)?;
    normalize_height(&mut height);
    for v in &mut height {
        *v = 0.5 + (*v - 0.5) * opacity;
    }
    Ok(vec![Image::from_data(context.w, context.h, Kind::Gray, height, &Limits::default()).map_err(|e| e.to_string())?])
}
