//! Local airfields. Meshes use +X along the runway, +Z towards the apron.
use crate::application::flight::FlyEye;
use crate::scatter::ScatterAnchor;
use crate::scene::{TERRAIN_LAYER, obstacles::AirportObstacles};
use crate::spotting::Spottable;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use bevy::{
    camera::visibility::RenderLayers,
    math::{DVec2, DVec3},
    prelude::*,
};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use timefly_core::deep_time::CalendarYear;
use timefly_core::{
    aviation::{
        self, Airframe, Airport, DAY, DaySchedule, Engines, Flight, Gear, Model, Strip, Tail, Wake,
        Wing,
    },
    discoveries::Find,
    flight::obstacles::Obstacle,
    region::grid::RegionGrid,
    terrain::curvature_drop_m,
};
use timefly_landmarks::geometry::{Builder, coloured_mesh, oval, profile};

pub struct AirportsPlugin;
impl Plugin for AirportsPlugin {
    #[tracing::instrument(name = "AirportsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<AirportObstacles>().add_systems(
            Update,
            (spin_propellers, sync.after(TerrainSceneSystems)).chain(),
        );
    }
}

/// A flat slab between a root and a tip edge, `thick` across `up`. Edges run
/// back from their leading points along -X by their chords.
pub(crate) fn panel(
    b: &mut Builder,
    root: Vec3,
    tip: Vec3,
    chords: (f32, f32),
    thick: f32,
    up: Vec3,
) {
    let c = [
        root,
        root - Vec3::X * chords.0,
        tip - Vec3::X * chords.1,
        tip,
    ];
    let lo = c.map(|p| p - up * thick / 2.);
    let hi = c.map(|p| p + up * thick / 2.);
    b.add(&lo, &[[0, 1, 2], [0, 2, 3]]);
    b.add(&hi, &[[0, 2, 1], [0, 3, 2]]);
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.add(&[lo[i], lo[j], hi[j], hi[i]], &[[0, 1, 2], [0, 2, 3]]);
    }
}
/// Height of the fuselage axis above the wheels, floats or waterline.
fn axis_height(a: &Airframe) -> f32 {
    let r = a.diameter as f32 / 2.;
    r + match a.gear {
        Gear::Tailwheel => 0.9,
        Gear::Floats => 1.6,
        Gear::Hull => -0.6 * r,
        Gear::Tricycle if a.wing == Wing::High => 0.25 * r + 0.3,
        // Concorde stood tall on long legs for its nose-up landing.
        Gear::Tricycle if a.wing == Wing::Delta => 1.2 * r + 0.9,
        Gear::Tricycle => 0.42 * r + 0.25,
    }
}
fn is_jet(a: &Airframe) -> bool {
    a.prop == 0.
}
/// Leading edge of the main wing at its root, and its height.
fn wing_root(a: &Airframe) -> (f32, f32) {
    let (l, r, h) = (a.length as f32, a.diameter as f32 / 2., axis_height(a));
    let x = if is_jet(a) { 0.1 * l } else { 0.22 * l };
    let y = match a.wing {
        Wing::Low | Wing::Delta => h - 0.62 * r,
        Wing::High => h + 0.85 * r,
        Wing::Parasol => h + r + 0.7,
        Wing::Biplane => h + r + 0.9,
    };
    (x, y)
}
fn wing_chords(a: &Airframe) -> (f32, f32) {
    let (l, w) = (a.length as f32, a.span as f32);
    if is_jet(a) {
        (l * 0.17, l * 0.05)
    } else {
        (w / 7., w / 10.)
    }
}
/// Leading-edge point of the wing `f` of the way to the tip on `side`.
fn wing_at(a: &Airframe, f: f32, side: f32) -> Vec3 {
    let (x, y) = wing_root(a);
    let half = a.span as f32 / 2.;
    let back = (a.sweep as f32).to_radians().tan() * half * f;
    let dihedral = if is_jet(a) { 0.05 } else { 0.02 };
    Vec3::new(x - back, y + dihedral * half * f, side * half * f)
}
/// How a moving aircraft sounds: jets roar and propellers drone, the bigger the lower; on the
/// ground (`gear` down) taxiing at part power.
fn engine_voice(a: &Airframe, gear: f64) -> crate::audio::Voice {
    use crate::audio::{Cue, Voice};
    let cue = if is_jet(a) {
        Cue::JetEngine
    } else {
        Cue::PropPlane
    };
    let rate = (30. / a.length.max(8.)).sqrt().clamp(0.75, 1.3) as f32;
    let level = if gear > 0.5 { -8. } else { 0. };
    Voice::pitched(cue, rate).at(level)
}

/// Propeller hubs, in model space.
fn propellers(a: &Airframe) -> Vec<Vec3> {
    let (l, h) = (a.length as f32, axis_height(a));
    let nose = Vec3::new(0.5 * l + 0.25, h, 0.);
    let wing = |f: f32, side: f32| {
        let p = wing_at(a, f, side);
        let drop = match a.wing {
            Wing::High => -0.45 * a.prop as f32,
            Wing::Biplane => -0.8,
            _ => 0.,
        };
        Vec3::new(p.x + 0.35 * a.prop as f32 + 0.6, p.y + drop, p.z)
    };
    match a.engines {
        Engines::Nose => vec![nose],
        Engines::Trimotor => vec![nose, wing(0.26, -1.), wing(0.26, 1.)],
        Engines::WingProps(4) => [0.3, 0.55]
            .into_iter()
            .flat_map(|f| [wing(f, -1.), wing(f, 1.)])
            .collect(),
        Engines::WingProps(_) => {
            let f = (a.diameter as f32 / 2. + a.prop as f32 * 0.6) / (a.span as f32 / 2.);
            vec![wing(f, -1.), wing(f, 1.)]
        }
        _ => vec![],
    }
}

