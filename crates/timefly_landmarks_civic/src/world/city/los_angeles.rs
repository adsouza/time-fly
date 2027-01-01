use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    build_part_1(s, name)
        .or_else(|| build_part_2(s, name))
        .or_else(|| build_part_3(s, name))
        .or_else(|| build_part_4(s, name))
}

fn build_part_1(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ahmanson-theatre-mark-taper-forum" => {
            s.masonry(PALE, [0., -27., 63., 56.], 0., 29.);
            s.block(TILE, [0., -34., 42., 22.], 0., 39.);
            s.drum(WHITE, [0., 27., 46., 46.], 0., 14.);
            s.oval(PALE, [0., 27., 50., 50.], 14., 16.);
        }
        "apple-tower-theatre" => {
            s.masonry(PALE, [0., 0., 25., 54.], 0., 18.);
            s.dial(STONE, [-9., 23., 6., 6.], 0., 33.);
            s.gate(WHITE, [0., 28., 12., 3.], 0., 15.);
        }
        "bmo-stadium" => {
            s.field(DARK, [0., 0., 162., 205.], 0., 28.);
            s.block(WHITE, [63., 0., 35., 164.], 28., 33.);
            s.block(WHITE, [-63., 0., 35., 164.], 28., 33.);
            s.block(METAL, [0., -82., 117., 28.], 27., 38.);
        }
        "capitol-records" => {
            s.masonry(PALE, [0., 0., 49., 32.], 0., 7.);
            s.drum(WHITE, [0., 0., 30., 30.], 7., 46.);
            s.oval(WHITE, [0., 0., 35., 35.], 46., 47.);
            s.shard(METAL, [0., 0., 2., 2.], 47., 67.);
        }
        "cathedral-of-our-lady-of-the-angels" => {
            s.masonry(SAND, [0., 0., 57., 82.], 0., 27.);
            s.lean(PALE, [-19., -6., 25., 68.], 0., 37.);
            s.curtain(GOLD, [8., 42., 24., 5.], 0., 29.);
            s.masonry(SAND, [43., 34., 9., 10.], 0., 47.);
        }
        "crypto-com-arena" => {
            s.arena(METAL, [0., 0., 146., 180.], 0., 41.);
            s.curtain(GLASS, [0., 78., 96., 24.], 0., 24.);
            s.block(RED, [0., 90., 90., 2.], 25., 28.);
        }
        "dignity-health-sports-park" => {
            s.field(WHITE, [0., 0., 162., 212.], 0., 22.);
            s.barrel(WHITE, [65., 0., 35., 166.], 22., 35.);
            s.barrel(WHITE, [-65., 0., 35., 166.], 22., 35.);
        }
        "getty-center" => {
            s.masonry(PALE, [43., 10., 53., 64.], 0., 19.);
            s.masonry(PALE, [-43., 10., 53., 64.], 0., 19.);
            s.drum(WHITE, [0., -33., 44., 44.], 0., 27.);
            s.masonry(WHITE, [0., 50., 107., 22.], 0., 14.);
            s.lawn(GRASS, [0., 15., 22., 47.], 0., 1.);
        }
        "getty-villa" => {
            s.pitched(SAND, [24., 0., 13., 99.], 12.);
            s.pitched(SAND, [-24., 0., 13., 99.], 12.);
            s.pitched(SAND, [0., -45., 63., 22.], 16.);
            s.pool(WATER, [0., 0., 16., 72.], 0., 1.);
            s.portico(PALE, [0., -30., 29., 9.], 0., 11.);
        }
        "griffith-observatory" => {
            s.masonry(PALE, [0., 0., 86., 31.], 0., 12.);
            s.rotunda(TILE, [0., 0., 31., 31.], 12., 34.);
            s.rotunda(TILE, [33., 0., 18., 18.], 12., 22.);
            s.rotunda(TILE, [-33., 0., 18., 18.], 12., 22.);
            s.portico(PALE, [0., 19., 22., 9.], 0., 14.);
        }
        "hollywood-bowl" => {
            s.oval(STONE, [0., 0., 82., 45.], 0., 3.);
            s.barrel(WHITE, [0., -10., 55., 20.], 3., 28.);
            s.barrel(PALE, [0., -6., 45., 20.], 3., 24.);
            s.barrel(DARK, [0., -7., 36., 9.], 3., 19.);
        }
        "hollywood-sign" => {
            s.hollywood();
        }
        _ => return None,
    }
    Some(())
}

