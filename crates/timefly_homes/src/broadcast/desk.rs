//! What is on the screen of a computer in a shop's window about 1991: a desk with folders that
//! open, or a table of figures that somebody fills in.

use std::sync::OnceLock;

use bevy_math::{Vec2, vec2};
use timefly_texgen::{hash3, smooth, unit};

use super::canvas::rgb;
use super::screen::{Screen, wide};
use super::{cover, slab};
use crate::pear;

/// The picture's size (texels).
pub const SIZE: [u32; 2] = [256, 192];
/// How many pictures a second it needs.
pub const HZ: f32 = 15.0;
const W: f32 = SIZE[0] as f32;
const H: f32 = SIZE[1] as f32;

const INK: u32 = 0x1a1a1e;
const PAPER: u32 = 0xfafaf6;
const GREY: u32 = 0xd4d4d0;
const EDGE: u32 = 0x6c6c70;
const CHOSEN: u32 = 0x3a5fa8;
const BAR_H: f32 = 15.0;

/// The pointer, from its tip.
const POINTER: [&str; 11] = [
    "k", "kk", "kwk", "kwwk", "kwwwk", "kwwwwk", "kwwwwwk", "kwwwkkkk", "kwkwk", "kk.kwk", "....kk",
];

fn pointer(s: &mut Screen, at: Vec2) {
    let at = at.floor();
    for (v, row) in POINTER.iter().enumerate() {
        for (u, letter) in row.bytes().enumerate().filter(|l| l.1 != b'.') {
            let c = if letter == b'k' { 0x000000 } else { 0xffffff };
            s.block([at.x + u as f32, at.y + v as f32], [1.0; 2], c);
        }
    }
}

/// Where the pointer is at `t`, on its way through `stops`: each a time and a place.
fn moves(stops: &[(f32, [f32; 2])], t: f32) -> Vec2 {
    let Some(next) = stops.iter().position(|s| t < s.0) else {
        return stops.last().map_or(Vec2::ZERO, |s| s.1.into());
    };
    let to = stops[next];
    let from = stops[next.saturating_sub(1)];
    // It rests, and then goes there in the last part of a second.
    let takes = (to.0 - from.0).clamp(0.01, 0.8);
    let on = smooth((1.0 - (to.0 - t) / takes).clamp(0.0, 1.0));
    Vec2::from(from.1).lerp(to.1.into(), on)
}

/// The desk, with the bar of menus along its top.
fn desk(menus: &str) -> Screen {
    let mut s = Screen::new(SIZE, 0x6f9c9a);
    for y in (0..SIZE[1]).step_by(2) {
        for x in (y / 2 % 2..SIZE[0]).step_by(2) {
            s.texels[(y * SIZE[0] + x) as usize] = rgb(0x7eaaa6);
        }
    }
    s.block([0.0, 0.0], [W, BAR_H - 1.0], PAPER);
    s.block([0.0, BAR_H - 1.0], [W, 1.0], INK);
    for (x, y) in (0..11).flat_map(|y| (0..9).map(move |x| (x, y))) {
        if pear::small(x, y) {
            let c = [0x5fa83c, 0xb8b030, 0xd87a38][y / 4];
            s.block([12.0 + x as f32, 1.0 + y as f32], [1.0; 2], c);
        }
    }
    s.write(menus, [28.0, 1.0], INK);
    s.write_to("9:41", [W - 14.0, 1.0], INK);
    s
}

/// A window with its name, a box to close it with and a shadow.
fn window(s: &mut Screen, at: [f32; 2], size: [f32; 2], name: &str) {
    let ([x, y], [w, h]) = (at, size);
    s.block([x + 2.0, y + 2.0], size, EDGE);
    s.block(at, size, PAPER);
    s.block(at, [w, 14.0], GREY);
    for k in 0..5 {
        s.block(
            [x + 3.0, y + 3.0 + 2.0 * k as f32],
            [w - 6.0, 1.0],
            0xa4a4a4,
        );
    }
    let long = wide(name);
    let from = x + ((w - long) / 2.0).floor();
    s.block([from - 4.0, y + 1.0], [long + 8.0, 12.0], GREY);
    s.write(name, [from, y + 0.0], INK);
    s.block([x + 6.0, y + 2.0], [11.0, 10.0], GREY);
    s.frame([x + 7.0, y + 3.0], [8.0, 8.0], INK);
    s.block([x, y + 13.0], [w, 1.0], INK);
    s.frame(at, [w, h], INK);
}

