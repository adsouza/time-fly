//! Notre-Dame de Paris made hollow (issue 821) from the 1250 stage on, at `Lod::Full` and
//! `Lod::Mid`: the three west portals open under the towers into the ribbed Gothic nave, with
//! its arcades, aisles under their galleries, clerestory glass and the transept's portals and
//! rose windows; the choir closes in its apse round the ambulatory. The stages change inside:
//! the medieval rood screen (to 1792), Viollet-le-Duc's restored glass and chairs (1859), the
//! 2019 fire's open crossing and fallen vault, and the cleaned limestone of 2024.
//!
//! Model space as [`super::stone_monuments`]: `+x` from the west front (`x = -63.5`) to the
//! apse (centred at `x = 40`), `+z` across, the crossing at `x = 6`.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::prelude::*;

use super::castles::{Colour, PALE};
use super::doors;
use super::interiors::{
    FLOOR_Y, FOOTING_M, Shell, arch_rise, column, deck, deco_box, floor, solid_box, vault, wall,
};
use super::models::{Lod, Model, Side};
use super::ornament::Panel;
use super::parts::{hollow_dome, shell_collide, shell_seg};
use super::stained::{NORTH_ROSE, PALE_GLASS, PARIS, SOUTH_ROSE, Stained};

/// The west front's inner face, the narthex's east end and the apse's centre (m).
pub(super) const WEST_IN: f32 = -61.5;
const NARTHEX_END: f32 = -48.5;
pub(super) const APSE_X: f32 = 40.0;
/// The transept's walls along the nave (outer faces) and its ends (outer faces), m.
pub(super) const TRANSEPT: [f32; 2] = [-2.2, 14.2];
const TRANSEPT_END: f32 = 27.0;
/// The nave's arcade walls, the aisles' outer walls (inner face to outer face), m.
const ARCADE: [f32; 2] = [9.1, 10.9];
const AISLE_WALL: [f32; 2] = [15.45, 17.95];
/// The arcade's height under the galleries' floor, and the gallery floor's top.
const ARCADE_TOP: f32 = 10.0;
const GALLERY: f32 = 11.0;
/// The clerestory's top and where the vaults spring (m), and the vaults' point.
const CLERESTORY_TOP: f32 = 32.0;
const SPRING: f32 = 22.0;
const POINT: f32 = 0.1;

const FLOOR_STONE: Colour = [170, 162, 146];
const LEAD_DARK: Colour = [92, 98, 104];
const OAK: Colour = [112, 78, 48];
const CHARRED: Colour = [46, 40, 36];
const RUBBLE: Colour = [150, 140, 122];
const ALTAR_GILT: Colour = [204, 164, 72];
/// The transept's roses, over a row of lights that stands on the portal's wall: their middles and
/// radius, and the row's sill and height. They are the width of the arms, near enough.
const ROSE: [f32; 2] = [20.5, 5.7];
const ROW: [f32; 2] = [10.2, 4.2];

/// The stone inside, by stage: soot-darkened before the restorations, cleaned in 2024.
fn inner_stone(phase: &str) -> Colour {
    match phase {
        "reopened" => [236, 228, 208],
        "viollet" | "fire" => [206, 196, 174],
        _ => [190, 180, 160],
    }
}

/// Whether this stage stands hollow up close (everything after the choir's campaign).
pub(super) fn hollow(phase: &str, lod: Lod) -> bool {
    lod != Lod::Far && phase != "choir"
}

/// Lamps inside each portal, down the nave and the choir, and in the crossing.
fn lamps(m: &mut Model) {
    for door in m.doors.clone() {
        m.light_doorway(&door);
    }
    let nave = [
        Vec3::new(WEST_IN, 0.0, -AISLE_WALL[0]),
        Vec3::new(APSE_X + 16.5, CLERESTORY_TOP, AISLE_WALL[0]),
    ];
    for x in [-46.0, -20.0, 28.0] {
        m.light(Vec3::new(x, 16.0, 0.0), 18.0, nave);
    }
    let crossing = [
        Vec3::new(TRANSEPT[0], 0.0, 1.8 - TRANSEPT_END),
        Vec3::new(TRANSEPT[1], CLERESTORY_TOP, TRANSEPT_END - 1.8),
    ];
    m.light(Vec3::new(6.0, 17.0, 0.0), 20.0, crossing);
}

/// The west front's three portals and each transept's one, as openings in their walls.
const PORTALS: [[f32; 3]; 3] = [[-3.0, 3.0, 8.9], [-15.0, -9.0, 8.4], [9.0, 15.0, 8.4]];
const TRANSEPT_PORTAL: [[f32; 3]; 1] = [[3.0, 9.0, 9.0]];

