//! Manhattan's LinkNYC kiosks ([`timefly_core::settlement::city::link_kiosks`] has where): slabs
//! by the kerb with a screen on each side, and the 5G towers.
//!
//! [`place`] moves each to the kerb nearest to where the city has it, and along that kerb until it
//! is out of everything's way. They go up before the mailboxes and bins, which keep clear of them.
//!
//! In a kiosk's own frame +x is the way in from the kerb, toward the walls: its tablet is at that
//! end, and its screens face along the street, to +z and -z. The scene draws the screens
//! ([`LinkKiosk::screens`]), whose pictures change.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy_math::{DVec2, Quat, Vec2, Vec3};
use timefly_core::settlement::city::link_kiosks::LinkMake;
use timefly_geom::{Builder, lettering};

use super::street_bins::{Around, Site};
use super::{CYCLE_TRACK_M, Ground, Piece, turn, yaw};

/// The slab: 35 in from the kerb inward, 11 in thick, 9 ft 6 in tall (New York City Street Design
/// Manual, "LinkNYC Kiosk").
const LONG_M: f32 = 0.889;
const THICK_M: f32 = 0.279;
const TALL_M: f32 = 2.896;
/// The tower: 32 ft tall on a foot 34 in long and 28 in wide, or 18.76 by 18 in without screens;
/// its mast 18 in across, its shroud 34 in (the same, "Link5G").
const TOWER_TALL_M: f32 = 9.754;
const FOOT_M: [f32; 2] = [0.864, 0.711];
const BARE_FOOT_M: [f32; 2] = [0.477, 0.457];
const FOOT_TALL_M: f32 = 2.75;
const MAST_M: f32 = 0.457;
const SHROUD_M: f32 = 0.864;
const SHROUD_FROM_M: f32 = 6.4;
/// A screen of 55 in, upright: its width and height, and the height of its middle.
pub const SCREEN_M: [f32; 2] = [0.685, 1.218];
const SCREEN_UP_M: f32 = 1.98;
/// The black glass round a screen stands this far (m) off its slab, and the picture off that.
const GLASS_M: f32 = 0.012;
const PICTURE_M: f32 = 0.004;

/// The least gap (m) between the kerb and a kiosk: 18 in (the same manual).
const KERB_GAP_M: f64 = 0.457;
/// The pavement (m) it needs from the kerb on, so that people get by.
const PAVEMENT_M: f64 = 2.4;
/// How far (m) from where the city has it a kerb may be, and how far along that kerb it may go.
const REACH_M: f64 = 14.0;
const ALONG_M: f64 = 18.0;
const STEP_M: f64 = 1.5;
/// What a spot without a mapped pavement counts for, as so many metres farther off.
const UNPAVED_M: f64 = 10.0;

/// A kiosk with its foot at `at`, its tablet toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LinkKiosk {
    pub at: Vec3,
    pub facing: f32,
    pub make: LinkMake,
}

/// One of a kiosk's screens: the middle of its picture and which way it looks (yaw of +z).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Screen {
    pub at: Vec3,
    pub facing: f32,
}

/// The ground a kiosk of `make` takes: its length from the kerb inward and its width (m).
fn foot_m(make: LinkMake) -> [f32; 2] {
    match make {
        LinkMake::Kiosk => [LONG_M, THICK_M],
        LinkMake::Tower => FOOT_M,
        LinkMake::BareTower => BARE_FOOT_M,
    }
}

impl LinkKiosk {
    /// The two ends of the line down its middle, from the kerb inward, and how far from that line
    /// it reaches (m).
    pub(super) fn line(&self) -> ([Vec3; 2], f32) {
        let [long, wide] = foot_m(self.make);
        let half = turn(self.facing) * Vec3::X * (long - wide) * 0.5;
        ([self.at - half, self.at + half], wide * 0.5)
    }

    /// Its screens, one up and one down the street.
    pub fn screens(&self) -> Option<[Screen; 2]> {
        if self.make == LinkMake::BareTower {
            return None;
        }
        let out = foot_m(self.make)[1] * 0.5 + GLASS_M + PICTURE_M;
        Some([0.0, PI].map(|side| {
            let facing = self.facing + side;
            let off = turn(facing) * Vec3::Z * out;
            Screen {
                at: self.at + off + Vec3::Y * SCREEN_UP_M,
                facing,
            }
        }))
    }
}

/// A place by the kerb of a street: a point on the kerb, the way in from it, and how far (m) off
/// what is wanted it is.
struct Spot {
    kerb: DVec2,
    inward: DVec2,
    off: f64,
}