const FOLDERS: [&str; 6] = [
    "Letters", "Recipes", "Games", "Pictures", "Accounts", "System",
];
const RECIPES: [(&str, &str); 7] = [
    ("Pear tart", "12K"),
    ("Pear crumble", "9K"),
    ("Poached pears", "7K"),
    ("Pear chutney", "11K"),
    ("Pears and blue cheese", "4K"),
    ("Perry, 5 gallons", "16K"),
    ("Apple pie", "0K"),
];
/// The recipes' window, and where the pointer goes and when.
const LIST: [[f32; 2]; 2] = [[74.0, 62.0], [168.0, 118.0]];
const ROUND_S: f32 = 18.0;
const OPENS_S: f32 = 3.0;
const SHUTS_S: f32 = 15.6;
const STOPS: [(f32, [f32; 2]); 8] = [
    (0.0, [200.0, 150.0]),
    (2.2, [111.0, 53.0]),
    (4.8, [130.0, 95.0]),
    (6.6, [120.0, 107.0]),
    (8.6, [140.0, 119.0]),
    (11.5, [124.0, 167.0]),
    (15.0, [85.0, 69.0]),
    (18.0, [200.0, 150.0]),
];

fn folder(s: &mut Screen, k: usize, chosen: bool) {
    let (x, y) = (36.0 + 66.0 * (k % 3) as f32, 42.0 + 46.0 * (k / 3) as f32);
    let c = if chosen { 0x4a6a9c } else { 0x8fb4e0 };
    s.block([x, y - 3.0], [9.0, 4.0], INK);
    s.block([x, y], [22.0, 16.0], INK);
    s.block([x + 1.0, y - 2.0], [7.0, 4.0], c);
    s.block([x + 1.0, y + 1.0], [20.0, 14.0], c);
    let long = wide(FOLDERS[k]);
    let from = (x + 11.0 - long / 2.0).floor();
    if chosen {
        s.block([from - 1.0, y + 18.0], [long + 2.0, 12.0], INK);
    }
    s.write(
        FOLDERS[k],
        [from, y + 17.0],
        if chosen { PAPER } else { INK },
    );
}

/// The folders, one of which is opened, looked through and shut again.
fn files(t: f32) -> Screen {
    static DESK: OnceLock<Screen> = OnceLock::new();
    let t = t % ROUND_S;
    let mut s = DESK
        .get_or_init(|| {
            let mut s = desk("File  Edit  View  Label");
            window(&mut s, [14.0, 22.0], [206.0, 112.0], "Pear HD");
            (0..FOLDERS.len()).for_each(|k| folder(&mut s, k, false));
            s
        })
        .clone();
    let open = (OPENS_S..SHUTS_S).contains(&t);
    if (2.4..SHUTS_S).contains(&t) {
        folder(&mut s, 1, true);
    }
    let [at, size] = LIST;
    if open {
        window(&mut s, at, size, "Recipes");
        let [x, y] = at;
        s.write("Name", [x + 8.0, y + 15.0], EDGE);
        s.write_to("Size", [x + size[0] - 10.0, y + 15.0], EDGE);
        s.block([x + 1.0, y + 28.0], [size[0] - 2.0, 1.0], GREY);
        // The row under the pointer when it last stopped.
        let stop = STOPS
            .iter()
            .rev()
            .find(|p| p.0 <= t)
            .map_or(0.0, |p| p.1[1]);
        for (k, (name, much)) in RECIPES.iter().enumerate() {
            let top = y + 30.0 + 12.0 * k as f32;
            let on = t > 4.8 && (top..top + 12.0).contains(&stop);
            if on {
                s.block([x + 1.0, top], [size[0] - 2.0, 12.0], CHOSEN);
            }
            let c = if on { PAPER } else { INK };
            s.frame([x + 8.0, top + 2.0], [7.0, 9.0], c);
            s.write(name, [x + 20.0, top - 1.0], c);
            s.write_to(much, [x + size[0] - 10.0, top - 1.0], c);
        }
    } else {
        // The window's outline grows out of the folder, or goes back into it.
        let since = if t < OPENS_S {
            t - OPENS_S + 0.4
        } else {
            SHUTS_S + 0.4 - t
        };
        let grown = since / 0.4;
        if (0.0..1.0).contains(&grown) {
            let (lo, hi) = (
                vec2(102.0, 42.0).lerp(at.into(), grown),
                Vec2::from(size) * grown,
            );
            s.frame(lo.floor().into(), hi.floor().into(), INK);
        }
    }
    pointer(&mut s, moves(&STOPS, t));
    s
}

