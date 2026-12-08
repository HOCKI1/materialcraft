use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

const TRANSFER_MODES: &[&str] = &["Copy", "Add", "Subtract", "Multiply", "Add Sub", "Max", "Min"];

pub(crate) fn definition_symmetry() -> NodeDefinition {
    node("symmetry", "Symmetry", CATEGORY)
        .desc("Mirrors one half (or quadrant) of the image onto the rest across the centre axes or diagonals, combining the two with the transfer mode.")
        .any_in("input", "Input")
        .primary_input("input")
        .choice(
            "symmetry_mode",
            "Symmetry Mode",
            &[
                "Mirror Y",
                "Mirror X",
                "Diagonal Left",
                "Diagonal Right",
                "Mirror X/Y",
                "Mirror X / Mirror Y",
                "Diagonal Left / Diagonal Right",
                "Diagonal Right / Diagonal Left",
            ],
            1,
        )
        .choice("transfer_mode", "Transfer Mode", TRANSFER_MODES, 0)
        .any_out()
        .cook(cook_symmetry)
}

pub(crate) fn definition_symmetry_slice() -> NodeDefinition {
    node("symmetry_slice", "Symmetry Slice", CATEGORY)
        .desc("Mirrors one side of the image onto the other along a line or into a corner, then blends the original back in.")
        .any_in("input", "Input")
        .primary_input("input")
        .choice(
            "symmetry_mode",
            "Symmetry Mode",
            &["Horizontal", "Vertical", "Diagonal Left-Right", "Diagonal Right-Left", "Vertical Invert", "Corner", "Diagonal Corner"],
            0,
        )
        .choice("transfer_mode", "Transfer Mode", TRANSFER_MODES, 0)
        .float("blend", "Blend", 0.0, 0.0, 1.0)
        .boolean("flip_side", "Flip Side", false)
        .boolean("flip_side2", "Flip Side2", false)
        .any_out()
        .cook(cook_symmetry_slice)
}

/// One mirroring step. `fold` maps a point to the point it is copied from, or `None` on the origin side.
#[derive(Clone, Copy)]
enum Step {
    /// Reflection across a vertical (`u = 0.5`) line.
    MirrorX,
    /// Reflection across a horizontal (`v = 0.5`) line.
    MirrorY,
    /// Reflection across the `u = v` diagonal.
    DiagonalLeft,
    /// Reflection across the `u + v = 1` diagonal.
    DiagonalRight,
    /// Point reflection through the centre.
    Point,
    /// Both axis reflections at once.
    Corner,
    /// Both diagonal reflections at once.
    DiagonalCorner,
}

fn fold(step: Step, u: f32, v: f32, flip: bool, flip2: bool) -> Option<(f32, f32)> {
    // A side is the destination when its signed distance is positive.
    let dest = |d: f32, f: bool| if f { d < 0.0 } else { d > 0.0 };
    match step {
        Step::MirrorX => dest(u - 0.5, flip).then_some((1.0 - u, v)),
        Step::MirrorY => dest(v - 0.5, flip).then_some((u, 1.0 - v)),
        Step::DiagonalLeft => dest(v - u, flip).then_some((v, u)),
        Step::DiagonalRight => dest(u + v - 1.0, flip).then_some((1.0 - v, 1.0 - u)),
        Step::Point => dest(u - 0.5, flip).then_some((1.0 - u, 1.0 - v)),
        Step::Corner => {
            let (dx, dy) = (dest(u - 0.5, flip), dest(v - 0.5, flip2));
            (dx || dy).then_some((if dx { 1.0 - u } else { u }, if dy { 1.0 - v } else { v }))
        }
        Step::DiagonalCorner => {
            let (mut su, mut sv, mut moved) = (u, v, false);
            if dest(sv - su, flip) {
                (su, sv, moved) = (sv, su, true);
            }
            if dest(su + sv - 1.0, flip2) {
                (su, sv, moved) = (1.0 - sv, 1.0 - su, true);
            }
            moved.then_some((su, sv))
        }
    }
}

fn transfer(mode: i32, dest: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let mut out = dest;
    for c in 0..3 {
        let (d, s) = (dest[c], src[c]);
        out[c] = match mode {
            1 => d + s,
            2 => d - s,
            3 => d * s,
            4 => d + (s - 0.5),
            5 => d.max(s),
            6 => d.min(s),
            _ => s,
        }
        .clamp(0.0, 1.0);
    }
    if mode == 0 {
        out[3] = src[3];
    }
    out
}

fn apply(image: &Image, kind: Kind, w: u32, h: u32, step: Step, mode: i32, flip: bool, flip2: bool, tiling: [bool; 2]) -> Image {
    Image::generate_uv(w, h, kind, |u, v| {
        let own = image.sample_axes(u, v, tiling);
        match fold(step, u, v, flip, flip2) {
            Some((su, sv)) => transfer(mode, own, image.sample_axes(su, sv, tiling)),
            None => own,
        }
    })
}

fn cook_symmetry(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let kind = input.kind();
    let mode = context.i("transfer_mode");
    let tiling = context.tiling_axes();
    let run = |image: &Image, step| apply(image, kind, context.w, context.h, step, mode, false, false, tiling);

    let result = match context.i("symmetry_mode") {
        0 => run(&input, Step::MirrorY),
        2 => run(&input, Step::DiagonalLeft),
        3 => run(&input, Step::DiagonalRight),
        4 => run(&input, Step::Corner),
        5 => run(&run(&input, Step::MirrorX), Step::MirrorY),
        6 => run(&run(&input, Step::DiagonalLeft), Step::DiagonalRight),
        7 => run(&run(&input, Step::DiagonalRight), Step::DiagonalLeft),
        _ => run(&input, Step::MirrorX),
    };
    Ok(vec![result])
}

fn cook_symmetry_slice(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let kind = input.kind();
    let tiling = context.tiling_axes();
    let step = match context.i("symmetry_mode") {
        1 => Step::MirrorY,
        2 => Step::DiagonalLeft,
        3 => Step::DiagonalRight,
        4 => Step::Point,
        5 => Step::Corner,
        6 => Step::DiagonalCorner,
        _ => Step::MirrorX,
    };
    let blend = context.f("blend").clamp(0.0, 1.0);
    let result = apply(&input, kind, context.w, context.h, step, context.i("transfer_mode"), context.b("flip_side"), context.b("flip_side2"), tiling);
    if blend <= 0.0 {
        return Ok(vec![result]);
    }
    Ok(vec![Image::generate_uv(context.w, context.h, kind, |u, v| {
        let (a, b) = (result.sample_axes(u, v, tiling), input.sample_axes(u, v, tiling));
        [a[0] + (b[0] - a[0]) * blend, a[1] + (b[1] - a[1]) * blend, a[2] + (b[2] - a[2]) * blend, a[3] + (b[3] - a[3]) * blend]
    })])
}
