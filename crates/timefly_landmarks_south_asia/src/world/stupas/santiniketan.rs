//! Santiniketan: the glass prayer hall Debendranath Tagore put up beside his first house, among
//! the chhatim trees. `+x` runs east.
use super::*;

/// The survey's zero is the south side of the house.
const PLAN: Plan = Plan {
    mid: Vec2::new(-14., 18.),
    yaw: 90.,
};
const WASH: Colour = [226, 206, 166];
const TRIM: Colour = [240, 236, 224];
const IRON: Colour = [224, 226, 218];
const PANES: [Colour; 4] = [[176, 60, 52], [58, 104, 160], [214, 170, 66], [72, 138, 92]];
const HALL: [f32; 2] = [12., 50.];
/// The hall's roofed floor, and its eaves.
const SIZE: [f32; 2] = [18.3, 9.1];
const EAVES: f32 = 5.6;
const FLOOR: f32 = 0.93;

pub(super) fn ashram(s: &mut Site) {
    let hall = s.phase != Some("house");
    house(s, hall);
    // Two chhatim trees with a seat of white stone under them.
    for (e, n) in [(-44., 24.), (-38., 33.)] {
        s.great_fig(PLAN.at(e, n), 0., if hall { 15. } else { 11. });
    }
    let p = PLAN.at(-41., 28.);
    s.block(TRIM, [p.x, p.y, 3., 2.2], 0., 0.9);
    if hall {
        let p = PLAN.at(HALL[0], HALL[1]);
        s.placed(p, 4_f32.to_radians(), glass_hall);
        for i in 0..s.steps(12, 9, 5) {
            // The walk of trees to the house.
            let q = PLAN.at(-24. + 21. * (i % 2) as f32, -26. - 4.3 * (i / 2) as f32);
            s.tree(q, 0., 8. + 3. * spread(i * 3));
        }
    }
}

/// The house of 1863, one storey at first and then two, with round columns before it.
fn house(s: &mut Site, tall: bool) {
    let main = PLAN.span([-20.5, -5.], [-21., -6.]);
    let front = PLAN.span([-27.5, 0.7], [-6.6, 0.2]);
    let top = if tall { 9.4 } else { 4.8 };
    for (i, at) in [main, front].into_iter().enumerate() {
        let hi = if i == 0 { top } else { 4.8 };
        s.block(WASH, at, 0., hi);
        s.block(TRIM, [at[0], at[1], at[2] + 0.7, at[3] + 0.7], hi, hi + 0.5);
        if tall && i == 0 {
            s.block(TRIM, [at[0], at[1], at[2] + 0.5, at[3] + 0.5], 4.7, 5.1);
        }
    }
    let [x, z, l, w] = main;
    let floors = if tall { 2 } else { 1 };
    for k in 0..floors {
        let lo = 4.7 * k as f32;
        s.block(TRIM, [x, z + 0.5 * w + 1.4, l, 2.8], lo + 4.2, lo + 4.7);
        for i in 0..6 {
            let u = x + (l - 1.) * (i as f32 / 5. - 0.5);
            let p = Vec2::new(u, z + 0.5 * w + 2.4);
            let n = s.steps(12, 8, 5);
            s.post(TRIM, p, &[(0.3, lo), (0.25, lo + 4.2)], n);
        }
        if !s.near() {
            continue;
        }
        for (at, out, n) in [
            (Vec3::new(x, lo + 0.6, z + 0.5 * w + 0.02), Vec2::Y, 5.),
            (Vec3::new(x - 0.5 * l - 0.02, lo + 1., z), Vec2::NEG_X, 4.),
            (Vec3::new(x + 0.5 * l + 0.02, lo + 1., z), Vec2::X, 4.),
        ] {
            s.lights(GREEN_SHUTTER, at, out, [n, 2.9], [1.2, 2.6]);
        }
    }
}

const GREEN_SHUTTER: Colour = [70, 104, 84];

/// Iron posts and coloured panes on all four sides, folding doors between them, under tiles.
fn glass_hall(s: &mut Site) {
    let [l, w] = SIZE;
    // Two low steps run all the way round.
    for (grow, lift) in [(3., 0.62), (1.8, FLOOR)] {
        s.block(TRIM, [0., 0., l + grow, w + grow], 0., lift);
    }
    let bays = [9, 5];
    for (side, out) in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X]
        .into_iter()
        .enumerate()
    {
        let (long, off, n) = if side < 2 {
            (l, 0.5 * w, bays[0])
        } else {
            (w, 0.5 * l, bays[1])
        };
        let way = out.perp();
        let gap = long / n as f32;
        for i in 0..=n {
            let p = out * off + way * (i as f32 * gap - 0.5 * long);
            s.block(IRON, [p.x, p.y, 0.2, 0.2], FLOOR, EAVES);
        }
        let bar = |thick: f32| way.abs() * long + out.abs() * thick;
        let mid = out * off;
        for y in [3.5, EAVES - 0.2] {
            let v = bar(0.18);
            s.block(IRON, [mid.x, mid.y, v.x, v.y], y, y + 0.2);
        }
        for i in 0..n {
            let p = mid + way * ((i as f32 + 0.5) * gap - 0.5 * long);
            pane(s, p, out, gap, i + side);
        }
    }
    // A low hipped roof and a lantern of the same glass.
    s.taper(
        TILE,
        [0., 0., l + 1.4, w + 1.4],
        EAVES,
        EAVES + 2.6,
        [10.6, 3.],
    );
    s.block(PANES[1], [0., 0., 9.6, 2.4], EAVES + 2.6, EAVES + 3.6);
    for i in 0..5 {
        let x = 2.4 * (i as f32 - 2.);
        s.block(IRON, [x, 0., 0.16, 2.5], EAVES + 2.6, EAVES + 3.6);
    }
    s.taper(
        TILE,
        [0., 0., 10.6, 3.4],
        EAVES + 3.6,
        EAVES + 4.8,
        [8., 0.4],
    );
    // The seat for the leader of the prayers.
    s.block(TRIM, [-5.6, 0., 1.6, 2.6], FLOOR, FLOOR + 0.5);
}

/// One bay: coloured lights over a door that stands open in every other one.
fn pane(s: &mut Site, p: Vec2, out: Vec2, gap: f32, i: usize) {
    let way = out.perp();
    let cols = s.steps(3, 1, 1);
    for k in 0..cols {
        let u = gap * ((k as f32 + 0.5) / cols as f32 - 0.5);
        let q = p + way * u;
        let v = way.abs() * (gap / cols as f32 - 0.12) + out.abs() * 0.06;
        let c = PANES[(i + k) % 4];
        s.block(c, [q.x, q.y, v.x, v.y], 3.7, EAVES - 0.2);
        if i % 2 == 1 {
            let c = PANES[(i + k + 2) % 4];
            s.block(c, [q.x, q.y, v.x, v.y], FLOOR + 0.1, 3.5);
            if s.full() {
                let v = way.abs() * (gap / cols as f32 - 0.1) + out.abs() * 0.1;
                s.block(IRON, [q.x, q.y, v.x, v.y], 2.1, 2.25);
            }
        }
    }
    if i.is_multiple_of(2) && s.near() {
        // The leaves of an open door, folded out against the posts.
        for side in [-1., 1.] {
            let q = p + way * side * (0.5 * gap - 0.14) + out * 0.5;
            let v = way.abs() * 0.07 + out.abs() * 0.9;
            s.block(PANES[(i + 1) % 4], [q.x, q.y, v.x, v.y], FLOOR + 0.1, 3.5);
        }
    }
}
