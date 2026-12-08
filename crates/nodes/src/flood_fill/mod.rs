pub(crate) mod ccl;
pub(crate) mod mapper;
pub(crate) mod node;
pub(crate) mod to_bbox_size;
pub(crate) mod to_gradient;
pub(crate) mod to_index;
pub(crate) mod to_position;
pub(crate) mod to_random_color;
pub(crate) mod to_random_grayscale;

#[cfg(test)]
mod tests;

pub(crate) const CATEGORY: &str = "Filters/Effects";

/// Flood fill data is piecewise constant per island, so it is read without interpolation.
pub(crate) fn texel(input: &craft_texture::Image, x: u32, y: u32, w: u32, h: u32) -> [f32; 4] {
    let sx = (u64::from(x) * u64::from(input.width()) / u64::from(w.max(1))) as i64;
    let sy = (u64::from(y) * u64::from(input.height()) / u64::from(h.max(1))) as i64;
    input.get(sx, sy, false)
}

/// True for background pixels of flood fill data.
pub(crate) fn is_background(s: [f32; 4]) -> bool {
    s[2] == 0.0 && s[3] == 0.0
}

pub(crate) fn defs() -> Vec<crate::NodeDefinition> {
    vec![
        node::definition(),
        to_random_color::definition(),
        to_random_grayscale::definition(),
        to_gradient::definition(),
        to_bbox_size::definition(),
        mapper::definition(),
        to_index::definition(),
        to_position::definition(),
    ]
}
