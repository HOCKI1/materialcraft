//! The 3D noise nodes. Each pixel is looked up in a Position Map (the 3D position of the surface it
//! shows); without one the pixel's UV position on the Z = 0 plane is used.

use super::CATEGORY;
use crate::{CookContext, CookResult, NodeDefinition, node};
use craft_texture::{Image, Kind};
use materialcraft_core::Value;

const DISTANCE_MODES: &[&str] = &["Euclidean", "Manhattan", "Chebyshev", "Minkowski"];
const VORONOI_STYLES: &[&str] = &["F1", "F2", "F2-F1", "F1*F2", "F1/F2", "Edge", "Random color"];
const WORLEY_STYLES: &[&str] = &["F1", "F2", "F2-F1", "Border", "Random Color"];
const BLEND_MODES: &[&str] = &["Add", "Max", "Min"];
const SEED_MODES: &[&str] = &["Global Random Seed", "Manual Seed"];

type Builder = crate::node_definition_builder::NodeDefinitionBuilder;

fn position_input(b: Builder) -> Builder {
    b.color_in("position_map", "Position Map")
}

/// Invert, Scale, Size, Offset, Distortion
fn placement(b: Builder, scale: f32) -> Builder {
    b.boolean("invert", "Invert", false)
        .float("scale", "Scale", scale, 0.0, 64.0)
        .float3("size", "Size", [1.0; 3], 0.0, 4.0)
        .float3("offset", "Offset", [0.0; 3], -16.0, 16.0)
        .float("distortion_intensity", "Distortion Intensity", 0.0, 0.0, 2.0)
        .float("distortion_scale_multiplier", "Distortion Scale Multiplier", 1.0, 0.0, 16.0)
}

/// Min Level, Max Level, Roughness, Lacunarity, Global Opacity
fn fractal(b: Builder, max_level: i32) -> Builder {
    b.int("min_level", "Min Level", 0, 0, 8)
        .int("max_level", "Max Level", max_level, 0, 8)
        .float("roughness", "Roughness", 0.5, 0.0, 1.0)
        .float("lacunarity", "Lacunarity", 2.0, 1.0, 4.0)
        .float("global_opacity", "Global Opacity", 1.0, 0.0, 1.0)
}

/// Baseline, Contrast, Absolute
fn tone(b: Builder) -> Builder {
    b.float("baseline", "Baseline", 0.5, 0.0, 1.0).float("contrast", "Contrast", 1.0, 0.0, 4.0).boolean("absolute", "Absolute", false)
}

/// The cell controls shared by the 3D Voronoi nodes
fn cells(b: Builder) -> Builder {
    b.float3("disorder", "Disorder", [1.0; 3], 0.0, 1.0)
        .float("rounded_curve", "Rounded Curve", 0.0, 0.0, 1.0)
        .float("distance_scale", "Distance Scale", 1.0, 0.0, 4.0)
        .choice("distance_mode", "Distance Mode", DISTANCE_MODES, 0)
        .float("minkowski_number", "Minkowski Number", 2.0, 0.0, 20.0)
        .choice("style", "Style", VORONOI_STYLES, 0)
        .float("edge_thickness", "Edge Thickness", 0.1, 0.0, 1.0)
}

fn random_color_seed(b: Builder) -> Builder {
    b.choice("random_color_seed_mode", "Random Color Seed Mode", SEED_MODES, 0).int("random_color_seed", "Random Color Seed", 0, 0, 100000)
}

pub(crate) fn perlin_3d_definition() -> NodeDefinition {
    let b = node("perlin_3d", "3D Perlin Noise", CATEGORY).desc("Samples a 3D Perlin noise volume at the positions of a Position Map.");
    let b = tone(placement(position_input(b), 4.0));
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_noise(c, Kind3::Perlin, false))
}

