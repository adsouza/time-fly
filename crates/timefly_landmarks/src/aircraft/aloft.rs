//! The same airframes in the air: wheels up, wings spread and rotors turning.
use super::*;
use timefly_core::aviation::warplanes::Warplane;

/// An aircraft in flight, its nose along `+x`, about a point on its own axis.
pub struct Aloft {
    pub model: Model,
    /// Its rotors and propellers, each to be turned about its own axis.
    pub spinners: Vec<Spinner>,
}

/// Blades drawn about their hub.
pub struct Spinner {
    pub hub: Vec3,
    pub axis: Vec3,
    /// From the hub to the blades' tips (m).
    pub radius: f32,
    pub model: Model,
}

fn airframe(class: Warplane) -> &'static Airframe {
    use aeroplanes as jets;
    use helicopters as helis;
    match class {
        Warplane::Skyraider => &jets::SKYRAIDER,
        Warplane::Chickasaw => &helis::CHICKASAW,
        Warplane::Skywarrior => &jets::SKYWARRIOR,
        Warplane::Talon => &jets::TALON,
        Warplane::Skyhawk => &jets::SKYHAWK,
        Warplane::Phantom => &jets::PHANTOM,
        Warplane::Crusader => &jets::CRUSADER,
        Warplane::MiG21 => &jets::MIG_21,
        Warplane::Intruder => &jets::INTRUDER,
        Warplane::Tracker => &jets::TRACKER,
        Warplane::Tracer => &jets::TRACER,
        Warplane::Seaguard => &helis::SEAGUARD,
        Warplane::Huey => &helis::HUEY,
        Warplane::Cobra => &helis::COBRA,
        Warplane::Tomcat => &jets::TOMCAT,
        Warplane::Falcon => &jets::FALCON,
        Warplane::Kfir => &jets::KFIR,
        Warplane::Mb339 => &jets::MB_339,
    }
}

/// Wings that stand folded or swept back on the deck, spread for flight: which of the airframe's
/// panels they replace.
fn spread(class: Warplane) -> (std::ops::Range<usize>, &'static [Panel]) {
    /// The outer wings of the Tracker and the Tracer, which fold over the cabin or along it.
    const OUTER: &[Panel] = &[wing(
        Ink::Skin,
        [1.5, -1.2, 3.05, 3.9],
        [0.8, -0.6, 3.25, 11.05],
        0.24,
    )];
    /// The Tomcat's gloves, and its wings swung forward.
    const FORWARD: &[Panel] = &[
        wing(
            Ink::Skin,
            [3.8, -3.4, 2.15, 1.2],
            [0.9, -2.8, 2.15, 3.2],
            0.24,
        ),
        wing(
            Ink::Skin,
            [0.9, -2.2, 2.15, 3.2],
            [-1.5, -2.9, 2.1, 9.75],
            0.2,
        ),
    ];
    match class {
        Warplane::Tracker => (1..3, OUTER),
        Warplane::Tracer => (1..2, OUTER),
        Warplane::Tomcat => (0..1, FORWARD),
        _ => (0..0, &[]),
    }
}

/// How far a turning main rotor's tips ride above its hub, for each metre of blade.
const CONING: f32 = 0.07;

/// An aircraft of this class in flight. A helicopter keeps its wheels or skids down.
pub fn aloft(class: Warplane, paint: [[u8; 3]; 3]) -> Aloft {
    let craft = airframe(class);
    let mut d = Draw {
        m: Model::default(),
        lod: Lod::Full,
        paint,
    };
    d.body(craft);
    let (stowed, wings) = spread(class);
    let kept = craft.panels.iter().enumerate();
    let kept = kept.filter(|(i, _)| !stowed.contains(i)).map(|(_, p)| p);
    for panel in kept.chain(wings) {
        d.panel(panel, false);
    }
    d.fittings(craft);
    if !craft.rotors.is_empty() {
        d.gear(&craft.gear);
    }
    let axis_y = axis_height(craft);
    d.m.raise(-axis_y);
    let rotors = craft.rotors.iter().map(|r| {
        let hub = Vec3::from(r.hub);
        d.m.part(DARK).prism(
            hub - Vec3::Y * (r.shaft + axis_y),
            hub - Vec3::Y * axis_y,
            0.16,
        );
        rotor(r, paint)
    });
    let mut spinners: Vec<Spinner> = rotors.collect();
    spinners.extend(craft.screws.iter().map(|s| screw(s, paint)));
    for s in &mut spinners {
        s.hub.y -= axis_y;
    }
    Aloft {
        model: d.m,
        spinners,
    }
}

