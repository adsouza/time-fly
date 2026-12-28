//! The Apollo Theater in Harlem: a narrow terracotta front on 125th Street that leads through to
//! the auditorium, which lies behind the shops with its long side on 126th Street.
//!
//! The outline is OpenStreetMap's, squared to the street grid, and the roofs' heights are the
//! lidar survey's of 2013 and 2014. The front, the marquee and the tall sign follow the city's
//! landmark report of 1983 and photographs of 1946 to 2023.
//!
//! In both plans local `+x` runs east along 125th Street, left to right for someone who faces the
//! front, and `+z` points out over the street.
mod front;
mod letters;
mod signs;
#[cfg(test)]
mod tests;

use super::*;

/// Glazed terracotta: white when new, grey since the restoration found its many shades of grey.
const WHITE_GLAZE: Colour = [226, 222, 211];
const GREY_GLAZE: Colour = [201, 195, 182];
const SIDE_BRICK: Colour = [150, 104, 82];
const TAR: Colour = [96, 94, 92];
const PANES: Colour = [84, 104, 110];
const STEEL: Colour = [44, 50, 58];

/// How the theater shows itself to the street.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// Hurtig & Seamon's burlesque house, without the later signs.
    Burlesque,
    /// The Apollo's marquee of white panels with letters hung on them, and its neon.
    Neon,
    /// The marquee of lights that took its place, over a new ticket booth.
    Lights,
}

impl Look {
    fn glaze(self) -> Colour {
        match self {
            Look::Lights => GREY_GLAZE,
            _ => WHITE_GLAZE,
        }
    }
}

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "apollo-theater" => {
            let look = match s.phase? {
                "burlesque" => Look::Burlesque,
                "neon" => Look::Neon,
                "lights" => Look::Lights,
                _ => return None,
            };
            front::draw(s, look);
            if look != Look::Burlesque {
                signs::marquee(s, look);
                signs::tall_sign(s);
            }
        }
        "apollo-theater-auditorium" => auditorium(s),
        _ => return None,
    }
    s.m.batch_flat_parts();
    Some(())
}

/// The hall itself: blank brick walls, a stage house at the east end, and plant on the roof.
fn auditorium(s: &mut Site) {
    const TOP: f32 = 18.4;
    let hall = [0., 0., 34.4, 25.8];
    let stage = [12.2, -0.4, 9.6, 24.6];
    s.with_finish(Finish::Brick, |s| {
        s.block(SIDE_BRICK, hall, 0., TOP);
        s.block(SIDE_BRICK, stage, TOP, 21.2);
    });
    flat_roof(s, hall, TOP);
    flat_roof(s, stage, 21.2);
    if !s.near() {
        return;
    }
    // Along 126th Street: exits below, a few high windows, and an iron stair down from the
    // balconies.
    let back = Wall::new([0., -12.9], [0., -1.], s.lod);
    for u in [-13., -8., -1.5, 5., 11.5] {
        back.rib(s.m.part(DARK), [u - 0.95, u + 0.95], [0., 2.5], 0.06);
    }
    for u in [-14.5, -10.5, 2.2, 6.2] {
        for lo in [6.2, 10.6, 14.4] {
            back.rib(s.m.part(PANES), [u - 0.6, u + 0.6], [lo, lo + 1.7], 0.05);
            back.rib(
                s.m.part(GREY_GLAZE),
                [u - 0.75, u + 0.75],
                [lo - 0.2, lo],
                0.12,
            );
        }
    }
    for (k, lo) in [4.6, 9., 13.4].into_iter().enumerate() {
        back.bar(s.m.part(STEEL), [-7., 0.6], [lo, lo + 0.1], [0., 1.2]);
        let (from, to) = if k % 2 == 0 { (-6.6, 0.2) } else { (0.2, -6.6) };
        if k > 0 {
            s.rod(
                STEEL,
                back.point(from, lo - 4.3, 0.9),
                back.point(to, lo, 0.9),
                0.07,
            );
        }
        for y in [0.55, 1.05] {
            s.rod(
                STEEL,
                back.point(-7., lo + y, 1.18),
                back.point(0.6, lo + y, 1.18),
                0.03,
            );
        }
    }
    for [x, z, w, d, h] in [
        [-9., 5., 4.2, 3., 2.2],
        [-3., -4., 2.4, 5., 1.6],
        [2.5, 6., 2.2, 2.2, 2.6],
    ] {
        s.block(METAL, [x, z, w, d], TOP, TOP + h);
    }
}

/// Tar inside a low parapet.
fn flat_roof(s: &mut Site, [x, z, w, d]: [f32; 4], y: f32) {
    let half = Vec2::new(w, d) / 2. - 0.45;
    let corner = |u: f32, v: f32| Vec3::new(x + u * half.x, y + 0.06, z + v * half.y);
    let deck = [
        corner(-1., -1.),
        corner(1., -1.),
        corner(1., 1.),
        corner(-1., 1.),
    ];
    face(s.m.part(TAR), &deck, Vec3::Y);
}
