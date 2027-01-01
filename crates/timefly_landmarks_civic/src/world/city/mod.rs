//! Local plans for the city inventory. The horizontal arguments are centre
//! and span in metres, followed by absolute base and roof elevations.
use super::*;
use super::{campuses::SAND, castles::GOLD, parks::grove, stations::clock};

const COPPER: Colour = [78, 137, 119];
const BLUE: Colour = [36, 83, 145];
const ROSE: Colour = [206, 135, 119];
/// Curtain walls' glass, a shade off [`GLASS`]'s painted panes: a model draws one mesh a colour.
const GLAZING: Colour = [46, 65, 76];
const ROOFING: Colour = [139, 137, 130];

impl Site<'_> {
    // Glass walls mirror the sky, and the glass draws its own floors and mullions.
    fn skin(&mut self, c: Colour, f: impl FnOnce(&mut Self, Colour)) {
        if c == GLASS {
            self.with_finish(Finish::Glass, |s| f(s, GLAZING));
        } else {
            f(self, c);
        }
    }
    // The roofing inside a flat roof's parapet.
    fn roofing(&mut self, [x, z, w, d]: [f32; 4], y: f32) {
        let half = Vec2::new(w, d) * 0.5 - 0.8;
        if self.near() && half.min_element() > 1.5 {
            let corner = |u: f32, v: f32| Vec3::new(x + u * half.x, y + 0.06, z + v * half.y);
            let deck = [
                corner(-1., -1.),
                corner(1., -1.),
                corner(1., 1.),
                corner(-1., 1.),
            ];
            face(self.m.part(ROOFING), &deck, Vec3::Y);
        }
    }
    // Inset windows are faces, not thousands of extra collision volumes.
    fn facade(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32, glass: bool) {
        if !self.near() {
            return;
        }
        let rows = ((b - a) / 4.)
            .round()
            .clamp(1., self.steps(46, 12, 1) as f32) as usize;
        let dy = (b - a) / rows as f32;
        for (axis, span, depth) in [(Vec2::X, w, d), (Vec2::Y, d, w)] {
            let bays = if glass {
                1
            } else {
                (span / 4.).round().clamp(1., self.steps(26, 9, 1) as f32) as usize
            };
            for sign in [-1., 1.] {
                let out = axis.perp() * sign;
                let mid = Vec2::new(x, z) + out * (depth / 2. + 0.055);
                let part = self.m.part(c);
                for j in 0..bays {
                    let q = mid + axis * span * ((j as f32 + 0.5) / bays as f32 - 0.5);
                    let dx = axis * (span / bays as f32) * if glass { 0.5 } else { 0.25 };
                    for i in 0..rows {
                        let y = a + dy * (i as f32 + 0.21);
                        let h = y + dy
                            * match (glass, c == GLAZING) {
                                (true, false) => 0.09,
                                (true, true) => 0.5,
                                _ => 0.54,
                            };
                        face(
                            part,
                            &[
                                point(q - dx, y),
                                point(q + dx, y),
                                point(q + dx, h),
                                point(q - dx, h),
                            ],
                            point(out, 0.),
                        );
                    }
                }
            }
        }
    }
    fn masonry(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let h = ((b - a) * 0.08).min(1.4);
        self.block(c, p, a, b - h);
        self.block(
            if c == BRICK { SAND } else { c },
            [x, z, w + 0.8, d + 0.8],
            b - h,
            b,
        );
        self.roofing([x, z, w + 0.8, d + 0.8], b);
        self.facade(DARK, p, a, b - h, false);
    }
    fn curtain(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        self.skin(c, |s, c| s.block(c, p, a, b));
        self.roofing(p, b);
        if c == WHITE || c == METAL {
            self.skin(GLASS, |s, c| s.facade(c, p, a, b, true));
        } else if c != GLASS {
            self.facade(METAL, p, a, b, true);
        }
        if self.full() {
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    self.rod(
                        METAL,
                        Vec3::new(x + i * w / 2., a, z + j * d / 2.),
                        Vec3::new(x + i * w / 2., b, z + j * d / 2.),
                        0.24,
                    );
                }
            }
        }
    }
    fn pitched(&mut self, c: Colour, [x, z, w, d]: [f32; 4], b: f32) {
        let h = (w.min(d) * 0.31).min(b * 0.38);
        self.range(
            [c, if c == SAND || c == ROSE { RED } else { TILE }],
            [x, z, w, d],
            b - h,
            h,
        );
    }
    fn nave(&mut self, c: Colour, [x, z, w, d]: [f32; 4], b: f32) {
        self.pitched(c, [x, z, w * 0.42, d], b);
        self.pitched(c, [x, z - d * 0.19, w, d * 0.23], b * 0.91);
        for side in [-1., 1.] {
            self.pitched(c, [x + side * w * 0.3, z, w * 0.22, d * 0.88], b * 0.62);
        }
        self.west_front([x, z + d * 0.5, w * 0.42], b);
    }
    fn dial(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let y = b - (b - a) * 0.14;
        // The clock takes the top stage to itself.
        let face = (y - w * 1.06).max(a);
        if face - a > w * 0.5 {
            self.tower(c, p, a, face);
            self.block(c, p, face, y);
        } else {
            self.block(c, p, a, y);
        }
        self.taper(COPPER, [x, z, w, d], y, b, [0.32 * w, 0.32 * d]);
        clock(self, x, z + d * 0.5 + 0.16, y - w * 0.53, w * 0.37);
    }
    fn oval(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(36, 20, 12);
        let outline: Vec<_> = (0..n)
            .map(|i| Vec2::new(x, z) + radial(i, n) * Vec2::new(w, d) * 0.5)
            .collect();
        self.skin(c, |s, c| prism(s.m.round_part(c), &outline, a, b, true));
        if c == GLASS && b - a > 3. {
            // The deck over a glass tower's floors, not more of its glass.
            let deck: Vec<_> = outline
                .iter()
                .map(|p| Vec2::new(x, z).lerp(*p, 0.98))
                .collect();
            prism(self.m.part(TILE), &deck, b - 0.3, b + 0.25, false);
        }
        prism_colliders(&mut self.m, &outline, a, b);
    }
    fn drum(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        self.oval(c, p, a, b);
        if c == GLASS {
            return;
        }
        let rows = ((b - a) / 4.)
            .round()
            .clamp(1., self.steps(22, 8, 1) as f32) as usize;
        let dy = (b - a) / rows as f32;
        if c != WHITE && c != METAL && c != DARK && c != TILE {
            // An arena shows its concourse's glass and blank walls above it; a monument's
            // shaft shows nothing.
            let (wide, slim) = (w.max(d) > 90., b - a > w.min(d) * 4.5 && w.max(d) < 20.);
            if self.near() && !slim {
                let (dy, rows) = if wide { (dy.max(9.), 1) } else { (dy, rows) };
                self.drum_windows(p, a, dy, rows);
            }
            return;
        }
        for i in 0..rows {
            let y = a + dy * (i as f32 + 0.7);
            self.oval(
                if c == DARK { METAL } else { GLASS },
                [x, z, w + 0.48, d + 0.48],
                y,
                y + dy * 0.16,
            );
        }
    }
    fn vault(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(36, 20, 12);
        self.skin(c, |s, c| {
            s.shell(c, n, n / 4, |u, v| {
                let r = Vec2::from_angle(u * TAU);
                let t = v * PI / 2.;
                Vec3::new(
                    x + r.x * w * 0.5 * t.cos(),
                    a + (b - a) * t.sin(),
                    z + r.y * d * 0.5 * t.cos(),
                )
            })
        });
    }
    fn barrel(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(24, 12, 6);
        self.skin(c, |s, c| {
            s.shell(c, n, 1, |u, v| {
                Vec3::new(
                    x + w * 0.5 * (u * PI).cos(),
                    a + (b - a) * (u * PI).sin(),
                    z + (v - 0.5) * d,
                )
            })
        });
        if self.near() {
            for j in 0..=6 {
                let p = |i: usize| {
                    let t = PI * i as f32 / n as f32;
                    Vec3::new(
                        x + w * 0.5 * t.cos(),
                        a + (b - a) * t.sin(),
                        z + (j as f32 / 6. - 0.5) * d,
                    )
                };
                for i in 0..n {
                    self.rod(METAL, p(i), p(i + 1), 0.29);
                }
            }
        }
    }
    fn sail(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.skin(c, |s, c| {
            s.shell(c, s.steps(16, 8, 4), 4, |u, v| {
                let t = (u - 0.5) * PI;
                Vec3::new(
                    x + w * 0.5 * t.sin() * (0.6 + 0.4 * v),
                    a + (b - a) * (0.04 + 0.96 * v) * (0.37 + 0.63 * t.cos()),
                    z + d * (v - 0.5 - 0.28 * t.cos()),
                )
            })
        });
    }
    fn lean(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.skin(c, |s, c| {
            s.loft(
                c,
                Vec3::new(x - w * 0.2, a, z),
                Vec3::new(x + w * 0.2, b, z),
                Vec2::new(w * 0.72, d),
            )
        });
    }
    fn shard(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        self.skin(c, |s, c| s.taper(c, p, a, b, [0.22, 0.22]));
    }
    fn setback(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        for (lo, hi, r) in [
            (0., 0.21, 1.),
            (0.21, 0.78, 0.73),
            (0.78, 0.92, 0.57),
            (0.92, 1., 0.39),
        ] {
            self.masonry(c, [x, z, w * r, d * r], a + (b - a) * lo, a + (b - a) * hi);
        }
    }
    fn needle(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let h = b - a;
        self.turn(
            c,
            [x, z],
            &[
                (w / 2., a),
                (w * 0.24, a + h * 0.68),
                (d / 2., a + h * 0.75),
                (d / 2., a + h * 0.81),
                (w * 0.14, a + h * 0.82),
                (0., b),
            ],
        );
        self.roundel(
            DARK,
            [x, z],
            &[(d * 0.51, a + h * 0.76), (d * 0.51, a + h * 0.79)],
        );
    }
}
mod albany;
mod amsterdam;
mod apollo;
mod atlanta;
mod austin;
mod baltimore;
mod barcelona;
mod berlin;
mod boston;
pub(super) mod brick_apartments;
mod chicago;
mod church_parts;
mod classical;
mod copenhagen;
mod dallas;
mod detroit;
mod edmonton;
mod features;
mod galleries;
mod gantry_plaza;
mod hamburg;
mod houston;
mod istanbul;
mod kansas_city;
mod las_vegas;
mod letters;
mod library_of_congress;
mod lisbon;
mod lombard;
mod lombard_lie;
#[cfg(test)]
mod lombard_tests;
mod london;
mod los_angeles;
mod madrid;
mod melbourne;
mod metropolitan;
mod miami;
mod milan;
mod moma;
mod monaco;
mod montreal;
mod munich;
mod naples;
mod natural_history;
mod new_orleans;
mod new_york_churches;
mod new_york_city;
mod orsay;
mod palace_of_fine_arts;
mod paris;
mod philadelphia;
mod phoenix;
mod rome;
mod sainte_chapelle;
mod san_diego;
mod san_francisco;
mod science_museum;
mod seattle;
mod singapore;
mod stockholm;
mod structures;
mod sydney;
mod tates;
mod toronto;
mod vancouver;
mod washington_d_c;
pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let (city, name) = id.split_once('-')?;
    build_part_1(s, city, name)
        .or_else(|| build_part_2(s, city, name))
        .or_else(|| build_part_3(s, city, name))
        .or_else(|| build_part_4(s, city, name))
}

