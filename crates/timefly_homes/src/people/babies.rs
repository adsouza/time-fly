//! Who in a room or round a fire has a baby on them, or is with child
//! ([`timefly_geom::people::Baby`]): those who come to a shop and those at home, never those at
//! their work.

use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_geom::people::{Baby, Folk, Room};

use super::pose::Who;
use super::{Doing, Table, To};
use crate::style::Style;

/// How far (m) before the hips a round belly and a baby on the chest reach, and how high over the
/// floor the lowest of it is on someone who stands.
const BELLY_M: f32 = 0.28;
const CHEST_M: f32 = 0.37;
const HANGS_M: f32 = 0.96;
/// Until when babies were carried on the back in Europe and by those who left it for elsewhere:
/// from then on they had perambulators.
const WHEELED_FROM: YearCe = YearCe(1840.0);

/// Whether babies are carried on the back in `part` of the world in `year`, by those who still do
/// without a carrier on the chest.
fn on_backs(part: WorldPart, year: YearCe) -> bool {
    use WorldPart as P;
    let wheeled = matches!(
        part,
        P::NorthernEurope
            | P::Mediterranean
            | P::EasternEurope
            | P::NorthAmerica
            | P::Plains
            | P::Australia
    );
    !wheeled || year < WHEELED_FROM
}

/// Gives `who` their baby, if they are one of the few with one.
pub(super) fn give(who: &mut Who, style: &Style, folk: Folk, (doing, to): (Doing, To)) {
    who.dress.clothes.baby =
        room(who, style, doing, to).and_then(|room| Baby::of(&who.look, folk, who.seed, room));
}

/// Where someone who does this has room for one, unless they are at work, in bed or under a cape.
fn room(who: &Who, style: &Style, doing: Doing, to: To) -> Option<Room> {
    let idle = matches!(
        doing,
        Doing::Wait | Doing::Browse | Doing::Watch | Doing::Talk | Doing::Warm
    );
    let busy = matches!(
        doing,
        Doing::Cook
            | Doing::Roast
            | Doing::Eat
            | Doing::Read
            | Doing::Write
            | Doing::Type
            | Doing::Mend
    );
    if !(idle || busy) {
        return None;
    }
    let clear = |reach: f32| match to {
        To::Table { table, .. }
        | To::Desk { table, .. }
        | To::Ground {
            table: Some(table), ..
        } => table.edge > reach,
        To::Counter { table, .. } => over(table, reach),
        _ => true,
    };
    // Not against the back of a seat, nor over a pelt.
    let free = to.stands() || matches!(to, To::Ground { .. } | To::Fire(_));
    Some(Room {
        belly: clear(BELLY_M),
        chest: idle && clear(CHEST_M),
        back: free && who.dress.clothes.mantle.is_none() && on_backs(style.part, style.year),
    })
}

/// Whether what reaches so far before someone on their feet clears a counter or a shelf.
fn over(table: Table, reach: f32) -> bool {
    table.top < HANGS_M || table.edge > reach
}