/// The hollow body: floors, walls with their portals, arcades, galleries, vaults, the apse
/// round its ambulatory and the stage's fittings.
pub(super) fn build(m: &mut Model, phase: &str, lod: Lod) {
    let stone = inner_stone(phase);
    let shell = Shell {
        outer: PALE,
        inner: stone,
        edge: PALE,
    };
    let fire = phase == "fire";
    let [t0, t1] = TRANSEPT;
    let (ti0, ti1) = (t0 + 1.8, t1 - 1.8);
    let segs = if lod == Lod::Full { 10 } else { 6 };

    // Floors: the narthex and nave with its aisles, the transept's arms, the apse.
    floor(
        m,
        FLOOR_STONE,
        Vec2::new(WEST_IN - 2.0, -20.25),
        Vec2::new(NARTHEX_END, 20.25),
    );
    floor(
        m,
        FLOOR_STONE,
        Vec2::new(NARTHEX_END, -AISLE_WALL[1]),
        Vec2::new(APSE_X, AISLE_WALL[1]),
    );
    for s in [-1.0f32, 1.0] {
        let z = side(s, AISLE_WALL[1], TRANSEPT_END);
        floor(m, FLOOR_STONE, Vec2::new(t0, z[0]), Vec2::new(t1, z[1]));
    }
    let half_disc: Vec<Vec2> = (0..=16)
        .map(|k| {
            let t = -FRAC_PI_2 + PI * k as f32 / 16.0;
            Vec2::new(APSE_X, 0.0) + Vec2::from_angle(t) * 16.5
        })
        .collect();
    deck(m, FLOOR_STONE, &half_disc, [-FOOTING_M, FLOOR_Y]);

    // The west front with its three portals, the narthex's sides.
    let y = [-FOOTING_M, 39.0];
    wall(
        m,
        PALE,
        false,
        [-20.25, 20.25],
        [-63.5, WEST_IN],
        y,
        &PORTALS,
    );
    m.hang_doors(doors::OAK, false, &PORTALS, [-62.9, 1.0], FLOOR_Y);
    for s in [-1.0f32, 1.0] {
        wall(
            m,
            PALE,
            true,
            [WEST_IN, NARTHEX_END],
            side(s, 18.25, 20.25),
            y,
            &[],
        );
        // The tower halls' ceilings beside the aisles' galleries.
        deck(
            m,
            stone,
            &rect([WEST_IN, NARTHEX_END], side(s, AISLE_WALL[0], 18.25)),
            [ARCADE_TOP, GALLERY],
        );
    }
    deck(
        m,
        PALE,
        &rect([WEST_IN, NARTHEX_END], [-18.25, 18.25]),
        [37.0, 39.0],
    );

    // The aisles' outer walls, open where the transept crosses them.
    let crossing = [t0, t1, 17.5];
    for s in [-1.0f32, 1.0] {
        wall(
            m,
            PALE,
            true,
            [NARTHEX_END, APSE_X],
            side(s, AISLE_WALL[0], AISLE_WALL[1]),
            [-FOOTING_M, 17.5],
            &[crossing],
        );
        // The arcades: piers under the galleries' walls, which carry the clerestory.
        wall(
            m,
            stone,
            true,
            [WEST_IN, APSE_X],
            side(s, ARCADE[0], ARCADE[1]),
            [ARCADE_TOP, CLERESTORY_TOP],
            &[[ti0, ti1, arch_rise(6.4, POINT) + SPRING + 1.0]],
        );
        let mut x = -47.0;
        while x < APSE_X - 1.0 {
            if !(t0 - 1.0..t1 + 1.0).contains(&x) {
                column(
                    m,
                    stone,
                    Vec2::new(x, s * 10.0),
                    0.95,
                    [FLOOR_Y, ARCADE_TOP],
                    10,
                );
            }
            x += 4.8;
        }
        // The galleries' floors over the aisles, either side of the transept.
        for (a, b) in [(WEST_IN, ti0), (ti1, APSE_X)] {
            deck(
                m,
                stone,
                &rect([a, b], side(s, ARCADE[1], AISLE_WALL[0])),
                [ARCADE_TOP, GALLERY],
            );
        }
        // The transept's arms: side walls, closed over the aisles, and the end wall with its
        // portal and rose.
        for (x0, x1) in [(t0, ti0), (ti1, t1)] {
            wall(
                m,
                PALE,
                false,
                side(s, AISLE_WALL[0], TRANSEPT_END),
                [x0, x1],
                [-FOOTING_M, 30.8],
                &[],
            );
            wall(
                m,
                PALE,
                false,
                side(s, ARCADE[1], AISLE_WALL[0]),
                [x0, x1],
                [GALLERY, 30.8],
                &[],
            );
        }
        wall(
            m,
            PALE,
            true,
            [ti0, ti1],
            side(s, TRANSEPT_END - 1.8, TRANSEPT_END),
            [-FOOTING_M, 30.8],
            &TRANSEPT_PORTAL,
        );
        let plane = s * (TRANSEPT_END - 0.6);
        m.hang_doors(doors::OAK, true, &TRANSEPT_PORTAL, [plane, -s], FLOOR_Y);
    }

    // The vaults: the nave's from the west front to the apse (open over the crossing after
    // the fire), the transept's arms either side of it.
    let nave_half = ARCADE[0];
    if fire {
        vault(
            m,
            shell,
            true,
            [WEST_IN, ti0 - 1.0],
            0.0,
            nave_half,
            1.0,
            SPRING,
            POINT,
            segs,
        );
        vault(
            m,
            shell,
            true,
            [ti1 + 1.0, APSE_X],
            0.0,
            nave_half,
            1.0,
            SPRING,
            POINT,
            segs,
        );
    } else {
        vault(
            m,
            shell,
            true,
            [WEST_IN, APSE_X],
            0.0,
            nave_half,
            1.0,
            SPRING,
            POINT,
            segs,
        );
    }
    let arm_from = if fire {
        nave_half + 4.0
    } else {
        nave_half - 0.5
    };
    for s in [-1.0f32, 1.0] {
        let z = side(s, arm_from, TRANSEPT_END - 1.8);
        vault(
            m,
            shell,
            false,
            z,
            (ti0 + ti1) * 0.5,
            (ti1 - ti0) * 0.5,
            1.0,
            SPRING,
            POINT,
            segs,
        );
    }

    apse(m, stone, lod);
    glass(m, phase, stone, lod);
    fittings(m, phase, stone, lod);
    lamps(m);
}

