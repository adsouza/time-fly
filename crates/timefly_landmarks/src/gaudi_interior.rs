//! The Sagrada Família's interior (issue 821) once its vaults close (the 2010 stage on), at
//! `Lod::Full` and `Lod::Mid`: the Glory portal at the nave's end and the Charity portals of
//! the Nativity and Passion façades open into a forest of branching columns under the
//! hyperbolic vaults of the central nave and the transept; the aisles stand 30 m high under
//! their flat terraces; the crossing rises as a hollow octagon to 58 m under the Tower of
//! Jesus Christ; the apse closes under its half dome below the Tower of the Virgin Mary.
//!
//! Model space as [`super::gaudi`]: `+x` toward the Glory façade, `+z` toward the Passion's,
//! the crossing at the origin.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::prelude::*;

use super::doors::{BRONZE, Door};
use super::interiors::{
    FLOOR_Y, FOOTING_M, Shell, arch_rise, column, deck, deco_box, drum, floor, ring_deck,
    solid_box, vault, wall,
};
use super::models::{Lod, Model};
use super::parts::{hollow_dome, shell_collide, shell_seg, wire};
use timefly_core::landmarks::params::gaudi::{Apse, Body, Church, Facade, Kind, Tower};

/// The aisles' terraces, the clerestories and the vaults (new Montjuïc and Vilafranca stone).
const NEW_STONE: [u8; 3] = [212, 202, 182];
/// The floor's polished stone, the vaults' white plaster and the columns: grey granite in the
/// aisles, basalt round the nave, red porphyry under the Evangelists' towers.
const FLOOR_STONE: [u8; 3] = [188, 182, 170];
const VAULT_WHITE: [u8; 3] = [240, 238, 230];
const GRANITE: [u8; 3] = [158, 154, 148];
const BASALT: [u8; 3] = [96, 94, 92];
const PORPHYRY: [u8; 3] = [132, 66, 60];
/// The vaults' hyperboloid oculi of gold and green glass tesserae.
const OCULUS_GOLD: [u8; 3] = [222, 186, 92];
/// Joan Vila-Grau's stained glass: cool blues and greens toward the Nativity, warm reds and
/// oranges toward the Passion (used only with [`Model::glass_part`]).
const GLASS_COOL: [u8; 3] = [58, 118, 168];
const GLASS_WARM: [u8; 3] = [212, 102, 48];

const VAULT: Shell = Shell {
    outer: NEW_STONE,
    inner: VAULT_WHITE,
    edge: NEW_STONE,
};

/// Wall thickness (m).
const WALL_M: f32 = 2.0;
/// The central vaults' inner half span (m) and their point (see [`super::interiors::arch_section`]).
const VAULT_HALF_M: f32 = 7.5;
const VAULT_POINT: f32 = 0.6;

/// Whether this stage's church is roofed over (apse roof, vaulted nave and transept).
pub(super) fn vaulted(c: &Church) -> bool {
    let closed = |b: &Option<Body>| {
        b.as_ref()
            .is_some_and(|b| !b.open && b.clerestory_m.is_some())
    };
    c.apse.as_ref().is_some_and(|a| a.roof_m.is_some())
        && closed(&c.nave)
        && closed(&c.transept)
        && !c.crossing_m.is_empty()
}

/// Where a tower's foot stands once the church is hollow: the Evangelists' and Jesus Christ's
/// over the crossing's ceiling, the Virgin Mary's over the apse's half dome.
pub(super) fn tower_foot(c: &Church, t: &Tower) -> f32 {
    match t.kind {
        Kind::Apostle => -FOOTING_M,
        Kind::Evangelist | Kind::Jesus => c.crossing_m[0][0],
        Kind::Mary => c
            .apse
            .as_ref()
            .map_or(-FOOTING_M, |a| a.wall_m + a.radius_m * 0.72),
    }
}

/// The open Charity portal through a façade: `[x0, x1, top]`.
pub(super) fn charity_portal(f: &Facade) -> [f32; 3] {
    let span = f.x_m[1] - f.x_m[0];
    let cx = f.x_m[0] + span * 0.5;
    let hw = span * 0.11;
    [cx - hw, cx + hw, f.porch_m * 0.55]
}

