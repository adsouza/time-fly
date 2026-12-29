//! Those who ride in the three-wheelers, the open carriages and on the roofs of the horse buses.
use super::driver::{dress, rider};
use super::horses::{GARDEN_DECK_M, GARDEN_ROWS, garden_row, knifeboard_seats};
use super::*;
use crate::sitters::{Dress, GOWNS, carried, casual, pick};

use std::f32::consts::{FRAC_PI_2, PI};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::buses::carts::Garb;
use timefly_geom::people::{Build, Figure, Folk, Headgear, Look, roll};

/// Somewhere to sit, in the axes of what it is on.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Seat {
    /// Its top, under their hips.
    pub at: Vec3,
    /// The way they face, turned from ahead about the vertical (radians).
    pub yaw: f32,
    /// How far over it their ankles are (m).
    pub(super) drop: f32,
    /// How far the roof is over it (m).
    pub(super) room: f32,
}

impl Seat {
    /// Whether whoever sits on either could on the other.
    pub fn sits_like(&self, other: &Seat) -> bool {
        (self.drop, self.room) == (other.drop, other.room)
    }
}

/// Under the sky.
const OPEN: f32 = f32::INFINITY;
/// How many ride at most: the roof of a horse bus has room for more.
const MOST: usize = 8;

/// Where passengers of `kind` can be seen to sit.
pub fn seats(kind: Kind) -> Vec<Seat> {
    let seat = |x, y, z, yaw, drop, room| Seat {
        at: Vec3::new(x, y, z),
        yaw,
        drop,
        room,
    };
    match kind {
        Kind::Trike(trike, _) => trikes::benches(trike),
        // On both sides of the board along the middle of the roof, their feet by its edge.
        Kind::Knifeboard => {
            let ([middle, long], top) = knifeboard_seats();
            let places = (long / 0.52).floor() as i32;
            let at = |k: i32| middle + 0.52 * (k as f32 - (places - 1) as f32 / 2.0);
            (0..places)
                .flat_map(|k| [-1.0_f32, 1.0].map(|side| (at(k), side)))
                .map(|(x, side)| seat(x, top, 0.24 * side, -side * FRAC_PI_2, -0.23, OPEN))
                .collect()
        }
        Kind::GardenSeat => (0..GARDEN_ROWS)
            .flat_map(|row| [-0.8, -0.4, 0.4, 0.8].map(|z| (garden_row(row) + 0.17, z)))
            .map(|(x, z)| seat(x, GARDEN_DECK_M + 0.455, z, 0.0, -0.32, OPEN))
            .collect(),
        Kind::Cart(Cart::Hansom) => {
            let back = carts::back(Cart::Hansom) - 0.42;
            [-0.25, 0.25]
                .map(|z| seat(back + 0.38, 1.2, z, 0.0, -0.3, 0.94))
                .into()
        }
        Kind::Cart(Cart::Tonga) => {
            let back = carts::back(Cart::Tonga);
            [-0.29, 0.29]
                .map(|z| seat(back - 0.36, 1.17, z, PI, -0.31, 1.13))
                .into()
        }
        _ => Vec::new(),
    }
}

/// Which of the `seats` of the one of number `id` are taken.
pub fn taken(kind: Kind, seats: &[Seat], id: u32) -> Vec<usize> {
    let share = match kind {
        Kind::Knifeboard | Kind::GardenSeat => 0.34,
        _ => 0.62,
    };
    let seed = 0x5ea7 ^ u64::from(id);
    let mut out: Vec<usize> = Vec::new();
    for (n, seat) in seats.iter().enumerate() {
        // Nobody's knees between another's.
        let opposite = |k: &usize| {
            let other = &seats[*k];
            other.yaw != seat.yaw && (other.at.z - seat.at.z).abs() < 0.3 && other.at.x != seat.at.x
        };
        if roll(seed, n as u64) < share && !out.iter().any(opposite) {
            out.push(n);
        }
    }
    out.truncate(MOST);
    out
}

/// What a passenger wears where the drivers wear `garb`.
fn guise(kind: Kind, garb: Garb, year: CalendarYear, look: &Look, seed: u64) -> Dress {
    let western = matches!(
        garb,
        Garb::Tunic | Garb::Tricorn | Garb::Topper | Garb::Cap | Garb::Slouch
    );
    if western || matches!(kind, Kind::Trike(..)) {
        return casual(look, year.into(), seed);
    }
    let mut out = dress(garb);
    if look.build == Build::Woman {
        let cloth = pick(seed, 46, &GOWNS);
        out.robe = true;
        out.clothes.shirt = cloth;
        out.clothes.trousers = cloth;
        // A scarf over it would look like hair of its colour, and everyone's is black.
        out.worn = Headgear::BARE;
    }
    out
}

