use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    build_part_1(s, name)
        .or_else(|| build_part_2(s, name))
        .or_else(|| build_part_3(s, name))
        .or_else(|| build_part_4(s, name))
}

fn build_part_1(s: &mut Site, name: &str) -> Option<()> {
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
            s.tower(PALE, [10., 15., 7., 7.], 0., 22.);
            s.tower(PALE, [-10., 15., 7., 7.], 0., 22.);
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
            s.belfry(PALE, [-21., 49.4, 12., 12.], 0., 73.);
            s.belfry(STONE, [21., 49.4, 12., 12.], 0., 68.);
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
        _ => return None,
    }
    Some(())
}

fn build_part_2(s: &mut Site, name: &str) -> Option<()> {
    match name {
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
            s.pitched(PALE, [0., 0., 147., 42.], 33.);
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
            s.pitched(PALE, [0., 0., 23., 22.], 21.);
            s.block(COPPER, [0., 12., 26., 5.], 4., 5.);
            s.block(WHITE, [7., 13., 8., 5.], 3., 4.);
            s.block(WHITE, [-7., 13., 8., 5.], 3., 4.);
        }
        "louvre" => {
            s.shard(GLASS, [0., 0., 35., 35.], 0., 22.);
            s.shard(GLASS, [28., 0., 8., 8.], 0., 5.);
            s.shard(GLASS, [-28., 0., 8., 8.], 0., 5.);
            s.shard(GLASS, [0., -28., 8., 8.], 0., 5.);
            s.pitched(PALE, [93., 0., 29., 191.], 32.);
            s.pitched(PALE, [-93., 0., 29., 191.], 32.);
            s.pitched(PALE, [0., -88., 208., 24.], 33.);
            s.belfry(SAND, [93., 6., 24., 21.], 0., 41.);
            s.belfry(SAND, [-93., 6., 24., 21.], 0., 41.);
        }
        "moulin-rouge" => {
            s.masonry(RED, [0., 0., 29., 31.], 0., 14.);
            s.drum(RED, [-6., 13., 9., 9.], 0., 23.);
            s.shard(RED, [-6., 13., 10., 10.], 23., 28.);
            s.rouge();
        }
        "musee-dorsay" => orsay::orsay(s),
        "palais-de-chaillot" => {
            s.masonry(SAND, [89., 0., 97., 49.], 0., 28.);
            s.masonry(SAND, [-89., 0., 97., 49.], 0., 28.);
            s.masonry(PALE, [163., -28., 128., 27.], 0., 19.);
            s.masonry(PALE, [-163., -28., 128., 27.], 0., 19.);
            s.portico(PALE, [86., 26., 76., 8.], 0., 26.);
            s.portico(PALE, [-86., 26., 76., 8.], 0., 26.);
        }
        "palais-de-lelysee" => {
            s.pitched(PALE, [0., 0., 79., 27.], 23.);
            s.pitched(PALE, [36., 24., 19., 63.], 18.);
            s.pitched(PALE, [-36., 24., 19., 63.], 18.);
            s.portico(PALE, [0., 15., 26., 8.], 0., 21.);
        }
        "palais-garnier" => {
            s.masonry(STONE, [0., 0., 91., 92.], 0., 26.);
            s.masonry(PALE, [0., -26., 64., 34.], 0., 44.);
            s.rotunda(COPPER, [0., 11., 42., 42.], 25., 46.);
            s.portico(PALE, [0., 48., 65., 13.], 0., 29.);
            s.statue(GOLD, [36., 41., 6., 6.], 26., 36.);
            s.statue(GOLD, [-36., 41., 6., 6.], 26., 36.);
        }
        _ => return None,
    }
    Some(())
}

