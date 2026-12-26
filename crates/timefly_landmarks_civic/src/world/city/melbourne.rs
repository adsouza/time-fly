use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "aami-park" => {
            s.field(WHITE, [0., 0., 142., 186.], 0., 23.);
            s.bubbles();
        }
        "albert-park-grand-prix-circuit" => {
            s.curtain(WHITE, [0., 0., 203., 26.], 0., 12.);
            s.block(RED, [0., 0., 213., 31.], 12., 14.);
            s.block(TILE, [0., 26., 233., 16.], 0., 1.);
            s.barrel(WHITE, [67., -26., 16., 57.], 9., 18.);
            s.barrel(WHITE, [-67., -26., 16., 57.], 9., 18.);
        }
        "arts-centre-melbourne" => {
            s.oval(STONE, [0., 0., 74., 68.], 0., 15.);
            s.truss(WHITE, [0., 0., 44., 44.], 15., 162.);
            s.ring(METAL, Vec2::new(0., 0.), [13., 17.], 38., 41.);
        }
        "eureka-tower" => {
            s.curtain(GLASS, [0., 0., 48., 38.], 0., 267.);
            s.curtain(GOLD, [0., 0., 48., 38.], 267., 297.);
            s.block(RED, [19., 19., 4., 3.], 213., 295.);
            s.curtain(METAL, [-19., 0., 16., 35.], 0., 225.);
        }
        "hamer-hall" => {
            s.drum(SAND, [0., 0., 55., 55.], 0., 23.);
            s.oval(WHITE, [0., 0., 57., 57.], 23., 25.);
            s.vault(METAL, [0., 0., 44., 44.], 25., 29.);
        }
        "john-cain-arena" => {
            s.masonry(METAL, [0., 0., 114., 134.], 0., 24.);
            s.barrel(WHITE, [0., 0., 101., 131.], 24., 32.);
            s.curtain(GLASS, [54., 0., 19., 93.], 0., 22.);
            s.curtain(GLASS, [-54., 0., 19., 93.], 0., 22.);
        }
        "koorie-heritage-trust" => {
            s.lean(SAND, [0., 0., 29., 38.], 0., 22.);
            s.sail(METAL, [4., 0., 37., 39.], 0., 24.);
            s.shard(GLASS, [17., 8., 23., 32.], 0., 22.);
        }
        "lakeside-stadium" => {
            s.field(BLUE, [0., 0., 136., 192.], 0., 11.);
            s.masonry(WHITE, [57., 0., 18., 113.], 8., 21.);
            s.barrel(WHITE, [56., 0., 26., 117.], 20., 26.);
        }
        "margaret-court-arena" => {
            s.arena(BRICK, [0., 0., 72., 86.], 0., 21.);
            s.block(SAND, [18., 0., 37., 81.], 19., 23.);
            s.block(SAND, [-18., 0., 37., 81.], 19., 23.);
        }
        "marvel-stadium" => {
            s.field(WHITE, [0., 0., 224., 251.], 0., 42.);
            s.block(METAL, [74., 0., 74., 196.], 42., 48.);
            s.block(METAL, [-74., 0., 74., 196.], 42., 48.);
            s.truss(WHITE, [95., 54., 9., 9.], 0., 68.);
            s.truss(WHITE, [-95., 54., 9., 9.], 0., 68.);
        }
        "melbourne-museum" => {
            s.curtain(GLASS, [0., 0., 148., 71.], 0., 17.);
            s.lean(METAL, [47., 0., 55., 84.], 0., 28.);
            s.block(WHITE, [0., 0., 191., 79.], 29., 32.);
            for x in [-90., -45., 0., 45., 90.] {
                for z in [-37., 37.] {
                    s.block(METAL, [x, z, 1., 1.], 0., 29.);
                }
            }
            s.masonry(RED, [-58., 15., 37., 46.], 0., 22.);
        }
        "melbourne-sports-and-aquatic-centre" => {
            s.masonry(WHITE, [0., 0., 136., 91.], 0., 15.);
            s.barrel(METAL, [33., 0., 51., 95.], 15., 28.);
            s.barrel(METAL, [-33., 0., 51., 95.], 15., 28.);
            s.drum(GLASS, [55., 39., 41., 38.], 0., 19.);
        }
        "national-gallery-of-victoria" => {
            s.masonry(TILE, [0., 0., 113., 97.], 0., 23.);
            s.pool(WATER, [0., 58., 111., 21.], 0., 1.);
            s.gate(STONE, [0., 48., 31., 9.], 0., 19.);
            s.curtain(GLASS, [0., 49., 22., 3.], 0., 15.);
        }
        "national-tennis-centre" => {
            s.curtain(GLASS, [0., 0., 77., 108.], 0., 11.);
            s.barrel(WHITE, [19., 0., 37., 109.], 11., 17.);
            s.barrel(WHITE, [-19., 0., 37., 109.], 11., 17.);
            s.lawn(GRASS, [76., 0., 64., 95.], 0., 1.);
        }
        "parliament-of-victoria" => {
            s.masonry(PALE, [0., 0., 91., 58.], 0., 24.);
            s.portico(PALE, [0., 32., 82., 16.], 0., 26.);
            s.stairs([0., 49., 76., 19.], 0., 6.);
        }
        "rod-laver-arena" => {
            s.arena(METAL, [0., 0., 103., 120.], 0., 31.);
            s.block(WHITE, [25., 0., 51., 92.], 28., 34.);
            s.block(WHITE, [-25., 0., 51., 92.], 28., 34.);
            s.drum(GLASS, [39., 43., 27., 29.], 0., 16.);
        }
        "royal-exhibition-building" => {
            s.pitched(SAND, [0., 0., 151., 38.], 26.);
            s.pitched(PALE, [0., 0., 44., 107.], 27.);
            s.rotunda(TILE, [0., 0., 31., 31.], 26., 63.);
            s.belfry(SAND, [67., 14., 9., 9.], 0., 33.);
            s.belfry(SAND, [-67., 14., 9., 9.], 0., 33.);
        }
        "show-court-2" => {
            s.field(BLUE, [0., 0., 50., 57.], 0., 9.);
            s.block(WHITE, [21., 0., 11., 45.], 9., 11.);
            s.block(WHITE, [-21., 0., 11., 45.], 9., 11.);
        }
        "shrine-of-remembrance" => {
            s.stairs([0., 0., 78., 72.], 0., 8.);
            s.masonry(SAND, [0., 0., 46., 46.], 8., 26.);
            s.shard(STONE, [0., 0., 46., 46.], 26., 42.);
            s.portico(PALE, [0., 26., 37., 13.], 8., 27.);
        }
        "st-patricks-cathedral" => {
            s.nave(TILE, [0., 0., 57., 104.], 41.);
            s.belfry(STONE, [13., 44., 11., 11.], 0., 63.);
            s.belfry(STONE, [-13., 44., 11., 11.], 0., 63.);
            s.belfry(STONE, [0., -20., 13., 13.], 0., 105.);
        }
        "st-pauls-cathedral" => {
            s.nave(SAND, [0., 0., 44., 95.], 37.);
            s.belfry(SAND, [11., 41., 9., 9.], 0., 56.);
            s.belfry(SAND, [-11., 41., 9., 9.], 0., 56.);
            s.belfry(SAND, [0., -18., 13., 13.], 0., 96.);
        }
        _ => return None,
    }
    Some(())
}