/// The places along the kerbs of `streets` (each its line's ends and half its width) round `p`, on
/// the side of each that `p` is on.
fn spots(p: DVec2, streets: impl Iterator<Item = (DVec2, DVec2, f64)>) -> Vec<Spot> {
    let mut found = Vec::new();
    for (a, b, half) in streets {
        let Some(dir) = (b - a).try_normalize() else {
            continue;
        };
        let long = a.distance(b);
        let t = (p - a).dot(dir).clamp(0.0, long);
        let away = p - (a + dir * t);
        let side = if away.dot(dir.perp()) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let inward = dir.perp() * side;
        let gap = (away.length() - half).abs();
        if gap > REACH_M {
            continue;
        }
        let steps = (ALONG_M / STEP_M) as i32;
        for k in -steps..=steps {
            let slid = f64::from(k) * STEP_M;
            if (0.0..=long).contains(&(t + slid)) {
                found.push(Spot {
                    kerb: a + dir * (t + slid) + inward * half,
                    inward,
                    off: gap + slid.abs(),
                });
            }
        }
    }
    found
}

/// The foot of a kiosk of `make` at `spot`, if it may stand there, and whether that is a pavement.
fn stand<G: Ground>(
    site: &Site<G>,
    spot: &Spot,
    make: LinkMake,
    clear: &dyn Fn(DVec2, DVec2) -> bool,
) -> Option<(LinkKiosk, bool)> {
    let half = f64::from(foot_m(make)[0]) * 0.5;
    let mut kerb = spot.kerb;
    if site.around.on_track(kerb + spot.inward * KERB_GAP_M) {
        kerb += spot.inward * CYCLE_TRACK_M;
    }
    let p = kerb + spot.inward * (KERB_GAP_M + half);
    let ends = [-half, 0.0, half].map(|out| p + spot.inward * out);
    let free = |q: DVec2| !site.around.on_track(q) && site.around.free(q) && (site.clear)(q);
    if !ends.into_iter().all(free) || !clear(p, spot.inward) {
        return None;
    }
    let (top, paved) = match site.around.pavement(p) {
        // Its sidewalk is mapped as a path of its own, or not at all.
        None => (site.ground.ground(p), false),
        Some(top) => {
            site.around.pavement(kerb + spot.inward * PAVEMENT_M)?;
            (top, true)
        }
    };
    let kiosk = LinkKiosk {
        at: Vec3::new(p.x as f32, top, p.y as f32),
        facing: yaw(spot.inward),
        make,
    };
    Some((kiosk, paved))
}

/// Puts up a kiosk of `make` near `p`, where the city has one: at the nearest spot along a kerb
/// where it stands in nobody's way. `clear` tells whether a kiosk with its middle at a point,
/// lying along a direction, is off the stairs.
pub(super) fn place<G: Ground>(
    site: &Site<G>,
    (p, make): (DVec2, LinkMake),
    streets: impl Iterator<Item = (DVec2, DVec2, f64)>,
    clear: &dyn Fn(DVec2, DVec2) -> bool,
) -> Option<LinkKiosk> {
    let mut spots = spots(p, streets);
    spots.sort_by(|a, b| a.off.total_cmp(&b.off));
    let mut unpaved: Option<(f64, LinkKiosk)> = None;
    for spot in &spots {
        if unpaved.is_some_and(|(off, _)| spot.off > off + UNPAVED_M) {
            break;
        }
        match stand(site, spot, make, clear) {
            Some((kiosk, true)) => return Some(kiosk),
            Some((kiosk, false)) if unpaved.is_none() => unpaved = Some((spot.off, kiosk)),
            _ => {}
        }
    }
    unpaved.map(|(_, kiosk)| kiosk)
}

/// How far (m) from a street's middle [`place`] looks for it.
pub(super) const STREETS_M: f64 = REACH_M;

/// Half the ground (m) a kiosk of `make` needs clear of a stair, along it and across.
pub(super) fn room_m(make: LinkMake) -> DVec2 {
    const PAST_M: f64 = 0.7;
    let [long, wide] = foot_m(make).map(|m| f64::from(m) * 0.5 + PAST_M);
    DVec2::new(long, wide)
}

impl Around {
    /// Whether a post could stand at `p` as far as these pieces go: for the tests here.
    #[cfg(test)]
    fn open(&self, p: DVec2) -> bool {
        self.free(p) && !self.on_track(p)
    }
}

