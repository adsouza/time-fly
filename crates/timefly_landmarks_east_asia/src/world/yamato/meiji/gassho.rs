//! Ogimachi in Shirakawa-go: farmhouses under roofs of thatch as steep as praying hands, every
//! gable looking up or down the valley, with the village's silkworms on the floors inside them.
//! The houses and the lanes are where they are mapped. `+x` is east.
use super::*;

const HALF: Vec2 = Vec2::new(136., 178.);
/// The middle, the length along the ridge, the width and the turn (degrees) of each house.
const HOUSES: [[f32; 5]; 98] = [
    [-103., 151., 14.7, 9.6, 104.],
    [-87., 140., 14.7, 10.1, 17.],
    [121., -154., 10.4, 9.4, 100.],
    [118., -139., 13.7, 10.2, 100.],
    [112., -118., 10.1, 7.2, 101.],
    [122., -92., 12.7, 7.2, 21.],
    [123., -32., 25.8, 15.9, 106.],
    [118., 120., 14.8, 9.4, 128.],
    [118., 14., 7.8, 6.8, 117.],
    [88., -8., 18.7, 9.4, 107.],
    [49., -2., 15.7, 9., 81.],
    [-77., -4., 13.9, 10., 130.],
    [-42., -4., 9.5, 8.3, 14.],
    [-23., 6., 14.3, 9.8, 106.],
    [35., 6., 12.9, 9.2, 105.],
    [66., 8., 9.5, 5.4, 81.],
    [85., 11., 10.1, 9.3, 7.],
    [58., 10., 9.8, 6.3, 81.],
    [-2., 17., 11.9, 8., 109.],
    [11., 20., 10., 7.8, 109.],
    [30., 20., 10.1, 8.5, 14.],
    [-93., 25., 9.6, 7.8, 101.],
    [-122., 20., 10.9, 8.6, 93.],
    [-109., 20., 10.3, 8.9, 110.],
    [-108., 34., 9.4, 7., 105.],
    [-30., 30., 12.7, 10.3, 115.],
    [-72., 32., 14., 11.2, 114.],
    [6., 31., 14.6, 9.8, 19.],
    [-10., 28., 7.9, 7.4, 19.],
    [86., 27., 14.9, 10.2, 93.],
    [53., 37., 14.6, 9.3, 107.],
    [-16., 43., 14.6, 9.4, 115.],
    [18., 51., 14.4, 8.9, 110.],
    [-31., 49., 14.6, 9., 106.],
    [-124., 45., 13.1, 8.7, 111.],
    [-111., 52., 8.8, 7., 98.],
    [-69., 55., 16.1, 12., 106.],
    [-91., 54., 13.3, 11., 101.],
    [96., 63., 14.6, 9.8, 129.],
    [41., 68., 15.2, 9.4, 117.],
    [-97., 79., 14.5, 13.2, 114.],
    [-42., 70., 14.9, 9.2, 105.],
    [-103., 93., 13.1, 12.7, 24.],
    [-37., 88., 26.2, 11.6, 125.],
    [82., 86., 14.3, 9., 128.],
    [-2., 91., 7.5, 6.7, 110.],
    [98., 99., 14.9, 9.4, 128.],
    [-31., 102., 12.4, 11., 120.],
    [-76., 99., 13.8, 13.3, 102.],
    [-53., 109., 13.3, 9.7, 111.],
    [27., 111., 24.1, 16., 113.],
    [64., 117., 14.2, 9.8, 106.],
    [80., 123., 14.6, 9.5, 129.],
    [64., 131., 8.6, 6.8, 105.],
    [7., 130., 8.1, 6.6, 115.],
    [35., 126., 9.8, 7.9, 19.],
    [-57., 120., 9.5, 9., 21.],
    [-81., 121., 14.2, 8.9, 18.],
    [-88., -14., 8.5, 6.6, 112.],
    [11., -21., 14.5, 9.5, 16.],
    [-38., -21., 19.8, 8.4, 107.],
    [-120., -20., 18.1, 11.8, 102.],
    [-92., -33., 12.1, 10.8, 21.],
    [-15., -29., 14.6, 9., 106.],
    [20., -43., 11.5, 8.5, 57.],
    [-30., -43., 10.8, 10.7, 16.],
    [-115., -43., 13.2, 12.9, 111.],
    [-86., -48., 10.5, 10.4, 21.],
    [-42., -53., 8.5, 8.3, 109.],
    [-4., -50., 14.9, 9., 106.],
    [79., -46., 10.2, 9.1, 19.],
    [33., -57., 11.1, 10.9, 13.],
    [17., -61., 13.9, 13.9, 15.],
    [-69., -57., 9.1, 6., 18.],
    [-85., -70., 11., 10.1, 111.],
    [-65., -72., 15.7, 9.1, 107.],
    [87., -67., 14.6, 9.7, 102.],
    [-1., -70., 13.8, 9.5, 16.],
    [-46., -91., 12.8, 9.6, 105.],
    [-24., -90., 18.4, 14.8, 112.],
    [70., -84., 18.6, 13.2, 107.],
    [-62., -101., 14.2, 8.2, 103.],
    [11., -103., 14.1, 9.4, 105.],
    [96., -114., 11.6, 7.3, 83.],
    [-125., -113., 10.1, 8.9, 22.],
    [-78., -121., 23.1, 14.1, 113.],
    [50., -127., 26.1, 14.4, 109.],
    [80., -131., 12.5, 8.3, 108.],
    [-103., -134., 7.8, 6.8, 26.],
    [14., -138., 13.9, 7.2, 15.],
    [95., -140., 11.4, 8.6, 100.],
    [-14., -144., 14.6, 13.3, 108.],
    [-1., -145., 22.3, 10.5, 108.],
    [36., -148., 9.6, 7.4, 111.],
    [-49., -151., 18.7, 10.1, -37.],
    [-27., -164., 10.4, 6.7, -30.],
    [-36., -160., 10.9, 5.4, 60.],
    [3., -162., 13., 10.6, 18.],
];
const LANES: [&[[f32; 2]]; 13] = [
    &[[-9., -87.], [-5., -110.], [15., -174.]],
    &[[102., -124.], [111., -166.]],
    &[
        [-68., -27.],
        [-60., -52.],
        [-46., -142.],
        [-24., -160.],
        [-1., -166.],
        [15., -167.],
    ],
    &[
        [53., -166.],
        [35., -120.],
        [40., -108.],
        [39., -88.],
        [28., -74.],
        [23., -52.],
        [33., -43.],
        [30., -6.],
        [26., 9.],
        [13., 40.],
        [29., 48.],
    ],
    &[[-9., -87.], [96., -52.]],
    &[[29., 48.], [52., 19.], [73., 14.], [81., -17.], [96., -52.]],
    &[
        [-105., 63.],
        [-102., 36.],
        [-95., 11.],
        [-88., -2.],
        [-68., -27.],
    ],
    &[[-59., 89.], [-35., 5.]],
    &[[124., 86.], [118., 98.], [97., 126.], [66., 159.]],
    &[[-15., 143.], [6., 118.], [15., 96.], [23., 59.], [29., 48.]],
    &[[-15., 143.], [-22., 122.], [-59., 89.]],
    &[[-15., 143.], [-41., 162.]],
    &[[-77., 162.], [-59., 89.]],
];
const THATCH: Colour = [142, 124, 98];
const MOSSY: Colour = [120, 116, 84];
const BOARDS: Colour = [104, 78, 58];
const PAPER: Colour = [226, 220, 204];
const IRON: Colour = [104, 82, 72];
const PADDY: Colour = [136, 164, 72];
const RIPE: Colour = [204, 180, 88];
const GREENS: Colour = [104, 134, 66];
const MEADOW: Colour = [122, 140, 80];
const LANE: Colour = [172, 164, 148];

