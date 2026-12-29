//! What is on a laptop of today: Time Fly, as on the television, and by turns with it a table of
//! what trips through time cost, which somebody fills in.

use std::sync::OnceLock;

use timefly_texgen::{hash3, smooth, unit};

use super::screen::{Screen, wide};
use super::time_fly;

pub const SIZE: [u32; 2] = time_fly::SIZE;
/// How long (s) the game is on, from how far into its own round, and then the table.
const PLAYS_S: f32 = 32.0;
const FROM_S: f32 = 16.0;
const TABLE_S: f32 = 28.0;

const INK: u32 = 0x24292e;
const PAPER: u32 = 0xffffff;
const LINE: u32 = 0xd9dde1;
const HEADS: u32 = 0xeef1f4;
const GREEN: u32 = 0x1d7a4c;
const FAINT: u32 = 0x7a838c;

const TRIPS: [&str; 5] = [
    "Rome 80",
    "Paris 1776",
    "London 1857",
    "New York 1929",
    "Tokyo 1991",
];
const COSTS: [&str; 3] = ["Fare", "Food", "Hats"];
/// The table's left and top corner, how wide the column of names and the others are, and how high
/// each row is.
const TABLE: [f32; 2] = [16.0, 53.0];
const NAMES_W: f32 = 82.0;
const CELL: [f32; 2] = [36.0, 13.0];
/// How long (s) a figure takes to type.
const EACH_S: f32 = 1.3;

/// Its picture `t` seconds in, as [`super::Programme::picture`].
pub fn picture(t: f32) -> Vec<u8> {
    let t = t.max(0.0) % (PLAYS_S + TABLE_S);
    if t < PLAYS_S {
        return time_fly::picture(FROM_S + t);
    }
    let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0) as u8;
    let texels = table(t - PLAYS_S).texels.into_iter();
    texels
        .flat_map(|[r, g, b]| [byte(r), byte(g), byte(b), 255])
        .collect()
}

/// What the `trip`th took of the `k`th cost.
fn cost(trip: usize, k: usize) -> u32 {
    let most = [900.0, 160.0, 95.0][k];
    let far = [1.0, 0.62, 0.55, 0.42, 0.3][trip];
    let share = if k == 0 {
        far
    } else {
        0.45 + 0.5 * unit(hash3(trip as u32, k as u32, 26))
    };
    (most * share) as u32
}

/// The left and top corner of a cell; the column 0 holds the names, the row 0 the heads.
fn cell(column: usize, row: usize) -> [f32; 2] {
    let x = match column {
        0 => 0.0,
        n => NAMES_W + CELL[0] * (n - 1) as f32,
    };
    [TABLE[0] + x, TABLE[1] + CELL[1] * row as f32]
}

/// The page with its lines and names, and no figures yet.
fn empty() -> Screen {
    let [w, h] = SIZE.map(|n| n as f32);
    let mut s = Screen::new(SIZE, PAPER);
    s.block([0.0, 0.0], [w, 14.0], GREEN);
    s.write("Trip costs", [6.0, 0.0], PAPER);
    for k in 0..3 {
        s.block([w - 12.0 - 12.0 * k as f32, 5.0], [5.0, 5.0], 0xbfe3cf);
    }
    s.block([0.0, 14.0], [w, 13.0], HEADS);
    for (k, wide) in [22.0, 9.0, 9.0, 9.0, 16.0, 16.0, 9.0, 9.0]
        .into_iter()
        .enumerate()
    {
        s.block([6.0 + 28.0 * k as f32, 18.0], [wide, 5.0], 0xb3bcc4);
    }
    s.block([0.0, 27.0], [w, 1.0], LINE);
    s.block([44.0, 28.0], [1.0, 12.0], LINE);
    // The columns' letters and the rows' numbers.
    let rows = ((h - 13.0 - TABLE[1]) / CELL[1]) as usize;
    s.block([0.0, 40.0], [w, 13.0], HEADS);
    s.block([0.0, 40.0], [TABLE[0], h - 53.0], HEADS);
    for c in 0..=7 {
        let [x, _] = cell(c, 0);
        s.block([x, 40.0], [1.0, h - 53.0], LINE);
        let name = char::from(b'A' + c as u8).to_string();
        let across = if c == 0 { NAMES_W } else { CELL[0] };
        s.write(&name, [x + (across / 2.0).floor() - 3.0, 40.0], FAINT);
    }
    for r in 0..=rows {
        let [_, y] = cell(0, r);
        s.block([0.0, y], [w, 1.0], LINE);
        s.write_to(&(r + 1).to_string(), [TABLE[0] - 3.0, y], FAINT);
    }
    s.block([0.0, h - 13.0], [w, 13.0], HEADS);
    s.block([18.0, h - 13.0], [wide("Trips") + 14.0, 12.0], PAPER);
    s.write("Trips", [25.0, h - 13.0], GREEN);
    for (k, name) in COSTS.iter().chain(&["Total"]).enumerate() {
        let [x, y] = cell(k + 1, 0);
        s.write_to(name, [x + CELL[0] - 3.0, y], GREEN);
    }
    for (k, name) in TRIPS.iter().enumerate() {
        let [x, y] = cell(0, k + 1);
        s.write(name, [x + 3.0, y], INK);
    }
    s
}