/// A façade's porch with its Charity portal open through it.
pub(super) fn porch(m: &mut Model, f: &Facade, colour: [u8; 3]) {
    let out = f.z_m.signum();
    let (za, zb) = {
        let z_in = f.z_m - out * f.depth_m;
        (f.z_m.min(z_in), f.z_m.max(z_in))
    };
    let [p0, p1, top] = charity_portal(f);
    wall(
        m,
        colour,
        true,
        f.x_m,
        [za, zb],
        [-FOOTING_M, f.porch_m],
        &[[p0, p1, top]],
    );
}

/// The hollow church (see the module docs).
pub(super) fn build(m: &mut Model, c: &Church, lod: Lod) {
    let (Some(a), Some(nave), Some(tr)) = (&c.apse, &c.nave, &c.transept) else {
        return;
    };
    let [crossing_top, apothem] = c.crossing_m[0];
    let wall_top = nave.wall_m;
    let terrace = [wall_top - 2.0, wall_top];
    let [clere, _] = nave
        .clerestory_m
        .unwrap_or([wall_top + 18.0, wall_top + 33.0]);
    let [nx0, nx1] = nave.x_m;
    let nh = nave.half_m;
    let [tz0, tz1] = tr.x_m;
    let (tx0, tx1) = (tr.centre_m - tr.half_m, tr.centre_m + tr.half_m);
    let to = tr.centre_m;
    let n = if lod == Lod::Full { 12 } else { 8 };

    // Floors: the nave, the transept, the step into the apse and the apse's half disc.
    floor(m, FLOOR_STONE, Vec2::new(nx0, -nh), Vec2::new(nx1, nh));
    floor(m, FLOOR_STONE, Vec2::new(tx0, tz0), Vec2::new(tx1, tz1));
    floor(
        m,
        FLOOR_STONE,
        Vec2::new(a.centre_x_m, -a.radius_m),
        Vec2::new(tx0, a.radius_m),
    );
    let disc: Vec<Vec2> = (0..=n * 2)
        .map(|k| {
            let t = FRAC_PI_2 + PI * k as f32 / (n * 2) as f32;
            Vec2::new(a.centre_x_m, 0.0) + Vec2::from_angle(t) * a.radius_m
        })
        .collect();
    deck(m, FLOOR_STONE, &disc, [-FOOTING_M, FLOOR_Y]);

    // The outer walls, 2 m thick, with the Glory's three portals and each façade's Charity
    // portal open from the floor.
    let y = [-FOOTING_M, wall_top];
    for s in [-1.0f32, 1.0] {
        // The nave's long sides, then the transept's ends under each façade.
        wall(
            m,
            NEW_STONE,
            true,
            [nx0, nx1],
            side(s, nh - WALL_M, nh),
            y,
            &[],
        );
        let portal = c
            .facades
            .iter()
            .find(|f| f.z_m.signum() == s)
            .map(charity_portal);
        wall(
            m,
            NEW_STONE,
            true,
            [tx0, tx1],
            side(s, tz1.abs() - WALL_M, tz1.abs()),
            y,
            portal.as_slice(),
        );
        m.hang_doors(
            BRONZE,
            true,
            portal.as_slice(),
            [s * (tz1.abs() - 0.6), -s],
            FLOOR_Y,
        );
        // The transept's east and west faces beyond the nave and the apse.
        wall(
            m,
            NEW_STONE,
            false,
            side(s, nh - WALL_M, tz1.abs()),
            [tx1 - WALL_M, tx1],
            y,
            &[],
        );
        let ar_in = a.radius_m - WALL_M;
        wall(
            m,
            NEW_STONE,
            false,
            side(s, ar_in, tz1.abs()),
            [tx0, tx0 + WALL_M],
            y,
            &[],
        );
        // Short walls joining the apse's half ring to the transept.
        wall(
            m,
            NEW_STONE,
            true,
            [a.centre_x_m, tx0],
            side(s, ar_in, a.radius_m),
            y,
            &[],
        );
    }
    wall(
        m,
        NEW_STONE,
        false,
        [-nh + WALL_M, nh - WALL_M],
        [nx1 - WALL_M, nx1],
        y,
        &GLORY,
    );
    m.hang_doors(BRONZE, false, &GLORY, [nx1 - 0.6, -1.0], FLOOR_Y);

    // The terraces over the aisles, at the walls' top, round the crossing's octagon.
    let vh = VAULT_HALF_M;
    for s in [-1.0f32, 1.0] {
        let z = side(s, vh + WALL_M, nh - WALL_M);
        deck(m, NEW_STONE, &rect([apothem, nx1 - WALL_M], z), terrace);
        let z = side(s, nh - WALL_M, tz1.abs() - WALL_M);
        deck(
            m,
            NEW_STONE,
            &rect([tx0 + WALL_M, to - vh - WALL_M], z),
            terrace,
        );
        deck(
            m,
            NEW_STONE,
            &rect([to + vh + WALL_M, tx1 - WALL_M], z),
            terrace,
        );
    }
    let phase = -PI / 8.0;
    ring_deck(
        m,
        NEW_STONE,
        Vec2::ZERO,
        8,
        apothem,
        phase,
        [
            Vec2::new(-apothem, -(nh - WALL_M)),
            Vec2::new(apothem, nh - WALL_M),
        ],
        terrace,
    );
    deck(
        m,
        NEW_STONE,
        &rect(
            [a.centre_x_m, -apothem],
            [-(a.radius_m - WALL_M), a.radius_m - WALL_M],
        ),
        terrace,
    );

    // The clerestories over the arcades and the vaults between them.
    let spring = wall_top + 4.0;
    let crown = spring + arch_rise(vh, VAULT_POINT) + 1.3;
    let segs = if lod == Lod::Full { 10 } else { 6 };
    for s in [-1.0f32, 1.0] {
        wall(
            m,
            NEW_STONE,
            true,
            [apothem - 2.0, nx1],
            side(s, vh, vh + WALL_M),
            [terrace[0], clere],
            &[],
        );
        for x in [to - vh - WALL_M, to + vh] {
            let edge = x.abs().max((x + WALL_M).abs());
            let from = drum_face(apothem, edge) - 0.5;
            let z = if s > 0.0 {
                [from, tz1.abs()]
            } else {
                [-tz1.abs(), -from]
            };
            wall(
                m,
                NEW_STONE,
                false,
                z,
                [x, x + WALL_M],
                [terrace[0], clere],
                &[],
            );
        }
        // The gables over the central vaults' far ends.
        let z = side(s, tz1.abs() - WALL_M, tz1.abs());
        wall(
            m,
            NEW_STONE,
            true,
            [to - vh, to + vh],
            z,
            [wall_top, clere],
            &[],
        );
    }
    wall(
        m,
        NEW_STONE,
        false,
        [-vh, vh],
        [nx1 - WALL_M, nx1],
        [wall_top, clere],
        &[],
    );
    vault(
        m,
        VAULT,
        true,
        [apothem - 3.0, nx1 - WALL_M],
        0.0,
        vh,
        1.0,
        spring,
        VAULT_POINT,
        segs,
    );
    for s in [-1.0f32, 1.0] {
        let z = if s > 0.0 {
            [apothem - 3.0, tz1.abs() - WALL_M]
        } else {
            [-(tz1.abs() - WALL_M), -(apothem - 3.0)]
        };
        vault(m, VAULT, false, z, to, vh, 1.0, spring, VAULT_POINT, segs);
    }
    if lod == Lod::Full {
        // The hyperboloids' oculi along the vaults' crowns.
        let mut x = apothem + 4.0;
        while x < nx1 - 4.0 {
            deco_box(
                m,
                OCULUS_GOLD,
                Vec3::new(x - 1.0, crown - 1.45, -1.0),
                Vec3::new(x + 1.0, crown - 1.3, 1.0),
            );
            x += 6.0;
        }
    }

    // The crossing: a hollow octagon open to the nave and the transept under its vaults,
    // ceiled at 58 m under the Tower of Jesus Christ.
    let ceiling = crossing_top - 2.0;
    let opening = crown + 0.5;
    drum(
        m,
        VAULT,
        Vec2::ZERO,
        8,
        phase,
        [apothem - WALL_M, apothem],
        [terrace[0], ceiling],
        &[[0.0, opening], [2.0, opening], [6.0, opening]],
    );
    let cap = super::interiors::polygon(Vec2::ZERO, 8, apothem, phase);
    deck(m, NEW_STONE, &cap, [ceiling, crossing_top]);
    deco_box(
        m,
        OCULUS_GOLD,
        Vec3::new(-3.0, ceiling - 0.2, -3.0),
        Vec3::new(3.0, ceiling, 3.0),
    );

    columns(m, c, nave, tr, apothem, terrace[0], lod);
    windows(m, nave, tr, wall_top, lod);
    lamps(m, a, nave, tr, crossing_top);
}

