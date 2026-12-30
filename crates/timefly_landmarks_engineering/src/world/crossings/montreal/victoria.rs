//! The two railway bridges: Robert Stephenson and Alexander Ross's Victoria Bridge of 1859, a tube of
//! wrought iron until 1898, and the Canadian Pacific's bridge at Lachine.
use super::*;

const TUBE: Colour = [74, 62, 58];
const STEEL: Colour = [96, 100, 102];
const TIES: Colour = [92, 80, 68];
/// The abutments' faces.
const HALF: f32 = 1007.9;
/// The first of the twelve piers on each side, and how far apart they stand.
const PIER: f32 = 53.9;
const SPAN: f32 = 79.5;

/// The underside of the iron over the water: 60 feet up in the middle, falling 1 in 130.
fn soffit(x: f32) -> f32 {
    18.3 - (x.abs() - 50.).max(0.) / 130.
}

/// The rails, straight from the shared height of the track.
fn rail(x: f32) -> f32 {
    crate::victoria_rail(x)
}

pub(super) fn build(s: &mut Site, ends: [f32; 2]) {
    let phase = s.phase;
    for side in SIDES {
        for k in 0..12 {
            let x = side * (PIER + SPAN * k as f32);
            // By the winter of 1857 the piers stood up from both banks, the middle ones least.
            let head = if phase == Some("begun") {
                (soffit(x) - 1.) * (0.25 + 0.75 * (k as f32 / 6.).min(1.))
            } else {
                soffit(x)
            };
            pier(s, x, head);
        }
        abutment(s, side, ends[usize::from(side > 0.)]);
    }
    match phase {
        Some("begun") => {}
        Some("tube") => tubes(s),
        _ => trusses(s, phase != Some("trusses")),
    }
}

/// A limestone pier with its long cutwater sloping up out of the current, to break the ice.
fn pier(s: &mut Site, x: f32, head: f32) {
    s.taper(LIMESTONE, [x, 0., 7., 13.5], -5., head, [4.9, 10.2]);
    let foot = s.foot(-5.);
    let [a, b] = [Vec3::new(x, foot, 21.), Vec3::new(x, head.min(9.), 6.)];
    s.loft(
        LIMESTONE,
        a - Vec3::Z * 9.,
        b - Vec3::Z * 2.,
        Vec2::new(5., 17.),
    );
    if s.near() {
        s.block(PALE, [x, 0., 5.6, 11.], head - 0.8, head);
    }
}

/// The masonry approach, and the bank that brings the line down beyond it.
fn abutment(s: &mut Site, side: f32, ground: f32) {
    let head = soffit(HALF);
    s.block(LIMESTONE, [side * (HALF - 3.), 0., 6., 24.], -5., head);
    let low = ground.min(head);
    if s.near() {
        s.block(
            LIMESTONE,
            [side * (HALF - 9.), 0., 6., 12.],
            -5.,
            low.max(1.),
        );
    }
}

fn stations() -> Vec<f32> {
    let west = (0..12).rev().map(|k| -(PIER + SPAN * k as f32));
    let east = (0..12).map(|k| PIER + SPAN * k as f32);
    let mut all = vec![-HALF];
    all.extend(west.chain(east));
    all.push(HALF);
    all
}

fn tubes(s: &mut Site) {
    for w in stations().windows(2) {
        let [a, b] = [w[0], w[1]];
        let tall = if a.abs().max(b.abs()) < 60. { 6.7 } else { 5.7 };
        let [p, q] = [a, b].map(|x| Vec3::new(x, soffit(x) + tall, 0.));
        s.girder(TUBE, 4.9, p, q, [soffit(a), soffit(b)]);
        if s.full() {
            for i in 1..12 {
                let x = a + (b - a) * i as f32 / 12.;
                for z in SIDES {
                    let foot = Vec3::new(x, soffit(x), z * 2.5);
                    s.rod(IRON, foot, foot + Vec3::Y * tall, 0.1);
                }
            }
        }
    }
}

