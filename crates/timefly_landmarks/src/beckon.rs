//! Where a purple eye hovers to beckon the fly into a building it may enter: over the roof from
//! afar, then before the nearest entrance, with an arrow bouncing beneath it. A mine has a black
//! spade instead, and its arrow bounces over it, pointing down. All are gone just before the
//! doors ([`super::doors`]) swing open. A mine with no way in has its spade too, over the middle of
//! its works and with no arrow, until the fly is there.

use crate::prelude::*;

use super::doors::{Door, Lamp, distance_to_rooms};
use super::models::{Collider, Model};

/// An entrance from outside: a doorway, or the open end of a hall that has no doors.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WayIn {
    /// Its middle (`x`, `z`), and the unit vector in through it.
    pub at: Vec2,
    pub inward: Vec2,
    /// Its foot and head (m).
    pub y: [f32; 2],
}

impl WayIn {
    fn middle(&self) -> Vec3 {
        Vec3::new(self.at.x, 0.5 * (self.y[0] + self.y[1]), self.at.y)
    }

    /// Where the eye hovers for it: out from under whatever stands over the way (a portico, an
    /// iwan) into the open, at the height of the doors' upper half; higher over a door sunk below
    /// the ground before it.
    fn hover(&self, solid: &[Collider]) -> Vec3 {
        let y = (self.y[0] + 0.7 * (self.y[1] - self.y[0])).min(self.y[0] + 12.0);
        let out = |m: f32| {
            let p = self.at - self.inward * m;
            Vec3::new(p.x, y, p.y)
        };
        let clear = (2..=MOST_OUT_M as usize)
            .map(|m| m as f32)
            .find(|&m| {
                let open = |q: Vec3| !solid.iter().any(|c| covers(c, q));
                [0.0, 0.5, 1.0].iter().all(|t| open(out(m + t * OUT_M)))
            })
            .unwrap_or(MOST_OUT_M);
        let at = out(clear + OUT_M);
        at + Vec3::Y * self.sunk(solid, at)
    }

    /// How deep the way lies under the paving to either side of `at`, before it: none where only
    /// one side is raised, or where walls and not paving rise there.
    fn sunk(&self, solid: &[Collider], at: Vec3) -> f32 {
        let side = self.inward.perp() * BESIDE_M;
        let depth = |by: Vec2| {
            let p = at + Vec3::new(by.x, 0.0, by.y);
            let tops = solid.iter().filter(|c| {
                let d = p - c.centre;
                let flat = Vec2::from_angle(c.yaw).rotate(d.xz()).abs();
                flat.x < c.half.x && flat.y < c.half.z
            });
            let top = tops.fold(self.y[0], |t, c| t.max(c.centre.y + c.half.y));
            top - self.y[0]
        };
        let least = depth(side).min(depth(-side));
        if least < DEEPEST_M { least } else { 0.0 }
    }
}

/// How far (m) before the building the eye hovers, and the deepest porch it comes out from under.
const OUT_M: f32 = 4.0;
const MOST_OUT_M: f32 = 40.0;
/// How far (m) to either side of the eye the ground is looked at for a sunken way in, and how deep
/// one may lie.
const BESIDE_M: f32 = 5.0;
const DEEPEST_M: f32 = 4.5;
/// How far (m) over the roof it hovers from afar.
const OVER_M: f32 = 12.0;
/// The eye comes down from the roof to the entrance, and its arrow appears, as the fly comes from
/// the farther to the nearer of these distances (m).
const COMES_DOWN_M: [f32; 2] = [2_500.0, 1_500.0];
/// It fades out as the fly comes from the farther to the nearer of these distances (m) of the
/// entrance: gone before the doors open at 75 m.
const FADES_M: [f32; 2] = [105.0, 80.0];
/// Within this distance (m) of the lit rooms it fades too, so that none hangs over a way out.
const ROOMS_M: f32 = 25.0;

/// Whether `c` stands at or over `p`.
fn covers(c: &Collider, p: Vec3) -> bool {
    let d = p - c.centre;
    let flat = Vec2::from_angle(c.yaw).rotate(d.xz()).abs();
    flat.x < c.half.x + 1.0 && flat.y < c.half.z + 1.0 && d.y < c.half.y
}

