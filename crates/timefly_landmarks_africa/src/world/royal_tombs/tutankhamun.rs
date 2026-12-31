//! The tomb of Tutankhamun in the Valley of the Kings (KV 62): sixteen steps, a sloping corridor and
//! four small rooms, made for someone else and taken for a king who died at about eighteen. Only the
//! burial chamber is painted. Howard Carter found it in November 1922 with nearly everything still in
//! it.
//!
//! The rooms have the sizes that the Theban Mapping Project measured. The pictures were drawn for the
//! game after published descriptions of each wall and Harry Burton's list of who stands where.
use super::*;

pub(super) const ID: &str = "tutankhamun-tomb";

/// The antechamber's floor, and that of the other three rooms.
const ANTE_M: f32 = FLOOR_M - 0.55 * 5.6 - 0.2 * 7.7;
const DEEP_M: f32 = ANTE_M - 0.9;

const WALL: Colour = [214, 198, 166];
const ROOF: Colour = [188, 172, 142];
const SKIN: Skin = [WALL, ROOF];
const GOLD: Colour = [222, 172, 58];
const GILT: Colour = [198, 146, 48];
const QUARTZITE: Colour = [186, 142, 108];
const BLACK_WOOD: Colour = [44, 38, 38];
const WOOD: Colour = [132, 90, 54];
const WHITE_WOOD: Colour = [230, 222, 204];
const BLUE: Colour = [46, 92, 140];
const RED: Colour = [160, 66, 44];
const ALABASTER: Colour = [236, 224, 196];
const BOARDS: Colour = [150, 116, 78];
const STEEL: Colour = [96, 100, 106];

pub(super) fn landing() -> Hall {
    Hall::level([START_X, 10.8], [-0.83, 0.83], FLOOR_M, 2.2)
}

/// The sixteen steps.
pub(super) fn steps() -> Hall {
    Hall {
        fall: 0.55,
        ..Hall::level([10.8, 16.4], [-0.83, 0.83], FLOOR_M, 2.2)
    }
}

fn first_door() -> Hall {
    Hall::level([16.4, 17.4], [-0.75, 0.75], corridor().lo.y, 1.9)
}

fn corridor() -> Hall {
    Hall {
        fall: 0.2,
        ..Hall::level([17.4, 25.1], [-0.83, 0.83], FLOOR_M - 0.55 * 5.6, 2.0)
    }
}

fn second_door() -> Hall {
    Hall::level([25.1, 26.1], [-0.75, 0.75], ANTE_M, 1.9)
}

fn antechamber() -> Hall {
    Hall::level([26.1, 29.65], [-3.6, 4.26], ANTE_M, 2.7)
}

/// The robbers' way into the annexe, the room of odds and ends.
fn annexe() -> [Hall; 2] {
    [
        Hall::level([29.65, 30.65], [-3.0, -1.9], ANTE_M, 1.3),
        Hall::level([30.65, 33.25], [-3.8, 0.5], DEEP_M, 2.55),
    ]
}

/// Where the painted wall stood that Carter had to take down.
fn breach() -> Hall {
    Hall::level([26.5, 29.4], [4.26, 5.26], ANTE_M, 2.6)
}

fn chamber() -> Hall {
    Hall::level([26.1, 32.5], [5.26, 9.36], DEEP_M, 3.65)
}

fn treasury() -> [Hall; 2] {
    [
        Hall::level([25.1, 26.1], [7.5, 8.7], DEEP_M, 1.8),
        Hall::level([21.3, 25.1], [4.9, 9.65], DEEP_M, 2.33),
    ]
}

fn mine() -> Mine {
    let mut halls = vec![landing(), steps(), first_door(), corridor(), second_door()];
    halls.extend([antechamber(), breach(), chamber()]);
    halls.extend(annexe());
    halls.extend(treasury());
    Mine {
        halls,
        porch: porch(&landing()),
        sky: f32::INFINITY,
    }
}

/// How the tomb stands in its time.
#[derive(Clone, Copy, PartialEq)]
enum Age {
    /// With the king's goods in it.
    Full,
    /// Cleared, the king in his outer coffin in the painted room.
    Cleared,
    /// With the king in a glass case by the door.
    Shown,
}

