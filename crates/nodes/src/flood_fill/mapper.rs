use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node, ops};
use craft_texture::{Image, Kind};
use std::f32::consts::TAU;

const PATTERN_COUNT: usize = 8;

pub(crate) fn definition() -> NodeDefinition {
    node("flood_fill_mapper", "Flood Fill Mapper", CATEGORY)
        .desc("Places one of up to eight pattern inputs in every flood-filled island with per-island size, rotation, position and colour control.")
        .color_in("input", "Flood Fill Bbox")
        .primary_input("input")
        .any_in("pattern_1", "Pattern Input 1")
        .any_in("pattern_2", "Pattern Input 2")
        .any_in("pattern_3", "Pattern Input 3")
        .any_in("pattern_4", "Pattern Input 4")
        .any_in("pattern_5", "Pattern Input 5")
        .any_in("pattern_6", "Pattern Input 6")
        .any_in("pattern_7", "Pattern Input 7")
        .any_in("pattern_8", "Pattern Input 8")
        .gray_in("distribution_map", "Pattern Distribution Map")
        .gray_in("scale_map", "Scale Map")
        .gray_in("rotation_map", "Rotation Map")
        .gray_in("luminance_map", "Luminance Offset Map")
        .choice("tiling_mode", "Tiling Mode", &["No Tiling", "H+V"], 1)
        .int("pattern_count", "Pattern Input Number", 1, 1, 8)
        .choice("distribution_mode", "Pattern Distribution Mode", &["Random", "Shape Size", "Distribution Map Input"], 0)
        .float("distribution_jitter", "Pattern Distribution Jittering", 0.0, 0.0, 1.0)
        .choice(
            "size_mode",
            "Size Mode",
            &["Relative to Texture", "Relative to Shape BSphere", "Relative to Largest Shape", "Relative to Smallest Shape", "Fit Shape BBox"],
            4,
        )
        .float2("size", "Size", [1.0, 1.0], 0.0, 1.0)
        .float("scale", "Scale", 1.0, 0.0, 1.0)
        .float("scale_map_multiplier", "Scale Map Multiplier", 1.0, 0.0, 1.0)
        .float("scale_random", "Scale Random", 0.0, -1.0, 1.0)
        .float("rotation", "Rotation", 0.0, 0.0, 1.0)
        .float("rotation_map_multiplier", "Rotation Map Multiplier", 1.0, 0.0, 1.0)
        .float("rotation_random", "Rotation Random", 0.0, 0.0, 1.0)
        .boolean("rotation_autoscale", "Rotation Autoscale", false)
        .float2("position_offset", "Position Offset", [0.5, 0.5], 0.0, 1.0)
        .choice("position_alignment", "Position Offset Alignment", &["Texture", "Pattern"], 0)
        .float("position_random", "Position Offset Random", 0.0, 0.0, 1.0)
        .float("luminance_range", "Luminance Range", 1.0, 0.0, 1.0)
        .float("luminance_range_random", "Luminance Range Random", 0.0, 0.0, 1.0)
        .float("luminance_offset", "Luminance Offset", 0.0, -1.0, 1.0)
        .float("luminance_offset_random", "Luminance Offset Random", 0.0, 0.0, 1.0)
        .float("luminance_map_multiplier", "Luminance Offset Map Multiplier", 1.0, 0.0, 1.0)
        .boolean("is_normal_map", "Is Normal Map", false)
        .choice("normal_format", "Normal Format", &["DirectX", "OpenGL"], 1)
        .float("hsl_adjustment", "HSL Adjustment", 0.0, -1.0, 1.0)
        .float("hsl_random", "HSL Random", 0.0, -1.0, 1.0)
        .float("alpha_adjustment", "Alpha Adjustment", 0.0, -1.0, 1.0)
        .float("alpha_random", "Alpha Random", 0.0, -1.0, 1.0)
        .color("background_color", "Background Color", [0.0, 0.0, 0.0, 1.0])
        .color_out()
        .cook(cook)
}

