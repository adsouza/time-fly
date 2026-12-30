use super::super::tests::{PLANS, city_hall_in};
use super::shape::Shape;
use super::*;
use bevy_math::Vec3Swizzles;
use bevy_mesh::VertexAttributeValues;
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::Station;
use timefly_core::transport::subway::trains::{Stage, services};

const PRESENT: Era = Era {
    year: CalendarYear::PRESENT,
};

fn positions(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a mesh with places");
    };
    all.iter().map(|p| Vec3::from(*p))
}

fn standing(service: &Service) -> Moment {
    (0..10_000)
        .filter_map(|i| service.at(f64::from(i) * 0.1))
        .find(|m| matches!(m.stage, Stage::Standing(s) if s > 5.0))
        .expect("a train that stands")
}

/// Every car of the trains that stand at `station`, with the way they came by.
fn stood(station: &Station, plan: &Plan, year: CalendarYear) -> Vec<(Service, Way, Vec<Pose>)> {
    services(station, year)
        .into_iter()
        .filter(|s| s.platform.is_some())
        .map(|s| {
            let way = Way::new(plan, &s, station.halls[s.hall].length_m());
            let cars = way.cars(&standing(&s), s.cars).collect();
            (s, way, cars)
        })
        .collect()
}

#[test]
fn a_standing_trains_doors_open_on_its_platform() {
    let mut worst = 0.0f32;
    for (station, plan) in PLANS.iter() {
        for (service, way, cars) in stood(station, plan, CalendarYear::PRESENT) {
            let hall = &plan.halls[service.hall];
            for pose in &cars {
                assert!(pose.shown, "{}", station.name);
                let side = if pose.turned { -way.side } else { way.side };
                let turn = bevy_math::Quat::from_rotation_y(pose.yaw);
                // From the middle of the car out over the platform's edge, a little way in.
                let [out, by] =
                    [0.0, 0.05].map(|x| (pose.at + turn * Vec3::new(x, 0.0, side * 3.9)).xz());
                let on = hall.platforms.iter().any(|[l, r]| {
                    (1..l.len()).any(|i| {
                        let quad = [l[i - 1], l[i], r[i], r[i - 1]];
                        super::super::inside(out, by, &quad).is_some()
                    })
                });
                assert!(on, "{} {:?} {:?}", station.name, service.track, pose);
                // And none of it over the edge.
                let half = service.stock.half_width_m() as f32;
                let long = service.stock.length_m() as f32 / 2.0 - 0.25;
                for x in [-long, -long / 2.0, 0.0, long / 2.0, long] {
                    let p = (pose.at + turn * Vec3::new(x, 0.0, side * half)).xz();
                    let past = hall
                        .platforms
                        .iter()
                        .flatten()
                        .flat_map(|edge| edge.windows(2))
                        .filter_map(|leg| {
                            let along = leg[1] - leg[0];
                            let share = (p - leg[0]).dot(along) / along.length_squared();
                            let mid = pose.at.xz();
                            let off = |q: Vec2| along.normalize().perp_dot(q - leg[0]);
                            ((0.0..1.0).contains(&share) && off(p) * off(mid) < 0.0)
                                .then(|| off(p).abs())
                        })
                        .fold(0.0, f32::max);
                    worst = worst.max(past);
                    assert!(past < 0.38, "{}: {past} m into the edge", station.name);
                }
            }
        }
    }
    assert!(worst < 0.38);
}

#[test]
fn the_first_subways_trains_stand_round_its_curve() {
    let (station, plan) = city_hall_in(1929);
    let all = stood(station, &plan, CalendarYear(1929));
    let [(service, _, cars)] = &all[..] else {
        panic!("one track");
    };
    assert_eq!((service.stock, cars.len()), (Stock::LowV, 5));
    // Every car a little farther round than the last.
    let turns = cars[..4].windows(2).map(|w| (w[0].yaw - w[1].yaw).sin());
    let turns: Vec<_> = turns.collect();
    assert!(turns.iter().all(|t| t.abs() > 0.15), "{turns:?}");
    assert!(turns.windows(2).all(|t| t[0] * t[1] > 0.0), "{turns:?}");
}