/// `[lo, hi]` on one side: `s` 1 for `[a, b]`, -1 for `[-b, -a]`.
fn side(s: f32, a: f32, b: f32) -> [f32; 2] {
    if s > 0.0 { [a, b] } else { [-b, -a] }
}

fn rect(x: [f32; 2], z: [f32; 2]) -> Vec<Vec2> {
    vec![
        Vec2::new(x[0], z[0]),
        Vec2::new(x[1], z[0]),
        Vec2::new(x[1], z[1]),
        Vec2::new(x[0], z[1]),
    ]
}

/// The chevet: the ambulatory's outer wall and sloping roof, the choir's arcade and wall, its
/// half dome, and the gallery floor round it.
fn apse(m: &mut Model, stone: Colour, lod: Lod) {
    let c = Vec2::new(APSE_X, 0.0);
    let segs = if lod == Lod::Full { 12 } else { 8 };
    for k in 0..segs {
        let a = -FRAC_PI_2 + PI * k as f32 / segs as f32;
        let b = -FRAC_PI_2 + PI * (k + 1) as f32 / segs as f32;
        let (ca, cb) = (k == 0, k + 1 == segs);
        // The ambulatory's outer wall and its roof sloping up to the choir's wall.
        shell_seg(
            m,
            c,
            [a, b],
            (14.7, 16.5, -FOOTING_M),
            (14.7, 16.5, 16.0),
            PALE,
            stone,
            PALE,
            ca,
            cb,
            true,
            true,
        );
        shell_collide(m, c, [a, b], (14.7, 16.5, 0.0), (14.7, 16.5, 16.0));
        shell_seg(
            m,
            c,
            [a, b],
            (10.9, 16.5, 16.0),
            (10.9, 10.95, 28.0),
            LEAD_DARK,
            stone,
            PALE,
            ca,
            cb,
            true,
            false,
        );
        // The choir's wall over its arcade.
        shell_seg(
            m,
            c,
            [a, b],
            (9.1, 10.9, ARCADE_TOP),
            (9.1, 10.9, 28.0),
            PALE,
            stone,
            PALE,
            ca,
            cb,
            true,
            true,
        );
        shell_collide(m, c, [a, b], (9.1, 10.9, ARCADE_TOP), (9.1, 10.9, 28.0));
        // The gallery's floor round the choir.
        shell_seg(
            m,
            c,
            [a, b],
            (10.9, 14.75, ARCADE_TOP),
            (10.9, 14.75, GALLERY),
            stone,
            stone,
            stone,
            ca,
            cb,
            true,
            true,
        );
        shell_collide(
            m,
            c,
            [a, b],
            (10.9, 14.75, ARCADE_TOP),
            (10.9, 14.75, GALLERY),
        );
    }
    hollow_dome(
        m,
        c,
        -FRAC_PI_2,
        PI,
        9.1,
        10.5,
        SPRING - 2.0,
        8.0,
        segs,
        4,
        PALE,
        stone,
        PALE,
        segs / 2,
    );
    // The wall over the choir's half dome closes the nave's vault at its east end.
    solid_box(
        m,
        stone,
        Vec3::new(APSE_X, 27.0, -ARCADE[0]),
        Vec3::new(APSE_X + 0.6, 33.0, ARCADE[0]),
    );
    // The choir's walls rise to the half dome's springing between the wall and the dome.
    for k in 0..=6 {
        let t = -FRAC_PI_2 + PI * k as f32 / 6.0;
        let p = c + Vec2::from_angle(t) * 10.0;
        column(m, stone, p, 0.85, [FLOOR_Y, ARCADE_TOP], 10);
    }
}

