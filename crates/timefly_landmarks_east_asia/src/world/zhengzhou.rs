//! Historic Zhengzhou Shang City monuments (rank 1074): the rammed-earth palace platforms
//! in the north-east of the walled city.
use super::*;

const RAMMED_EARTH: Colour = [168, 138, 96];
const EARTH_DARK: Colour = [128, 104, 74];
const TIMBER: Colour = [104, 74, 48];
const THATCH: Colour = [150, 128, 82];
const LOESS: Colour = [186, 160, 118];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "zhengzhou-palace-platforms" => palace_platforms(s),
        _ => return None,
    }
    Some(())
}

/// A timber-post hall on a rammed-earth platform under a hipped thatch roof.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], platform: f32, eaves: f32) {
    s.block(RAMMED_EARTH, [x, z, l, w], 0., platform);
    s.block(EARTH_DARK, [x, z, l - 3., w - 3.], platform, eaves);
    s.with_finish(Finish::Timber, |s| {
        if s.near() {
            s.colonnade(
                TIMBER,
                [x, z - (w * 0.5 - 1.2), l - 2.],
                platform,
                eaves,
                12,
                0.5,
            );
            s.colonnade(
                TIMBER,
                [x, z + (w * 0.5 - 1.2), l - 2.],
                platform,
                eaves,
                12,
                0.5,
            );
        }
    });
    s.taper(THATCH, [x, z, l, w], eaves, eaves + w * 0.3, [l * 0.7, 0.6]);
}

fn palace_platforms(s: &mut Site) {
    s.block(LOESS, [0., 0., 216., 156.], 0., 0.6);
    // Platforms of the Erligang palace district, the largest over 60 m long.
    let halls: [(f32, f32, f32, f32); 4] = [
        (-40., -30., 65., 14.),
        (40., -40., 52., 13.),
        (-30., 34., 44., 12.),
        (52., 30., 38., 11.),
    ];
    match s.phase {
        Some("ruin") => {
            for &(x, z, l, w) in &halls {
                s.block(EARTH_DARK, [x, z, l, w], 0., 1.2);
            }
        }
        _ => {
            for &(x, z, l, w) in &halls {
                hall(s, [x, z, l, w], 1.5, 5.);
            }
            // The water channel and stone-lined cistern beside the palaces.
            s.block(EARTH_DARK, [0., 0., 120., 3.], 0.6, 0.8);
            s.block(EARTH_DARK, [-80., 60., 18., 14.], 0.6, 1.0);
        }
    }
}