pub(super) fn build(s: &mut Site) -> Option<()> {
    let age = match s.phase? {
        "full" => Age::Full,
        "cleared" => Age::Cleared,
        "shown" => Age::Shown,
        _ => return None,
    };
    court(s, &landing(), RUBBLE_WALL);
    if !s.full() {
        return Some(());
    }
    dress(s, WOOD, &landing());
    way_down(s, &landing(), 0, SKIN, &[]);
    way_down(s, &steps(), 16, SKIN, &[(16.4, first_door())]);
    let ends = [(17.4, first_door()), (25.1, second_door())];
    way_down(s, &corridor(), 0, SKIN, &ends);
    rooms(s);
    mine().collide(&mut s.0.m);
    murals(s);
    coffin(s);
    match age {
        Age::Full => {
            couches(s);
            guards(s);
            chariots(s);
            chests(s);
            jumble(s);
            treasure(s);
        }
        Age::Cleared => {}
        Age::Shown => {
            boards(s);
            king(s);
        }
    }
    lamps(s, age);
    Some(())
}

/// The door between stairs and corridor, and the rooms past the corridor.
fn rooms(s: &mut Site) {
    let d = first_door();
    let block = [
        Vec3::new(d.lo.x, d.lo.y - 0.5, -1.4),
        Vec3::new(d.hi.x, d.hi.y + 0.5, 1.4),
    ];
    hew(s, block, &[cut_out(&d)], SKIN);
    let mut halls = vec![second_door(), antechamber(), breach(), chamber()];
    halls.extend(annexe());
    halls.extend(treasury());
    let halls: Vec<_> = halls.iter().map(cut_out).collect();
    let block = [
        Vec3::new(20.8, DEEP_M - 0.5, -4.3),
        Vec3::new(33.8, DEEP_M + 4.2, 10.2),
    ];
    // The corridor runs through this block, over the treasury's side.
    let mut cut = halls;
    let c = corridor();
    let foot = c.floor(c.hi.x);
    cut.push([
        Vec3::new(20.8, foot - 0.4, -1.2),
        Vec3::new(25.1, foot + 4., 1.2),
    ]);
    hew(s, block, &cut, SKIN);
}

fn murals(s: &mut Site) {
    let c = chamber();
    let (n, e) = (Vec3::X, Vec3::Z);
    let at = |x: f32, z: f32| [x, DEEP_M, z];
    let (wide, deep, high) = (c.hi.x - c.lo.x, c.hi.z - c.lo.z, c.hi.y - c.lo.y);
    let mut put = |picture, side: Side, holes: &[[f32; 4]]| {
        s.0.m.hang(side.painted(picture, [0., 1.], holes));
    };
    // `+x` runs west here, `+z` north.
    put(
        "tutankhamun-north",
        Side::new(at(c.hi.x, c.hi.z), -n, [wide, high]),
        &[],
    );
    put(
        "tutankhamun-west",
        Side::new(at(c.hi.x, c.lo.z), e, [deep, high]),
        &[],
    );
    let [door, _] = treasury();
    let hole = [
        c.hi.z - door.hi.z,
        c.hi.z - door.lo.z,
        0.,
        door.hi.y - door.lo.y,
    ];
    put(
        "tutankhamun-east",
        Side::new(at(c.lo.x, c.hi.z), -e, [deep, high]),
        &[hole],
    );
    let from = breach().hi.x;
    put(
        "tutankhamun-south",
        Side::new(at(from, c.lo.z), n, [c.hi.x - from, high]),
        &[],
    );
}

