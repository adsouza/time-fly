//! The two towers, the council chamber between them and the podium they stand on.
use super::*;
use crate::parts::prism_colliders_in_rows;

/// A curved tower: its concrete back from the north tip round to the south one, its glazed front
/// between its piers, its roof and its storeys over the podium.
struct Tower<'a> {
    back: &'a [[f32; 2]],
    front: &'a [[f32; 2]],
    /// The side its back is on.
    side: f32,
    top: f32,
    floors: usize,
}

const EAST_BACK: [[f32; 2]; 25] = [
    [13.3, -125.3],
    [13.8, -130.4],
    [14.8, -131.4],
    [22.7, -128.7],
    [31.2, -124.7],
    [37.8, -120.7],
    [43., -117.1],
    [47.1, -112.8],
    [49.8, -109.5],
    [51.6, -106.2],
    [53.2, -102.3],
    [54.1, -98.7],
    [54.4, -94.2],
    [54.2, -89.5],
    [53.5, -84.9],
    [52.5, -80.9],
    [51.2, -77.],
    [49.6, -73.],
    [47.9, -69.],
    [45.4, -63.9],
    [43.6, -60.7],
    [41.8, -57.7],
    [41.2, -57.4],
    [40.6, -57.7],
    [36.9, -61.3],
];
const EAST_FRONT: [[f32; 2]; 13] = [
    [14., -122.],
    [21., -117.9],
    [26.9, -113.8],
    [32.1, -109.7],
    [36.6, -104.2],
    [38.4, -101.],
    [39.7, -97.5],
    [40.7, -93.6],
    [41.1, -90.3],
    [41.1, -86.7],
    [40.3, -80.9],
    [38.3, -72.6],
    [34.9, -64.6],
];
const WEST_BACK: [[f32; 2]; 24] = [
    [3., -122.],
    [1.6, -126.7],
    [0.7, -127.4],
    [-0.8, -127.1],
    [-8.6, -122.5],
    [-16.1, -117.3],
    [-19.4, -114.4],
    [-21.5, -112.2],
    [-23.1, -110.1],
    [-24.6, -107.5],
    [-26., -104.7],
    [-27.8, -100.1],
    [-28.4, -96.5],
    [-28.7, -93.2],
    [-28.6, -89.6],
    [-28.2, -86.4],
    [-27.7, -83.3],
    [-27., -80.7],
    [-25.8, -76.8],
    [-24.5, -72.8],
    [-23., -69.1],
    [-21.4, -65.5],
    [-20.5, -64.6],
    [-15.9, -68.1],
];
const WEST_FRONT: [[f32; 2]; 12] = [
    [2.6, -118.1],
    [-4.2, -112.9],
    [-7.9, -109.7],
    [-10.4, -106.6],
    [-12.2, -103.9],
    [-14.2, -100.3],
    [-16., -95.6],
    [-16.8, -91.1],
    [-16.8, -86.],
    [-15.9, -79.3],
    [-14.9, -75.1],
    [-13.7, -70.9],
];

const TOWERS: [Tower<'static>; 2] = [
    Tower {
        back: &EAST_BACK,
        front: &EAST_FRONT,
        side: 1.,
        top: 99.5,
        floors: 24,
    },
    Tower {
        back: &WEST_BACK,
        front: &WEST_FRONT,
        side: -1.,
        top: 79.4,
        floors: 18,
    },
];

/// The towers' dark glass, seen through and mirroring the sky.
const TINTED: Colour = [60, 56, 50];
/// Brown louvers, over the floor of machines that both towers have at one height.
const LOUVER: Colour = [104, 86, 72];
/// The podium: its west and north fronts, then its south one as far as the square's ramp.
const PODIUM_LINE: [[f32; 2]; 7] = [
    [33.1, SEAM],
    [-4.7, SEAM],
    [-45., -47.8],
    [-45.6, -147.6],
    [68.9, -147.3],
    [69.4, -56.3],
    [67.6, -56.],
];
/// Under its roof, the podium's glass stands this far back from the edge (m).
const PORCH: f32 = 4.5;
pub(super) const SOFFIT: f32 = 6.3;
pub(super) const COPING: f32 = 9.;
/// The council chamber's middle.
const CHAMBER: [f32; 2] = [12.05, -88.2];

