//! The GPU orb, draft header and CPU tray rasterizer share the same artwork.
use super::guardians::{Guardian, Ink, Mark, RIM_INSET, RIM_WIDTH, SMALL_MAX};
use super::{CandidateQuad, ThemePreset, srgb_color};
use std::sync::OnceLock;

fn guardian(preset: ThemePreset) -> Guardian {
    match preset {
        ThemePreset::Baihu => Guardian::Baihu,
        ThemePreset::Qinglong => Guardian::Qinglong,
        ThemePreset::Xuanwu => Guardian::Xuanwu,
        _ => Guardian::Suzaku,
    }
}

pub fn theme_badge_quads(
    preset: ThemePreset,
    rect: [f32; 4],
    hovered: bool,
    pressed: bool,
) -> Vec<CandidateQuad> {
    let symbol = guardian(preset);
    let colors = symbol.colors(hovered, pressed).map(srgb_color);
    let [x, y, w, h] = rect;
    let size = w.min(h);
    if size <= 0.0 {
        return Vec::new();
    }
    let x = x + (w - size) * 0.5;
    let y = y + (h - size) * 0.5;
    let rect = [x, y, size, size];
    let mut quads = Vec::with_capacity(if size <= SMALL_MAX { 48 } else { 160 });
    quads.push(CandidateQuad::rounded(
        rect,
        colors[Ink::Paper as usize],
        size * 0.5,
    ));
    // On a light menu the ivory badge needs an edge even at 16px.
    let outline = colors[Ink::Accent as usize];
    if matches!(symbol, Guardian::Baihu) {
        quads.push(CandidateQuad::outline(
            rect,
            outline,
            size * 0.5,
            (size * 0.012).max(0.8),
        ));
    }
    if size > SMALL_MAX {
        let inset = size * (RIM_INSET - RIM_WIDTH * 0.5) / 100.0;
        quads.push(CandidateQuad::outline(
            [x + inset, y + inset, size - 2.0 * inset, size - 2.0 * inset],
            outline,
            size * 0.5,
            size * RIM_WIDTH / 100.0,
        ));
    }
    paint_symbol(&mut quads, rect, symbol, colors);
    quads
}

pub(super) fn paint_symbol(
    quads: &mut Vec<CandidateQuad>,
    rect: [f32; 4],
    symbol: Guardian,
    colors: [[f32; 4]; 4],
) {
    use crate::ime::{icon_curve, icon_line};
    let unit = |v: u8| f32::from(v) * 0.01;
    let point = |u, v| [unit(u), unit(v)];
    let small = rect[2].min(rect[3]) <= SMALL_MAX;
    symbol.paint(small, |mark| match mark {
        Mark::Line(ink, diameter, [a, b, c, d]) => {
            icon_line(
                quads,
                rect,
                point(a, b),
                point(c, d),
                colors[ink as usize],
                unit(diameter),
            );
        }
        Mark::Dot(ink, diameter, [a, b]) => {
            icon_line(
                quads,
                rect,
                point(a, b),
                point(a, b),
                colors[ink as usize],
                unit(diameter),
            );
        }
        Mark::Curve(ink, diameter, [a, b, c, d, e, f, g, h]) => {
            let curve = [point(a, b), point(c, d), point(e, f), point(g, h)];
            icon_curve(quads, rect, curve, colors[ink as usize], unit(diameter));
        }
    });
}

pub fn suzaku_badge_quads(rect: [f32; 4], hovered: bool, pressed: bool) -> Vec<CandidateQuad> {
    theme_badge_quads(ThemePreset::Suzaku, rect, hovered, pressed)
}

pub fn suzaku_icon_argb(size: u32) -> Vec<u8> {
    theme_icon_argb(ThemePreset::Suzaku, size)
}

// Only retain sizes advertised by the Linux tray. Windows reuse the 64px
// Suzaku raster. Non-guardian themes share the same bird as the launcher.
fn tray_icon_slot(preset: ThemePreset, size: u32) -> Option<&'static OnceLock<Vec<u8>>> {
    const SIZES: [u32; 5] = [16, 22, 32, 48, 64];
    type Sizes = [OnceLock<Vec<u8>>; SIZES.len()];
    static ICONS: [Sizes; 4] = [const { [const { OnceLock::new() }; SIZES.len()] }; 4];
    let index = SIZES.iter().position(|&px| px == size)?;
    Some(&ICONS.get(guardian(preset) as usize)?[index])
}

/// Straight ARGB for StatusNotifierItem. Each caller owns its pixels so
/// converting a window icon to RGBA cannot change the tray icon.
pub fn theme_icon_argb(preset: ThemePreset, size: u32) -> Vec<u8> {
    match tray_icon_slot(preset, size) {
        Some(slot) => slot.get_or_init(|| rasterize_icon(preset, size)).clone(),
        None => rasterize_icon(preset, size),
    }
}

