use super::CATEGORY;
use super::common::{SAMPLING, hash01, mirror_repeat, sample_or_bg, snap_quarter};
use crate::{CookContext, CookResult, NodeDefinition, node, ops};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

const OFFSET_MODES: &[&str] = &["Manual", "Random"];

pub(crate) fn definition_clone() -> NodeDefinition {
    node("clone", "Clone", CATEGORY)
        .desc("Copies the source, shifted by an offset, onto itself wherever the mask is white.")
        .any_in("input", "Source")
        .primary_input("input")
        .gray_in("mask", "Mask")
        .float2("offset", "Offset", [0.0, 0.0], -1.0, 1.0)
        .float("blur_mask", "Blur Mask", 0.0, 0.0, 10.0)
        .any_out()
        .cook(cook_clone)
}

pub(crate) fn definition_mirror() -> NodeDefinition {
    node("mirror", "Mirror", CATEGORY)
        .desc("Mirrors the image across a vertical axis, a horizontal axis, or both (corner).")
        .any_in("input", "Input")
        .primary_input("input")
        .choice("mode", "Mode", &["Mirror Axis X", "Mirror Axis Y", "Corner"], 0)
        .float("axis_x_offset", "Axis X Offset", 0.5, 0.0, 1.0)
        .float("axis_y_offset", "Axis Y Offset", 0.5, 0.0, 1.0)
        .boolean("invert_axis_x", "Invert Axis X", false)
        .boolean("invert_axis_y", "Invert Axis Y", false)
        .choice("corner_type", "Corner Type", &["Top Left", "Top Right", "Bottom Left", "Bottom Right"], 0)
        .any_out()
        .cook(cook_mirror)
}

pub(crate) fn definition_safe_transform() -> NodeDefinition {
    node("safe_transform", "Safe Transform", CATEGORY)
        .desc("Tiles, offsets, rotates and mirrors the input while keeping it seamless: tile-safe rotation snaps to quarter turns.")
        .any_in("input", "Input")
        .primary_input("input")
        .int("tile", "Tile", 1, 1, 16)
        .choice("offset_mode", "Offset Mode", OFFSET_MODES, 0)
        .float2("offset", "Offset", [0.0, 0.0], -1.0, 1.0)
        .float("rotation", "Rotation", 0.0, 0.0, 1.0)
        .boolean("tile_safe_rotation", "Tile Safe Rotation", true)
        .choice("symmetry", "Symmetry", &["None", "Mirror X", "Mirror Y", "Mirror XY"], 0)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 0.0])
        .choice("mipmap_mode", "Mipmap Mode", &["Automatic", "Manual"], 0)
        .int("mipmap_level", "Mipmap Level", 0, 0, 12)
        .any_out()
        .cook(cook_safe_transform)
}

pub(crate) fn definition_non_square_transform() -> NodeDefinition {
    node("non_square_transform", "Non-Square Transform", CATEGORY)
        .desc("Tiles, offsets and rotates the input for non-square outputs; automatic tiling follows the output aspect ratio.")
        .any_in("input", "Input")
        .primary_input("input")
        .choice("tile_mode", "Tile Mode", &["Automatic", "Manual"], 0)
        .float2("tile", "Tile", [1.0, 1.0], 1.0, 16.0)
        .float2("offset", "Offset", [0.0, 0.0], -1.0, 1.0)
        .float("rotation", "Rotation", 0.0, 0.0, 1.0)
        .boolean("safe_rotation", "Safe Rotation", true)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 0.0])
        .any_out()
        .cook(cook_non_square_transform)
}