struct AircraftGeom<'a> {
    model: Model,
    a: &'a Airframe,
    l: f32,
    w: f32,
    r: f32,
    h: f32,
    jet: bool,
    tall: f32,
    root_chord: f32,
    tip_chord: f32,
}

fn aircraft_pod(b: &mut Builder, dk: &mut Builder, centre: Vec3, radius: f32, length: f32) {
    b.prism(
        centre - Vec3::X * length / 2.,
        centre + Vec3::X * length / 2.,
        radius,
    );
    dk.prism(
        centre + Vec3::X * length / 2.,
        centre + Vec3::X * (length / 2. + 0.05),
        radius * 0.82,
    );
}

fn aircraft_fuselage(
    g: &AircraftGeom<'_>,
    body: &mut Builder,
    paint: &mut Builder,
    dark: &mut Builder,
) {
    let (a, l, r, h, tall) = (g.a, g.l, g.r, g.h, g.tall);
    // Fuselage: a rounded nose, a long barrel and an upswept tail cone.
    let nose = if a.wing == Wing::Delta { 0.02 } else { 0.12 };
    let barrel = if g.jet { 0.4 } else { 0.3 };
    profile(
        body,
        &[
            [0.5 * l, h - 0.15 * r, nose * r, nose * r],
            [(0.5 - 0.05) * l, h - 0.05 * r, 0.62 * r * tall, 0.62 * r],
            [barrel * l, h, r * tall, r],
            [-0.26 * l, h + (tall - 1.) * r, r * tall, r],
            [-0.5 * l, h + 0.7 * r, 0.14 * r, 0.1 * r],
        ],
        0.,
    );
    if a.deck > 0. && a.deck < 1. {
        let half = a.deck as f32 * l / 2.;
        oval(
            body,
            Vec3::new(0.45 * l - half, h + 0.7 * r, 0.),
            Vec3::new(half, 0.78 * r, 0.8 * r),
        );
    }
    if a.gear == Gear::Hull {
        oval(
            paint,
            Vec3::new(0.05 * l, h - 0.55 * r, 0.),
            Vec3::new(0.42 * l, 0.5 * r, 0.9 * r),
        );
    }
    oval(
        dark,
        Vec3::new(0.44 * l, h + 0.35 * r, 0.),
        Vec3::new(0.035 * l, 0.3 * r, 0.86 * r),
    );
    // Windows and a cheatline in the period scheme's colour.
    if l <= 12. {
        return;
    }
    let rows: &[f32] = if a.deck >= 1. { &[0.15, 0.85] } else { &[0.22] };
    for side in [-1., 1.] {
        for &row in rows {
            let mut x = -0.28 * l;
            while x < 0.38 * l {
                dark.cuboid(
                    Vec3::new(x, h + row * r * tall, side * r * 0.97),
                    Vec3::new(0.32, 0.34, 0.12),
                    Quat::IDENTITY,
                );
                x += if g.jet { 0.86 } else { 1.4 };
            }
        }
        paint.cuboid(
            Vec3::new(0.04 * l, h - 0.12 * r, side * r * 0.985),
            Vec3::new(0.7 * l, 0.16 * r, 0.06),
            Quat::IDENTITY,
        );
    }
}

fn aircraft_tail(g: &AircraftGeom<'_>, paint: &mut Builder, metal: &mut Builder) {
    let (a, l, w, r, h) = (g.a, g.l, g.w, g.r, g.h);
    // Fin and tailplane.
    let fin_root = Vec3::new(
        if g.jet { -0.3 } else { -0.36 } * l,
        h + 0.6 * r * g.tall,
        0.,
    );
    let fin_height = if g.jet { 0.17 * l } else { 0.12 * l + 0.6 };
    let fin_sweep = if g.jet { 0.65 } else { 0.25 };
    let fin_tip = fin_root + Vec3::new(-fin_height * fin_sweep, fin_height, 0.);
    let fin_chord = if g.jet { 0.15 * l } else { 0.12 * l };
    if a.wing == Wing::Delta {
        panel(
            paint,
            fin_root + Vec3::X * 0.05 * l,
            fin_tip,
            (0.18 * l, 0.05 * l),
            0.25,
            Vec3::Z,
        );
        return;
    }
    panel(
        paint,
        fin_root,
        fin_tip,
        (fin_chord, fin_chord * 0.55),
        (0.06 * r).max(0.12),
        Vec3::Z,
    );
    let (tail_y, tail_x) = match a.tail {
        Tail::T => (fin_tip.y, fin_tip.x + 0.02 * l),
        Tail::Low => (h + 0.25 * r, -0.4 * l),
    };
    let tail_span = if g.jet { 0.36 * w } else { 0.34 * w };
    let tail_chord = if g.jet { 0.1 * l } else { 0.11 * l };
    for side in [-1., 1.] {
        let root = Vec3::new(tail_x, tail_y, 0.);
        let back = if g.jet { 0.45 } else { 0.1 };
        let tip = root
            + Vec3::new(
                -tail_span / 2. * back,
                0.02 * tail_span,
                side * tail_span / 2.,
            );
        panel(
            metal,
            root,
            tip,
            (tail_chord, tail_chord * 0.45),
            0.12,
            Vec3::Y,
        );
    }
}

