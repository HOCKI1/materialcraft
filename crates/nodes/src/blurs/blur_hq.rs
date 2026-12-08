use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;

pub(crate) fn definition() -> NodeDefinition {
    node("blur_hq", "Blur HQ", CATEGORY)
        .desc("High quality Gaussian blur with precise fractional radius. Quality trades accuracy for a smaller kernel.")
        .any_in("input", "Input")
        .primary_input("input")
        .float("intensity", "Intensity", 10.0, 0.0, 16.0)
        .float("quality", "Quality", 1.0, 0.0, 1.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    // Values above the documented slider range are still honoured so packaged graphs keep their look.
    let intensity = context.f("intensity").clamp(0.0, 64.0) / 2.0;
    let quality = context.f("quality").clamp(0.0, 1.0);
    let tile = context.tile;

    if intensity <= 1e-4 {
        return Ok(vec![input]);
    }

    let scale = context.w.min(context.h) as f32 / 256.0;
    // Low quality narrows the effective radius slightly (cheaper, coarser kernel).
    let sigma = intensity * scale * (0.9 + 0.1 * quality);

    let blurred = crate::ops::gaussian(&input, sigma, tile);
    Ok(vec![blurred])
}