pub(in super::super) fn draw(s: &mut Site) {
    let green = s.phase == Some("green-roof");
    on_plan(s, HALL_AT, |s| {
        podium(s);
        roof_garden(s, green);
        for t in &TOWERS {
            tower(s, t);
        }
        chamber(s);
        if green {
            covered_walks(s);
        }
    });
}

fn tower(s: &mut Site, t: &Tower) {
    let step = s.steps(3, 6, 14) as f32;
    let [back, front] =
        [t.back, t.front].map(|l| curve(&l.iter().map(|&p| p.into()).collect::<Vec<_>>(), step));
    // To the right of a line that runs south is west.
    let out = -t.side;
    let mut ring = back.clone();
    ring.extend(front.iter().rev());
    if !s.near() {
        prism(s.m.part(CONCRETE), &ring, PODIUM, t.top, false);
        prism_colliders_in_rows(&mut s.m, &ring, PODIUM, t.top, 20);
        return;
    }
    let mut core = beside(&back, -0.45 * out);
    core.extend(beside(&front, 0.5 * out).iter().rev());
    prism(s.m.part(CONCRETE), &core, PODIUM, t.top - 1.3, false);
    prism_colliders_in_rows(&mut s.m, &ring, PODIUM, t.top, 20);
    bed(s, ROOFING, &core, t.top - 1.5, t.top - 1.1);
    // The rim round the roof stands clear of the ribs by a line of shadow.
    let mut round = ring;
    round.push(round[0]);
    rim_top(s, &round, 0.7 * -out, t.top);
    back_of(s, t, &back);
    face_of(s, t, &front);
}

/// The rim's two sides and its level top, `inner` to the right of `line`.
fn rim_top(s: &mut Site, line: &[Vec2], inner: f32, y: f32) {
    let inside = beside(line, inner);
    let part = s.m.part(CONCRETE);
    for i in 0..line.len() - 1 {
        for (level, up) in [(y, Vec3::Y), (y - 1.5, Vec3::NEG_Y)] {
            let quad = [line[i], line[i + 1], inside[i + 1], inside[i]].map(|p| point(p, level));
            face(part, &quad, up);
        }
        let drop = [(i, y - 1.5), (i + 1, y - 1.5), (i + 1, y), (i, y)];
        for side in [line, &inside] {
            let quad = drop.map(|(k, h)| point(side[k], h));
            let away = side[i]
                - if side.as_ptr() == line.as_ptr() {
                    inside[i]
                } else {
                    line[i]
                };
            face(part, &quad, point(away, 0.));
        }
    }
}

/// The ribbed back: precast panels, each a shallow hollow between two ribs, in three lifts.
fn back_of(s: &mut Site, t: &Tower, back: &[Vec2]) {
    let out = -t.side;
    let flute = s.steps(1, 3, 9) as f32;
    let skin = curve(back, flute);
    let hollow = beside(&skin, -0.4 * out);
    let top = t.top - 2.3;
    let part = s.m.part(CONCRETE);
    for i in 0..skin.len() - 1 {
        let dip = hollow[i].lerp(hollow[i + 1], 0.5);
        let away = point(skin[i] - hollow[i], 0.);
        for [a, b] in [[skin[i], dip], [dip, skin[i + 1]]] {
            let quad = [(a, PODIUM), (b, PODIUM), (b, top), (a, top)].map(|(p, y)| point(p, y));
            face(part, &quad, away);
        }
    }
    // The lifts meet in two level joints.
    for share in [0.27, 0.61] {
        let y = PODIUM + share * (t.top - PODIUM);
        let mut line = back.to_vec();
        if t.side > 0. {
            line.reverse();
        }
        band(s, SHADED, &line, [-0.3, 0.06], [y - 0.3, y + 0.3]);
    }
}