#[test]
fn cars_come_out_of_the_dark_and_go_into_it() {
    let (station, plan) = &PLANS[0];
    let service = &services(station, CalendarYear::PRESENT)[0];
    let way = Way::new(plan, service, station.halls[0].length_m());
    let mut last: Option<Vec<Pose>> = None;
    let mut most = 0.0f32;
    let steps = (0..4_000).filter_map(|i| service.at(f64::from(i) * 0.05));
    let number = service.at(0.0).map_or(0, |m| m.number) + 1;
    for moment in steps.filter(|m| m.number == number) {
        let cars: Vec<_> = way.cars(&moment, service.cars).collect();
        if let Some(last) = &last {
            for (a, b) in last.iter().zip(&cars) {
                assert!(a.at.distance(b.at) < 0.8);
            }
        } else {
            assert!(cars.iter().all(|c| !c.shown && c.lit == 0.0));
        }
        most = most.max(cars[0].lit);
        let heard = way.heard_at(&moment, service.cars);
        assert!(heard.is_finite());
        last = Some(cars);
    }
    assert_eq!(most, 1.0);
    assert!(last.unwrap().iter().all(|c| !c.shown));
}

#[test]
fn every_kind_of_car_is_built_to_its_size() {
    for stock in Stock::ALL {
        let fleet = fleet(stock, PRESENT);
        let (half, side) = (
            stock.length_m() as f32 / 2.0,
            stock.half_width_m() as f32 + 0.02,
        );
        for car in fleet.middles.iter().chain([&fleet.cab]) {
            for mesh in [
                &car.body,
                &car.inside,
                &car.papers,
                &car.words,
                &car.covers,
                &car.riders,
                &car.shut,
            ] {
                for p in positions(mesh) {
                    assert!(p.is_finite());
                    assert!(p.x.abs() < half + 0.05 && p.z.abs() < side, "{stock:?} {p}");
                    assert!((-0.9..2.8).contains(&p.y), "{stock:?} {p}");
                }
            }
            // The two leaves of a door meet, and open into the wall beside it.
            let reach = |mesh: &Mesh| {
                positions(mesh).fold([f32::MAX, f32::MIN], |[a, b], p| [a.min(p.x), b.max(p.x)])
            };
            let ([fore, _], [aft, _]) = (reach(&car.fore), reach(&car.aft));
            assert!((fore - aft - slide_m(stock) / 0.97).abs() < 0.02);
            assert!(positions(&car.fore).all(|p| p.z > 0.0));
        }
        let peopled = |car: &Car| positions(&car.riders).count() > 500;
        assert!(fleet.middles.iter().all(peopled) && peopled(&fleet.cab));
        for car in fleet.middles.iter().chain([&fleet.cab]) {
            // The first cars of Paris are half as long as the others.
            let few = if half < 5.0 { 2 } else { 4 };
            assert!(car.heads.len() >= few, "{stock:?}");
            for head in &car.heads {
                // They face the middle of the car, their hats off its walls.
                let ahead = bevy_math::Quat::from_rotation_y(head.yaw) * Vec3::X;
                assert!(ahead.z * head.neck.z < -0.5, "{stock:?} {head:?}");
                assert!(head.neck.z.abs() < side - 0.15, "{stock:?} {head:?}");
                assert!((0.9..1.2).contains(&head.neck.y), "{stock:?} {head:?}");
            }
        }
    }
}

#[test]
fn open_doors_are_out_of_the_doorway_and_not_across_a_window() {
    for stock in Stock::ALL {
        let shape = shape::Shape::of(stock);
        for door in shape.doors {
            for way in [-1.0, 1.0] {
                let from = door + way * slide_m(stock);
                let to = from + way * shape.door_half_m;
                let (a, b) = (from.min(to), from.max(to));
                let crossed = shape.windows().into_iter().any(|[p, q]| p < b && q > a);
                assert!(!crossed, "{stock:?} {door}");
                assert!(b < shape.half_m && a > -shape.half_m);
            }
        }
    }
}

#[test]
fn signs_are_lit_since_there_were_any() {
    let in_year = |stock, year| {
        let era = Era {
            year: CalendarYear(year),
        };
        signs(stock, "A", era)
    };
    assert!(in_year(Stock::LowV, 1929).is_none());
    // The city's own lines had their letters from the first, on the front alone.
    let r9 = in_year(Stock::R9, 1950).unwrap();
    assert!(positions(&r9.front).count() > 0 && positions(&r9.side).count() == 0);
    let r32 = in_year(Stock::R32, 1991).unwrap();
    assert!(positions(&r32.side).count() > 0);
}

#[test]
fn the_cars_were_covered_in_names_in_the_seventies() {
    let faces = |year| {
        let era = Era {
            year: CalendarYear(year),
        };
        positions(&fleet(Stock::R32, era).cab.body).count()
    };
    assert!(faces(1974) > faces(1991) + 1_000);
}

/// The doors along the platforms of today's stations, each with its trains.
fn gated() -> impl Iterator<
    Item = (
        &'static Station,
        &'static Plan,
        Service,
        Way,
        Vec<Pose>,
        Row,
    ),
