use crate::{CookContext, find, resolve_params};
use craft_texture::{Image, Kind};
use materialcraft_core::Value;
use std::collections::BTreeMap;

#[test]
fn test_slope_blur_modes() {
    let def = find("slope_blur").unwrap_or_else(|| panic!("slope_blur not found"));

    // Input: white image with black center line
    let input = Image::gray(16, 16, |x, _y| if x == 8 { 0.0 } else { 1.0 });

    // Slope: linear horizontal ramp (dx != 0)
    let slope = Image::gray(16, 16, |x, _y| x as f32 / 16.0);

    let inputs = [Some(input), Some(slope)];

    for mode in 0..=2 {
        let mut overrides = BTreeMap::new();
        overrides.insert("intensity".into(), Value::Float(16.0));
        overrides.insert("samples".into(), Value::Int(8));
        overrides.insert("mode".into(), Value::Enum(mode));

        let params = resolve_params(def, &overrides);
        let no_res = |_: &str| None;
        let vars = BTreeMap::new();

        let context = CookContext {
            format: materialcraft_core::OutputFormat::F32,
            w: 16,
            h: 16,
            seed: 0,
            tile: true,
            inputs: &inputs,
            params: &params,
            resource: &no_res,
            vars: &vars,
        };

        let result = (def.cook)(&context);
        assert!(result.is_ok());
        let images = result.expect("slope blur cook");
        assert_eq!(images.len(), 1);
        let out = &images[0];
        assert_eq!(out.width(), 16);
        assert_eq!(out.height(), 16);
        assert_eq!(out.kind(), Kind::Gray);
    }
}

fn run(id: &str, input: Image, overrides: &[(&str, Value)]) -> Image {
    let def = find(id).unwrap_or_else(|| panic!("{id} not found"));
    let overrides: BTreeMap<String, Value> = overrides.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect();
    let params = resolve_params(def, &overrides);
    let no_res = |_: &str| None;
    let vars = BTreeMap::new();
    let inputs = [Some(input)];
    let context = CookContext {
        format: materialcraft_core::OutputFormat::F32,
        w: 32,
        h: 32,
        seed: 0,
        tile: true,
        inputs: &inputs,
        params: &params,
        resource: &no_res,
        vars: &vars,
    };
    (def.cook)(&context).expect("cook").remove(0)
}

#[test]
fn test_radial_blur_spins_around_the_centre() {
    // A ring around the centre is rotationally symmetric, so spinning must leave it intact...
    let ring = Image::gray(32, 32, |x, y| {
        let r = ((x as f32 - 16.0).powi(2) + (y as f32 - 16.0).powi(2)).sqrt();
        if (r - 8.0).abs() < 1.5 { 1.0 } else { 0.0 }
    });
    let spun = run("radial_blur", ring.clone(), &[("angle", Value::Float(0.25))]);
    assert!((spun.get_gray(24, 16, true) - ring.get_gray(24, 16, true)).abs() < 0.5);
    // ...while a single spot is smeared along the circle, not along the radius.
    let spot = Image::gray(32, 32, |x, y| if x == 24 && y == 16 { 1.0 } else { 0.0 });
    let smeared = run("radial_blur", spot, &[("angle", Value::Float(0.05)), ("samples", Value::Int(64))]);
    assert!(smeared.get_gray(24, 18, true) > smeared.get_gray(26, 16, true));
}

#[test]
fn test_median_filter_removes_speckle() {
    let speckled = Image::gray(16, 16, |x, y| if x == 8 && y == 8 { 1.0 } else { 0.2 });
    let out = run("median_filter_grayscale", speckled, &[]);
    assert!((out.get_gray(8, 8, true) - 0.2).abs() < 1e-5);
}