/// The skin of those who ride `kind`, on [`Folk`]'s scale.
fn skin(kind: Kind, garb: Garb) -> [f32; 2] {
    match kind {
        Kind::Trike(trike, _) => rider(trike).skin,
        _ => dress(garb).skin,
    }
}

/// The passenger of number `who` (of [`DRIVERS`]) on a `seat` of `kind` where its drivers wear
/// `garb`, about the top of the seat and facing ahead.
pub fn passenger(
    (kind, seat): (Kind, &Seat),
    (garb, year): (Garb, CalendarYear),
    who: u32,
) -> Figure {
    let folk = Folk {
        skin: skin(kind, garb),
        ..Folk::everyone(year.get()).women(0.5)
    };
    let who = 0x9a55_e9e4 ^ u64::from(who % DRIVERS);
    carried((seat.drop, seat.room), folk, who, |look, seed| {
        guise(kind, garb, year, look, seed)
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use timefly_core::transport::buses::trikes::Trike;

    use super::*;
    use timefly_core::transport::buses::trikes::Hue;
    use timefly_geom::people::HEAD_M;

    fn rode() -> impl Iterator<Item = Kind> {
        Kind::every().filter(|k| !seats(*k).is_empty())
    }

    #[test]
    fn people_ride_in_all_that_is_open() {
        for trike in Trike::ALL {
            assert!(!seats(Kind::Trike(trike, Hue::Any)).is_empty(), "{trike:?}");
        }
        let open = [
            Kind::Knifeboard,
            Kind::GardenSeat,
            Kind::Cart(Cart::Hansom),
            Kind::Cart(Cart::Tonga),
        ];
        for kind in open {
            assert!(!seats(kind).is_empty(), "{kind:?}");
        }
        for kind in rode() {
            let seats = seats(kind);
            let riding: Vec<usize> = (0..200).map(|id| taken(kind, &seats, id).len()).collect();
            let some = riding.iter().filter(|n| **n > 0).count();
            assert!((90..=200).contains(&some), "{kind:?} {some}");
            assert!(riding.iter().all(|n| *n <= MOST));
        }
    }

    /// They sit within it, under its roof, on their own seats.
    #[test]
    fn passengers_have_room() {
        for kind in rode() {
            let wide = half_width_m(kind);
            for (n, seat) in seats(kind).iter().enumerate() {
                // A third of them to a seat, each time others.
                for who in (n as u32 % 3..DRIVERS).step_by(3) {
                    let ride = (Garb::Topper, CalendarYear(1900));
                    let Figure { body, head } = passenger((kind, seat), ride, who);
                    assert!(head.neck.y + HEAD_M < seat.room, "{kind:?} {who}");
                    let turn = Quat::from_rotation_y(seat.yaw);
                    for p in points(&body) {
                        let p = seat.at + turn * p;
                        assert!(p.y > 0.25, "{kind:?} {n} {p}");
                        assert!(p.z.abs() < wide + 0.12, "{kind:?} {n} {p} {wide}");
                    }
                }
            }
            for id in 0..50 {
                let seats = seats(kind);
                let taken = taken(kind, &seats, id);
                for (k, a) in taken.iter().enumerate() {
                    for b in &taken[..k] {
                        let apart = seats[*a].at.distance(seats[*b].at);
                        assert!(apart > 0.35, "{kind:?} {apart}");
                    }
                }
            }
        }
    }

    #[test]
    fn passengers_differ_and_women_among_them_wear_long_skirts_on_horse_buses() {
        let seat = seats(Kind::GardenSeat)[0];
        let ride = (Garb::Cap, CalendarYear(1900));
        let looks: Vec<Look> = (0..DRIVERS)
            .map(|who| passenger((Kind::GardenSeat, &seat), ride, who).head.look)
            .collect();
        let women = looks.iter().filter(|l| l.build == Build::Woman).count();
        assert!((6..19).contains(&women), "{women}");
        let all: std::collections::HashSet<Look> = looks.into_iter().collect();
        assert_eq!(all.len(), DRIVERS as usize);
    }
}
