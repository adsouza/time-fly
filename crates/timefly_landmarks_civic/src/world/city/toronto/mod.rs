//! Toronto: its towers and halls, and the neighborhoods people know it by.
mod crescent_town;
mod distillery;
mod fronts;
mod liberty;
#[cfg(test)]
mod tests;

use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    if neighborhood(s, name).is_some() {
        s.m.batch_flat_parts();
        return Some(());
    }
    match name {
        "50-absolute-world" => {
            s.twist();
        }
        "aga-khan-museum" => {
            s.masonry(WHITE, [0., 0., 75., 58.], 0., 15.);
            s.lean(PALE, [21., -6., 31., 44.], 0., 22.);
            s.curtain(GLASS, [-12., 5., 27., 26.], 0., 21.);
            s.pool(WATER, [14., 49., 23., 21.], 0., 1.);
            s.pool(WATER, [-14., 49., 23., 21.], 0., 1.);
        }
        "art-gallery-of-ontario" => {
            s.masonry(BRICK, [0., 0., 87., 52.], 0., 21.);
            s.curtain(BLUE, [-7., -17., 69., 32.], 21., 38.);
            s.barrel(GLASS, [32., 6., 25., 46.], 17., 32.);
            s.drum(GLASS, [0., 31., 94., 18.], 0., 23.);
        }
        "bmo-field" => {
            s.field(RED, [0., 0., 154., 191.], 0., 28.);
            s.barrel(WHITE, [63., 0., 37., 155.], 26., 37.);
            s.barrel(WHITE, [-63., 0., 37., 155.], 26., 37.);
            s.block(WHITE, [0., 82., 111., 24.], 25., 31.);
        }
        "casa-loma" => {
            s.pitched(STONE, [0., 0., 65., 32.], 25.);
            s.belfry(SAND, [-23., 11., 12., 12.], 0., 38.);
            s.drum(PALE, [21., 12., 14., 14.], 0., 32.);
            s.shard(COPPER, [21., 12., 14., 14.], 32., 41.);
            s.gate(PALE, [0., 17., 16., 6.], 0., 20.);
        }
        "city-centre-transit-terminal" => {
            s.block(STONE, [0., 0., 142., 37.], 0., 1.);
            s.masonry(BRICK, [0., 0., 48., 17.], 0., 8.);
            s.barrel(GLASS, [45., 0., 18., 32.], 3., 13.);
            s.barrel(GLASS, [-45., 0., 18., 32.], 3., 13.);
        }
        "city-hall" => {
            s.toronto();
        }
        "exhibition-place" => {
            s.gate(PALE, [0., 0., 29., 11.], 0., 29.);
            s.gate(PALE, [20., 0., 13., 11.], 0., 19.);
            s.gate(PALE, [-20., 0., 13., 11.], 0., 19.);
            s.statue(COPPER, [0., 0., 10., 7.], 29., 36.);
        }
        "hockey-hall-of-fame" => {
            s.masonry(PALE, [0., 0., 34., 35.], 0., 19.);
            s.rotunda(COPPER, [8., 10., 16., 16.], 18., 29.);
            s.portico(PALE, [0., 19., 22., 6.], 0., 18.);
        }
        "massey-hall" => {
            s.pitched(BRICK, [0., 0., 30., 44.], 21.);
            s.masonry(RED, [0., 22., 31., 6.], 0., 19.);
            s.gate(SAND, [0., 26., 12., 3.], 0., 13.);
        }
        "royal-ontario-museum" => {
            s.pitched(BRICK, [0., 0., 94., 43.], 27.);
            s.lean(METAL, [-21., 19., 38., 32.], 0., 37.);
            s.sail(METAL, [9., 25., 49., 37.], 0., 34.);
            s.shard(GLASS, [1., 20., 33., 29.], 0., 42.);
        }
        "scotiabank-arena" => {
            s.masonry(BRICK, [0., 0., 118., 153.], 0., 29.);
            s.barrel(METAL, [0., 0., 101., 136.], 29., 37.);
            s.drum(GLASS, [49., 68., 21., 24.], 0., 27.);
            s.drum(GLASS, [-49., 68., 21., 24.], 0., 27.);
        }
        "toronto-sign" => {
            s.torontosign();
        }
        _ => return None,
    }
    Some(())
}

/// What stands for a neighborhood, by its landmark's name.
fn neighborhood(s: &mut Site, name: &str) -> Option<()> {
    let phase = s.phase.unwrap_or_default();
    match name {
        "crescent-town" if !phase.is_empty() => crescent_town::farm(s, phase == "school"),
        "crescent-town" => crescent_town::massey_square(s),
        "crescent-place" => crescent_town::crescent_place(s),
        "crescent-town-walkway" => crescent_town::walkway(s),
        "carpet-factory" => liberty::carpet_factory(s),
        "distillery-district" => distillery::works(s, phase != "steam", phase == "open"),
        "stone-distillery" => distillery::stone_distillery(s),
        "worts-windmill" => distillery::windmill(s, phase == "sails"),
        "toy-factory" => liberty::toy_factory(s, phase == "lofts"),
        "inglis-works" => liberty::inglis_works(s, phase == "market"),
        "central-prison-chapel" => liberty::prison_chapel(s, phase == "alone"),
        _ => return None,
    }
    Some(())
}
