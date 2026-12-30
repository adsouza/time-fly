//! Belvedere Castle in Central Park: a folly of grey schist with pale granite edges, on Vista Rock over
//! the pond. `+x` is uptown and `+z` toward Fifth Avenue; heights are over the park's level ground.
use super::*;

mod keep;
mod rock;
mod terrace;

const SCHIST: Colour = [124, 126, 130];
const SOOTY: Colour = [98, 98, 100];
const GRANITE: Colour = [180, 178, 170];
const SLATE: Colour = [80, 86, 97];
const PAVING: Colour = [142, 141, 138];
const CREAM: Colour = [216, 203, 166];
const OXBLOOD: Colour = [122, 66, 50];
const IRON: Colour = [38, 42, 40];
const SHUTTER: Colour = [152, 170, 174];
const POLE: Colour = [232, 232, 228];

/// The terrace's middle in the landmark's own frame, which reaches over the rock and not the pond.
const AT: Vec2 = Vec2::new(30.5, -1.);
/// The terrace's floor.
const FLOOR: f32 = 13.5;

/// What stood when.
struct Look {
    walls: Colour,
    /// The wooden pavilions on the terrace, and the lantern tower that joined them.
    pavilions: bool,
    lantern: bool,
    /// The small roof over the stair on top of the stone block.
    lookout: bool,
    /// The tower's pointed roof; without it, a flat one for the weather station.
    pointed: bool,
    weather: bool,
    clock: bool,
    derelict: bool,
}

impl Look {
    fn of(phase: &str) -> Self {
        let derelict = phase == "derelict";
        let weather = phase == "weather";
        Self {
            walls: if derelict { SOOTY } else { SCHIST },
            pavilions: matches!(phase, "folly" | "restored" | "today"),
            lantern: phase == "today",
            lookout: !derelict,
            pointed: !derelict && !weather,
            weather,
            clock: matches!(phase, "folly" | "bare"),
            derelict,
        }
    }

    fn pane(&self) -> Colour {
        if self.derelict { SHUTTER } else { DARK }
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != "belvedere-castle" {
        return None;
    }
    let look = Look::of(s.phase.unwrap_or("today"));
    s.placed(AT, 0., |s| {
        rock::ground(s);
        rock::road(s);
        s.with_finish(Finish::Stone, |s| {
            rock::tunnel(s);
            terrace::floor(s, &look);
            keep::blocks(s, &look);
            keep::tower(s, &look);
        });
        terrace::woodwork(s, &look);
        keep::tower_top(s, &look);
        if look.derelict {
            terrace::neglect(s);
        }
    });
    s.m.one_finish_a_colour();
    Some(())
}

/// A round-headed window in a broad granite surround.
fn arched(s: &mut Site, pane: Colour, wall: Wall, u: f32, w: f32, [lo, hi]: [f32; 2]) {
    let o = Opening::new(u, w, lo, hi, Head::Round);
    if s.full() {
        wall.frame(s.m.part(GRANITE), o, 0.42, 0.1);
    }
    s.window([pane, GRANITE], wall, o);
}

/// Two slim windows side by side under one sill.
fn paired(s: &mut Site, pane: Colour, wall: Wall, u: f32, y: [f32; 2]) {
    for side in [-0.42, 0.42] {
        let o = Opening::new(u + side, 0.55, y[0], y[1], Head::Round);
        s.window([pane, GRANITE], wall, o);
    }
}

/// A wall to lean on, with a granite coping.
fn parapet(s: &mut Site, c: Colour, line: [[f32; 2]; 2], y: f32) {
    let line = line.map(Vec2::from);
    s.strip(c, line, [y - 0.1, y + 1.], 0.46);
    if s.near() {
        let side = (line[1] - line[0]).normalize() * 0.08;
        let long = [line[0] - side, line[1] + side];
        s.strip(GRANITE, long, [y + 0.98, y + 1.2], 0.64);
    }
}

/// A parapet round a flat roof with a row of small arches in it.
fn crown(s: &mut Site, c: Colour, rect: [f32; 4], y: f32) {
    let [x, z, l, w] = rect;
    let (a, b) = (0.5 * l - 0.2, 0.5 * w - 0.2);
    let ring = [
        [x - a, z - b],
        [x + a, z - b],
        [x + a, z + b],
        [x - a, z + b],
    ];
    for i in 0..4 {
        parapet(s, c, [ring[i], ring[(i + 1) % 4]], y);
    }
    s.course(GRANITE, rect, [y - 0.45, y - 0.1], 0.14);
    if s.full() {
        for (wall, len) in Wall::sides(rect, s.lod) {
            for u in bays(len - 0.8, (len / 1.1) as usize) {
                let o = Opening::new(u, 0.42, y + 0.25, y + 0.75, Head::Round);
                wall.pane(s.m.part(DARK), o, 0.06);
                wall.frame(s.m.part(GRANITE), o, 0.12, 0.09);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{at, occupied};
    use super::*;

    fn hit(m: &Model, [x, y, z]: [f32; 3]) -> bool {
        occupied(m, x + AT.x, y, z + AT.y)
    }

    #[test]
    fn a_fly_can_follow_the_road_through_the_rock() {
        let m = at("belvedere-castle", 2026);
        for k in -56..57 {
            for (x, y) in [(-28., 1.5), (-28., 5.), (-31., 3.), (-25., 3.)] {
                assert!(!hit(&m, [x, y, k as f32]), "({x}, {y}, {k})");
            }
        }
        assert!(hit(&m, [-28., 8.2, 6.]), "the rock over it");
        assert!(hit(&m, [-36.5, 3., 6.]), "the rock beside it");
    }

    #[test]
    fn a_fly_can_cross_the_terrace_under_the_pavilions_roof() {
        let m = at("belvedere-castle", 2026);
        for k in 0..18 {
            assert!(!hit(&m, [-4. + k as f32, 15.4, -7.]), "{k}");
        }
        assert!(hit(&m, [9.8, 18., -7.]), "the roof");
        assert!(hit(&m, [0., 13., -4.]), "the floor");
    }

    #[test]
    fn the_wooden_parts_and_the_pointed_roof_come_and_go() {
        let stands = |spot: [f32; 3]| {
            [1900, 1929, 1974, 1991, 2026].map(|year| hit(&at("belvedere-castle", year), spot))
        };
        assert_eq!(
            stands([9.8, 18., -7.]),
            [false, false, false, true, true],
            "the pavilion"
        );
        assert_eq!(
            stands([13., 21.8, -12.2]),
            [false, false, false, false, true],
            "the lantern tower"
        );
        assert_eq!(
            stands([-8.4, 27.6, 22.]),
            [true, false, false, true, true],
            "the tower's roof"
        );
        assert_eq!(stands([-7.5, 20., 22.]), [true; 5], "the tower");
    }
}
