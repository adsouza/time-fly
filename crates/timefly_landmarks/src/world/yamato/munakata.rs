//! Hetsu-miya of Munakata, the shrine on the shore for the goddess of an island that nobody may
//! land on. `+z` is the front, to the north-west.
use super::*;

const HALF: Vec2 = Vec2::new(36., 46.);
/// Bare red-brown wood and shingles as thin as a finger.
const OLD: Style = Style {
    post: [160, 82, 58],
    roof: [128, 112, 94],
    gable: LIME,
    ..SHRINE
};

pub(super) fn hetsumiya(s: &mut Site) {
    s.block([108, 112, 76], [0., 0., 72., 92.], 0., LOW);
    s.block(GRAVEL, [0., 6., 44., 78.], 0., LOW + 0.08);
    s.block([186, 178, 160], [0., 30., 5., 31.], 0., LOW + 0.16);
    // The main hall of 1578, its front roof running out over the steps.
    let lo = LOW + 1.5;
    s.block(GRANITE, [0., -1., 15., 14.6], 0., LOW + 0.5);
    s.posts(OLD.post, [0., -2., 11., 8.], [0., lo], [5, 3], 0.4);
    s.block(OLD.post, [0., -1.4, 13., 10.6], lo - 0.3, lo);
    s.shut_room(OLD, [0., -2.6, 10.4, 7.], [lo, lo + 4.], 5);
    s.climb(
        WOOD,
        Vec3::new(0., LOW + 0.5, 6.2),
        Vec3::new(0., lo, 3.8),
        6.,
        LOW,
    );
    for u in [-4.4, -1.5, 1.5, 4.4] {
        s.block(OLD.post, [u, 5.4, 0.36, 0.36], LOW + 0.4, lo + 3.2);
    }
    s.block(OLD.post, [0., 5.4, 9.4, 0.3], lo + 2.9, lo + 3.3);
    s.nagare(OLD, [0., -2.6, 14.6], [6.6, 10.2], [lo + 3.6, 5.4]);
    // The hall of worship of 1590, end on, open on every side.
    let floor = LOW + 0.9;
    let at = [0., 15.4, 7., 11.];
    s.block(GRANITE, [0., 15.4, 9., 13.], 0., LOW + 0.3);
    s.block([150, 116, 84], [0., 15.4, 7.6, 11.6], LOW, floor);
    s.posts(OLD.post, at, [LOW, floor + 3.4], [2, 5], 0.36);
    s.placed(Vec2::new(0., 15.4), 0.5 * PI, |s| {
        s.nagare(OLD, [0., 0., 14.], [5., 5.], [floor + 3.6, 3.8]);
        for v in [-1., 1.] {
            let foot = [v * 5.6, 0., 0.2, 6.6];
            s.taper(LIME, foot, floor + 3.4, floor + 6.4, [0.2, 0.6]);
        }
    });
    // The fence round the goddess's own ground.
    let ring = [
        [-3.8, 6.8],
        [-10., 6.8],
        [-10., -10.8],
        [10., -10.8],
        [10., 6.8],
        [3.8, 6.8],
    ]
    .map(Vec2::from);
    for w in ring.windows(2) {
        s.walling(OLD.post, [w[0], w[1]], 0.16, [LOW, LOW + 2.]);
        s.walling(OLD.roof, [w[0], w[1]], 0.9, [LOW + 2., LOW + 2.2]);
    }
    // The low houses where the guests sit, and the gate.
    let tiled = Style { wall: LIME, ..OLD };
    for v in [-1., 1.] {
        let run = [Vec2::new(v * 11., 9.), Vec2::new(v * 11., 30.)];
        let run = if v > 0. { run } else { [run[1], run[0]] };
        s.covered_way(tiled, run, 4., [LOW + 0.2, 2.8], true);
    }
    s.block(GRANITE, [0., 30., 9., 5.6], 0., LOW + 0.4);
    let gate = [0., 30., 6., 3.4];
    s.posts(OLD.post, gate, [LOW + 0.4, LOW + 4.2], [3, 2], 0.42);
    s.block(OLD.wall, [0., 30., 7., 4.4], LOW + 4.2, LOW + 4.8);
    s.irimoya(OLD, gate, LOW + 4.8, [1.7, 3.]);
    for v in [-1., 1.] {
        let run = [Vec2::new(v * 3.6, 30.), Vec2::new(v * 26., 30.)];
        s.walling(LIME, run, 0.5, [0., LOW + 1.8]);
        s.walling(TILE, run, 1.2, [LOW + 1.8, LOW + 2.1]);
        for z in [35., 39., 43.] {
            s.stone_lantern(Vec2::new(v * 4.4, z), LOW, 2.4);
        }
    }
    s.placed(Vec2::new(0., 41.), 0., |s| {
        s.torii([GRANITE; 2], 4.6, [LOW, 5.]);
    });
    // The holy oak, with a rope round it.
    let oak = Vec2::new(-16.5, 0.);
    s.post(
        TRUNK,
        oak,
        &[(1., 0.), (0.8, 5.), (0.5, 9.)],
        s.steps(9, 7, 5),
    );
    s.post(
        [222, 208, 164],
        oak,
        &[(1.02, LOW + 1.6), (1.02, LOW + 1.95)],
        s.steps(9, 7, 5),
    );
    for k in 0..s.steps(7, 5, 3) {
        let q = oak + radial(k, 7) * if k == 0 { 0. } else { 3. };
        let y = if k == 0 { 14. } else { 10.4 + 1.4 * spread(k) };
        let crown = [(1.4, y - 5.), (3., y - 3.), (2.2, y - 0.9), (0., y)];
        s.post([80, 104, 58], q, &crown, s.steps(8, 6, 5));
    }
    s.cedars(HALF - 3., 120, [13., 20.], |p| {
        (p.x.abs() > 27. || p.y < -17. && p.x.abs() > 3. || p.y < -22.).then_some(LOW)
    });
}