/// The glazed front: a smooth pier at either end, and between them a strip of glass to each floor.
fn face_of(s: &mut Site, t: &Tower, front: &[Vec2]) {
    // The line runs so that the court is on its right.
    let mut line = front.to_vec();
    if t.side < 0. {
        line.reverse();
    }
    let n = line.len();
    let pier = s.steps(2, 1, 1);
    let roof = t.top - 1.5;
    band(s, CONCRETE, &line[..=pier], [-3., 0.], [PODIUM, roof]);
    band(
        s,
        CONCRETE,
        &line[n - 1 - pier..],
        [-3., 0.],
        [PODIUM, roof],
    );
    let panes = line[pier..n - pier].to_vec();
    let glass = beside(&panes, -0.25);
    s.with_finish(Finish::Glass, |s| {
        sheet(s, TINTED, &glass, [PODIUM, roof]);
    });
    let high = (roof - PODIUM) / t.floors as f32;
    for floor in 0..=t.floors {
        let y = PODIUM + high * floor as f32;
        match floor {
            // The machines' floors, at the same height in both.
            8 => sheet(s, LOUVER, &beside(&panes, -0.1), [y, y + 1.9 * high]),
            9 => {}
            _ => {
                let sill = [(y - 0.45).max(PODIUM), (y + 0.75).min(roof)];
                band(s, STEEL, &panes, [-0.3, 0.], sill);
            }
        }
    }
    // The stairs' lit slots, between the piers and the tips.
    let tips = [t.back[0], t.back[t.back.len() - 1]].map(Vec2::from);
    for (tip, end) in tips.into_iter().zip([front[0], front[n - 1]]) {
        let mid = tip.lerp(end, 0.5);
        let away = (Vec2::from(CHAMBER) - mid).normalize();
        let across = away.perp() * 0.5 * tip.distance(end).min(3.);
        let mut slot = [mid - across + away * 0.3, mid + across + away * 0.3];
        if (slot[1] - slot[0]).perp().dot(away) < 0. {
            slot.reverse();
        }
        s.with_finish(Finish::Glass, |s| {
            sheet(s, TINTED, &slot, [PODIUM, roof]);
        });
    }
}

/// The council chamber: a shallow dome that rests on twenty-three pairs of struts over a bowl.
fn chamber(s: &mut Site) {
    let sides = s.steps(64, 32, 14);
    let mut round = |c: Colour, profile: &[(f32, f32)]| {
        castles::round(&mut s.m, c, CHAMBER.into(), profile, sides);
    };
    round(SHADED, &[(13., PODIUM), (13., 10.4)]);
    round(
        CONCRETE,
        &[(13.4, 10.4), (16.5, 12.2), (19.6, 14.3), (21.7, 16.2)],
    );
    round(SHADOW, &[(21.2, 16.1), (21.9, 18.7)]);
    round(
        WHITE,
        &[
            (23.5, 18.5),
            (23.8, 19.),
            (21.5, 20.4),
            (17.5, 22.),
            (12.5, 23.5),
            (6.5, 24.6),
            (0., 25.),
        ],
    );
    if !s.near() {
        return;
    }
    let at = |k: f32, r: f32, y: f32| {
        let way = Vec2::from_angle(TAU * k / 23.);
        point(Vec2::from(CHAMBER) + way * r, y)
    };
    for k in 0..23 {
        let k = k as f32;
        for to in [k - 0.42, k + 0.42] {
            s.rod(WHITE, at(k, 21.6, 16.1), at(to, 23.1, 18.7), 0.2);
        }
    }
    if s.full() {
        s.skin(GLASS, |s, c| {
            for k in 0..46 {
                let [a, b] = [k as f32, k as f32 + 0.8].map(|k| (k + 0.1) / 2.);
                let pane = [
                    at(a, 13.15, 8.6),
                    at(b, 13.15, 8.6),
                    at(b, 13.15, 10.2),
                    at(a, 13.15, 10.2),
                ];
                face(s.m.part(c), &pane, at(a, 1., 0.) - at(a, 0., 0.));
            }
        });
    }
}