/// The stone coffin in the middle of the painted room, its lid off, and the gilded coffin in it with
/// the king's face. The four gold shrines that stood round it like boxes in boxes would fill the room
/// to its walls, so they are left out.
fn coffin(s: &mut Site) {
    let mid = Vec2::new(29.3, 7.3);
    let [l, w] = [2.75, 1.47];
    let y = DEEP_M;
    s.block(ALABASTER, [mid.x, mid.y, l + 0.2, w + 0.2], y, y + 0.12);
    for side in [-1., 1.] {
        s.block(
            QUARTZITE,
            [mid.x, mid.y + side * (0.5 * w - 0.09), l, 0.18],
            y + 0.12,
            y + 1.45,
        );
        s.block(
            QUARTZITE,
            [mid.x + side * (0.5 * l - 0.09), mid.y, 0.18, w - 0.36],
            y + 0.12,
            y + 1.45,
        );
    }
    s.block(
        QUARTZITE,
        [mid.x, mid.y, l - 0.36, w - 0.36],
        y + 0.12,
        y + 0.5,
    );
    // The coffin lies with its head to the west, the crook and the flail crossed on its breast.
    let at = |x: f32, up: f32, z: f32| Vec3::new(mid.x + x, y + up, mid.y + z);
    let shape = [
        (-1.12, 0.2),
        (-0.95, 0.3),
        (0.2, 0.36),
        (0.55, 0.42),
        (0.75, 0.3),
        (0.9, 0.26),
        (1.1, 0.16),
    ];
    lying(s, GOLD, &shape.map(|(x, r)| (at(x, 0.8, 0.), r)));
    for (z, up) in [(-0.12, 1.12), (0.12, 1.12)] {
        s.rod(BLUE, at(0.35, up, z), at(0.1, up, -z), 0.035);
        // The hands that hold them, and their lower ends.
        for end in [at(0.35, up, z), at(0.1, up, -z)] {
            let plan = [end.x, end.z, 0.09, 0.09];
            s.block(GOLD, plan, end.y - 0.09, end.y + 0.045);
        }
    }
}

/// A long round body along `x`, as wide each way as given at each point.
fn lying(s: &mut Site, colour: Colour, ribs: &[(Vec3, f32)]) {
    let part = s.0.m.part(colour);
    let n = 12;
    let ring = |(c, r): (Vec3, f32)| {
        std::array::from_fn::<_, 12, _>(|k| {
            let a = Vec2::from_angle(TAU * k as f32 / n as f32) * r;
            c + Vec3::new(0., 0.85 * a.y, a.x)
        })
    };
    for w in ribs.windows(2) {
        let (a, b) = (ring(w[0]), ring(w[1]));
        for k in 0..n {
            let q = (k + 1) % n;
            let out = 0.5 * (a[k] + a[q]) - w[0].0;
            face(part, &[a[k], a[q], b[q], b[k]], out);
        }
    }
    for (rib, out) in [(ribs[0], Vec3::NEG_X), (ribs[ribs.len() - 1], Vec3::X)] {
        face(part, &ring(rib), out);
    }
}

/// The three gilded beds against the west wall, each two long beasts: lions, cows and hippos.
fn couches(s: &mut Site) {
    let y = ANTE_M;
    for (i, z) in [-0.6, 1.4, 3.2].into_iter().enumerate() {
        let x = 28.9;
        s.block(GILT, [x, z, 0.95, 1.6], y + 0.75, y + 0.83);
        for side in [-0.42, 0.42] {
            for end in [-0.7, 0.7] {
                s.rod(
                    GOLD,
                    Vec3::new(x + side, y, z + end),
                    Vec3::new(x + side, y + 0.8, z + end),
                    0.05,
                );
            }
            // The beast's back, neck and head.
            let neck = Vec3::new(x + side, y + 1.25, z - 0.85);
            s.rod(
                GOLD,
                Vec3::new(x + side, y + 0.82, z + 0.8),
                Vec3::new(x + side, y + 0.86, z - 0.7),
                0.07,
            );
            s.rod(GOLD, Vec3::new(x + side, y + 0.84, z - 0.7), neck, 0.07);
            s.block(
                GOLD,
                [neck.x, neck.z - 0.08, 0.17, 0.3],
                neck.y - 0.06,
                neck.y + 0.14,
            );
            if i == 1 {
                // The cow has the sun between her horns.
                for h in [-0.09, 0.09] {
                    s.rod(
                        BLACK_WOOD,
                        neck + Vec3::new(0.3 * h, 0.12, 0.),
                        neck + Vec3::new(h, 0.42, 0.),
                        0.02,
                    );
                }
                s.block(
                    GOLD,
                    [neck.x, neck.z, 0.13, 0.03],
                    neck.y + 0.16,
                    neck.y + 0.32,
                );
            }
            s.rod(
                GOLD,
                Vec3::new(x + side, y + 0.84, z + 0.8),
                Vec3::new(x + side, y + 1.2, z + 0.86),
                0.03,
            );
        }
    }
}