fn aircraft_wings(
    g: &AircraftGeom<'_>,
    wings: &mut Builder,
    paint: &mut Builder,
    dark: &mut Builder,
    metal: &mut Builder,
) {
    let (a, l, w, r, h) = (g.a, g.l, g.w, g.r, g.h);
    let thick = (0.1 * r).max(0.12);
    for side in [-1., 1.] {
        if a.wing == Wing::Delta {
            let apex = Vec3::new(0.3 * l, h - 0.6 * r, 0.);
            let tip = Vec3::new(-0.36 * l, h - 0.6 * r, side * w / 2.);
            let tail = Vec3::new(-0.42 * l, h - 0.6 * r, 0.);
            metal.add(&[apex, tip, tail], &[[0, 1, 2], [0, 2, 1]]);
            continue;
        }
        let root = wing_at(a, 0., side);
        let tip = wing_at(a, 1., side);
        panel(
            wings,
            root,
            tip,
            (g.root_chord, g.tip_chord),
            thick,
            Vec3::Y,
        );
        if a.winglets {
            let up = tip + Vec3::new(-0.3 * g.tip_chord, 0.06 * w, side * 0.01 * w);
            panel(
                paint,
                tip,
                up,
                (g.tip_chord, g.tip_chord * 0.5),
                0.1,
                Vec3::Z,
            );
        }
        aircraft_wing_bracing(g, side, thick, wings, dark);
    }
}

fn aircraft_wing_bracing(
    g: &AircraftGeom<'_>,
    side: f32,
    thick: f32,
    wings: &mut Builder,
    dark: &mut Builder,
) {
    let (a, w, r, h) = (g.a, g.w, g.r, g.h);
    match a.wing {
        Wing::Biplane => {
            let lower = |f: f32| wing_at(a, f, side) - Vec3::Y * (h + r + 0.9 - (h - 0.7 * r));
            panel(
                wings,
                lower(0.),
                lower(0.92),
                (g.root_chord, g.tip_chord),
                thick,
                Vec3::Y,
            );
            for f in [0.35, 0.7] {
                let top = wing_at(a, f, side) - Vec3::X * g.root_chord * 0.4;
                let bottom = lower(f) - Vec3::X * g.root_chord * 0.4;
                dark.prism(bottom, top, 0.06);
            }
        }
        Wing::Parasol => {
            for x in [0., -g.root_chord * 0.6] {
                let top = wing_at(a, 0.12, side) + Vec3::X * x;
                dark.prism(Vec3::new(top.x, h + r * 0.9, side * r * 0.6), top, 0.06);
            }
        }
        Wing::High if !g.jet && w < 24. => {
            // Light and older high wings are braced by a strut.
            let top = wing_at(a, 0.5, side) - Vec3::X * g.root_chord * 0.5;
            dark.prism(Vec3::new(top.x, h - 0.7 * r, side * r * 0.9), top, 0.07);
        }
        _ => {}
    }
}

fn aircraft_engines(
    g: &AircraftGeom<'_>,
    paint: &mut Builder,
    dark: &mut Builder,
    metal: &mut Builder,
) {
    let (a, l, r, h) = (g.a, g.l, g.r, g.h);
    match a.engines {
        Engines::WingJets(_) | Engines::WingAndFin if a.wing != Wing::Delta => {
            let rn = if g.model == Model::B737Original {
                0.3 * r
            } else if a.engines == Engines::WingJets(4) {
                0.42 * r
            } else {
                0.5 * r
            };
            let stations: &[f32] = if matches!(a.engines, Engines::WingJets(4)) {
                &[0.4, 0.7]
            } else {
                &[0.34]
            };
            for side in [-1., 1.] {
                for &f in stations {
                    let le = wing_at(a, f, side);
                    let length = 3.6 * rn;
                    let c = Vec3::new(le.x + 0.15 * length, le.y - rn * 0.8, le.z);
                    aircraft_pod(paint, dark, c, rn, length);
                    metal.prism(
                        c + Vec3::Y * rn * 0.6,
                        le - Vec3::X * 0.2 * g.root_chord,
                        0.25,
                    );
                }
            }
            if a.engines == Engines::WingAndFin {
                let c = Vec3::new(-0.39 * l, h + r + 1.1 * rn, 0.);
                aircraft_pod(paint, dark, c, rn * 0.95, 3.6 * rn);
            }
        }
        Engines::WingJets(_) | Engines::WingAndFin => {
            // Concorde's paired nacelles under the delta.
            for side in [-1., 1.] {
                paint.cuboid(
                    Vec3::new(-0.22 * l, h - 0.62 * r - 0.7, side * (r + 1.9)),
                    Vec3::new(0.18 * l, 1.3, 2.6),
                    Quat::IDENTITY,
                );
            }
        }
        Engines::Rear(n) => aircraft_rear_engines(g, n, paint, dark, metal),
        Engines::Nose | Engines::Trimotor | Engines::WingProps(_) => {
            aircraft_prop_engines(g, paint, dark);
        }
    }
}

fn aircraft_rear_engines(
    g: &AircraftGeom<'_>,
    n: u8,
    paint: &mut Builder,
    dark: &mut Builder,
    metal: &mut Builder,
) {
    let (l, r, h, tall) = (g.l, g.r, g.h, g.tall);
    let rn = 0.4 * r;
    let x = -0.3 * l;
    for side in [-1., 1.] {
        let pairs: &[f32] = if n == 4 { &[-1.05, 1.05] } else { &[0.] };
        for &dy in pairs {
            let c = Vec3::new(x, h + 0.3 * r + dy * rn, side * (r + rn * 1.15));
            aircraft_pod(paint, dark, c, rn, 3.8 * rn);
            metal.prism(
                c - Vec3::Z * side * rn,
                c - Vec3::Z * side * (rn + 0.4 * r),
                0.2,
            );
        }
    }
    if n == 3 {
        aircraft_pod(
            paint,
            dark,
            Vec3::new(x - 0.02 * l, h + r * tall + rn * 0.4, 0.),
            rn * 0.85,
            3.4 * rn,
        );
    }
}

