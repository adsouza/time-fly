//! Local plans for the city inventory. The horizontal arguments are centre
//! and span in metres, followed by absolute base and roof elevations.
use super::*;
use super::{campuses::SAND, castles::GOLD, parks::grove, stations::clock};

const COPPER: Colour = [78, 137, 119];
const BLUE: Colour = [36, 83, 145];
const ROSE: Colour = [206, 135, 119];

impl Site<'_> {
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
                        let h = y + dy * if glass { 0.09 } else { 0.54 };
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
        self.facade(DARK, p, a, b - h, false);
    }
    fn curtain(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        self.block(c, p, a, b);
        self.facade(
            if c == WHITE || c == METAL {
                GLASS
            } else {
                METAL
            },
            p,
            a,
            b,
            true,
        );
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
    fn portico(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let y = a + (b - a) * 0.13;
        let h = a + (b - a) * 0.76;
        self.stairs([x, z, w, d], a, y.max(0.7));
        let n = (w / (b - a) * 3.).round().clamp(3., 22.) as usize;
        let r = w * 0.37 / n as f32;
        for side in [-0.27, 0.27] {
            self.colonnade(c, [x, z + side * d, w - r * 2.], y, h, n, r);
        }
        self.block(c, [x, z, w, d], h, h + (b - h) * 0.33);
        self.taper(c, [x, z, w, d], h + (b - h) * 0.33, b, [0.2, d]);
    }
    fn nave(&mut self, c: Colour, [x, z, w, d]: [f32; 4], b: f32) {
        self.pitched(c, [x, z, w * 0.42, d], b);
        self.pitched(c, [x, z - d * 0.19, w, d * 0.23], b * 0.91);
        for side in [-1., 1.] {
            self.pitched(c, [x + side * w * 0.3, z, w * 0.22, d * 0.88], b * 0.62);
        }
    }
    fn belfry(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let y = a + (b - a) * 0.76;
        self.masonry(c, p, a, y);
        self.taper(TILE, [x, z, w * 1.04, d * 1.04], y, b, [0.28, 0.28]);
        self.pinnacles(c, [x, z], w * 0.87, y, (b - y) * 0.34);
    }
    fn dial(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let y = b - (b - a) * 0.14;
        self.masonry(c, p, a, y);
        self.taper(COPPER, [x, z, w, d], y, b, [0.32 * w, 0.32 * d]);
        clock(self, x, z + d * 0.5 + 0.16, y - w * 0.53, w * 0.37);
    }
    fn oval(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(36, 20, 12);
        let outline: Vec<_> = (0..n)
            .map(|i| Vec2::new(x, z) + radial(i, n) * Vec2::new(w, d) * 0.5)
            .collect();
        self.polygon(c, &outline, a, b);
    }
    fn drum(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        self.oval(c, p, a, b);
        let rows = ((b - a) / 4.)
            .round()
            .clamp(1., self.steps(22, 8, 1) as f32) as usize;
        let dy = (b - a) / rows as f32;
        for i in 0..rows {
            let y = a + dy * (i as f32 + 0.7);
            self.oval(
                if c == GLASS || c == DARK {
                    METAL
                } else {
                    GLASS
                },
                [x, z, w + 0.48, d + 0.48],
                y,
                y + dy * 0.16,
            );
        }
    }
    fn rotunda(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let y = a + (b - a) * 0.42;
        self.drum(PALE, [x, z, w * 0.94, d * 0.94], a, y);
        self.vault(c, [x, z, w, d], y, b);
    }
    fn vault(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(36, 20, 12);
        self.shell(c, n, n / 4, |u, v| {
            let r = Vec2::from_angle(u * TAU);
            let t = v * PI / 2.;
            Vec3::new(
                x + r.x * w * 0.5 * t.cos(),
                a + (b - a) * t.sin(),
                z + r.y * d * 0.5 * t.cos(),
            )
        });
    }
    fn barrel(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let n = self.steps(24, 12, 6);
        self.shell(c, n, 1, |u, v| {
            Vec3::new(
                x + w * 0.5 * (u * PI).cos(),
                a + (b - a) * (u * PI).sin(),
                z + (v - 0.5) * d,
            )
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
        self.shell(c, self.steps(16, 8, 4), 4, |u, v| {
            let t = (u - 0.5) * PI;
            Vec3::new(
                x + w * 0.5 * t.sin() * (0.6 + 0.4 * v),
                a + (b - a) * (0.04 + 0.96 * v) * (0.37 + 0.63 * t.cos()),
                z + d * (v - 0.5 - 0.28 * t.cos()),
            )
        });
    }
    fn lean(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        self.loft(
            c,
            Vec3::new(x - w * 0.2, a, z),
            Vec3::new(x + w * 0.2, b, z),
            Vec2::new(w * 0.72, d),
        );
    }
    fn shard(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        self.taper(c, p, a, b, [0.22, 0.22]);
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
mod amsterdam;
mod atlanta;
mod austin;
mod barcelona;
mod berlin;
mod boston;
mod chicago;
mod copenhagen;
mod dallas;
mod detroit;
mod features;
mod hamburg;
mod houston;
mod istanbul;
mod kansas_city;
mod las_vegas;
mod lisbon;
mod london;
mod los_angeles;
mod madrid;
mod melbourne;
mod miami;
mod milan;
mod monaco;
mod montreal;
mod munich;
mod naples;
mod new_orleans;
mod new_york_city;
mod paris;
mod philadelphia;
mod phoenix;
mod rome;
mod san_diego;
mod san_francisco;
mod seattle;
mod singapore;
mod stockholm;
mod structures;
mod sydney;
mod toronto;
mod vancouver;
mod washington_d_c;
pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let (city, name) = id.split_once('-')?;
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
        "rome" => rome::build(s, name),
        "detroit" => detroit::build(s, name),
        "austin" => austin::build(s, name),
        "phoenix" => phoenix::build(s, name),
        _ => build_more(s, city, name),
    }
}

fn build_more(s: &mut Site, city: &str, name: &str) -> Option<()> {
    match city {
        "istanbul" => istanbul::build(s, name),
        _ => None,
    }
}
