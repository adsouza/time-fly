//! The great round tomb of the Mauretanian kings on its hill by the sea.
use super::*;
use crate::parts::lathe;

const STONE: Colour = [198, 178, 138];
const WORN_STONE: Colour = [172, 154, 118];
/// The square floor under it, the drum's radius, and where the steps begin.
const FLOOR: f32 = 64.;
const BASE: f32 = 0.9;
const R: f32 = 30.45;
const DRUM: f32 = 11.6;
/// The steps: how high each is and how far it lies behind the one below.
const STEP: [f32; 2] = [0.58, 0.72];
/// What is left stands 32.4 m high; it was about 40 m.
const NOW: f32 = 32.4;

pub(super) fn tomb(s: &mut Site) {
    let whole = s.phase == Some("tomb");
    let c = if whole { STONE } else { WORN_STONE };
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [0., 0., FLOOR, FLOOR], 0., BASE);
        cone(s, c, if whole { 40. } else { NOW });
        columns(s, c);
        for i in 0..4 {
            door(s, Vec2::from_angle(0.5 * PI * i as f32));
        }
        if !whole {
            // Stones pulled off by treasure hunters, by Salah Rais's men on the east most of all.
            let n = s.steps(70, 30, 10);
            for i in 0..n {
                let a = if i % 2 == 0 { 0.8 } else { TAU } * (spread(i + 7) - 0.5);
                let p = Vec2::from_angle(a) * (32.6 + 5.4 * spread(i * 3));
                if p.abs().max_element() > 38. {
                    continue;
                }
                s.strewn(c, [p.x, p.y, 2.4, 2.4], BASE - 0.3, 1, 1.5);
            }
        }
    });
}

fn cone(s: &mut Site, c: Colour, top: f32) {
    let [rise, back] = STEP;
    let lump = s.steps(1, 3, 6);
    let mut line = vec![
        (R, BASE),
        (R, DRUM - 1.2),
        (R + 0.7, DRUM - 1.1),
        (R + 0.7, DRUM),
    ];
    let mut y = DRUM;
    let mut r = R - 0.6;
    while y + rise * lump as f32 <= top - 1.4 && r > 2.6 {
        line.push((r, y));
        y += rise * lump as f32;
        line.push((r, y));
        r -= back * lump as f32;
    }
    if s.phase == Some("tomb") {
        // Nobody knows what crowned it: a plain urn stands for that.
        let last = [
            (2.4, y),
            (2.4, y + 1.2),
            (1.1, y + 1.8),
            (1.7, top - 2.4),
            (0.6, top - 1.),
        ];
        line.extend(last);
    } else {
        line.push((r, y));
        line.push((r, top));
    }
    line.push((0., top));
    let n = s.steps(72, 40, 20);
    lathe(s.m.part(c), Vec2::ZERO, &line, n, 0.);
    s.heap(Vec2::splat(R + 0.7), 3., |p| {
        let r = p.length();
        if r > R + 0.7 {
            0.
        } else {
            let climbed = DRUM + (R - 0.6 - r).max(0.) / back * rise;
            climbed.min(top)
        }
    });
}

fn columns(s: &mut Site, c: Colour) {
    let whole = s.phase == Some("tomb");
    let h = DRUM - 1.2 - BASE - 0.6;
    for i in 0..60 {
        let way = radial(2 * i + 1, 120);
        let p = way * (R + 0.1);
        let foot = way * (R + 0.2);
        if !whole && spread(i * 3 + 1) > 0.72 {
            continue;
        }
        s.roundel(c, foot.into(), &[(0.72, BASE), (0.72, BASE + 0.6)]);
        if whole {
            s.order_column(c, Order::Ionic, p, BASE + 0.6, [0.48, h], 1.);
        } else {
            // The capitals are gone.
            let line = [(0.48, BASE + 0.6), (0.42, BASE + 0.6 + 0.93 * h)];
            s.post(c, p, &line, s.steps(12, 6, 4));
        }
    }
}

/// A door of solid stone, whose mouldings make a cross.
fn door(s: &mut Site, way: Vec2) {
    let at = |y: f32| point(way * (R - 0.05), y);
    let plate = |w: f32, h: f32, u: f32| {
        [(-0.5, 0.), (0.5, 0.), (0.5, 1.), (-0.5, 1.)]
            .map(|(a, b): (f32, f32)| Vec2::new(a * w + u, b * h))
    };
    s.relief(PATCH, at(BASE), way, &plate(3.4, 6.9, 0.), 0.55);
    for u in [-0.72, 0.72] {
        for (lo, h) in [(0.5, 3.6), (4.6, 1.7)] {
            let mut line = plate(1.1, h, u);
            line.iter_mut().for_each(|p| p.y += 0.);
            s.relief(WORN, at(BASE + lo), way, &line, 0.62);
        }
    }
    s.relief(PATCH, at(BASE + 6.9), way, &plate(4.2, 0.6, 0.), 0.85);
}
