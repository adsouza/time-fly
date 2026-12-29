//! The people who drive the carts, carriages, horse buses and three-wheelers, seated with the reins
//! or the bars in their hands, in the clothes of their land and time.
use super::*;

use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::buses::carts::Garb;
use timefly_core::transport::buses::trikes::Trike;
use timefly_geom::people::figure::{self, Clothes, Pose};
use timefly_geom::people::{Figure, Folk, Hat, Head, Headgear, Look, Rgb};

/// How many people a garb's drivers are picked from: those in one garb share their meshes.
pub const DRIVERS: u32 = 24;

struct Dress {
    clothes: Clothes,
    /// Whether the coat falls over the knees.
    robe: bool,
    worn: Headgear,
    /// The lightest and darkest skin of those who wear it, on [`Folk`]'s scale.
    skin: [f32; 2],
}

const DARK: Rgb = [32, 26, 24];
const LEATHER: Rgb = [58, 40, 28];
const SANDAL: Rgb = [122, 84, 52];

fn dress(garb: Garb) -> Dress {
    let made = |coat, legs, shoes, hat, felt| Dress {
        clothes: Clothes::new(coat, legs, shoes),
        robe: false,
        worn: Headgear::new(hat, felt),
        skin: [0.0, 1.0],
    };
    let robed = |coat, legs, shoes, hat, felt| Dress {
        robe: true,
        ..made(coat, legs, shoes, hat, felt)
    };
    let of = |skin, dress| Dress { skin, ..dress };
    match garb {
        Garb::Tunic => of(
            [0.0, 0.45],
            made(
                [116, 84, 52],
                [84, 80, 66],
                LEATHER,
                Hat::Hood,
                [86, 98, 70],
            ),
        ),
        Garb::Tricorn => of(
            [0.0, 0.6],
            made([94, 66, 44], [186, 174, 146], LEATHER, Hat::Tricorn, DARK),
        ),
        Garb::Topper => made(
            [58, 60, 74],
            [104, 98, 90],
            LEATHER,
            Hat::Topper,
            [30, 30, 34],
        ),
        Garb::Cap => made([88, 82, 72], [62, 62, 66], LEATHER, Hat::Cap, [104, 94, 78]),
        Garb::Wrap => {
            let cloth = [226, 218, 198];
            let mut dress = of([0.4, 0.9], made(cloth, cloth, SANDAL, Hat::Bare, DARK));
            dress.clothes.sleeves = 0.12;
            dress.clothes.legs = 0.6;
            dress
        }
        Garb::Kurta => of(
            [0.3, 0.85],
            robed(
                [232, 226, 210],
                [224, 218, 202],
                SANDAL,
                Hat::Turban,
                [196, 74, 44],
            ),
        ),
        Garb::Gown => of(
            [0.0, 0.4],
            robed([58, 82, 124], [52, 70, 104], DARK, Hat::Skullcap, DARK),
        ),
        Garb::Kasa => {
            let straw = [206, 178, 116];
            let mut dress = of(
                [0.0, 0.4],
                made([44, 60, 98], [44, 52, 80], SANDAL, Hat::Cone, straw),
            );
            dress.clothes.legs = 0.62;
            dress
        }
        Garb::Turban => of(
            [0.1, 0.6],
            robed(
                [140, 54, 50],
                [92, 80, 116],
                LEATHER,
                Hat::Turban,
                [236, 230, 214],
            ),
        ),
        Garb::Fez => of(
            [0.1, 0.8],
            made(
                [70, 66, 92],
                [206, 196, 174],
                LEATHER,
                Hat::Fez,
                [168, 34, 34],
            ),
        ),
        Garb::Straw => of(
            [0.15, 0.8],
            made(
                [236, 230, 214],
                [226, 218, 200],
                SANDAL,
                Hat::Wide(14),
                [220, 196, 138],
            ),
        ),
        Garb::Slouch => made(
            [112, 86, 58],
            [96, 90, 78],
            LEATHER,
            Hat::Wide(9),
            [128, 106, 78],
        ),
    }
}

/// The driver of a three-wheeler, and where their hips are.
fn rider(trike: Trike) -> Dress {
    let made = |shirt, trousers, cap: Option<Rgb>, skin| Dress {
        clothes: Clothes {
            sleeves: 0.42,
            ..Clothes::new(shirt, trousers, DARK)
        },
        robe: false,
        worn: cap.map_or(Headgear::BARE, |c| Headgear::new(Hat::Peak, c)),
        skin,
    };
    match trike {
        // Khaki, as the rules of India's cities have it.
        Trike::Auto => made([176, 152, 106], [120, 104, 76], None, [0.35, 0.85]),
        Trike::TukTuk => made([62, 92, 150], [58, 60, 66], None, [0.1, 0.55]),
        Trike::Remork => made(
            [222, 220, 210],
            [66, 70, 84],
            Some([48, 62, 96]),
            [0.2, 0.65],
        ),
        Trike::Tricycle => made(
            [186, 54, 48],
            [70, 86, 116],
            Some([36, 38, 44]),
            [0.15, 0.6],
        ),
        Trike::Mototaxi => made(
            [92, 120, 96],
            [60, 66, 82],
            Some([168, 40, 38]),
            [0.2, 0.65],
        ),
    }
}