/// The podium: a roof on round columns, over two storeys of glass that stand back under it.
fn podium(s: &mut Site) {
    let line = points(&PODIUM_LINE);
    let mut roof = line.clone();
    roof.push(Vec2::new(67.6, SEAM));
    deck(s, &roof, &line);
    let inner = beside(&line, PORCH);
    // At its south-east corner it runs on into the part under the ramp.
    let mut hall = points(&[[47., SEAM], [41.5, -40.6]]);
    hall.extend(&inner[..5]);
    hall.extend(points(&[[64.9, -56.], [63.2, SEAM]]));
    glass_hall(s, &hall);
    columns(s, &beside(&line, 1.3), 8.4);
}

/// A roof of the podium: its slab, and the deep edge along `line`.
pub(super) fn deck(s: &mut Site, outline: &[Vec2], line: &[Vec2]) {
    s.polygon(SHADED, outline, SOFFIT, PODIUM);
    bed(s, PAVING, outline, PODIUM - 0.1, PODIUM + 0.06);
    let edge = beside(line, 0.35);
    wall(s, CONCRETE, &edge, 0.7, [SOFFIT - 0.1, COPING]);
}

/// Two storeys of glass round `outline`, whose last side is inside the building.
pub(super) fn glass_hall(s: &mut Site, outline: &[Vec2]) {
    prism(s.m.part(SHADOW), outline, 0., SOFFIT, false);
    prism_colliders_in_rows(&mut s.m, outline, 0., SOFFIT, 12);
    if !s.near() {
        return;
    }
    let open: Vec<Vec2> = outline.iter().rev().copied().collect();
    let pane = beside(&open, 0.08);
    s.skin(GLASS, |s, c| sheet(s, c, &pane, [0.6, SOFFIT]));
    band(s, CONCRETE, &open, [0., 0.3], [3.3, 3.9]);
    band(s, CONCRETE, &open, [0., 0.2], [0.55, 0.9]);
}

/// Round columns along `line`.
pub(super) fn columns(s: &mut Site, line: &[Vec2], gap: f32) {
    for leg in line.windows(2) {
        let n = (leg[0].distance(leg[1]) / gap).round().max(1.) as usize;
        for i in 0..n {
            let p = leg[0].lerp(leg[1], i as f32 / n as f32);
            s.roundel(WHITE, p.into(), &[(0.45, 0.), (0.45, SOFFIT)]);
        }
    }
}

/// The glazed walks of 1998 from the chamber to both towers.
fn covered_walks(s: &mut Site) {
    for way in [[[24.6, -89.], [41., -95.]], [[-0.9, -90.6], [-16.9, -97.1]]] {
        let way = way.map(Vec2::from);
        s.skin(GLASS, |s, c| s.strip(c, way, [PODIUM, PODIUM + 2.9], 2.6));
        s.strip(STEEL, way, [PODIUM + 2.9, PODIUM + 3.2], 3.2);
    }
}

/// The sedums' colours in the roof's beds.
const SEDUM: [Colour; 4] = [[122, 140, 70], [150, 146, 70], [142, 92, 70], [96, 122, 66]];