const STEEL: [u8; 3] = [176, 181, 185];
const SHELL: [u8; 3] = [146, 152, 157];
const GLASS: [u8; 3] = [16, 18, 22];
const LINK_BLUE: [u8; 3] = [48, 110, 214];
const TABLET: [u8; 3] = [150, 190, 226];
const KEYS: [u8; 3] = [206, 210, 212];
const HELP_RED: [u8; 3] = [206, 32, 38];
const LETTERS: [u8; 3] = [232, 236, 240];
const SHROUD: [u8; 3] = [198, 210, 220];
/// What a tower and a slab are both lettered with.
const NAME: &str = "LINKNYC";

/// One of each make.
pub fn one_of_each() -> Vec<Piece> {
    LinkMake::ALL
        .map(|make| {
            Piece::LinkKiosk(LinkKiosk {
                at: Vec3::ZERO,
                facing: 0.0,
                make,
            })
        })
        .to_vec()
}

type Out = HashMap<[u8; 3], Builder>;

fn block(out: &mut Out, colour: [u8; 3], [x, y, z]: [[f32; 2]; 3]) {
    let (low, high) = (Vec3::new(x[0], y[0], z[0]), Vec3::new(x[1], y[1], z[1]));
    let b = out.entry(colour).or_default();
    b.cuboid((low + high) * 0.5, high - low, Quat::IDENTITY);
}

/// Adds `kiosk` at `at` to `out`.
pub(super) fn kiosk_model(out: &mut Out, kiosk: &LinkKiosk, at: Vec3) {
    let mut own = Out::new();
    match kiosk.make {
        LinkMake::Kiosk => slab(&mut own),
        LinkMake::Tower | LinkMake::BareTower => tower(&mut own, kiosk.make),
    }
    let turned = turn(kiosk.facing);
    for (colour, part) in own {
        let into = out.entry(colour).or_default();
        into.append_with(&part, |p| at + turned * p);
    }
}

fn slab(out: &mut Out) {
    let (x, z) = (LONG_M * 0.5, THICK_M * 0.5);
    // The foot goes into the ground, for a pavement that slopes.
    block(out, SHELL, [[-x, x], [-0.15, 0.22], [-z, z]]);
    // Its two ends are bright metal and stand a little proud of the sides between them.
    let waist = z - 0.012;
    block(
        out,
        SHELL,
        [
            [-x + 0.05, x - 0.05],
            [0.22, TALL_M - 0.02],
            [-waist, waist],
        ],
    );
    for side in [-1.0f32, 1.0] {
        let edge = [side * x, side * (x - 0.05)];
        let edge = [edge[0].min(edge[1]), edge[0].max(edge[1])];
        block(out, STEEL, [edge, [0.22, TALL_M], [-z, z]]);
    }
    block(
        out,
        STEEL,
        [[-x + 0.05, x - 0.05], [TALL_M - 0.05, TALL_M], [-z, z]],
    );
    sides(out, x - 0.05, z);
    controls(out, x);
}