fn aircraft_prop_engines(g: &AircraftGeom<'_>, paint: &mut Builder, dark: &mut Builder) {
    let (a, l, r, h) = (g.a, g.l, g.r, g.h);
    for (i, hub) in propellers(a).into_iter().enumerate() {
        if i == 0 && matches!(a.engines, Engines::Nose | Engines::Trimotor) {
            // The nose engine is the front of the fuselage.
            continue;
        }
        let nacelle = 0.07 * a.prop as f32 + 0.35;
        let length = (0.09 * l).max(1.6);
        aircraft_pod(
            paint,
            dark,
            hub - Vec3::X * (length / 2. + 0.15),
            nacelle,
            length,
        );
    }
    if matches!(a.engines, Engines::Nose | Engines::Trimotor) {
        dark.prism(
            Vec3::new(0.5 * l, h - 0.15 * r, 0.),
            Vec3::new(0.5 * l + 0.25, h - 0.15 * r, 0.),
            0.18,
        );
    }
}

fn aircraft_gear(
    g: &AircraftGeom<'_>,
    gear: bool,
    paint: &mut Builder,
    dark: &mut Builder,
    metal: &mut Builder,
) {
    let (a, l, w, r, h) = (g.a, g.l, g.w, g.r, g.h);
    // Undercarriage, floats or hull floats.
    let fixed =
        matches!(a.gear, Gear::Tailwheel) || matches!(g.model, Model::Cessna172 | Model::Caravan);
    match a.gear {
        Gear::Floats => {
            for side in [-1., 1.] {
                let z = side * (0.12 * w).max(1.3);
                oval(
                    paint,
                    Vec3::new(0.03 * l, 0.35, z),
                    Vec3::new(0.38 * l, 0.35, 0.38),
                );
                for x in [0.15 * l, -0.08 * l] {
                    dark.prism(
                        Vec3::new(x, 0.6, z),
                        Vec3::new(x, h - 0.8 * r, side * r * 0.6),
                        0.07,
                    );
                }
            }
        }
        Gear::Hull => {
            for side in [-1., 1.] {
                let tip = wing_at(a, 0.8, side);
                oval(
                    paint,
                    Vec3::new(tip.x - 0.5, 0.25, tip.z),
                    Vec3::new(1.2, 0.3, 0.3),
                );
                dark.prism(
                    Vec3::new(tip.x - 0.5, 0.4, tip.z),
                    tip - Vec3::X * 0.5,
                    0.05,
                );
            }
        }
        _ if gear || fixed => aircraft_wheels(g, dark, metal),
        _ => {}
    }
}

fn aircraft_wheels(g: &AircraftGeom<'_>, dark: &mut Builder, metal: &mut Builder) {
    let (a, l, w, r, h) = (g.a, g.l, g.w, g.r, g.h);
    let wheel = ((h - r) * 0.42).clamp(0.25, 0.75);
    let (main_x, front_x, track) = if a.gear == Gear::Tailwheel {
        (0.2 * l, -0.46 * l, (0.11 * w).max(1.1))
    } else if a.wing == Wing::High {
        (-0.02 * l, 0.36 * l, 0.95 * r)
    } else {
        (-0.04 * l, 0.38 * l, (0.09 * w).max(r * 0.8))
    };
    for side in [-1., 1.] {
        let z = side * track;
        metal.prism(
            Vec3::new(main_x, h - 0.8 * r, z * 0.6),
            Vec3::new(main_x, wheel, z),
            wheel * 0.25,
        );
        oval(
            dark,
            Vec3::new(main_x, wheel, z),
            Vec3::new(wheel, wheel, wheel * 0.6),
        );
        if a.wake >= Wake::Heavy {
            oval(
                dark,
                Vec3::new(main_x - 2.5 * wheel, wheel, z),
                Vec3::new(wheel, wheel, wheel * 0.6),
            );
        }
    }
    let small = wheel * if a.gear == Gear::Tailwheel { 0.45 } else { 0.8 };
    let y = if a.gear == Gear::Tailwheel {
        h + 0.4 * r
    } else {
        h - 0.8 * r
    };
    metal.prism(
        Vec3::new(front_x, y, 0.),
        Vec3::new(front_x, small, 0.),
        small * 0.25,
    );
    oval(
        dark,
        Vec3::new(front_x, small, 0.),
        Vec3::new(small, small, small * 0.6),
    );
}