fn build_part_3(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "pantheon" => {
            s.nave(PALE, [0., 0., 82., 110.], 38.);
            s.rotunda(STONE, [0., -6., 34., 34.], 35., 72.);
            s.needle(PALE, [0., -6., 6., 9.], 72., 83.);
            s.portico(PALE, [0., 55., 39., 16.], 0., 35.);
        }
        "parc-des-princes" => {
            s.field(STONE, [0., 0., 175., 208.], 0., 32.);
            s.barrel(WHITE, [73., 0., 32., 167.], 29., 44.);
            s.barrel(WHITE, [-73., 0., 32., 167.], 29., 44.);
            s.masonry(STONE, [71., 39., 23., 51.], 0., 32.);
            s.masonry(STONE, [-71., 39., 23., 51.], 0., 32.);
        }
        "paris-expo-porte-de-versailles" => {
            s.masonry(METAL, [0., 0., 171., 137.], 0., 17.);
            s.curtain(GLASS, [12., 61., 147., 23.], 0., 24.);
            s.sail(WHITE, [0., 48., 179., 52.], 13., 31.);
        }
        "olympic-aquatics-centre" => {
            s.curtain(GLASS, [0., 0., 89., 112.], 0., 16.);
            s.saddle();
        }
        "plenitude-arena" => {
            s.masonry(TILE, [0., 0., 143., 188.], 0., 32.);
            s.vault(WHITE, [0., 0., 164., 196.], 32., 43.);
            s.curtain(GLASS, [0., 91., 125., 17.], 0., 27.);
        }
        "place-de-la-bastille" => {
            s.oval(PALE, [0., 0., 18., 18.], 0., 5.);
            s.column(COPPER, [0., 0., 11., 11.], 5., 50.);
            s.statue(GOLD, [0., 0., 3., 3.], 49., 52.);
        }
        "place-de-la-concorde" => {
            s.block(STONE, [0., 0., 53., 121.], 0., 0.7);
            s.shard(SAND, [0., 0., 5., 5.], 0., 23.);
            s.shard(GOLD, [0., 0., 1., 1.], 22., 24.);
            s.pool(WATER, [0., -43., 22., 22.], 0., 1.2);
            s.pool(WATER, [0., 43., 22., 22.], 0., 1.2);
        }
        "place-de-la-madeleine" => {
            s.masonry(PALE, [0., 0., 31., 82.], 0., 24.);
            s.portico(SAND, [0., 44., 43., 11.], 0., 30.);
            s.portico(SAND, [0., -44., 43., 11.], 0., 30.);
            s.masonry(SAND, [19., 0., 4., 79.], 0., 21.);
            s.masonry(SAND, [-19., 0., 4., 79.], 0., 21.);
        }
        "place-des-vosges" => {
            s.lawn(GRASS, [0., 0., 113., 111.], 0., 1.);
            s.pitched(BRICK, [66., 0., 18., 137.], 22.);
            s.pitched(BRICK, [-66., 0., 18., 137.], 22.);
            s.pitched(BRICK, [0., 66., 121., 18.], 22.);
            s.pitched(BRICK, [0., -66., 121., 18.], 22.);
            s.statue(DARK, [0., 0., 6., 6.], 1., 9.);
        }
        "place-du-trocadero" => {
            s.oval(STONE, [0., 0., 76., 70.], 0., 1.);
            s.statue(COPPER, [0., 0., 6., 9.], 1., 11.);
            s.lawn(GRASS, [28., 0., 18., 45.], 0., 1.1);
            s.lawn(GRASS, [-28., 0., 18., 45.], 0., 1.1);
        }
        "place-vendome" => {
            s.block(PALE, [0., 0., 62., 82.], 0., 0.7);
            s.column(COPPER, [0., 0., 9., 9.], 0., 44.);
            s.pitched(PALE, [46., 0., 13., 99.], 24.);
            s.pitched(PALE, [-46., 0., 13., 99.], 24.);
        }
        "pont-alexandre-iii" => {
            s.arcades(METAL, [0., 0., 160., 40.], 0., 10., 1);
            s.column(GOLD, [73., 17., 6., 6.], 0., 26.);
            s.column(GOLD, [-73., 17., 6., 6.], 0., 26.);
            s.column(GOLD, [73., -17., 6., 6.], 0., 26.);
            s.column(GOLD, [-73., -17., 6., 6.], 0., 26.);
        }
        _ => return None,
    }
    Some(())
}

