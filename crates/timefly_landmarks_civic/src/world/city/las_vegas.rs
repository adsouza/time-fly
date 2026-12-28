//! The Las Vegas Strip.
use super::*;

mod bellagio;
mod caesars;
mod city_center;
mod hard_rock;
mod luxor;
mod new_york;
mod paris;
mod plans;
mod sphere;
mod treasure_island;
mod venetian;
mod wynn;

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "bellagio" => bellagio::build(s),
        "aria" => city_center::aria(s),
        "caesars-palace" => caesars::build(s),
        "cosmopolitan" => city_center::cosmopolitan(s),
        "encore" => wynn::encore(s),
        "fontainebleau-las-vegas" => city_center::fontainebleau(s),
        "hard-rock-hotel-casino" => hard_rock::build(s),
        "luxor" => luxor::build(s),
        "new-york-new-york-hotel-casino" => new_york::build(s),
        "paris-las-vegas-hotel-casino" => paris::build(s),
        "palazzo" => venetian::palazzo(s),
        "sphere" => sphere::build(s),
        "treasure-island-las-vegas" => treasure_island::build(s),
        "veer-towers" => city_center::veer(s),
        "venetian" => venetian::build(s),
        "wynn-las-vegas" => wynn::wynn(s),
        _ => return massing(s, name),
    }
    Some(())
}

/// Those without a model of their own yet: their masses and colours.
fn massing(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "circus-circus" => {
            s.masonry(WHITE, [0., 0., 132., 27.], 0., 71.);
            s.oval(RED, [0., 48., 77., 77.], 0., 15.);
            s.shard(WHITE, [0., 48., 87., 87.], 15., 38.);
            s.shard(RED, [0., 48., 12., 12.], 34., 48.);
        }
        "excalibur-hotel-casino" => {
            s.masonry(WHITE, [0., 0., 164., 31.], 0., 73.);
            s.belfry(RED, [48., 43., 14., 14.], 0., 53.);
            s.belfry(RED, [-48., 43., 14., 14.], 0., 53.);
            s.shard(BLUE, [48., 43., 19., 19.], 44., 62.);
            s.shard(BLUE, [-48., 43., 19., 19.], 44., 62.);
            s.gate(SAND, [0., 49., 47., 14.], 0., 29.);
            s.belfry(PALE, [25., 49., 16., 16.], 0., 48.);
            s.belfry(PALE, [-25., 49., 16., 16.], 0., 48.);
        }
        "flamingo-las-vegas" => {
            s.masonry(WHITE, [0., 0., 142., 26.], 0., 80.);
            s.masonry(ROSE, [-43., 23., 33., 95.], 0., 76.);
            s.block(ROSE, [45., 37., 27., 11.], 0., 43.);
            s.block(GOLD, [45., 42., 29., 6.], 24., 34.);
        }
        "formula-1-pit-building" => {
            s.curtain(DARK, [0., 0., 267., 34.], 0., 21.);
            s.block(RED, [0., 0., 283., 39.], 21., 24.);
            s.block(TILE, [-54., 0., 119., 24.], 24., 28.);
        }
        "high-roller-wheel" => {
            s.wheel(METAL, [0., 0., 158., 47.], 0., 168.);
            s.masonry(WHITE, [0., 22., 41., 21.], 0., 13.);
        }
        "little-church-of-the-west" => {
            s.pitched(BRICK, [0., 0., 8., 23.], 9.);
            s.belfry(SAND, [0., 10., 4., 4.], 0., 15.);
            s.gate(WHITE, [0., 13., 4., 2.], 0., 5.);
        }
        "mandalay-bay" => {
            s.curtain(GOLD, [0., 0., 154., 28.], 0., 146.);
            s.curtain(GOLD, [0., 27., 34., 109.], 0., 139.);
            s.drum(GLASS, [0., 0., 36., 33.], 0., 148.);
        }
        "mgm-grand" => {
            s.curtain(COPPER, [0., 0., 179., 39.], 0., 89.);
            s.curtain(COPPER, [0., 0., 42., 161.], 0., 88.);
            s.drum(GOLD, [34., 77., 31., 32.], 0., 24.);
            s.statue(GOLD, [64., 82., 11., 10.], 0., 16.);
        }
        "resorts-world-las-vegas" => {
            s.curtain(RED, [0., 0., 171., 33.], 0., 205.);
            s.curtain(RED, [-73., -33., 95., 34.], 0., 177.);
            s.block(DARK, [21., 17., 97., 2.], 47., 168.);
        }
        "rio-hotel-casino-a-destination-by-hyatt-hotel" => {
            s.curtain(BLUE, [0., 0., 124., 33.], 0., 108.);
            s.curtain(RED, [37., -12., 36., 81.], 0., 123.);
            s.block(ROSE, [0., 0., 124., 35.], 89., 94.);
        }
        "strat-hotel-casino-tower" => {
            s.needle(WHITE, [0., 0., 19., 43.], 0., 350.);
            s.masonry(PALE, [66., -19., 94., 31.], 0., 72.);
            s.shard(RED, [4., 0., 5., 5.], 286., 341.);
            s.shard(RED, [-4., 0., 5., 5.], 286., 341.);
        }
        "t-mobile-arena" => {
            s.arena(BRICK, [0., 0., 141., 171.], 0., 39.);
            s.drum(GLASS, [19., 66., 92., 41.], 0., 28.);
            s.block(METAL, [24., 81., 73., 10.], 21., 26.);
        }
        "welcome-to-fabulous-las-vegas-sign" => {
            s.block(BLUE, [1.8, 0., 0.4, 0.4], 0., 6.);
            s.block(BLUE, [-1.8, 0., 0.4, 0.4], 0., 6.);
            s.oval(WHITE, [0., 0., 6., 1.], 3., 6.);
            s.block(RED, [0., 0.2, 4., 1.], 4., 5.);
            s.shard(GOLD, [0., 0., 2., 1.], 6., 8.);
        }
        _ => return None,
    }
    Some(())
}