/// Lamps inside the portals, down the nave, in the transept's arms, the crossing and the apse.
fn lamps(m: &mut Model, a: &Apse, nave: &Body, tr: &Body, crossing_top: f32) {
    // The Glory's side portals share the middle one's light.
    let lit = |d: &Door| d.inward.y != 0.0 || d.at.y == 0.0;
    let doors: Vec<Door> = m.doors.iter().copied().filter(lit).collect();
    for door in doors {
        m.light_doorway(&door);
    }
    let ([_, x1], h) = (nave.x_m, nave.half_m);
    let (t0, t1) = (tr.centre_m - tr.half_m, tr.centre_m + tr.half_m);
    let vaults = nave.wall_m + 18.0;
    let y = 0.7 * nave.wall_m;
    let room = [Vec3::new(t0, 0.0, -h), Vec3::new(x1, vaults, h)];
    for t in [0.35, 0.8] {
        m.light(Vec3::new(t1 + (x1 - t1) * t, y, 0.0), 22.0, room);
    }
    let reach = tr.x_m[1].abs();
    for s in [-1.0f32, 1.0] {
        let z = side(s, 0.0, reach);
        let arm = [Vec3::new(t0, 0.0, z[0]), Vec3::new(t1, vaults, z[1])];
        let at = Vec3::new(tr.centre_m, y, s * 0.6 * reach);
        m.light(at, 20.0, arm);
    }
    let r = nave.half_m;
    let crossing = [Vec3::new(-r, 0.0, -r), Vec3::new(r, crossing_top, r)];
    m.light(Vec3::Y * (nave.wall_m + 6.0), 26.0, crossing);
    let apse = [
        Vec3::new(a.centre_x_m - a.radius_m, 0.0, -a.radius_m),
        Vec3::new(t0, vaults, a.radius_m),
    ];
    m.light(Vec3::new(a.centre_x_m, y, 0.0), 20.0, apse);
}

