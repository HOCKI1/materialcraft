use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use std::f32::consts::PI;

pub(crate) fn definition() -> NodeDefinition {
    node("waveform", "Waveform", CATEGORY)
        .desc("Mathematical wave generator with multiple harmonic waveforms: Sine, Sawtooth, Triangle, Square.")
        .choice("wave_type", "Wave Type", &["Sine", "Sawtooth", "Triangle", "Square"], 0)
        .int("frequency", "Frequency", 8, 1, 64)
        .angle("angle", "Angle", 0.0)
        .float("phase", "Phase Offset", 0.0, 0.0, 1.0)
        .gray_out()
        .cook(cook)
}

pub(crate) fn definition_1() -> NodeDefinition {
    node("waveform_1", "Waveform 1", CATEGORY)
        .desc("A waveform drawn from per-sample patterns whose heights follow value noise or a cosine.")
        .int("samples", "Samples", 32, 1, 256)
        .choice("function", "Function", &["Value noise", "Cosine"], 0)
        .float("roughness", "Roughness", 0.0, 0.0, 1.0)
        .int("scale", "Scale", 1, 1, 16)
        .float("amplitude_min", "Amplitude Min", 0.1, 0.0, 1.0)
        .float("amplitude_max", "Amplitude Max", 0.8, 0.0, 1.0)
        .float("noise", "Noise", 0.0, 0.0, 1.0)
        .choice("position", "Position", &["Centered", "Bottom"], 0)
        .choice("pattern", "Pattern", &["Bars", "Rounded", "Spikes"], 0)
        .float("pattern_variation", "Pattern Variation", 0.5, 0.0, 1.0)
        .float("disorder", "Disorder", 0.0, 0.0, 1.0)
        .float("disorder_speed", "Disorder Speed", 1.0, 0.0, 8.0)
        .int("seed", "Random Seed", 1234, 0, 100000)
        .gray_out()
        .cook(cook_waveform_1)
}

fn cook_waveform_1(context: &CookContext<'_>) -> CookResult {
    let samples = context.i("samples").clamp(1, 256) as i64;
    let cosine = context.i("function") == 1;
    let roughness = context.f("roughness").clamp(0.0, 1.0);
    let scale = context.i("scale").clamp(1, 16) as f32;
    let (low, high) = (context.f("amplitude_min").clamp(0.0, 1.0), context.f("amplitude_max").clamp(0.0, 1.0));
    let (low, high) = (low.min(high), low.max(high));
    let noise = context.f("noise").clamp(0.0, 1.0);
    let bottom = context.i("position") == 1;
    let pattern = context.i("pattern").clamp(0, 2);
    let variation = context.f("pattern_variation").clamp(0.0, 1.0);
    let displacement = context.f("disorder").clamp(0.0, 4.0) * context.f("disorder_speed").clamp(0.0, 16.0);
    let seed = context.i("seed").max(0) as u32;

    // The height of one sample, 0..1
    let height = |sample: i64| -> f32 {
        let smooth = if cosine {
            0.5 + 0.5 * (std::f32::consts::TAU * (sample as f32 / samples as f32 * scale + displacement)).cos()
        } else {
            let position = sample as f32 * scale / 8.0 + displacement * 4.0;
            let cell = position.floor();
            let t = position - cell;
            let eased = t * t * (3.0 - 2.0 * t);
            let a = super::common::cell_value(cell as i64, 0, seed);
            let b = super::common::cell_value(cell as i64 + 1, 0, seed);
            a + (b - a) * eased
        };
        let white = super::common::cell_value(sample, 1, seed);
        let value = smooth + (white - smooth) * roughness;
        low + (high - low) * value.clamp(0.0, 1.0)
    };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let sample_position = u * samples as f32;
        let sample = sample_position.floor() as i64;
        let local = sample_position - sample as f32;
        let mut amplitude = height(sample.rem_euclid(samples));
        amplitude *= 1.0 - noise * super::common::cell_value(sample, 2, seed);
        // Distance from the anchor line, as a fraction of the full height
        let reach = if bottom { 1.0 - v } else { (v - 0.5).abs() * 2.0 };
        let limit = match pattern {
            // Rounded caps swell towards the middle of each sample
            1 => amplitude * (1.0 - variation * (1.0 - (1.0 - (local * 2.0 - 1.0).powi(2)).max(0.0).sqrt())),
            // Spikes taper towards the sample edges
            2 => amplitude * (1.0 - variation * (local * 2.0 - 1.0).abs()),
            _ => amplitude,
        };
        [f32::from(reach <= limit), 0.0, 0.0, 1.0]
    })])
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let (w, h) = (context.w, context.h);
    let wave_type = context.i("wave_type");
    let freq = context.i("frequency").clamp(1, 128) as f32;
    let angle = context.f("angle") * PI;
    let phase = context.f("phase");

    let cos_a = angle.cos();
    let sin_a = angle.sin();

    Ok(vec![Image::generate_uv(w, h, Kind::Gray, |u, v| {
        let x = u - 0.5;
        let y = v - 0.5;

        let proj = x * cos_a - y * sin_a + 0.5;
        let t = (proj * freq + phase).rem_euclid(1.0);

        let val = match wave_type {
            // Sine
            0 => (t * PI * 2.0).sin() * 0.5 + 0.5,
            // Sawtooth
            1 => t,
            // Triangle
            2 => {
                let d = (t - 0.5).abs() * 2.0;
                1.0 - d
            }
            // Square
            _ => {
                if t < 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
        };

        [val.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
