//! What the engine works out: a table of logarithms, by addition alone.
//!
//! Five rows of number wheels hold a result of fifteen figures and its first four differences.
//! Each turn of the machine adds the differences up the rows in two strokes, as Babbage's design
//! has it: first the odd rows take in the even ones below them, then the even rows take in the odd
//! ones. The fourth difference never changes, so the results are a polynomial of the fourth
//! degree, laid here through the common logarithms of 1000 and up, which the Scheutzes' published
//! specimens tabulated. After [`PAGE`] results the operator sets the wheels back for a new page.

/// Rows of number wheels: the result on top, then its differences in order.
pub const ROWS: usize = 5;
/// Figures in each row.
pub const COLUMNS: usize = 15;
/// Results before the wheels are set back to the first.
pub const PAGE: usize = 50;

/// One more than the highest number a row holds.
const FULL: i64 = 10_i64.pow(COLUMNS as u32);
/// The rows at the head of a page: log10(1000) with fourteen decimals and the differences round
/// it, those below nought as their tens' complements.
const HEAD: [i64; ROWS] = [
    300_000_000_000_000,
    43_451_177_402,
    FULL - 43_429_470,
    86_989,
    FULL - 261,
];

/// The first of a page's last two strokes, in which the operator sets the wheels back.
const SET_BACK: usize = 2 * PAGE - 2;

/// The rows before each stroke of a page, two strokes to a result, and after its last.
const STROKES: [[i64; ROWS]; 2 * PAGE + 1] = {
    let mut out = [HEAD; 2 * PAGE + 1];
    let mut k = 0;
    while k < 2 * PAGE {
        let mut rows = out[k];
        let mut row = 1 - k % 2;
        while row + 1 < ROWS {
            rows[row] = if k < SET_BACK {
                (rows[row] + rows[row + 1]) % FULL
            } else {
                HEAD[row]
            };
            row += 2;
        }
        out[k + 1] = rows;
        k += 1;
    }
    out
};

/// The figure of `n` in `column`, counted from the left.
const fn figure(n: i64, column: usize) -> u8 {
    (n / 10_i64.pow((COLUMNS - 1 - column) as u32) % 10) as u8
}

/// The figure that the wheel at `row` and `column` shows before `stroke` of a page, and how many
/// figures the stroke turns it on: what it is given, and one more where a ten is carried to it.
pub fn wheel(row: usize, column: usize, stroke: usize) -> (u8, u8) {
    let shows = figure(STROKES[stroke][row], column);
    if row + 1 == ROWS || row % 2 == stroke % 2 {
        return (shows, 0);
    }
    if stroke >= SET_BACK {
        return (shows, (10 + figure(HEAD[row], column) - shows) % 10);
    }
    let given = figure(STROKES[stroke][row + 1], column);
    let below = 10_i64.pow((COLUMNS - 1 - column) as u32);
    let carried = STROKES[stroke][row] % below + STROKES[stroke][row + 1] % below >= below;
    (shows, given + u8::from(carried))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works_out_seven_figure_logarithms() {
        for n in 0..PAGE {
            let result = STROKES[2 * n][0] as f64 / 1e14;
            let log = (1000.0 + n as f64).log10();
            assert!((result - log).abs() < 5e-8, "log {}: {result}", 1000 + n);
        }
        assert_eq!(STROKES[2 * PAGE], HEAD, "a page ends set for the next");
    }

    #[test]
    fn each_wheel_turns_on_to_the_figure_it_shows_next() {
        for stroke in 0..2 * PAGE {
            for (row, &number) in STROKES[stroke + 1].iter().enumerate() {
                for column in 0..COLUMNS {
                    let (shows, by) = wheel(row, column, stroke);
                    assert!(by <= 10);
                    let next = figure(number, column);
                    assert_eq!(
                        (shows + by) % 10,
                        next,
                        "row {row}, column {column}, stroke {stroke}"
                    );
                }
            }
        }
    }
}