/// The stained glass, inside and out: the west rose, the transept's two over their rows of
/// lights, and pairs of lights under a round one down the clerestory and round the choir. The
/// roses are the thirteenth century's. The canons had the rest taken out for pale glass in the
/// 1750s, and coloured windows came back in the 1960s.
fn glass(m: &mut Model, phase: &str, stone: Colour, lod: Lod) {
    let high = match phase {
        "spireless" | "viollet" => PALE_GLASS,
        _ => PARIS,
    };
    // The tracery stands dark against the light.
    let dark = stone.map(|c| c / 5 * 2);
    let mut inside = Stained::new(Side::Inside, lod, dark, high);
    let mut outside = Stained::new(Side::Outside, Lod::Mid, PALE, high);
    let step = if lod == Lod::Full { 4.8 } else { 9.6 };
    let [t0, t1] = TRANSEPT;
    for s in [-1.0f32, 1.0] {
        let out = Vec3::Z * s;
        let mut x = -44.6;
        while x < APSE_X - 2.0 {
            if !(t0 - 2.0..t1 + 2.0).contains(&x) {
                let at = Vec3::new(x, 12.6, s * (ARCADE[0] - 0.02));
                inside.window(&Panel::wall(at, -out), [2.9, 9.2], 2);
            }
            x += step;
        }
        for i in 0..10 {
            let x = -43.2 + i as f32 * 9.6;
            if !(t0 - 2.0..t1 + 2.0).contains(&x) {
                let at = Vec3::new(x, 20.4, s * (ARCADE[1] + 0.02));
                outside.window(&Panel::wall(at, out), [3.6, 9.4], 2);
            }
        }
    }
    for k in 0..6 {
        let way = Vec2::from_angle(-FRAC_PI_2 + PI * (k as f32 + 0.5) / 6.0);
        // Just clear of the round wall's flat sides.
        let p = Vec2::new(APSE_X, 0.0) + way * (ARCADE[0] * 0.97);
        let at = Vec3::new(p.x, 11.8, p.y);
        let into = Vec3::new(-way.x, 0.0, -way.y);
        inside.window(&Panel::wall(at, into), [2.4, 7.8], 2);
    }
    let middle = (t0 + t1) * 0.5;
    for (s, rose) in [(-1.0f32, NORTH_ROSE), (1.0, SOUTH_ROSE)] {
        let out = Vec3::Z * s;
        for (glass, z, look) in [
            (&mut inside, TRANSEPT_END - 1.82, -out),
            (&mut outside, TRANSEPT_END + 0.02, out),
        ] {
            let at = |x: f32, y: f32| Panel::wall(Vec3::new(middle + x, y, s * z), look);
            glass.of(rose).rose(&at(0.0, ROSE[0]), ROSE[1], 16, 0.0);
            for i in 0..8 {
                let x = 1.4 * (i as f32 - 3.5);
                glass.window(&at(x, ROW[0]), [1.25, ROW[1]], 1);
            }
        }
    }
    let west = Panel::wall(Vec3::new(WEST_IN + 0.02, 24.6, 0.0), Vec3::X);
    inside.of(PARIS).rose(&west, 4.85, 12, 0.0);
    let front = Panel::wall(Vec3::new(-63.87, 24.6, 0.0), Vec3::NEG_X);
    outside.of(PARIS).rose(&front, 4.6, 12, 0.0);
    inside.draw(m);
    outside.draw(m);
}

