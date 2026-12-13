use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "accor-arena" => {
            s.bercy();
        }
        "adidas-arena" => {
            s.masonry(TILE, [0., 0., 132., 98.], 0., 22.);
            s.curtain(GLASS, [0., 46., 131., 15.], 0., 14.);
            s.block(METAL, [0., 0., 146., 109.], 22., 26.);
        }
        "apple-champs-elysees" => {
            s.pitched(PALE, [0., 0., 29., 38.], 24.);
            s.curtain(GLASS, [0., 18., 21., 6.], 0., 7.);
            s.rotunda(METAL, [10., 15., 7., 7.], 22., 28.);
            s.rotunda(METAL, [-10., 15., 7., 7.], 22., 28.);
        }
        "bassin-du-dragon" => {
            s.pool(WATER, [0., 0., 55., 49.], 0., 1.2);
            s.statue(GOLD, [0., 0., 8., 8.], 1., 6.);
            s.needle(METAL, [0., 0., 1., 1.], 5., 18.);
        }
        "bibliotheque-nationale-de-france" => {
            s.library();
        }
        "centre-georges-pompidou" => {
            s.curtain(GLASS, [0., 0., 164., 60.], 0., 41.);
            s.pompidou();
        }
        "dome-de-paris" => {
            s.oval(STONE, [0., 0., 85., 76.], 0., 12.);
            s.vault(METAL, [0., 0., 86., 78.], 12., 31.);
            s.gate(WHITE, [0., 38., 19., 6.], 0., 13.);
        }
        "eglise-saint-sulpice" => {
            s.nave(PALE, [0., 0., 57., 111.], 41.);
            s.masonry(SAND, [0., 48., 56., 14.], 0., 35.);
            s.belfry(PALE, [-21., 49., 12., 12.], 0., 73.);
            s.belfry(STONE, [21., 49., 12., 12.], 0., 68.);
            s.portico(PALE, [0., 56., 31., 8.], 0., 31.);
        }
        "flame-of-liberty-memorial" => {
            s.block(DARK, [0., 0., 3., 3.], 0., 1.);
            s.shard(GOLD, [0., 0., 2., 2.], 1., 4.);
            s.lean(GOLD, [1., 0., 1., 1.], 1., 3.);
        }
        "foundation-louis-vuitton" => {
            s.masonry(WHITE, [0., 0., 62., 53.], 0., 22.);
            s.sail(GLASS, [-12., 0., 65., 46.], 12., 44.);
            s.sail(METAL, [22., -9., 46., 59.], 7., 37.);
            s.sail(GLASS, [7., 24., 54., 37.], 9., 29.);
        }
        "gare-de-lest" => {
            s.barrel(METAL, [45., -13., 47., 164.], 4., 24.);
            s.barrel(METAL, [-45., -13., 47., 164.], 4., 24.);
            s.masonry(SAND, [0., 69., 172., 27.], 0., 18.);
            s.gate(PALE, [48., 83., 38., 8.], 0., 26.);
            s.gate(PALE, [-48., 83., 38., 8.], 0., 26.);
            s.dial(SAND, [0., 82., 7., 7.], 0., 24.);
        }
        "gare-du-nord" => {
            s.barrel(GLASS, [28., -12., 54., 179.], 5., 29.);
            s.barrel(GLASS, [-28., -12., 54., 179.], 5., 29.);
            s.masonry(SAND, [0., 79., 159., 20.], 0., 21.);
            s.gate(PALE, [0., 88., 46., 7.], 0., 32.);
            s.portico(PALE, [51., 88., 44., 8.], 0., 24.);
            s.portico(PALE, [-51., 88., 44., 8.], 0., 24.);
            s.statue(COPPER, [0., 87., 6., 6.], 32., 38.);
        }
        "grand-palais" => {
            s.masonry(PALE, [0., 0., 221., 71.], 0., 19.);
            s.vault(GLASS, [0., 0., 201., 66.], 19., 40.);
            s.barrel(GLASS, [0., 0., 55., 139.], 16., 42.);
            s.portico(PALE, [0., 38., 58., 13.], 0., 26.);
            s.statue(COPPER, [88., 30., 8., 9.], 19., 31.);
            s.statue(COPPER, [-88., 30., 8., 9.], 19., 31.);
        }
        "hotel-des-invalides" => {
            s.masonry(PALE, [0., 0., 85., 77.], 0., 29.);
            s.rotunda(GOLD, [0., 0., 31., 31.], 29., 89.);
            s.needle(GOLD, [0., 0., 5., 8.], 89., 107.);
            s.portico(PALE, [0., 41., 29., 9.], 0., 32.);
        }
        "hotel-de-ville" => {
            s.pitched(SAND, [0., 0., 147., 42.], 33.);
            s.belfry(PALE, [57., 11., 22., 22.], 0., 47.);
            s.belfry(PALE, [-57., 11., 22., 22.], 0., 47.);
            s.dial(SAND, [0., 16., 16., 16.], 0., 50.);
            s.gate(PALE, [18., 21., 11., 6.], 0., 21.);
            s.gate(PALE, [-18., 21., 11., 6.], 0., 21.);
        }
        "institut-du-monde-arabe" => {
            s.masonry(METAL, [0., 0., 86., 26.], 0., 28.);
            s.curtain(GLASS, [4., -27., 74., 13.], 0., 34.);
            s.curtain(GLASS, [-36., -13., 15., 27.], 0., 28.);
        }
        "le-golf-national" => {
            s.lawn(GRASS, [0., 0., 128., 207.], 0., 1.);
            s.pool(WATER, [21., -14., 49., 127.], 0., 1.2);
            s.pitched(SAND, [0., 91., 76., 19.], 12.);
            s.oval(SAND, [-23., -44., 25., 14.], 0., 1.3);
        }
        "les-deux-magots" => {
            s.pitched(SAND, [0., 0., 23., 22.], 21.);
            s.block(COPPER, [0., 12., 26., 5.], 4., 5.);
            s.block(WHITE, [7., 13., 8., 5.], 3., 4.);
            s.block(WHITE, [-7., 13., 8., 5.], 3., 4.);
        }
        "louvre" => {
            s.shard(GLASS, [0., 0., 35., 35.], 0., 22.);
            s.shard(GLASS, [28., 0., 8., 8.], 0., 5.);
            s.shard(GLASS, [-28., 0., 8., 8.], 0., 5.);
            s.shard(GLASS, [0., -28., 8., 8.], 0., 5.);
            s.pitched(SAND, [93., 0., 29., 191.], 32.);
            s.pitched(SAND, [-93., 0., 29., 191.], 32.);
            s.pitched(PALE, [0., -88., 208., 24.], 33.);
            s.belfry(SAND, [93., 6., 24., 21.], 0., 41.);
            s.belfry(SAND, [-93., 6., 24., 21.], 0., 41.);
        }
        _ => return None,
    }
    Some(())
}
