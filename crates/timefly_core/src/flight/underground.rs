//! Rooms under the ground: a mine's tunnels and halls. The fly is held over the drawn ground
//! everywhere else, so a hill has to say where it is hollow. Inside a [`Cavity`] the floor is the
//! room's, not the hill's ([`Cavity::floor_from`]).
//!
//! **There is one way in: the mouth.** A step is floored by the cavity only if the fly was in it
//! when the step began. From anywhere else the hill is solid, so no dive, however fast, falls
//! into a hall below. A mine's outermost room therefore reaches out of its mouth into the open
//! air, where its floor and the ground before it are level, and the fly passes from one to the
//! other there. The walls and roofs are ordinary obstacles.

use bevy_math::{DQuat, DVec2, DVec3};

/// A room, or a length of tunnel, with a floor that may slope from one end to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// The middle of its floor at each end (m).
    pub ends: [DVec3; 2],
    /// Half its width across the line between them (m).
    pub half_width_m: f64,
    /// Its roof's height over its floor (m).
    pub height_m: f64,
}

/// How far past a room's sides and ends (m) the fly still counts as in it: less than its walls
/// are thick, so that nothing outside them does.
const SIDE_MARGIN_M: f64 = 0.4;
/// As [`SIDE_MARGIN_M`], over its roof.
const ROOF_MARGIN_M: f64 = 0.4;
/// As [`SIDE_MARGIN_M`], under its floor: a step down from a neighbouring room, or a floor a
/// little below the ground it meets.
const FLOOR_MARGIN_M: f64 = 1.5;

impl Room {
    /// How far along the room (0 to 1) and how far past its plan (m; 0 inside) `p` is.
    fn plan(&self, p: DVec2) -> (f64, f64) {
        let [a, b] = self.ends.map(|e| DVec2::new(e.x, e.z));
        let along = b - a;
        let length = along.length();
        let dir = along / length;
        let d = p - a;
        let (u, v) = (d.dot(dir), d.dot(dir.perp()));
        let past = (u - length)
            .max(-u)
            .max(v.abs() - self.half_width_m)
            .max(0.0);
        ((u / length).clamp(0.0, 1.0), past)
    }

    /// Its floor's height (m) at the share `t` along it.
    fn floor_m(&self, t: f64) -> f64 {
        self.ends[0].y + (self.ends[1].y - self.ends[0].y) * t
    }

    /// Whether `p` is in the room, or within a wall's thickness of it.
    pub fn contains(&self, p: DVec3) -> bool {
        let (t, past) = self.plan(DVec2::new(p.x, p.z));
        let up = p.y - self.floor_m(t);
        past <= SIDE_MARGIN_M && up >= -FLOOR_MARGIN_M && up <= self.height_m + ROOF_MARGIN_M
    }

    /// The room turned by `turn` (about `+y`) and then moved by `by`.
    pub fn placed(&self, turn: DQuat, by: DVec3) -> Self {
        Self {
            ends: self.ends.map(|e| turn * e + by),
            ..*self
        }
    }
}

/// The hollow parts of a region's ground, in region-local metres.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cavity(pub Vec<Room>);

impl Cavity {
    /// Whether `p` is under the ground, or in a mine's mouth.
    pub fn contains(&self, p: DVec3) -> bool {
        self.0.iter().any(|r| r.contains(p))
    }

    /// The height (m) of the floor at the ground point `at` for a fly at the height `y`: the
    /// lowest of the rooms it is in there, else of those on the same level, else of any above or
    /// below. `None` past every room's plan.
    fn floor(&self, at: DVec2, y: f64) -> Option<f64> {
        let best = |found: &dyn Fn(&Room, f64, f64) -> bool| {
            let floors = self.0.iter().filter_map(|r| {
                let (t, past) = r.plan(at);
                found(r, y - r.floor_m(t), past).then(|| r.floor_m(t))
            });
            floors.reduce(f64::min)
        };
        let level = |r: &Room, up: f64| up >= -FLOOR_MARGIN_M && up <= r.height_m + ROOF_MARGIN_M;
        best(&|r, up, past| past == 0.0 && level(r, up))
            .or_else(|| best(&|r, up, past| past <= SIDE_MARGIN_M && level(r, up)))
            .or_else(|| best(&|_, _, past| past == 0.0))
    }