fn build_part_1(s: &mut Site, city: &str, name: &str) -> Option<()> {
    match city {
        "losangeles" => los_angeles::build(s, name),
        "newyorkcity" => new_york_city::build(s, name),
        "sanfrancisco" => san_francisco::build(s, name),
        "london" => london::build(s, name),
        "sandiego" => san_diego::build(s, name),
        "washingtondc" => washington_d_c::build(s, name),
        "philadelphia" => philadelphia::build(s, name),
        "montreal" => montreal::build(s, name),
        "toronto" => toronto::build(s, name),
        "vancouver" => vancouver::build(s, name),
        "atlanta" => atlanta::build(s, name),
        "chicago" => chicago::build(s, name),
        _ => None,
    }
}

fn build_part_2(s: &mut Site, city: &str, name: &str) -> Option<()> {
    match city {
        "miami" => miami::build(s, name),
        "seattle" => seattle::build(s, name),
        "lasvegas" => las_vegas::build(s, name),
        "melbourne" => melbourne::build(s, name),
        "sydney" => sydney::build(s, name),
        "berlin" => berlin::build(s, name),
        "hamburg" => hamburg::build(s, name),
        "munich" => munich::build(s, name),
        "boston" => boston::build(s, name),
        "paris" => paris::build(s, name),
        "dallas" => dallas::build(s, name),
        "houston" => houston::build(s, name),
        _ => None,
    }
}

fn build_part_3(s: &mut Site, city: &str, name: &str) -> Option<()> {
    match city {
        "lisbon" => lisbon::build(s, name),
        "barcelona" => barcelona::build(s, name),
        "madrid" => madrid::build(s, name),
        "amsterdam" => amsterdam::build(s, name),
        "neworleans" => new_orleans::build(s, name),
        "copenhagen" => copenhagen::build(s, name),
        "stockholm" => stockholm::build(s, name),
        "monaco" => monaco::build(s, name),
        "singapore" => singapore::build(s, name),
        "kansascity" => kansas_city::build(s, name),
        "milan" => milan::build(s, name),
        "naples" => naples::build(s, name),
        _ => None,
    }
}

fn build_part_4(s: &mut Site, city: &str, name: &str) -> Option<()> {
    match city {
        "rome" => rome::build(s, name),
        "detroit" => detroit::build(s, name),
        "austin" => austin::build(s, name),
        "phoenix" => phoenix::build(s, name),
        "istanbul" => istanbul::build(s, name),
        "albany" => albany::build(s, name),
        "baltimore" => baltimore::build(s, name),
        "edmonton" => edmonton::build(s, name),
        _ => None,
    }
}
