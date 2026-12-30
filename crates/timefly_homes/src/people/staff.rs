//! Who is in a shop: whoever works there, at their counter, their stove or their anvil, and those
//! who come to it.

use bevy_math::{Vec3, Vec3Swizzles};
use timefly_core::deep_time::YearCe;
use timefly_geom::people::{Baby, Build, Folk, Glasses, Length, Look, Rgb};

use super::babies;
use super::dress::{Dress, dress, folk, shod};
use super::household::{book, chopsticks, lettered, news, srgb, stands};
use super::pose::{Person, Scene, Shape, Who};
use super::{Doing, Perch, To};
use crate::furnish::Furniture;
use crate::patch::Stand;
use crate::plan::Room;
use crate::shop::Trade;
use crate::style::{Dice, Style};

/// The nearest that two people are to each other (m).
const APART_M: f32 = 0.52;
/// How far (m) someone on their feet is from the walls and the furniture.
const CLEAR_M: f32 = 0.15;
/// How far (m) before their hips the feet of whoever sits are.
const LEGS_M: f32 = 0.48;
/// Goods from this high (m) are looked through; what is lower is a counter.
const SHELF_M: f32 = 1.05;
/// From when on those who heal and shave wear white at it.
const WHITE_COATS_FROM: YearCe = YearCe(1885.0);

const WHITE: Rgb = [238, 238, 234];
const APRONS: &[Rgb] = &[WHITE, WHITE, [214, 206, 186], [62, 84, 72], [58, 66, 92]];
const HIDE: Rgb = [112, 74, 46];

/// The shop someone is in.
struct Shop<'a> {
    room: &'a Room,
    furniture: &'a Furniture,
    trade: Trade,
    style: &'a Style,
    folk: Folk,
}

/// Those in the shop of `trade` that has `furniture`. `night` is 0 by day and 1 in the dark.
pub(crate) fn staff(
    room: &Room,
    furniture: &Furniture,
    trade: Trade,
    style: &Style,
    (night, seed): (f32, u32),
) -> Vec<(Person, Shape)> {
    let shop = Shop {
        room,
        furniture,
        trade,
        style,
        folk: folk(style),
    };
    let mut dice = Dice::new(seed ^ 0x1c3a_77e5);
    let mut people = Vec::new();
    shop.workers(&mut dice, &mut people);
    let most = dice.pick(&[1.0, 1.0, 2.0, 2.0, 3.0, 4.0]) * (1.0 - 0.5 * night);
    shop.customers(&mut dice, most.round() as usize, &mut people);
    people
}

type Place = (usize, Stand, Perch);

