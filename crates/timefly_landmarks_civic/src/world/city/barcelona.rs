use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "casa-batllo" => {
            s.masonry(COPPER, [0., 0., 16., 28.], 0., 24.);
            s.sail(BLUE, [0., -1., 16., 17.], 19., 31.);
            s.belfry(WHITE, [-6., 9., 3., 3.], 0., 32.);
            s.balconies();
        }
        "cathedral-of-barcelona" => {
            s.nave(STONE, [0., 0., 47., 91.], 38.);
            s.belfry(STONE, [0., 37., 12., 12.], 0., 93.);
            s.belfry(PALE, [18., 38., 7., 7.], 0., 56.);
            s.belfry(PALE, [-18., 38., 7., 7.], 0., 56.);
            s.gate(SAND, [0., 45., 17., 5.], 0., 27.);
        }
        "monumental-bullring-of-barcelona" => {
            s.ring(BRICK, Vec2::new(0., 0.), [33.5, 50.5], 0., 17.);
            s.rotunda(BLUE, [22., 39., 13., 13.], 15., 26.);
            s.rotunda(BLUE, [-22., 39., 13., 13.], 15., 26.);
            s.gate(SAND, [0., 46., 22., 13.], 0., 17.6);
            s.oval(SAND, [0., 0., 69., 69.], 0., 1.);
        }
        "national-art-museum-of-catalonia" => {
            s.masonry(SAND, [0., 0., 169., 65.], 0., 31.);
            s.rotunda(STONE, [0., 0., 39., 39.], 28., 67.);
            s.belfry(PALE, [53., 18., 13., 13.], 0., 59.);
            s.belfry(PALE, [-53., 18., 13., 13.], 0., 59.);
            s.rotunda(TILE, [73., 0., 19., 19.], 27., 46.);
            s.rotunda(TILE, [-73., 0., 19., 19.], 27., 46.);
            s.stairs([0., 46., 68., 28.], 0., 8.);
        }
        "palau-de-la-musica-catalana" => {
            s.pitched(BRICK, [0., 0., 34., 55.], 23.);
            s.masonry(RED, [0., 21., 39., 15.], 0., 22.);
            s.drum(SAND, [16., 27., 6., 6.], 0., 26.);
            s.drum(SAND, [-16., 27., 6., 6.], 0., 26.);
            s.rotunda(METAL, [0., -6., 12., 16.], 21., 30.);
        }
        "pez-y-esfera" => {
            s.oval(GOLD, [0., 0., 52., 26.], 0., 18.);
            s.sail(GOLD, [0., 4., 51., 29.], 7., 32.);
            s.globe(METAL, [34., 7., 12., 12.], 1., 13.);
        }
        "temple-of-the-sacred-heart-of-jesus" => {
            s.nave(STONE, [0., 0., 41., 44.], 28.);
            s.belfry(PALE, [15., 13., 8., 8.], 0., 41.);
            s.belfry(PALE, [-15., 13., 8., 8.], 0., 41.);
            s.belfry(PALE, [0., 0., 12., 12.], 0., 62.);
            s.statue(DARK, [0., 0., 6., 6.], 62., 69.);
        }
        "torre-de-collserola" => {
            s.needle(METAL, [0., 0., 7., 27.], 0., 288.);
            s.drum(TILE, [0., 0., 26., 26.], 115., 155.);
            s.truss(METAL, [0., 0., 11., 11.], 153., 253.);
        }
        "torres-venecianas" => {
            s.masonry(BRICK, [28., 0., 8., 8.], 0., 38.);
            s.masonry(BRICK, [-28., 0., 8., 8.], 0., 38.);
            s.shard(COPPER, [28., 0., 10., 10.], 38., 47.);
            s.shard(COPPER, [-28., 0., 10., 10.], 38., 47.);
            s.block(PALE, [28., 0., 11., 11.], 31., 38.);
            s.block(PALE, [-28., 0., 11., 11.], 31., 38.);
        }
        _ => return None,
    }
    Some(())
}