/// The two black watchmen in gold kilts, a mace and a staff in hand, one at each side of the way to
/// the king.
fn guards(s: &mut Site) {
    let y = ANTE_M;
    for (x, side) in [(26.45, 1.), (29.3, -1.)] {
        let z = 3.75;
        let at = |along: f32, up: f32, out: f32| Vec3::new(x + side * along, y + up, z + out);
        s.block(BLACK_WOOD, [x, z, 0.5, 0.36], y, y + 0.08);
        for leg in [-0.08, 0.1] {
            s.rod(
                BLACK_WOOD,
                at(leg, 0.08, 0.),
                at(0.4 * leg, 0.85, 0.),
                0.065,
            );
        }
        s.roundel(
            GOLD,
            [x, z],
            &[(0.2, y + 0.62), (0.15, y + 0.98), (0., y + 0.98)],
        );
        s.roundel(
            BLACK_WOOD,
            [x, z],
            &[
                (0.13, y + 0.98),
                (0.2, y + 1.32),
                (0.19, y + 1.4),
                (0.07, y + 1.44),
                (0.07, y + 1.5),
            ],
        );
        s.roundel(
            GOLD,
            [x, z],
            &[
                (0.16, y + 1.45),
                (0.14, y + 1.6),
                (0.12, y + 1.7),
                (0., y + 1.74),
            ],
        );
        s.block(
            BLACK_WOOD,
            [x + side * 0.09, z, 0.1, 0.13],
            y + 1.5,
            y + 1.66,
        );
        s.rod(BLACK_WOOD, at(0., 1.36, -0.2), at(0.3, 1.02, -0.22), 0.045);
        s.rod(GOLD, at(0.32, 0.08, -0.22), at(0.32, 1.55, -0.22), 0.02);
        s.rod(BLACK_WOOD, at(0., 1.36, 0.2), at(0.05, 0.86, 0.22), 0.045);
        s.rod(GOLD, at(-0.12, 0.84, 0.22), at(0.3, 0.88, 0.22), 0.025);
    }
}

/// The chariots, taken apart to get them down the stairs: wheels and gilded bodies in a heap.
fn chariots(s: &mut Site) {
    let y = ANTE_M;
    for (x, z, lean) in [
        (26.35, -2.9, 0.12),
        (26.6, -2.6, 0.12),
        (26.45, -1.75, 0.14),
        (27.9, -3.4, 0.),
    ] {
        wheel(s, Vec3::new(x, y + 0.47, z), lean, z < -3.);
    }
    for (x, z) in [(27.0, -3.0), (27.1, -2.0)] {
        s.block(GILT, [x, z, 0.5, 0.95], y + 0.3, y + 0.36);
        for side in [-0.45, 0.45] {
            s.block(GOLD, [x, z + side, 0.5, 0.04], y + 0.36, y + 1.0);
        }
        s.block(GOLD, [x - 0.24, z, 0.04, 0.94], y + 0.36, y + 1.0);
        s.rod(
            WOOD,
            Vec3::new(x, y + 0.3, z),
            Vec3::new(x + 0.9, y + 1.7, z - 0.2),
            0.035,
        );
    }
}

/// A light wheel of six spokes that leans on the wall behind it, or on the south wall when `flat`.
fn wheel(s: &mut Site, hub: Vec3, lean: f32, south: bool) {
    let at = |a: f32, r: f32| {
        let p = Vec2::from_angle(a) * r;
        let off = lean * p.y / 0.45;
        hub + if south {
            Vec3::new(p.x, p.y, 0.)
        } else {
            Vec3::new(-off, p.y, p.x)
        }
    };
    for k in 0..12 {
        let a = TAU * k as f32 / 12.;
        s.rod(GILT, at(a, 0.44), at(a + TAU / 12., 0.44), 0.028);
        if k % 2 == 0 {
            s.rod(WOOD, at(a, 0.), at(a, 0.43), 0.018);
        }
    }
}

