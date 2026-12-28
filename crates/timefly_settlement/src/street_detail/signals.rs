//! Traffic signals: their poles and heads, and apart from them the lamps, which change where a
//! bus comes to them ([`timefly_core::transport::buses::lights`]).
use super::*;
use timefly_core::transport::buses::lights::Light;

pub(super) const MAST_POLE: [u8; 3] = [118, 122, 120];
pub(super) const HEAD: [u8; 3] = [24, 24, 24];
pub(super) const NA_HEAD: [u8; 3] = [196, 160, 40];
const GREEN: [u8; 3] = [40, 190, 90];
const AMBER: [u8; 3] = [240, 160, 30];
const UNLIT_RED: [u8; 3] = [44, 22, 22];
const UNLIT_AMBER: [u8; 3] = [44, 36, 20];
const UNLIT_GREEN: [u8; 3] = [20, 38, 26];

/// One head of a signal: its middle, the way it faces (yaw), and whether it is for people on
/// foot or lies on its side.
#[derive(Copy, Clone, Debug)]
struct Head {
    centre: Vec3,
    face: f32,
    walkers: bool,
    horizontal: bool,
}

/// The heads of a signal whose pole stands at `at`: hanging along its arm, or on the post.
fn heads(
    at: Vec3,
    arm: f32,
    reach: f32,
    faces: &[f32],
    pedestrian: &[f32],
    style: Style,
) -> impl Iterator<Item = Head> {
    let horizontal = style.mounting() == Mounting::Horizontal;
    let count = faces.len().max(1) as f32;
    let vehicles = faces.iter().enumerate().map(move |(k, &face)| {
        let base = if reach > 0.0 {
            let along = reach * (0.45 + 0.4 * k as f32 / count);
            let drop = if horizontal { 0.6 } else { 0.85 };
            at + Vec3::Y * (tall(reach) - drop) + heading(arm) * along
        } else {
            at + Vec3::Y * 2.6
        };
        Head {
            centre: base + heading(face) * 0.15,
            face,
            walkers: false,
            horizontal,
        }
    });
    let walkers = pedestrian.iter().map(move |&face| Head {
        centre: at + Vec3::Y * 2.3 + heading(face) * 0.14,
        face,
        walkers: true,
        horizontal: false,
    });
    vehicles.chain(walkers)
}

/// How high (m) a signal's pole is.
fn tall(reach: f32) -> f32 {
    if reach > 0.0 { 6.0 } else { 3.6 }
}

/// A signal's pole, its arm and its heads, without their lamps.
pub(super) fn poles(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    arm: f32,
    reach: f32,
    faces: &[f32],
    pedestrian: &[f32],
    style: Style,
) {
    let mast = style.mounting() == Mounting::MastArms;
    let pole = out.entry(if mast { MAST_POLE } else { POLE }).or_default();
    let top = at + Vec3::Y * tall(reach);
    if reach > 0.0 {
        let root = top - Vec3::Y * 0.3;
        pole.prism(at - Vec3::Y * 0.3, top, 0.12);
        pole.prism(root, root + heading(arm) * reach, 0.07);
    } else {
        pole.prism(at - Vec3::Y * 0.3, top, 0.06);
    }
    for head in heads(at, arm, reach, faces, pedestrian, style) {
        head.housing(out, mast);
    }
}

impl Head {
    fn housing(self, out: &mut HashMap<[u8; 3], Builder>, mast: bool) {
        let rot = turn(self.face);
        let size = match (self.walkers, self.horizontal) {
            (true, _) => Vec3::new(0.2, 0.55, 0.3),
            (_, true) => Vec3::new(0.25, 0.35, 1.1),
            _ => Vec3::new(0.25, 1.0, 0.35),
        };
        if self.walkers || !mast {
            out.entry(HEAD).or_default().cuboid(self.centre, size, rot);
            return;
        }
        // Split North American yellow housings so the rear half reads as a matte dark
        // backplate rather than a solid yellow slab when viewed from behind.
        let half = size.with_x(size.x * 0.5);
        let quarter = heading(self.face) * (half.x * 0.5);
        for (colour, centre) in [
            (NA_HEAD, self.centre + quarter),
            (HEAD, self.centre - quarter),
        ] {
            out.entry(colour).or_default().cuboid(centre, half, rot);
        }
    }

    /// Its lamps, moved by `shift`, showing `light`.
    fn lamps(self, out: &mut HashMap<[u8; 3], Builder>, shift: Vec3, light: Light) {
        let rot = turn(self.face);
        let red = if matches!(light, Light::Red | Light::RedAmber) {
            RED
        } else {
            UNLIT_RED
        };
        let green = if light == Light::Green {
            GREEN
        } else {
            UNLIT_GREEN
        };
        let mut lamp = |colour, forward: f32, (across, up): (f32, f32), size: f32| {
            let at = self.centre + shift + rot * Vec3::new(forward, up, across);
            let size = Vec3::new(0.03, size, size);
            out.entry(colour).or_default().cuboid(at, size, rot);
        };
        if self.walkers {
            // Walk or don't walk, never both.
            let red = if light == Light::Green {
                UNLIT_RED
            } else {
                RED
            };
            lamp(red, 0.11, (0.0, 0.12), 0.18);
            lamp(green, 0.11, (0.0, -0.12), 0.18);
            return;
        }
        let amber = if matches!(light, Light::Amber | Light::RedAmber) {
            AMBER
        } else {
            UNLIT_AMBER
        };
        for (colour, offset) in [(red, 0.32), (amber, 0.0), (green, -0.32)] {
            let place = if self.horizontal {
                (-offset, 0.0)
            } else {
                (0.0, offset)
            };
            lamp(colour, 0.14, place, 0.2);
        }
    }
}

