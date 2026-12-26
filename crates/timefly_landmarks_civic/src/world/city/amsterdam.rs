use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "amsterdam-centraal" => {
            s.pitched(BRICK, [0., 0., 189., 28.], 26.);
            s.dial(RED, [45., 8., 9., 9.], 0., 43.);
            s.dial(RED, [-45., 8., 9., 9.], 0., 43.);
            s.barrel(METAL, [32., -55., 54., 155.], 6., 36.);
            s.barrel(METAL, [-32., -55., 54., 155.], 6., 36.);
            s.portico(SAND, [0., 16., 41., 6.], 0., 18.);
        }
        "anne-frank-house" => {
            s.masonry(BRICK, [0., 0., 9., 21.], 0., 15.);
            s.pitched(SAND, [0., -19., 7., 14.], 13.);
            s.curtain(DARK, [0., 11., 7., 2.], 0., 4.);
        }
        "begijnhof" => {
            s.pitched(BRICK, [24., 0., 12., 62.], 15.);
            s.pitched(BRICK, [-24., 0., 12., 62.], 15.);
            s.lawn(GRASS, [0., 0., 34., 61.], 0., 1.);
            s.pitched(PALE, [13., -14., 14., 27.], 19.);
        }
        "de-gooyer-windmill" => {
            s.drum(BRICK, [0., 0., 14., 14.], 0., 9.);
            s.shard(TILE, [0., 0., 13., 13.], 9., 28.);
            s.ring(WHITE, Vec2::new(0., 0.), [7., 9.5], 9., 10.);
            s.windmill();
        }
        "het-concertgebouw" => {
            s.pitched(BRICK, [0., 0., 54., 72.], 24.);
            s.portico(PALE, [0., 38., 29., 9.], 0., 21.);
            s.tower(BRICK, [22., 31., 9., 9.], 0., 21.);
            s.tower(BRICK, [-22., 31., 9., 9.], 0., 21.);
            s.rotunda(METAL, [22., 31., 9., 9.], 21., 29.);
            s.rotunda(METAL, [-22., 31., 9., 9.], 21., 29.);
            s.statue(GOLD, [0., 32., 4., 4.], 22., 29.);
        }
        "magere-brug" => {
            s.arcades(WHITE, [0., 0., 80., 5.], 0., 4., 9);
            s.gate(WHITE, [7., 0., 9., 7.], 4., 13.);
            s.gate(WHITE, [-7., 0., 9., 7.], 4., 13.);
            s.block(WHITE, [8., 3., 17., 1.], 13., 14.);
            s.block(WHITE, [-8., 3., 17., 1.], 13., 14.);
        }
        "nationaal-monument-op-de-dam" => {
            s.oval(PALE, [0., 0., 22., 22.], 0., 1.1);
            s.turn(WHITE, [0., 0.], &[(2., 1.), (1.4, 21.), (0.6, 22.)]);
            s.statue(WHITE, [4., 0., 3., 3.], 0., 7.);
            s.statue(WHITE, [-4., 0., 3., 3.], 0., 7.);
        }
        "nemo-science-museum" => {
            s.lean(COPPER, [0., 0., 56., 86.], 0., 26.);
            s.stairs([0., 0., 61., 77.], 0., 24.);
            s.curtain(GLASS, [9., -39., 52., 13.], 0., 13.);
        }
        "rembrandt-house-museum" => {
            s.pitched(RED, [0., 0., 12., 18.], 15.);
            s.masonry(BRICK, [0., 9., 13., 3.], 0., 13.);
            s.shard(BRICK, [0., 10., 9., 2.], 13., 17.);
        }
        "rijksmuseum" => {
            s.pitched(BRICK, [0., 0., 142., 47.], 27.);
            s.belfry(BRICK, [17., 17., 12., 12.], 0., 47.);
            s.belfry(BRICK, [-17., 17., 12., 12.], 0., 47.);
            s.pitched(BRICK, [54., 0., 32., 71.], 32.);
            s.pitched(BRICK, [-54., 0., 32., 71.], 32.);
            s.gate(SAND, [0., 23., 19., 9.], 0., 21.);
        }
        "royal-palace-amsterdam" => {
            s.pitched(SAND, [0., 0., 76., 57.], 32.);
            s.rotunda(COPPER, [0., 6., 15., 15.], 31., 47.);
            s.needle(GOLD, [0., 6., 3., 4.], 46., 54.);
            s.portico(PALE, [0., 29., 31., 5.], 0., 29.);
        }
        "royal-theatre-tuschinski" => {
            s.masonry(BRICK, [0., 0., 26., 48.], 0., 21.);
            s.belfry(TILE, [10.4, 20., 6., 6.], 0., 31.);
            s.belfry(TILE, [-10.4, 20., 6., 6.], 0., 31.);
            s.gate(GOLD, [0., 24., 11., 4.], 0., 16.);
            s.block(GOLD, [0., 26., 19., 5.], 5., 6.);
        }
        "stedelijk-museum" => {
            s.pitched(BRICK, [-1., -14., 89., 38.], 26.);
            s.curtain(GLASS, [0., 21., 76., 32.], 0., 7.);
            s.drum(WHITE, [0., 22., 93., 42.], 7., 21.);
        }
        "torensluis" => {
            s.arcades(BRICK, [0., 0., 41., 42.], 0., 4., 3);
            s.block(SAND, [0., 20., 41., 1.], 4., 5.);
            s.block(SAND, [0., -20., 41., 1.], 4., 5.);
        }
        "van-gogh-museum" => {
            s.masonry(SAND, [0., 0., 58., 51.], 0., 22.);
            s.drum(GLASS, [0., 34., 42., 29.], 0., 11.);
            s.oval(METAL, [0., 36., 35., 28.], 11., 16.);
        }
        "westerkerk" => {
            s.nave(BRICK, [0., 0., 33., 56.], 28.);
            s.dial(BRICK, [0., 25., 11., 11.], 0., 66.);
            s.rotunda(BLUE, [0., 25., 8., 8.], 66., 78.);
            s.needle(GOLD, [0., 25., 2., 3.], 78., 85.);
        }
        _ => return None,
    }
    Some(())
}
