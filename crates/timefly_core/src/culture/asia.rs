//! Survey fixes in Asia, found by the occupation survey of 17 December 2026:
//! states for lines the survey leaves blank (Konbaung Burma, Mrauk-U, Ahom
//! Assam, the Lao kingdoms, Nepal, Kandy, Kotte, Jaffna, Aceh, the Yemeni imams,
//! Abkhazia, Imereti, Kokand and present-day Mongolia), names the survey gives too
//! late or too widely (the State of Vietnam under the French, Hyderabad after
//! its annexation, Netherlands New Guinea, Aceh before the Dutch, Bahrain's
//! sheikhs, Kokand's Pishpek, Israel in Lebanon, the Mạc in Hanoi, Poland in the
//! Hetmanate's Kyiv, Nader Shah's empire after his death), claims it draws where they
//! never ruled (the Ming south of the Himalaya, the Qing on Taiwan before 1683, the
//! Madras Presidency over the Tamil country before Britain took it, the Portuguese in
//! Ternate and Banda, the Marathas in Delhi before they came, the Mughals in Herat and
//! Mysore, the Qing on the Kazakh and
//! Kyrgyz steppe after Russia took it, the Ottomans in Bahrain), and the
//! peoples' own names under Russian and Soviet rule in the Caucasus and
//! Central Asia. Dates and sources in data/culture/political/README.md.

mod outlines;

use super::empires::inside;
use super::territories::date;
use crate::deep_time::YearCe;
use outlines::*;

