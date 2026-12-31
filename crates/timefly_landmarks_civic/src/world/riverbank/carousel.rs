//! The Totally Kid Carousel of 1997: a round pavilion at the 145th Street end of the park where
//! thirty-six beasts go round, each under the child's drawing it was made from, with the child's name
//! in the floor beneath it.
use super::*;

/// Its middle, and the roof's outer radius (m).
pub(super) const AT: [f32; 2] = [277., 61.];
const EAVES_R_M: f32 = 7.9;
/// The pavilion's posts, and the ride's floor from the drum to its edge.
const POSTS_R_M: f32 = 7.3;
const RIDE_M: [f32; 2] = [1.7, 6.7];
/// How far out the three beasts of a row are.
pub(super) const RINGS_M: [f32; 3] = [2.9, 4.45, 6.];
pub(super) const ROWS: usize = 12;
const FLOOR_M: f32 = LAWN_M + 0.45;
const EAVES_M: f32 = 23.4;
const GOLD: Colour = [230, 184, 74];
const BOARDS: Colour = [206, 172, 126];
const PAPER: Colour = [248, 246, 240];
const INK: Colour = [40, 38, 46];

pub(super) fn draw(s: &mut Site) {
    s.placed(AT.into(), 0., |s| {
        roof(s);
        ride(s);
        for i in 0..critters::ALL.len() {
            rider(s, i);
        }
        s.m.light(
            Vec3::new(0., EAVES_M - 0.6, 4.5),
            10.,
            [
                // The paving outside keeps the daylight alone.
                Vec3::new(-EAVES_R_M, LAWN_M + 0.12, -EAVES_R_M),
                Vec3::new(EAVES_R_M, EAVES_M, EAVES_R_M),
            ],
        );
    });
}

/// Twelve pale green gores on red posts, and a lantern with a grey cap.
fn roof(s: &mut Site) {
    let n = 12;
    let line = [[EAVES_R_M, EAVES_M], [1.8, 26.2]];
    for k in 0..n {
        let c = if k % 2 == 0 { MINT } else { PANEL };
        let [a, b] = [radial(k, n), radial(k + 1, n)];
        let [[r0, y0], [r1, y1]] = line;
        let quad = [
            point(a * r0, y0),
            point(b * r0, y0),
            point(b * r1, y1),
            point(a * r1, y1),
        ];
        face(s.m.part(c), &quad, Vec3::Y);
        face(s.m.part(PANEL), &quad, Vec3::NEG_Y);
        for t in [0.2, 0.7] {
            let mid = (a + b) * 0.5 * (r0 + (r1 - r0) * t);
            let size = Vec3::new(3., 1.4, 3.);
            s.m.collide(point(mid, y0 + (y1 - y0) * t), size);
        }
        let post = a * POSTS_R_M;
        s.beam(
            RED_STEEL,
            point(post, LAWN_M),
            point(post, EAVES_M + 0.2),
            0.12,
        );
        s.strip(
            RED_STEEL,
            [post, b * POSTS_R_M],
            [EAVES_M - 0.35, EAVES_M],
            0.16,
        );
        if s.near() {
            // A picket rail between the posts, open at the gate toward the road.
            if k != 3 {
                let rail = [post, b * POSTS_R_M].map(|p| point(p, LAWN_M + 1.));
                s.rod(RED_STEEL, rail[0], rail[1], 0.05);
                s.rod(
                    RED_STEEL,
                    rail[0] - 0.6 * Vec3::Y,
                    rail[1] - 0.6 * Vec3::Y,
                    0.04,
                );
            }
            s.rod(
                PANEL,
                quad[0] + 0.05 * Vec3::Y,
                quad[3] + 0.05 * Vec3::Y,
                0.06,
            );
        }
    }
    s.turn(PANEL, [0., 0.], &[(1.7, 26.1), (1.7, 26.7), (0., 26.75)]);
    s.turn([150, 156, 156], [0., 0.], &[(2., 26.7), (0., 27.5)]);
}

