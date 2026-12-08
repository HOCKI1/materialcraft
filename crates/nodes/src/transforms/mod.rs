mod common;
mod crop;
mod geometry;
mod projective;
mod symmetry;
#[cfg(test)]
mod tests;

use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub const CATEGORY: &str = "Filters/Transforms";

pub(crate) fn definition_cartesian_to_polar() -> NodeDefinition {
    node("cartesian_to_polar", "Cartesian To Polar", CATEGORY)
        .desc("Maps rectangular Cartesian coordinates (X, Y) to circular polar coordinates (Angle, Radius).")
        .any_in("input", "Input")
        .primary_input("input")
        .angle("angle_offset", "Angle Offset", 0.0)
        .float("radius_scale", "Radius Scale", 1.0, 0.1, 10.0)
        .any_out()
        .cook(cook_cartesian_to_polar)
}

pub(crate) fn definition_polar_to_cartesian() -> NodeDefinition {
    node("polar_to_cartesian", "Polar to Cartesian", CATEGORY)
        .desc("Converts polar concentric coordinates (Radius, Angle) into rectangular Cartesian layout.")
        .any_in("input", "Input")
        .primary_input("input")
        .angle("angle_offset", "Angle Offset", 0.0)
        .any_out()
        .cook(cook_polar_to_cartesian)
}

fn cook_cartesian_to_polar(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let angle_off = context.f("angle_offset") * PI * 2.0;
    let rad_scale = context.f("radius_scale").max(0.01);
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(w, h, input.kind(), |u, v| {
        let dx = (u - 0.5) * 2.0;
        let dy = (v - 0.5) * 2.0;
        let r = (dx * dx + dy * dy).sqrt() * rad_scale;
        let theta = (dy.atan2(dx) + angle_off).rem_euclid(2.0 * PI) / (2.0 * PI);
        input.sample_axes(theta, r, tiling)
    })])
}

fn cook_polar_to_cartesian(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Color, [0.0; 4]);
    let (w, h) = (context.w, context.h);
    let angle_off = context.f("angle_offset") * PI * 2.0;
    let tiling = context.tiling_axes();

    Ok(vec![Image::generate_uv(w, h, input.kind(), |u, v| {
        let theta = u * 2.0 * PI + angle_off;
        let r = v * 0.5;
        let su = 0.5 + r * theta.cos();
        let sv = 0.5 + r * theta.sin();
        input.sample_axes(su, sv, tiling)
    })])
}

pub(crate) fn defs() -> Vec<NodeDefinition> {
    vec![
        definition_cartesian_to_polar(),
        definition_polar_to_cartesian(),
        geometry::definition_clone(),
        geometry::definition_mirror(),
        geometry::definition_safe_transform(),
        geometry::definition_non_square_transform(),
        geometry::definition_non_uniform_rotation(),
        geometry::definition_skew(),
        symmetry::definition_symmetry(),
        symmetry::definition_symmetry_slice(),
        projective::definition_trapezoid_transform(),
        projective::definition_quad_transform(),
        crop::definition_noise_upscale_1(),
        crop::definition_noise_upscale_2(),
        crop::definition_noise_upscale_3(),
        crop::definition_auto_crop(),
    ]
}