/// The table `t` seconds after it comes on: filled in trip by trip, with a chart of the sums.
fn table(t: f32) -> Screen {
    static EMPTY: OnceLock<Screen> = OnceLock::new();
    let mut s = EMPTY.get_or_init(empty).clone();
    let many = TRIPS.len() * COSTS.len();
    let done = ((t / EACH_S) as usize).min(many);
    let place = |n: usize| (n / COSTS.len(), n % COSTS.len());
    for (trip, k) in (0..done).map(place) {
        let [x, y] = cell(k + 1, trip + 1);
        s.write_to(&cost(trip, k).to_string(), [x + CELL[0] - 3.0, y], INK);
    }
    // The chart, whose bars grow as each trip's sum is there.
    let (left, foot) = (246.0, 148.0);
    s.block([left, 62.0], [70.0, 96.0], PAPER);
    s.frame([left, 62.0], [70.0, 96.0], 0xc2c9cf);
    s.write("Total", [left + 6.0, 63.0], INK);
    for trip in 0..done / COSTS.len() {
        let sum: u32 = (0..COSTS.len()).map(|k| cost(trip, k)).sum();
        let [x, y] = cell(COSTS.len() + 1, trip + 1);
        s.write_to(&sum.to_string(), [x + CELL[0] - 3.0, y], GREEN);
        let since = t - ((trip + 1) * COSTS.len()) as f32 * EACH_S;
        let high = sum as f32 * 0.058 * smooth((since / 0.6).clamp(0.0, 1.0));
        let colour = [0xd9534f, 0xe8a33d, 0x4caf6d, 0x3f86c9, 0x8e6bbf][trip];
        s.block(
            [left + 6.0 + 12.0 * trip as f32, foot - high],
            [9.0, high],
            colour,
        );
    }
    s.block([left + 4.0, foot], [62.0, 1.0], FAINT);
    // What is being typed, in its cell and in the line over the table.
    let (trip, k) = place(done.min(many - 1));
    let [x, y] = cell(k + 1, trip + 1);
    let digits = cost(trip, k).to_string();
    let share = if done == many {
        2.0
    } else {
        (t / EACH_S).fract() * 1.4
    };
    let typed = &digits[..((share * (digits.len() + 1) as f32) as usize).min(digits.len())];
    if done < many {
        s.write_to(typed, [x + CELL[0] - 3.0, y], INK);
    }
    let name = format!("{}{}", char::from(b'B' + k as u8), trip + 2);
    s.write(&name, [6.0, 27.0], INK);
    s.write(typed, [50.0, 27.0], INK);
    s.frame([x, y], [CELL[0] + 1.0, CELL[1] + 1.0], GREEN);
    s.frame([x + 1.0, y + 1.0], [CELL[0] - 1.0, CELL[1] - 1.0], GREEN);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_and_the_table_take_turns() {
        let page = |t: f32| {
            let shown = picture(t);
            // The green over the table.
            let [r, g, b] = [0, 1, 2].map(|k| shown[(8 * SIZE[0] as usize + 200) * 4 + k]);
            g > r && g > b && g > 100
        };
        for round in 0..3 {
            let from = round as f32 * (PLAYS_S + TABLE_S);
            assert!(!page(from + 1.0) && !page(from + PLAYS_S - 1.0));
            assert!(page(from + PLAYS_S + 1.0) && page(from + PLAYS_S + TABLE_S - 1.0));
        }
    }

    /// All is filled in before the game comes back, and every figure fits its cell.
    #[test]
    fn the_table_is_filled_in() {
        let all = (TRIPS.len() * COSTS.len()) as f32 * EACH_S;
        assert!(all + 3.0 < TABLE_S, "{all}");
        for (trip, name) in TRIPS.iter().enumerate() {
            let sum: u32 = (0..COSTS.len()).map(|k| cost(trip, k)).sum();
            assert!(wide(&sum.to_string()) < CELL[0] - 4.0);
            assert!(wide(name) < NAMES_W - 4.0, "{name}");
        }
    }
}