/// The turning floor, the drum in its middle with its painted panels, and the canopy over it.
fn ride(s: &mut Site) {
    s.with_finish(Finish::Planking, |s| {
        s.ring(BOARDS, Vec2::ZERO, RIDE_M, LAWN_M + 0.15, FLOOR_M);
    });
    s.turn(
        [62, 116, 186],
        [0., 0.],
        &[(1.7, LAWN_M), (1.7, EAVES_M - 0.7), (0., EAVES_M - 0.6)],
    );
    s.ring(PAPER, Vec2::ZERO, [1.7, 6.8], EAVES_M - 0.75, EAVES_M - 0.6);
    if s.near() {
        let tones: [Colour; 5] = [
            [232, 70, 58],
            [250, 206, 62],
            [92, 180, 92],
            [240, 132, 54],
            [156, 92, 186],
        ];
        for k in 0..10 {
            let wall = Wall::round(Vec2::ZERO, 1.68, TAU * k as f32 / 10., s.lod);
            let pane = Opening::new(0., 0.8, FLOOR_M + 0.3, EAVES_M - 1.2, Head::Round);
            wall.pane(s.m.part(tones[k % 5]), pane, 0.06);
            let bulb = radial(k, 10) * 6.75;
            s.block(
                GOLD,
                [bulb.x, bulb.y, 0.2, 0.2],
                EAVES_M - 0.95,
                EAVES_M - 0.75,
            );
        }
    }
}

/// Where beast `i` is, and the bearing of its row.
pub(super) fn place(i: usize) -> (Vec2, f32) {
    let (row, ring) = (i / 3, i % 3);
    let a = TAU * (row as f32 + 0.22 * ring as f32) / ROWS as f32;
    (Vec2::from_angle(a) * RINGS_M[ring], a)
}

/// One beast on its pole, the drawing over it and the name in the floor.
fn rider(s: &mut Site, i: usize) {
    // From afar the outer ring hides the others.
    if !s.near() && i % 3 != 2 {
        return;
    }
    let (at, a) = place(i);
    let lift = 0.12 + 0.3 * chance(5 * i);
    s.rod(GOLD, point(at, FLOOR_M), point(at, EAVES_M - 0.7), 0.035);
    // The inner ones are smaller, to clear one another.
    s.placed(at, a + 0.5 * PI, |s| critters::draw(s, FLOOR_M + lift, i));
    if s.near() {
        drawing(s, at, Vec2::from_angle(a), i);
    }
    if s.full() {
        let out = Vec2::from_angle(a);
        let name = at + 0.5 * out;
        let side = 0.34 * out.perp();
        let [p, q]: [[f32; 2]; 2] = [(name - side).into(), (name + side).into()];
        line(s, PAPER, [p, q], 0.24, FLOOR_M + 0.02);
        let [p, q]: [[f32; 2]; 2] = [
            (name - 0.7 * side).into(),
            (name + (0.2 + 0.5 * chance(i)) * side).into(),
        ];
        line(s, INK, [p, q], 0.05, FLOOR_M + 0.03);
    }
}

/// The framed drawing: the beast again in a few strokes of its colours, a sun or a cloud, and grass.
fn drawing(s: &mut Site, at: Vec2, out: Vec2, i: usize) {
    let [coat, face_tone, trim] = critters::ALL[i].1;
    let y = FLOOR_M + 2.35;
    for (way, off) in [(out, 0.03), (-out, 0.03)] {
        let foot = |proud: f32| point(at + way * (0.06 + proud), y);
        s.patch(trim, foot(0.), way, [-0.44, 0.44], [0., 0.66]);
        s.patch(PAPER, foot(0.01), way, [-0.39, 0.39], [0.05, 0.61]);
        if s.full() {
            let ink = foot(off);
            s.patch(coat, ink, way, [-0.22, 0.14], [0.24, 0.4]);
            s.patch(face_tone, ink, way, [0.12, 0.26], [0.34, 0.5]);
            s.patch(face_tone, ink, way, [-0.2, -0.15], [0.1, 0.26]);
            s.patch(face_tone, ink, way, [0.06, 0.11], [0.12, 0.26]);
            let sun = if i.is_multiple_of(3) {
                [250, 206, 62]
            } else {
                [120, 184, 232]
            };
            s.patch(sun, ink, way, [-0.36, -0.24], [0.46, 0.58]);
            s.patch([96, 176, 84], ink, way, [-0.38, 0.38], [0.06, 0.1]);
        }
    }
}
