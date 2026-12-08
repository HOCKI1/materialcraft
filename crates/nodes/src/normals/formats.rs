//! Shared helpers for the normal map nodes: the Normal Format switch, vector codecs and the height integrator.

use craft_texture::{Image, Kind, Limits};

pub(super) const FORMATS: &[&str] = &["DirectX", "OpenGL"];
/// Default Normal Format index (OpenGL: green points up), matching the other normal producing nodes.
pub(super) const DEFAULT_FORMAT: u32 = 1;

pub(super) fn is_directx(format: i32) -> bool {
    format == 0
}

/// Decodes a stored normal pixel to a vector in OpenGL convention.
pub(super) fn decode(p: [f32; 4], directx: bool) -> [f32; 3] {
    let y = p[1] * 2.0 - 1.0;
    [p[0] * 2.0 - 1.0, if directx { -y } else { y }, p[2] * 2.0 - 1.0]
}

pub(super) fn decode_unit(p: [f32; 4], directx: bool) -> [f32; 3] {
    unit(decode(p, directx))
}

pub(super) fn unit(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-6 && len.is_finite() { [v[0] / len, v[1] / len, v[2] / len] } else { [0.0, 0.0, 1.0] }
}

/// Encodes a vector given in OpenGL convention for the requested format.
pub(super) fn encode(v: [f32; 3], directx: bool, alpha: f32) -> [f32; 4] {
    let y = if directx { -v[1] } else { v[1] };
    [v[0] * 0.5 + 0.5, y * 0.5 + 0.5, v[2] * 0.5 + 0.5, alpha]
}

pub(super) fn flat() -> [f32; 4] {
    [0.5, 0.5, 1.0, 1.0]
}

/// Height slopes `(dh/dx, dh/dy)` per pixel by central differences, scaled so that `intensity` 1 equals the Normal node at 256 px.
pub(super) fn height_slope(height: &Image, x: i64, y: i64, tile: bool, scale: f32) -> (f32, f32) {
    let dx = (height.get_gray(x + 1, y, tile) - height.get_gray(x - 1, y, tile)) * 0.5;
    let dy = (height.get_gray(x, y + 1, tile) - height.get_gray(x, y - 1, tile)) * 0.5;
    (dx * scale, dy * scale)
}

/// Normal (OpenGL convention, image y points down) of a surface with the given slopes.
pub(super) fn normal_from_slope(dx: f32, dy: f32) -> [f32; 3] {
    unit([-dx, dy, 1.0])
}

/// Whiteout blend of two unit normals.
pub(super) fn whiteout(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    unit([a[0] + b[0], a[1] + b[1], a[2] * b[2]])
}

/// Integrates the slopes encoded in a normal map into a height field (pixel units) with a multigrid Jacobi solver.
pub(super) fn integrate_normals(normal: &Image, directx: bool, tile: bool, iterations: usize) -> Vec<f32> {
    let (w, h) = (normal.width() as usize, normal.height() as usize);
    let mut gx = vec![0.0f32; w * h];
    let mut gy = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let v = decode(normal.get(x as i64, y as i64, tile), directx);
            let nz = v[2].max(0.05);
            gx[y * w + x] = -v[0] / nz;
            gy[y * w + x] = v[1] / nz;
        }
    }
    let mut div = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xl, xr) = ((x + w - 1) % w, (x + 1) % w);
            let (yu, yd) = ((y + h - 1) % h, (y + 1) % h);
            div[y * w + x] = 0.5 * (gx[y * w + xr] - gx[y * w + xl]) + 0.5 * (gy[yd * w + x] - gy[yu * w + x]);
        }
    }
    solve_poisson(&div, w, h, iterations)
}

/// Solves `laplacian(height) = div` on a periodic grid, coarse levels first.
fn solve_poisson(div: &[f32], w: usize, h: usize, iterations: usize) -> Vec<f32> {
    let mut height = if w >= 16 && h >= 16 && w.is_multiple_of(2) && h.is_multiple_of(2) {
        let (cw, ch) = (w / 2, h / 2);
        let mut coarse_div = vec![0.0f32; cw * ch];
        for y in 0..ch {
            for x in 0..cw {
                let sum = div[2 * y * w + 2 * x] + div[2 * y * w + 2 * x + 1] + div[(2 * y + 1) * w + 2 * x] + div[(2 * y + 1) * w + 2 * x + 1];
                // Grid spacing doubles, so the discrete laplacian scales by four.
                coarse_div[y * cw + x] = sum;
            }
        }
        let coarse = solve_poisson(&coarse_div, cw, ch, iterations);
        let mut fine = vec![0.0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                fine[y * w + x] = coarse[(y / 2) * cw + x / 2];
            }
        }
        fine
    } else {
        vec![0.0f32; w * h]
    };
    let mut next = height.clone();
    for _ in 0..iterations {
        for y in 0..h {
            let (yu, yd) = ((y + h - 1) % h, (y + 1) % h);
            for x in 0..w {
                let (xl, xr) = ((x + w - 1) % w, (x + 1) % w);
                let sum = height[y * w + xl] + height[y * w + xr] + height[yu * w + x] + height[yd * w + x];
                next[y * w + x] = 0.25 * (sum - div[y * w + x]);
            }
        }
        std::mem::swap(&mut height, &mut next);
    }
    height
}

/// Rebalances low against high frequencies: 0.5 keeps the solution, towards 0 favours fine relief, towards 1 large shapes.
pub(super) fn relief_balance(height: Vec<f32>, w: u32, h: u32, balance: f32, tile: bool) -> Result<Vec<f32>, String> {
    if (balance - 0.5).abs() < 1e-4 {
        return Ok(height);
    }
    let image = Image::from_data(w, h, Kind::Gray, height, &Limits::default()).map_err(|e| e.to_string())?;
    let low = crate::ops::gaussian(&image, w.min(h) as f32 * 0.02, tile);
    let (lo_gain, hi_gain) = (balance * 2.0, (1.0 - balance) * 2.0);
    let (image_data, low_data) = (image.data(), low.data());
    Ok(image_data.iter().zip(low_data).map(|(full, low)| low * lo_gain + (full - low) * hi_gain).collect())
}

/// Scales a solved height field into the `0..1` range.
pub(super) fn normalize_height(height: &mut [f32]) {
    let (min, max) = height.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let range = max - min;
    for v in height.iter_mut() {
        *v = if range > 1e-6 { ((*v - min) / range).clamp(0.0, 1.0) } else { 0.5 };
    }
}
