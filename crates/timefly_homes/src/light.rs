//! The light in a home, worked out once for every corner of every patch: from the windows by
//! day, from the lamps and the fire, less in corners and under furniture.

use bevy_math::{Vec2, Vec3};

use crate::furnish::Furniture;
use crate::patch::{Lamp, Lit, Patch, Tint, steady};
use crate::plan::{Gap, Home, Room};

/// A window or a doorway as a source of light.
struct Pane {
    at: Vec3,
    into: Vec3,
    area: f32,
    /// Its light, against daylight's.
    share: f32,
}

/// A room's light.
struct RoomLight<'a> {
    room: &'a Room,
    panes: Vec<Pane>,
    lamps: Vec<Lamp>,
    ambient: Tint,
    /// The red of the fires' light that the walls throw back, a part of `ambient`.
    glow: f32,
    solids: Vec<(Vec2, Vec2, Vec2)>,
}

const DAYLIGHT: Tint = [1.0, 0.985, 0.95];
/// How bright a room is of itself, by day and by night.
const FLOOR_OF_LIGHT: [f32; 2] = [0.3, 0.1];

impl RoomLight<'_> {
    /// The light at `p` on something facing `n`, and how much of its red is steady.
    fn at(&self, p: Vec3, n: Vec3) -> Lit {
        let mut light = Vec3::from(self.ambient);
        let mut fire = self.glow;
        for pane in &self.panes {
            let d = pane.at - p;
            let far = d.length_squared();
            let dir = d / far.sqrt().max(1e-3);
            let falls =
                (0.3 + 0.7 * n.dot(dir)).max(0.0) * (0.15 + 0.85 * (-dir).dot(pane.into)).max(0.0);
            let e = 1.5 * pane.share * pane.area * falls / (far + 0.6 * pane.area + 0.3);
            light += e * Vec3::from(DAYLIGHT);
        }
        for lamp in &self.lamps {
            let d = lamp.at - p;
            let far = d.length_squared();
            let e = lamp.power * (0.35 + 0.65 * n.dot(d / far.sqrt().max(1e-3))).max(0.0)
                / (0.55 + 0.4 * far);
            light += e * Vec3::from(lamp.colour);
            if lamp.burns {
                fire += e * lamp.colour[0];
            }
        }
        let still = 1.0 - fire / light.x;
        let shade = self.corner(p) * self.under(p, n);
        (light * shade).extend(still).to_array()
    }

    /// How far a corner between walls, floor and ceiling is from the light.
    fn corner(&self, p: Vec3) -> f32 {
        let flat = Vec2::new(p.x, p.z);
        let walls = self.room.walls.iter().map(|w| (flat - w.a).dot(w.inward()));
        let ends = [p.y - self.room.y[0], self.room.over(flat) - p.y];
        // The nearest is most often what `p` is itself on; the next is what shades it.
        let (mut first, mut next) = (f32::INFINITY, f32::INFINITY);
        for d in walls.chain(ends).map(|d| d.max(0.0)) {
            if d < first {
                (first, next) = (d, first);
            } else {
                next = next.min(d);
            }
        }
        let t = (next / 0.6).clamp(0.0, 1.0);
        0.7 + 0.3 * t * (2.0 - t)
    }

    /// The shade of what stands on the floor, on the floor.
    fn under(&self, p: Vec3, n: Vec3) -> f32 {
        if n.y < 0.9 || p.y > self.room.y[0] + 0.04 {
            return 1.0;
        }
        let flat = Vec2::new(p.x, p.z);
        let mut shade = 1.0_f32;
        for (mid, half, along) in &self.solids {
            let d = flat - *mid;
            let own = Vec2::new(d.dot(*along), d.dot(along.perp())).abs() - *half;
            let away = own.max(Vec2::ZERO).length();
            shade = shade.min(0.5 + 0.5 * (away / 0.4).min(1.0));
        }
        shade
    }
}

