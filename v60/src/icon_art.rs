// Procedural app icon (a glossy smiley). Kept free of `crate::` paths so build.rs can `include!` it
// to produce the .ico embedded in the executable, while the app uses it for the crisp tray icon.

/// Renders the icon at `size`x`size` pixels. Returns straight-alpha BGRA rows, top-down.
pub fn render_icon_bgra(size: u32) -> Vec<u8> {
    const SS: u32 = 4; // 4x4 supersampling
    let s = size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / s;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / s;
                    let (dx, dy) = (x - 0.5, y - 0.5);
                    let d = (dx * dx + dy * dy).sqrt();
                    let radius = 0.47;
                    if d > radius {
                        continue;
                    }
                    // Face: warm vertical gradient with a soft top highlight.
                    let t = (y - 0.03) / 0.94;
                    let mut c = (lerp(1.0, 1.0, t), lerp(0.88, 0.66, t), lerp(0.36, 0.0, t));
                    let hl = ((0.30 - ((x - 0.5).powi(2) * 1.6 + (y - 0.24).powi(2) * 4.0).sqrt()) / 0.30).max(0.0);
                    c = (c.0, c.1 + (1.0 - c.1) * hl * 0.55, c.2 + (1.0 - c.2) * hl * 0.55);
                    // Rim
                    if d > radius - 0.035 {
                        c = (0.93, 0.58, 0.0);
                    }
                    let dark = (0.36, 0.22, 0.05);
                    // Eyes
                    for ex in [0.355f32, 0.645] {
                        let (ux, uy) = ((x - ex) / 0.062, (y - 0.39) / 0.095);
                        if ux * ux + uy * uy <= 1.0 {
                            c = dark;
                        }
                    }
                    // Smile: arc of a circle, rounded ends.
                    let (cx, cy, rr, w) = (0.5f32, 0.47f32, 0.235f32, 0.05f32);
                    let ang = (y - cy).atan2(x - cx);
                    let a0 = 0.45f32;
                    let a1 = std::f32::consts::PI - 0.45;
                    let dist = if ang >= a0 && ang <= a1 {
                        (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - rr).abs()
                    } else {
                        let e0 = (cx + rr * a0.cos(), cy + rr * a0.sin());
                        let e1 = (cx + rr * a1.cos(), cy + rr * a1.sin());
                        let d0 = ((x - e0.0).powi(2) + (y - e0.1).powi(2)).sqrt();
                        let d1 = ((x - e1.0).powi(2) + (y - e1.1).powi(2)).sqrt();
                        d0.min(d1)
                    };
                    if dist <= w / 2.0 {
                        c = dark;
                    }
                    r += c.0;
                    g += c.1;
                    b += c.2;
                    a += 1.0;
                }
            }
            let n = (SS * SS) as f32;
            if a > 0.0 {
                let i = ((py * size + px) * 4) as usize;
                out[i] = (b / a * 255.0).round() as u8;
                out[i + 1] = (g / a * 255.0).round() as u8;
                out[i + 2] = (r / a * 255.0).round() as u8;
                out[i + 3] = (a / n * 255.0).round() as u8;
            }
        }
    }
    out
}

/// Builds a multi-resolution .ico file (32-bit BMP entries) from the procedural icon.
pub fn build_ico(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &sz in sizes {
        let px = render_icon_bgra(sz);
        let mut img = Vec::new();
        img.extend_from_slice(&40u32.to_le_bytes());
        img.extend_from_slice(&(sz as i32).to_le_bytes());
        img.extend_from_slice(&((sz * 2) as i32).to_le_bytes());
        img.extend_from_slice(&1u16.to_le_bytes());
        img.extend_from_slice(&32u16.to_le_bytes());
        img.extend_from_slice(&[0u8; 24]);
        for row in (0..sz).rev() {
            let start = (row * sz * 4) as usize;
            img.extend_from_slice(&px[start..start + (sz * 4) as usize]);
        }
        let mask_row = sz.div_ceil(32) * 4;
        img.extend(std::iter::repeat_n(0u8, (mask_row * sz) as usize));
        images.push(img);
    }
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (i, &sz) in sizes.iter().enumerate() {
        let dim = if sz >= 256 { 0 } else { sz as u8 };
        ico.extend_from_slice(&[dim, dim, 0, 0]);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(images[i].len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += images[i].len() as u32;
    }
    for img in images {
        ico.extend_from_slice(&img);
    }
    ico
}
