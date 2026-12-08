use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::Kind;

pub(crate) fn definition() -> NodeDefinition {
    node("histogram_range", "Histogram Range", CATEGORY)
        .desc("Reduces the histogram range inwards by Range and offsets the reduced range with Position.")
        .any_in("input", "Input")
        .float("range", "Range", 0.5, 0.0, 1.0)
        .float("position", "Position", 0.5, 0.0, 1.0)
        .any_out()
        .cook(cook)
}

fn cook(context: &CookContext<'_>) -> CookResult {
    let input = context.any_or(0, Kind::Gray, [0.0; 4]);
    let range = context.f("range").clamp(0.0, 1.0);
    let position = context.f("position").clamp(0.0, 1.0);
    let is_gray = input.is_gray();

    // Range shrinks the output span inwards (like moving both Levels sliders in); position slides the reduced span.
    let span = 1.0 - range;
    let r_min = (1.0 - span) * position;

    let remap = move |v: f32| -> f32 {
        if !v.is_finite() {
            return r_min;
        }
        (r_min + v.clamp(0.0, 1.0) * span).clamp(0.0, 1.0)
    };

    Ok(vec![input.map(input.kind(), |p| if is_gray { [remap(p[0]), 0.0, 0.0, 0.0] } else { [remap(p[0]), remap(p[1]), remap(p[2]), p[3]] })])
}