/// The black glass on both sides of a foot `2 * x` m long and `2 * z` m wide, with the name under
/// the screen's place and a line of blue light.
fn sides(out: &mut Out, x: f32, z: f32) {
    const LETTER_M: f32 = 0.075;
    let long = lettering::length(NAME) * LETTER_M;
    for side in [0.0, PI] {
        let spin = Quat::from_rotation_y(side);
        let mut own = Out::new();
        block(
            &mut own,
            GLASS,
            [[-x, x], [0.30, FOOT_TALL_M], [z - 0.02, z + GLASS_M]],
        );
        let front = z + GLASS_M;
        block(
            &mut own,
            LINK_BLUE,
            [[-x, x], [0.30, 0.34], [front - 0.01, front + 0.003]],
        );
        let letters = own.entry(LETTERS).or_default();
        for corners in lettering::pieces(NAME) {
            let at = |p: Vec2| Vec3::new(p.x * LETTER_M - long * 0.5, 1.12 + p.y * LETTER_M, front);
            let corners = corners.map(|p| at(p) + Vec3::Z * 0.002);
            letters.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
        for (colour, part) in own {
            let into = out.entry(colour).or_default();
            into.append_with(&part, |p| spin * p);
        }
    }
}

/// The tablet, the keypad with its red button for 911, and the speaker, on the end at `x`.
fn controls(out: &mut Out, x: f32) {
    let on = |off: f32| [x - 0.01, x + off];
    block(out, GLASS, [on(0.006), [0.78, 1.52], [-0.105, 0.105]]);
    block(out, TABLET, [on(0.010), [1.20, 1.46], [-0.085, 0.085]]);
    for (row, y) in [1.10, 1.06, 1.02, 0.98].into_iter().enumerate() {
        for (column, z) in [-0.04, 0.0, 0.04].into_iter().enumerate() {
            // Every other key is left out of the last row, as a telephone's look.
            if row == 3 && column != 1 {
                continue;
            }
            let key = [[y - 0.013, y + 0.013], [z - 0.014, z + 0.014]];
            block(out, KEYS, [on(0.012), key[0], key[1]]);
        }
    }
    block(out, HELP_RED, [on(0.016), [0.87, 0.92], [-0.03, 0.03]]);
}

fn tower(out: &mut Out, make: LinkMake) {
    let [x, z] = foot_m(make).map(|m| m * 0.5);
    block(out, SHELL, [[-x, x], [-0.15, FOOT_TALL_M], [-z, z]]);
    block(
        out,
        STEEL,
        [[-x, x], [FOOT_TALL_M, FOOT_TALL_M + 0.05], [-z, z]],
    );
    if make == LinkMake::Tower {
        sides(out, x - 0.04, z);
        controls(out, x);
    }
    drum(out, STEEL, [FOOT_TALL_M, SHROUD_FROM_M], MAST_M * 0.5);
    // Three sections of pale shroud over the antennas, a dark seam between them.
    drum(
        out,
        GLASS,
        [SHROUD_FROM_M, TOWER_TALL_M - 0.02],
        SHROUD_M * 0.47,
    );
    let tall = (TOWER_TALL_M - SHROUD_FROM_M) / 3.0;
    for k in 0..3 {
        let from = SHROUD_FROM_M + tall * k as f32;
        drum(out, SHROUD, [from, from + tall - 0.03], SHROUD_M * 0.5);
    }
}

/// An upright drum from `y[0]` to `y[1]`, closed at both ends.
fn drum(out: &mut Out, colour: [u8; 3], y: [f32; 2], radius: f32) {
    const SIDES: usize = 16;
    let at = |i: usize, y: f32| {
        let a = FRAC_PI_2 * 4.0 * i as f32 / SIDES as f32;
        Vec3::new(radius * a.cos(), y, -radius * a.sin())
    };
    let b = out.entry(colour).or_default();
    let ring: Vec<Vec3> = y
        .into_iter()
        .flat_map(|y| (0..SIDES).map(move |i| at(i, y)))
        .collect();
    let mut faces = Vec::new();
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        faces.extend([[i, j, j + SIDES], [i, j + SIDES, i + SIDES]]);
        if i > 0 && j > 0 {
            faces.extend([[SIDES, i + SIDES, j + SIDES], [0, j, i]]);
        }
    }
    b.add(&ring, &faces);
}

#[cfg(test)]
mod tests {
    use super::super::street_bins::tests::{Flat, arms_at, on_site};
    use super::super::{Cycle, KERB_M, model};
    use super::*;
    use timefly_core::settlement::city::mailboxes::{MailPaint, MailboxDesign};

    const EAST_WEST: (DVec2, DVec2, f64) = (DVec2::new(5.0, 0.0), DVec2::new(60.0, 0.0), 5.0);

    fn placed(street: Vec<Piece>, p: DVec2, off_stairs: bool) -> Option<LinkKiosk> {
        on_site(street, &|_| true, |site: &Site<Flat>| {
            let streets = [EAST_WEST].into_iter();
            place(site, (p, LinkMake::Kiosk), streets, &|q, _| {
                off_stairs || q.x > 36.0
            })
        })
    }

    fn mailbox(x: f32, z: f32) -> Piece {
        Piece::Mailbox(super::super::mailboxes::Mailbox {
            at: Vec3::new(x, 0.0, z),
            facing: 0.0,
            design: MailboxDesign::Barrel,
            paint: MailPaint::Blue,
        })
    }

    #[test]
    fn a_kiosk_stands_in_from_the_nearest_kerb_across_the_way_people_walk() {
        let street = || arms_at(DVec2::ZERO, 4.0, Cycle::None);
        // The city has it 3 m from the kerb here.
        let kiosk = placed(street(), DVec2::new(30.0, 8.0), true).expect("a kiosk");
        let from_kerb = f64::from(kiosk.at.z) - 5.0;
        assert!((from_kerb - (KERB_GAP_M + f64::from(LONG_M) / 2.0)).abs() < 1e-3);
        assert!((kiosk.at.x - 30.0).abs() < 1e-3);
        // The road is 2 cm over the ground, and the kerb stands on it.
        let top = 0.02 + KERB_M as f32;
        assert!((kiosk.at.y - top).abs() < 1e-3, "{}", kiosk.at.y);
        // Its tablet is on the walls' side, its screens look along the street.
        assert!((turn(kiosk.facing) * Vec3::X).z > 0.99);
        for screen in kiosk.screens().unwrap() {
            assert!((turn(screen.facing) * Vec3::Z).x.abs() > 0.99);
        }
        // On the other side when the city has it there.
        let kiosk = placed(street(), DVec2::new(30.0, -8.0), true).expect("a kiosk");
        assert!(kiosk.at.z < -5.0 && (turn(kiosk.facing) * Vec3::X).z < -0.99);
    }