    /// The floor under a fly that sets out from `from`: `surface(x, z)`, the drawn surface, unless
    /// it is in the cavity. There it is the rooms' floor, and past their walls the lower of the
    /// surface and the floor it is over, so that the hill never lifts it (or the camera behind it)
    /// out through the roof.
    pub fn floor_from<'a>(
        &'a self,
        from: DVec3,
        surface: impl Fn(f64, f64) -> f64 + 'a,
    ) -> impl Fn(f64, f64) -> f64 + 'a {
        let here = (!self.0.is_empty() && self.contains(from))
            .then(|| self.floor(DVec2::new(from.x, from.z), from.y))
            .flatten();
        move |x, z| match here {
            None => surface(x, z),
            Some(here) => self
                .floor(DVec2::new(x, z), from.y)
                .unwrap_or_else(|| surface(x, z).min(here)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mouth at `x = 0` in a hillside that climbs east at 1 in 5, a tunnel that falls 4 m in
    /// 100 to a hall 10 m lower, and an upper gallery over the hall.
    fn mine() -> Cavity {
        let room = |a: [f64; 3], b: [f64; 3], half_width_m, height_m| Room {
            ends: [DVec3::from(a), DVec3::from(b)],
            half_width_m,
            height_m,
        };
        Cavity(vec![
            room([-12.0, 0.0, 0.0], [0.0, 0.0, 0.0], 2.0, 4.0),
            room([0.0, 0.0, 0.0], [100.0, -4.0, 0.0], 2.0, 4.0),
            room([98.0, -14.0, 0.0], [160.0, -14.0, 0.0], 8.0, 14.0),
            room([120.0, 4.0, 0.0], [150.0, 4.0, 0.0], 3.0, 3.0),
        ])
    }

    fn hill(x: f64, _: f64) -> f64 {
        (x / 5.0).max(0.0)
    }

    #[test]
    fn inside_the_floor_is_the_rooms_and_outside_the_hills() {
        let m = mine();
        let ground = m.floor_from(DVec3::new(50.0, -1.0, 0.0), hill);
        assert!((ground(50.0, 1.0) + 2.0).abs() < 1e-9, "the sloping floor");
        assert_eq!(ground(-5.0, 0.0), 0.0, "level with the ground before it");
        assert_eq!(ground(50.0, 9.0), -2.0, "no lift past the wall");
        let mouth = m.floor_from(DVec3::new(-10.0, 1.0, 0.0), hill);
        assert_eq!(mouth(-20.0, 0.0), 0.0, "out of the mouth");
        let over = m.floor_from(DVec3::new(50.0, 11.0, 0.0), hill);
        assert_eq!(over(50.0, 0.0), 10.0, "on the hill over the tunnel");
        assert_eq!(over(130.0, 0.0), 26.0, "and over the hall");
        assert_eq!(
            Cavity::default().floor_from(DVec3::ZERO, hill)(5.0, 0.0),
            1.0
        );
    }

    #[test]
    fn a_dive_does_not_fall_through_the_hill() {
        let m = mine();
        let from = DVec3::new(130.0, 200.0, 0.0);
        assert!(!m.contains(from));
        assert_eq!(m.floor_from(from, hill)(130.0, 0.0), 26.0);
        assert!(m.contains(DVec3::new(130.0, -10.0, 0.0)));
        assert!(
            !m.contains(DVec3::new(130.0, 1.0, 0.0)),
            "rock between the levels"
        );
    }

    #[test]
    fn a_room_over_another_keeps_its_own_floor() {
        let m = mine();
        assert_eq!(
            m.floor_from(DVec3::new(130.0, 5.0, 0.0), hill)(131.0, 0.0),
            4.0
        );
        assert_eq!(
            m.floor_from(DVec3::new(130.0, -9.0, 0.0), hill)(131.0, 0.0),
            -14.0
        );
        // A step down from the tunnel into the hall.
        assert_eq!(
            m.floor_from(DVec3::new(99.0, -3.5, 0.0), hill)(101.0, 0.0),
            -14.0
        );
    }

    #[test]
    fn a_room_turns_and_moves_with_its_building() {
        let room = mine().0[1].placed(
            DQuat::from_rotation_y(std::f64::consts::FRAC_PI_2),
            DVec3::new(5.0, 10.0, 7.0),
        );
        assert!((room.ends[0] - DVec3::new(5.0, 10.0, 7.0)).length() < 1e-9);
        assert!((room.ends[1] - DVec3::new(5.0, 6.0, -93.0)).length() < 1e-9);
        assert!(room.contains(DVec3::new(6.0, 9.0, -43.0)));
    }
}
