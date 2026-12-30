use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "apple-park" => {
            s.apple();
        }
        "california-academy-of-sciences" => {
            s.curtain(GLASS, [0., 0., 118., 92.], 0., 13.);
            s.block(GRASS, [0., 0., 137., 108.], 13., 15.);
            s.vault(GRASS, [30., 10., 39., 41.], 15., 24.);
            s.vault(GRASS, [-30., 10., 39., 41.], 15., 24.);
            s.vault(GRASS, [0., -23., 31., 23.], 15., 19.);
        }
        "coit-tower" => {
            s.oval(PALE, [0., 0., 24., 24.], 0., 6.);
            s.drum(PALE, [0., 0., 9., 9.], 6., 58.);
            s.ring(PALE, Vec2::new(0., 0.), [4.5, 6.], 58., 64.);
            s.coit();
        }
        "ferry-building" => {
            s.pitched(PALE, [0., 0., 197., 34.], 19.);
            s.dial(PALE, [0., 8., 13., 13.], 0., 75.);
            s.gate(SAND, [29., 16., 16., 6.], 0., 17.);
            s.gate(SAND, [-29., 16., 16., 6.], 0., 17.);
        }
        "lombard-street" => lombard::build(s),
        "painted-ladies" => {
            s.ladies();
        }
        "palace-of-fine-arts"
        | "palace-north-colonnade"
        | "palace-south-colonnade"
        | "palace-exhibition-hall" => palace_of_fine_arts::build(s, name),
        "salesforce-tower" => {
            s.salesforce();
        }
        "san-francisco-city-hall" => {
            s.masonry(STONE, [0., 0., 119., 72.], 0., 24.);
            s.portico(PALE, [0., 39., 41., 13.], 0., 30.);
            s.rotunda(TILE, [0., 0., 35., 35.], 24., 83.);
            s.needle(GOLD, [0., 0., 4., 6.], 82., 94.);
        }
        "san-francisco-museum-of-modern-art" => {
            s.masonry(BRICK, [0., 0., 55., 49.], 0., 29.);
            s.drum(TILE, [0., 0., 24., 24.], 29., 47.);
            s.masonry(WHITE, [0., -34., 68., 37.], 0., 66.);
        }
        "san-franciscooakland-bay-bridge" => {
            s.suspension(METAL, [-775., 0., 1550., 32.], 63., 160.);
            s.suspension(METAL, [775., 0., 1550., 32.], 63., 160.);
            s.block(STONE, [0., 0., 47., 43.], 0., 93.);
            s.viaduct([-1550., -1925.], [63., 26.], 32.);
            // Yerba Buena Island. The surveyed tunnel starts within the
            // western span's last bay and exits at the eastern viaduct.
            s.block(TILE, [1602., -2., 106., 22.], 56., 63.);
            for side in [-1., 1.] {
                s.block(STONE, [1565., -2. + side * 15., 176., 8.], 46., 76.);
            }
            s.block(STONE, [1565., -2., 176., 24.], 74., 76.);
            s.vault(GRASS, [1565., -2., 176., 38.], 76., 94.);
            // The soffit leaves both carriageways open through the hill.
            s.shell(PALE, s.steps(24, 14, 8), 1, |u, v| {
                let a = u * PI;
                Vec3::new(1476. + 178. * v, 68. + 6. * a.sin(), -2. + 11. * a.cos())
            });
        }
        "transamerica-tower" => {
            s.shard(WHITE, [0., 0., 55., 55.], 0., 260.);
            s.masonry(WHITE, [15., 0., 7., 12.], 62., 163.);
            s.masonry(WHITE, [-15., 0., 7., 12.], 62., 163.);
            s.pyramid();
        }
        _ => return None,
    }
    Some(())
}
