use crate::{CookContext, find, resolve_params};
use craft_texture::Image;
use materialcraft_core::Value;
use std::collections::BTreeMap;

fn run(id: &str, input: Image, overrides: &[(&str, Value)]) -> Image {
    let def = find(id).unwrap_or_else(|| panic!("{id} not found"));
    let overrides: BTreeMap<String, Value> = overrides.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect();
    let params = resolve_params(def, &overrides);
    let no_res = |_: &str| None;
    let vars = BTreeMap::new();
    let inputs = [Some(input)];
    let context = CookContext {
        format: materialcraft_core::OutputFormat::F32,
        w: 16,
        h: 16,
        seed: 0,
        tile: false,
        inputs: &inputs,
        params: &params,
        resource: &no_res,
        vars: &vars,
    };
    (def.cook)(&context).expect("cook").remove(0)
}

#[test]
fn test_symmetry_copies_origin_side_across_the_axis() {
    // Bright left half; Mirror X copies the left half onto the right.
    let img = Image::gray(16, 16, |x, _| if x < 8 { 1.0 } else { 0.0 });
    let out = run("symmetry", img, &[("symmetry_mode", Value::Enum(1))]);
    assert!(out.get_gray(12, 4, false) > 0.9);
}

#[test]
fn test_skew_moves_rows_in_opposite_directions_around_the_centre() {
    let img = Image::gray(16, 16, |x, _| x as f32 / 15.0);
    let out = run("skew", img.clone(), &[("amount", Value::Float(0.5))]);
    let (top, bottom) = (out.get_gray(8, 2, false), out.get_gray(8, 13, false));
    assert!(top > bottom, "top row should shift one way and bottom the other: {top} vs {bottom}");
}