fn build_part_2(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "intuit-dome" => {
            s.arena(TILE, [0., 0., 170., 177.], 0., 38.);
            s.vault(METAL, [0., 0., 176., 182.], 31., 48.);
            s.curtain(GLASS, [36., 75., 70., 22.], 0., 22.);
        }
        "kia-forum" => {
            s.drum(RED, [0., 0., 123., 123.], 0., 23.);
            s.vault(WHITE, [0., 0., 126., 126.], 23., 31.);
            s.forum();
        }
        "la-brea-tar-pits-museum" => {
            s.pool(DARK, [0., 0., 65., 45.], 0., 1.);
            s.masonry(BRICK, [-12., -44., 51., 38.], 0., 11.);
            s.shard(METAL, [-8., -43., 23., 23.], 11., 18.);
        }
        "los-angeles-city-hall" => {
            s.masonry(PALE, [0., 0., 92., 63.], 0., 31.);
            s.setback(WHITE, [0., 0., 55., 45.], 31., 122.);
            s.shard(PALE, [0., 0., 22., 20.], 122., 138.);
        }
        "los-angeles-convention-center" => {
            s.masonry(WHITE, [0., 0., 215., 135.], 0., 17.);
            s.barrel(GLASS, [-82., 0., 47., 153.], 17., 35.);
            s.curtain(GLASS, [20., 70., 166., 24.], 0., 25.);
        }
        "los-angeles-county-museum-of-art" => {
            s.lacma();
        }
        "los-angeles-international-airport-lax" => {
            s.theme();
        }
        "los-angeles-memorial-coliseum" => {
            s.field(STONE, [0., 0., 209., 304.], 0., 24.);
            s.gate(PALE, [0., 145., 36., 14.], 0., 37.);
            s.gate(PALE, [30., 141., 24., 12.], 0., 28.);
            s.gate(PALE, [-30., 141., 24., 12.], 0., 28.);
            s.needle(GOLD, [0., 144., 4., 9.], 36., 47.);
        }
        "music-center" => {
            s.masonry(WHITE, [0., 0., 85., 62.], 0., 27.);
            s.portico(PALE, [0., 34., 80., 11.], 0., 28.);
            s.block(WHITE, [0., 0., 90., 80.], 28., 31.);
        }
        "olvera-street" => {
            s.pitched(SAND, [13., 0., 12., 122.], 9.);
            s.pitched(SAND, [-13., 0., 12., 122.], 9.);
            s.pitched(ROSE, [13., 34., 11., 38.], 13.);
            s.pitched(ROSE, [-13., 34., 11., 38.], 13.);
            s.lawn(PALE, [0., 0., 11., 112.], 0., 1.);
        }
        "pacific-design-center" => {
            s.curtain(BLUE, [0., 40., 195., 55.], 0., 28.);
            s.curtain(COPPER, [-20., -15., 140., 50.], 0., 39.);
            s.lean(RED, [28., -57., 135., 38.], 0., 56.);
        }
        "pinks-hot-dogs" => {
            s.masonry(WHITE, [0., 0., 14., 9.], 0., 4.);
            s.block(ROSE, [0., 5., 15., 3.], 2., 3.);
            s.block(ROSE, [0., 4., 9., 1.], 4., 6.);
        }
        _ => return None,
    }
    Some(())
}