/// 0 at `from`, 1 at `to` and beyond.
fn ease([from, to]: [f32; 2], x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What beckons.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Sign {
    /// A purple eye, for a building.
    #[default]
    Eye,
    /// A black spade, for a mine (owner's request, 2026-12-22).
    Spade,
    /// A blue eye over an arrow that points down, for a canal the fly can dive into (Tony,
    /// 2026-12-23).
    Water,
    /// A tiny ship under an arrow that points down, for a famous wreck on the bed (Tony,
    /// 2026-12-24).
    Wreck,
    /// A tiny statue under the same arrow, for sculpture on the bed.
    Statue,
}

/// A building's eye this moment, or a mine's spade, in its model space.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Eye {
    pub at: Vec3,
    /// How strongly the eye shows, 0 to 1, and its arrow.
    pub shows: f32,
    pub arrow: f32,
    pub sign: Sign,
}

/// What an enterable building needs to beckon, taken from its full model.
#[derive(Clone, Debug, Default)]
pub struct Beckoner {
    /// Each entrance's middle, and where the eye hovers for it.
    ways: Vec<(Vec3, Vec3)>,
    over: Vec3,
    lamps: Vec<Lamp>,
    sign: Sign,
    /// How far the works reach from the middle (m), for a mine with no way in.
    reach_m: f32,
}

/// Where the eye hovers from afar: over the roof.
fn over(full: &Model) -> Vec3 {
    let tops = full.colliders.iter().map(|c| c.centre.y + c.half.y);
    Vec3::Y * (tops.fold(0.0, f32::max) + OVER_M)
}

impl Beckoner {
    /// `None` for a building with no way in.
    pub fn of(full: &Model) -> Option<Self> {
        if full.ways_in.is_empty() {
            return None;
        }
        let ways: Vec<_> = full
            .ways_in
            .iter()
            .map(|w| (w.middle(), w.hover(&full.colliders)))
            .collect();
        Some(Self {
            ways,
            over: over(full),
            lamps: full.lamps.clone(),
            // Only a mine has rooms where daylight dies away.
            sign: if full.dusk.is_some() {
                Sign::Spade
            } else {
                Sign::Eye
            },
            reach_m: 0.0,
        })
    }

    /// The spade over a mine with no way in, whose works reach `reach_m` from the middle.
    pub fn over_works(full: &Model, reach_m: f32) -> Self {
        Self {
            over: over(full),
            sign: Sign::Spade,
            reach_m,
            ..Self::default()
        }
    }

    /// The eye for a fly at `fly` (model space), with the building's doors as far `open` as its
    /// widest open one. A door closing behind the fly keeps it away until it has shut.
    pub fn eye(&self, fly: Vec3, open: f32) -> Eye {
        let away = |way: &(Vec3, Vec3)| way.0.distance(fly);
        let nearest = self.ways.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
        let Some(&(way, hover)) = nearest else {
            // None where the fly is down among the works, or low over them.
            let off = Vec2::new(fly.xz().length() - self.reach_m, fly.y - self.over.y);
            return Eye {
                at: self.over,
                shows: 1.0 - ease(FADES_M, off.max(Vec2::ZERO).length()),
                arrow: 0.0,
                sign: self.sign,
            };
        };
        let away_m = way.distance(fly);
        let down = ease(COMES_DOWN_M, away_m);
        let shut = if open > 0.0 { 0.0 } else { 1.0 };
        let outside = ease([0.0, ROOMS_M], distance_to_rooms(&self.lamps, fly));
        Eye {
            at: self.over.lerp(hover, down),
            shows: (1.0 - ease(FADES_M, away_m)) * outside * shut,
            arrow: down,
            sign: self.sign,
        }
    }
}