/// The state a blank line names, where, and from when until when.
type Blank = (&'static str, &'static [&'static [[f64; 2]]], YearCe, YearCe);

/// In order: the first that covers the point and year names it.
const BLANKS: &[Blank] = &[
    // Mrauk-U fell to the Konbaung army on 2 January 1785.
    (
        "Kingdom of Mrauk-U",
        &[ARAKAN],
        YearCe(1429.),
        date(1785, 1, 2),
    ),
    // From Alaungpaya's founding to Thibaw's surrender at Mandalay.
    (
        "Konbaung Kingdom",
        &[MYANMAR],
        date(1752, 2, 29),
        date(1885, 11, 29),
    ),
    // The three Lao kingdoms after Lan Xang split, until Siam took
    // Vientiane in 1779 and made all three its vassals.
    (
        "Kingdom of Luang Phrabang",
        &[LUANG_PHRABANG],
        YearCe(1707.),
        date(1779, 6, 1),
    ),
    (
        "Kingdom of Vientiane",
        &[VIENTIANE],
        YearCe(1707.),
        date(1779, 6, 1),
    ),
    (
        "Kingdom of Champasak",
        &[CHAMPASAK],
        YearCe(1713.),
        date(1779, 6, 1),
    ),
    // The Ahom kingdom until the Treaty of Yandabo.
    ("Ahom Kingdom", &[ASSAM], YearCe(1228.), date(1826, 2, 24)),
    // Prithvi Narayan Shah took Kathmandu on 25 September 1768.
    (
        "Kingdom of Nepal",
        &[NEPAL],
        date(1768, 9, 25),
        YearCe::INFINITY,
    ),
    // The 1992 constitution renamed the Mongolian People's Republic.
    ("Mongolia", &[MONGOLIA], date(1992, 2, 12), YearCe::INFINITY),
    // Kandy until the Kandyan Convention, Kotte until Dharmapala left it
    // to the Portuguese crown, Jaffna until the Portuguese took it.
    (
        "Kingdom of Kandy",
        &[KANDY],
        YearCe(1469.),
        date(1815, 3, 2),
    ),
    (
        "Kingdom of Kotte",
        &[KOTTE],
        YearCe(1412.),
        date(1597, 5, 27),
    ),
    (
        "Jaffna Kingdom",
        &[JAFFNA_0, JAFFNA_1],
        YearCe(1350.),
        YearCe(1619.),
    ),
    // Aceh until its sultan surrendered to the Dutch.
    (
        "Sultanate of Aceh",
        &[ACEH_0, ACEH_1, ACEH_2],
        YearCe(1496.),
        date(1903, 1, 10),
    ),
    // The Qasimid imams from the first Ottoman withdrawal to the second
    // conquest of Sana'a; the Mutawakkilite kingdom from the Ottoman
    // withdrawal after Mudros to the 1962 revolution.
    (
        "Imamate of Yemen",
        &[NORTH_YEMEN],
        YearCe(1635.),
        date(1872, 4, 1),
    ),
    (
        "Kingdom of Yemen",
        &[NORTH_YEMEN],
        date(1918, 11, 1),
        date(1962, 9, 26),
    ),
    // Abkhazia's princes under Russian protection until Russia abolished
    // the principality; Kokand's Tashkent and Syr Darya towns until the
    // fall of Tashkent.
    (
        "Principality of Abkhazia",
        &[ABKHAZIA],
        date(1810, 2, 17),
        YearCe(1864.),
    ),
    (
        "Khanate of Kokand",
        &[KOKAND],
        YearCe(1809.),
        date(1865, 6, 29),
    ),
    // Imereti from the split of Georgia until Russia deposed Solomon II.
    (
        "Kingdom of Imereti",
        &[IMERETI],
        YearCe(1490.),
        date(1810, 2, 20),
    ),
    // Beijing where the OHM political survey leaves the Liao and Jin dynasties blank.
    // Yuan (1271-1368) is filled as "Great Yuan" by empires::HOME_NAMES.
    ("Liao dynasty", &[BEIJING_AREA], YearCe(938.), YearCe(1122.)),
    ("Jin dynasty", &[BEIJING_AREA], YearCe(1125.), YearCe(1215.)),
    (
        "Jin dynasty",
        &[GUANZHONG_AREA],
        YearCe(1127.),
        YearCe(1234.),
    ),
    // The Dutch at Zeelandia (Tainan), until Koxinga took the fort.
    (
        "Dutch Formosa · Dutch occupation",
        &[SOUTHWEST_TAIWAN],
        YearCe(1624.),
        date(1662, 2, 1),
    ),
    // The Deccan sultanates the survey ends early or leaves out, until the
    // Mughals took them; Bijapur held the Tungabhadra after Vijayanagara.
    (
        "Ahmadnagar Sultanate",
        &[AHMADNAGAR],
        YearCe(1490.),
        date(1636, 5, 6),
    ),
    (
        "Sultanate of Bijapur",
        &[BIJAPUR],
        YearCe(1490.),
        date(1686, 9, 12),
    ),
    (
        "Sultanate of Bijapur",
        &[TUNGABHADRA],
        YearCe(1646.),
        date(1686, 9, 12),
    ),
    // The Nayaks of Madurai, Thanjavur after them, and Cochin until it
    // joined Travancore.
    (
        "Thanjavur Nayak Kingdom",
        &[THANJAVUR],
        YearCe(1532.),
        YearCe(1673.),
    ),
    (
        "Madurai Nayak Kingdom",
        &[MADURAI],
        YearCe(1529.),
        YearCe(1736.),
    ),
    (
        "Kingdom of Cochin",
        &[COCHIN],
        YearCe(1200.),
        date(1949, 7, 1),
    ),
    // Ternate's sultans from the Portuguese expulsion until the Dutch
    // treaty; the Bandanese until the Dutch conquest.
    (
        "Sultanate of Ternate",
        &[TERNATE],
        YearCe(1575.),
        YearCe(1607.),
    ),
    // The Yaruba imams of Oman, from the Portuguese loss of Muscat.
    ("Imamate of Oman", &[OMAN], date(1650, 1, 23), YearCe(1749.)),
    // After Isfahan fell in October 1722 the Hotaks ruled central Persia, until Nader beat
    // Ashraf in 1729. Russia and the Ottomans shared the north and west (Treaty of
    // Constantinople, 1724); Russia gave the coast back at Resht and Ganja, and the Ottomans
    // lost theirs in the war of 1730 to 1735.
    (
        "Hotak dynasty",
        &[CENTRAL_PERSIA],
        date(1722, 10, 23),
        date(1729, 11, 16),
    ),
    (
        "Russian occupation",
        &[GILAN],
        date(1723, 9, 12),
        date(1732, 2, 1),
    ),
    (
        "Russian occupation",
        &[BAKU_COAST],
        date(1723, 9, 12),
        date(1735, 3, 10),
    ),
    (
        "Kingdom of Kartli · Ottoman occupation",
        &[KARTLI],
        YearCe(1723.),
        YearCe(1735.),
    ),
    (
        "Ottoman occupation",
        &[WESTERN_PERSIA],
        YearCe(1724.),
        YearCe(1730.),
    ),
    // The rest of Persia from Ismail I to Nader Shah's coronation, which the survey leaves
    // blank.
    (
        "Safavid Empire",
        &[super::empires::IRAN],
        YearCe(1501.),
        date(1736, 3, 8),
    ),
    // The Afghans of Kandahar and Herat after they threw out the Safavids, until Nader took
    // both.
    (
        "Hotak dynasty",
        &[KANDAHAR],
        date(1709, 4, 21),
        date(1738, 3, 24),
    ),
    (
        "Sadozai Sultanate of Herat",
        &[HERAT],
        YearCe(1716.),
        YearCe(1732.),
    ),
    // Venad, which Marthanda Varma made Travancore, and the Wodeyars' Mysore.
    ("Venad", &[TRAVANCORE], YearCe(1102.), YearCe(1729.)),
    ("Travancore", &[TRAVANCORE], YearCe(1729.), date(1949, 7, 1)),
    (
        "Keladi Nayak Kingdom",
        &[KANARA],
        YearCe(1499.),
        YearCe(1763.),
    ),
    ("Mysore Kingdom", &[MYSORE], YearCe(1399.), YearCe(1799.)),
    // The Sich below the Dnieper rapids, until Catherine II razed it.
    (
        "Zaporozhian Sich",
        &[ZAPORIZHZHIA],
        YearCe(1552.),
        date(1775, 6, 15),
    ),
    // The Hetmanate on the left bank, with Kyiv, after Andrusovo.
    (
        "Cossack Hetmanate · Russian overlordship",
        &[LEFT_BANK],
        date(1667, 1, 30),
        date(1764, 11, 10),
    ),
    // Russia's own provinces, which the survey names only by their governorates or not at
    // all: St Petersburg and Ingria, Kharkiv and Voronezh, and the Urals.
    (
        "Russian Empire",
        &[INGRIA, SLOBODA, URALS],
        date(1721, 11, 2),
        date(1917, 3, 15),
    ),
    // Catherine II ended the Hetmanate and razed the Sich.
    (
        "Russian Empire",
        &[LEFT_BANK],
        date(1764, 11, 10),
        date(1917, 3, 15),
    ),
    (
        "Russian Empire",
        &[ZAPORIZHZHIA],
        date(1775, 6, 15),
        date(1917, 3, 15),
    ),
];

/// A survey name that holds too long or reaches too far: the name, what it
/// reads instead, where, and from when until when.
type Renamed = (&'static str, &'static str, [f64; 4], YearCe, YearCe);

const ALL: [f64; 4] = [-180., -90., 180., 90.];
/// Western New Guinea.
const NEW_GUINEA: [f64; 4] = [130.9, -9.2, 141.1, 0.5];
/// Aceh.
const ACEH: [f64; 4] = [94.9, 2.2, 98.3, 6.1];
/// Bahrain's islands.
const BAHRAIN: [f64; 4] = [50.3, 25.5, 50.9, 26.4];
/// The Chüy valley round Pishpek (Bishkek).
const CHUY: [f64; 4] = [73., 42.2, 76.5, 43.3];
/// Beijing municipality (Beiping under Japanese occupation, 1937–1945).
const BEIJING_BOX: [f64; 4] = [115.4, 39.4, 117.5, 41.1];

/// Tongking, clear of the Mạc's last hold at Cao Bằng.
const TONGKING: [f64; 4] = [103., 18.5, 108.2, 22.3];
/// The Hetmanate: Kyiv, Poltava and Chernihiv.
const HETMANATE: [f64; 4] = [29.3, 48.8, 34.6, 52.3];

/// Belgrade and Serbia north of the Western Morava.
const HABSBURG_SERBIA: [f64; 4] = [19.4, 43.9, 22.6, 44.86];
/// Wallachia west of the Olt.
const OLTENIA: [f64; 4] = [22.3, 44.05, 24.45, 45.4];

/// India annexed Hyderabad on 18 September 1948 and became a republic on
/// 26 January 1950; the survey keeps the princely state through 1950. The
/// survey reads all of Vietnam as the Democratic Republic from 1945, but
/// from the Élysée Accords to Geneva the French held the cities and the
/// south as the State of Vietnam. The Netherlands kept western New Guinea
/// after Indonesia's independence, and the survey draws Aceh in the Dutch
/// East Indies before the Dutch took Banda Aceh in 1874.
const RENAMED: &[Renamed] = &[
    (
        "Princely State of Hyderabad",
        "Dominion of India",
        ALL,
        date(1948, 9, 18),
        date(1950, 1, 26),
    ),
    (
        "Princely State of Hyderabad",
        "India",
        ALL,
        date(1950, 1, 26),
        YearCe::INFINITY,
    ),
    (
        "North Vietnam",
        "State of Vietnam",
        ALL,
        date(1949, 6, 14),
        date(1954, 7, 21),
    ),
    (
        "Kingdom of the Netherlands",
        "Netherlands New Guinea",
        NEW_GUINEA,
        date(1949, 12, 27),
        date(1962, 10, 1),
    ),
    (
        "Dutch East Indies",
        "Sultanate of Aceh",
        ACEH,
        YearCe(1496.),
        date(1874, 1, 24),
    ),
    // Persia took Bahrain from the Portuguese in 1602 and the Al Khalifa
    // took it from Persia's governor in 1783; the Ottomans never held it. Kokand built Pishpek in 1825 and held the
    // Chüy valley until Russia took the fort in 1862.
    (
        "Ottoman Empire",
        "Persia",
        BAHRAIN,
        YearCe(1602.),
        date(1783, 7, 28),
    ),
    (
        "Ottoman Empire",
        "Sheikhdom of Bahrain",
        BAHRAIN,
        date(1783, 7, 28),
        YearCe::INFINITY,
    ),
    (
        "Qing",
        "Khanate of Kokand",
        CHUY,
        YearCe(1825.),
        YearCe(1862.),
    ),
    (
        "China",
        "Beiping · Japanese occupation",
        BEIJING_BOX,
        date(1937, 7, 29),
        date(1945, 8, 15),
    ),
    // The Trịnh lords took Hanoi from the Mạc in January 1593; the Mạc kept
    // only Cao Bằng, until 1677.
    (
        "Dai Viet (Mạc dynasty)",
        "Dai Viet (Trịnh lords)",
        TONGKING,
        YearCe(1593.),
        YearCe(1677.),
    ),
    // The Cossack state from the Treaty of Zboriv until the Truce of
    // Andrusovo divided it.
    (
        "Poland-Lithuania",
        "Cossack Hetmanate",
        HETMANATE,
        date(1649, 8, 18),
        date(1667, 1, 30),
    ),
    // Austria held Belgrade and Oltenia between the treaties of Passarowitz and Belgrade.
    (
        "Ottoman Empire",
        "Kingdom of Serbia · Habsburg occupation",
        HABSBURG_SERBIA,
        date(1718, 7, 21),
        date(1739, 9, 18),
    ),
    (
        "Ottoman overlordship",
        "Habsburg occupation",
        OLTENIA,
        date(1718, 7, 21),
        date(1739, 9, 18),
    ),
    // The survey keeps Nader Shah's empire whole after he was killed in 1747. Khorasan alone
    // stayed Afsharid, under his grandson Shahrokh. Ahmad Shah took the land from Herat to the
    // Indus, with Kalat and Sindh as his vassals; the khanates north of the Aras went their own
    // ways; and Karim Khan Zand ruled the rest of Persia from 1751
    // (https://iranicaonline.org/articles/zand-dynasty,
    // https://en.wikipedia.org/wiki/Khanates_of_the_Caucasus,
    // https://en.wikipedia.org/wiki/Durrani_Empire).
    (
        "Afsharid Empire",
        "Durrani Empire",
        SISTAN_TO_INDUS,
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        "Durrani Empire",
        HERAT_TO_PAMIR,
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        CAUCASUS_KHANATES,
        [43., 39.65, 51., 43.5],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        CAUCASUS_KHANATES,
        [44.8, 38.9, 46.6, 39.65],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        CAUCASUS_KHANATES,
        [48.3, 38.45, 50.2, 39.65],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        "Afsharid Khorasan",
        KHORASAN,
        NADERS_DEATH,
        YearCe(1796.),
    ),
    (
        "Afsharid Empire",
        "Zand dynasty",
        ALL,
        YearCe(1751.),
        date(1794, 11, 1),
    ),
];

/// The survey draws Israel over all of Lebanon from the 1982 invasion until
/// the withdrawal of May 2000; after 1985 Israel held only the south.
const ISRAEL_IN_LEBANON: (YearCe, YearCe) = (date(1982, 6, 6), date(2000, 5, 24));

/// A claim the survey draws where the claimant did not rule: the name,
/// where, and from when until when.
type Dropped = (&'static str, [f64; 4], YearCe, YearCe);

/// [`super::overreach`] is the same for the empires and the cultures, by the start of a name.
///
/// The Ming south of the Himalaya (Nepal, Sikkim, Bhutan, Assam and its
/// hills); the Qing on the steppe Russia took (Semirechye from 1848,
/// Issyk-Kul from 1855, the Chüy valley from 1862); and the Ottomans in
/// Bahrain before the Persians.
const DROPPED: &[Dropped] = &[
    (
        "Great Ming",
        [80., 26.3, 88.2, 30.5],
        YearCe(1368.),
        YearCe(1644.),
    ),
    (
        "Great Ming",
        [88., 24., 96.2, 28.3],
        YearCe(1368.),
        YearCe(1644.),
    ),
    (
        "Qing",
        [74., 42.9, 80.2, 46.5],
        YearCe(1848.),
        YearCe::INFINITY,
    ),
    (
        "Qing",
        [76.5, 41.9, 79.6, 43.3],
        YearCe(1855.),
        YearCe::INFINITY,
    ),
    ("Qing", CHUY, YearCe(1862.), YearCe::INFINITY),
    ("Ottoman Empire", BAHRAIN, YearCe(1500.), YearCe(1602.)),
    // The Qing took Taiwan from the Zheng in 1683.
    ("Qing", TAIWAN, YearCe(1644.), date(1683, 10, 8)),
    // The Madras Presidency held only Madras and its forts until the third
    // and fourth Mysore wars and the Nizam's cessions (1792–1800).
    (
        "Madras Presidency",
        [74., 7.9, 80.05, 12.85],
        YearCe(1639.),
        date(1792, 3, 18),
    ),
    (
        "Madras Presidency",
        [74., 12.85, 80.05, 16.],
        YearCe(1639.),
        YearCe(1800.),
    ),
    // Mysore reached the Tungabhadra only under Haidar Ali.
    (
        "Mysore Kingdom",
        [74., 13.6, 78.5, 16.],
        YearCe(1399.),
        YearCe(1761.),
    ),
    // Cochin's rajas under neither Vijayanagara nor Arcot.
    (
        "Vijayanagara Empire",
        COCHIN_BOX,
        YearCe(1336.),
        YearCe(1646.),
    ),
    (
        "Carnatic Sultanate",
        COCHIN_BOX,
        YearCe(1690.),
        YearCe(1801.),
    ),
    // The Portuguese never held Banda, and Ternate threw them out in 1575.
    (
        "Portuguese East Indies",
        MOLUCCAS,
        YearCe(1575.),
        YearCe(1621.),
    ),
    ("Portuguese Empire", MOLUCCAS, YearCe(1575.), YearCe(1621.)),
    // The survey draws the Maratha Confederacy at its widest from its start. The Marathas took
    // Orissa in 1751, Gujarat with Ahmedabad in 1753 and Delhi in 1757.
    (
        "Maratha Confederacy",
        [81.5, 18.8, 88., 22.6],
        YearCe(1674.),
        YearCe(1751.),
    ),
    (
        "Maratha Confederacy",
        [68., 20.2, 74.4, 24.8],
        YearCe(1674.),
        YearCe(1753.),
    ),
    (
        "Maratha Confederacy",
        [74.4, 25.5, 83., 31.],
        YearCe(1674.),
        date(1757, 8, 11),
    ),
    // The Sikh misls joined as the Dal Khalsa in 1748; the nawabs of Awadh never held Agra.
    (
        "Sikh Confederacy",
        [69., 28., 78., 35.],
        YearCe(1716.),
        YearCe(1748.),
    ),
    (
        "Awadh",
        [76.5, 26., 78.9, 28.5],
        YearCe(1722.),
        YearCe(1801.),
    ),
    // Hyder Ali took the Kanara coast for Mysore in 1763.
    (
        "Mysore Kingdom",
        [74.3, 12.7, 75.9, 14.3],
        YearCe(1399.),
        YearCe(1763.),
    ),
    // The Mughals held neither Goa, Herat after 1510, Kandahar after 1709, nor Mysore and
    // Kanara; Arcot never held Travancore.
    ("Mughal Empire", GOA, YearCe(1526.), YearCe(1858.)),
    ("Mughal Empire", HERAT_BOX, YearCe(1526.), YearCe(1738.)),
    (
        "Mughal Empire",
        KANDAHAR_BOX,
        date(1709, 4, 21),
        YearCe(1738.),
    ),
    (
        "Mughal Empire",
        [74.3, 11.5, 78.3, 14.3],
        YearCe(1687.),
        YearCe(1799.),
    ),
    (
        "Carnatic Sultanate",
        [76.4, 8., 77.3, 9.6],
        YearCe(1690.),
        YearCe(1801.),
    ),
    // With Nader Shah's death his empire lost Oman, Khiva, Bukhara and the Turkmen steppe with
    // Merv; the Chechens and Avars were no khan's.
    (
        "Afsharid Empire",
        [51.3, 16., 60.2, 26.45],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        [50.3, 38.3, 80., 48.],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        [57.9, 37.75, 61.25, 48.],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        [61.25, 35.6, 63.5, 48.],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        [63.5, 37.35, 69.4, 48.],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
    (
        "Afsharid Empire",
        [43., 42.45, 45.9, 44.],
        NADERS_DEATH,
        YearCe::INFINITY,
    ),
];

/// The khans north of the Aras, where the survey names none of them.
const CAUCASUS_KHANATES: &str = "Khanates of the Caucasus";

/// Nader Shah was killed on 20 June 1747.
const NADERS_DEATH: YearCe = date(1747, 6, 20);

/// Afghanistan, Baluchistan and Sindh south of 35.6° N, from Sistan to the Indus; the land north
/// of it up to the Amu Darya; and Khorasan as Persia keeps it, with Mashhad and Nishapur.
const SISTAN_TO_INDUS: [f64; 4] = [60.9, 23., 78., 35.6];
const HERAT_TO_PAMIR: [f64; 4] = [63.5, 35.6, 78., 38.6];
const KHORASAN: [f64; 4] = [56.3, 33.5, 61.3, 38.2];

/// Goa; Herat; Kandahar.
const GOA: [f64; 4] = [73.6, 14.9, 74.35, 15.8];
const HERAT_BOX: [f64; 4] = [60.5, 33.5, 64.5, 36.];
const KANDAHAR_BOX: [f64; 4] = [61., 29.4, 68., 33.3];

/// Taiwan; the Moluccas from Halmahera to Banda; Cochin.
const TAIWAN: [f64; 4] = [119.9, 21.8, 122.1, 25.4];
const MOLUCCAS: [f64; 4] = [126.8, -5., 130.3, 2.7];
const COCHIN_BOX: [f64; 4] = [76.05, 9.6, 76.8, 10.75];

pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let mut labels: Vec<String> = labels
        .into_iter()
        .filter(|l| !dropped(l, (lon, lat, year)))
        .map(|l| renamed(l, (lon, lat, year)))
        .collect();
    // The survey names the khans of Erivan and Nakhchivan and the kings of Kartli-Kakheti.
    if labels.len() > 1 {
        labels.retain(|l| l != CAUCASUS_KHANATES);
    }
    if !labels.is_empty() {
        return labels;
    }
    BLANKS
        .iter()
        .find(|(_, outlines, from, until)| {
            *from <= year && year < *until && outlines.iter().any(|o| inside(o, lon, lat))
        })
        .map(|(name, ..)| vec![(*name).to_owned()])
        .unwrap_or_default()
}

fn within([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

fn dropped(label: &str, (lon, lat, year): (f64, f64, YearCe)) -> bool {
    DROPPED.iter().any(|(name, area, from, until)| {
        *name == label && *from <= year && year < *until && within(*area, lon, lat)
    })
}

/// The survey dates some records in their names: "Cochinchina (1558-1653)". The line is the
/// state's name alone.
pub(super) fn without_years(label: String) -> String {
    let years = |s: &str| {
        s.strip_suffix(')').is_some_and(|s| {
            s.split_once('-').is_some_and(|(from, to)| {
                [from, to]
                    .iter()
                    .all(|y| y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()))
            })
        })
    };
    match label.rsplit_once(" (") {
        Some((name, rest)) if years(rest) => name.to_owned(),
        _ => label,
    }
}

fn renamed(label: String, (lon, lat, year): (f64, f64, YearCe)) -> String {
    let (start, end) = ISRAEL_IN_LEBANON;
    if label == "Israel" && start <= year && year < end && inside(LEBANON, lon, lat) {
        return "Lebanon".to_owned();
    }
    RENAMED
        .iter()
        .find(|(from, _, area, start, end)| {
            *from == label && *start <= year && year < *end && within(*area, lon, lat)
        })
        .map_or(label, |(_, to, ..)| (*to).to_owned())
}

/// A land the survey's present-day country does not tell apart, held
/// against its people: the colony-table name (also the name it reads by),
/// its outlines, and the survey's names for the holding state, which the
/// occupation replaces there.
type Region = (
    &'static str,
    &'static [&'static [[f64; 2]]],
    &'static [&'static str],
);

const CHINA: &[&str] = &["China", "People's Republic of China", "Republic of China"];
const BURMA: &[&str] = &["Burma", "Union of Burma", "Myanmar"];
const INDIA: &[&str] = &["Dominion of India", "India"];
const TURKEY: &[&str] = &["Ottoman Empire", "Turkey", "Türkiye"];
const PERSIA: &[&str] = &["Persia", "Iran"];
const IRAQ: &[&str] = &[
    "Ottoman Empire",
    "Hashemite Kingdom of Iraq",
    "Kingdom of Iraq",
    "Republic of Iraq",
    "Iraq",
];
const PAKISTAN: &[&str] = &["Dominion of Pakistan", "Pakistan"];

const REGIONS: &[Region] = &[
    ("East Turkestan", &[EAST_TURKESTAN], CHINA),
    ("Southern Mongolia", &[SOUTHERN_MONGOLIA], CHINA),
    ("Amdo", &[AMDO], CHINA),
    ("Kham", &[KHAM], CHINA),
    (
        "West Papua",
        &[
            WEST_PAPUA_0,
            WEST_PAPUA_1,
            WEST_PAPUA_2,
            WEST_PAPUA_3,
            WEST_PAPUA_4,
            WEST_PAPUA_5,
            WEST_PAPUA_6,
        ],
        &["Indonesia"],
    ),
    ("Patani", &[PATANI], &["Siam", "Thailand"]),
    ("Panduranga", &[PANDURANGA], &["Đại Nam", "Vietnam"]),
    ("Arakan", &[ARAKAN], BURMA),
    ("Karen State", &[KAREN], BURMA),
    ("Manipur", &[MANIPUR], INDIA),
    ("Naga Hills", &[NAGA_HILLS], INDIA),
    ("Northern Kurdistan", &[NORTHERN_KURDISTAN], TURKEY),
    ("Western Armenia", &[WESTERN_ARMENIA, KARS], TURKEY),
    ("Eastern Kurdistan", &[EASTERN_KURDISTAN], PERSIA),
    ("Iraqi Kurdistan", &[IRAQI_KURDISTAN], IRAQ),
    ("Balochistan", &[BALOCHISTAN], PAKISTAN),
    ("Western Baluchestan", &[WESTERN_BALUCHESTAN], PERSIA),
    ("Khuzestan", &[KHUZESTAN], PERSIA),
];

/// The colony-table name for a held land the survey's country does not
/// tell apart.
pub(super) fn region(lon: f64, lat: f64) -> Option<&'static str> {
    REGIONS
        .iter()
        .find(|(_, outlines, _)| outlines.iter().any(|o| inside(o, lon, lat)))
        .map(|(name, ..)| *name)
}

/// Whether a label names the state holding one of those lands, which its
/// occupation line replaces.
pub(super) fn holder(country: &str, label: &str) -> bool {
    REGIONS
        .iter()
        .any(|(name, _, states)| *name == country && states.contains(&label))
}

/// The name a land Russia and then the Soviet Union held reads under the
/// occupation, when the survey names only the Russian or Soviet state:
/// the Caucasus Viceroyalty, the Kazakh and Kyrgyz lands, then each
/// people's republic by its name of the day. Vientiane under Siam, and
/// Bahrain under the Portuguese.
pub(super) fn own_name(country: &str, year: YearCe) -> Option<&'static str> {
    let names: &[(YearCe, &'static str)] = match country {
        "Georgia" => &[
            (YearCe(1844.), "Caucasus Viceroyalty"),
            (YearCe(1883.), ""),
            (date(1936, 12, 5), "Georgian SSR"),
            (date(1990, 11, 14), "Republic of Georgia"),
        ],
        "Armenia" => &[
            (YearCe(1844.), "Caucasus Viceroyalty"),
            (YearCe(1883.), ""),
            (date(1936, 12, 5), "Armenian SSR"),
            (date(1990, 8, 23), "Republic of Armenia"),
        ],
        "Azerbaijan" => &[
            (YearCe(1844.), "Caucasus Viceroyalty"),
            (YearCe(1883.), ""),
            (date(1936, 12, 5), "Azerbaijan SSR"),
        ],
        "Kazakhstan" => &[
            (YearCe(0.), "Kazakh lands"),
            (date(1920, 8, 26), "Kirghiz ASSR"),
            (date(1925, 4, 19), "Kazak ASSR"),
            (date(1936, 12, 5), "Kazakh SSR"),
        ],
        "Uzbekistan" => &[(YearCe(0.), ""), (date(1924, 10, 27), "Uzbek SSR")],
        "Turkmenistan" => &[(YearCe(0.), ""), (date(1924, 10, 27), "Turkmen SSR")],
        "Kyrgyzstan" => &[
            (YearCe(0.), "Kyrgyz lands"),
            (date(1924, 10, 14), "Kara-Kirghiz AO"),
            (date(1926, 2, 1), "Kirghiz ASSR"),
            (date(1936, 12, 5), "Kirghiz SSR"),
            (date(1990, 12, 15), "Republic of Kyrgyzstan"),
        ],
        "Tajikistan" => &[
            (YearCe(0.), ""),
            (date(1924, 10, 14), "Tajik ASSR"),
            (date(1929, 10, 16), "Tajik SSR"),
        ],
        "Laos" => &[(YearCe(1828.), "Vientiane"), (date(1893, 10, 3), "")],
        "Bahrain" => &[(YearCe(0.), "Bahrain")],
        _ => {
            return REGIONS
                .iter()
                .find(|(name, ..)| *name == country)
                .map(|(name, ..)| *name);
        }
    };
    names
        .iter()
        .rev()
        .find(|(from, _)| *from <= year)
        .map(|(_, name)| *name)
        .filter(|name| !name.is_empty())
}

/// Every dated row of this module's tables, for the check that a stop shows it: name, from, until.
#[cfg(test)]
pub(super) fn dated_rows() -> Vec<(String, YearCe, YearCe)> {
    let blanks = BLANKS.iter().map(|b| (b.0, b.2, b.3));
    let renamed = RENAMED.iter().map(|r| (r.0, r.3, r.4));
    let dropped = DROPPED.iter().map(|d| (d.0, d.2, d.3));
    blanks
        .chain(renamed)
        .chain(dropped)
        .map(|(name, from, until)| (name.to_owned(), from, until))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(labels: &[&str], lon: f64, lat: f64, year: YearCe) -> String {
        let labels = labels.iter().map(|l| (*l).to_owned()).collect();
        fill(labels, (lon, lat, year)).join(" · ")
    }

    #[test]
    fn blank_lines_name_the_asian_state_of_the_day() {
        assert_eq!(
            line(&[], 96.08, 21.97, YearCe(1776.)),
            "Konbaung Kingdom",
            "Mandalay"
        );
        assert_eq!(line(&[], 96.08, 21.97, YearCe(1929.)), "");
        assert_eq!(line(&[], 93.19, 20.59, YearCe(1776.)), "Kingdom of Mrauk-U");
        assert_eq!(
            line(&[], 92.9, 20.15, YearCe(1776.)),
            "Kingdom of Mrauk-U",
            "Sittwe"
        );
        assert_eq!(
            line(&[], 91.74, 26.14, YearCe(1776.)),
            "Ahom Kingdom",
            "Guwahati"
        );
        assert_eq!(
            line(&[], 102.63, 17.97, YearCe(1776.)),
            "Kingdom of Vientiane"
        );
        assert_eq!(
            line(&[], 102.13, 19.89, YearCe(1776.)),
            "Kingdom of Luang Phrabang"
        );
        assert_eq!(
            line(&[], 105.78, 15.12, YearCe(1776.)),
            "Kingdom of Champasak",
            "Pakse"
        );
        assert_eq!(
            line(&[], 85.32, 27.7, YearCe(1776.)),
            "Kingdom of Nepal",
            "Kathmandu"
        );
        assert_eq!(
            line(&[], 106.92, 47.92, YearCe(2026.)),
            "Mongolia",
            "Ulaanbaatar"
        );
        assert_eq!(line(&[], 80.63, 7.29, YearCe(1776.)), "Kingdom of Kandy");
        assert_eq!(
            line(&[], 79.86, 6.93, YearCe(1526.)),
            "Kingdom of Kotte",
            "Colombo"
        );
        assert_eq!(line(&[], 80.02, 9.66, YearCe(1526.)), "Jaffna Kingdom");
        assert_eq!(
            line(&[], 95.32, 5.55, YearCe(1857.)),
            "Sultanate of Aceh",
            "Banda Aceh"
        );
        assert_eq!(
            line(&[], 44.2, 15.35, YearCe(1857.)),
            "Imamate of Yemen",
            "Sana'a"
        );
        assert_eq!(line(&[], 44.2, 15.35, YearCe(1929.)), "Kingdom of Yemen");
        assert_eq!(
            line(&[], 45.04, 12.79, YearCe(1929.)),
            "",
            "Aden was British"
        );
    }

    #[test]
    fn the_1600_and_1655_stops_name_the_state_of_the_day() {
        for (labels, lon, lat, year, want) in [
            (
                &["Qing"][..],
                120.21,
                23.0,
                1655.,
                "Dutch Formosa · Dutch occupation",
            ),
            (&["Qing"], 121.56, 25.04, 1655., ""),
            (&["Qing"], 121.56, 25.04, 1776., "Qing"),
            (
                &["Madras Presidency"],
                78.12,
                9.92,
                1655.,
                "Madurai Nayak Kingdom",
            ),
            (
                &["Madras Presidency", "Mysore Kingdom"],
                76.46,
                15.335,
                1655.,
                "Sultanate of Bijapur",
            ),
            (
                &["Madras Presidency"],
                80.27,
                13.08,
                1655.,
                "Madras Presidency",
            ),
            (&[], 75.71, 16.83, 1655., "Sultanate of Bijapur"),
            (&[], 74.74, 19.09, 1600., "Ahmadnagar Sultanate"),
            (
                &["Vijayanagara Empire"],
                76.24,
                9.97,
                1600.,
                "Kingdom of Cochin",
            ),
            (
                &["Portuguese East Indies", "Portuguese Empire"],
                127.38,
                0.79,
                1600.,
                "Sultanate of Ternate",
            ),
            (&["Portuguese East Indies"], 129.9, -4.52, 1600., ""),
            (
                &["Dai Viet (Mạc dynasty)"],
                105.85,
                21.03,
                1655.,
                "Dai Viet (Trịnh lords)",
            ),
            (
                &["Poland-Lithuania"],
                30.52,
                50.45,
                1655.,
                "Cossack Hetmanate",
            ),
            (
                &["Poland-Lithuania"],
                30.52,
                50.45,
                1600.,
                "Poland-Lithuania",
            ),
            (&[], 58.59, 23.61, 1655., "Imamate of Oman"),
        ] {
            assert_eq!(
                line(labels, lon, lat, YearCe(year)),
                want,
                "{labels:?} at {lon}, {lat} in {year}"
            );
        }
    }

    #[test]
    fn the_1728_stop_names_the_state_of_the_day() {
        for (labels, lon, lat, year, want) in [
            (&[][..], 51.68, 32.65, 1728., "Hotak dynasty"),
            (&[], 51.68, 32.65, 1655., "Safavid Empire"),
            (&[], 59.61, 36.30, 1728., "Safavid Empire"),
            (&["Mughal Empire"], 65.71, 31.61, 1728., "Hotak dynasty"),
            (
                &["Mughal Empire"],
                62.20,
                34.35,
                1728.,
                "Sadozai Sultanate of Herat",
            ),
            (&[], 49.87, 40.40, 1728., "Russian occupation"),
            (&[], 48.51, 34.80, 1728., "Ottoman occupation"),
            (
                &[],
                44.79,
                41.71,
                1728.,
                "Kingdom of Kartli · Ottoman occupation",
            ),
            (
                &["Ottoman Empire"],
                20.46,
                44.80,
                1728.,
                "Kingdom of Serbia · Habsburg occupation",
            ),
            (&["Ottoman Empire"], 20.46, 44.80, 1776., "Ottoman Empire"),
            (
                &["Principality of Wallachia", "Ottoman overlordship"],
                23.80,
                44.32,
                1728.,
                "Principality of Wallachia · Habsburg occupation",
            ),
            (
                &["Maratha Confederacy", "Mughal Empire"],
                77.23,
                28.65,
                1728.,
                "Mughal Empire",
            ),
            (
                &["Maratha Confederacy", "Mughal Empire"],
                73.86,
                18.52,
                1728.,
                "Maratha Confederacy · Mughal Empire",
            ),
            (&["Mughal Empire"], 76.64, 12.30, 1728., "Mysore Kingdom"),
            (&["Carnatic Sultanate"], 76.94, 8.52, 1728., "Venad"),
            (&[], 30.31, 59.94, 1728., "Russian Empire"),
            (
                &[],
                30.52,
                50.45,
                1728.,
                "Cossack Hetmanate · Russian overlordship",
            ),
            (&[], 35.14, 47.84, 1728., "Zaporozhian Sich"),
            (&[], 35.14, 47.84, 1776., "Russian Empire"),
            (
                &["Mysore Kingdom"],
                74.86,
                12.87,
                1655.,
                "Keladi Nayak Kingdom",
            ),
        ] {
            assert_eq!(
                line(labels, lon, lat, YearCe(year)),
                want,
                "{labels:?} at {lon}, {lat} in {year}"
            );
        }
    }

    #[test]
    fn nader_shahs_empire_is_divided_in_1776() {
        const AFSHARID: &str = "Afsharid Empire";
        for (lon, lat, year, want) in [
            (51.68, 32.65, 1776., "Zand dynasty"),
            (46.29, 38.08, 1776., "Zand dynasty"),
            (51.68, 32.65, 1740., AFSHARID),
            (59.61, 36.30, 1776., "Afsharid Khorasan"),
            (62.20, 34.35, 1776., "Durrani Empire"),
            (69.18, 34.52, 1776., "Durrani Empire"),
            (71.55, 34.00, 1776., "Durrani Empire"),
            (66.90, 36.76, 1776., "Durrani Empire"),
            (49.87, 40.40, 1776., "Khanates of the Caucasus"),
            (48.85, 38.75, 1776., "Khanates of the Caucasus"),
            (62.19, 37.66, 1776., ""),
        ] {
            assert_eq!(
                line(&[AFSHARID], lon, lat, YearCe(year)),
                want,
                "{lon}, {lat} in {year}"
            );
        }
        for (own, lon, lat) in [
            ("Omani Empire", 58.55, 23.60),
            ("Khanate of Khiva", 60.36, 41.38),
            ("Khanate of Bukhara", 64.42, 39.77),
            ("Kingdom of Kartli-Kakheti", 44.80, 41.70),
            ("Erivan Khanate", 44.50, 40.18),
        ] {
            assert_eq!(line(&[AFSHARID, own], lon, lat, YearCe(1776.)), own);
        }
        assert_eq!(
            line(&[AFSHARID, "Khanate of Kalat"], 66.59, 29.03, YearCe(1776.)),
            "Durrani Empire · Khanate of Kalat"
        );
    }

    #[test]
    fn a_name_loses_the_survey_years_and_nothing_else() {
        let bare = |s: &str| without_years(s.to_owned());
        assert_eq!(bare("Cochinchina (1558-1653)"), "Cochinchina");
        assert_eq!(bare("Dai Viet (Trịnh lords)"), "Dai Viet (Trịnh lords)");
        assert_eq!(bare("Province (1558-)"), "Province (1558-)");
    }

    #[test]
    fn late_survey_names_read_the_state_of_the_day() {
        let hyderabad = (78.47, 17.38);
        let named = |year| {
            line(
                &["Princely State of Hyderabad"],
                hyderabad.0,
                hyderabad.1,
                year,
            )
        };
        assert_eq!(named(YearCe(1776.)), "Princely State of Hyderabad");
        assert_eq!(named(YearCe(1950.)), "Dominion of India");
        assert_eq!(named(YearCe(1951.)), "India");
        assert_eq!(
            line(&["North Vietnam"], 106.7, 10.78, YearCe(1950.)),
            "State of Vietnam",
            "Saigon"
        );
        assert_eq!(
            line(&["North Vietnam"], 105.85, 21.03, YearCe(1960.)),
            "North Vietnam"
        );
        assert_eq!(
            line(
                &["Kingdom of the Netherlands"],
                140.72,
                -2.53,
                YearCe(1950.)
            ),
            "Netherlands New Guinea",
            "Hollandia"
        );
        assert_eq!(
            line(&["Kingdom of the Netherlands"], 4.9, 52.37, YearCe(1950.)),
            "Kingdom of the Netherlands",
            "Amsterdam"
        );
        assert_eq!(
            line(&["Dutch East Indies"], 95.32, 5.55, YearCe(1857.)),
            "Sultanate of Aceh"
        );
        assert_eq!(
            line(&["Dutch East Indies"], 95.32, 5.55, YearCe(1880.)),
            "Dutch East Indies"
        );
    }

    #[test]
    fn the_ming_stop_at_the_himalaya() {
        assert_eq!(
            line(&["Great Ming"], 85.32, 27.7, YearCe(1526.)),
            "",
            "Kathmandu"
        );
        assert_eq!(
            line(&["Great Ming"], 89.64, 27.47, YearCe(1526.)),
            "",
            "Thimphu"
        );
        assert_eq!(
            line(&["Great Ming"], 91.88, 25.57, YearCe(1526.)),
            "",
            "Shillong"
        );
        assert_eq!(
            line(&["Great Ming"], 116.4, 39.9, YearCe(1526.)),
            "Great Ming",
            "Beijing"
        );
        assert_eq!(
            line(&["Great Ming"], 97.4, 25.38, YearCe(1526.)),
            "Great Ming",
            "Myitkyina"
        );
    }

    #[test]
    fn beijing_fills_liao_jin_and_marks_japanese_occupation() {
        assert_eq!(line(&[], 116.4, 39.9, YearCe(1026.)), "Liao dynasty");
        assert_eq!(line(&[], 116.4, 39.9, YearCe(1180.)), "Jin dynasty");
        // Yuan (1271-1368) is left blank here so empires::HOME_NAMES supplies "Great Yuan".
        assert!(line(&[], 116.4, 39.9, YearCe(1300.)).is_empty());
        assert_eq!(
            line(&["China"], 116.4, 39.9, YearCe(1940.)),
            "Beiping · Japanese occupation"
        );
        assert_eq!(line(&["China"], 116.4, 39.9, YearCe(1929.)), "China");
    }

    #[test]
    fn jin_fills_guanzhong_without_overlapping_yuan() {
        assert_eq!(
            line(&[], 108.9423, 34.261, YearCe(1150.)),
            "Jin dynasty",
            "Xi'an under Jurchen Jin"
        );
        assert_eq!(
            line(&[], 108.9423, 34.261, YearCe(1100.)),
            "",
            "before Jin conquest"
        );
        assert_eq!(
            line(&[], 108.9423, 34.261, YearCe(1300.)),
            "",
            "Great Yuan comes from empires::HOME_NAMES"
        );
    }
}