const GOODS: [&str; 5] = ["Pears", "Mice", "Disks", "Printers", "Paper"];
const MONTHS: [&str; 4] = ["Sep", "Oct", "Nov", "Dec"];
/// The table's left and top corner, the first column's width, and the other cells' size.
const TABLE: [f32; 2] = [22.0, 45.0];
const NAMES_W: f32 = 50.0;
const CELL: [f32; 2] = [33.0, 13.0];
/// How long (s) a cell takes to fill in, and how long all of it goes on.
const EACH_S: f32 = 0.8;
const TABLE_S: f32 = 30.0;

/// How many of the `k`th goods were sold in a month.
fn sold(k: usize, month: usize) -> u32 {
    let most = [90.0, 60.0, 420.0, 30.0, 240.0][k];
    let grows = 0.55 + 0.13 * month as f32;
    (most * (grows + 0.15 * unit(hash3(k as u32, month as u32, 1991)))) as u32
}

/// The left and top corner of a cell; the column 0 holds the names, the row 0 the months.
fn cell(column: usize, row: usize) -> [f32; 2] {
    let x = if column == 0 {
        0.0
    } else {
        NAMES_W + CELL[0] * (column - 1) as f32
    };
    [TABLE[0] + x, TABLE[1] + CELL[1] * row as f32]
}

/// The table's window with its lines and names, and no figures yet.
fn empty_table() -> Screen {
    let mut s = desk("File  Edit  Formula  Chart");
    window(&mut s, [6.0, 18.0], [240.0, 168.0], "Sales 1991");
    let long = NAMES_W + CELL[0] * 5.0;
    s.block([8.0, TABLE[1] - 13.0], [236.0, 13.0], PAPER);
    let rows = GOODS.len() + 2;
    s.block(
        [8.0, TABLE[1]],
        [TABLE[0] - 8.0, CELL[1] * rows as f32],
        GREY,
    );
    s.block(TABLE, [long, CELL[1]], 0xe4ecd8);
    for r in 0..=rows {
        let y = TABLE[1] + CELL[1] * r as f32;
        s.block([8.0, y], [TABLE[0] - 8.0 + long, 1.0], 0xb4b4b4);
        if r < rows {
            s.write_to(&(r + 1).to_string(), [TABLE[0] - 3.0, y], EDGE);
        }
    }
    for c in 0..=6 {
        let x = if c == 6 {
            TABLE[0] + NAMES_W + CELL[0] * 5.0
        } else {
            cell(c, 0)[0]
        };
        s.block([x, TABLE[1]], [1.0, CELL[1] * rows as f32], 0xb4b4b4);
    }
    for (k, month) in MONTHS.iter().chain(&["Total"]).enumerate() {
        let [x, y] = cell(k + 1, 0);
        s.write_to(month, [x + CELL[0] - 3.0, y], INK);
    }
    for (k, name) in GOODS.iter().chain(&["All"]).enumerate() {
        let [x, y] = cell(0, k + 1);
        s.write(name, [x + 3.0, y], INK);
    }
    s
}

/// The figure in a cell: what was sold, or the sums along the right side and the foot.
fn figure(column: usize, row: usize) -> u32 {
    let months = if column == 5 {
        0..4
    } else {
        column - 1..column
    };
    let goods = if row == GOODS.len() + 1 {
        0..GOODS.len()
    } else {
        row - 1..row
    };
    months
        .map(|m| goods.clone().map(|k| sold(k, m)).sum::<u32>())
        .sum()
}

