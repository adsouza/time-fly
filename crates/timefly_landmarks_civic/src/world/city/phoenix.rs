use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "arizona-state-capitol" => {
            s.masonry(STONE, [0., 0., 57., 28.], 0., 18.);
            s.rotunda(BRICK, [0., 0., 16., 16.], 17., 37.);
            s.portico(PALE, [0., 15., 21., 8.], 0., 19.);
            s.statue(GOLD, [0., 0., 3., 3.], 37., 41.);
        }
        "asu-gammage" => {
            s.drum(ROSE, [0., 0., 76., 76.], 0., 24.);
            s.vault(SAND, [0., 0., 76., 76.], 24., 28.);
            s.lean(ROSE, [51., 24., 52., 8.], 0., 9.);
            s.lean(ROSE, [-51., 24., 52., 8.], 0., 9.);
        }
        "burton-barr-central-library" => {
            s.curtain(GLASS, [0., 0., 69., 46.], 0., 23.);
            s.masonry(BRICK, [33., 0., 8., 52.], 0., 29.);
            s.masonry(BRICK, [-33., 0., 8., 52.], 0., 29.);
            s.block(METAL, [0., 0., 82., 47.], 25., 27.);
        }
        "desert-diamond-arena" => {
            s.arena(SAND, [0., 0., 135., 156.], 0., 33.);
            s.curtain(GLASS, [0., 74., 115., 21.], 0., 25.);
            s.masonry(RED, [58., 49., 21., 25.], 0., 27.);
            s.masonry(RED, [-58., 49., 21., 25.], 0., 27.);
        }
        "heard-museum" => {
            s.pitched(SAND, [0., 0., 76., 24.], 13.);
            s.pitched(WHITE, [29., 14., 22., 41.], 14.);
            s.pitched(WHITE, [-29., 14., 22., 41.], 14.);
            s.gate(PALE, [0., 13., 16., 7.], 0., 14.);
        }
        "luhrs-building" => {
            s.masonry(BRICK, [0., 0., 36., 19.], 0., 41.);
            s.masonry(PALE, [0., 0., 37., 21.], 0., 11.);
            s.block(PALE, [0., 0., 37., 20.], 35., 40.);
        }
        "luhrs-tower" => {
            s.setback(SAND, [0., 0., 33., 26.], 0., 56.);
            s.masonry(BRICK, [11., 3., 5., 9.], 0., 43.);
            s.masonry(BRICK, [-11., 3., 5., 9.], 0., 43.);
        }
        "modern-manor" => {
            s.masonry(WHITE, [0., 0., 31., 27.], 0., 6.);
            s.curtain(GLASS, [0., 13., 23., 4.], 0., 5.);
            s.block(ROSE, [0., 15., 33., 4.], 5., 6.3);
        }
        "mortgage-matchup-center" => {
            s.arena(TILE, [0., 0., 138., 163.], 0., 36.);
            s.drum(GLASS, [0., 69., 88., 46.], 0., 26.);
            s.masonry(SAND, [53., 58., 27., 31.], 0., 22.);
            s.masonry(SAND, [-53., 58., 27., 31.], 0., 22.);
        }
        "ocotillo" => {
            s.pitched(TILE, [0., 0., 32., 12.], 7.);
            s.pitched(SAND, [21., 9., 13., 28.], 6.);
            s.lawn(GRASS, [0., 18., 27., 23.], 0., 1.);
        }
        "orpheum-theater" => {
            s.pitched(SAND, [0., 0., 29., 48.], 21.);
            s.masonry(ROSE, [0., 21., 32., 8.], 0., 24.);
            s.belfry(SAND, [11., 21., 6., 6.], 0., 31.);
            s.block(RED, [0., 26., 21., 5.], 5., 7.);
        }
        "pizzeria-bianco" => {
            s.pitched(BRICK, [0., 0., 17., 11.], 7.);
            s.block(TILE, [0., 7., 18., 3.], 3., 4.);
            s.block(BRICK, [6., -1., 1., 1.], 0., 9.);
        }
        "phoenix-art-museum" => {
            s.masonry(SAND, [0., 0., 76., 45.], 0., 17.);
            s.curtain(GLASS, [13., 21., 61., 17.], 0., 21.);
            s.masonry(WHITE, [-29., -12., 43., 38.], 0., 23.);
            s.block(RED, [19., 15., 8., 22.], 0., 26.);
        }
        "phoenix-city-hall" => {
            s.curtain(GLASS, [0., 0., 54., 32.], 0., 98.);
            s.masonry(SAND, [12., 0., 34., 34.], 0., 112.);
            s.masonry(SAND, [25., 0., 9., 33.], 0., 79.);
            s.masonry(SAND, [-25., 0., 9., 33.], 0., 79.);
            s.block(METAL, [0., 0., 53., 38.], 91., 96.);
        }
        "rustlers-rooste" => {
            s.pitched(BRICK, [0., 0., 44., 26.], 12.);
            s.pitched(SAND, [19., 13., 18., 21.], 10.);
            s.block(SAND, [0., 19., 53., 9.], 0., 5.);
        }
        "state-farm-stadium" => {
            s.arena(METAL, [0., 0., 193., 255.], 0., 58.);
            s.block(WHITE, [26., 0., 52., 152.], 54., 61.);
            s.block(WHITE, [-26., 0., 52., 152.], 54., 61.);
            s.drum(METAL, [83., 0., 33., 148.], 0., 45.);
            s.drum(METAL, [-83., 0., 33., 148.], 0., 45.);
        }
        "tovrea-castle-at-carraro-heights" => {
            s.masonry(WHITE, [0., 0., 24., 25.], 0., 7.);
            s.masonry(WHITE, [0., 0., 18., 19.], 7., 12.);
            s.masonry(WHITE, [0., 0., 13., 14.], 12., 17.);
            s.masonry(WHITE, [0., 0., 8., 9.], 17., 21.);
        }
        _ => return None,
    }
    Some(())
}