    #[test]
    fn it_moves_along_out_of_the_way_or_is_left_out() {
        let street = || arms_at(DVec2::ZERO, 4.0, Cycle::None);
        let p = DVec2::new(30.0, 6.0);
        let mut busy = street();
        busy.push(mailbox(30.0, 5.6));
        let kiosk = placed(busy, p, true).expect("a kiosk");
        let moved = (kiosk.at.x - 30.0).abs();
        assert!((0.9..=3.1).contains(&moved), "{moved}");
        // A stair takes the pavement as far as x = 36.
        let kiosk = placed(street(), p, false).expect("a kiosk");
        assert!((36.0..38.0).contains(&kiosk.at.x), "{}", kiosk.at.x);
        // No room for people to get by, and no street near.
        assert_eq!(
            placed(arms_at(DVec2::ZERO, 1.8, Cycle::None), p, true),
            None
        );
        assert_eq!(placed(street(), DVec2::new(30.0, 40.0), true), None);
    }

    #[test]
    fn it_stands_beyond_a_cycle_track() {
        let street = arms_at(DVec2::ZERO, 5.0, Cycle::Track);
        let kiosk = placed(street, DVec2::new(30.0, 6.0), true).expect("a kiosk");
        assert!(f64::from(kiosk.at.z) > 5.0 + CYCLE_TRACK_M);
    }

    #[test]
    fn what_goes_up_later_keeps_clear_of_it() {
        let kiosk = LinkKiosk {
            at: Vec3::new(30.0, 0.0, 6.0),
            facing: -FRAC_PI_2,
            make: LinkMake::Kiosk,
        };
        let open = |p: DVec2| {
            on_site(vec![Piece::LinkKiosk(kiosk)], &|_| true, |site| {
                site.around.open(p)
            })
        };
        assert!(!open(DVec2::new(30.0, 6.4)) && !open(DVec2::new(30.4, 6.0)));
        assert!(open(DVec2::new(30.0, 7.2)) && open(DVec2::new(31.0, 6.0)));
    }

    #[test]
    fn each_make_is_as_big_as_the_manual_has_it_and_its_screens_show() {
        for piece in one_of_each() {
            let Piece::LinkKiosk(kiosk) = &piece else {
                panic!("not a kiosk");
            };
            let model = model(std::slice::from_ref(&piece), DVec2::ZERO);
            let points = || model.values().flat_map(|b| b.positions());
            let high = points().map(|p| p.y).fold(f32::MIN, f32::max);
            let wide = points().map(|p| p.z).fold(f32::MIN, f32::max);
            let tall = if kiosk.make == LinkMake::Kiosk {
                TALL_M
            } else {
                TOWER_TALL_M
            };
            assert!((high - tall).abs() < 0.05, "{high}");
            assert_eq!(kiosk.screens().is_none(), kiosk.make == LinkMake::BareTower);
            for screen in kiosk.screens().into_iter().flatten() {
                assert!(screen.at.y + SCREEN_M[1] * 0.5 < FOOT_TALL_M);
                // Nothing on the foot stands before a picture.
                let glass = foot_m(kiosk.make)[1] * 0.5 + GLASS_M;
                assert!((screen.at.z.abs() - glass - PICTURE_M).abs() < 1e-4);
            }
            assert!(wide <= SHROUD_M * 0.5 + 0.02, "{wide}");
        }
        assert!(NAME.chars().all(|c| lettering::strokes(c).is_some()));
    }

    #[test]
    fn its_faces_look_outward() {
        for piece in one_of_each() {
            for (colour, builder) in model(&[piece], DVec2::ZERO) {
                if colour == LETTERS {
                    continue;
                }
                let inside: f32 = builder
                    .faces()
                    .map(|[a, b, c]| a.dot(b.cross(c)) / 6.0)
                    .sum();
                assert!(inside > 0.0, "{colour:?} is inside out");
            }
        }
    }
}