pub(crate) fn definition_non_uniform_rotation() -> NodeDefinition {
    node("non_uniform_rotation", "Non-Uniform Rotation", CATEGORY)
        .desc("Rotates every pixel by an angle read from a rotation map, optionally around a per-pixel pivot read from a pivot position map.")
        .any_in("input", "Input")
        .primary_input("input")
        .gray_in("rotation_map", "Rotation Map")
        .color_in("pivot_position_map", "Pivot Position Map")
        .float("rotation_angle_multiplier", "Rotation Angle Multiplier", 1.0, 0.0, 1.0)
        .float("rotation_angle_offset", "Rotation Angle Offset", 0.0, 0.0, 1.0)
        .boolean("use_pivot_position_map", "Use Pivot Position Map", false)
        .float2("pivot_position", "Pivot Position", [0.5, 0.5], 0.0, 1.0)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 0.0])
        .choice("filtering_mode", "Filtering Mode", SAMPLING, 0)
        .any_out()
        .cook(cook_non_uniform_rotation)
}

pub(crate) fn definition_skew() -> NodeDefinition {
    node("skew", "Skew", CATEGORY)
        .desc("Shears the image along an axis, around the centre or a corner.")
        .any_in("input", "Input")
        .primary_input("input")
        .choice("axis", "Axis", &["Horizontal", "Vertical"], 0)
        .float("amount", "Amount", 0.0, -1.0, 1.0)
        .choice("align", "Align", &["Center", "Top Left", "Bottom Right"], 0)
        .any_out()
        .cook(cook_skew)
}

fn cook_clone(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let mask = context.sized(1).map(|m| m.to_gray());
    let offset = context.v2("offset");
    let blur = context.f("blur_mask").clamp(0.0, 10.0);
    let tiling = context.tiling_axes();

    let mask = mask.map(|m| if blur > 0.0 { ops::gaussian(&m, blur * context.w.min(context.h) as f32 / 256.0, context.tile) } else { m });

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let base = input.sample_axes(u, v, tiling);
        let weight = mask.as_ref().map_or(1.0, |m| m.sample_axes(u, v, tiling)[0].clamp(0.0, 1.0));
        if weight <= 0.0 {
            return base;
        }
        let cloned = input.sample_axes(u - offset[0], v - offset[1], tiling);
        let mut out = base;
        for c in 0..4 {
            out[c] = base[c] + (cloned[c] - base[c]) * weight;
        }
        out
    })])
}

fn cook_mirror(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let mode = context.i("mode");
    let cx = context.f("axis_x_offset").clamp(0.0, 1.0);
    let cy = context.f("axis_y_offset").clamp(0.0, 1.0);
    let corner = context.i("corner_type");
    // The kept side of each axis: left/top unless inverted.
    let (mut keep_left, mut keep_top) = (!context.b("invert_axis_x"), !context.b("invert_axis_y"));
    if mode == 2 {
        keep_left = matches!(corner, 0 | 2);
        keep_top = matches!(corner, 0 | 1);
    }
    let tiling = context.tiling_axes();

    let fold = |t: f32, c: f32, keep_low: bool| if keep_low { c - (t - c).abs() } else { c + (t - c).abs() };

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let su = if mode == 0 || mode == 2 { fold(u, cx, keep_left) } else { u };
        let sv = if mode == 1 || mode == 2 { fold(v, cy, keep_top) } else { v };
        input.sample_axes(su, sv, tiling)
    })])
}

fn cook_safe_transform(context: &CookContext<'_>) -> CookResult {
    let mut input = context.any_or(0, Kind::Color, [0.0; 4]);
    let tile = context.i("tile").clamp(1, 16) as f32;
    let mut offset = context.v2("offset");
    if context.i("offset_mode") == 1 {
        offset = [hash01(context.seed, 1), hash01(context.seed, 2)];
    }
    let safe = context.b("tile_safe_rotation");
    let turns = if safe { snap_quarter(context.f("rotation")) } else { context.f("rotation") };
    let angle = turns * 2.0 * PI;
    let symmetry = context.i("symmetry");
    let bg = context.v4("background_color");
    let tiling = context.tiling_axes();
    let wrap = [tiling[0] || safe, tiling[1] || safe];

    if context.i("mipmap_mode") == 1 {
        let level = context.i("mipmap_level").clamp(0, 12);
        if level > 0 {
            input = ops::gaussian(&input, 0.5 * (1 << level) as f32, true);
        }
    }

    let (sin_a, cos_a) = angle.sin_cos();
    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let (x, y) = (u - 0.5, v - 0.5);
        let su = cos_a * x - sin_a * y + 0.5 - offset[0];
        let sv = sin_a * x + cos_a * y + 0.5 - offset[1];
        // Outside of the transformed tile only wrapping axes continue; others show the background.
        if (!wrap[0] && !(0.0..=1.0).contains(&su)) || (!wrap[1] && !(0.0..=1.0).contains(&sv)) {
            return bg;
        }
        let (tu, tv) = (su * tile, sv * tile);
        let tu = if symmetry == 1 || symmetry == 3 { mirror_repeat(tu) } else { tu };
        let tv = if symmetry == 2 || symmetry == 3 { mirror_repeat(tv) } else { tv };
        input.sample_axes(tu, tv, [true, true])
    })])
}