/// The meshes of the lamps of the signals among `pieces`, relative to `origin` (region-local,
/// metres), one per colour. `light` says what a signal at a place shows to those it faces, given
/// the line it faces along; where it says nothing the signal keeps a colour of its own.
pub fn lamps(
    pieces: &[Piece],
    origin: DVec2,
    light: impl Fn(DVec2, DVec2) -> Option<Light>,
) -> HashMap<[u8; 3], Builder> {
    let mut out = HashMap::new();
    let shift = -Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    for piece in pieces {
        let Piece::Signal {
            at,
            arm,
            reach,
            faces,
            pedestrian,
            style,
        } = piece
        else {
            continue;
        };
        for head in heads(*at, *arm, *reach, faces, pedestrian, *style) {
            let facing = heading(head.face).as_dvec3();
            let seen = light(at.as_dvec3().xz(), facing.xz());
            head.lamps(&mut out, shift, seen.unwrap_or(resting(*at, head.face)));
        }
    }
    out
}

/// What a signal at `at` facing `face` shows where no bus comes: one axis has green while the
/// one across has red, by the ground it stands on.
fn resting(at: Vec3, face: f32) -> Light {
    let [x, z] = [at.x, at.z].map(|v| (v / 24.0).floor() as i32);
    let hash = x.wrapping_mul(0x9E37_79B9_u32 as i32) ^ z.wrapping_mul(0x85EB_CA6B_u32 as i32);
    let ew_green = (hash & 1) == 0;
    let facing_ew = face.cos().abs() >= face.sin().abs();
    if facing_ew == ew_green {
        Light::Green
    } else {
        Light::Red
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(faces: Vec<f32>, pedestrian: Vec<f32>, style: Style) -> [Piece; 1] {
        [Piece::Signal {
            at: Vec3::new(300.0, 7.0, -40.0),
            arm: 0.5,
            reach: if style.mounting() == Mounting::Posts {
                0.0
            } else {
                4.0
            },
            faces,
            pedestrian,
            style,
        }]
    }

    fn colours(pieces: &[Piece], light: Light) -> Vec<[u8; 3]> {
        let mut lit: Vec<_> = lamps(pieces, DVec2::ZERO, |_, _| Some(light))
            .into_keys()
            .collect();
        lit.sort_unstable();
        lit
    }

    #[test]
    fn lamps_show_the_light_they_are_given() {
        let sorted = |mut c: [[u8; 3]; 3]| {
            c.sort_unstable();
            c.to_vec()
        };
        for style in [0, 2, 4].map(Style) {
            let head = signal(vec![0.0], vec![], style);
            for (light, lit) in [
                (Light::Red, [RED, UNLIT_AMBER, UNLIT_GREEN]),
                (Light::RedAmber, [RED, AMBER, UNLIT_GREEN]),
                (Light::Green, [UNLIT_RED, UNLIT_AMBER, GREEN]),
                (Light::Amber, [UNLIT_RED, AMBER, UNLIT_GREEN]),
            ] {
                assert_eq!(colours(&head, light), sorted(lit), "{light:?}");
            }
        }
        // People on foot get red while the traffic along their way changes.
        let walk = signal(vec![], vec![0.0], Style(0));
        assert!(colours(&walk, Light::Green).contains(&GREEN));
        for light in [Light::Red, Light::RedAmber, Light::Amber] {
            assert!(colours(&walk, light).contains(&RED), "{light:?}");
            assert_eq!(colours(&walk, light).len(), 2);
        }
    }

    #[test]
    fn a_signal_no_bus_comes_to_shows_red_across_its_green() {
        let pieces = signal(vec![0.0, std::f32::consts::FRAC_PI_2], vec![], Style(0));
        let out = lamps(&pieces, DVec2::ZERO, |_, _| None);
        assert!(out.contains_key(&RED) && out.contains_key(&GREEN));
        assert!(!out.contains_key(&AMBER));
    }

    #[test]
    fn lamps_sit_on_the_faces_of_their_heads_and_ask_by_the_way_they_face() {
        let pieces = signal(vec![0.0], vec![], Style(0));
        let origin = DVec2::new(290.0, -50.0);
        let asked = std::cell::RefCell::new(vec![]);
        let out = lamps(&pieces, origin, |at, way| {
            asked.borrow_mut().push((at, way));
            Some(Light::Red)
        });
        let [(at, way)] = asked.into_inner()[..] else {
            panic!("one head");
        };
        assert_eq!(at, DVec2::new(300.0, -40.0));
        assert!(way.distance(DVec2::X) < 1e-6);
        let housing = &model(&pieces, origin)[&HEAD];
        let front = |b: &Builder| b.positions().iter().map(|p| p.x).fold(f32::MIN, f32::max);
        for lamp in out.values() {
            assert!((0.0..0.05).contains(&(front(lamp) - front(housing))));
        }
    }
}
