//! Artwork shared by the panel, status icons and the offline asset exporter.
//! Coordinates and pen diameters are in a 100-unit circle. At tray sizes,
//! leave room between strokes instead of shrinking ornamental lines to noise.

#[derive(Clone, Copy, Debug)]
pub enum Guardian {
    Suzaku,
    Baihu,
    Qinglong,
    Xuanwu,
}

#[derive(Clone, Copy)]
pub enum Ink {
    Paper,
    Main,
    Accent,
    Light,
}

use Ink::*;

#[derive(Clone, Copy)]
pub enum Mark {
    Curve(Ink, u8, [u8; 8]),
    Line(Ink, u8, [u8; 4]),
    Dot(Ink, u8, [u8; 2]),
}

use Mark::*;

impl Guardian {
    pub fn colors(self, hovered: bool, pressed: bool) -> [u32; 4] {
        let (paper, main, accent, light) = match self {
            Self::Suzaku => ([0xB33238, 0xC33D41, 0x8F2331], 0xFFE0A0, 0xF4AD5E, 0xFFF5D8),
            Self::Baihu => ([0xFFF6E4, 0xFFFBF1, 0xEDDFCA], 0x47362F, 0xAE7031, 0x89603B),
            Self::Qinglong => ([0x205963, 0x266C76, 0x153F4E], 0xC3F8EA, 0xD5B6FA, 0xF6FDFF),
            Self::Xuanwu => ([0x223361, 0x304578, 0x192445], 0xE1E9FF, 0x7CD9CF, 0xFFE6AC),
        };
        let background = if pressed {
            paper[2]
        } else if hovered {
            paper[1]
        } else {
            paper[0]
        };
        [background, main, accent, light]
    }

    pub fn paint(self, small: bool, mut draw: impl FnMut(Mark)) {
        let draw = &mut draw;
        match self {
            Self::Suzaku => phoenix(small, draw),
            Self::Baihu => tiger(small, draw),
            Self::Qinglong => dragon(small, draw),
            Self::Xuanwu => tortoise(small, draw),
        }
    }
}

fn phoenix(small: bool, draw: &mut impl FnMut(Mark)) {
    // The leading wing, breast and curled neck read as one rising stroke.
    if small {
        draw(Curve(Main, 11, [24, 25, 31, 63, 67, 61, 67, 34]));
        draw(Curve(Main, 9, [17, 47, 23, 55, 33, 57, 47, 54]));
        draw(Curve(Main, 10, [49, 54, 62, 65, 49, 77, 31, 75]));
        draw(Line(Main, 8, [66, 32, 82, 35]));
        draw(Dot(Main, 18, [67, 32]));
        return;
    }
    draw(Curve(Accent, 5, [48, 53, 74, 61, 68, 80, 50, 84]));
    draw(Curve(Main, 7, [48, 53, 63, 68, 42, 81, 29, 74]));
    draw(Curve(Light, 3, [42, 54, 47, 66, 31, 70, 23, 64]));
    draw(Curve(Main, 7, [24, 25, 26, 42, 41, 54, 54, 53]));
    draw(Curve(Main, 5, [16, 41, 22, 53, 34, 57, 46, 54]));
    draw(Curve(Light, 5, [38, 17, 35, 36, 47, 43, 54, 45]));
    draw(Curve(Main, 8, [48, 52, 67, 55, 70, 41, 68, 34]));
    draw(Curve(Accent, 3, [66, 31, 65, 20, 53, 27, 53, 17]));
    draw(Curve(Accent, 3, [67, 28, 69, 21, 60, 21, 61, 16]));
    draw(Line(Light, 5, [70, 32, 78, 34]));
    draw(Line(Light, 3, [77, 33, 83, 36]));
    draw(Dot(Main, 15, [68, 32]));
    draw(Dot(Paper, 4, [70, 31]));
}