/// The height of the fullest part of the body's middle over the wheels, about which it rolls.
fn axis_height(craft: &Airframe) -> f32 {
    craft
        .body
        .iter()
        .flat_map(|(_, sections)| *sections)
        .max_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])))
        .map_or(0., |s| s[1])
}

fn rotor(r: &Rotor, paint: Paint) -> Spinner {
    let radius = r.blades.iter().map(|b| b[1]).fold(0., f32::max);
    let mut m = Model::default();
    oval(m.part(DARK), Vec3::ZERO, Vec3::new(0.45, 0.14, 0.45));
    let n = r.blades.len();
    for i in 0..n {
        let way = Vec2::from_angle(TAU * i as f32 / n as f32);
        let to = |t: f32| (way * (radius * t)).extend(CONING * radius * t).xzy();
        let across = (way.perp() * r.chord / 2.).extend(0.).xzy();
        for (from, till, ink) in [(0., 0.93, Ink::Own(DARK)), (0.93, 1., r.tips)] {
            blade(m.part(ink.of(&paint)), [to(from), to(till)], across);
        }
    }
    Spinner {
        hub: r.hub.into(),
        axis: Vec3::Y,
        radius,
        model: m,
    }
}

fn screw(s: &Screw, paint: Paint) -> Spinner {
    let mut d = Draw {
        m: Model::default(),
        lod: Lod::Full,
        paint,
    };
    d.screw(&Screw { hub: [0.; 3], ..*s });
    Spinner {
        hub: s.hub.into(),
        axis: match s.facing {
            Facing::Side => Vec3::Z,
            Facing::Ahead => Vec3::X,
        },
        radius: s.radius,
        model: d.m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAINT: Paint = [[200, 200, 200], [40, 60, 120], [60, 60, 60]];

    fn reach(m: &Model) -> (Vec3, Vec3) {
        m.triangles()
            .flatten()
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    #[test]
    fn each_class_has_its_published_size() {
        let mut off = Vec::new();
        for class in Warplane::all() {
            let frame = class.frame();
            let a = aloft(class, PAINT);
            let (lo, hi) = reach(&a.model);
            let main = a.spinners.iter().find(|s| s.axis == Vec3::Y);
            let span = main.map_or(hi.z - lo.z, |r| 2. * r.radius);
            for (what, drawn, told) in [
                ("length", hi.x - lo.x, frame.length as f32),
                ("span", span, frame.span as f32),
            ] {
                if (drawn / told - 1.).abs() > 0.06 {
                    off.push(format!("{class:?}: {what} {drawn}, not {told}"));
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    #[test]
    fn aeroplanes_fly_with_their_wheels_up_and_helicopters_with_theirs_down() {
        for class in Warplane::all() {
            let craft = airframe(class);
            let axis = axis_height(craft);
            let wheels = reach(&aloft(class, PAINT).model).0.y < 0.15 - axis;
            assert_eq!(wheels, !craft.rotors.is_empty(), "{class:?}");
        }
    }

    #[test]
    fn blades_clear_the_airframe_they_turn_on() {
        let mut struck = Vec::new();
        for class in Warplane::all() {
            let a = aloft(class, PAINT);
            for s in &a.spinners {
                assert!(s.radius > 0.4, "{class:?}");
                let (lo, hi) = reach(&s.model);
                assert!(
                    hi.max(-lo).max_element() < s.radius * 1.1 + 0.2,
                    "{class:?}"
                );
                if s.axis == Vec3::Y {
                    // Nothing of the cabin or the tail stands in the disc.
                    let hit = a.model.triangles().flatten().filter(|p| {
                        let out = (*p - s.hub).xz().length();
                        out > 0.6 && out < s.radius && p.y > s.hub.y + CONING * out - 0.05
                    });
                    let worst = hit.max_by(|a, b| a.y.total_cmp(&b.y));
                    struck
                        .extend(worst.map(|p| format!("{class:?}: {p} by {} {}", s.hub, s.radius)));
                }
            }
        }
        assert!(struck.is_empty(), "{struck:#?}");
    }
}
