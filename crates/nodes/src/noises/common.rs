//! The parameter block shared by the 2D noise generators: Disorder (with speed and
//! anisotropy), Tile offset and Non-square expansion

use crate::node_definition_builder::NodeDefinitionBuilder;
use crate::{CookContext, random};
use craft_texture::Image;
use std::f32::consts::TAU;

/// Which parts of the common block a node carries
#[derive(Clone, Copy)]
pub(crate) struct Block {
    pub speed: bool,
    pub anisotropy: bool,
    pub tile_offset: bool,
}

/// Disorder, Disorder speed, Disorder anisotropy (+ angle), Tile offset, Non-square expansion
pub(crate) const FULL: Block = Block { speed: true, anisotropy: true, tile_offset: true };
/// Disorder, Disorder speed, Non-square expansion
pub(crate) const SPEED_ONLY: Block = Block { speed: true, anisotropy: false, tile_offset: false };
/// Disorder, Non-square expansion
pub(crate) const DISORDER_ONLY: Block = Block { speed: false, anisotropy: false, tile_offset: false };

pub(crate) fn add(mut b: NodeDefinitionBuilder, block: Block) -> NodeDefinitionBuilder {
    b = b.float("disorder", "Disorder", 0.0, 0.0, 1.0);
    if block.speed {
        b = b.float("disorder_speed", "Disorder Speed", 1.0, 0.0, 8.0);
    }
    if block.anisotropy {
        b = b.float("disorder_anisotropy", "Disorder Anisotropy", 0.0, 0.0, 1.0).angle("disorder_anisotropy_angle", "Disorder Anisotropy Angle", 0.0);
    }
    if block.tile_offset {
        b = b.float2("tile_offset", "Tile Offset", [0.0, 0.0], -1.0, 1.0);
    }
    b.boolean("non_square", "Non-Square Expansion", false)
}

/// Warps and offsets the sampling position the way the common block describes
pub(crate) struct Common {
    amount: f32,
    anisotropy: f32,
    direction: [f32; 2],
    offset: [f32; 2],
}

impl Common {
    pub fn read(context: &CookContext<'_>) -> Common {
        let has = |id: &str| context.value(id).is_some();
        let disorder = context.f("disorder").clamp(0.0, 4.0);
        let speed = if has("disorder_speed") { context.f("disorder_speed").clamp(0.0, 16.0) } else { 1.0 };
        let anisotropy = if has("disorder_anisotropy") { context.f("disorder_anisotropy").clamp(0.0, 1.0) } else { 0.0 };
        let angle = context.f("disorder_anisotropy_angle") * TAU * 0.5;
        let offset = if has("tile_offset") { context.v2("tile_offset") } else { [0.0; 2] };
        Common {
            amount: disorder * speed * 0.1,
            anisotropy,
            direction: [angle.cos(), angle.sin()],
            offset: [offset[0].clamp(-64.0, 64.0), offset[1].clamp(-64.0, 64.0)],
        }
    }

    /// The position the noise is sampled at for pixel position `(u, v)`
    pub fn map(&self, u: f32, v: f32) -> (f32, f32) {
        let (mut u, mut v) = (u + self.offset[0], v + self.offset[1]);
        if self.amount > 0.0 {
            let wave = (TAU * (2.0 * u + 2.0 * v)).sin();
            let free_u = (TAU * (3.0 * v + 0.1)).sin();
            let free_v = (TAU * (3.0 * u + 0.7)).sin();
            let a = self.anisotropy;
            u += self.amount * ((1.0 - a) * free_u + a * self.direction[0] * wave);
            v += self.amount * ((1.0 - a) * free_v + a * self.direction[1] * wave);
        }
        (u, v)
    }
}

/// A smooth value in 0..1 that varies slowly over the image and repeats at the edges
pub(crate) fn slow_noise(u: f32, v: f32, seed: u32) -> f32 {
    super::perlin::sample_perlin_fbm(u, v, 4.0, 1, 0.5, 2.0, seed.wrapping_add(0x51ed))
}

/// Turns of random variation added to an angle at `(u, v)`
pub(crate) fn angle_jitter(u: f32, v: f32, angle_random: f32, seed: u32) -> f32 {
    if angle_random <= 0.0 {
        return 0.0;
    }
    (slow_noise(u, v, seed) - 0.5) * 2.0 * angle_random.clamp(0.0, 1.0)
}

/// A hash of a lattice cell as a value in 0..1
pub(crate) fn cell_value(x: i64, y: i64, seed: u32) -> f32 {
    let h = random::hash((x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35) ^ seed);
    h as f32 / 4_294_967_295.0
}

impl Common {
    /// Whether the block changes nothing
    fn is_identity(&self) -> bool {
        self.amount <= 0.0 && self.offset == [0.0; 2]
    }

    /// Re-samples a finished tile at the warped, offset positions
    fn resample(&self, image: &Image) -> Image {
        Image::generate_uv(image.width(), image.height(), image.kind(), |u, v| {
            let (su, sv) = self.map(u, v);
            image.sample(su, sv, true)
        })
    }
}

/// Cooks `inner`, then applies the common block: Non-square expansion (the pattern is drawn square and
/// repeated over the longer side), Tile offset and Disorder
pub(crate) fn apply(context: &CookContext<'_>, inner: crate::Cook) -> crate::CookResult {
    let (w, h) = (context.w.max(1), context.h.max(1));
    let side = w.min(h);
    let mut images = if context.b("non_square") && w != h {
        let square = CookContext { w: side, h: side, ..*context };
        inner(&square)?.into_iter().map(|image| Image::generate(w, h, image.kind(), |x, y| image.get((x % side) as i64, (y % side) as i64, true))).collect()
    } else {
        inner(context)?
    };
    let common = Common::read(context);
    if !common.is_identity() {
        images = images.iter().map(|image| common.resample(image)).collect();
    }
    Ok(images)
}

/// `.common(BLOCK)` on a node builder
pub(crate) trait CommonBlock {
    fn common(self, block: Block) -> NodeDefinitionBuilder;
}

impl CommonBlock for NodeDefinitionBuilder {
    fn common(self, block: Block) -> NodeDefinitionBuilder {
        add(self, block)
    }
}

/// Moves `(u, v)` by up to `amount` of the image along a smooth random field
pub(crate) fn warp(u: f32, v: f32, amount: f32, seed: u32) -> (f32, f32) {
    if amount == 0.0 {
        return (u, v);
    }
    let du = slow_noise(u, v, seed.wrapping_add(11)) - 0.5;
    let dv = slow_noise(u + 0.37, v + 0.61, seed.wrapping_add(23)) - 0.5;
    (u + du * amount, v + dv * amount)
}

/// Cooks `inner` and applies only Non-square expansion
pub(crate) fn apply_non_square(context: &CookContext<'_>, inner: crate::Cook) -> crate::CookResult {
    let (w, h) = (context.w.max(1), context.h.max(1));
    if !context.b("non_square") || w == h {
        return inner(context);
    }
    let side = w.min(h);
    let square = CookContext { w: side, h: side, ..*context };
    Ok(inner(&square)?.into_iter().map(|image| Image::generate(w, h, image.kind(), |x, y| image.get((x % side) as i64, (y % side) as i64, true))).collect())
}