/// The double-track trusses of 1898 on the old piers, a road hung outside each.
fn trusses(s: &mut Site, seaway: bool) {
    let track = Line([
        [-HALF, 0., rail(HALF)],
        [0., 0., rail(0.)],
        [HALF, 0., rail(HALF)],
    ]);
    for w in stations().windows(2) {
        let span = [w[0], w[1]];
        let lift = seaway && span[0] > 900.;
        let middle = span[0].abs() < 60. && span[1].abs() < 60.;
        let tall = if middle { 18. } else { 11. };
        let ends = if middle { 11. } else { 8.5 };
        track.trusses(
            s,
            (STEEL, 0.34),
            4.9,
            (span, if middle { 12 } else { 8 }),
            |t| {
                let bow = 1. - (2. * t - 1.).powi(4);
                [-0.9, ends + (tall - ends) * bow]
            },
        );
        if lift {
            lift_span(s, span);
        }
    }
    let [left, right] =
        [-1_f32, 1.].map(|side| Line(track.0.map(|[x, _, y]| [x, side * 8.1, y - 0.2])));
    s.roadway(TIES, [9., 0.6], s.steps(48, 26, 12), |t| {
        track.at(HALF * (2. * t - 1.)) - Vec3::Y * 0.25
    });
    for road in [left, right] {
        road.deck(s, STEEL, [5., 0.7], [-HALF, HALF]);
    }
}

/// The span over the St. Lawrence Seaway's lock, which rises between four towers.
fn lift_span(s: &mut Site, [a, b]: [f32; 2]) {
    let floor = rail(0.5 * (a + b));
    for x in [a + 3., b - 3.] {
        for z in SIDES {
            s.block(STEEL, [x, z * 11.6, 3., 1.8], -5., floor + 38.);
        }
        s.block(STEEL, [x, 0., 3.4, 25.4], floor + 36., floor + 39.5);
        s.block(CONCRETE, [x, 0., 7., 26.], -5., floor - 2.);
    }
}

/// The bridge at Lachine: ten spans under the rails, and two through trusses over the channel.
/// Two single tracks side by side since 1913.
pub(super) fn saint_laurent(s: &mut Site) {
    let double = s.phase != Some("single");
    let lines: &[f32] = if double { &[-3.8, 3.8] } else { &[0.] };
    // From the island: the shore spans, the two of the channel, and the rest.
    let spans = [
        73.8, 73.8, 73.8, 73.8, 73.8, 73.8, 82.2, 124.4, 124.4, 82.2, 73.8, 73.8,
    ];
    let half = crate::SAINT_LAURENT_HALF_M;
    let mut x = -half + 0.5 * (2. * half - spans.iter().sum::<f32>());
    let height = crate::SAINT_LAURENT_RAIL_M;
    let shore = [(-half, x), (half - (x + half), half)];
    let w = if double { 15. } else { 7. };
    for (a, b) in shore {
        s.block(LIMESTONE, [0.5 * (a + b), 0., b - a, w], -5., height - 1.2);
    }
    for (i, long) in spans.into_iter().enumerate() {
        let through = long > 100.;
        for &z in lines {
            let track = Line([[-half, z, height], [0., z, height], [half, z, height]]);
            let bays = if through { 14 } else { 9 };
            track.trusses(s, (METAL, 0.3), 2.8, ([x, x + long], bays), |t| {
                if through {
                    let bow = 1. - (2. * t - 1.).powi(2);
                    [-0.9, 8.5 + 7.5 * bow]
                } else {
                    [-9.5, -0.9]
                }
            });
        }
        if i > 0 {
            pier_under(s, x, height - 1.2, w);
        }
        x += long;
    }
    for &z in lines {
        s.block(TIES, [0., z, 2. * half, 4.6], height - 0.9, height - 0.25);
    }
}

/// A pier of the bridge at Lachine, with its cutwater.
fn pier_under(s: &mut Site, x: f32, head: f32, w: f32) {
    // The deck spans rest on the pier's shoulders, their lower chords clear of its head.
    s.taper(LIMESTONE, [x, 0., 5.6, w + 4.], -5., head, [2.6, w - 1.]);
    let foot = s.foot(-5.);
    s.loft(
        LIMESTONE,
        Vec3::new(x, foot, 0.5 * w + 6.),
        Vec3::new(x, 7., 0.5 * w - 1.),
        Vec2::new(4.6, 9.),
    );
}
