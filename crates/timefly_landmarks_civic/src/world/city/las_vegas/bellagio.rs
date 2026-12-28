//! Bellagio (1998): a tower of three curved wings round a cupola, over a village front on a lake
//! of its own, where the fountains dance.
//!
//! The lake, the tower and the wings below it are the mapped ones. The nozzles are as many of each
//! kind as Bellagio has (<https://en.wikipedia.org/wiki/Fountains_of_Bellagio>); where each stands
//! is laid out from the look of the show, a long bow with a large ring in the middle and a smaller
//! one to either side, since no plan of them is published.
use super::plans::{Plan, Windows};
use super::*;
use timefly_landmarks_kit::fountains::{Jet, Nozzle, row};

const CREAM: Colour = [226, 206, 168];
const OCHRE: Colour = [214, 164, 100];
const RUSSET: Colour = [186, 104, 72];
const TERRACOTTA: Colour = [176, 96, 66];
const DEEP: Colour = [18, 66, 78];
const LAKE_M: f32 = 0.62;
const WINDOWS: Windows = Windows {
    pane: [70, 78, 82],
    storey: 3.3,
    bay: 4.1,
    share: [0.5, 0.56],
};

/// The bow along the boulevard, from its north end to its south.
fn bow(t: f32) -> Vec3 {
    Vec3::new(
        176. - 24. * (PI * t).sin() - 8. * t,
        LAKE_M,
        -112. + 244. * t,
    )
}
/// The large ring and the two small ones: middle and radius.
const RINGS: [([f32; 2], f32); 3] = [([116., 8.], 30.), ([126., -62.], 17.), ([130., 80.], 17.)];

fn round(ring: usize, share: f32) -> impl Fn(f32) -> Vec3 {
    let ([x, z], r) = RINGS[ring];
    move |t| {
        let p = Vec2::from_angle(TAU * t) * r * share;
        Vec3::new(x + p.x, LAKE_M, z + p.y)
    }
}

fn jets() -> Vec<Jet> {
    use Nozzle::{ExtremeShooter, MiniShooter, Oarsman, SuperShooter};
    // Rows beside the bow, `off` metres nearer the boulevard.
    let beside = |off: f32| move |t: f32| bow(t) + Vec3::X * off;
    let mut all: Vec<Jet> = row(MiniShooter, 250, false, beside(2.)).collect();
    all.extend(row(MiniShooter, 250, false, beside(-2.)));
    all.extend(row(SuperShooter, 100, false, beside(0.)));
    all.extend(row(Oarsman, 80, false, beside(6.)));
    all.extend(row(ExtremeShooter, 16, false, |t| bow(0.04 + 0.92 * t)));
    all.extend(row(MiniShooter, 140, true, round(0, 1.)));
    all.extend(row(SuperShooter, 44, true, round(0, 0.86)));
    all.extend(row(Oarsman, 60, true, round(0, 0.5)));
    for side in [1, 2] {
        all.extend(row(MiniShooter, 79, true, round(side, 1.)));
        all.extend(row(SuperShooter, 24, true, round(side, 0.8)));
        all.extend(row(Oarsman, 34, true, round(side, 0.55)));
    }
    all
}

/// A house of the village on the shore: `[x, z, w, d]` and its eaves' height.
fn house(s: &mut Site, c: Colour, p: [f32; 4], eaves: f32) {
    let [x, z, w, d] = p;
    s.masonry(c, p, 0., eaves);
    s.taper(
        TERRACOTTA,
        [x, z, w + 1.6, d + 1.6],
        eaves,
        eaves + 0.28 * w.min(d),
        [0.35 * w, 0.2 * d],
    );
}

pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("bellagio");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.raised(CREAM, ring, [0., 13.]);
    }
    if s.near() {
        s.cornice_on(PALE, &podium, [12.4, 13.8], 0.7);
    }
    let tower = plan.ring("tower");
    s.tower_on(CREAM, &tower, [13., 111.], WINDOWS);
    // The top floors stand under a deep cornice, with a lighter storey over it.
    s.raised(PALE, &tower, [111., 118.]);
    if s.near() {
        s.band_on(PALE, &tower, [110., 111.6], 1.6);
        s.band_on(PALE, &tower, [117., 118.6], 1.2);
        s.band_on(OCHRE, &tower, [34., 35.2], 0.5);
    }
    // The cupola where the wings meet.
    let dome = plan.ring("dome");
    let mid = dome.iter().sum::<Vec2>() / dome.len() as f32;
    let at = [mid.x, mid.y];
    s.turn(
        PALE,
        at,
        &[(11., 118.), (11., 131.), (12., 131.5), (12., 133.)],
    );
    s.dome_on(COPPER, at, 133., 10.6, 13.);
    s.turn(PALE, at, &[(2.6, 145.), (2.6, 149.), (0., 155.)]);
    if s.near() {
        for i in 0..12 {
            let p = mid + radial(i, 12) * 11.6;
            s.rod(PALE, point(p, 118.), point(p, 131.5), 0.6);
            let q = mid + radial(2 * i + 1, 24) * 11.05;
            s.block(DARK, [q.x, q.y, 1.4, 1.4], 120., 129.);
        }
    }
    // The village on the west shore.
    for (i, (z, eaves)) in [
        (-56., 15.),
        (-40., 19.),
        (-22., 14.),
        (-6., 18.),
        (9., 15.),
        (29., 17.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [OCHRE, RUSSET, CREAM][i % 3];
        house(s, c, [39., z, 11., 13.], eaves);
    }
    // Via Bellagio: glass domes joined by glass vaults, along the north shore.
    let knots = [[50., -108.], [85., -128.], [122., -129.], [157., -140.]].map(Vec2::from);
    for pair in knots.windows(2) {
        let way = pair[1] - pair[0];
        let long = way.length();
        s.placed((pair[0] + pair[1]) * 0.5, way.to_angle() + 0.5 * PI, |s| {
            s.barrel(GLASS, [0., 0., 9., long], 13., 19.);
        });
    }
    for k in knots {
        s.vault(GLASS, [k.x, k.y, 14., 14.], 13., 22.);
    }
    s.lake_on(DEEP, &plan.ring("lake"), LAKE_M);
    if s.near() {
        // Thinner from afar, where neighbours run together.
        let every = s.steps(1, 2, 2);
        let show = jets().into_iter().enumerate();
        s.m.jets.extend(
            show.filter(|(i, j)| i % every == 0 || j.nozzle != Nozzle::MiniShooter)
                .map(|(_, j)| j),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_landmarks_kit::parts::within;

    #[test]
    fn every_nozzle_bellagio_has_stands_in_the_lake() {
        let lake = Plan::of("bellagio").ring("lake");
        let all = jets();
        for kind in Nozzle::BELLAGIO {
            let n = all.iter().filter(|j| j.nozzle == kind).count();
            assert_eq!(n, kind.count(), "{kind:?}");
        }
        for j in &all {
            assert!(within(&lake, j.foot.xz()), "{:?} is ashore", j.foot);
            assert!((j.sways.length() - 1.).abs() < 1e-3);
        }
    }
}