fn build_part_4(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "pont-diena" => {
            s.arcades(SAND, [0., 0., 155., 35.], 0., 9., 5);
            s.statue(COPPER, [72., 13., 6., 6.], 9., 17.);
            s.statue(COPPER, [-72., 13., 6., 6.], 9., 17.);
            s.statue(COPPER, [72., -13., 6., 6.], 9., 17.);
            s.statue(COPPER, [-72., -13., 6., 6.], 9., 17.);
        }
        "pont-de-bir-hakeim" => {
            s.arcades(STONE, [0., 0., 237., 24.], 0., 9., 2);
            s.span(METAL, [0., 0., 237., 9.], 9., 16.);
            s.gate(PALE, [0., 0., 12., 18.], 9., 21.);
        }
        "pont-des-arts" => {
            s.arcades(METAL, [0., 0., 155., 11.], 0., 9., 7);
            s.block(BRICK, [0., 0., 155., 12.], 9., 9.6);
        }
        "pont-neuf" => {
            s.arcades(SAND, [0., 0., 238., 21.], 0., 10., 12);
            s.statue(DARK, [7., -14., 6., 6.], 10., 21.);
            s.block(STONE, [7., -14., 18., 12.], 0., 10.);
        }
        "rodin-museum" => {
            s.pitched(PALE, [0., 0., 43., 23.], 21.);
            s.portico(PALE, [0., 12., 17., 5.], 0., 17.);
            s.lawn(GRASS, [0., 52., 51., 74.], 0., 1.);
            s.statue(DARK, [0., 35., 3., 3.], 1., 5.);
        }
        "roland-garros" => {
            s.field(COPPER, [0., 0., 85., 98.], 0., 24.);
            s.block(BRICK, [0., 0., 28., 46.], 0., 1.);
            s.block(WHITE, [33., 0., 28., 89.], 24., 28.);
            s.block(WHITE, [-33., 0., 28., 89.], 24., 28.);
        }
        "sacre-cur-basilica" => {
            s.nave(WHITE, [0., 0., 53., 81.], 34.);
            s.rotunda(WHITE, [0., -7., 24., 24.], 27., 77.);
            s.rotunda(WHITE, [19., -7., 15., 15.], 24., 50.);
            s.rotunda(WHITE, [-19., -7., 15., 15.], 24., 50.);
            s.dial(WHITE, [0., -37., 12., 12.], 0., 83.);
            s.portico(WHITE, [0., 42., 23., 9.], 0., 21.);
        }
        "sainte-chapelle" => sainte_chapelle::sainte_chapelle(s),
        "saint-quentin-en-yvelines-velodrome" => {
            s.arena(WHITE, [0., 0., 126., 145.], 0., 25.);
            s.drum(GLASS, [0., 64., 79., 21.], 0., 16.);
            s.vault(WHITE, [0., 14., 71., 38.], 24., 31.);
        }
        "stade-jean-bouin" => {
            s.field(METAL, [0., 0., 134., 162.], 0., 22.);
            s.ring(METAL, Vec2::new(0., 0.), [51., 73.], 22., 28.);
            s.block(WHITE, [0., 67., 93., 25.], 21., 28.5);
        }
        "stade-yves-du-manoir" => {
            s.field(STONE, [0., 0., 136., 201.], 0., 14.);
            s.masonry(SAND, [-59., 0., 22., 131.], 10., 21.);
            s.block(METAL, [-57., 0., 27., 147.], 20., 22.);
        }
        "vaires-sur-marne-nautical-stadium" => {
            s.pool(WATER, [0., 0., 217., 71.], 0., 1.);
            s.curtain(GLASS, [0., 42., 121., 17.], 0., 9.);
            s.block(WHITE, [0., 41., 135., 22.], 9., 11.);
            s.needle(METAL, [94., 40., 6., 9.], 0., 18.);
        }
        _ => return None,
    }
    Some(())
}
