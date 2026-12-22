//! The classical and Gothic vocabulary of the city plans: porticoes, domes on
//! their drums, towers with lancets, church fronts and figures.
use super::*;

/// The slenderness of a column: its height over its diameter.
const COLUMN_HEIGHTS: f32 = 9.;
/// The spacing of columns, centre to centre, in diameters.
const COLUMN_SPACING: f32 = 2.8;
/// The steepest dome, its rise over its width.
const DOME_RISE: f32 = 0.6;

impl Site<'_> {
    // A flight of steps, a row of round columns, their entablature and a pediment.
    pub(super) fn portico(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let floor = (a + (b - a) * 0.13).max(0.7);
        let lintel = a + (b - a) * 0.76;
        self.stairs([x, z, w, d], a, floor);
        let r = ((lintel - floor) / COLUMN_HEIGHTS).min(d * 0.3) * 0.5;
        let span = w - r * 2.8;
        // An odd count leaves the middle bay open to the door.
        let bays = (span / (4. * r * COLUMN_SPACING)).round().clamp(1., 10.) as usize * 2 + 1;
        // A shallow porch stands against its building: only the front row shows.
        let rows: &[f32] = if d > r * 8. { &[-1., 1.] } else { &[1.] };
        for side in rows {
            for i in 0..=bays {
                let u = x + span * (i as f32 / bays as f32 - 0.5);
                let v = z + side * (d * 0.5 - r * 1.4);
                self.shaft(c, [u, v], r, floor, lintel);
            }
        }
        let cornice = lintel + (b - lintel) * 0.33;
        self.block(c, [x, z, w, d], lintel, cornice);
        self.taper(c, [x, z, w, d], cornice, b, [0.2, d]);
    }
    fn shaft(&mut self, c: Colour, [x, z]: [f32; 2], r: f32, a: f32, b: f32) {
        if !self.near() {
            self.block(c, [x, z, r * 1.7, r * 1.7], a, b);
            return;
        }
        self.roundel(c, [x, z], &[(r, a), (r * 0.84, b - r)]);
        self.block(c, [x, z, r * 2.6, r * 2.6], b - r, b);
        if self.full() {
            self.block(c, [x, z, r * 2.6, r * 2.6], a, a + r * 0.6);
        }
    }
    // A dome no steeper than a half circle and a little more. A tall one stands on a
    // tall drum, with windows round it under a cornice.
    pub(super) fn rotunda(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let y = b - ((b - a) * 0.58).min(w.min(d) * DOME_RISE);
        let lip = (y - a) * 0.12;
        self.oval(PALE, [x, z, w * 0.9, d * 0.9], a, y - lip);
        self.oval(PALE, [x, z, w * 1.02, d * 1.02], y - lip, y);
        self.vault(c, [x, z, w * 0.96, d * 0.96], y, b);
        let foot = a + (y - a) * 0.22;
        let head = a + (y - a) * 0.8;
        if self.near() && head - foot > 0.8 {
            let n = (w * 0.55).round().clamp(8., 20.) as usize;
            for i in 0..n {
                let out = radial(2 * i + 1, 2 * n);
                // Clear the drum's flat facets, which stand inside its true curve.
                let q = Vec2::new(x, z) + out * Vec2::new(w, d) * 0.4515;
                let half = (w * 0.35 / n as f32).min((head - foot) * 0.3);
                self.lancet([q, out], half, foot, head);
            }
        }
    }
    // Four brick towers at a hall's corners, each under a copper dome.
    pub(super) fn corner_domes(&mut self, [x, z, w]: [f32; 3], roof: f32, top: f32) {
        for (x, z) in [(x, z), (-x, z), (x, -z), (-x, -z)] {
            self.tower(BRICK, [x, z, w - 0.4, w - 0.4], 0., roof);
            self.rotunda(COPPER, [x, z, w, w], roof, top);
        }
    }
    // Rows of windows round a masonry drum.
    pub(super) fn drum_windows(&mut self, [x, z, w, d]: [f32; 4], a: f32, dy: f32, rows: usize) {
        let sides = self.steps(36, 20, 12);
        // Windows some three metres apart or more, each set flat on its facet.
        let step = match w.max(d) {
            t if t > 40. => 1,
            t if t > 14. => 2,
            _ => 4,
        };
        let corner = |i: usize| Vec2::new(x, z) + radial(i, sides) * Vec2::new(w, d) * 0.5;
        for i in (0..sides).step_by(step) {
            let [p, q] = [corner(i), corner(i + 1)];
            let mid = (p + q) * 0.5;
            let half = (q - p) * 0.2;
            let out = (mid - Vec2::new(x, z)).normalize();
            let flat = half.perp().normalize();
            let wall = mid + flat * flat.dot(out).signum() * 0.06;
            for j in 0..rows {
                let y = a + dy * (j as f32 + 0.22);
                let pane = [
                    point(wall - half, y),
                    point(wall + half, y),
                    point(wall + half, y + dy * 0.52),
                    point(wall - half, y + dy * 0.52),
                ];
                face(self.m.part(DARK), &pane, point(out, 0.));
            }
        }
    }
    // A dark opening with a pointed head, a hand's breadth proud of its wall.
    fn lancet(&mut self, [q, out]: [Vec2; 2], half: f32, a: f32, b: f32) {
        let side = out.perp() * half;
        let spring = b - (half * 1.5).min((b - a) * 0.4);
        let outline = [
            point(q - side, a),
            point(q + side, a),
            point(q + side, spring),
            point(q, b),
            point(q - side, spring),
        ];
        face(self.m.part(DARK), &outline, point(out, 0.));
    }
    // A stone tower in stages marked by string courses, lancets in each stage and the
    // widest pair at the bells.
    pub(super) fn tower(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        self.block(c, p, a, b);
        if !self.near() {
            return;
        }
        let stages = ((b - a) / (w.max(d) * 1.35)).round().clamp(1., 6.) as usize;
        let rise = (b - a) / stages as f32;
        for i in 0..stages {
            let y = a + rise * i as f32;
            let bells = i + 1 == stages;
            if self.full() && w.min(d) > 3. {
                self.block(c, [x, z, w + 0.5, d + 0.5], y + rise * 0.94, y + rise);
            }
            let [foot, head, open] = if bells {
                [0.2, 0.84, 0.3]
            } else {
                [0.3, 0.74, 0.17]
            };
            for (axis, span, depth) in [(Vec2::X, w, d), (Vec2::Y, d, w)] {
                let pair: &[f32] = if span > 5. { &[-0.2, 0.2] } else { &[0.] };
                let half = span * open * 0.5 / pair.len() as f32 * 1.3;
                for sign in [-1., 1.] {
                    let out = axis.perp() * sign;
                    let wall = Vec2::new(x, z) + out * (depth * 0.5 + 0.06);
                    for u in pair {
                        let q = wall + axis * span * *u;
                        self.lancet([q, out], half, y + rise * foot, y + rise * head);
                    }
                }
            }
        }
    }
    pub(super) fn belfry(&mut self, c: Colour, p: [f32; 4], a: f32, b: f32) {
        let [x, z, w, d] = p;
        let y = a + (b - a) * 0.76;
        if w.min(d) > 12. && y - a < w * 2.2 {
            // A pavilion rather than a bell tower: it has rooms behind its windows.
            self.masonry(c, p, a, y);
        } else {
            self.tower(c, p, a, y);
        }
        self.taper(TILE, [x, z, w * 1.04, d * 1.04], y, b, [0.28, 0.28]);
        self.pinnacles(c, [x, z], w * 0.87, y, (b - y) * 0.34);
    }
    // A nave's front: three doors under a rose window.
    pub(super) fn west_front(&mut self, [x, z, w]: [f32; 3], b: f32) {
        if !self.near() {
            return;
        }
        let q = Vec2::new(x, z + 0.07);
        for (u, half, head) in [(0., 0.1, 0.27), (-0.31, 0.07, 0.2), (0.31, 0.07, 0.2)] {
            self.lancet([q + Vec2::X * w * u, Vec2::Y], w * half, 0.6, b * head);
        }
        let r = (w * 0.17).min(b * 0.12);
        let rose: Vec<_> = (0..self.steps(24, 12, 8))
            .map(|i| point(q, b * 0.45) + (radial(i, self.steps(24, 12, 8)) * r).extend(0.))
            .collect();
        face(self.m.part(DARK), &rose, Vec3::Z);
    }
    // A robed figure on a battered plinth.
    pub(super) fn statue(&mut self, c: Colour, [x, z, w, d]: [f32; 4], a: f32, b: f32) {
        let plinth = a + (b - a) * 0.33;
        self.taper(STONE, [x, z, w, d], a, plinth, [w * 0.7, d * 0.7]);
        let h = b - plinth;
        let at = |t: f32| plinth + h * t;
        self.turn(
            c,
            [x, z],
            &[
                (h * 0.17, plinth),
                (h * 0.14, at(0.2)),
                (h * 0.105, at(0.52)),
                (h * 0.115, at(0.64)),
                (h * 0.15, at(0.78)),
                (h * 0.12, at(0.83)),
                (h * 0.045, at(0.86)),
            ],
        );
        let r = h * 0.075;
        self.roundel(
            c,
            [x, z],
            &[
                (r * 0.5, b - 2.1 * r),
                (r * 0.95, b - 1.5 * r),
                (r, b - 0.95 * r),
                (r * 0.7, b - 0.3 * r),
                (0., b),
            ],
        );
        // One arm hangs, the other lifts a little forward.
        for (side, hand) in [(-1., [0.17, 0.42, 0.02]), (1., [0.2, 0.6, 0.15])] {
            let shoulder = Vec3::new(x + side * h * 0.13, at(0.77), z);
            let [u, v, reach] = hand;
            self.beam(
                c,
                shoulder,
                Vec3::new(x + side * h * u, at(v), z + h * reach),
                h * 0.036,
            );
        }
    }
}
