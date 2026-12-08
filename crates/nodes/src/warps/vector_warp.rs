use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

const VECTOR_FORMATS: &[&str] = &["Vector (RG)", "Normal Map (OpenGL)", "Normal Map (DirectX)"];

pub(crate) fn grayscale_definition() -> NodeDefinition {
    node("vector_warp_grayscale", "Vector Warp Grayscale", CATEGORY)
        .desc("Warps a grayscale input using a 2D vector map (R=X displacement, G=Y displacement).")
        .gray_in("input", "Input")
        .primary_input("input")
        .color_in("vector_map", "Vector Map")
        .float("intensity", "Intensity", 0.1, 0.0, 1.0)
        .choice("vector_format", "Vector Format", VECTOR_FORMATS, 0)
        .gray_out()
        .cook(cook_grayscale)
}

pub(crate) fn color_definition() -> NodeDefinition {
    node("vector_warp_color", "Vector Warp Color", CATEGORY)
        .desc("Warps a color input using a 2D vector map (R=X displacement, G=Y displacement).")
        .color_in("input", "Input")
        .primary_input("input")
        .color_in("vector_map", "Vector Map")
        .float("intensity", "Intensity", 0.1, 0.0, 1.0)
        .choice("vector_format", "Vector Format", VECTOR_FORMATS, 0)
        .color_out()
        .cook(cook_color)
}

fn cook_grayscale(context: &CookContext<'_>) -> CookResult {
    let input = context.gray_or(0, 0.0);
    cook_impl(context, &input, Kind::Gray)
}

fn cook_color(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    cook_impl(context, &input, Kind::Color)
}

fn cook_impl(context: &CookContext<'_>, input: &Image, kind: Kind) -> CookResult {
    let vector_map = context.sized(1);
    let intensity = context.f("intensity").clamp(0.0, 1.0);
    // Normal map vectors point away from the surface slope; DirectX flips the green channel.
    let flip_y = context.i("vector_format") == 2;
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, kind, |u, v| {
        let (du, dv) = if let Some(vm) = &vector_map {
            let sample = vm.sample_axes(u, v, tiling);
            let gy = if flip_y { 1.0 - sample[1] } else { sample[1] };
            ((sample[0] * 2.0 - 1.0) * intensity, (gy * 2.0 - 1.0) * intensity)
        } else {
            (0.0, 0.0)
        };

        input.sample_axes(u + du, v + dv, tiling)
    })])
}
