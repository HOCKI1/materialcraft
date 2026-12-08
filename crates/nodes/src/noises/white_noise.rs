use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};

pub(crate) fn definition() -> NodeDefinition {
    node("white_noise", "White Noise", CATEGORY)
        .desc("Generates random noise with an independent value per pixel and a choice of value distribution.")
        .choice("noise_distribution", "Noise Distribution", &["Uniform", "Gaussian", "Triangle"], 0)
        .float("disorder", "Disorder", 0.0, 0.0, 1.0)
        .float("disorder_speed", "Disorder Speed", 1.0, 0.0, 8.0)
        .int("seed", "Random Seed", 0, 0, 10000)
        .gray_out()
        .cook(cook)
}

fn to_unit(hash: u32) -> f32 {
    hash as f32 / 4_294_967_295.0
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let distribution = context.i("noise_distribution").clamp(0, 2);
    // Disorder re-draws every value, so animating it gives a new noise per step
    let step = (context.f("disorder").clamp(0.0, 4.0) * context.f("disorder_speed").clamp(0.0, 16.0) * 64.0).floor() as u32;
    let seed = (context.i("seed").max(0) as u32).wrapping_mul(0x27d4_eb2d) ^ crate::random::hash(step.wrapping_mul(0x9e37_79b9));

    Ok(vec![Image::generate(context.w, context.h, Kind::Gray, |x, y| {
        let h0 = crate::random::hash(x.wrapping_mul(0x85eb_ca6b) ^ y.wrapping_mul(0xc2b2_ae35) ^ seed);
        let h1 = crate::random::hash(h0 ^ 0x68e3_1da4);
        let value = match distribution {
            // Mean of two uniform values
            2 => (to_unit(h0) + to_unit(h1)) * 0.5,
            // Box-Muller around the middle, 3 deviations reach the ends
            1 => {
                let radius = (-2.0 * to_unit(h0).max(1e-7).ln()).sqrt();
                0.5 + radius * (std::f32::consts::TAU * to_unit(h1)).cos() / 6.0
            }
            _ => to_unit(h0),
        };
        [value.clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}
