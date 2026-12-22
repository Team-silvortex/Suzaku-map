//! Export checked-in, dependency-free launcher art from the panel's geometry.
//! Run from the project root with `cargo run --example guardian_assets -- --write`.
#[path = "../src/ime/gpu/guardians.rs"]
mod guardians;

use guardians::{Guardian, Ink, Mark, RIM_INSET, RIM_WIDTH, SMALL_MAX};
use std::fmt::Write;
use std::fs;
use std::path::Path;

fn circle(x: u8, y: u8, r: f32) -> String {
    format!(
        "M{x} {}a{r} {r} 0 1 0 0 {}a{r} {r} 0 1 0 0 -{}Z",
        f32::from(y) - r,
        r * 2.,
        r * 2.
    )
}

fn artwork(symbol: Guardian, name: &str, size: u16, android: bool) -> String {
    let small = f32::from(size) <= SMALL_MAX;
    let colors = symbol.colors(false, false);
    let mut text = if android {
        format!(
            r#"<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="{size}dp" android:height="{size}dp"
    android:viewportWidth="108" android:viewportHeight="108">
  <group android:translateX="4" android:translateY="4">
"#
        )
    } else {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-4 -4 108 108" width="{size}" height="{size}" role="img" aria-labelledby="title" fill="none" stroke-linecap="round">
  <title id="title">{name}</title>
"#
        )
    };
    let mut path = |tone: Ink, width: f32, data: String| {
        let color = colors[tone as usize];
        let style = match (android, width == 0.) {
            (true, true) => format!("android:fillColor=\"#{color:06X}\""),
            (true, false) => format!(
                "android:strokeColor=\"#{color:06X}\" android:strokeWidth=\"{width}\" android:strokeLineCap=\"round\""
            ),
            (false, true) => format!("fill=\"#{color:06X}\""),
            (false, false) => format!("stroke=\"#{color:06X}\" stroke-width=\"{width}\""),
        };
        if android {
            writeln!(text, "    <path {style} android:pathData=\"{data}\" />").unwrap();
        } else {
            writeln!(text, "  <path {style} d=\"{data}\"/>").unwrap();
        }
    };
    path(Ink::Paper, 0., circle(50, 50, 50.));
    if matches!(symbol, Guardian::Baihu) {
        path(Ink::Accent, 1.2, circle(50, 50, 49.4));
    }
    if !small {
        path(Ink::Accent, RIM_WIDTH, circle(50, 50, 50. - RIM_INSET));
    }
    symbol.paint(small, |mark| match mark {
        Mark::Line(ink, w, [a, b, c, d]) => path(ink, w.into(), format!("M{a} {b}L{c} {d}")),
        Mark::Curve(ink, w, [a, b, c, d, e, f, g, h]) => {
            path(ink, w.into(), format!("M{a} {b}C{c} {d} {e} {f} {g} {h}"))
        }
        Mark::Dot(ink, w, [x, y]) => path(ink, 0., circle(x, y, f32::from(w) * 0.5)),
    });
    text.push_str(if android {
        "  </group>\n</vector>\n"
    } else {
        "</svg>\n"
    });
    text
}

fn export(write: bool) {
    use Guardian::*;
    for (mark, name, filename, size) in [
        (Suzaku, "Suzaku — Vermilion Bird", "suzaku-bird", 1024),
        (Suzaku, "Suzaku — Small icon", "suzaku-small", 32),
        (Baihu, "Baihu — White Tiger", "baihu", 256),
        (Qinglong, "Qinglong — Azure Dragon", "qinglong", 256),
        (Xuanwu, "Xuanwu — Black Tortoise", "xuanwu", 256),
        (Suzaku, "Suzaku", "ic_launcher", 48),
        (Baihu, "Baihu", "ic_baihu", 48),
        (Qinglong, "Qinglong", "ic_qinglong", 48),
        (Xuanwu, "Xuanwu", "ic_xuanwu", 48),
        (Suzaku, "Suzaku", "compact_bubble_suzaku", 24),
        (Baihu, "Baihu", "compact_bubble_baihu", 24),
        (Qinglong, "Qinglong", "compact_bubble_qinglong", 24),
        (Xuanwu, "Xuanwu", "compact_bubble_xuanwu", 24),
    ] {
        let android = filename.starts_with("ic_") || filename.starts_with("compact_bubble_");
        let path = if android {
            format!("android/app/src/main/res/drawable/{filename}.xml")
        } else {
            format!("src/assets/icons/{filename}.svg")
        };
        let asset = artwork(mark, name, size, android);
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        if write {
            fs::write(path, asset).unwrap();
        } else {
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                asset,
                "Regenerate {} with cargo run --example guardian_assets -- --write",
                path.display()
            );
        }
    }
}

fn main() {
    export(std::env::args().nth(1).as_deref() == Some("--write"));
}

#[test]
fn published_icons_match_panel_geometry() {
    export(false);
}