fn cook_non_square_transform(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let (w, h) = (context.w as f32, context.h as f32);
    let tile = if context.i("tile_mode") == 0 {
        [(w / h).max(1.0).round(), (h / w).max(1.0).round()]
    } else {
        let t = context.v2("tile");
        [t[0].round().clamp(1.0, 16.0), t[1].round().clamp(1.0, 16.0)]
    };
    let offset = context.v2("offset");
    let safe = context.b("safe_rotation");
    let turns = if safe { snap_quarter(context.f("rotation")) } else { context.f("rotation") };
    let (sin_a, cos_a) = (turns * 2.0 * PI).sin_cos();
    let bg = context.v4("background_color");
    let tiling = context.tiling_axes();
    let wrap = [tiling[0] || safe, tiling[1] || safe];

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let (x, y) = (u - 0.5, v - 0.5);
        let su = cos_a * x - sin_a * y + 0.5 - offset[0];
        let sv = sin_a * x + cos_a * y + 0.5 - offset[1];
        sample_or_bg(&input, su * tile[0], sv * tile[1], wrap_scaled(wrap, tile), bg, false)
    })])
}

/// Wrapping on an axis that is tiled more than once is always possible inside the tiled range.
fn wrap_scaled(wrap: [bool; 2], tile: [f32; 2]) -> [bool; 2] {
    [wrap[0] || tile[0] > 1.0, wrap[1] || tile[1] > 1.0]
}

fn cook_non_uniform_rotation(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let rotation = context.sized(1).map(|m| m.to_gray());
    let pivot_map = context.sized(2);
    let multiplier = context.f("rotation_angle_multiplier");
    let offset = context.f("rotation_angle_offset");
    let use_map = context.b("use_pivot_position_map");
    let pivot = context.v2("pivot_position");
    let bg = context.v4("background_color");
    let nearest = context.i("filtering_mode") == 1;
    let tiling = context.tiling_axes();
    let aspect = context.w as f32 / context.h as f32;

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let map = rotation.as_ref().map_or(1.0, |m| m.sample_axes(u, v, tiling)[0]);
        let angle = (map * multiplier + offset) * 2.0 * PI;
        let (px, py) = match (&pivot_map, use_map) {
            (Some(p), true) => {
                let c = p.sample_axes(u, v, tiling);
                (c[0], c[1])
            }
            _ => (pivot[0], pivot[1]),
        };
        let (sin_a, cos_a) = angle.sin_cos();
        let (dx, dy) = ((u - px) * aspect, v - py);
        let su = px + (cos_a * dx - sin_a * dy) / aspect;
        let sv = py + sin_a * dx + cos_a * dy;
        sample_or_bg(&input, su, sv, tiling, bg, nearest)
    })])
}

fn cook_skew(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let horizontal = context.i("axis") == 0;
    let amount = context.f("amount").clamp(-1.0, 1.0);
    let anchor = match context.i("align") {
        1 => 0.0,
        2 => 1.0,
        _ => 0.5,
    };
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(context.w, context.h, input.kind(), |u, v| {
        let (su, sv) = if horizontal { (u - amount * (v - anchor), v) } else { (u, v - amount * (u - anchor)) };
        input.sample_axes(su, sv, tiling)
    })])
}
