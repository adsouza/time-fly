use super::super::super::tests::{at, at_lod, occupied};
use super::*;
use timefly_core::landmarks::table::shipped;

const TRINITY: &str = "newyorkcity-trinity-church";
const ST_PAULS: &str = "newyorkcity-st-pauls-chapel";
const OLD_ST_PATRICKS: &str = "newyorkcity-old-st-patricks-cathedral";
const RIVERSIDE: &str = "newyorkcity-riverside-church";
const PARISH_HOUSE: &str = "newyorkcity-riverside-church-parish-house";
const ST_JOHN: &str = "newyorkcity-cathedral-of-st-john-the-divine";
const ALL: [&str; 6] = [
    TRINITY,
    ST_PAULS,
    OLD_ST_PATRICKS,
    RIVERSIDE,
    PARISH_HOUSE,
    ST_JOHN,
];

fn points(m: &Model) -> Vec<Vec3> {
    let mut out = Vec::new();
    for (_, mesh) in m.looks() {
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        out.extend(at.as_float3().unwrap().iter().map(|&p| Vec3::from(p)));
    }
    out
}

fn triangles(m: &Model) -> usize {
    let count = |mesh: &Mesh| mesh.indices().map_or(mesh.count_vertices(), |i| i.len()) / 3;
    m.looks().iter().map(|(_, mesh)| count(mesh)).sum()
}

/// Whether a church is solid at a point of its own frame.
fn solid(m: &Model, id: &str, [x, y, z]: [f32; 3]) -> bool {
    let c = middle(id.trim_start_matches("newyorkcity-"));
    occupied(m, x - c.x, y, z - c.y)
}

#[test]
fn every_stage_is_as_tall_as_the_table_says_and_stays_on_its_ground() {
    let mut wrong = Vec::new();
    for id in ALL {
        let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
        let [long, wide] = entry.footprint.rect.map(|v| 0.5 * v as f32);
        for stage in &entry.stages {
            let year = stage.from.get();
            let p = points(&at(id, year));
            let lo = p.iter().copied().reduce(Vec3::min).unwrap();
            let hi = p.iter().copied().reduce(Vec3::max).unwrap();
            let said = stage.top_m.unwrap() as f32;
            let reach = lo.abs().max(hi.abs());
            if (hi.y - said).abs() > 0.5 || lo.y < -0.1 || reach.x > long || reach.z > wide {
                wrong.push(format!("{id} {year}: {lo} to {hi}, not {said} m high"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_church_far_away_is_as_tall_as_close_by() {
    for id in ALL {
        let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
        for stage in &entry.stages {
            for lod in [Lod::Mid, Lod::Far] {
                let top = |m: &Model| points(m).iter().map(|p| p.y).fold(0., f32::max);
                let year = stage.from.get();
                let [near, far] = [at(id, year), at_lod(id, year, lod)].map(|m| top(&m));
                assert!(
                    (near - far).abs() < 0.5,
                    "{id} {year} {lod:?}: {near} {far}"
                );
            }
        }
    }
}

#[test]
fn a_church_far_away_is_made_of_less() {
    for id in ALL {
        let [full, mid, far] =
            [Lod::Full, Lod::Mid, Lod::Far].map(|lod| triangles(&at_lod(id, 2026, lod)));
        assert!(full <= 30_000, "{id}: {full}");
        assert!(mid < full && far < mid, "{id}: {full} {mid} {far}");
        assert!(far <= 5_500, "{id}: {far}");
    }
}

#[test]
fn trinitys_spires_are_solid_in_their_own_times() {
    let [second, upjohn, now] = [1800, 1850, 2026].map(|y| at(TRINITY, y));
    assert!(!solid(&second, TRINITY, [0., 70., 0.]), "200 feet, not 281");
    for m in [&upjohn, &now] {
        assert!(solid(m, TRINITY, [0., 70., 0.]), "the spire of 1846");
        assert!(!solid(m, TRINITY, [12., 20., 0.]), "the air over Broadway");
    }
    // The Manning Wing south of the choir.
    assert!(solid(&now, TRINITY, [-42., 6., 20.]));
    assert!(!solid(&upjohn, TRINITY, [-42., 6., 20.]));
}

#[test]
fn st_pauls_chapel_got_its_spire_at_the_hudsons_end() {
    let [before, after] = [1770, 1800].map(|y| at(ST_PAULS, y));
    assert!(!solid(&before, ST_PAULS, [-16., 40., 0.]));
    assert!(solid(&after, ST_PAULS, [-16., 40., 0.]));
    assert!(!solid(&after, ST_PAULS, [16., 40., 0.]), "none on Broadway");
}

#[test]
fn riversides_tower_stands_at_the_end_of_its_nave() {
    let m = at(RIVERSIDE, 2026);
    assert!(solid(&m, RIVERSIDE, [-27.3, 100., -3.3]), "the tower");
    assert!(solid(&m, RIVERSIDE, [10., 38., -3.6]), "the nave's roof");
    assert!(!solid(&m, RIVERSIDE, [10., 60., -3.6]), "the air over it");
    assert!(!solid(&m, RIVERSIDE, [10., 5., 30.]), "the neighbour's lot");
}

#[test]
fn st_john_the_divine_grew_from_its_choir_and_was_never_finished() {
    let [choir, rising, nave, now] = [1915, 1929, 1950, 2026].map(|y| at(ST_JOHN, y));
    let on = |m: &Model, p| solid(m, ST_JOHN, p);
    for m in [&choir, &rising, &nave, &now] {
        assert!(on(m, [50., 30., 0.]), "the choir");
        assert!(on(m, [11.6, 47., 0.]), "the dome");
        assert!(!on(m, [11.6, 60., 0.]), "the tower that never rose over it");
    }
    let over_the_nave = [-40., 45., 0.];
    assert!(!on(&choir, over_the_nave) && !on(&rising, over_the_nave));
    assert!(on(&nave, over_the_nave) && on(&now, over_the_nave));
    assert!(on(&rising, [-41., 8., 20.4]), "the nave's walls of 1929");
    // Only the south tower rises over the front.
    assert!(on(&now, [-80., 52., 23.]) && !on(&nave, [-80., 52., 23.]));
    assert!(!on(&now, [-80., 52., -23.]));
}