fn aircraft(model: Model, gear: bool) -> Mesh {
    let a = model.airframe();
    let (l, w, d) = (a.length as f32, a.span as f32, a.diameter as f32);
    let (root_chord, tip_chord) = wing_chords(&a);
    let g = AircraftGeom {
        model,
        a: &a,
        l,
        w,
        r: d / 2.,
        h: axis_height(&a),
        jet: is_jet(&a),
        tall: if a.deck >= 1. { 1.18 } else { 1. },
        root_chord,
        tip_chord,
    };
    let mut body = Builder::default();
    let mut paint = Builder::default();
    let mut dark = Builder::default();
    let mut metal = Builder::default();
    let mut wings = Builder::default();
    aircraft_fuselage(&g, &mut body, &mut paint, &mut dark);
    aircraft_tail(&g, &mut paint, &mut metal);
    aircraft_wings(&g, &mut wings, &mut paint, &mut dark, &mut metal);
    aircraft_engines(&g, &mut paint, &mut dark, &mut metal);
    aircraft_gear(&g, gear, &mut paint, &mut dark, &mut metal);
    coloured_mesh([
        (body, a.body),
        (paint, a.paint),
        (dark, [30, 40, 46]),
        (metal, [172, 179, 180]),
        (wings, if g.jet { [172, 179, 180] } else { a.body }),
    ])
}
fn buildings(r: &Strip) -> (f32, f32, f32) {
    let l = r.length as f32;
    let w = r.width as f32;
    let old = r.year < CalendarYear(1950);
    let len = if old { 38. } else { (l * 0.08).min(210.) };
    let height = if old { 7. } else { 15. };
    let z = if old { (w / 2. + 26.).max(94.) } else { 143. };
    (len, height, z)
}
fn pavement(r: &Strip) -> Mesh {
    let mut grass = Builder::default();
    let mut base = Builder::default();
    let mut lines = Builder::default();
    let mut hangars = Builder::default();
    let mut glass = Builder::default();
    let l = r.length as f32;
    let w = r.width as f32;
    let rect = |b: &mut Builder, x: f32, y: f32, z: f32, length: f32, width: f32| {
        let n = (length / 120.0_f32).ceil().max(1.) as usize;
        let step = length / n as f32;
        for i in 0..n {
            b.cuboid(
                Vec3::new(x - length / 2. + (i as f32 + 0.5) * step, y, z),
                Vec3::new(step, 0.03, width),
                Quat::IDENTITY,
            );
        }
    };
    rect(
        &mut grass,
        l / 2.,
        -0.045,
        0.,
        l + 80.,
        if r.heathrow_central() { 1540. } else { 315. },
    );
    rect(&mut base, l / 2., 0., 0., l, w);
    if r.heathrow_central() && r.primary {
        // The parallel strips enclose the old central area. T5 occupies
        // the western end only in the present layout.
        for z in [235., 1150., 1300.] {
            rect(&mut base, l / 2., 0., z, l * 0.91, 33.);
        }
        for x in [240., 1150., 1650., 2950., 3510.] {
            rect(&mut base, x, 0., 735., 30., 1460.);
        }
        for (x, z, width, depth) in aviation::heathrow_blocks(r.year) {
            rect(&mut base, x, 0., z, width + 170., depth + 135.);
            hangars.cuboid(
                Vec3::new(x, 10., z),
                Vec3::new(width, 20., depth),
                Quat::IDENTITY,
            );
            glass.cuboid(
                Vec3::new(x, 14., z),
                Vec3::new(width + 1., 6., depth + 1.),
                Quat::IDENTITY,
            );
            lines.cuboid(
                Vec3::new(x, 21., z),
                Vec3::new(width + 4., 2., depth + 4.),
                Quat::IDENTITY,
            );
            for j in -2..=2 {
                for sign in [-1., 1.] {
                    hangars.cuboid(
                        Vec3::new(x + sign * (width / 2. + 12.), 6., z + j as f32 * depth / 5.),
                        Vec3::new(24., 6., 6.),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    if r.surface == 0 {
        for side in [-1., 1.] {
            rect(&mut lines, l / 2., 0.035, side * (w / 2. - 1.), l, 0.65);
            for j in 0..5 {
                let z = side * (j as f32 + 1.) * w / 13.;
                for x in [24., l - 24.] {
                    rect(&mut lines, x, 0.04, z, 28., w / 23.);
                }
            }
        }
        for i in 1..(l / 60.) as usize {
            rect(&mut lines, i as f32 * 60., 0.04, 0., 28., 0.95);
        }
        rect(&mut base, l / 2., 0., 92., l * 0.88, 23.);
        rect(&mut base, l / 2., 0.003, 50., 155., 110.);
        for q in [0.08, 0.24, 0.5, 0.76, 0.92] {
            rect(&mut base, l * q, 0., 47., 23., 96.);
        }
    }
    if r.primary {
        let old = r.year < CalendarYear(1950);
        let (len, height, z) = buildings(r);
        rect(&mut base, l / 2., 0., z - 30., len * 2., 90.);
        for i in -1..=1 {
            let x = l / 2. + i as f32 * len * 0.72;
            hangars.cuboid(
                Vec3::new(x, height / 2., z),
                Vec3::new(len * 0.6, height, 28.),
                Quat::IDENTITY,
            );
            glass.cuboid(
                Vec3::new(x, height * 0.47, z - 14.),
                Vec3::new(len * 0.53, height * 0.7, 0.4),
                Quat::IDENTITY,
            );
        }
        if !old {
            let x = l / 2. + len * 1.12;
            hangars.cuboid(Vec3::new(x, 16., z), Vec3::new(8., 32., 8.), Quat::IDENTITY);
            glass.cuboid(
                Vec3::new(x, 33., z),
                Vec3::new(15., 5., 15.),
                Quat::IDENTITY,
            );
            lines.cuboid(
                Vec3::new(x, 36., z),
                Vec3::new(16., 1., 16.),
                Quat::IDENTITY,
            );
        }
    }
    let mut mesh = coloured_mesh([
        (
            base,
            if r.surface == 1 {
                [117, 131, 74]
            } else {
                [75, 80, 84]
            },
        ),
        (grass, [108, 131, 73]),
        (lines, [242, 238, 212]),
        (hangars, [183, 177, 160]),
        (glass, [49, 72, 80]),
    ]);
    // The anchor follows the tangent at the strip midpoint. Bend the mesh
    // back to the sphere so wheels meet the threshold on long runways.
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in vertices.iter_mut() {
            p[1] -= curvature_drop_m(f64::from(p[0] - l * 0.5).hypot(p[2] as f64)) as f32;
        }
    }
    mesh
}

#[derive(Default)]
struct Scene {
    grid: Weak<RegionGrid>,
    airports: Vec<Airport>,
    /// Each nearby airport's schedules for the days around now.
    schedules: HashMap<(usize, i64), DaySchedule>,
    ground: HashMap<(usize, usize), Entity>,
    planes: HashMap<(usize, i64), Entity>,
    rotor: Option<Handle<Mesh>>,
    fleet: HashMap<(Model, bool), Handle<Mesh>>,
    material: Option<Handle<StandardMaterial>>,
}
#[derive(Component)]
pub(crate) struct Propeller;
/// An aircraft on its stand: its propellers stand still.
#[derive(Component)]
struct Parked;
pub(crate) fn propeller() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(Vec3::ZERO, Vec3::new(0.08, 2.25, 0.13), Quat::IDENTITY);
    coloured_mesh([(b, [48, 40, 34])])
}
/// Occupied gates are separate from moving aircraft. Stable negative keys
/// keep the same models as the camera leaves and returns.
fn stands(airport: &Airport, r: &Strip) -> Vec<Flight> {
    let mut planes = Vec::new();
    if !r.primary || r.surface == 2 {
        return planes;
    }
    let mut park = |x: f32, z: f32, side: f64, wide: bool| {
        let index = planes.len() as u64;
        let Some(model) = airport.parked(index, wide) else {
            return;
        };
        let p = r.point(x as f64, z as f64);
        planes.push(Flight {
            slot: i64::MIN + index as i64,
            strip: 0,
            model,
            position: DVec3::new(p.x, r.height, p.y),
            yaw: -r.dir.y.atan2(r.dir.x) + if side > 0. { std::f64::consts::PI } else { 0. },
            pitch: 0.,
            bank: 0.,
            gear: 1.,
            parked: true,
        });
    };
    if r.heathrow_central() {
        for (n, (x, z, w, d)) in aviation::heathrow_blocks(r.year).enumerate() {
            for j in -2..=2 {
                let side = if (n as i32 + j) % 2 == 0 { 1. } else { -1. };
                let wide = d > 390. && j % 2 == 0;
                park(
                    x + side as f32 * (w / 2. + if wide { 63. } else { 46. }),
                    z + j as f32 * d / 5.,
                    side,
                    wide,
                );
            }
        }
    } else if r.year < CalendarYear(1950) {
        park(r.length as f32 / 2. - 33., buildings(r).2 - 29., 1., false);
    } else if airport.daily > 12. {
        for side in [-1., 1.] {
            park(
                r.length as f32 / 2. + side as f32 * buildings(r).0 * 0.72,
                111.,
                side,
                false,
            );
        }
    }
    planes
}

/// Turns the propellers of the planes that are not parked.
fn spin_propellers(
    time: Res<Time<Virtual>>,
    mut props: Query<(&mut Transform, &ChildOf), With<Propeller>>,
    parked: Query<(), With<Parked>>,
) {
    for (mut t, plane) in &mut props {
        if !parked.contains(plane.parent()) {
            t.rotation = Quat::from_rotation_x((time.elapsed_secs_f64() * 42.) as f32);
        }
    }
}

fn sync(
    mut commands: Commands,
    (scene, fly): (Option<Res<TerrainScene>>, FlyEye),
    time: Res<Time<Virtual>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut state: Local<Scene>,
    mut obstacles: ResMut<AirportObstacles>,
) {
    let fly = fly.spot();
    obstacles.0.clear();
    let s = &mut *state;
    if scene
        .as_ref()
        .is_none_or(|v| !s.grid.ptr_eq(&Arc::downgrade(&v.grid)))
    {
        s.enter(scene.as_deref(), &mut commands);
    }
    let Some(fly) = fly else { return };
    let now = time.elapsed_secs_f64();
    let today = (now / DAY).floor() as i64;
    s.schedules
        .retain(|&(_, day), _| (today - 1..=today + 1).contains(&day));
    let material = s
        .material
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                cull_mode: None,
                perceptual_roughness: 0.78,
                ..default()
            })
        })
        .clone();
    let mut out = Out {
        commands: &mut commands,
        meshes: &mut meshes,
        material,
        obstacles: &mut obstacles.0,
        eye: fly.pos_m.xz(),
    };
    let mut old = std::mem::take(&mut s.planes);
    let airports = std::mem::take(&mut s.airports);
    for (ai, airport) in airports.iter().enumerate() {
        let near = airport
            .strips
            .iter()
            .map(|r| r.distance(out.eye))
            .fold(f64::INFINITY, f64::min);
        for (i, r) in airport.strips.iter().enumerate() {
            s.pave((ai, i), r, &mut out);
        }
        if near <= 24000. {
            s.fly(ai, airport, (today, now), &mut out, &mut old);
        }
    }
    s.airports = airports;
    for e in old.into_values() {
        out.commands.entity(e).despawn();
    }
}