pub(super) fn village(s: &mut Site) {
    let old = s.phase == Some("old");
    s.block(MEADOW, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    for lane in LANES {
        for w in lane.windows(2) {
            let ends = [Vec2::from(w[0]), Vec2::from(w[1])];
            let wide = if old { 2.2 } else { 3.6 };
            s.walling(LANE, ends, wide, [0., LOW + 0.08]);
        }
    }
    for (i, &[x, z, l, w, turn]) in HOUSES.iter().enumerate() {
        let steep = w > 8.6 && l > 13. || old && w > 7.4;
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            if steep {
                praying_hands(s, l, w, i);
            } else if !old || i % 2 == 0 {
                plain(s, l, w);
            }
        });
    }
    temple(s);
    fields(s);
    s.cedars(HALF - 3., 170, [11., 19.], |p| {
        let edge = p.x > 98. || p.y < -146. || p.y > 152. || p.x < -112.;
        let court = p.distance(Vec2::new(32., 139.)) < 24.;
        ((edge || court) && open(p, 11.)).then_some(LOW)
    });
}

/// Whether nothing is built within `r` of `p`.
fn open(p: Vec2, r: f32) -> bool {
    let house = |h: &[f32; 5]| p.distance(Vec2::new(h[0], h[1])) < r + 0.32 * (h[2] - 10.);
    let lane = |l: &&[[f32; 2]]| {
        l.windows(2).any(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            p.distance(a.lerp(b, t)) < 0.42 * r + 1.
        })
    };
    p.distance(Vec2::new(32., 139.)) > r + 5.
        && !HOUSES.iter().any(house)
        && !LANES.iter().any(lane)
}

