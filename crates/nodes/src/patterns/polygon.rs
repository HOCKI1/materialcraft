use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("polygon", "Polygon", CATEGORY)
        .desc("Regular N-sided polygon generator (triangle, pentagon, hexagon, octagon, etc.) with rotation, scale, and corner rounding.")
        .int("sides", "Sides", 5, 3, 32)
        .float("size", "Size", 0.8, 0.05, 1.5)
        .angle("rotation", "Rotation", 0.0)
        .float("roundness", "Roundness", 0.0, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("polygon_1", "Polygon 1", CATEGORY)
        .desc("Polygon built from triangular slices with explode, slice size, optional gradient slices and tiling.")
        .int("sides", "Sides", 6, 3, 32)
        .float("explode", "Explode", 0.0, 0.0, 1.0)
        .float("triangle_size", "Triangle Size", 1.0, 0.0, 1.0)
        .float("scale", "Scale", 0.8, 0.0, 1.0)
        .boolean("auto_scale", "Auto Scale", false)
        .angle("rotation", "Rotation", 0.0)
        .boolean("gradient", "Gradient", false)
        .boolean("gradient_invert", "Gradient Invert", false)
        .int("tiling", "Tiling", 1, 1, 16)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .boolean("non_square_tiling", "Non Square Tiling", false)
        .gray_out()
        .cook(cook_sliced)
}

pub(crate) fn definition_2() -> NodeDefinition {
    node("polygon_2", "Polygon 2", CATEGORY)
        .desc("Smooth gradient polygon with curve and gradient contrast controls.")
        .int("sides", "Sides", 5, 3, 32)
        .float("scale", "Scale", 0.8, 0.0, 1.0)
        .angle("rotation", "Rotation", 0.0)
        .float("curve", "Curve", 0.0, -1.0, 1.0)
        .float("gradient", "Gradient", 1.0, 0.0, 1.0)
        .boolean("invert_gradient", "Invert Gradient", false)
        .boolean("auto_scale", "Auto Scale", false)
        .boolean("non_square_expansion", "Non Square Expansion", false)
        .gray_out()
        .cook(cook_beveled)
}

fn cook_sliced(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let sides = context.i("sides").clamp(3, 32);
    let explode = context.f("explode").clamp(0.0, 1.0);
    let tri_size = context.f("triangle_size").clamp(0.01, 1.0);
    let radius = if context.b("auto_scale") { 0.5 } else { context.f("scale").clamp(0.0, 1.0) * 0.5 };
    let rot = context.f("rotation") * PI;
    let gradient = context.b("gradient");
    let invert = context.b("gradient_invert");
    let tiling = context.i("tiling").clamp(1, 16) as f32;
    let (asp_x, asp_y) = if context.b("non_square_expansion") { super::gradient_axial::aspect(context) } else { (1.0, 1.0) };
    let tile_axes =
        if context.b("non_square_tiling") && context.b("non_square_expansion") { (asp_x.round().max(1.0), asp_y.round().max(1.0)) } else { (1.0, 1.0) };

    let sector = 2.0 * PI / sides as f32;
    let half = sector * 0.5;
    let apothem = radius * half.cos();
    let tan_half = half.tan();
    let centroid = apothem * 2.0 / 3.0;
    let push = explode * radius * 0.5;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let tx = (u * tiling * tile_axes.0).rem_euclid(1.0);
        let ty = (v * tiling * tile_axes.1).rem_euclid(1.0);
        let x = (tx - 0.5) * asp_x;
        let y = (ty - 0.5) * asp_y;
        let (cr, sr) = (rot.cos(), rot.sin());
        let px = x * cr - y * sr;
        let py = x * sr + y * cr;

        for k in 0..sides {
            let a = k as f32 * sector;
            let (ca, sa) = (a.cos(), a.sin());
            // Move into the slice frame (x along the slice bisector), undoing the explode shift.
            let qx = px * ca + py * sa - push;
            let qy = -px * sa + py * ca;
            // Triangle size scales the slice about its centroid.
            let sx = centroid + (qx - centroid) / tri_size;
            let sy = qy / tri_size;
            if sx >= 0.0 && sx <= apothem && sy.abs() <= sx * tan_half {
                let val = if gradient {
                    let g = (sx / apothem.max(1e-5)).clamp(0.0, 1.0);
                    if invert { 1.0 - g } else { g }
                } else {
                    1.0
                };
                return [val, 0.0, 0.0, 1.0];
            }
        }
        [0.0, 0.0, 0.0, 1.0]
    })])
}

fn cook_beveled(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let sides = context.i("sides").clamp(3, 32) as f32;
    let size = if context.b("auto_scale") { 0.5 } else { context.f("scale").clamp(0.0, 1.0) * 0.5 };
    let rot = context.f("rotation") * PI;
    let gradient = context.f("gradient").clamp(0.0, 1.0);
    let curve = context.f("curve").clamp(-1.0, 1.0);
    let invert = context.b("invert_gradient");
    let (asp_x, asp_y) = super::gradient_axial::aspect(context);

    let cos_r = rot.cos();
    let sin_r = rot.sin();
    let sector_angle = 2.0 * PI / sides;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = (u - 0.5) * asp_x;
        let y = (v - 0.5) * asp_y;

        let rx = x * cos_r - y * sin_r;
        let ry = x * sin_r + y * cos_r;

        let r = (rx * rx + ry * ry).sqrt();
        let mut theta = ry.atan2(rx);
        if theta < 0.0 {
            theta += 2.0 * PI;
        }

        let local_theta = (theta + sector_angle * 0.5).rem_euclid(sector_angle) - sector_angle * 0.5;
        let d = r * local_theta.cos();
        let target_r = size * (sector_angle * 0.5).cos();

        let val = if d <= target_r {
            let t = ((target_r - d) / (target_r * gradient.max(0.01))).clamp(0.0, 1.0);
            let t = t.powf(2.0f32.powf(-curve * 2.0));
            if invert { 1.0 - t } else { t }
        } else {
            0.0
        };

        [val, 0.0, 0.0, 1.0]
    })])
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let sides = context.i("sides").clamp(3, 32) as f32;
    let size = context.f("size").clamp(0.01, 2.0) * 0.5;
    let rot = context.f("rotation") * PI;
    let roundness = context.f("roundness").clamp(0.0, 1.0);

    let cos_r = rot.cos();
    let sin_r = rot.sin();
    let sector_angle = 2.0 * PI / sides;

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = u - 0.5;
        let y = v - 0.5;

        let rx = x * cos_r - y * sin_r;
        let ry = x * sin_r + y * cos_r;

        let r = (rx * rx + ry * ry).sqrt();
        let mut theta = ry.atan2(rx);
        if theta < 0.0 {
            theta += 2.0 * PI;
        }

        // Fold into one sector [-sector_angle / 2, sector_angle / 2]
        let local_theta = (theta + sector_angle * 0.5).rem_euclid(sector_angle) - sector_angle * 0.5;

        // Inscribed radius distance to polygon edge: r * cos(local_theta) <= apothem
        let d = r * local_theta.cos();
        let target_r = size * (sector_angle * 0.5).cos();

        // Blend with circle for roundness
        let eff_d = d * (1.0 - roundness) + r * roundness;
        let val = if eff_d <= target_r { 1.0 } else { 0.0 };

        [val, 0.0, 0.0, 1.0]
    })])
}