fn build_part_3(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "rms-queen-mary" => {
            s.queen();
        }
        "randys-donuts" => {
            s.masonry(WHITE, [0., 0., 14., 10.], 0., 5.);
            s.donut();
        }
        "redondo-beach-station" => {
            s.block(STONE, [0., 0., 99., 9.], 0., 1.);
            s.barrel(COPPER, [26., 0., 9., 17.], 5., 7.);
            s.barrel(COPPER, [-26., 0., 9., 17.], 5., 7.);
            s.masonry(COPPER, [26., 0., 3., 3.], 0., 5.);
            s.masonry(COPPER, [-26., 0., 3., 3.], 0., 5.);
        }
        "riviera-country-club" => {
            s.pitched(SAND, [0., 0., 87., 20.], 13.);
            s.pitched(SAND, [32., 11., 19., 36.], 16.);
            s.pitched(SAND, [-32., 11., 19., 36.], 16.);
            s.rotunda(RED, [0., 6., 14., 14.], 12., 22.);
            s.lawn(GRASS, [0., 34., 62., 38.], 0., 1.);
        }
        "rose-bowl-stadium" => {
            s.field(PALE, [0., 0., 208., 263.], 0., 23.);
            s.masonry(WHITE, [-84., 0., 30., 114.], 19., 40.);
        }
        "santa-monica-pier" => {
            s.span(SAND, [0., 0., 302., 72.], 0., 8.);
            s.wheel(BLUE, [42., 12., 38., 15.], 8., 47.);
            s.masonry(ROSE, [-41., -12., 52., 20.], 8., 16.);
            s.barrel(WHITE, [9., -7., 23., 50.], 8., 21.);
        }
        "sofi-stadium" => {
            s.field(GLASS, [0., 0., 211., 284.], 0., 26.);
            s.sailroof();
        }
        "tcl-chinese-theatres" => {
            s.masonry(RED, [0., 0., 39., 43.], 0., 13.);
            s.pavilion([0., 15., 28., 21.], 0., 16.67, COPPER);
            s.belfry(RED, [17., 17., 6., 6.], 0., 25.);
            s.belfry(RED, [-17., 17., 6., 6.], 0., 25.);
        }
        "cinerama-dome" => {
            s.oval(PALE, [0., 0., 44., 44.], 0., 7.);
            s.globe(WHITE, [0., 0., 44., 44.], 2., 23.);
            s.masonry(BRICK, [0., 21., 26., 11.], 0., 8.);
        }
        "the-wiltern" => {
            s.masonry(COPPER, [0., 0., 56., 34.], 0., 18.);
            s.setback(COPPER, [-13., 9., 26., 24.], 0., 47.);
            s.block(GOLD, [-14., 22., 3., 2.], 8., 26.);
        }
        "u-s-bank-tower" => {
            s.drum(PALE, [0., 0., 59., 53.], 0., 216.);
            s.drum(WHITE, [0., 0., 47., 47.], 216., 263.);
            s.drum(PALE, [0., 0., 36., 36.], 263., 295.);
            s.drum(GLASS, [0., 0., 33., 33.], 295., 310.);
        }
        "walt-disney-concert-hall" => {
            s.masonry(METAL, [0., 0., 69., 59.], 0., 26.);
            s.sail(METAL, [-18., 3., 45., 47.], 14., 47.);
            s.sail(WHITE, [18., 7., 59., 55.], 14., 38.);
            s.sail(METAL, [-16., 32., 39., 39.], 10., 31.);
            s.lean(METAL, [32., -21., 25., 32.], 0., 38.);
        }
        _ => return None,
    }
    Some(())
}

fn build_part_4(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "watts-towers" => {
            s.truss(STONE, [-6., 0., 6., 6.], 0., 30.);
            s.truss(METAL, [2., 2., 6., 6.], 0., 29.);
            s.truss(SAND, [9., -2., 5., 5.], 0., 17.);
            s.ring(COPPER, Vec2::new(0., -5.), [2.5, 4.5], 0., 3.);
        }
        "westin-bonaventure-hotel" => {
            s.masonry(BRICK, [0., 0., 78., 76.], 0., 18.);
            s.drum(GLASS, [0., 0., 35., 35.], 18., 112.);
            s.drum(GLASS, [24., 22., 25., 25.], 18., 103.);
            s.drum(GLASS, [-24., 22., 25., 25.], 18., 103.);
            s.drum(GLASS, [24., -22., 25., 25.], 18., 103.);
            s.drum(GLASS, [-24., -22., 25., 25.], 18., 103.);
        }
        "wilshire-grand-center" => {
            s.masonry(METAL, [0., 0., 78., 54.], 0., 31.);
            s.drum(GLASS, [0., 0., 51., 35.], 31., 283.);
            s.sail(METAL, [0., 1., 51., 32.], 280., 298.);
            s.shard(METAL, [-18., 0., 4., 4.], 278., 335.);
        }
        _ => return None,
    }
    Some(())
}