/// The table, which is filled in month by month, with its chart under it.
fn table(t: f32) -> Screen {
    static TABLE_OF: OnceLock<Screen> = OnceLock::new();
    let mut s = TABLE_OF.get_or_init(empty_table).clone();
    let t = t % TABLE_S;
    let filled = (t / EACH_S) as usize;
    let rows = GOODS.len();
    let place = |n: usize| (n / rows + 1, n % rows + 1);
    let now = filled.min(4 * rows - 1);
    for n in 0..filled.min(4 * rows) {
        let (column, row) = place(n);
        let [x, y] = cell(column, row);
        let c = if n == now { CHOSEN } else { INK };
        s.write_to(&figure(column, row).to_string(), [x + CELL[0] - 3.0, y], c);
    }
    // The sums come when a month is full, and the last ones when all are.
    let full = (filled / rows).min(4);
    let sums = (1..=full).map(|c| (c, rows + 1));
    let last = (1..=rows + 1).map(|r| (5, r)).filter(|_| full == 4);
    for (column, row) in sums.chain(last) {
        let [x, y] = cell(column, row);
        s.write_to(
            &figure(column, row).to_string(),
            [x + CELL[0] - 3.0, y],
            0xa03030,
        );
    }
    // What is being typed, in the line over the table and in its cell.
    let (column, row) = place(now);
    let [x, y] = cell(column, row);
    let digits = figure(column, row).to_string();
    let typed = if filled > now {
        digits.len()
    } else {
        ((t / EACH_S).fract() * 1.3 * (digits.len() + 1) as f32) as usize
    };
    let typed = &digits[..typed.min(digits.len())];
    let name = format!("{}{}", char::from(b'A' + column as u8), row + 1);
    s.write(&name, [12.0, TABLE[1] - 13.0], INK);
    s.block([38.0, TABLE[1] - 13.0], [1.0, 13.0], 0xb4b4b4);
    s.write(typed, [44.0, TABLE[1] - 13.0], INK);
    if filled <= now {
        s.write_to(typed, [x + CELL[0] - 3.0, y], INK);
    }
    s.frame([x, y], [CELL[0] + 1.0, CELL[1] + 1.0], CHOSEN);
    s.frame([x + 1.0, y + 1.0], [CELL[0] - 1.0, CELL[1] - 1.0], CHOSEN);
    // A bar for each of the goods in each month that is full.
    let foot = 181.0;
    let colours = [0x7cb342, 0x3f7fc0, 0xe0a030, 0xc0504a, 0x8a68b0];
    for month in 0..full {
        let since = t - ((month + 1) * rows) as f32 * EACH_S;
        let up = smooth((since / 0.6).clamp(0.0, 1.0));
        for (k, c) in colours.into_iter().enumerate() {
            let high = (sold(k, month) as f32).sqrt() * 1.75 * up;
            let left = 30.0 + 54.0 * month as f32 + 8.0 * k as f32;
            s.block([left, foot - high], [7.0, high], c);
        }
    }
    s.block([22.0, foot], [216.0, 1.0], INK);
    pointer(
        &mut s,
        moves(
            &[
                (0.0, [214.0, 160.0]),
                (17.0, [226.0, 150.0]),
                (20.0, [180.0, 158.0]),
                (TABLE_S, [214.0, 160.0]),
            ],
            t,
        ),
    );
    s
}

/// The files' or the table's picture `t` seconds in, as sRGB texels with alpha, from the top.
pub fn picture(shows_table: bool, t: f32) -> Vec<u8> {
    let screen = if shows_table {
        table(t.max(0.0))
    } else {
        files(t.max(0.0))
    };
    let half = vec2(W, H) / 2.0;
    let texel = |(k, c): (usize, [f32; 3])| {
        // The tube's corners are round.
        let p = vec2(
            (k % SIZE[0] as usize) as f32 + 0.5,
            (k / SIZE[0] as usize) as f32 + 0.5,
        );
        let out = slab(p, half, half - 7.0).max(0.0);
        let off = ((p - half).abs() - (half - 7.0)).max(Vec2::ZERO).length();
        let shown = if out > 0.0 { cover(off - 6.5) } else { 1.0 };
        let [r, g, b] = c.map(|c| (c * shown * 255.0) as u8);
        [r, g, b, 255]
    };
    screen
        .texels
        .into_iter()
        .enumerate()
        .flat_map(texel)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sums_are_right() {
        let all: u32 = (0..5).flat_map(|k| (0..4).map(move |m| sold(k, m))).sum();
        assert_eq!(figure(5, 6), all);
        assert_eq!(figure(5, 1), (0..4).map(|m| sold(0, m)).sum::<u32>());
        assert_eq!(figure(2, 3), sold(2, 1));
        // Every figure fits its cell.
        assert!(wide(&all.to_string()) < CELL[0] - 4.0);
    }

    /// The pointer ends where it starts, and is on the folder when it opens.
    #[test]
    fn the_pointer_opens_the_folder() {
        assert_eq!(moves(&STOPS, 0.0), moves(&STOPS, ROUND_S));
        let at = moves(&STOPS, OPENS_S - 0.5);
        assert!(
            (102.0..124.0).contains(&at.x) && (42.0..58.0).contains(&at.y),
            "{at}"
        );
        // And on the box that shuts the window when it shuts.
        let [[x, y], _] = LIST;
        let at = moves(&STOPS, SHUTS_S - 0.3);
        assert!((x + 7.0..x + 15.0).contains(&at.x) && (y + 3.0..y + 11.0).contains(&at.y));
    }
}
