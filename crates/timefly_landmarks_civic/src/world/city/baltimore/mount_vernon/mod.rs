//! Mount Vernon Place Methodist Church (1872), the "Cathedral of Methodism": green stone in bands
//! of brown and buff, a nave between two aisles, a tower with a stone spire on the corner of the
//! square, and a transept behind that holds the parish's own rooms.
//!
//! `+z` looks south, across East Mount Vernon Place, and `+x` east. The origin is the middle of
//! the mapped outline. The nave's middle lies east of it, for the tower takes the west corner.
mod front;
mod inside;
mod sides;
#[cfg(test)]
mod tests;
mod timber;
mod towers;

use super::super::church_parts::*;
use super::shell::{samples, screen};
use super::*;
use crate::carved::Arches;
use crate::interiors::{arch_section, deco_box, solid_box, wall};
use crate::models::Side;
use crate::ornament::Panel;
use crate::parts::{lathe_sides, prism, slab};
use crate::stained::{Glass, Stained};
use facade::{Head, Opening, Wall};

/// The walls' serpentine, the two sandstones its corners and arches are striped with, and the
/// spires' stone.
const GREEN: Colour = [134, 138, 116];
const BUFF: Colour = [180, 170, 140];
const BROWN: Colour = [98, 72, 64];
const RUSSET: Colour = [134, 110, 92];
const SPIRE: Colour = [84, 70, 65];
const ROOF: Colour = [86, 93, 106];
const COPPER: Colour = [126, 170, 150];
const IRON: Colour = [48, 48, 52];
const STEP: Colour = [168, 164, 154];
const DOORS: Colour = [104, 74, 50];
/// The plaster within, scored like blocks of stone.
const CREAM: Colour = [226, 216, 192];

/// The main floor, up the steps from the square.
const FLOOR: f32 = 1.7;
/// The nave's axis, half its width to the clerestory's outer faces, its eaves and its ridge.
const AXIS: f32 = 1.55;
const NAVE: f32 = 6.1;
const EAVES: f32 = 15.2;
const RIDGE: f32 = 25.;
/// The aisles' walls: outer and inner faces, west and east, and their eaves.
const WEST: [f32; 2] = [-9.9, -9.2];
const EAST: [f32; 2] = [11.4, 10.7];
const AISLE_EAVES: [f32; 2] = [11.4, 11.9];
/// The foot of the clerestory, where the aisles' roofs lean on it.
const LEAN: f32 = 13.5;
/// The front wall, inner and outer face, and the front of the porches before its doors.
const FRONT: [f32; 2] = [22.9, 23.6];
const PORCH: f32 = 24.9;
/// The three doors: how far from the axis each stands, half its width and its head.
const DOORWAYS: [f32; 3] = [-3.2, 0., 3.2];
const DOOR: [f32; 2] = [0.95, 4.5];
/// The wall behind the pulpit, front and back, and the transept's front wall.
const PULPIT: [f32; 2] = [-9.7, -10.4];
const CROSSING: f32 = -11.7;
/// The transept's back wall.
const BACK: f32 = -24.9;
/// The middle of the south-west tower and of the south-east turret, and half the core of each.
const TOWER: Vec2 = Vec2::new(-7.5, 20.85);
const TOWER_HALF: f32 = 3.3;
const TURRET: Vec2 = Vec2::new(8.95, 22.25);
const TURRET_HALF: f32 = 2.2;
/// The turret in the corner between the west aisle and the transept.
const CORNER: Vec2 = Vec2::new(-10.1, -8.4);
/// The rose window: its middle and radius.
const ROSE: [f32; 2] = [13.2, 2.3];
/// The aisles' windows: the middle of each along `z`, and their sill, width and height.
const WINDOWS: [f32; 6] = [15., 11., 7., 3., -1., -5.];
const WINDOW: [f32; 3] = [3., 1.7, 6.8];
/// The columns between them.
const COLUMNS: [f32; 6] = [13., 9., 5., 1., -3., -7.];