pub(crate) fn perlin_3d_fractal_definition() -> NodeDefinition {
    let b = node("perlin_3d_fractal", "3D Perlin Noise Fractal", CATEGORY)
        .desc("Fractal sum of 3D Perlin noise levels sampled at the positions of a Position Map.");
    let b = fractal(tone(placement(position_input(b), 2.0)), 4);
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_noise(c, Kind3::Perlin, true))
}

pub(crate) fn ridged_3d_fractal_definition() -> NodeDefinition {
    let b = node("ridged_3d_fractal", "3D Ridged Noise Fractal", CATEGORY)
        .desc("Fractal sum of ridged 3D noise levels with sharp crests, sampled at the positions of a Position Map.");
    let b = fractal(tone(placement(position_input(b), 2.0)), 4);
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_noise(c, Kind3::Ridged, true))
}

pub(crate) fn simplex_3d_definition() -> NodeDefinition {
    node("simplex_3d", "3D Simplex Noise", CATEGORY)
        .desc("Samples a 3D Simplex noise volume at the positions of a Position Map.")
        .color_in("position_map", "Position Map")
        .float("scale", "Scale", 4.0, 0.0, 64.0)
        .float3("size", "Size", [1.0; 3], 0.0, 2.0)
        .gray_out()
        .cook(cook_simplex)
}

pub(crate) fn voronoi_3d_definition() -> NodeDefinition {
    let b = node("voronoi_3d", "3D Voronoi", CATEGORY).desc("Samples 3D Voronoi cells at the positions of a Position Map.");
    let b = random_color_seed(cells(placement(position_input(b), 4.0)));
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_voronoi(c, false))
}

pub(crate) fn voronoi_3d_fractal_definition() -> NodeDefinition {
    let b =
        node("voronoi_3d_fractal", "3D Voronoi Fractal", CATEGORY).desc("Fractal combination of 3D Voronoi levels sampled at the positions of a Position Map.");
    let b = random_color_seed(cells(fractal(placement(position_input(b), 2.0), 3)).choice("blend_mode", "Blend Mode", BLEND_MODES, 0));
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_voronoi(c, true))
}

pub(crate) fn worley_3d_definition() -> NodeDefinition {
    node("worley_3d", "3D Worley Noise", CATEGORY)
        .desc("Samples 3D Worley cells at the positions of a Position Map.")
        .color_in("position_map", "Position Map")
        .float("scale", "Scale", 4.0, 1.0, 64.0)
        .float3("size", "Size", [1.0; 3], 0.0, 1.0)
        .choice("mode", "Mode", DISTANCE_MODES, 0)
        .float("minkowski_number", "Minkowski Number", 2.0, 0.0, 20.0)
        .choice("style", "Style", WORLEY_STYLES, 0)
        .float("border_width", "Border Width", 0.1, 0.0, 1.0)
        .float("roundness", "Roundness", 0.5, 0.0, 1.0)
        .boolean("invert", "Invert", false)
        .gray_out()
        .cook(cook_worley)
}

pub(crate) fn voronoi_fractal_definition() -> NodeDefinition {
    let b = node("voronoi_fractal", "Voronoi Fractal", CATEGORY)
        .desc("Fractal combination of Voronoi levels, optionally sampled at the positions of a Position Map.");
    let b = random_color_seed(cells(fractal(placement(position_input(b), 2.0), 3)).choice("blend_mode", "Blend Mode", BLEND_MODES, 0));
    b.boolean("tiling", "Enable Tiling", false).gray_out().cook(|c| cook_voronoi(c, true))
}

// ---- parameters -------------------------------------------------------------------------------

fn v3(context: &CookContext<'_>, id: &str, default: [f32; 3]) -> [f32; 3] {
    match context.value(id) {
        Some(Value::Float3(v)) => [v[0], v[1], v[2]],
        _ => default,
    }
}

fn opt_f(context: &CookContext<'_>, id: &str, default: f32) -> f32 {
    if context.value(id).is_some() { context.f(id) } else { default }
}