/// The Glory façade's three portals through the nave's end wall.
const GLORY: [[f32; 3]; 3] = [[-4.0, 4.0, 16.0], [-15.0, -11.0, 10.0], [11.0, 15.0, 10.0]];

/// `[lo, hi]` on one side of the axis: `s` 1 for `[a, b]`, -1 for `[-b, -a]`.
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

/// The crossing octagon's outer face `|z|` at `|x| = x` (its flats facing the axes).
fn drum_face(apothem: f32, x: f32) -> f32 {
    let half_side = apothem * (PI / 8.0).tan();
    if x <= half_side {
        apothem
    } else {
        apothem * std::f32::consts::SQRT_2 - x
    }
}

/// The apse: a half ring of chapels' wall under a half dome, closed above the terraces toward
/// the crossing.
pub(super) fn apse(
    m: &mut Model,
    a: &timefly_core::landmarks::params::gaudi::Apse,
    lod: Lod,
    stone: [u8; 3],
) {
    let c = Vec2::new(a.centre_x_m, 0.0);
    let segs = if lod == Lod::Full { 14 } else { 8 };
    let (r_in, r_out) = (a.radius_m - WALL_M, a.radius_m);
    for k in 0..segs {
        let t0 = FRAC_PI_2 + PI * k as f32 / segs as f32;
        let t1 = FRAC_PI_2 + PI * (k + 1) as f32 / segs as f32;
        shell_seg(
            m,
            c,
            [t0, t1],
            (r_in, r_out, -FOOTING_M),
            (r_in, r_out, a.wall_m),
            stone,
            VAULT_WHITE,
            stone,
            k == 0,
            k + 1 == segs,
            true,
            true,
        );
        shell_collide(m, c, [t0, t1], (r_in, r_out, 0.0), (r_in, r_out, a.wall_m));
    }
    let rise = a.radius_m * 0.72;
    hollow_dome(
        m,
        c,
        FRAC_PI_2,
        PI,
        r_in,
        r_out,
        a.wall_m,
        rise,
        segs,
        5,
        NEW_STONE,
        VAULT_WHITE,
        NEW_STONE,
        segs / 2,
    );
    // Above the terraces the apse's open side is walled up to its roof's end.
    solid_box(
        m,
        NEW_STONE,
        Vec3::new(c.x, a.wall_m, -r_out),
        Vec3::new(c.x + 1.0, a.wall_m + rise, r_out),
    );
}

