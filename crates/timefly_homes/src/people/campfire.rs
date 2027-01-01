//! Those round the fire in the middle of a foragers' camp: who has come to it, how each of them is
//! seated, and the fire itself. Everything follows from the camp's seed, place and year, and from
//! the height of the ground about it, so the fly finds a camp as it left it.

use std::f32::consts::TAU;

use bevy_math::{Isometry3d, Quat, Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use timefly_core::culture::hominins::Hominin;
use timefly_core::deep_time::YearCe;
use timefly_people::shape::{ball, cord};
use timefly_people::{Folk, Glasses, Layers, Look, Rgb, Surface, mix};

use super::babies;
use super::dress::{dress, folk};
use super::furs;
use super::household::srgb;
use super::pose::{Person, Scene, Shape, Who};
use super::{Doing, To};
pub use crate::parts::flicker;
use crate::parts::mesh;
pub(crate) use crate::parts::{FOLLOWS, tongue};
use crate::patch::{Patch, Solid, turned};
use crate::style::{Dice, Place, Style, Warmth, style};

/// How far (m) from the middle of the fire someone sits, and stands.
const SEATED_M: f32 = 1.26;
const STANDS_M: f32 = 1.5;
/// How many there is room for round it, side by side.
const ROUND: usize = 7;
/// The most who are there at once: one place is left open.
const MOST: usize = 6;
/// From when on hearths are laid with a ring of stones.
const RINGED_FROM: YearCe = YearCe(-60_000.0);

/// The fire of a camp, in axes along the region's whose origin is on the ground in its middle.
pub struct Campfire {
    /// Which hominin lineage is gathered round this fire.
    pub kind: Hominin,
    /// The stones, the ash and the logs, in the paint that people are drawn in.
    pub hearth: Mesh,
    /// Each tongue of its flames, about its own foot.
    pub flames: Vec<(Vec3, Mesh)>,
    /// Its light on the ground in the dark, to add to what is there.
    pub shine: Mesh,
    pub people: Vec<(Person, Shape)>,
    /// What the fly can't pass of the fire.
    pub solid: Solid,
}

/// Whether the camps there have a fire outdoors: they are gone from everywhere once their people
/// no longer dress in hides.
pub fn burns(place: &Place) -> bool {
    place.kit == "camps" && place.year < furs::CLOTH_FROM
}

/// How many times its usual light a fire gives `t` seconds in: it brightens as its middle tongue
/// leaps up, half as much.
pub fn glow(t: f32) -> f32 {
    1.0 + FOLLOWS * (flicker(0, t).y - 1.0)
}

/// The fire of the camp of `seed` with so many `shelters` at `place`. `ground` is how high (m) the
/// ground is somewhere across from the middle of the camp, over the ground there.
pub fn campfire(
    place: &Place,
    seed: u32,
    shelters: usize,
    ground: &dyn Fn(Vec2) -> f32,
) -> Campfire {
    let style = style(place, seed);
    let mut dice = Dice::new(seed ^ 0x0f1e_ca3b);
    let across = dice.between(0.34, 0.46);
    let hearth = hearth(&style, across, ground, &mut dice);
    let flames = flames(across, &mut dice);
    let people = round(&style, shelters, ground, &mut dice);
    Campfire {
        kind: style.hominin,
        hearth,
        flames,
        shine: shine(ground),
        people,
        solid: Solid::between(
            Vec3::new(-across, -0.1, -across),
            Vec3::new(across, 0.45, across),
        ),
    }
}

/// Someone's place by the fire.
#[derive(Clone, Copy)]
struct Seat {
    at: Isometry3d,
    /// How far (m) the fire is, and how much higher or lower the ground there is.
    far: f32,
    lift: f32,
    doing: Doing,
    stands: bool,
}

/// How likely someone is to be doing what.
fn doings(style: &Style) -> [(Doing, f32); 5] {
    let warm = match style.warmth {
        Warmth::Bitter => 3.0,
        Warmth::Cold => 2.4,
        Warmth::Mild => 1.2,
        Warmth::Hot => 0.3,
    };
    let sews = if furs::sewn(style) { 0.7 } else { 0.0 };
    [
        (Doing::Warm, warm),
        (Doing::Talk, 1.7),
        (Doing::Roast, 1.4),
        (Doing::Knap, 0.9),
        (Doing::Mend, sews),
    ]
}

/// One of `from` by its weight.
fn weighed(from: &[(Doing, f32)], dice: &mut Dice) -> Doing {
    let mut left = dice.roll() * from.iter().map(|d| d.1).sum::<f32>();
    let pick = from.iter().find(|d| {
        left -= d.1;
        left < 0.0
    });
    pick.map_or(Doing::Talk, |d| d.0)
}

/// Those who are there.
fn round(
    style: &Style,
    shelters: usize,
    ground: &dyn Fn(Vec2) -> f32,
    dice: &mut Dice,
) -> Vec<(Person, Shape)> {
    let count = (2.0 + dice.between(0.4, 1.3) * shelters as f32) as usize;
    let turn = TAU * dice.roll();
    // The places taken, in no order.
    let mut places: Vec<(f32, usize)> = (0..ROUND).map(|k| (dice.roll(), k)).collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut seats: Vec<Seat> = Vec::new();
    for (_, k) in places.into_iter().take(count.clamp(2, MOST)) {
        let left: Vec<(Doing, f32)> = doings(style)
            .into_iter()
            // One of each trade is enough, and two at the meat.
            .filter(|(d, _)| {
                let most = match d {
                    Doing::Roast => 2,
                    Doing::Knap | Doing::Mend => 1,
                    _ => MOST,
                };
                seats.iter().filter(|s| s.doing == *d).count() < most
            })
            .collect();
        let doing = weighed(&left, dice);
        let stands = matches!(doing, Doing::Warm | Doing::Talk) && dice.chance(0.25);
        let far = if stands { STANDS_M } else { SEATED_M } + dice.between(0.0, 0.12);
        let way =
            Vec2::from_angle(turn + (k as f32 + dice.between(-0.06, 0.06)) * TAU / ROUND as f32);
        let foot = way * far;
        let lift = ground(foot);
        // Their x axis to the fire.
        let face = Quat::from_rotation_y(foot.y.atan2(-foot.x));
        seats.push(Seat {
            at: Isometry3d::new(Vec3::new(foot.x, lift, foot.y), face),
            far,
            lift,
            doing,
            stands,
        });
    }
    let folk = folk(style).kin(dice.roll());
    let one = |k: usize| seated(style, folk, &seats, k, dice);
    (0..seats.len()).map(one).collect()
}

/// Whoever is in the `k`th of the `seats`.
fn seated(style: &Style, folk: Folk, seats: &[Seat], k: usize, dice: &mut Dice) -> (Person, Shape) {
    let seat = seats[k];
    let seed = u64::from((dice.roll() * 16_777_216.0) as u32);
    let idle = matches!(seat.doing, Doing::Warm | Doing::Talk);
    let look = if idle && dice.chance(0.35) {
        Look::child(seed, folk)
    } else {
        Look::new(seed, folk)
    };
    let look = Look {
        glasses: Glasses::None,
        ..look
    };
    let mut dress = dress(&look, style, dice);
    furs::wrap_up(&mut dress, style, dice);
    let fire = Vec3::new(seat.far, 0.42 - seat.lift, 0.0);
    let to = if seat.stands {
        To::Stove(fire)
    } else {
        To::Fire(fire.xy())
    };
    let mut who = Who { seed, look, dress };
    babies::give(&mut who, style, folk, (seat.doing, to));
    let scene = Scene {
        at: seat.at,
        to,
        doing: seat.doing,
        sees: (seat.doing == Doing::Talk)
            .then(|| listener(seats, k))
            .flatten(),
        chopsticks: false,
        news: None,
        book: None,
        pot: srgb(style.pot),
    };
    Person::new(&who, &scene)
}

/// The face of whom the one in the `k`th seat talks to, in their own axes: the one least far to
/// a side, but not straight through the flames if there is another.
fn listener(seats: &[Seat], k: usize) -> Option<Vec3> {
    let own = seats[k].at.inverse();
    let face = |s: &Seat| {
        let high = if s.stands { 1.5 } else { 0.72 };
        own * (s.at * (Vec3::Y * high))
    };
    let aside = |p: &Vec3| (p.z.atan2(p.x).abs() - 0.6).abs();
    let others = (0..seats.len()).filter(|n| *n != k);
    let faces = others.map(|n| face(&seats[n]));
    faces.min_by(|a, b| aside(a).total_cmp(&aside(b)))
}

const ASH: Rgb = [112, 106, 100];
const CHAR: Rgb = [48, 38, 32];
const BARK: Rgb = [104, 76, 52];
const STONE: Rgb = [138, 130, 120];

/// The bed of ash, the logs that lean together over it, and the stones round it.
fn hearth(style: &Style, across: f32, ground: &dyn Fn(Vec2) -> f32, dice: &mut Dice) -> Mesh {
    let mut l = Layers::default();
    let ash = l.on(Surface::Coils, ASH);
    ball(
        ash,
        Vec3::ZERO,
        Vec3::new(1.1 * across, 0.035, 1.1 * across),
        [4, 14],
    );
    const LOGS: usize = 6;
    for k in 0..LOGS {
        let way = Vec2::from_angle((k as f32 + dice.between(-0.2, 0.2)) / LOGS as f32 * TAU);
        let (out, thick) = (dice.between(0.8, 1.05) * across, dice.between(0.028, 0.042));
        let from = Vec3::new(way.x * out, 0.04, way.y * out);
        let to = Vec3::new(-way.x * 0.05, dice.between(0.2, 0.3), -way.y * 0.05);
        // Burnt where they meet.
        let burnt = from.lerp(to, 0.45);
        let bark = l.on(Surface::Strands, BARK);
        cord(bark, &[(from, thick), (burnt, thick * 0.95)], 7);
        let char = l.on(Surface::Strands, CHAR);
        cord(char, &[(burnt, thick * 0.95), (to, thick * 0.7)], 7);
    }
    let stones: usize = if style.year >= RINGED_FROM { 11 } else { 4 };
    for k in 0..stones {
        let way = Vec2::from_angle((k as f32 + dice.between(-0.15, 0.15)) / stones as f32 * TAU);
        let at = way * (across + dice.between(0.05, 0.1));
        let half = Vec3::new(
            dice.between(0.07, 0.1),
            dice.between(0.055, 0.085),
            dice.between(0.07, 0.1),
        );
        let grey = mix(STONE, CHAR, dice.between(0.0, 0.4));
        let foot = Vec3::new(at.x, ground(at) + 0.3 * half.y, at.y);
        ball(l.on(Surface::Skin, grey), foot, half, [5, 8]);
    }
    l.mesh()
}

/// The colours of a flame at its foot, half way up and at its tip, brighter than white paper.
fn flames(across: f32, dice: &mut Dice) -> Vec<(Vec3, Mesh)> {
    // The tall one in the middle, and those about it.
    let mut out = vec![(
        Vec3::Y * 0.06,
        tongue([0.32 * across, dice.between(0.6, 0.76)], Vec2::ZERO),
    )];
    const ABOUT: usize = 6;
    out.extend((0..ABOUT).map(|k| {
        let turn = (k as f32 + dice.between(-0.25, 0.25)) / ABOUT as f32 * TAU;
        let way = Vec2::from_angle(turn);
        let at = way * dice.between(0.28, 0.5) * across;
        let size = [dice.between(0.17, 0.25) * across, dice.between(0.24, 0.54)];
        // They draw together over the logs.
        let lean = -way * dice.between(0.0, 0.3);
        (Vec3::new(at.x, 0.05, at.y), tongue(size, lean))
    }));
    out
}

/// How far (m) the fire lights the ground.
const SHINE_M: f32 = 5.0;

/// The fire's light on the `ground`: strongest by the stones, and none at [`SHINE_M`].
fn shine(ground: &dyn Fn(Vec2) -> f32) -> Mesh {
    /// Over the ground (m): its grain is up to about this high.
    const OVER_M: f32 = 0.05;
    const RINGS: usize = 16;
    let ring = |k: usize| SHINE_M * (1.0 - k as f32 / RINGS as f32).powf(1.5);
    let profile: Vec<_> = (0..=RINGS).map(|k| [ring(k), 0.0]).collect();
    let mut patches: Vec<Patch> = Vec::new();
    turned(
        crate::patch::Surface::Plain,
        [1.0; 3],
        Vec3::ZERO,
        &profile,
        32,
        &mut patches,
    );
    let strong = |p: Vec3| {
        let off = p.xz().length();
        let ends = 1.0 - (off / SHINE_M).min(1.0).powi(2);
        [ends * ends / (1.0 + (off / 1.2).powi(2)); 3]
    };
    let lit = |p| crate::patch::steady(strong(p));
    let colours: Vec<_> = patches.iter().map(|p| p.at.map(lit)).collect();
    for patch in &mut patches {
        patch.at = patch.at.map(|p| p + Vec3::Y * (ground(p.xz()) + OVER_M));
    }
    mesh(patches.iter().zip(colours))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;
    use timefly_core::settlement::world_parts::WorldPart;
    use timefly_people::{Build, Hat};

    const KNEES_M: f32 = 0.45;

    pub fn place(year: f64, warmth: Warmth) -> Place<'static> {
        Place {
            kit: "camps",
            form: "hide_tent",
            part: WorldPart::FirstPeople,
            lat_lon: [50.0, 30.0],
            year: YearCe(year),
            warmth,
            flue: None,
        }
    }

    /// Camps of every size, in every climate, long ago and less long.
    pub fn camps() -> impl Iterator<Item = (Place<'static>, u32, usize)> {
        let years = [-298_000.0, -19_000.0, -8_000.0];
        (years
            .into_iter()
            .flat_map(|y| Warmth::ALL.map(|w| place(y, w))))
        .flat_map(|p| (0..12).map(move |k| (p, crate::facade::pcg(k), 1 + k as usize % 6)))
    }

    fn level(_: Vec2) -> f32 {
        0.0
    }

    #[test]
    fn some_sit_round_every_fire_and_leave_each_other_room() {
        for (place, seed, shelters) in camps() {
            let fire = campfire(&place, seed, shelters, &level);
            let who = &fire.people;
            assert!((2..=MOST).contains(&who.len()), "{}", who.len());
            for (k, (one, _)) in who.iter().enumerate() {
                let at = Vec3::from(one.at.translation);
                assert!((1.1..1.8).contains(&at.xz().length()), "{at}");
                // Before the fire, their knees out of it.
                let ahead = one.at.rotation * Vec3::X;
                assert!(ahead.dot(-at.normalize()) > 0.999, "{at} {ahead}");
                assert!(!fire.solid.touches(one.at * (Vec3::X * KNEES_M), 0.1));
                for (other, _) in &who[..k] {
                    let apart = at.distance(other.at.translation.into());
                    assert!(apart > 0.85, "{apart}");
                }
            }
            // The more shelters the fuller it is.
            assert!(shelters < 5 || who.len() > 3, "{shelters} {}", who.len());
        }
    }

    #[test]
    fn a_camp_is_as_it_was_when_the_fly_comes_back() {
        let place = place(-19_000.0, Warmth::Cold);
        let [a, b] = [0, 1].map(|_| campfire(&place, 77, 4, &level).people);
        let of = |all: &[(Person, Shape)]| -> Vec<_> {
            (all.iter().map(|(p, _)| (p.seed, p.doing, p.at.translation))).collect()
        };
        assert_eq!(of(&a), of(&b));
    }

    /// On a slope each is on their own piece of ground.
    #[test]
    fn they_sit_on_the_ground_there_is() {
        let slope = |p: Vec2| 0.12 * p.x - 0.05 * p.y;
        for (place, seed, shelters) in camps().step_by(5) {
            for (one, _) in campfire(&place, seed, shelters, &slope).people {
                let at = Vec3::from(one.at.translation);
                assert!((at.y - slope(at.xz())).abs() < 1e-5);
            }
        }
    }

    fn all(year: f64, warmth: Warmth) -> Vec<Person> {
        let of = |k| campfire(&place(year, warmth), crate::facade::pcg(k), 4, &level).people;
        (0..40).flat_map(of).map(|(one, _)| one).collect()
    }

    /// Hoods in the cold once they are sewn, and nothing on their heads in the heat.
    #[test]
    fn hoods_are_for_the_cold() {
        let hats = |year, warmth, hat: Hat| {
            let all = all(year, warmth);
            let with = all.iter().filter(|p| p.head.worn.hat == hat).count();
            with as f32 / all.len() as f32
        };
        assert_eq!(hats(-19_000.0, Warmth::Bitter, Hat::Parka), 1.0);
        assert_eq!(hats(-98_000.0, Warmth::Bitter, Hat::Parka), 0.0);
        assert_eq!(hats(-98_000.0, Warmth::Bitter, Hat::Pelt), 1.0);
        for year in [-298_000.0, -19_000.0] {
            assert_eq!(hats(year, Warmth::Hot, Hat::Bare), 1.0);
            assert_eq!(hats(year, Warmth::Mild, Hat::Bare), 1.0);
        }
    }

    /// Children are there, and leave the meat and the stones to the others.
    #[test]
    fn children_only_sit_by() {
        let mut children = 0;
        for (place, seed, shelters) in camps() {
            for (one, _) in campfire(&place, seed, shelters, &level).people {
                if one.head.look.build == Build::Child {
                    children += 1;
                    assert!(matches!(one.doing, Doing::Warm | Doing::Talk));
                }
            }
        }
        assert!(children > 10, "{children}");
    }

    /// The meat is over the fire, and no hand is in it.
    #[test]
    fn meat_is_roasted_over_the_fire_and_hands_are_not() {
        let mut meat = 0;
        for (place, seed, shelters) in camps() {
            let fire = campfire(&place, seed, shelters, &level);
            for (one, _) in &fire.people {
                for t in (0..60).map(|k| 0.4 * k as f32) {
                    for hand in one.hands(t).map(|h| one.at * h) {
                        assert!(hand.xz().length() > 0.5, "{:?} {hand}", one.doing);
                    }
                }
                if one.doing == Doing::Roast {
                    meat += 1;
                    let long = one.at.inverse() * Vec3::new(0.0, 0.42, 0.0);
                    let hand = one.hands(0.0)[1];
                    let end = one.at * one.held_at(0.0) * (Vec3::X * long.distance(hand));
                    assert!(end.xz().length() < 0.2 && end.y > 0.3, "{end}");
                }
            }
        }
        assert!(meat > 10, "{meat}");
    }

    #[test]
    fn flames_rise_from_the_logs() {
        let fire = campfire(&place(-8_000.0, Warmth::Mild), 5, 3, &level);
        assert!(fire.flames.len() > 3);
        for (foot, mesh) in &fire.flames {
            assert!(foot.xz().length() < 0.3 && foot.y > 0.0);
            let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let high = at.as_float3().unwrap().iter().map(|p| p[1]);
            assert!((0.2..0.8).contains(&high.fold(0.0, f32::max)));
        }
        let sizes = (0..600).map(|n| flicker(n % 6, 0.05 * n as f32));
        let (mut low, mut high) = (f32::MAX, 0.0_f32);
        for size in sizes {
            assert!((0.8..1.25).contains(&size.x), "{size}");
            (low, high) = (low.min(size.y), high.max(size.y));
        }
        assert!(low > 0.6 && high < 1.4 && high - low > 0.3, "{low} {high}");

        // It lights the ground about it, less and less, whichever way that slopes.
        let slope = |p: Vec2| 0.1 * p.x;
        let shine = campfire(&place(-8_000.0, Warmth::Mild), 5, 3, &slope).shine;
        let at = shine.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let Some(VertexAttributeValues::Float32x4(light)) = shine.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no colours")
        };
        for (p, c) in at.as_float3().unwrap().iter().zip(light) {
            let off = p[0].hypot(p[2]);
            assert!((0.02..0.08).contains(&(p[1] - 0.1 * p[0])), "{p:?}");
            assert!(c[0] <= 1.0 && (off < SHINE_M - 0.01 || c[0] < 1e-3));
            assert!(off > 1.0 || c[0] > 0.4);
        }

        // Its light keeps time with them, and never flashes.
        let glows: Vec<f32> = (0..1200).map(|n| glow(n as f32 / 60.0)).collect();
        let [dim, bright] = [f32::min, f32::max].map(|of| glows.iter().copied().fold(1.0, of));
        assert!((0.8..0.9).contains(&dim) && (1.1..1.2).contains(&bright));
        for (n, two) in glows.windows(2).enumerate() {
            let leaps = flicker(0, (n + 1) as f32 / 60.0).y > flicker(0, n as f32 / 60.0).y;
            assert_eq!(leaps, two[1] > two[0]);
            assert!((two[1] - two[0]).abs() < 0.05);
        }
    }

    #[test]
    fn regional_hominin_camps_match_lineages_and_skip_sewing() {
        let camp_at = |lat, lon, year, warmth| Place {
            kit: "camps",
            form: "hide_tent",
            part: WorldPart::FirstPeople,
            lat_lon: [lat, lon],
            year: YearCe(year),
            warmth,
            flue: None,
        };
        let eu_100 = camp_at(48.8, 2.3, -98_000.0, Warmth::Cold);
        for seed in 0..8 {
            let fire = campfire(&eu_100, seed, 3, &level);
            assert_eq!(fire.kind, Hominin::Neanderthal);
            assert!(!furs::sewn(&style(&eu_100, seed)));
            assert!(fire.people.iter().all(|(p, _)| p.doing != Doing::Mend));
        }
        let flores = camp_at(-8.53, 120.44, -98_000.0, Warmth::Hot);
        let flores_fire = campfire(&flores, 3, 2, &level);
        assert_eq!(flores_fire.kind, Hominin::Floresiensis);
        let adult_max = |camp: &Place| {
            (0..8)
                .flat_map(|s| campfire(camp, s, 3, &level).people)
                .filter(|(p, _)| p.head.look.build != timefly_people::Build::Child)
                .fold((0.0_f32, 0.0_f32), |(crown, head), (p, _)| {
                    (crown.max(p.crown().y), head.max(p.head.size))
                })
        };
        let (eu_crown, eu_head) = adult_max(&eu_100);
        let (fl_crown, fl_head) = adult_max(&flores);
        assert!(fl_crown < eu_crown - 0.15, "{fl_crown} vs {eu_crown}");
        assert!(fl_head < eu_head, "{fl_head} vs {eu_head}");
        let altai = camp_at(51.40, 84.68, -98_000.0, Warmth::Bitter);
        let kinds: std::collections::BTreeSet<Hominin> = (0..24)
            .map(|seed| campfire(&altai, seed, 3, &level).kind)
            .collect();
        assert_eq!(
            kinds,
            std::collections::BTreeSet::from([Hominin::Denisovan, Hominin::Neanderthal])
        );
        let java = camp_at(-7.44, 110.83, -998_000.0, Warmth::Hot);
        assert_eq!(campfire(&java, 5, 2, &level).kind, Hominin::Erectus);
        // Neanderthals keep unsewn hides even after 43 ka BCE.
        let eu_40 = camp_at(48.8, 2.3, -40_000.0, Warmth::Cold);
        let neand_style = (0..32)
            .map(|s| style(&eu_40, s))
            .find(|st| st.hominin == Hominin::Neanderthal)
            .expect("Neanderthal camp at 42 ka");
        assert!(!furs::sewn(&neand_style));
    }
}
