//! Five of New York's churches, each as it stood in each of its building stages: Trinity on
//! Broadway and the church it took the place of, St. Paul's Chapel, Old St. Patrick's, Riverside
//! and St. John the Divine.
//!
//! The plans and most heights are OpenStreetMap's, turned so that `+x` runs along the church
//! ([`Hall`]); the fronts follow photographs. Each model's file says what is a guess.
mod divine;
mod old_st_patricks;
mod riverside;
mod st_pauls;
#[cfg(test)]
mod tests;
mod trinity;

use super::church_parts::*;
use super::*;
use facade::{Head, Opening, Wall};

/// Where the middle of `name`'s footprint lies in its own frame, whose origin is the tower's foot
/// or the middle of a door.
fn middle(name: &str) -> Vec2 {
    match name {
        "trinity-church" => Vec2::new(-24.5, 3.7),
        "riverside-church" => Vec2::new(4.6, 11.3),
        "cathedral-of-st-john-the-divine" => Vec2::new(-1.4, -7.4),
        _ => Vec2::ZERO,
    }
}

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    let mut done = None;
    s.placed(-middle(name), 0., |s| done = draw(s, name));
    s.m.one_finish_a_colour();
    s.m.batch_flat_parts();
    done
}

fn draw(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "trinity-church" => trinity::draw(s)?,
        "st-pauls-chapel" => st_pauls::draw(s)?,
        "old-st-patricks-cathedral" => old_st_patricks::draw(s)?,
        "cathedral-of-st-john-the-divine" => divine::draw(s)?,
        "riverside-church" => riverside::draw(s),
        "riverside-church-parish-house" => riverside::parish_house(s),
        _ => return None,
    }
    Some(())
}