/// The branching columns: basalt and granite along the arcades and aisles, porphyry under the
/// Evangelists' towers at the crossing, each opening into four branches under the vaults.
fn columns(m: &mut Model, c: &Church, nave: &Body, tr: &Body, apothem: f32, under: f32, lod: Lod) {
    let n = if lod == Lod::Full { 12 } else { 8 };
    let vh = VAULT_HALF_M + WALL_M * 0.5;
    let trunk = under - 6.0;
    let tree = |m: &mut Model, colour: [u8; 3], p: Vec2, r: f32, spread: f32| {
        column(m, colour, p, r, [FLOOR_Y, trunk], n);
        if lod == Lod::Full {
            let b = m.part(colour);
            for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let tip = p + (d + d.perp() * 0.35) * spread;
                wire(
                    b,
                    Vec3::new(p.x, trunk - 0.5, p.y),
                    Vec3::new(tip.x, under - 0.05, tip.y),
                    0.35 * r,
                );
            }
        }
    };
    let [_, nx1] = nave.x_m;
    let mut x = apothem + 3.0;
    while x < nx1 - 3.0 {
        for s in [-1.0f32, 1.0] {
            tree(m, BASALT, Vec2::new(x, s * vh), 1.0, 3.0);
            tree(
                m,
                GRANITE,
                Vec2::new(x, s * (vh + nave.half_m) * 0.5),
                0.8,
                2.5,
            );
        }
        x += 7.5;
    }
    let [_, tz1] = tr.x_m;
    for s in [-1.0f32, 1.0] {
        let mut z = nave.half_m + 1.0;
        while z < tz1.abs() - 3.0 {
            for x in [tr.centre_m - vh, tr.centre_m + vh] {
                tree(m, BASALT, Vec2::new(x, s * z), 1.0, 3.0);
            }
            z += 7.0;
        }
    }
    // The four crossing columns carry the Evangelists' towers, raised or not.
    let mut feet: Vec<Vec2> = c
        .towers
        .iter()
        .filter(|t| t.kind == Kind::Evangelist)
        .map(|t| Vec2::from(t.at_m))
        .collect();
    if feet.is_empty() {
        let d = apothem * 0.55;
        feet = vec![
            Vec2::new(d, d),
            Vec2::new(-d, d),
            Vec2::new(-d, -d),
            Vec2::new(d, -d),
        ];
    }
    for p in feet {
        tree(m, PORPHYRY, p, 1.6, 3.5);
    }
}

/// The stained glass: tall lancets round the aisles and the transept, cool on the
/// Nativity's side, warm on the Passion's.
fn windows(m: &mut Model, nave: &Body, tr: &Body, wall_top: f32, lod: Lod) {
    let step = if lod == Lod::Full { 7.5 } else { 15.0 };
    let [nx0, nx1] = nave.x_m;
    for s in [-1.0f32, 1.0] {
        let glass = if s < 0.0 { GLASS_COOL } else { GLASS_WARM };
        let z = s * (nave.half_m - WALL_M - 0.06);
        let mut x = nx0 + 8.0;
        while x < nx1 - 4.0 {
            let b = m.glass_part(glass);
            super::parts::block(
                b,
                Vec3::new(x - 1.2, 6.0, z - 0.05),
                Vec3::new(x + 1.2, wall_top - 6.0, z + 0.05),
            );
            x += step;
        }
        let [_, tz1] = tr.x_m;
        let mut z = nave.half_m + 3.0;
        while z < tz1.abs() - 3.0 {
            for x in [
                tr.centre_m - tr.half_m + WALL_M + 0.06,
                tr.centre_m + tr.half_m - WALL_M - 0.06,
            ] {
                let b = m.glass_part(glass);
                super::parts::block(
                    b,
                    Vec3::new(x - 0.05, 6.0, s * z - 1.2),
                    Vec3::new(x + 0.05, wall_top - 6.0, s * z + 1.2),
                );
            }
            z += step;
        }
    }
}