fn tiger(small: bool, draw: &mut impl FnMut(Mark)) {
    // Paired ears and cheek stripes frame a central forehead marking.
    for mirror in [false, true] {
        let x = |u| if mirror { 100 - u } else { u };
        let weight = if small { 9 } else { 5 };
        draw(Curve(
            Main,
            weight,
            [x(50), 27, x(16), 24, x(9), 70, x(43), 77],
        ));
        draw(Curve(
            Main,
            weight,
            [x(43), 77, x(46), 79, x(48), 79, x(50), 79],
        ));
        draw(Curve(
            Main,
            weight,
            [x(23), 39, x(12), 21, x(25), 16, x(36), 29],
        ));
        draw(Line(Main, weight, [x(31), 45, x(39), 49]));
        if !small {
            draw(Line(Main, 4, [x(21), 53, x(29), 55]));
            draw(Line(Main, 4, [x(25), 63, x(32), 62]));
            draw(Curve(Main, 3, [x(50), 62, x(50), 68, x(44), 70, x(39), 67]));
        }
    }
    draw(Line(Accent, if small { 7 } else { 4 }, [50, 29, 50, 43]));
    if !small {
        draw(Line(Accent, 4, [41, 35, 59, 35]));
        draw(Line(Accent, 4, [43, 43, 57, 43]));
    }
    draw(Line(Main, if small { 9 } else { 6 }, [46, 59, 54, 59]));
    draw(Dot(Main, if small { 8 } else { 6 }, [50, 62]));
}

fn dragon(small: bool, draw: &mut impl FnMut(Mark)) {
    // A coiling river dragon, with branching horns and a pearl under the jaw.
    let weight = if small { 11 } else { 8 };
    draw(Curve(Main, weight, [65, 32, 30, 9, 8, 49, 39, 53]));
    draw(Curve(Main, weight, [39, 53, 52, 55, 72, 51, 70, 67]));
    draw(Curve(Main, weight, [70, 67, 69, 81, 40, 85, 30, 69]));
    draw(Line(Main, weight, [63, 32, 78, 38]));
    draw(Dot(Main, if small { 16 } else { 11 }, [65, 32]));
    draw(Line(Accent, if small { 7 } else { 4 }, [60, 28, 57, 15]));
    if !small {
        draw(Line(Accent, 4, [58, 20, 51, 17]));
        draw(Line(Accent, 4, [67, 28, 71, 21]));
        draw(Line(Main, 4, [61, 37, 69, 40]));
        draw(Line(Main, 4, [77, 36, 79, 33]));
        draw(Curve(Accent, 3, [36, 43, 38, 34, 49, 34, 55, 40]));
        draw(Curve(Accent, 4, [24, 60, 34, 70, 46, 69, 53, 64]));
        draw(Curve(Accent, 3, [79, 39, 75, 44, 84, 44, 84, 50]));
        draw(Dot(Paper, 3, [67, 32]));
    }
    draw(Dot(Light, if small { 9 } else { 6 }, [64, 47]));
}

fn tortoise(small: bool, draw: &mut impl FnMut(Mark)) {
    // Tortoise seen from above, with a jade serpent around its shell.
    let weight = if small { 8 } else { 5 };
    for mirror in [false, true] {
        let x = |u| if mirror { 90 - u } else { u };
        draw(Line(Main, weight, [x(29), 37, x(20), 32]));
        draw(Line(Main, weight, [x(29), 64, x(22), 70]));
        draw(Curve(Main, weight, [45, 28, x(17), 28, x(17), 74, 45, 74]));
    }
    draw(Dot(Main, if small { 14 } else { 12 }, [45, 22]));
    if small {
        draw(Dot(Main, 14, [45, 51]));
    } else {
        let shell = [[45, 38], [56, 44], [56, 57], [45, 64], [34, 57], [34, 44]];
        for (i, [x, y]) in shell.into_iter().enumerate() {
            let [u, v] = shell[(i + 1) % shell.len()];
            draw(Line(Main, 3, [x, y, u, v]));
            let [u, v] = [[45, 28], [63, 39], [63, 62], [45, 74], [27, 62], [27, 39]][i];
            draw(Line(Main, 3, [x, y, u, v]));
        }
    }
    draw(Curve(Accent, weight, [40, 83, 73, 90, 91, 59, 78, 41]));
    draw(Curve(Accent, weight, [78, 41, 74, 35, 82, 29, 73, 25]));
    draw(Dot(Accent, if small { 12 } else { 11 }, [71, 25]));
    if !small {
        draw(Dot(Paper, 3, [70, 24]));
        draw(Line(Accent, 3, [62, 25, 67, 25]));
    }
}

pub const RIM_INSET: f32 = 4.5;
pub const RIM_WIDTH: f32 = 1.5;
pub const SMALL_MAX: f32 = 32.0;