/// What the airports' sync writes this frame, and the fly's place (m, region-local).
struct Out<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    obstacles: &'a mut Vec<Obstacle>,
    eye: DVec2,
}

impl Scene {
    /// Forgets the drawn airfields and takes the airports of `scene`'s region, if any.
    fn enter(&mut self, scene: Option<&TerrainScene>, commands: &mut Commands) {
        for id in self
            .ground
            .drain()
            .map(|(_, e)| e)
            .chain(self.planes.drain().map(|(_, e)| e))
        {
            commands.entity(id).despawn();
        }
        self.airports.clear();
        self.schedules.clear();
        self.fleet.clear();
        self.grid = Weak::new();
        let Some(v) = scene else {
            self.rotor = None;
            self.material = None;
            return;
        };
        self.grid = Arc::downgrade(&v.grid);
        self.airports = aviation::airports(&v.grid.spec);
    }

    /// Draws strip `key` within 14 km and inside the region, with its buildings' obstacles
    /// near the fly; drops it otherwise.
    fn pave(&mut self, key: (usize, usize), r: &Strip, out: &mut Out) {
        let dist = r.distance(out.eye);
        if dist > 14000. || !r.inside() {
            if let Some(e) = self.ground.remove(&key) {
                out.commands.entity(e).despawn();
            }
            return;
        }
        if r.surface == 2 {
            return;
        }
        let e = *self.ground.entry(key).or_insert_with(|| {
            out.commands
                .spawn((
                    Mesh3d(out.meshes.add(pavement(r))),
                    MeshMaterial3d(out.material.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    Transform::from_rotation(Quat::from_rotation_y(-r.dir.y.atan2(r.dir.x) as f32)),
                ))
                .id()
        });
        if r.primary && dist < 2100. {
            building_obstacles(r, out.eye, out.obstacles);
        }
        out.commands.entity(e).insert(strip_pose(r, out.eye));
    }

    /// Schedules airport `ai` round `today` and draws its flights and parked planes near the
    /// fly at `now` (s).
    fn fly(
        &mut self,
        ai: usize,
        airport: &Airport,
        (today, now): (i64, f64),
        out: &mut Out,
        old: &mut HashMap<(usize, i64), Entity>,
    ) {
        for day in today - 1..=today + 1 {
            self.schedules
                .entry((ai, day))
                .or_insert_with(|| airport.schedule(day));
        }
        let days: Vec<&DaySchedule> = (today - 1..=today + 1)
            .filter_map(|day| self.schedules.get(&(ai, day)))
            .collect();
        let parked = airport
            .strips
            .iter()
            .filter(|r| r.distance(out.eye) < 12500.)
            .flat_map(|r| stands(airport, r));
        let flights: Vec<Flight> = airport
            .flights(&days, now)
            .into_iter()
            .chain(parked)
            .collect();
        for f in flights {
            self.show_plane(ai, &f, out, old);
        }
    }

    /// Draws flight `f` within 11 km of the fly, reusing its entity from `old`.
    fn show_plane(
        &mut self,
        ai: usize,
        f: &Flight,
        out: &mut Out,
        old: &mut HashMap<(usize, i64), Entity>,
    ) {
        let d = f.position.xz().distance(out.eye);
        if d > 11000. {
            return;
        }
        let frame = f.model.airframe();
        if d < 100. {
            plane_obstacles(f, &frame, out.obstacles);
        }
        let key = (ai, f.slot);
        let mesh = self
            .fleet
            .entry((f.model, f.gear > 0.5))
            .or_insert_with(|| out.meshes.add(aircraft(f.model, f.gear > 0.5)))
            .clone();
        let id = match old.remove(&key) {
            Some(id) => id,
            None => self.spawn_plane(&frame, out),
        };
        let rot = Quat::from_rotation_y(f.yaw as f32)
            * Quat::from_rotation_z(f.pitch as f32)
            * Quat::from_rotation_x(f.bank as f32);
        out.commands.entity(id).insert((
            Mesh3d(mesh),
            ScatterAnchor {
                local_m: f.position + DVec3::Y * (0.12 - curvature_drop_m(d)),
            },
            Transform::from_rotation(rot),
        ));
        // Planes on the move sound their engines: full in the air, quieter taxiing with the gear
        // down. On their stands they shut them off.
        let mut plane = out.commands.entity(id);
        if f.parked {
            plane
                .insert(Parked)
                .remove::<(crate::audio::SoundLoop, Spottable)>();
        } else {
            plane
                .insert((
                    crate::audio::SoundLoop {
                        voice: engine_voice(&frame, f.gear),
                        at_m: f.position,
                    },
                    Spottable::new(Find::aircraft(f.model), frame.length as f32),
                ))
                .remove::<Parked>();
        }
        self.planes.insert(key, id);
    }

    /// A new plane, with its propellers when it has them.
    fn spawn_plane(&mut self, frame: &Airframe, out: &mut Out) -> Entity {
        let material = out.material.clone();
        let mut plane = out.commands.spawn((
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        let hubs = propellers(frame);
        if !hubs.is_empty() {
            let rotor = self
                .rotor
                .get_or_insert_with(|| out.meshes.add(propeller()))
                .clone();
            let scale = frame.prop as f32 / 2.25;
            plane.with_children(|parent| {
                for hub in hubs {
                    parent.spawn((
                        Propeller,
                        Mesh3d(rotor.clone()),
                        MeshMaterial3d(material.clone()),
                        RenderLayers::layer(TERRAIN_LAYER),
                        Transform::from_translation(hub).with_scale(Vec3::splat(scale)),
                    ));
                }
            });
        }
        plane.id()
    }
}

/// The terminal blocks (and Heathrow's) the fly can hit within 200 m of `eye`.
fn building_obstacles(r: &Strip, eye: DVec2, obstacles: &mut Vec<Obstacle>) {
    let (len, height, z) = buildings(r);
    let mut block = |x: f32, z: f32, length: f32, height: f32, width: f32| {
        let p = r.point(f64::from(x), f64::from(z));
        if p.distance(eye) < 200. {
            obstacles.push(Obstacle::OrientedBox {
                centre_m: DVec3::new(p.x, r.height + f64::from(height) / 2., p.y),
                half_m: Vec3::new(length, height, width) * 0.5,
                yaw: -r.dir.y.atan2(r.dir.x) as f32,
            });
        }
    };
    if r.heathrow_central() {
        for (x, z, w, d) in aviation::heathrow_blocks(r.year) {
            block(x, z, w, 22., d);
        }
    }
    for j in -1..=1 {
        block(
            r.length as f32 * 0.5 + j as f32 * len * 0.72,
            z,
            len * 0.6,
            height,
            28.,
        );
    }
    if r.year >= CalendarYear(1950) {
        block(r.length as f32 * 0.5 + len * 1.12, z, 9., 36., 9.);
    }
}

/// A strip's anchor and pose: tilted with the curve of the Earth seen from `eye`.
fn strip_pose(r: &Strip, eye: DVec2) -> (ScatterAnchor, Transform) {
    let center = r.point(r.length * 0.5, 0.);
    let slope = (center - eye).dot(r.dir) / timefly_core::region::frame::EARTH_RADIUS_M;
    let cross = (center - eye).dot(r.dir.perp()) / timefly_core::region::frame::EARTH_RADIUS_M;
    let height = r.height + 0.09 - curvature_drop_m(center.distance(eye)) + r.length * 0.5 * slope;
    (
        ScatterAnchor {
            local_m: DVec3::new(r.a.x, height, r.a.y),
        },
        Transform::from_rotation(
            Quat::from_rotation_y(-r.dir.y.atan2(r.dir.x) as f32)
                * Quat::from_rotation_z(-slope as f32)
                * Quat::from_rotation_x(cross as f32),
        ),
    )
}

/// A plane's fuselage and wing boxes, for a fly within 100 m.
fn plane_obstacles(f: &Flight, frame: &Airframe, obstacles: &mut Vec<Obstacle>) {
    let (length, span) = (frame.length, frame.span);
    let h = axis_height(frame) as f64;
    let centre_m = f.position + DVec3::Y * h;
    for half_m in [
        Vec3::new(
            length as f32 * 0.48,
            frame.diameter as f32 * 0.55,
            frame.diameter as f32 * 0.55,
        ),
        Vec3::new(length as f32 * 0.09, 0.45, span as f32 * 0.5),
    ] {
        obstacles.push(Obstacle::OrientedBox {
            centre_m,
            half_m,
            yaw: f.yaw as f32,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over Heathrow's terminals: the strips, the planes about and the terminal blocks to hit.
    #[test]
    fn sync_draws_the_field_round_the_fly_and_drops_it_on_leaving() {
        use crate::fly_camera::FlyState;
        use crate::terrain::testkit::{region, scene_app};
        let grid = region(51.47, -0.4543, 2026, |_, _| 25.);
        let mut app = scene_app(&grid);
        app.init_resource::<AirportObstacles>()
            .add_systems(Update, sync);
        app.update();
        let airports = aviation::airports(&grid.spec);
        let strip = airports
            .iter()
            .flat_map(|a| &a.strips)
            .find(|r| r.key == "EGLL" && r.primary)
            .unwrap();
        let p = strip.point(strip.length * 0.5, f64::from(buildings(strip).2));
        app.init_resource::<FlyState>();
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(p.x, 60., p.y);
        for _ in 0..3 {
            app.update();
        }
        let drawn = |app: &mut App| {
            app.world_mut()
                .query_filtered::<(), (With<MeshMaterial3d<StandardMaterial>>, With<ScatterAnchor>)>()
                .iter(app.world())
                .count()
        };
        let strips = airports
            .iter()
            .flat_map(|a| &a.strips)
            .filter(|r| r.inside() && r.surface != 2 && r.distance(p) <= 14000.)
            .count();
        let shown = drawn(&mut app);
        assert!(shown > strips, "{shown} drawn, {strips} strips: planes too");
        assert!(!app.world().resource::<AirportObstacles>().0.is_empty());
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(drawn(&mut app), 0);
    }
    #[test]
    fn built_meshes_are_finite() {
        for m in Model::ALL {
            for gear in [true, false] {
                let mesh = aircraft(m, gear);
                assert!(mesh.count_vertices() > 100, "{m:?}");
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!()
                };
                assert!(p.iter().flatten().all(|v| v.is_finite()), "{m:?}");
                // Nothing sinks through the ground except a flying-boat hull.
                let lowest = p.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
                assert!(
                    lowest > -0.05 || m.airframe().gear == Gear::Hull,
                    "{m:?} {lowest}"
                );
                let a = m.airframe();
                let longest = p.iter().map(|v| v[0].abs()).fold(0., f32::max);
                assert!(longest < a.length as f32 * 0.55 + 0.5, "{m:?} {longest}");
                let widest = p.iter().map(|v| v[2].abs()).fold(0., f32::max);
                assert!(widest < a.span as f32 * 0.5 + 1., "{m:?} {widest}");
            }
        }
    }
    #[test]
    fn jets_roar_props_drone_and_small_planes_sound_higher() {
        use crate::audio::Cue;
        let a320 = engine_voice(&Model::A320.airframe(), 0.);
        let cessna = engine_voice(&Model::Cessna172.airframe(), 0.);
        let b747 = engine_voice(&Model::B747.airframe(), 0.);
        assert_eq!(a320.cue, Cue::JetEngine);
        assert_eq!(cessna.cue, Cue::PropPlane);
        assert!(b747.rate < a320.rate && cessna.rate > 1.);
        let taxiing = engine_voice(&Model::A320.airframe(), 1.);
        assert!(taxiing.level_db < a320.level_db);
    }
    #[test]
    fn propellers_turn_only_on_propeller_types() {
        for m in Model::ALL {
            let a = m.airframe();
            assert_eq!(propellers(&a).is_empty(), a.prop == 0., "{m:?}");
        }
        assert_eq!(propellers(&Model::FordTrimotor.airframe()).len(), 3);
        assert_eq!(propellers(&Model::Atr72.airframe()).len(), 2);
    }
    #[test]
    fn runway_and_grass_meshes() {
        use timefly_core::{
            deep_time::YearsBp,
            geo::{geo_to_render, latlon_to_geo},
            region::grid::RegionSpec,
        };
        for age in [97., 35., 0.] {
            let r = aviation::strips(&RegionSpec::new(
                geo_to_render(latlon_to_geo(51.47, -0.46)),
                YearsBp(age),
                7,
            ));
            assert!(!r.is_empty());
            for strip in r {
                assert!(pavement(&strip).count_vertices() > 0);
            }
        }
    }
    #[test]
    fn enter_none_clears_cached_handles() {
        let mut world = World::new();
        let mut scene = Scene::default();
        scene.fleet.insert((Model::A320, true), Handle::default());
        scene.rotor = Some(Handle::default());
        scene.material = Some(Handle::default());
        scene.enter(None, &mut world.commands());
        assert!(scene.fleet.is_empty());
        assert!(scene.rotor.is_none());
        assert!(scene.material.is_none());
    }
}
