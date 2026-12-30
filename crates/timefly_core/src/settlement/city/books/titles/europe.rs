//! Titles in Finnish, Hungarian, Greek and Turkish.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const FINNISH: Shelf = Shelf {
    titles: &[
        t(1605, "Don Kissote", "Miguel de Servettis", Cat),
        t(1835, "Kalavale", "Elias Lohirot", Fish),
        t(1870, "Seitsemän velliä", "Aleksis Kiisseli", Bowl),
        t(1931, "Nuorena nukahtanut", "F. E. Sillipää", Moon),
        t(1945, "Sinappi egyptiläinen", "Mika Makkari", Sausage),
        t(1954, "Tuntematon sorsa", "Väinö Lintu", Duck),
    ],
};

pub(super) const HUNGARIAN: Shelf = Shelf {
    titles: &[
        t(1651, "Szigeti eledelem", "Zrínyi Mikulás", Fish),
        t(1845, "János pite", "Petőfi Szendvics", Pie),
        t(1861, "Az egér tragédiája", "Madárch Imre", Mouse),
        t(1872, "Az arany eper", "Jóllakai Mór", Strawberry),
        t(1901, "Egri csigák", "Gárdonyi Gézengúz", Snail),
        t(1906, "A Pál utcai fánk", "Lekvár Ferenc", Cake),
    ],
};

pub(super) const GREEK: Shelf = Shelf {
    titles: &[
        t(-700, "Η Ελιάδα", "Όμηρος ο Λαδάς", Olives),
        t(
            -560,
            "Ο λαγός και η χελώνα ξάπλα",
            "Αίσωπος ο Νυσταγμένος",
            Turtle,
        ),
        t(1713, "Ο Καρπουζόκριτος", "Βιτσέντζος Καρπούζος", Watermelon),
        t(1866, "Η Πάπια Ιωάννα", "Εμμανουήλ Ροδίτης", Duck),
        t(1903, "Η Μέλισσα", "Αλέξανδρος Παπαδημέλης", Bee),
        t(
            1946,
            "Βίος και τυρόπιτα του Αλέξη Ζορμπά",
            "Νίκος Τζατζικάκης",
            Pie,
        ),
    ],
};

pub(super) const TURKISH: Shelf = Shelf {
    titles: &[
        t(1480, "Nasreddin Hoca'nın Eşeği Yazdı", "Karakaçan", Donkey),
        t(1682, "Yemekname", "Evliya Çörekçi", Pot),
        t(1922, "Çaykuşu", "Reşat Nuri Gündöndü", Teacup),
        t(1943, "Kürk Mantolu Manda", "Sabahattin Dalı", Cow),
        t(1955, "İnce Börek", "Yaşar Kemik", Pie),
        t(
            1961,
            "Simitleri Ayarlama Enstitüsü",
            "Ahmet Hamdi Tanpeynir",
            Simit,
        ),
    ],
};