> {
    PLANS.iter().flat_map(|(station, plan)| {
        let kind = station.gates(CalendarYear::PRESENT);
        let trains = stood(station, plan, CalendarYear::PRESENT);
        kind.into_iter()
            .zip(std::iter::once(trains))
            .flat_map(move |(kind, trains)| {
                trains.into_iter().map(move |(service, way, cars)| {
                    let row = Row::new(kind, &way, &service);
                    (*station, plan, service, way, cars, row)
                })
            })
    })
}

/// Whether `p` is in a block of a screen at `place`.
fn hits(place: (Vec3, f32), blocks: &[Block], p: Vec3) -> bool {
    let own = bevy_math::Quat::from_rotation_y(-place.1) * (p - place.0);
    let within = |b: &Block| (own - b.centre).abs().cmple(b.half + 1e-3).all();
    blocks.iter().any(within)
}

#[test]
fn the_platforms_doors_open_where_the_trains_are() {
    let mut met = 0;
    for (station, _, service, way, cars, row) in gated() {
        let (open, shut) = (row.blocks(true), row.blocks(false));
        assert_eq!(row.cars.len(), cars.len());
        let shape = Shape::of(service.stock);
        for (pose, place) in cars.iter().zip(&row.cars) {
            let side = if pose.turned { -way.side } else { way.side };
            let turn = bevy_math::Quat::from_rotation_y(pose.yaw);
            let past = service.stock.half_width_m() as f32 + row.deep_m() / 2.0;
            for door in shape.doors {
                for x in [-1.0, 0.0, 1.0].map(|s| door + s * shape.door_half_m) {
                    let p = pose.at + turn * Vec3::new(x, 1.0, side * past);
                    let any = |blocks: &[Block]| row.cars.iter().any(|c| hits(*c, blocks, p));
                    assert!(any(&shut), "{}: a gap at {x}", station.name);
                    assert!(!any(&open), "{}: a post in the door at {x}", station.name);
                    met += 1;
                }
            }
            assert!(pose.at.distance(place.0) < 0.3, "{}", station.name);
            // On the platform, however far that is from the train.
            let deep = row.deep_m();
            assert!((0.2..1.3).contains(&deep), "{}: {deep} m", station.name);
        }
    }
    assert!(met > 200, "{met}");
}

#[test]
fn the_platforms_doors_keep_clear_of_its_stairs_and_walls() {
    use timefly_core::flight::obstacles::Obstacle;
    let mut worst = (0.0f32, "");
    for (station, plan, service, _, _, row) in gated() {
        // The columns stand 0.6 m in from the edge.
        let solid = plan.obstacles().into_iter().filter_map(|o| match o {
            Obstacle::OrientedBox {
                centre_m,
                half_m,
                yaw,
            } if half_m.max_element() > 0.5 => {
                Some(((centre_m - plan.origin).as_vec3(), half_m, yaw))
            }
            _ => None,
        });
        let solid: Vec<_> = solid.collect();
        let half = service.stock.length_m() as f32 / 2.0;
        let z = service.stock.half_width_m() as f32 + row.deep_m();
        for place in &row.cars {
            for i in -20..=20 {
                let p = beside(*place, Vec3::new(half * i as f32 / 20.0, 1.2, z));
                for (centre, size, yaw) in &solid {
                    let own = bevy_math::Quat::from_rotation_y(-yaw) * (p - *centre);
                    let into = (*size - own.abs()).min_element();
                    if into > worst.0 {
                        worst = (into, &station.name);
                    }
                }
            }
        }
    }
    println!("{worst:?}");
    assert!(worst.0 < 0.16, "{worst:?}");
}

#[test]
fn a_leaf_slides_out_of_its_doorway() {
    use timefly_core::transport::subway::gates::Gates;
    for (.., row) in gated().take(12) {
        let screens = row.screens(None);
        let reach = |mesh: &Mesh| {
            let xs = positions(mesh).map(|p| p.x);
            xs.fold([f32::INFINITY, f32::NEG_INFINITY], |[a, b], x| {
                [a.min(x), b.max(x)]
            })
        };
        let [[a, b], [c, d]] = [&screens.aft.frame, &screens.fore.frame].map(reach);
        // They meet in the middle of each doorway.
        assert!((c - a - (d - b)).abs() < 1e-3 && c > a);
        assert!(row.slide_m() > 0.6 && row.slide_m() < c - a + 0.1);
        assert!(positions(&screens.fixed.glass).count() > 20);
    }
    let kinds: Vec<_> = PLANS
        .iter()
        .filter_map(|(s, _)| s.gates(CalendarYear::PRESENT))
        .collect();
    assert!(kinds.contains(&Gates::Tall) && kinds.contains(&Gates::Low));
}