/// White boxes of food under the beds, painted chests, alabaster jars, and the gold throne.
fn chests(s: &mut Site) {
    let y = ANTE_M;
    for (i, z) in [-1.0, -0.3, 1.0, 1.7, 2.9, 3.5].into_iter().enumerate() {
        let x = 28.75 + 0.12 * (i % 2) as f32;
        s.roundel(
            WHITE_WOOD,
            [x, z],
            &[
                (0.2, y),
                (0.28, y + 0.12),
                (0.28, y + 0.24),
                (0.18, y + 0.34),
                (0., y + 0.36),
            ],
        );
    }
    for (x, z, l, w, colour) in [
        (26.5, 2.7, 0.44, 0.62, RED),
        (26.5, 1.8, 0.5, 0.75, WHITE_WOOD),
        (28.6, -1.75, 0.6, 0.5, BLUE),
    ] {
        s.block(colour, [x, z, l, w], y + 0.1, y + 0.45);
        s.block(GOLD, [x, z, l + 0.04, w + 0.04], y + 0.45, y + 0.49);
        s.taper(colour, [x, z, l, w], y + 0.49, y + 0.62, [0.7 * l, 0.8 * w]);
        s.block(WOOD, [x, z, l - 0.06, w - 0.06], y, y + 0.1);
    }
    for z in [2.15, 2.35, 1.3] {
        let x = if z > 2. { 26.95 } else { 26.4 };
        jar(s, ALABASTER, [x, z], y, 0.55);
    }
    // The throne: under the hippo bed, where Carter found it.
    let (x, z) = (28.2, -0.3);
    s.block(GOLD, [x, z, 0.5, 0.5], y + 0.48, y + 0.54);
    s.block(GOLD, [x + 0.23, z, 0.05, 0.5], y + 0.54, y + 1.04);
    s.block(BLUE, [x + 0.2, z, 0.02, 0.36], y + 0.62, y + 0.94);
    for (dx, dz) in [(-0.22, -0.22), (-0.22, 0.22), (0.22, -0.22), (0.22, 0.22)] {
        s.rod(
            GOLD,
            Vec3::new(x + dx, y, z + dz),
            Vec3::new(x + dx, y + 0.5, z + dz),
            0.035,
        );
    }
    for side in [-0.24, 0.24] {
        s.block(GOLD, [x, z + side, 0.46, 0.03], y + 0.62, y + 0.74);
    }
}

fn jar(s: &mut Site, colour: Colour, at: [f32; 2], foot: f32, high: f32) {
    let ring = [
        (0.22, 0.),
        (0.36, 0.35),
        (0.3, 0.68),
        (0.13, 0.8),
        (0.2, 1.),
        (0., 1.),
    ];
    s.roundel(colour, at, &ring.map(|(r, y)| (r * high, foot + y * high)));
}

/// The annexe, as the robbers left it: beds, boats, stools and jars thrown one on another.
fn jumble(s: &mut Site) {
    let unit = |k: u32| super::super::super::parts::unit(62, k);
    let y = DEEP_M;
    for i in 0..26 {
        let k = 8 * i;
        // Along the far wall and the two ends, so there is room to come in.
        let z = -3.5 + 3.7 * unit(k);
        let x = if (-3.2..-1.4).contains(&z) {
            32.6 + 0.4 * unit(k + 1)
        } else {
            31.1 + 1.8 * unit(k + 1)
        };
        let up = 0.32 * (3. * unit(k + 2)).floor();
        let colour = [WHITE_WOOD, WOOD, GILT, ALABASTER, RED, BLUE][(i % 6) as usize];
        if i % 3 == 0 {
            jar(s, colour, [x, z], y + up, 0.4 + 0.25 * unit(k + 3));
        } else {
            let (l, w) = (0.3 + 0.3 * unit(k + 4), 0.3 + 0.4 * unit(k + 5));
            s.placed(Vec2::new(x, z), TAU * unit(k + 6), |s| {
                s.block(colour, [0., 0., l, w], y + up, y + up + 0.3);
            });
        }
    }
}

