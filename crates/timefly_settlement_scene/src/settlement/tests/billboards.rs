use timefly_settlement::billboards::Billboard;
use timefly_settlement::tiles::TileJob;

use super::*;

/// The billboards of Times Square, as how far each is along the avenue from the tower and across
/// it, and which way it faces.
fn hung(year: i32) -> Vec<(DVec2, f64, Billboard)> {
    let (_, source) = flat_in(year, 40.765, -73.995);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut job = TileJob::new(&source, key);
    job.inputs = shipped_inputs(&source, key);
    while !job.step(&source) {}
    let tower = source
        .works
        .landmarks()
        .find(|p| p.entry.id == "newyorkcity-times-square")
        .expect("the tower");
    let avenue = tower.axis.perp();
    let from = |b: Billboard| {
        let to = DVec2::new(b.at.x, b.at.z) - tower.centre;
        let at = DVec2::new(to.dot(avenue), to.dot(tower.axis));
        (at, b.out.dot(tower.axis), b)
    };
    job.finish().billboards.into_iter().map(from).collect()
}

/// Tony, 2026-12-28: "Can we also add digital billboards for them to the buildings in Times
/// square?"
#[test]
fn times_square_is_hung_with_billboards_on_both_sides() {
    let mut most = 0;
    let years = [(1929, 15), (1950, 5), (1991, 10), (2026, 20)];
    // Side by side: each takes several seconds and needs nothing of the others.
    let made = std::thread::scope(|threads| {
        years
            .map(|(year, _)| threads.spawn(move || hung(year)))
            .map(|year| year.join().unwrap())
    });
    for ((year, least), all) in years.into_iter().zip(made) {
        let on = |side: f64| {
            let round = all.iter().filter(|(at, ..)| at.length() > 30.0);
            round.filter(|(_, out, _)| out * side > 0.5).count()
        };
        println!("{year}: {} {} {}", all.len(), on(1.0), on(-1.0));
        assert!(on(1.0) >= least && on(-1.0) >= least, "{year}");
        most = most.max(all.len());
        // The first video screens came in 1990, on the tower and a few of the buildings.
        let screens = all.iter().filter(|(.., b)| b.screen).count();
        let on_tower = |(at, _, b): &(DVec2, f64, Billboard)| at.length() < 30.0 && b.screen;
        match year {
            1929 | 1950 => assert_eq!(screens, 0),
            1991 => {
                assert!((6..all.len() / 2).contains(&screens), "{screens}");
                assert!(all.iter().any(on_tower));
            }
            _ => assert_eq!(screens, all.len()),
        }
        println!("{screens} screens");
        assert!(year != 2026 || all.len() == most);
        for (i, (_, _, a)) in all.iter().enumerate() {
            assert!(a.at.y as f32 - a.high_m() / 2.0 > 10.0 + 3.9);
            for (.., b) in &all[i + 1..] {
                let level = (a.at.y - b.at.y).abs() as f32 >= (a.high_m() + b.high_m()) / 2.0;
                let apart = (a.at.xz() - b.at.xz()).length() as f32;
                let other = a.out.dot(b.out) < 0.9;
                assert!(
                    level || other || apart > 0.4 * (a.wide_m + b.wide_m),
                    "{a:?} {b:?}"
                );
            }
        }
    }
}