/// A house whose roof is two thirds of it: `l` long under the ridge along `x`, `w` wide.
fn praying_hands(s: &mut Site, l: f32, w: f32, seed: usize) {
    let (eaves, thick) = (LOW + 2.7, 1.1);
    let rise = 0.8 * w.min(13.);
    let half = 0.5 * w + 0.5;
    let long = l + 0.6;
    let walls = [0., 0., l - 1.8, w - 1.2];
    s.block(GRANITE, [0., 0., l - 1.2, w - 0.6], 0., LOW + 0.3);
    s.block(BOARDS, walls, LOW + 0.3, eaves + 0.5);
    if s.near() {
        s.glazed(PAPER, walls, 3.2, 1.9, [LOW + 0.8, LOW + 2.4]);
    }
    let thatch = if seed.is_multiple_of(3) {
        MOSSY
    } else {
        THATCH
    };
    let slab = [
        Vec2::new(-half, 0.),
        Vec2::new(0., rise),
        Vec2::new(half, 0.),
        Vec2::new(half - thick, 0.),
        Vec2::new(0., rise - 1.6 * thick),
        Vec2::new(thick - half, 0.),
    ];
    let floor = Vec3::Y * eaves;
    s.pierced(thatch, floor, Vec2::Y, &slab, long);
    let (in_, up) = (half - 0.8 * thick, rise - 1.3 * thick);
    let gable = [Vec2::new(-in_, 0.), Vec2::new(0., up), Vec2::new(in_, 0.)];
    s.pierced(BOARDS, floor, Vec2::Y, &gable, l - 1.4);
    for (lo, hi) in [(0., 0.3), (0.3, 0.6), (0.6, 1.)] {
        let wide = 2. * half * (1. - 0.5 * (lo + hi));
        let at = floor + Vec3::Y * 0.5 * (lo + hi) * rise;
        s.m.collide(at, Vec3::new(long, (hi - lo) * rise, wide));
    }
    if s.near() {
        // Paper windows for the silkworms, three floors of them.
        for (y, n) in [(0.6, 3), (0.26 * rise + 0.5, 2), (0.52 * rise + 0.4, 1)] {
            let wide = 0.72 * (1. - y / up) * in_;
            for side in [-1., 1.] {
                let x = side * (0.5 * l - 0.7);
                let ends = [Vec2::new(x, -side * wide), Vec2::new(x, side * wide)];
                s.openings_in(PAPER, ends, n, 1.1, [eaves + y, eaves + y + 1.2]);
            }
        }
    }
    // The ridge's own roll of thatch, pinned with sticks.
    let top = eaves + rise;
    s.taper(
        thatch,
        [0., 0., long, 1.5],
        top - 0.7,
        top + 0.35,
        [long, 0.6],
    );
    if s.full() {
        for i in 0..5 {
            let x = (i as f32 - 2.) * 0.2 * long;
            let at = |z: f32| Vec3::new(x, top + 0.1, z);
            s.rod(BOARDS, at(-1.2), at(1.2), 0.1);
        }
    }
}

/// A house with a low iron roof.
fn plain(s: &mut Site, l: f32, w: f32) {
    let walls = [0., 0., l - 1.4, w - 1.4];
    s.block(BOARDS, walls, 0., LOW + 4.4);
    if s.near() {
        s.glazed(PAPER, walls, 3.4, 1.5, [LOW + 1., LOW + 2.4]);
    }
    s.ridged(IRON, [0., 0., l, w], LOW + 4.4, 0.27 * w);
}

/// Myozen-ji, the temple, thatched like its neighbours, and its bell over the gate.
fn temple(s: &mut Site) {
    s.placed(Vec2::new(32., 139.), 0.33, |s| {
        s.block(GRANITE, [0., 0., 17., 15.], 0., LOW + 0.9);
        s.block(BOARDS, [0., 0., 14., 12.], LOW + 0.9, LOW + 4.8);
        s.glazed(PAPER, [0., 0., 14., 12.], 3., 1.8, [LOW + 1.4, LOW + 3.9]);
        let look = Style {
            roof: THATCH,
            laid: Finish::Matte,
            ..TEMPLE
        };
        s.irimoya(look, [0., 0., 14., 12.], LOW + 4.6, [2., 7.4]);
    });
    s.placed(Vec2::new(7., 130.), 0.33, |s| {
        s.posts(BOARDS, [0., 0., 4., 4.], [LOW, LOW + 5.4], [1, 1], 0.4);
        s.post(
            DARK,
            Vec2::ZERO,
            &[(0.6, LOW + 3.6), (0.5, LOW + 4.8), (0.1, LOW + 5.1)],
            8,
        );
        s.ridged(THATCH, [0., 0., 6.4, 6.4], LOW + 5.4, 3.6);
    });
}

/// Rice, and a few rows of vegetables, wherever there's room.
fn fields(s: &mut Site) {
    let turn = Vec2::from_angle(0.31);
    for i in -11..=11 {
        for k in -14..=14 {
            let p = turn.rotate(Vec2::new(15. * i as f32, 12.5 * k as f32));
            let inside = p.x.abs() < HALF.x - 10. && p.y.abs() < HALF.y - 9.;
            if !inside || !open(p, 12.6) {
                continue;
            }
            let seed = (i * 31 + k * 7 + 900) as usize;
            let c = [PADDY, RIPE, PADDY, GREENS][seed % 4];
            s.placed(p, 0.31, |s| s.block(c, [0., 0., 13.4, 11.], 0., LOW + 0.22));
        }
    }
}