/// Lights every patch of the home's rooms, each with the room it is in: its corners' colours.
/// `night` is 0 by day and 1 in the dark, and `gain` makes up for the eye's (the exposure's)
/// opening by night.
pub fn light(
    home: &Home,
    furniture: &Furniture,
    patches: &[(usize, Patch)],
    night: f32,
    gain: f32,
) -> Vec<[Lit; 4]> {
    let day = 1.0 - 0.97 * night;
    let lit: Vec<RoomLight> = home
        .rooms
        .iter()
        .enumerate()
        .map(|(n, room)| room_light(home, furniture, (n, room), day, night))
        .collect();
    patches
        .iter()
        .map(|(room, p)| {
            if p.glows {
                return [steady(p.colour.map(|c| c * gain * (0.6 + 0.4 * night))); 4];
            }
            [0, 1, 2, 3].map(|k| {
                let [r, g, b, still] = lit[*room].at(p.at[k], p.normal[k]);
                let [x, y, z] = p.colour.map(|c| c * gain);
                // The alpha of what light comes through is how much.
                let clear = p.surface.opacity() < 1.0;
                [x * r, y * g, z * b, if clear { 1.0 } else { still }]
            })
        })
        .collect()
}

/// The light on someone round `p` in room `n`, for whom one colour has to do.
pub(crate) fn round(home: &Home, furniture: &Furniture, (n, p): (usize, Vec3), night: f32) -> Tint {
    let lit = room_light(
        home,
        furniture,
        (n, &home.rooms[n]),
        1.0 - 0.97 * night,
        night,
    );
    let ways = [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
    let mut light = [0.0; 3];
    for way in ways {
        let on = lit.at(p, way);
        light = [0, 1, 2].map(|k| light[k] + on[k] / ways.len() as f32);
    }
    light
}

fn room_light<'a>(
    home: &Home,
    furniture: &Furniture,
    (n, room): (usize, &'a Room),
    day: f32,
    night: f32,
) -> RoomLight<'a> {
    let mut panes = Vec::new();
    let mut area = 0.0;
    for run in &room.walls {
        for o in &run.openings {
            let share = match o.gap {
                Gap::Window { .. } | Gap::Door { open: true } => day,
                Gap::Passage => 0.14 * day + 0.08 * night,
                Gap::Door { open: false } => continue,
            };
            let m = o.rect.mid();
            let size = o.rect.size().element_product();
            if o.gap != Gap::Passage {
                area += size;
            }
            let into = run.inward();
            panes.push(Pane {
                at: run.at(m.x, m.y, 0.05),
                into: Vec3::new(into.x, 0.0, into.y),
                area: size,
                share,
            });
        }
    }
    let base = room.bounds().size().element_product().max(1.0);
    let bright =
        FLOOR_OF_LIGHT[0] * day + FLOOR_OF_LIGHT[1] * night + 1.6 * day * (area / base).min(0.2);
    let burning = 0.5 + 0.5 * night;
    let here = furniture.lamps.iter().filter(|l| l.0 == n);
    let lamps: Vec<Lamp> = here
        .map(|(_, l)| Lamp {
            power: l.power * burning,
            ..*l
        })
        .collect();
    // Light thrown back by the walls.
    let mut ambient = DAYLIGHT.map(|c| c * bright);
    let mut glow = 0.0;
    for l in &lamps {
        let back = l.colour.map(|c| 0.14 * l.power * c);
        ambient = [0, 1, 2].map(|k| ambient[k] + back[k]);
        if l.burns {
            glow += back[0];
        }
    }
    let on_floor = |s: &&crate::patch::Solid| {
        let foot = s.centre.y - s.half.y;
        foot > room.y[0] - 0.05
            && foot < room.y[0] + 0.7
            && room.bounds().holds(Vec2::new(s.centre.x, s.centre.z))
    };
    let mut solids: Vec<_> = furniture
        .solids
        .iter()
        .filter(on_floor)
        .map(|s| {
            (
                Vec2::new(s.centre.x, s.centre.z),
                Vec2::new(s.half.x, s.half.z),
                s.along,
            )
        })
        .collect();
    solids.extend(
        home.stairs
            .iter()
            .filter(|s| s.storey == room.storey)
            .map(|s| (s.rect.mid(), s.rect.size() / 2.0, Vec2::X)),
    );
    RoomLight {
        room,
        panes,
        lamps,
        ambient,
        glow,
        solids,
    }
}