impl Model {
    /// Hang `door` where the fly comes in from outside.
    pub(super) fn hang_door(&mut self, door: Door) {
        self.ways_in.push(WayIn {
            at: door.at,
            inward: door.inward,
            y: door.y,
        });
        self.doors.push(door);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doors::tests::{ENTERABLE, lit};
    use crate::interiors::probe::hits;

    #[test]
    fn every_enterable_building_beckons_from_the_open_before_an_entrance() {
        for &(id, _) in ENTERABLE {
            for m in lit(id) {
                let b = Beckoner::of(&m).unwrap_or_else(|| panic!("{id} has no way in"));
                for &(way, hover) in &b.ways {
                    assert!(
                        !hits(&m.colliders, hover, 0.5),
                        "{id}: {hover} is in a wall"
                    );
                    let off = way.distance(hover);
                    assert!((4.0..=46.0).contains(&off), "{id}: {hover} for {way}");
                    // The fly on its way in from the front.
                    let out = ((hover - way) * Vec3::new(1.0, 0.0, 1.0)).normalize();
                    let far = b.eye(way + out * 5_000.0, 0.0);
                    assert_eq!((far.at, far.shows, far.arrow), (b.over, 1.0, 0.0), "{id}");
                    let near = b.eye(way + out * 150.0, 0.0);
                    assert_eq!((near.shows, near.arrow), (1.0, 1.0), "{id}");
                    let doors = crate::doors::OPENS_M;
                    assert_eq!(b.eye(way + out * (doors + 1.0), 0.0).shows, 0.0, "{id}");
                }
            }
        }
    }

    #[test]
    fn a_spade_beckons_into_the_mines_and_an_eye_into_every_building() {
        let mines: Vec<_> = ENTERABLE
            .iter()
            .filter(|(id, _)| {
                lit(id)
                    .iter()
                    .all(|m| Beckoner::of(m).unwrap().eye(Vec3::ZERO, 0.0).sign == Sign::Spade)
            })
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(
            mines,
            [
                "zipaquira-salt-cathedral",
                "wieliczka-salt-mine",
                "khewra-salt-mine",
                "turda-salt-mine",
                "hallstatt-salt-mine",
                "naica-mine",
                "cerro-rico-mine",
                "llechwedd-slate-mine",
                "iwami-ryugenji-mabu",
                "pommery-chalk-cellars",
                "gonabad-qanat",
                "old-timers-mine",
                "st-elijah-coober-pedy"
            ]
        );
        for &(id, _) in ENTERABLE {
            assert_eq!(crate::is_mine(id), mines.contains(&id), "{id}");
        }
    }

    #[test]
    fn a_spade_with_no_arrow_hangs_over_a_mine_with_no_way_in() {
        let b = Beckoner::over_works(&Model::default(), 200.0);
        let eye = |x: f32, y: f32| b.eye(Vec3::new(x, y, 0.0), 0.0);
        for (x, y) in [(5_000.0, 300.0), (310.0, 10.0), (0.0, 400.0)] {
            let far = eye(x, y);
            assert_eq!((far.at, far.shows), (Vec3::Y * OVER_M, 1.0), "{x}, {y}");
            assert_eq!((far.arrow, far.sign), (0.0, Sign::Spade));
        }
        // Gone for a fly at the rim, low over the works or down in the pit.
        for (x, y) in [(270.0, 10.0), (0.0, 80.0), (0.0, -150.0)] {
            assert_eq!(eye(x, y).shows, 0.0, "{x}, {y}");
        }
    }

    #[test]
    fn the_eye_rises_over_a_ramp_only() {
        let hover = |id: &str| {
            let m = &lit(id)[0];
            m.ways_in[0].hover(&m.colliders).y
        };
        // Over the plaza, not down in the ramp with the door.
        assert!(hover("brasilia-cathedral") > 5.0);
        let lifted: Vec<_> = ENTERABLE
            .iter()
            .filter(|(id, _)| {
                lit(id).iter().any(|m| {
                    let up = |w: &WayIn| w.y[0] + (0.7 * (w.y[1] - w.y[0])).min(12.0);
                    m.ways_in
                        .iter()
                        .any(|w| w.hover(&m.colliders).y > up(w) + 0.5)
                })
            })
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(lifted, ["brasilia-cathedral"]);
    }

    #[test]
    fn the_eye_stays_away_while_a_door_is_open_or_the_fly_inside() {
        let b = Beckoner::of(&lit("st-peters-basilica")[0]).unwrap();
        let fly = Vec3::new(0.0, 60.0, 600.0);
        assert_eq!(b.eye(fly, 0.0).shows, 1.0);
        assert_eq!(b.eye(fly, 0.4).shows, 0.0);
        for lamp in &b.lamps {
            assert_eq!(b.eye(lamp.at, 0.0).shows, 0.0);
        }
    }
}