/// The position of the surface point shown at `(u, v)`
fn position(context: &CookContext<'_>, u: f32, v: f32) -> [f32; 3] {
    match context.inputs.first().and_then(Option::as_ref) {
        Some(map) => {
            let p = map.sample(u, v, true);
            [p[0], p[1], p[2]]
        }
        None => [u, v, 0.0],
    }
}

/// Where 3D noise is looked up: placement and distortion of the position
struct Placement {
    scale: [f32; 3],
    period: Option<[i32; 3]>,
    offset: [f32; 3],
    distortion: f32,
    distortion_multiplier: f32,
    seed: u32,
}

impl Placement {
    fn read(context: &CookContext<'_>) -> Placement {
        let scale = context.f("scale").clamp(0.0, 64.0);
        let size = v3(context, "size", [1.0; 3]).map(|s| s.clamp(0.0, 4.0));
        let tiling = context.b("tiling");
        let mut per_axis = [scale * size[0], scale * size[1], scale * size[2]];
        let period = if tiling {
            per_axis = per_axis.map(|s| s.round().max(1.0));
            Some(per_axis.map(|s| s as i32))
        } else {
            None
        };
        let offset = v3(context, "offset", [0.0; 3]).map(|o| o.clamp(-64.0, 64.0));
        Placement {
            scale: per_axis,
            period,
            offset,
            distortion: opt_f(context, "distortion_intensity", 0.0).clamp(0.0, 4.0),
            distortion_multiplier: opt_f(context, "distortion_scale_multiplier", 1.0).clamp(0.0, 32.0),
            seed: context.seed,
        }
    }

    /// The lattice position of the surface point `p`
    fn lattice(&self, p: [f32; 3]) -> [f32; 3] {
        let mut q = [0.0; 3];
        for i in 0..3 {
            q[i] = p[i] * self.scale[i] + self.offset[i];
        }
        if self.distortion > 0.0 {
            let m = if self.period.is_some() { self.distortion_multiplier.round().max(1.0) } else { self.distortion_multiplier };
            let period = self.period.map(|p| p.map(|v| ((v as f32 * m).round() as i32).max(1)));
            let probe = [q[0] * m, q[1] * m, q[2] * m];
            for (i, shift) in [0.0f32, 31.4, 62.8].into_iter().enumerate() {
                let at = [probe[0] + shift, probe[1] + shift, probe[2] + shift];
                q[i] += perlin3(at, period, self.seed.wrapping_add(0x77 * (i as u32 + 1))) * self.distortion;
            }
        }
        q
    }

    /// Frequency multiplier of a fractal level; whole numbers when tiling so the levels repeat
    fn level_frequency(&self, lacunarity: f32, level: i32) -> f32 {
        if self.period.is_some() { lacunarity.round().max(1.0).powi(level) } else { lacunarity.powi(level) }
    }
}

fn shape(value: f32, context: &CookContext<'_>) -> f32 {
    let value = if context.b("invert") { 1.0 - value } else { value };
    value.clamp(0.0, 1.0)
}

// ---- gradient noise ---------------------------------------------------------------------------

fn hash3(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    crate::random::hash((x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35) ^ (z as u32).wrapping_mul(0x27d4_eb2d) ^ seed)
}

fn unit(h: u32) -> f32 {
    h as f32 / 4_294_967_295.0
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn gradient(h: u32, x: f32, y: f32, z: f32) -> f32 {
    match h % 12 {
        0 => x + y,
        1 => -x + y,
        2 => x - y,
        3 => -x - y,
        4 => x + z,
        5 => -x + z,
        6 => x - z,
        7 => -x - z,
        8 => y + z,
        9 => -y + z,
        10 => y - z,
        _ => -y - z,
    }
}

/// 3D Perlin noise in about -1..1; repeats after `period` lattice cells per axis when given
fn perlin3(p: [f32; 3], period: Option<[i32; 3]>, seed: u32) -> f32 {
    let cell = p.map(f32::floor);
    let f = [p[0] - cell[0], p[1] - cell[1], p[2] - cell[2]];
    let wrap = |c: i32, axis: usize| period.map_or(c, |per| c.rem_euclid(per[axis].max(1)));
    let base = [cell[0] as i32, cell[1] as i32, cell[2] as i32];
    let corner = |dx: i32, dy: i32, dz: i32| {
        let h = hash3(wrap(base[0] + dx, 0), wrap(base[1] + dy, 1), wrap(base[2] + dz, 2), seed);
        gradient(h, f[0] - dx as f32, f[1] - dy as f32, f[2] - dz as f32)
    };
    let (u, v, w) = (fade(f[0]), fade(f[1]), fade(f[2]));
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), u);
    let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), u);
    let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), u);
    let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), u);
    (lerp(lerp(x00, x10, v), lerp(x01, x11, v), w) * 0.8).clamp(-1.0, 1.0)
}

