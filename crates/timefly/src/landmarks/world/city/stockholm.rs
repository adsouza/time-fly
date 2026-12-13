use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "3arena" => {
            s.arena(METAL, [0., 0., 147., 181.], 0., 43.);
            s.block(WHITE, [34., 0., 68., 153.], 39., 45.);
            s.block(WHITE, [-34., 0., 68., 153.], 39., 45.);
            s.curtain(GLASS, [0., 83., 99., 23.], 0., 21.);
        }
        "avicii-arena" => {
            s.globe(WHITE, [0., 0., 110., 110.], 1., 85.);
            s.drum(METAL, [0., 0., 116., 116.], 0., 18.);
        }
        "dramaten" => {
            s.masonry(PALE, [0., 0., 47., 48.], 0., 25.);
            s.portico(WHITE, [0., 24., 29., 9.], 0., 25.);
            s.rotunda(GOLD, [19., 19., 8., 8.], 22., 31.);
            s.rotunda(GOLD, [-19., 19., 8., 8.], 22., 31.);
            s.statue(COPPER, [17., 30., 4., 4.], 0., 6.);
            s.statue(COPPER, [-17., 30., 4., 4.], 0., 6.);
        }
        "fotografiska" => {
            s.pitched(BRICK, [0., 0., 107., 29.], 19.);
            s.dial(BRICK, [-37., 9., 9., 9.], 0., 29.);
            s.gate(SAND, [29., 14., 13., 4.], 0., 13.);
            s.gate(SAND, [-29., 14., 13., 4.], 0., 13.);
        }
        "kungliga-operan" => {
            s.pitched(PALE, [0., 0., 74., 52.], 31.);
            s.portico(SAND, [0., 26., 29., 8.], 0., 26.);
            s.rotunda(COPPER, [28., 15., 13., 13.], 23., 38.);
            s.rotunda(COPPER, [-28., 15., 13., 13.], 23., 38.);
        }
        "mariahissen" => {
            s.pitched(BRICK, [0., 0., 41., 19.], 21.);
            s.masonry(BRICK, [10., 6., 9., 8.], 0., 32.);
            s.block(TILE, [10., -13., 6., 22.], 27., 29.);
        }
        "nationalmuseum" => {
            s.pitched(SAND, [0., 0., 91., 41.], 26.);
            s.masonry(PALE, [0., 11., 32., 26.], 0., 29.);
            s.portico(PALE, [0., 23., 24., 6.], 0., 24.);
        }
        "nobel-prize-museum" => {
            s.pitched(PALE, [0., 0., 59., 28.], 21.);
            s.portico(WHITE, [0., 14., 25., 5.], 0., 18.);
            s.dial(SAND, [0., 7., 6., 6.], 17., 27.);
        }
        "nordiska-museet" => {
            s.pitched(BRICK, [0., 0., 122., 29.], 32.);
            s.belfry(BRICK, [48., 6., 11., 11.], 0., 47.);
            s.belfry(BRICK, [-48., 6., 11., 11.], 0., 47.);
            s.belfry(BRICK, [0., 7., 17., 17.], 0., 67.);
            s.gate(PALE, [0., 15., 16., 5.], 0., 23.);
        }
        "riddarholmen-church" => {
            s.nave(BRICK, [0., 0., 32., 67.], 26.);
            s.masonry(RED, [0., 29., 9., 9.], 0., 41.);
            s.truss(TILE, [0., 29., 10., 10.], 41., 90.);
            s.rotunda(COPPER, [16., 0., 10., 10.], 12., 25.);
            s.rotunda(COPPER, [-16., 0., 10., 10.], 12., 25.);
        }
        "royal-palace" => {
            s.masonry(SAND, [45., 0., 36., 121.], 0., 31.);
            s.masonry(SAND, [-45., 0., 36., 121.], 0., 31.);
            s.masonry(SAND, [0., 49., 113., 27.], 0., 31.);
            s.masonry(SAND, [0., -49., 113., 27.], 0., 31.);
            s.portico(PALE, [0., 63., 32., 8.], 0., 27.);
        }
        "stockholm-cathedral" => {
            s.pitched(SAND, [0., 0., 35., 63.], 27.);
            s.dial(SAND, [0., 25., 12., 12.], 0., 56.);
            s.needle(COPPER, [0., 25., 6., 9.], 56., 66.);
        }
        "stockholm-city-hall" => {
            s.pitched(BRICK, [43., 0., 21., 75.], 24.);
            s.pitched(BRICK, [-43., 0., 21., 75.], 24.);
            s.pitched(BRICK, [0., 26., 101., 23.], 27.);
            s.dial(BRICK, [43., 25., 16., 16.], 0., 94.);
            s.needle(GOLD, [43., 25., 4., 8.], 94., 106.);
        }
        "stockholms-stadion" => {
            s.field(BRICK, [0., 0., 146., 208.], 0., 16.);
            s.belfry(BRICK, [28., 91., 11., 11.], 0., 38.);
            s.belfry(BRICK, [-28., 91., 11., 11.], 0., 38.);
            s.gate(BRICK, [0., 101., 29., 8.], 0., 17.);
        }
        _ => return None,
    }
    Some(())
}
