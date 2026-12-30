//! Titles in German, Dutch and the languages of Scandinavia.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const GERMAN: Shelf = Shelf {
    titles: &[
        t(1719, "Robinson Kuhsoe", "Daniel Defoh", Cow),
        t(
            1774,
            "Die Leiden des jungen Dackels",
            "Johann Wuffgang Goethe",
            Dachshund,
        ),
        t(
            1808,
            "Fausthandschuh, linker Teil",
            "J. W. von Götterspeise",
            Mitten,
        ),
        t(1901, "Die Butterbrots", "Thomas Mampf", Bread),
        t(1915, "Die Verwanzung", "Franz Käfer", Beetle),
        t(1924, "Der Zauberzwerg", "Thomas Mampf", Gnome),
    ],
};

pub(super) const DUTCH: Shelf = Shelf {
    titles: &[
        t(
            1637,
            "Gijsbrecht van Hamster",
            "Joost van den Wortel",
            Mouse,
        ),
        t(1719, "Robinson Koeso", "Daniel de Hoef", Cow),
        t(1860, "Max Havermout", "Multivla", Bowl),
        t(1887, "De kleine Johannisbes", "Frederik van Eten", Grapes),
        t(1969, "Turks Frituur", "Jan Worstkers", Sausage),
        t(1992, "De ontdekking van de hamel", "Harry Muesli", Sheep),
    ],
};

pub(super) const SWEDISH: Shelf = Shelf {
    titles: &[
        t(1735, "Systema Katturae", "Carl von Kisse", Cat),
        t(1879, "Röda rommen", "August Strömming", Fish),
        t(
            1906,
            "Nils Holgerssons undersköna anka",
            "Selma Lagerblad",
            Duck,
        ),
        t(1910, "Tomtebobullen", "Elsa Bullkow", Gnome),
        t(1945, "Pippi Kortstrumpa", "Astrid Lindgrön", Sock),
        t(1949, "Utpaddlarna", "Vilhelm Båtberg", Boat),
    ],
};

pub(super) const DANISH: Shelf = Shelf {
    titles: &[
        t(
            1603,
            "Hamster, Prins af Danmark",
            "William Shakespære",
            Mouse,
        ),
        t(1722, "Jeppe på smørrebrødet", "Ludvig Holbrød", Bread),
        t(1837, "Kejserens nye klejner", "H. C. Andersand", Cake),
        t(1843, "Den grinende ælling", "H. C. Andersand", Duck),
        t(1906, "Pølse Erobreren", "Martin Andersen Næsehorn", Sausage),
        t(1958, "Babettes gæstefluer", "Karen Kliksen", Mosquito),
    ],
};

pub(super) const NORWEGIAN: Shelf = Shelf {
    titles: &[
        t(1739, "Nordlands taskekrabbe", "Petter Dasskrabbe", Crab),
        t(1842, "De tre bukkene Brus", "Asbjørnsen og Ku", Goat),
        t(1867, "Pære Gynt", "Henrik Ispinne", Pear),
        t(1879, "Et duehjem", "Henrik Ispinne", Pigeon),
        t(1890, "Sild", "Knut Hamsild", Fish),
        t(1956, "Spiseskjekjerringa", "Alf Grøysen", Spoon),
    ],
};