/// The treasury: Anubis on his shrine in the doorway, the gold shrine of the jars with a goddess at
/// each side, black boxes and model boats.
fn treasure(s: &mut Site) {
    let y = DEEP_M;
    let (x, z) = (24.0, 6.6);
    s.block(GOLD, [x, z, 0.95, 0.55], y + 0.12, y + 0.62);
    s.block(GILT, [x, z, 1.02, 0.62], y + 0.62, y + 0.68);
    for side in [-0.3, 0.3] {
        s.rod(
            WOOD,
            Vec3::new(x - 1.0, y + 0.1, z + side),
            Vec3::new(x + 1.0, y + 0.1, z + side),
            0.03,
        );
    }
    // The jackal lies looking at whoever comes in.
    let at = |along: f32, up: f32, side: f32| Vec3::new(x + along, y + 0.68 + up, z + side);
    let body = [(-0.42, 0.1), (-0.3, 0.15), (0.1, 0.11), (0.25, 0.12)];
    lying(s, BLACK_WOOD, &body.map(|(a, r)| (at(a, 0.14, 0.), r)));
    s.rod(BLACK_WOOD, at(0.2, 0.16, 0.), at(0.3, 0.48, 0.), 0.07);
    s.rod(BLACK_WOOD, at(0.27, 0.5, 0.), at(0.52, 0.44, 0.), 0.05);
    for side in [-0.06, 0.06] {
        s.rod(BLACK_WOOD, at(0.15, 0.03, side), at(0.5, 0.03, side), 0.03);
        s.rod(GOLD, at(0.24, 0.52, side), at(0.22, 0.72, side), 0.03);
    }
    s.rod(BLACK_WOOD, at(-0.42, 0.05, 0.), at(-0.5, -0.35, 0.), 0.03);
    s.rod(GOLD, at(0.19, 0.3, 0.), at(0.26, 0.3, 0.), 0.085);

    let (x, z) = (21.95, 7.4);
    s.block(GILT, [x, z, 1.2, 1.5], y, y + 0.15);
    s.block(GOLD, [x, z, 0.9, 1.1], y + 0.15, y + 1.5);
    for (dx, dz) in [(-0.5, -0.65), (-0.5, 0.65), (0.5, -0.65), (0.5, 0.65)] {
        s.block(GOLD, [x + dx, z + dz, 0.12, 0.12], y + 0.15, y + 1.55);
    }
    s.taper(GILT, [x, z, 1.12, 1.42], y + 1.55, y + 1.72, [1.26, 1.56]);
    for i in 0..9 {
        for side in [-0.6, 0.6] {
            let at = [x + side, z - 0.72 + 0.18 * i as f32, 0.05, 0.11];
            s.block(BLUE, at, y + 1.72, y + 1.9);
        }
    }
    // The goddesses, their arms held out over him.
    for (dx, dz) in [(0.68, 0.), (0., 0.9), (0., -0.9)] {
        let c = [x + dx, z + dz];
        s.roundel(
            GOLD,
            c,
            &[
                (0.1, y + 0.15),
                (0.09, y + 0.5),
                (0.13, y + 0.75),
                (0.09, y + 0.92),
                (0.13, y + 1.1),
                (0.05, y + 1.16),
                (0.09, y + 1.24),
                (0.09, y + 1.36),
                (0., y + 1.4),
            ],
        );
        let along = if dz == 0. { Vec3::Z } else { Vec3::X };
        let chest = Vec3::new(c[0], y + 1.08, c[1]);
        for side in [-1., 1.] {
            s.rod(
                GOLD,
                chest,
                chest + along * side * 0.36 - Vec3::Y * 0.12,
                0.03,
            );
        }
    }
    for i in 0..5 {
        let at = [22.0 + 0.62 * i as f32, 9.3, 0.45, 0.5];
        s.block(BLACK_WOOD, at, y, y + 0.7);
        s.block(GILT, [at[0], at[1], 0.47, 0.06], y, y + 0.72);
    }
    for i in 0..4 {
        boat(s, Vec3::new(22.2 + 0.7 * i as f32, y + 0.35, 5.25));
    }
    s.block(WHITE_WOOD, [23.2, 5.25, 3.0, 0.4], y, y + 0.32);
}

