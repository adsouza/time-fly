//! The glass towers of the late 2000s: Aria (2009), the two leaning Veer Towers beside it (2010)
//! and the Cosmopolitan (2010); and the Fontainebleau (2023), begun in those years. (<https://en.wikipedia.org/wiki/Aria_Resort_and_Casino>,
//! <https://en.wikipedia.org/wiki/Veer_Towers>,
//! <https://en.wikipedia.org/wiki/The_Cosmopolitan_of_Las_Vegas>,
//! <https://en.wikipedia.org/wiki/Fontainebleau_Las_Vegas>)
use super::plans::Plan;
use super::*;

const STEEL: Colour = [150, 164, 174];
const SEA: Colour = [86, 112, 128];
/// The Fontainebleau's glass.
const COBALT: Colour = [52, 92, 132];
const NIGHT: Colour = [62, 74, 88];
const SILVER: Colour = [204, 210, 212];
const COPING: Colour = [224, 228, 228];
const YELLOW: Colour = [214, 184, 62];

/// A glass tower on its outline with a blade of metal at every `each` metres of its height.
fn glazed(s: &mut Site, [c, blade]: [Colour; 2], ring: &[Vec2], [lo, hi]: [f32; 2], each: f32) {
    s.with_finish(Finish::Glass, |s| s.raised(c, ring, [lo, hi]));
    let n = ((hi - lo) / (each * s.steps(1, 2, 5) as f32)).round() as usize;
    let step = (hi - lo) / n as f32;
    for i in 1..=n {
        let y = lo + step * i as f32;
        s.band_on(blade, ring, [y - 0.16 * step, y], 0.35);
    }
}

pub(super) fn aria(s: &mut Site) {
    let plan = Plan::of("aria");
    for (name, top) in [
        ("south", 183.),
        ("north", 163.),
        ("wing", 100.),
        ("west", 65.),
        ("link", 65.),
    ] {
        glazed(s, [SEA, STEEL], &plan.ring(name), [0., top], 3.4);
    }
    // The low casino between the wings and the drive.
    s.masonry(SILVER, [66., 24., 84., 110.], 0., 16.);
    s.block(STEEL, [66., 24., 87., 113.], 15.2, 16.8);
}

/// Two towers that lean five degrees, one to the north and one to the south.
pub(super) fn veer(s: &mut Site) {
    for (x, side) in [(-28., 1.), (30., -1.)] {
        let lean = 132. * 5_f32.to_radians().tan();
        let floors = s.steps(37, 18, 6);
        let step = 132. / floors as f32;
        for i in 0..floors {
            let t = (i as f32 + 0.5) / floors as f32;
            let z = side * lean * (t - 0.5);
            let y = step * i as f32;
            let c = if i % 2 == 0 { NIGHT } else { STEEL };
            s.block(c, [x, z, 27., 37.], y, y + step);
            if s.near() {
                // The yellow fins of their glass.
                for k in 0..7 {
                    let u = -15. + 5. * k as f32;
                    if (i + k) % 3 != 0 {
                        s.block(YELLOW, [x, z + u, 27.5, 0.5], y, y + step);
                    }
                }
            }
        }
    }
    s.block(SILVER, [0., 0., 92., 20.], 0., 9.);
}

pub(super) fn cosmopolitan(s: &mut Site) {
    let plan = Plan::of("cosmopolitan");
    for name in ["chelsea", "boulevard", "east"] {
        let ring = plan.ring(name);
        let top = if name == "east" { 32. } else { 184. };
        glazed(s, [NIGHT, SILVER], &ring, [0., top], 3.5);
        if s.near() && top > 100. {
            // The balconies its rooms are known for, on every wall long enough to hold them.
            let rooms = super::plans::Windows {
                pane: [34, 42, 52],
                storey: 3.5,
                bay: 7.6,
                share: [0.62, 0.6],
            };
            s.windows_on(&ring, [8., 176.], rooms);
        }
    }
    s.block(STEEL, [-10., -26., 120., 40.], 0., 22.);
    s.block(SILVER, [-10., -26., 121.6, 41.6], 21., 23.);
}

/// A blue slab with a bent end, white along its top and its foot, over a white podium.
pub(super) fn fontainebleau(s: &mut Site) {
    let plan = Plan::of("fontainebleau");
    let podium = plan.ring("podium");
    s.raised(SILVER, &podium, [0., 24.]);
    let tower = plan.ring("tower");
    glazed(s, [COBALT, STEEL], &tower, [0., 218.], 3.3);
    s.raised(SILVER, &tower, [218., 224.]);
    if s.near() {
        s.band_on(COPING, &podium, [22.6, 24.8], 0.6);
        s.band_on(COPING, &tower, [24., 27.], 0.8);
        s.band_on(COPING, &tower, [216.6, 218.6], 0.8);
    }
}
