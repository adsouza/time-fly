use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "botanical-building" => {
            s.barrel(BRICK, [25., 0., 17., 38.], 3., 13.);
            s.barrel(BRICK, [-25., 0., 17., 38.], 3., 13.);
            s.rotunda(BRICK, [0., 0., 22., 22.], 0., 21.);
            s.masonry(SAND, [25., 0., 16., 34.], 0., 5.);
            s.masonry(SAND, [-25., 0., 16., 34.], 0., 5.);
            s.pool(WATER, [0., 49., 18., 56.], 0., 1.);
        }
        "gaslamp-quarter" => {
            s.pitched(BRICK, [18., 0., 18., 82.], 17.);
            s.pitched(BRICK, [-18., 0., 18., 82.], 17.);
            s.dial(SAND, [13., 36., 7., 7.], 0., 25.);
            s.masonry(ROSE, [-18., -24., 19., 25.], 0., 21.);
        }
        "maritime-museum-of-san-diego" => {
            s.oval(TILE, [0., 0., 82., 12.], 0., 6.);
            s.needle(SAND, [21., 0., 2., 3.], 6., 41.);
            s.needle(SAND, [-21., 0., 2., 3.], 6., 41.);
            s.needle(SAND, [0., 0., 2., 3.], 6., 47.);
            s.sail(WHITE, [21., 0., 18., 7.], 11., 35.);
            s.sail(WHITE, [-21., 0., 18., 7.], 11., 35.);
        }
        "mission-basilica-san-diego-de-alcala" => {
            s.pitched(SAND, [0., 0., 13., 42.], 12.);
            s.gate(WHITE, [11., 20., 4., 3.], 0., 12.);
            s.gate(WHITE, [-11., 20., 4., 3.], 0., 12.);
            s.gate(WHITE, [11., 20., 5., 4.], 0., 16.);
            s.pitched(SAND, [-18., -16., 31., 8.], 8.);
        }
        "mt-soledad-national-veterans-memorial" => {
            s.ring(SAND, Vec2::new(0., 0.), [11., 14.], 0., 2.);
            s.block(WHITE, [0., 0., 2., 2.], 0., 13.);
            s.block(WHITE, [0., 0., 8., 2.], 8., 10.);
        }
        "museum-of-us" => {
            s.pitched(SAND, [0., 0., 62., 28.], 18.);
            s.rotunda(BLUE, [0., 0., 24., 24.], 14., 34.);
            s.dial(PALE, [24., 9.4, 10., 10.], 0., 61.);
            s.gate(SAND, [0., 14., 12., 4.], 0., 21.);
        }
        "old-point-loma-lighthouse" => {
            s.pitched(WHITE, [0., 0., 12., 9.], 8.);
            s.drum(WHITE, [0., -3., 4., 4.], 0., 12.);
            s.ring(DARK, Vec2::new(0., -3.), [2., 3.], 12., 13.);
            s.oval(DARK, [0., -3., 4., 4.], 12., 15.);
        }
        "san-diego-air-space-museum" => {
            s.ring(PALE, Vec2::new(0., 0.), [22.5, 40.], 0., 14.);
            s.vault(GLASS, [0., 0., 47., 47.], 12., 16.);
            s.belfry(WHITE, [12., 36., 6., 6.], 0., 26.);
            s.belfry(WHITE, [-12., 36., 6., 6.], 0., 26.);
        }
        "san-diegocoronado-bridge" => {
            coronado(s);
        }
        "uss-midway-museum" => {
            s.oval(TILE, [0., 0., 278., 39.], 0., 14.);
            s.block(METAL, [0., 0., 289., 62.], 14., 18.);
            s.masonry(TILE, [4., 23., 49., 13.], 18., 34.);
            s.truss(METAL, [8., 23., 10., 10.], 34., 61.);
            s.deck();
        }
        _ => return None,
    }
    Some(())
}

// Midpoints between the two surveyed carriageways, from the Coronado
// shore around the bend to the San Diego approach. Heights above the bay.
fn coronado(s: &mut Site) {
    let course = [
        [-1110., -368., 7.],
        [-1037., -152., 17.],
        [-970., 32., 26.],
        [-925., 117., 31.],
        [-870., 186., 35.],
        [-817., 235., 39.],
        [-725., 300., 45.],
        [-668., 325., 48.],
        [-599., 348., 51.],
        [-502., 361., 55.],
        [-405., 354., 58.],
        [-303., 336., 60.],
        [-3., 216., 61.],
        [295., 114., 58.],
        [594., 10., 45.],
        [809., -69., 33.],
        [1056., -152., 19.],
        [1181., -196., 12.],
    ];
    for &[[x, z, y], [u, v, h]] in course.array_windows() {
        let delta = Vec2::new(u - x, v - z);
        let length = delta.length();
        let mut span = Site {
            founded: false,
            m: Model::default(),
            lod: s.lod,
            phase: s.phase,
        };
        // Overlap at the turns and keep the deck colliders in each
        // segment's axes so the inside of the bend stays open.
        span.roadway(BLUE, [24., 3.5], (length / 12.).ceil() as usize, |t| {
            Vec3::new(x - 2. + t * (length + 4.), y + (h - y) * t, z)
        });
        let bays = (length / 100.).ceil() as usize;
        for i in 0..bays {
            let t = i as f32 / bays as f32;
            let top = y + (h - y) * t - 3.4;
            let at = x + length * t;
            span.block(STONE, [at, z, 4., 14.], -3., top);
            span.block(STONE, [at, z, 5., 22.], top - 1.8, top);
        }
        s.m.extend_turned(span.m, Vec2::new(x, z), delta.to_angle());
    }
}