/// 3D simplex noise in about -1..1
fn simplex3(p: [f32; 3], seed: u32) -> f32 {
    const F3: f32 = 1.0 / 3.0;
    const G3: f32 = 1.0 / 6.0;
    let s = (p[0] + p[1] + p[2]) * F3;
    let cell = [(p[0] + s).floor(), (p[1] + s).floor(), (p[2] + s).floor()];
    let t = (cell[0] + cell[1] + cell[2]) * G3;
    let origin = [cell[0] - t, cell[1] - t, cell[2] - t];
    let d0 = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
    let (i1, j1) = if d0[0] >= d0[1] {
        if d0[1] >= d0[2] {
            ([1, 0, 0], [1, 1, 0])
        } else if d0[0] >= d0[2] {
            ([1, 0, 0], [1, 0, 1])
        } else {
            ([0, 0, 1], [1, 0, 1])
        }
    } else if d0[1] < d0[2] {
        ([0, 0, 1], [0, 1, 1])
    } else if d0[0] < d0[2] {
        ([0, 1, 0], [0, 1, 1])
    } else {
        ([0, 1, 0], [1, 1, 0])
    };
    let offsets = [[0, 0, 0], i1, j1, [1, 1, 1]];
    let mut sum = 0.0;
    for (k, o) in offsets.iter().enumerate() {
        let shift = k as f32 * G3;
        let d = [d0[0] - o[0] as f32 + shift, d0[1] - o[1] as f32 + shift, d0[2] - o[2] as f32 + shift];
        let falloff = 0.6 - d[0] * d[0] - d[1] * d[1] - d[2] * d[2];
        if falloff > 0.0 {
            let h = hash3(cell[0] as i32 + o[0], cell[1] as i32 + o[1], cell[2] as i32 + o[2], seed);
            let f2 = falloff * falloff;
            sum += f2 * f2 * gradient(h, d[0], d[1], d[2]);
        }
    }
    (sum * 32.0).clamp(-1.0, 1.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind3 {
    Perlin,
    Ridged,
}

fn cook_noise(context: &CookContext<'_>, kind: Kind3, fractal: bool) -> CookResult {
    let placement = Placement::read(context);
    let baseline = context.f("baseline").clamp(0.0, 1.0);
    let contrast = context.f("contrast").clamp(0.0, 8.0);
    let absolute = context.b("absolute");
    let (min_level, max_level, roughness, lacunarity, opacity) = if fractal {
        let min = context.i("min_level").clamp(0, 8);
        let max = context.i("max_level").clamp(0, 8).max(min);
        (min, max, context.f("roughness").clamp(0.0, 1.0), context.f("lacunarity").clamp(1.0, 4.0), context.f("global_opacity").clamp(0.0, 1.0))
    } else {
        (0, 0, 0.5, 2.0, 1.0)
    };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let q = placement.lattice(position(context, u, v));
        let mut sum = 0.0;
        let mut weight = 0.0;
        let mut amp = 1.0;
        for level in min_level..=max_level {
            let freq = if fractal { placement.level_frequency(lacunarity, level) } else { 1.0 };
            let period = placement.period.map(|p| p.map(|x| ((x as f32 * freq).round() as i32).max(1)));
            let n = perlin3([q[0] * freq, q[1] * freq, q[2] * freq], period, placement.seed.wrapping_add(level as u32 * 977));
            let n = if kind == Kind3::Ridged { 1.0 - 2.0 * n.abs() } else { n };
            sum += n * amp;
            weight += amp;
            amp *= roughness;
        }
        let n = if weight > 1e-6 { sum / weight } else { 0.0 };
        let mut value = baseline + n * 0.5 * contrast * opacity;
        if absolute {
            value = 0.5 + (value - 0.5).abs();
        }
        [shape(value, context), 0.0, 0.0, 1.0]
    })])
}

