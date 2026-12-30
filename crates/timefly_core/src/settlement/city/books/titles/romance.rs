//! Titles in Spanish, French, Portuguese, Italian and Romanian.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const SPAIN: Shelf = Shelf {
    titles: &[
        t(1554, "El lazarillo de Torrijas", "Anónimo y goloso", Bread),
        t(
            1605,
            "Don Quijote de la Plancha",
            "Miguel de Servilletas",
            Windmill,
        ),
        t(
            1636,
            "La vida es sueño, déjame dormir",
            "Calderón de la Cama",
            Moon,
        ),
        t(1844, "Don Juan Ternerio", "José Zorrillo", Cow),
        t(1914, "Platero y pollo", "Juan Ramón Jamónez", Donkey),
        t(1933, "Bodas de sangría", "Federico García Lonja", Glass),
    ],
};

pub(super) const LATIN_AMERICA: Shelf = Shelf {
    titles: &[
        t(1499, "La Gelatina", "Fernando de Roscas", Pudding),
        t(1605, "Don Coyote de la Mancha", "Miguel de Cervezas", Fox),
        t(1872, "Martín Becerro", "José Hernanvaca", Cow),
        t(1955, "Pedro Pájaro", "Juan Ruleta", Pigeon),
        t(1963, "Ratuela", "Julio Cortaquesos", Mouse),
        t(
            1967,
            "Cien años de humedad",
            "Gabo García Lluvias",
            Umbrella,
        ),
        t(
            1985,
            "El amor en los tiempos del colesterol",
            "Gabo García Lluvias",
            Egg,
        ),
    ],
};

pub(super) const FRANCE: Shelf = Shelf {
    titles: &[
        t(
            1668,
            "Le Corbeau et le Canard",
            "Jean de La Fourchette",
            Duck,
        ),
        t(1759, "Candide, ou l'Optimouton", "Volauvent", Sheep),
        t(1844, "Les Trois Moustiquaires", "Alexandre Duvet", Mosquito),
        t(1870, "Vingt mille œufs sous la mère", "Jules Poule", Hen),
        t(1913, "À la recherche du pain perdu", "Marcel Croûte", Bread),
        t(1943, "Le Petit Pince", "Antoine de Saint-Crabe", Crab),
    ],
};

pub(super) const QUEBEC: Shelf = Shelf {
    titles: &[
        t(1697, "Le Chat en bottes d'hiver", "Charles Perreault", Cat),
        t(1719, "Robinson Canoë", "Daniel Defoin", Boat),
        t(
            1863,
            "Les Anciens Canards",
            "Philippe Aubert de Gaspillage",
            Duck,
        ),
        t(1913, "Maria a chaud de laine", "Louis Hémouton", Sheep),
        t(
            1933,
            "Un homme et son pâté chinois",
            "Claude-Henri Grignoton",
            Pie,
        ),
        t(1945, "Beurre d'occasion", "Gabrielle Rôtie", Bread),
    ],
};

pub(super) const PORTUGAL: Shelf = Shelf {
    titles: &[
        t(1572, "Os Lulíadas", "Luís de Camarões", Octopus),
        t(1614, "Peregrinação à Cozinha", "Fernão Mendes Minto", Pot),
        t(1862, "Amor de Perdigão", "Camilo Castelo Pato", Pigeon),
        t(1875, "O Creme do Padre Amaro", "Eça de Queijós", Cake),
        t(1888, "As Meias", "Eça de Queijós", Sock),
        t(1982, "Livro do Sossego", "Fernando Pestana", Moon),
    ],
};

pub(super) const BRAZIL: Shelf = Shelf {
    titles: &[
        t(1605, "Dom Queijote", "Miguel de Cervejas", Cheese),
        t(
            1865,
            "Iracema, a Abelha dos Lábios de Mel",
            "José de Alecrim",
            Bee,
        ),
        t(1899, "Dom Cachorro", "Machado de Assados", Dog),
        t(1928, "Macacunaíma", "Mário de Andada", Monkey),
        t(1938, "Meias Secas", "Graciliano Ramas", Sock),
        t(
            1956,
            "Grande Sertão: Verduras",
            "João Guimarães Rosca",
            Carrot,
        ),
    ],
};

pub(super) const ITALIAN: Shelf = Shelf {
    titles: &[
        t(1321, "La Divina Focaccia", "Dante Alimentari", Bread),
        t(1353, "Il Decamelone", "Giovanni Boccaccia", Watermelon),
        t(1827, "I Promessi Sughi", "Alessandro Mangioni", Noodles),
        t(1883, "Le avventure di Pidocchio", "Carlo Collant", Beetle),
        t(
            1958,
            "Il Gattopigro",
            "Giuseppe Tomasi di Lampadario",
            SleepyCat,
        ),
        t(1980, "Il nome della rana", "Umberto Ego", Frog),
    ],
};

pub(super) const ROMANIAN: Shelf = Shelf {
    titles: &[
        t(1719, "Robinson Cruasan", "Daniel de Foame", Bread),
        t(1875, "Capra cu trei cartofi", "Ion Plăcintă", Goat),
        t(1881, "Amintiri din farfurie", "Ion Plăcintă", Pie),
        t(1883, "Luceafărul adormit", "Mihai Somninescu", Moon),
        t(1884, "O șosetă pierdută", "I. L. Cașcaval", Sock),
        t(1938, "Enigma Oiței", "George Căprinescu", Sheep),
    ],
};