/// The driver of `kind` in `year`, where they sit in its body's place: the one of number `who`
/// (of [`DRIVERS`]) among those who wear `garb`. `None` for a bus with an engine.
pub fn driver(kind: Kind, garb: Garb, year: CalendarYear, who: u32) -> Option<Figure> {
    let (seat, dress, floor) = match kind {
        Kind::Trike(trike, _) => (trikes::seat(trike), rider(trike), trikes::floor(trike)),
        _ => (wheels::body(kind)?.seat.into(), dress(garb), None),
    };
    // Their shoes are on the floor, if it is near.
    let drop = floor.map_or(-0.32, |floor| (floor + SOLE_M - seat.y).max(-0.32));
    Some(seated((seat, drop), &dress, year, u64::from(who % DRIVERS)))
}

/// How far the soles are under the ankles (m).
const SOLE_M: f32 = 0.08;

/// A figure whose hips are at `seat` and whose ankles are `drop` over it, looking ahead, with their
/// hands before them.
fn seated((seat, drop): (Vec3, f32), dress: &Dress, year: CalendarYear, who: u64) -> Figure {
    let folk = Folk {
        skin: dress.skin,
        ..Folk::everyone(year.get()).women(0.15)
    };
    let look = Look::new(0x000d_214e ^ who, folk);
    let v = |x: f32, y: f32, z: f32| seat + Vec3::new(x, y, z);
    let both = |x, y, z: f32| [v(x, y, -z), v(x, y, z)];
    let pose = Pose {
        hips: v(0.0, 0.07, 0.0),
        neck: v(0.03, 0.07 + 0.51 * look.tall(), 0.0),
        hands: both(0.38, 0.29, 0.1),
        ankles: both(0.45, drop, 0.13),
        knees: Vec3::new(1.0, 1.0, 0.0),
        size: 1.0,
    };
    let mut l = figure::body(&look, &dress.clothes, &pose);
    if dress.robe {
        let skirt = l.of(dress.clothes.shirt);
        taper(skirt, v(0.0, 0.08, 0.0), v(0.43, 0.07, 0.0), 0.16, 0.14);
        taper(skirt, v(0.43, 0.1, 0.0), v(0.45, -0.27, 0.0), 0.15, 0.17);
    }
    Figure {
        body: l.mesh(),
        head: Head::new(look, dress.worn, pose.neck, who),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;
    use timefly_core::transport::buses::trikes::Hue;

    #[test]
    fn a_driver_sits_on_everything_that_animals_draw_and_every_three_wheeler() {
        for kind in Kind::every() {
            for who in 0..DRIVERS {
                let driver = driver(kind, Garb::Cap, CalendarYear(1900), who);
                let open = kind.is_drawn() || matches!(kind, Kind::Trike(..));
                assert_eq!(driver.is_some(), open, "{kind:?}");
                let Some(Figure { body, head }) = driver else {
                    continue;
                };
                let seat = match kind {
                    Kind::Trike(trike, _) => trikes::seat(trike),
                    _ => Vec3::from(wheels::body(kind).unwrap().seat),
                };
                let neck = head.neck - seat;
                assert!((0.5..0.66).contains(&neck.y), "{kind:?} {neck}");
                // Not through the floor or on the ground, nor out over the kerb.
                let floor = match kind {
                    Kind::Trike(trike, _) => trikes::floor(trike),
                    _ => None,
                };
                let floor = floor.unwrap_or(0.25);
                for p in points(&body) {
                    assert!(
                        p.y > floor - 0.005 && p.y < head.neck.y + 0.03,
                        "{kind:?} {p}"
                    );
                    assert!(p.z.abs() < 1.5, "{kind:?} {p}");
                }
            }
        }
    }

    /// The heads of the drivers of three-wheelers are under their roofs.
    #[test]
    fn a_three_wheelers_driver_fits_under_its_roof() {
        use timefly_geom::people::HEAD_M;
        for trike in Trike::ALL {
            let kind = Kind::Trike(trike, Hue::Any);
            for who in 0..DRIVERS {
                let head = driver(kind, Garb::Cap, CalendarYear(2026), who)
                    .unwrap()
                    .head;
                let high = head.neck.y + HEAD_M;
                assert!(high < trikes::size(trike)[0] - 0.03, "{trike:?} {high}");
            }
        }
    }

    #[test]
    fn no_two_lands_dress_their_drivers_alike_and_no_two_of_a_land_look_alike() {
        let garbs = [
            Garb::Tunic,
            Garb::Tricorn,
            Garb::Topper,
            Garb::Cap,
            Garb::Wrap,
            Garb::Kurta,
            Garb::Gown,
            Garb::Kasa,
            Garb::Turban,
            Garb::Fez,
            Garb::Straw,
            Garb::Slouch,
        ];
        let look = |garb| {
            let dress = dress(garb);
            format!("{:?} {:?}", dress.clothes, dress.worn)
        };
        let looks: std::collections::HashSet<String> = garbs.into_iter().map(look).collect();
        assert_eq!(looks.len(), garbs.len());
        let of_cabs = |who| driver(Kind::Cart(Cart::Cab), Garb::Topper, CalendarYear(1900), who);
        let faces: std::collections::HashSet<Look> = (0..DRIVERS)
            .map(|who| of_cabs(who).unwrap().head.look)
            .collect();
        assert_eq!(faces.len(), DRIVERS as usize);
    }
}
