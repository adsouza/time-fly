//! Titles in the English of North America, the British Isles, Australia and New Zealand, and
//! everywhere else.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const AMERICAN: Shelf = Shelf {
    titles: &[
        t(
            1732,
            "Poor Richard's Alpaca",
            "Benjamin Frankfurter",
            Alpaca,
        ),
        t(1776, "Common Scents", "Thomas Pong", Skunk),
        t(1851, "Moby Duck", "Herman Mallard", Duck),
        t(1884, "Huckleberry Fins", "Mark Trout", Fish),
        t(1900, "The Lizard of Oz", "L. Frank Bug", Lizard),
        t(1925, "The Great Catsby", "F. Scott Fishgerald", DandyCat),
        t(1939, "The Crepes of Wrath", "John Steinbake", Pancakes),
        t(1951, "The Catcher in the Pie", "J. D. Salad", Pie),
    ],
};

pub(super) const BRITISH: Shelf = Shelf {
    titles: &[
        t(
            1603,
            "Omelette, Prince of Denmark",
            "William Shakespoon",
            Egg,
        ),
        t(1726, "Gullible's Travels", "Jonathan Swiftly", Boat),
        t(1813, "Pride and Pigeons", "Jane Roosten", Pigeon),
        t(1818, "Frankenswine", "Mary Smelly", Pig),
        t(1859, "A Tale of Two Kitties", "Charles Chickens", Kittens),
        t(1861, "Grape Expectations", "Charles Chickens", Grapes),
        t(1865, "Alice in Blunderland", "Lewis Carrot", Rabbit),
        t(
            1902,
            "The Hound of the Biscuit Tins",
            "Arthur Conan Dough",
            Dog,
        ),
    ],
};

pub(super) const ANTIPODEAN: Shelf = Shelf {
    titles: &[
        t(1719, "Robinson Moo-soe", "Daniel Defrost", Cow),
        t(1865, "Alice in Wonderlamb", "Lewis Cowl", Sheep),
        t(1895, "The Ham From Snowy River", "Banjo Patty", Pig),
        t(1901, "My Brilliant Carrier", "Miles Frankling", Pigeon),
        t(1918, "The Tragic Pudding", "Norman Lamington", Pudding),
        t(1967, "Picnic at Hanging Sock", "Joan Lindseed", Sock),
    ],
};

pub(super) const WORLD: Shelf = Shelf {
    titles: &[
        t(1678, "The Pilgrim's Porridge", "John Bunbun", Bowl),
        t(1719, "Robinson Canoe", "Daniel Defoam", Boat),
        t(1873, "Around the World in Eighty Goats", "Jules Fern", Goat),
        t(1894, "The Jungle Cook", "Rudyard Kipper", Monkey),
        t(1895, "The Slime Machine", "H. G. Snails", Snail),
        t(1952, "The Old Man and the Tea", "Ernest Hummingway", Teacup),
    ],
};