/// Flowers and leaves in violet, gold and green on pale glass.
const FLOWERS: Glass = Glass {
    fields: [[196, 182, 214], [226, 214, 176]],
    borders: [[168, 44, 58], [70, 64, 158]],
    medals: [[126, 70, 160], [212, 166, 60]],
    robes: [[66, 132, 88], [186, 60, 74], [74, 110, 190]],
    faces: [232, 224, 204],
    halo: [222, 172, 62],
};
/// The rose's: blue and violet round a pale eye.
const ROSES: Glass = Glass {
    fields: [[84, 92, 196], [150, 108, 190]],
    borders: [[196, 186, 220], [180, 58, 84]],
    medals: [[206, 200, 230], [84, 92, 196]],
    robes: [[180, 58, 84], [216, 172, 72], [92, 150, 120]],
    faces: [236, 230, 214],
    halo: [222, 172, 62],
};
/// The same windows from the street, dark with the church behind them.
const DULL: Glass = Glass {
    fields: [[104, 104, 122], [96, 100, 112]],
    borders: [[112, 76, 84], [82, 84, 122]],
    medals: [[98, 80, 116], [124, 108, 82]],
    robes: [[80, 104, 92], [112, 74, 80], [84, 96, 120]],
    faces: [124, 120, 112],
    halo: [124, 108, 82],
};
/// Every window from outside: panes between bars of buff stone.
const TRACERY: Tracery = Tracery {
    bars: BUFF,
    trim: BROWN,
    glass: DULL,
    lights: 2,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let cross = match s.phase? {
        "opened" => false,
        "cross" => true,
        _ => return None,
    };
    front::draw(s);
    towers::draw(s);
    sides::draw(s);
    if s.near() {
        inside::draw(s, cross);
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A slope of a hollow roof along `z`: its foot and head on the outside and inside (`x`, `y`).
fn slope(
    m: &mut Model,
    [outer, inner]: [Colour; 2],
    over: [Vec2; 2],
    under: [Vec2; 2],
    z: [f32; 2],
) {
    let way = |p: [Vec2; 2]| (p[1] - p[0]).perp().normalize();
    let up = |n: Vec2| if n.y < 0. { -n } else { n };
    let at = |p: Vec2, k: usize| p.extend(z[k]);
    let quad = |p: [Vec2; 2]| [at(p[0], 0), at(p[1], 0), at(p[1], 1), at(p[0], 1)];
    face(m.part(outer), &quad(over), up(way(over)).extend(0.));
    face(m.part(inner), &quad(under), -up(way(under)).extend(0.));
    let foot = [over[0], under[0]];
    face(m.part(outer), &quad(foot), Vec3::NEG_Y);
    for (k, out) in [(0, Vec3::NEG_Z), (1, Vec3::Z)] {
        let end = [over[0], over[1], under[1], under[0]].map(|p| at(p, k));
        face(m.part(outer), &end, out);
    }
    let n = ((over[1] - over[0]).abs().max_element() / 0.7).ceil();
    for i in 0..n as usize {
        let ends = [i, i + 1].map(|i| i as f32 / n);
        let mut lo = Vec2::INFINITY;
        let mut hi = Vec2::NEG_INFINITY;
        for t in ends {
            for line in [over, under] {
                let p = line[0].lerp(line[1], t);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        // Its lower inside corner is air.
        lo.y = lo.y.max(under[0].lerp(under[1], ends[0]).y);
        let (lo, hi) = (lo.extend(z[0]), hi.extend(z[1]));
        m.collide(0.5 * (lo + hi), hi - lo);
    }
}

/// Bands of brown stone across something buff that stands `out` from a wall.
fn stripes(s: &mut Site, wall: &Wall, [u, wide]: [f32; 2], [lo, hi]: [f32; 2], out: f32) {
    let pitch = if s.full() { 0.9 } else { 1.8 };
    let n = ((hi - lo) / pitch) as usize;
    let part = s.m.part(RUSSET);
    for i in 0..n {
        let y = lo + pitch * (i as f32 + 0.25);
        let half = 0.5 * wide + 0.02;
        wall.bar(
            part,
            [u - half, u + half],
            [y, y + 0.42 * pitch],
            [0.02, out + 0.02],
        );
    }
}

/// How a pointed arch of cut stones is laid on a wall: its middle, half its opening and its
/// springing, how sharp it is, and how wide its stones are.
#[derive(Clone, Copy)]
struct Voussoirs {
    u: f32,
    half: f32,
    spring: f32,
    point: f32,
    wide: f32,
}

impl Voussoirs {
    /// The stones, in turns of two colours, and the jambs under them down to `foot`.
    fn draw(&self, s: &mut Site, wall: &Wall, colours: [Colour; 2], foot: f32, out: f32) {
        let n = if self.half < 0.7 {
            s.steps(8, 6, 4)
        } else {
            s.steps(14, 8, 4)
        };
        let inner = arch_section(self.half, self.point, n);
        let grown = self.half + self.wide;
        let outer = arch_section(grown, self.point * self.half / grown, n);
        let mid = 0.5 * n as f32;
        let ahead = point(wall.out, 0.);
        for k in 0..n {
            let side = (k as f32 + 0.5 - mid).abs() as usize;
            let at = |p: Vec2, d: f32| wall.point(self.u + p.x, self.spring + p.y, d);
            let ring = [inner[k], inner[k + 1], outer[k + 1], outer[k]];
            let part = s.m.part(colours[side % 2]);
            face(part, &ring.map(|p| at(p, out)), ahead);
            let [_, _, c, d] = ring;
            face(
                part,
                &[at(d, 0.), at(c, 0.), at(c, out), at(d, out)],
                Vec3::Y,
            );
        }
        let tall = self.spring - foot;
        if tall < 0.3 {
            return;
        }
        let n = (tall / 0.6).round().max(1.) as usize;
        for side in [-1.0f32, 1.] {
            let ends = [side * self.half, side * grown].map(|x| self.u + x);
            let u = [ends[0].min(ends[1]), ends[0].max(ends[1])];
            for k in 0..n {
                let y = [k, k + 1].map(|k| foot + tall * k as f32 / n as f32);
                wall.rib(s.m.part(colours[(n - k) % 2]), u, y, out);
            }
        }
    }
}

/// A gablet: a steep little gable of stone before a wall, with its sloping mouldings and a bud
/// on its tip.
fn gablet(
    s: &mut Site,
    c: Colour,
    wall: &Wall,
    [u, wide]: [f32; 2],
    [y, rise]: [f32; 2],
    out: f32,
) {
    let wall = Wall {
        at: wall.point(u, 0., 0.).xz(),
        ..*wall
    };
    wall.gable(s.m.part(c), [0., wide], [y, rise], out);
    if s.full() {
        let size = [0.5 * wide, y, rise];
        raking(s, BROWN, &wall, size, [-0.02, 0.14], [0., out + 0.06]);
        let tip = wall.point(0., y + rise - 0.1, 0.5 * out);
        let b = s.m.part(BROWN);
        let bud = [
            (0.05, 0.),
            (0.13, 0.22),
            (0.05, 0.36),
            (0.1, 0.5),
            (0., 0.66),
        ];
        lathe_sides(
            b,
            tip.xz(),
            &bud.map(|(r, h)| (r * (1. + 0.2 * wide), tip.y + h)),
            4,
            0.,
        );
    }
}