fn rasterize_icon(preset: ThemePreset, size: u32) -> Vec<u8> {
    let size = size.clamp(1, 256) as usize;
    let scale = 4usize;
    let side = size * scale;
    let mut samples = vec![[0.0f32; 4]; side * side];
    let margin = size as f32 * 0.04;
    let quads = theme_badge_quads(
        preset,
        [
            margin,
            margin,
            size as f32 - margin * 2.0,
            size as f32 - margin * 2.0,
        ],
        false,
        false,
    );
    for quad in quads {
        let [x, y, w, h] = quad.rect;
        let left = (x * scale as f32).floor().max(0.0) as usize;
        let top = (y * scale as f32).floor().max(0.0) as usize;
        let right = ((x + w) * scale as f32).ceil().max(0.0) as usize;
        let bottom = ((y + h) * scale as f32).ceil().max(0.0) as usize;
        for sy in top..bottom.min(side) {
            for sx in left..right.min(side) {
                let point = [
                    (sx as f32 + 0.5) / scale as f32,
                    (sy as f32 + 0.5) / scale as f32,
                ];
                if quad.signed_distance(point) > 0.0 {
                    continue;
                }
                let target = &mut samples[sy * side + sx];
                let alpha = quad.color[3];
                for (value, color) in target[..3].iter_mut().zip(quad.color) {
                    *value = color * alpha + *value * (1.0 - alpha);
                }
                target[3] = alpha + target[3] * (1.0 - alpha);
            }
        }
    }
    let srgb = |linear: f32| -> u8 {
        let v = if linear <= 0.0031308 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    let mut argb = vec![0; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let mut mean = [0.0f32; 4];
            for sy in y * scale..(y + 1) * scale {
                for sx in x * scale..(x + 1) * scale {
                    for (value, sample) in mean.iter_mut().zip(samples[sy * side + sx]) {
                        *value += sample / (scale * scale) as f32;
                    }
                }
            }
            let offset = (y * size + x) * 4;
            argb[offset] = (mean[3] * 255.0).round() as u8;
            if mean[3] > 0.0 {
                for channel in 0..3 {
                    argb[offset + 1 + channel] = srgb(mean[channel] / mean[3]);
                }
            }
        }
    }
    argb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_cache_preserves_pixels_and_isolates_window_conversions() {
        for preset in ThemePreset::ALL.into_iter().filter(|p| p.is_guardian()) {
            for size in [16, 22, 32, 48, 64] {
                let expected = rasterize_icon(preset, size);
                let mut pixels = theme_icon_argb(preset, size);
                assert_eq!(pixels, expected);
                for pixel in pixels.chunks_exact_mut(4) {
                    pixel.rotate_left(1);
                }
                assert_eq!(tray_icon_slot(preset, size).unwrap().get(), Some(&expected));
                assert_eq!(theme_icon_argb(preset, size), expected);
            }
        }
    }

    #[test]
    fn tray_cache_shares_the_bird_and_bypasses_custom_sizes() {
        let bird = tray_icon_slot(ThemePreset::Suzaku, 64).unwrap();
        for preset in ThemePreset::ALL.into_iter().filter(|p| !p.is_guardian()) {
            assert!(std::ptr::eq(bird, tray_icon_slot(preset, 64).unwrap()));
            assert_eq!(theme_icon_argb(preset, 64), suzaku_icon_argb(64));
        }
        for size in [0, 17, 63, 65, 256, u32::MAX] {
            assert!(tray_icon_slot(ThemePreset::Suzaku, size).is_none());
        }
        assert_eq!(
            suzaku_icon_argb(17),
            rasterize_icon(ThemePreset::Suzaku, 17)
        );
    }

    #[test]
    fn guardian_emblems_are_distinct_smooth_and_bounded() {
        let mut reference = Vec::new();
        for preset in ThemePreset::ALL.into_iter().filter(|p| p.is_guardian()) {
            for size in [16, 22, 32, 48, 64] {
                let pixels = theme_icon_argb(preset, size);
                assert_eq!(pixels.len(), (size * size * 4) as usize);
                assert_eq!(&pixels[..4], &[0; 4]);
                assert!(pixels.chunks_exact(4).any(|p| p[0] > 0 && p[0] < 255));
                if size == 32 {
                    assert!(reference.iter().all(|previous| previous != &pixels));
                    reference.push(pixels);
                }
            }
            for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                let quads = theme_badge_quads(preset, [0.0, 0.0, 92.0, 92.0], hovered, pressed);
                assert!(quads.len() < 500, "{preset:?} geometry budget");
                assert!(quads.iter().all(|q| q.signed_distance([0.0, 0.0]) > 0.0));
            }
        }
    }
    #[test]
    fn emblem_is_smooth_bounded_and_transparent_at_all_tray_sizes() {
        for size in [16, 22, 32, 48, 64] {
            let pixels = suzaku_icon_argb(size);
            assert_eq!(pixels.len(), (size * size * 4) as usize);
            assert_eq!(&pixels[..4], &[0; 4]);
            assert!(pixels.chunks_exact(4).any(|p| p[0] > 0 && p[0] < 255));
            assert!(
                pixels
                    .chunks_exact(4)
                    .any(|p| p[0] == 255 && p[1] > 200 && p[2] > 150)
            );
        }
        assert!(suzaku_badge_quads([0.0, 0.0, 92.0, 92.0], false, false).len() < 500);
    }
}