fn unit(h: u32) -> f32 {
    h as f32 / 4_294_967_295.0
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let patterns: Vec<Option<Image>> = (0..PATTERN_COUNT).map(|i| context.input(1 + i).cloned()).collect();
    let dist_map = context.sized(9);
    let scale_map = context.sized(10);
    let rot_map = context.sized(11);
    let lum_map = context.sized(12);

    let wrap = context.i("tiling_mode") == 1;
    let count = context.i("pattern_count").clamp(1, PATTERN_COUNT as i32) as usize;
    let dist_mode = context.i("distribution_mode");
    let jitter = context.f("distribution_jitter").clamp(0.0, 1.0);
    let size_mode = context.i("size_mode");
    let size = context.v2("size");
    let scale = context.f("scale");
    let scale_map_mul = context.f("scale_map_multiplier").clamp(0.0, 1.0);
    let scale_random = context.f("scale_random").clamp(-1.0, 1.0);
    let rotation = context.f("rotation");
    let rot_map_mul = context.f("rotation_map_multiplier").clamp(0.0, 1.0);
    let rot_random = context.f("rotation_random").clamp(0.0, 1.0);
    let autoscale = context.b("rotation_autoscale");
    let pos = context.v2("position_offset");
    let pattern_aligned = context.i("position_alignment") == 1;
    let pos_random = context.f("position_random").clamp(0.0, 1.0);
    let lum_range = context.f("luminance_range");
    let lum_range_random = context.f("luminance_range_random").clamp(0.0, 1.0);
    let lum_offset = context.f("luminance_offset");
    let lum_offset_random = context.f("luminance_offset_random").clamp(0.0, 1.0);
    let lum_map_mul = context.f("luminance_map_multiplier").clamp(0.0, 1.0);
    let is_normal = context.b("is_normal_map");
    let opengl = context.i("normal_format") == 1;
    let hsl_adjust = context.f("hsl_adjustment");
    let hsl_random = context.f("hsl_random");
    let alpha_adjust = context.f("alpha_adjustment");
    let alpha_random = context.f("alpha_random");
    let bg = context.v4("background_color");
    let seed = context.seed;

    // Extremes of the island sizes, for the largest/smallest relative modes.
    let (mut largest, mut smallest) = (0.0f32, f32::MAX);
    for y in 0..h {
        for x in 0..w {
            let s = super::texel(&input, x, y, w, h);
            if !super::is_background(s) {
                let m = s[2].max(s[3]);
                largest = largest.max(m);
                smallest = smallest.min(m);
            }
        }
    }
    if smallest == f32::MAX {
        smallest = 0.0;
    }
    let range = (largest - smallest).max(1e-6);

    Ok(vec![Image::generate(w, h, Kind::Color, |x, y| {
        let s = super::texel(&input, x, y, w, h);
        if super::is_background(s) {
            return bg;
        }
        let (cu, cv, bw, bh) = (s[0], s[1], s[2], s[3]);
        let px = ((cu * w as f32) as i64).clamp(0, i64::from(w) - 1);
        let py = ((cv * h as f32) as i64).clamp(0, i64::from(h) - 1);

        let base = crate::random::hash((cu * 65536.0).round() as u32 ^ ((cv * 65536.0).round() as u32).wrapping_mul(0xc2b2_ae35) ^ seed);
        let r: Vec<f32> = (0..9u32)
            .scan(base, |st, _| {
                *st = crate::random::hash(st.wrapping_add(0x9e37_79b9));
                Some(unit(*st))
            })
            .collect();
        let rnd = |i: usize| r.get(i).copied().unwrap_or(0.5);

        // Pattern selection.
        let size_norm = ((bw.max(bh) - smallest) / range).clamp(0.0, 1.0);
        let sel = match dist_mode {
            1 => size_norm,
            2 => dist_map.as_ref().map_or(0.0, |m| m.get_gray(px, py, false)),
            _ => (rnd(0) + jitter * (rnd(1) - 0.5)).rem_euclid(1.0),
        };
        let index = ((sel * count as f32) as usize).min(count - 1);
        let pattern = patterns.get(index).and_then(Option::as_ref);

        // Size.
        let (bx, by) = match size_mode {
            0 => (1.0, 1.0),
            1 => {
                let d = bw.hypot(bh);
                (d, d)
            }
            2 => (largest, largest),
            3 => (smallest, smallest),
            _ => (bw, bh),
        };
        let mut factor = scale;
        factor *= 1.0 + (scale_map.as_ref().map_or(1.0, |m| m.get_gray(px, py, false)) - 1.0) * scale_map_mul;
        factor *= if scale_random >= 0.0 { 1.0 + (rnd(2) * 2.0 - 1.0) * scale_random } else { 1.0 + rnd(2) * scale_random };

        let angle = (rotation + rot_map.as_ref().map_or(0.0, |m| m.get_gray(px, py, false)) * rot_map_mul + rnd(3) * rot_random) * TAU;
        let (sin_a, cos_a) = angle.sin_cos();
        if autoscale {
            factor /= (sin_a.abs() + cos_a.abs()).max(1.0);
        }
        let (sx, sy) = ((bx * size[0] * factor).max(1e-5), (by * size[1] * factor).max(1e-5));

        // Position of the pixel relative to the island centre.
        let mut du = (x as f32 + 0.5) / w as f32 - cu;
        let mut dv = (y as f32 + 0.5) / h as f32 - cv;
        if wrap {
            du -= du.round();
            dv -= dv.round();
        }
        let (ox, oy) = ((pos[0] - 0.5) + (rnd(4) - 0.5) * pos_random, (pos[1] - 0.5) + (rnd(5) - 0.5) * pos_random);
        let (ox, oy) = if pattern_aligned { (ox * sx, oy * sy) } else { (ox, oy) };
        let (du, dv) = (du - ox, dv - oy);
        let (rx, ry) = (du * cos_a + dv * sin_a, -du * sin_a + dv * cos_a);
        let (lu, lv) = (rx / sx + 0.5, ry / sy + 0.5);
        if !(0.0..1.0).contains(&lu) || !(0.0..1.0).contains(&lv) {
            return bg;
        }

        let mut c = pattern.map_or([1.0, 1.0, 1.0, 1.0], |p| p.sample_axes(lu, lv, [false, false]));
        if c[3] <= 0.0 && pattern.is_none() {
            return bg;
        }

        if is_normal {
            // Rotate the tangent-space normal by the pattern rotation, working in OpenGL convention.
            let (nx, mut ny) = (c[0] * 2.0 - 1.0, c[1] * 2.0 - 1.0);
            if !opengl {
                ny = -ny;
            }
            let (rx, mut ry) = (nx * cos_a - ny * sin_a, nx * sin_a + ny * cos_a);
            if !opengl {
                ry = -ry;
            }
            c[0] = rx * 0.5 + 0.5;
            c[1] = ry * 0.5 + 0.5;
        } else {
            let range_f = lum_range * (1.0 - rnd(6) * lum_range_random);
            let offset =
                lum_offset + (rnd(7) * 2.0 - 1.0) * lum_offset_random + lum_map.as_ref().map_or(0.0, |m| m.get_gray(px, py, false) - 0.5) * 2.0 * lum_map_mul;
            for ch in c.iter_mut().take(3) {
                *ch = 0.5 + (*ch - 0.5) * range_f + offset;
            }
            let shift = hsl_adjust + (rnd(8) * 2.0 - 1.0) * hsl_random;
            if shift != 0.0 {
                let [hh, ss, ll] = ops::rgb_to_hsl(c);
                let rgb = ops::hsl_to_rgb((hh + shift * 0.5).rem_euclid(1.0), ss, ll);
                c = [rgb[0], rgb[1], rgb[2], c[3]];
            }
        }
        c[3] = (c[3] + alpha_adjust + (rnd(2) * 2.0 - 1.0) * alpha_random).clamp(0.0, 1.0);
        let a = c[3];
        [c[0] * a + bg[0] * (1.0 - a), c[1] * a + bg[1] * (1.0 - a), c[2] * a + bg[2] * (1.0 - a), 1.0]
    })])
}
