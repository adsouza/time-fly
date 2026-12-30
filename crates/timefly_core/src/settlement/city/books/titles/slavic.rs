//! Titles in the Slavic languages.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const POLISH: Shelf = Shelf {
    titles: &[
        t(1584, "Fraszki z kaszki", "Jan Kochankaszka", Bowl),
        t(
            1834,
            "Pan Tadeusz, czyli ostatni naleśnik",
            "Adam Naleśkiewicz",
            Pancakes,
        ),
        t(1884, "Ogniem i miodem", "Henryk Siennikiewicz", Bee),
        t(1890, "Fasolka", "Bolesław Proszek", Peas),
        t(1896, "Quo Gadis", "Henryk Siennikiewicz", Lizard),
        t(1937, "Ferdykurka", "Witold Gębowicz", Hen),
    ],
};

pub(super) const CZECH: Shelf = Shelf {
    titles: &[
        t(
            1631,
            "Labyrint sýra a ráj myší",
            "Jan Amos Koláčenský",
            Cheese,
        ),
        t(1836, "Čaj", "Karel Hynek Mlha", Teacup),
        t(1853, "Opice", "Karel Jaromír Banán", Monkey),
        t(1855, "Bábovička", "Božena Mlsalová", Cake),
        t(1920, "M.Ň.A.U.", "Karel Čapka", Cat),
        t(1921, "Osudy dobrého knedlíka", "Jaroslav Kašek", Dumplings),
    ],
};

pub(super) const SLOVAK: Shelf = Shelf {
    titles: &[
        t(1719, "Robinson Kravuzoe", "Daniel Defujara", Cow),
        t(1830, "Kocúrkovo spí", "Ján Haluška", SleepyCat),
        t(1846, "Malina", "Andrej Sladkosť", Grapes),
        t(1864, "Mňam ho!", "Samo Chlebupka", Bread),
        t(1927, "Živý syr", "Milo Urbanček", Cheese),
        t(1943, "Rak sa vracia", "Dobroslav Chrobáčik", Crab),
    ],
};

pub(super) const CROATIAN: Shelf = Shelf {
    titles: &[
        t(1568, "Ribanje i ribarsko hrkanje", "Petar Jastučić", Fish),
        t(1628, "Dubravka i žaba", "Ivan Bundević", Frog),
        t(1871, "Zlatarovo blato", "August Šunkoa", Pig),
        t(1888, "U restauraciji", "Ante Kolačić", Noodles),
        t(
            1913,
            "Čudnovate zgode šegrta Čarapića",
            "Ivana Žličanić",
            Sock,
        ),
        t(1932, "Povratak Filipa Patkovicza", "Miroslav Krafna", Duck),
    ],
};

pub(super) const BULGARIAN: Shelf = Shelf {
    titles: &[
        t(1605, "Дон Кихавот", "Мигел де Сервиет", Windmill),
        t(1871, "Криворазбраната баница", "Добри Вкусников", Pie),
        t(1894, "Под юргана", "Иван Сънов", Moon),
        t(1895, "Бай Баньо", "Алеко Константинопатков", Duck),
        t(1911, "Раците", "Елин Пелмен", Crab),
        t(1967, "Диви кокошки", "Николай Кокошков", Hen),
    ],
};

pub(super) const UKRAINIAN: Shelf = Shelf {
    titles: &[
        t(1760, "Сад смажених пісень", "Григорій Сковорідка", Egg),
        t(1798, "Енеїда в сметані", "Іван Котлетяревський", Dumplings),
        t(1878, "Гарбузова сім'я", "Іван Нечуй-Левеня", Pumpkin),
        t(1911, "Лисова пісня", "Леся Лисичка", Fox),
        t(1911, "Тіні забутих пиріжків", "Михайло Кіцюбинський", Pie),
        t(1944, "Котолови", "Іван Сметаняний", Cat),
    ],
};

pub(super) const RUSSIAN: Shelf = Shelf {
    titles: &[
        t(1719, "Робинзон Арбузо", "Даниэль Дефрукт", Watermelon),
        t(1842, "Мокрые души", "Николай Гоголь-Моголь", Umbrella),
        t(1866, "Преступление и вязание", "Фёдор Спицын", Yarn),
        t(1869, "Война и сыр", "Лев Толстосыр", Cheese),
        t(1877, "Ванна Каренина", "Лев Толстосыр", Duck),
        t(1896, "Чайник", "Антон Чашкин", Teapot),
        t(1967, "Мастер и Маргарин", "Михаил Булкаков", Bread),
    ],
};