fn cook_simplex(context: &CookContext<'_>) -> CookResult {
    let scale = context.f("scale").clamp(0.0, 64.0);
    let size = v3(context, "size", [1.0; 3]).map(|s| s.clamp(0.0, 2.0));
    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let p = position(context, u, v);
        let n = simplex3([p[0] * scale * size[0], p[1] * scale * size[1], p[2] * scale * size[2]], context.seed);
        [(n * 0.5 + 0.5).clamp(0.0, 1.0), 0.0, 0.0, 1.0]
    })])
}

// ---- cellular noise ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Metric {
    mode: i32,
    p: f32,
}

impl Metric {
    fn distance(self, d: [f32; 3]) -> f32 {
        let a = d.map(f32::abs);
        match self.mode {
            1 => a[0] + a[1] + a[2],
            2 => a[0].max(a[1]).max(a[2]),
            3 => {
                let p = if self.p < 0.1 { 1.0 } else { self.p };
                (a[0].powf(p) + a[1].powf(p) + a[2].powf(p)).powf(1.0 / p)
            }
            _ => (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(),
        }
    }
}

struct Nearest {
    f1: f32,
    f2: f32,
    id: u32,
}

fn nearest(q: [f32; 3], period: Option<[i32; 3]>, disorder: [f32; 3], metric: Metric, seed: u32) -> Nearest {
    let base = [q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32];
    let mut best = Nearest { f1: f32::MAX, f2: f32::MAX, id: 0 };
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = [base[0] + dx, base[1] + dy, base[2] + dz];
                let w = |i: usize| period.map_or(c[i], |p| c[i].rem_euclid(p[i].max(1)));
                let h = hash3(w(0), w(1), w(2), seed);
                let jitter = [unit(crate::random::hash(h ^ 0x1111)), unit(crate::random::hash(h ^ 0x2222)), unit(crate::random::hash(h ^ 0x3333))];
                let mut d = [0.0; 3];
                for i in 0..3 {
                    d[i] = c[i] as f32 + 0.5 + (jitter[i] - 0.5) * disorder[i] - q[i];
                }
                let dist = metric.distance(d);
                if dist < best.f1 {
                    best.f2 = best.f1;
                    best.f1 = dist;
                    best.id = h;
                } else if dist < best.f2 {
                    best.f2 = dist;
                }
            }
        }
    }
    best
}

