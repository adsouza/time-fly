use super::*;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::power_plants::shipped;

fn plant(style: Style, [length, width]: [f32; 2], mw: f32, units: u8) -> PowerPlant {
    PowerPlant {
        style,
        at_m: [0., 0.],
        works_m: [length, width],
        mw,
        units,
        cells: 3,
        towers_m: Vec::new(),
        seed: 7,
    }
}

/// The largest and the smallest works of each kind in the table.
fn samples() -> Vec<PowerPlant> {
    use Style::*;
    vec![
        plant(Brick, [170., 89.], 220., 4),
        plant(Brick, [45., 40.], 20., 1),
        plant(Coal, [640., 310.], 4000., 8),
        plant(Coal, [60., 55.], 50., 1),
        plant(Steam, [568., 250.], 3000., 8),
        plant(Steam, [60., 55.], 100., 1),
        plant(CombinedCycle, [496., 140.], 2400., 8),
        plant(CombinedCycle, [46., 90.], 100., 1),
        plant(GasTurbine, [208., 60.], 800., 8),
        plant(GasTurbine, [35., 35.], 100., 1),
        plant(Nuclear, [790., 210.], 8000., 8),
        plant(Nuclear, [90., 90.], 600., 1),
        plant(Boxed, [410., 210.], 4000., 4),
        plant(Boxed, [90., 90.], 600., 1),
        plant(Geothermal, [200., 85.], 300., 4),
        plant(Geothermal, [40., 35.], 10., 1),
        plant(Biomass, [150., 75.], 200., 3),
        plant(Biomass, [55., 35.], 20., 1),
        plant(Hydro, [447., 90.], 2000., 8),
        plant(Hydro, [25., 12.], 100., 1),
    ]
}

fn reach(m: &Model) -> (Vec3, Vec3) {
    m.triangles()
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

#[test]
fn every_plant_keeps_to_its_works() {
    for p in samples() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = power_plant(&p, lod);
            let (lo, hi) = reach(&m);
            let half = Vec2::from(p.works_m) / 2. + 3.;
            let kept = hi.x <= half.x && lo.x >= -half.x && hi.z <= half.y && lo.z >= -half.y;
            assert!(kept, "{:?} {:?} {lod:?}: {lo} to {hi}", p.style, p.works_m);
            assert!(hi.y > 8. && hi.y < 260. && lo.y < -5., "{:?}", p.style);
            let many = m.triangles().count();
            let most = if lod == Lod::Full {
                40_000
            } else if lod == Lod::Mid {
                20_000
            } else {
                2_500
            };
            assert!(many < most, "{:?} {lod:?}: {many} triangles", p.style);
        }
    }
}

/// Every plant bears the company's logo (Tony, 2027-01-01), on sides that look different ways, and
/// nothing stands in front of it.
#[test]
fn every_plant_bears_the_logo_in_plain_sight() {
    for p in samples() {
        let m = power_plant(&p, Lod::Full);
        let clear = |logo: &super::super::paintings::Painting| {
            let n = logo.corners.len() as f32;
            let at = logo.corners.iter().map(|c| c.at).sum::<Vec3>() / n;
            let out = logo.corners.iter().map(|c| c.out).sum::<Vec3>().normalize();
            // A sheet round a tower bulges out past the middle of its edges.
            let from = if logo.corners.len() > 4 { 3. } else { 0.5 };
            (0..12).all(|k| {
                let eye = at + out * (from + k as f32);
                !m.colliders.iter().any(|c| c.hits(eye, 0.))
            })
        };
        let seen: Vec<Vec3> = m
            .logos
            .iter()
            .filter(|l| clear(l))
            .map(|l| l.corners[0].out)
            .collect();
        assert!(
            seen.len() >= 2,
            "{:?} {:?}: {} of {}",
            p.style,
            p.works_m,
            seen.len(),
            m.logos.len()
        );
        assert!(
            seen.iter().any(|a| seen.iter().any(|b| a.dot(*b) < 0.1)),
            "{:?} shows it one way only",
            p.style
        );
    }
}

/// A sample of the real plants builds at every distance, with its cooling towers in their places.
#[test]
fn the_shipped_plants_build() {
    let (mut towers, mut built) = (0, 0);
    for e in shipped().entries.iter().step_by(61) {
        for stage in &e.stages {
            let Params::PowerPlant(p) = &stage.params else {
                panic!("{} is no power plant", e.id)
            };
            let m = power_plant(p, Lod::Mid);
            let (lo, hi) = reach(&m);
            let half = e.footprint.rect.map(|v| v as f32 / 2. + 3.);
            assert!(
                hi.x <= half[0] && lo.x >= -half[0] && hi.z <= half[1] && lo.z >= -half[1],
                "{} {:?}: {lo} to {hi} past {half:?}",
                e.name,
                p.style
            );
            assert!(!m.logos.is_empty() && !m.colliders.is_empty());
            for [x, z, across] in &p.towers_m {
                let top = YARD_M + PowerPlant::tower_height_m(*across);
                let rim = Vec2::new(*x, *z);
                assert!(
                    m.triangles()
                        .flatten()
                        .any(|v| (v.y - top).abs() < 0.1 && v.xz().distance(rim) < 0.35 * across)
                );
                towers += 1;
            }
            built += 1;
        }
    }
    assert!(built > 120 && towers > 5, "{built} plants, {towers} towers");
}