/// What the stage has inside: the medieval rood screen, Viollet-le-Duc's chairs, the fire's
/// rubble and charred timbers under the open crossing, the high altar.
fn fittings(m: &mut Model, phase: &str, stone: Colour, lod: Lod) {
    let [_, t1] = TRANSEPT;
    let choir = t1 + 0.5;
    if matches!(phase, "towers" | "medieval") {
        // The jubé: a stone screen across the choir's entrance, its doorway in the middle.
        wall(
            m,
            stone,
            false,
            [-ARCADE[0], ARCADE[0]],
            [choir, choir + 1.2],
            [FLOOR_Y, 7.5],
            &[[-1.8, 1.8, 4.5]],
        );
    }
    if matches!(phase, "viollet" | "reopened") && lod == Lod::Full {
        // Rows of chairs down the nave.
        let mut x = -44.0;
        while x < -4.0 {
            for z in [-5.0f32, 2.0] {
                deco_box(
                    m,
                    OAK,
                    Vec3::new(x, FLOOR_Y, z),
                    Vec3::new(x + 0.5, FLOOR_Y + 0.9, z + 3.0),
                );
            }
            x += 1.6;
        }
    }
    if phase == "fire" {
        // The crossing's vault and the spire fell through to the floor.
        solid_box(
            m,
            RUBBLE,
            Vec3::new(1.0, FLOOR_Y, -4.5),
            Vec3::new(11.0, 1.6, 4.5),
        );
        for (a, b) in [
            (Vec3::new(2.0, 1.6, -3.0), Vec3::new(9.0, 2.8, 2.5)),
            (Vec3::new(3.5, 1.6, 1.0), Vec3::new(10.0, 2.2, -2.0)),
        ] {
            super::parts::wire(m.part(CHARRED), a, b, 0.25);
        }
    } else {
        // The high altar at the crossing's east edge.
        solid_box(
            m,
            stone,
            Vec3::new(choir + 3.0, FLOOR_Y, -1.5),
            Vec3::new(choir + 4.6, 1.75, 1.5),
        );
        deco_box(
            m,
            ALTAR_GILT,
            Vec3::new(choir + 3.4, 1.75, -0.4),
            Vec3::new(choir + 4.2, 2.6, 0.4),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits, volume};

    fn cathedral(phase: &str, lod: Lod) -> Model {
        let mut m = Model::default();
        super::super::stone_monuments::notre_dame(&mut m, phase, lod);
        m
    }

    #[test]
    fn the_fly_enters_the_west_and_transept_portals_and_rises_under_the_vault() {
        for phase in [
            "towers",
            "medieval",
            "spireless",
            "viollet",
            "fire",
            "reopened",
        ] {
            for lod in [Lod::Full, Lod::Mid] {
                let m = cathedral(phase, lod);
                assert!(volume(&m) > 0.0, "{phase} {lod:?}");
                let fly = |a: [f32; 3], b: [f32; 3]| {
                    let (a, b) = (Vec3::from(a), Vec3::from(b));
                    if let Some(p) = blocked(&m, a, b) {
                        panic!("{phase} {lod:?}: blocked at {p} from {a} to {b}");
                    }
                };
                // In at the west portal and down the nave to the crossing.
                fly([-70.0, 4.0, 0.0], [5.0, 4.0, 0.0]);
                // In at each transept portal, and through the side portals into the aisles.
                fly([6.0, 4.0, 33.0], [6.0, 4.0, 0.0]);
                fly([6.0, 4.0, -33.0], [6.0, 4.0, 0.0]);
                fly([-70.0, 4.0, 12.0], [-50.0, 4.0, 12.0]);
                // Along an aisle, across the transept.
                fly([-45.0, 5.0, 13.0], [35.0, 5.0, 13.0]);
                // Up into the nave's vault.
                fly([-20.0, 3.0, 0.0], [-20.0, 30.5, 0.0]);
                // Round to the apse.
                fly([20.0, 6.0, 0.0], [48.0, 6.0, 0.0]);
                // The shell holds: the nave's vault, the clerestory, the aisles' walls, a pier.
                for p in [
                    [-20.0, 31.9 + 0.5, 0.0],
                    [-20.0, 25.0, 10.0],
                    [-20.0, 8.0, 16.7],
                    [-18.2, 5.0, 10.0],
                ] {
                    assert!(
                        hits(&m.colliders, Vec3::from(p), 0.1),
                        "{phase} {lod:?}: {p:?} open"
                    );
                }
                // After the fire the crossing stands open to the sky.
                let open =
                    blocked(&m, Vec3::new(6.0, 3.0, 0.0), Vec3::new(6.0, 60.0, 0.0)).is_none();
                assert_eq!(open, phase == "fire", "{phase} {lod:?}");
            }
        }
    }
}