fn cook_voronoi(context: &CookContext<'_>, fractal: bool) -> CookResult {
    let placement = Placement::read(context);
    let disorder = v3(context, "disorder", [1.0; 3]).map(|d| d.clamp(0.0, 1.0));
    let rounded = context.f("rounded_curve").clamp(0.0, 1.0);
    let distance_scale = context.f("distance_scale").clamp(0.0, 8.0);
    let metric = Metric { mode: context.i("distance_mode").clamp(0, 3), p: context.f("minkowski_number").clamp(0.0, 20.0) };
    let style = context.i("style").clamp(0, 6);
    let edge = context.f("edge_thickness").clamp(0.0, 1.0);
    let color_seed = if context.i("random_color_seed_mode") == 1 { context.i("random_color_seed").max(0) as u32 } else { context.seed };
    let blend = if fractal { context.i("blend_mode").clamp(0, 2) } else { 0 };
    let (min_level, max_level, roughness, lacunarity, opacity) = if fractal {
        let min = context.i("min_level").clamp(0, 8);
        let max = context.i("max_level").clamp(0, 8).max(min);
        (min, max, context.f("roughness").clamp(0.0, 1.0), context.f("lacunarity").clamp(1.0, 4.0), context.f("global_opacity").clamp(0.0, 1.0))
    } else {
        (0, 0, 0.5, 2.0, 1.0)
    };

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let q = placement.lattice(position(context, u, v));
        let mut acc = match blend {
            2 => f32::MAX,
            _ => 0.0,
        };
        let mut weight = 0.0;
        let mut amp = 1.0;
        for level in min_level..=max_level {
            let freq = if fractal { placement.level_frequency(lacunarity, level) } else { 1.0 };
            let period = placement.period.map(|p| p.map(|x| ((x as f32 * freq).round() as i32).max(1)));
            let n = nearest([q[0] * freq, q[1] * freq, q[2] * freq], period, disorder, metric, placement.seed.wrapping_add(level as u32 * 613));
            let value = cell_value(&n, style, distance_scale, rounded, edge, color_seed);
            match blend {
                1 => acc = f32::max(acc, value * amp),
                2 => acc = f32::min(acc, value * amp),
                _ => {
                    acc += value * amp;
                    weight += amp;
                }
            }
            amp *= if blend == 0 { roughness } else { 1.0 };
        }
        let value = if blend == 0 && weight > 1e-6 { acc / weight } else { acc };
        let value = if value == f32::MAX { 0.0 } else { value } * opacity;
        [shape(value, context), 0.0, 0.0, 1.0]
    })])
}

/// The 0..1 value a cell lookup renders as in the given Style
fn cell_value(n: &Nearest, style: i32, distance_scale: f32, rounded: f32, edge: f32, color_seed: u32) -> f32 {
    let round = |x: f32| x.clamp(0.0, 1.0).powf(1.0 / (1.0 + rounded * 3.0));
    match style {
        1 => round(n.f2 * distance_scale),
        2 => round((n.f2 - n.f1) * distance_scale),
        3 => round(n.f1 * n.f2 * distance_scale),
        4 => round(n.f1 / n.f2.max(1e-6)),
        5 => 1.0 - ((n.f2 - n.f1) * distance_scale / edge.max(1e-3)).clamp(0.0, 1.0),
        6 => unit(crate::random::hash(n.id ^ color_seed.wrapping_mul(0x9e37_79b9))),
        _ => round(n.f1 * distance_scale),
    }
}

fn cook_worley(context: &CookContext<'_>) -> CookResult {
    let scale = context.f("scale").clamp(1.0, 64.0);
    let size = v3(context, "size", [1.0; 3]).map(|s| s.clamp(0.0, 1.0));
    let metric = Metric { mode: context.i("mode").clamp(0, 3), p: context.f("minkowski_number").clamp(0.0, 20.0) };
    let style = context.i("style").clamp(0, 4);
    let border = context.f("border_width").clamp(0.0, 1.0);
    let roundness = context.f("roundness").clamp(0.0, 1.0);

    Ok(vec![Image::generate_uv(context.w, context.h, Kind::Gray, |u, v| {
        let p = position(context, u, v);
        let q = [p[0] * scale * size[0], p[1] * scale * size[1], p[2] * scale * size[2]];
        let n = nearest(q, None, [1.0; 3], metric, context.seed);
        let value = match style {
            0 => n.f1,
            1 => n.f2,
            2 => n.f2 - n.f1,
            3 => 1.0 - ((n.f2 - n.f1) / border.max(1e-3)).clamp(0.0, 1.0),
            _ => unit(crate::random::hash(n.id)),
        };
        // Roundness moves the mid-level of the distance styles
        let value = if style <= 2 { value.clamp(0.0, 1.0).powf(0.5 + roundness) } else { value };
        [shape(value, context), 0.0, 0.0, 1.0]
    })])
}