const BEDS: &[&[[f32; 2]]] = &[
    &[
        [15.4, -135.6],
        [15.2, -134.],
        [31.9, -127.1],
        [41.1, -121.4],
        [49.7, -114.7],
        [54.9, -107.1],
        [64.5, -106.2],
        [64.3, -133.3],
        [44.7, -133.7],
        [44.7, -135.9],
    ],
    &[
        [15.3, -138.1],
        [52.7, -138.5],
        [52.7, -136.],
        [64.6, -136.1],
        [64.5, -142.4],
        [15.3, -141.9],
    ],
    &[
        [-15.6, -62.9],
        [-21., -63.],
        [-11.3, -45.1],
        [21.3, -41.],
        [21.2, -52.3],
        [11.3, -51.],
        [1.3, -52.4],
        [-7.9, -56.5],
    ],
    &[
        [-41.7, -88.1],
        [-32.6, -88.8],
        [-32.4, -97.5],
        [-30.7, -103.4],
        [-28.4, -108.3],
        [-25.2, -112.6],
        [-42.2, -111.7],
    ],
    &[
        [-42., -132.5],
        [-28.1, -132.4],
        [-28.1, -135.2],
        [-1.3, -135.2],
        [-1.3, -141.8],
        [-42., -141.9],
    ],
    &[
        [-41.2, -129.9],
        [-41.7, -115.1],
        [-23.2, -115.2],
        [-14.4, -121.9],
        [-1.5, -130.1],
        [-1.3, -132.6],
        [-20.7, -132.7],
        [-20.9, -130.6],
    ],
    &[
        [-41.3, -64.3],
        [-35.5, -64.4],
        [-34.7, -65.7],
        [-24.8, -65.7],
        [-28.3, -72.4],
        [-30.3, -78.],
        [-32.1, -86.1],
        [-41.7, -85.2],
    ],
    &[
        [-41.7, -62.2],
        [-41.4, -52.3],
        [-14.6, -45.7],
        [-17.4, -51.1],
        [-25.6, -51.2],
        [-25.5, -53.5],
        [-18.9, -53.8],
        [-23.4, -62.5],
    ],
    &[
        [50.2, -50.1],
        [46.8, -51.8],
        [43., -51.2],
        [40.4, -48.4],
        [39.9, -44.7],
        [41.7, -41.3],
        [47., -39.9],
        [50.4, -41.5],
        [52., -46.8],
    ],
    &[[46.3, -61.1], [65.2, -61.2], [64.6, -70.3], [51.8, -71.2]],
    &[
        [55.8, -103.6],
        [56.9, -100.6],
        [57.4, -91.9],
        [56.7, -86.2],
        [55., -79.7],
        [52.6, -73.7],
        [64.6, -73.4],
        [64.7, -103.3],
    ],
];

/// The podium's roof: bare paving at first, and from 2010 beds of sedum in the order of a
/// painting by Klee.
fn roof_garden(s: &mut Site, green: bool) {
    for (i, outline) in BEDS.iter().enumerate() {
        let outline: Vec<Vec2> = outline.iter().map(|&p| p.into()).collect();
        if !green {
            continue;
        }
        bed(s, SEDUM[i % 4], &outline, PODIUM, PODIUM + 0.3);
        if !s.near() {
            continue;
        }
        // A second colour runs through each bed in a stripe.
        let [lo, hi] = [0.3, 0.62].map(|share| {
            let ends =
                |f: fn(f32, f32) -> f32, from: f32| outline.iter().map(|p| p.x).fold(from, f);
            let [west, east] = [ends(f32::min, f32::MAX), ends(f32::max, f32::MIN)];
            west + share * (east - west)
        });
        let stripe = between(&outline, lo, hi);
        if stripe.len() > 2 {
            bed(s, SEDUM[(i + 1) % 4], &stripe, PODIUM, PODIUM + 0.36);
        }
    }
}

/// The part of `outline` from `x0` to `x1`, where it is one piece.
fn between(outline: &[Vec2], x0: f32, x1: f32) -> Vec<Vec2> {
    let cut = |ring: &[Vec2], keep: &dyn Fn(Vec2) -> f32| {
        let mut out = Vec::new();
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let [da, db] = [keep(a), keep(b)];
            if da >= 0. {
                out.push(a);
            }
            if da * db < 0. {
                out.push(a.lerp(b, da / (da - db)));
            }
        }
        out
    };
    let right = cut(outline, &|p| p.x - x0);
    cut(&right, &|p| x1 - p.x)
}