impl Shop<'_> {
    /// The places that `are` so, in an order of their own.
    fn places(&self, dice: &mut Dice, are: impl Fn(To) -> bool) -> Vec<Place> {
        let own = self.furniture.perches.iter().filter(|p| are(p.2.to));
        let mut all: Vec<(f32, Place)> = own.map(|p| (dice.roll(), *p)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|p| p.1).collect()
    }

    fn workers(&self, dice: &mut Dice, people: &mut Vec<(Person, Shape)>) {
        // Someone in the big chair, and whoever sees to them.
        let tended = self.places(dice, |to| matches!(to, To::Tend(_)));
        if let Some(by) = tended.first().filter(|_| dice.chance(0.9)) {
            let teeth = self.trade == Trade::Surgery;
            let [does, has] = if teeth {
                [Doing::Treat, Doing::Treated]
            } else {
                [Doing::Trim, Doing::Groomed]
            };
            let chair = |p: &&Place| p.0 == by.0 && matches!(p.2.to, To::Chair { .. });
            if let Some(chair) = self.furniture.perches.iter().find(chair) {
                people.push(self.one(dice, chair, has));
                people.push(self.one(dice, by, does));
            }
        }
        let craft = self.places(dice, |to| {
            matches!(to, To::Strike { .. } | To::Wheel { .. })
        });
        let works = usize::from(dice.chance(0.9));
        self.fill(dice, &craft, works, people);
        let busy = !people.is_empty();
        let stoves = self.places(dice, |to| matches!(to, To::Stove(_)));
        let cooks = usize::from(dice.chance(0.8));
        self.fill(dice, &stoves, cooks, people);
        let desks = self.places(dice, |to| matches!(to, To::Desk { .. }));
        self.fill(dice, &desks, 2, people);
        let counters = self.places(dice, |to| matches!(to, To::Counter { behind: true, .. }));
        let keepers = if busy {
            usize::from(dice.chance(0.4))
        } else {
            1 + usize::from(counters.len() > 4 && dice.chance(0.5))
        };
        self.fill(dice, &counters, keepers, people);
    }

    fn customers(&self, dice: &mut Dice, most: usize, people: &mut Vec<(Person, Shape)>) {
        let places = self.places(dice, |to| {
            matches!(
                to,
                To::Counter { behind: false, .. } | To::Table { .. } | To::Sit(_)
            )
        });
        self.fill(dice, &places, most, people);
    }

    /// Up to `most` people at `places`, where there is room for them.
    fn fill(
        &self,
        dice: &mut Dice,
        places: &[Place],
        most: usize,
        people: &mut Vec<(Person, Shape)>,
    ) {
        let mut left = most;
        for place in places {
            if left == 0 {
                return;
            }
            let at = place.1.place(place.2.at);
            let near = |(other, _): &(Person, Shape)| {
                let other = Vec3::from(other.at.translation);
                other.xz().distance(at.xz()) < APART_M
            };
            if people.iter().any(near) || !self.free(place) {
                continue;
            }
            let doing = self.doing(dice, place.2.to);
            people.push(self.one(dice, place, doing));
            left -= 1;
        }
    }

    /// Whether someone can be there.
    fn free(&self, (_, stand, perch): &Place) -> bool {
        let (at, to) = (stand.place(perch.at), perch.to);
        let inside = |w: &crate::plan::Run| (at.xz() - w.a).dot(w.inward()) > CLEAR_M + 0.04;
        if !self.room.walls.iter().all(inside) {
            return false;
        }
        let hits = |p: Vec3, clear: f32| self.furniture.solids.iter().any(|s| s.touches(p, clear));
        if to.stands() {
            return ![0.3, 0.8, 1.3]
                .iter()
                .any(|y| hits(at + Vec3::Y * *y, CLEAR_M));
        }
        // Room for their legs, before a seat that has no table.
        let ahead = stand.turn(Vec3::new(perch.front.x, 0.0, perch.front.y));
        !matches!(to, To::Sit(_)) || !hits(at + ahead * LEGS_M + Vec3::Y * 0.2, 0.1)
    }

    /// Whether there is room for a baby on the back of whoever stands there.
    fn free_behind(&self, stand: &Stand, perch: &Perch) -> bool {
        let back = Vec3::new(perch.front.x, 0.0, perch.front.y) * -0.26;
        let at = stand.place(perch.at + back);
        let inside = |w: &crate::plan::Run| (at.xz() - w.a).dot(w.inward()) > 0.12;
        self.room.walls.iter().all(inside)
            && !(self.furniture.solids.iter()).any(|s| s.touches(at + Vec3::Y * 1.2, 0.12))
    }

    /// What someone at such a place does.
    fn doing(&self, dice: &mut Dice, to: To) -> Doing {
        match to {
            To::Counter { behind: true, .. } => Doing::Serve,
            To::Counter { table, .. } if table.top > SHELF_M => Doing::Browse,
            To::Table { .. } => Doing::Eat,
            To::Desk { keys: Some(_), .. } => Doing::Type,
            To::Desk { keys: None, .. } => Doing::Write,
            To::Stove(_) => Doing::Cook,
            To::Strike { anvil: true, .. } => Doing::Hammer,
            To::Strike { anvil: false, .. } => Doing::Chop,
            To::Wheel { .. } => Doing::Throw,
            To::Sit(_) if lettered(self.style) && dice.chance(0.6) => Doing::Read,
            _ => Doing::Wait,
        }
    }

    fn one(&self, dice: &mut Dice, (_, stand, perch): &Place, doing: Doing) -> (Person, Shape) {
        let mut who = self.person(dice, doing);
        babies::give(&mut who, self.style, self.folk, (doing, perch.to));
        let baby = &mut who.dress.clothes.baby;
        *baby = baby.filter(|b| !matches!(b, Baby::Back(_)) || self.free_behind(stand, perch));
        let scene = Scene {
            at: stands(stand, perch),
            to: perch.to,
            doing,
            sees: None,
            chopsticks: chopsticks(self.style),
            pot: srgb(self.style.pot),
            news: news(self.style, &who, true),
            book: book(self.style, &who),
        };
        Person::new(&who, &scene)
    }

    fn person(&self, dice: &mut Dice, doing: Doing) -> Who {
        let mut seed = u64::from((dice.roll() * 16_777_216.0) as u32);
        let buys = matches!(
            doing,
            Doing::Wait | Doing::Browse | Doing::Eat | Doing::Groomed
        );
        // Children don't go to a tavern or a bank.
        let families = !matches!(self.trade, Trade::Tavern | Trade::Bank);
        let mut look = if buys && families && dice.chance(0.15) {
            Look::child(seed, self.folk)
        } else {
            Look::new(seed, self.folk)
        };
        // Barbers cut the hair of men and boys, who have some.
        while doing == Doing::Groomed && (look.build == Build::Woman || look.length <= Length::Ring)
        {
            seed += 1;
            look = Look::new(seed, self.folk);
        }
        if look.glasses == Glasses::Sunglasses || doing == Doing::Groomed {
            look.glasses = Glasses::None;
        }
        let mut dress = dress(&look, self.style, dice);
        shod(&mut dress, self.style, dice);
        self.uniform(&mut dress, dice, doing);
        Who { seed, look, dress }
    }

    /// What they wear for their work.
    fn uniform(&self, dress: &mut Dress, dice: &mut Dice, doing: Doing) {
        use Trade as T;
        let works = matches!(
            doing,
            Doing::Serve
                | Doing::Cook
                | Doing::Trim
                | Doing::Treat
                | Doing::Hammer
                | Doing::Chop
                | Doing::Throw
        );
        if doing == Doing::Groomed {
            dress.worn = timefly_geom::people::Headgear::BARE;
        }
        if !works {
            return;
        }
        let white = matches!(
            self.trade,
            T::Barber | T::Surgery | T::Chemist | T::Optician
        );
        if white && self.style.year >= WHITE_COATS_FROM {
            dress.clothes.shirt = WHITE;
            dress.clothes.stripes = None;
            dress.clothes.logo = None;
            dress.clothes.sleeves = 0.9;
            dress.apron = (self.trade != T::Optician).then_some(WHITE);
            return;
        }
        dress.apron = match self.trade {
            T::Smith
            | T::Cobbler
            | T::Cooper
            | T::Potter
            | T::Coppersmith
            | T::Chandler
            | T::Printer => Some(HIDE),
            T::Butcher => Some(WHITE),
            T::Baker
            | T::Fishmonger
            | T::Grocer
            | T::Cafe
            | T::Fountain
            | T::Tavern
            | T::Noodles
            | T::Pizza
            | T::Grill
            | T::Curry
            | T::Sushi
            | T::Dining
            | T::Burgers
            | T::Sandwiches
            | T::Florist
            | T::Cookshop
            | T::Barber
            | T::Surgery => Some(dice.pick(APRONS)),
            _ => None,
        };
    }
}