/// A model boat, half a metre long.
fn boat(s: &mut Site, at: Vec3) {
    let p = |x: f32, up: f32| at + Vec3::new(x, up, 0.);
    let hull = [
        (-0.3, 0.16, 0.02),
        (-0.2, 0.05, 0.06),
        (0., 0.03, 0.08),
        (0.2, 0.05, 0.06),
        (0.3, 0.16, 0.02),
    ];
    lying(s, RED, &hull.map(|(x, up, r)| (p(x, up), r)));
    s.rod(WOOD, p(0., 0.1), p(0., 0.5), 0.012);
    s.block(
        WHITE_WOOD,
        [at.x, at.z, 0.12, 0.08],
        at.y + 0.08,
        at.y + 0.18,
    );
}

/// Today's floor of boards, and the rail before the painted room.
fn boards(s: &mut Site) {
    let a = antechamber();
    let plan = [0.5 * (a.lo.x + a.hi.x), 0.6, 3.0, 6.6];
    s.block(BOARDS, plan, ANTE_M, ANTE_M + 0.08);
    let z = 4.6;
    for x in [26.7, 27.9, 29.2] {
        s.rod(
            STEEL,
            Vec3::new(x, ANTE_M, z),
            Vec3::new(x, ANTE_M + 0.95, z),
            0.025,
        );
    }
    s.rod(
        STEEL,
        Vec3::new(26.7, ANTE_M + 0.95, z),
        Vec3::new(29.2, ANTE_M + 0.95, z),
        0.025,
    );
}

/// The king under white linen, his head and feet bare, in the case where he has lain since 2007.
fn king(s: &mut Site) {
    // By the south wall, clear of the robbers' hole.
    let (x, z) = (27.3, -3.1);
    let y = ANTE_M + 0.08;
    s.block(STEEL, [x, z, 2.1, 0.9], y, y + 0.7);
    let at = |along: f32, up: f32| Vec3::new(x + along, y + 0.7 + up, z);
    // His head lies to the west.
    let linen = [
        (-0.62, 0.1),
        (-0.3, 0.12),
        (0.1, 0.16),
        (0.42, 0.2),
        (0.56, 0.1),
    ];
    lying(s, WHITE_WOOD, &linen.map(|(a, r)| (at(a, 0.8 * r), r)));
    let head = [(0.56, 0.05), (0.62, 0.09), (0.74, 0.1), (0.82, 0.05)];
    lying(s, BLACK_WOOD, &head.map(|(a, r)| (at(a, 0.09), r)));
    let feet = [(-0.8, 0.05), (-0.62, 0.07)];
    lying(s, BLACK_WOOD, &feet.map(|(a, r)| (at(a, 0.07), r)));
    for (dx, dz) in [(-1.03, -0.43), (1.03, -0.43), (-1.03, 0.43), (1.03, 0.43)] {
        s.rod(
            STEEL,
            Vec3::new(x + dx, y + 0.7, z + dz),
            Vec3::new(x + dx, y + 1.25, z + dz),
            0.015,
        );
    }
    s.block(STEEL, [x, z, 2.1, 0.9], y + 1.25, y + 1.3);
}

fn lamps(s: &mut Site, age: Age) {
    let light = if age == Age::Full { OIL } else { ELECTRIC };
    let [_, annexe] = annexe();
    let [_, treasury] = treasury();
    let places = [
        (steps(), [12.4, 1.6, 0.], 3.2),
        (steps(), [15.6, 1.6, 0.], 3.2),
        (corridor(), [19.2, 1.5, 0.55], 3.2),
        (corridor(), [23.0, 1.5, 0.55], 3.2),
        (antechamber(), [27.6, 1.9, -2.2], 3.6),
        (antechamber(), [27.6, 1.9, 1.6], 3.6),
        (annexe, [31.7, 1.7, -1.4], 3.0),
        (chamber(), [27.4, 2.4, 6.4], 4.2),
        (chamber(), [31.3, 2.4, 6.4], 4.2),
        (chamber(), [29.3, 2.7, 8.5], 4.2),
        (treasury, [23.6, 1.7, 8.2], 3.4),
    ];
    for (hall, at, reach) in places {
        // The two rooms with several lamps have dimmer ones.
        let bright = if reach > 3.5 { 0.85 } else { 1.2 };
        lamp(s, &hall, light * bright, at, reach);
    }
}

#[cfg(test)]
#[path = "tutankhamun_tests.rs"]
mod tests;
