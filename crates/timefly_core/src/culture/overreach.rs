//! Years in which an empire did not hold land that the borders give it. The survey (OHM) and the
//! empires' borders both draw a state at its greatest reach for its whole life; the caption drops
//! the name here, and another line says who did hold the town where one knows. The cultures' regions
//! overreach alike, and [`super::attribution::culture_at`] asks the same table.

use super::rings::{IRAN, inside, rect};
use crate::deep_time::YearCe;

/// Lands an empire did not hold, as (the start of its name, outline, from, until).
const DENIED: &[(&str, &[[f64; 2]], YearCe, YearCe)] = &[
    // The caliph al-Muqtafi held Iraq against the last Seljuk siege of Baghdad, in 1157, the year
    // Sanjar died.
    (
        "Seljuk",
        &rect(42.5, 29.5, 48.5, 34.8),
        YearCe(1157.),
        YearCe(1258.),
    ),
    // The Khwarazmshah Tekish killed the last Seljuk of Iran, Tughril III, at Rayy in 1194.
    ("Seljuk", IRAN, YearCe(1194.), YearCe::INFINITY),
    // Babur took Delhi and Agra in 1526, and the Ottomans Diyarbakır in 1515.
    (
        "Delhi Sultanate",
        &rect(65.0, 20.0, 92.0, 35.0),
        YearCe(1526.),
        YearCe::INFINITY,
    ),
    (
        "Safavid",
        &rect(38.5, 37.0, 42.0, 39.0),
        YearCe(1516.),
        YearCe::INFINITY,
    ),
    // The treaty of 1590 gave the Ottomans Azerbaijan and Luristan, but not Hamadan, Kermanshah
    // and Rasht.
    (
        "Ottoman",
        &rect(48.0, 34.4, 49.2, 35.3),
        YearCe(1588.),
        YearCe(1609.),
    ),
    (
        "Ottoman",
        &rect(46.6, 33.9, 47.6, 34.8),
        YearCe(1588.),
        YearCe(1609.),
    ),
    (
        "Ottoman",
        &rect(48.8, 36.7, 50.6, 38.0),
        YearCe(1588.),
        YearCe(1609.),
    ),
    // The survey gives Babur all of Akbar's empire. Akbar took Malwa and Rajputana from 1562,
    // Gujarat in 1573, Bihar and Bengal by 1576, Orissa in 1592 and Khandesh in 1601.
    (
        "Mughal",
        &rect(74.8, 22.0, 79.5, 25.3),
        ALWAYS,
        YearCe(1562.),
    ),
    (
        "Mughal",
        &rect(69.0, 24.4, 76.6, 28.0),
        ALWAYS,
        YearCe(1562.),
    ),
    (
        "Mughal",
        &rect(68.0, 20.0, 74.7, 24.4),
        ALWAYS,
        YearCe(1573.),
    ),
    (
        "Mughal",
        &rect(84.5, 22.2, 92.5, 27.5),
        ALWAYS,
        YearCe(1576.),
    ),
    (
        "Mughal",
        &rect(83.0, 17.5, 87.6, 22.2),
        ALWAYS,
        YearCe(1592.),
    ),
    (
        "Mughal",
        &rect(74.8, 20.4, 77.5, 22.0),
        ALWAYS,
        YearCe(1601.),
    ),
    // The Bahmani sultans broke from Delhi in 1347 and took its Deccan, Daulatabad to Goa.
    (
        "Delhi Sultanate",
        &rect(72.5, 14.0, 84.0, 20.6),
        YearCe(1347.),
        YearCe::INFINITY,
    ),
    // The Bahmanis took Goa from Vijayanagara in 1469, and the Marathas never held it. The
    // Zamorins of Calicut, Cochin and Venad were nobody's vassals until Haidar Ali came in 1766.
    (
        "Vijayanagara",
        &rect(73.5, 14.8, 74.4, 15.9),
        YearCe(1469.),
        YearCe::INFINITY,
    ),
    (
        "Maratha",
        &rect(73.5, 14.8, 74.4, 15.9),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Vijayanagara",
        &rect(75.2, 8.0, 77.1, 12.0),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Mysore",
        &rect(75.2, 10.5, 76.4, 12.0),
        ALWAYS,
        YearCe(1766.),
    ),
    // Gujarat gave Bassein and Thana to the Portuguese in 1534, and the Marathas took them in
    // 1739. Bombay went to England in 1665.
    (
        "Portuguese",
        &rect(72.7, 19.1, 73.3, 19.7),
        ALWAYS,
        YearCe(1534.),
    ),
    (
        "Portuguese",
        &rect(72.7, 19.1, 73.3, 19.7),
        YearCe(1739.),
        YearCe::INFINITY,
    ),
    (
        "Portuguese",
        &rect(72.7, 18.9, 73.0, 19.1),
        YearCe(1665.),
        YearCe::INFINITY,
    ),
    (
        "Mughal",
        &rect(72.7, 18.9, 73.3, 19.7),
        YearCe(1534.),
        YearCe::INFINITY,
    ),
    // The Khwarazmshahs took Balkh, Herat and Ghazni from the Ghurids from 1206, and Tabriz in
    // 1225.
    (
        "Khwarazm",
        &rect(60.8, 30.0, 72.0, 37.3),
        ALWAYS,
        YearCe(1206.),
    ),
    (
        "Khwarazm",
        &rect(44.0, 36.7, 48.4, 39.6),
        ALWAYS,
        YearCe(1225.),
    ),
    // The last Il-khan, Abu Sa'id, died in 1335, and his empire broke into its provinces.
    ("Il-khan", &EVERYWHERE, YearCe(1336.), YearCe::INFINITY),
    // The Buyids took Iran and Baghdad in 945, and the Fatimids and the Arab emirates Egypt, Syria
    // and Upper Mesopotamia by 969. The caliphs ruled again only in Iraq. The Qarmatians held al-
    // Hasa from 899.
    (
        "Abbasid",
        &rect(48.4, 24.0, 76.0, 42.0),
        YearCe(945.),
        YearCe::INFINITY,
    ),
    (
        "Abbasid",
        &rect(24.0, 20.0, 42.4, 42.0),
        YearCe(969.),
        YearCe::INFINITY,
    ),
    (
        "Abbasid",
        &rect(42.4, 35.4, 48.4, 42.0),
        YearCe(969.),
        YearCe::INFINITY,
    ),
    (
        "Abbasid",
        &rect(46.0, 24.0, 52.0, 28.0),
        YearCe(899.),
        YearCe::INFINITY,
    ),
    // The Normans took Bari in 1071; the Aghlabids all but the last forts of Sicily by 843; the
    // Serbs Skopje in 1282; and the Seljuks inner Anatolia by 1077.
    (
        "Eastern Roman",
        &rect(15.7, 37.8, 18.7, 42.0),
        YearCe(1071.),
        YearCe::INFINITY,
    ),
    (
        "Eastern Roman",
        &rect(12.0, 36.5, 15.7, 38.4),
        YearCe(843.),
        YearCe::INFINITY,
    ),
    (
        "Eastern Roman",
        &rect(19.5, 41.4, 22.5, 43.0),
        YearCe(1282.),
        YearCe::INFINITY,
    ),
    (
        "Eastern Roman",
        &rect(31.0, 36.9, 42.0, 40.6),
        YearCe(1077.),
        YearCe::INFINITY,
    ),
    // Bulgaria held Sofia, Ohrid and Belgrade from Krum until Basil II, and Sofia again from 1194.
    (
        "Eastern Roman",
        &rect(19.8, 40.9, 23.9, 45.0),
        YearCe(809.),
        YearCe(1018.),
    ),
    (
        "Eastern Roman",
        &rect(22.8, 42.3, 23.9, 43.5),
        YearCe(1194.),
        YearCe::INFINITY,
    ),
    // Hungary took Belgrade in the 1180s.
    (
        "Kingdom of Hungary",
        &rect(20.0, 44.3, 21.0, 45.0),
        ALWAYS,
        YearCe(1183.),
    ),
    // Vidin lay south of the Danube, in Bulgaria and then in the Ottomans' own provinces.
    (
        "Principality of Wallachia",
        &rect(22.5, 43.8, 23.1, 44.1),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Inca took Chimor and the central coast in about 1470; Chimor never held Pachacamac.
    (
        "Inca Empire",
        &rect(-80.0, -9.0, -77.5, -7.0),
        ALWAYS,
        YearCe(1470.),
    ),
    (
        "Chinchaysuyo",
        &rect(-80.0, -9.0, -77.5, -7.0),
        ALWAYS,
        YearCe(1470.),
    ),
    (
        "Inca Empire",
        &rect(-78.0, -14.5, -75.8, -10.5),
        ALWAYS,
        YearCe(1470.),
    ),
    (
        "Chinchaysuyo",
        &rect(-78.0, -14.5, -75.8, -10.5),
        ALWAYS,
        YearCe(1470.),
    ),
    (
        "Chimu",
        &rect(-78.0, -14.5, -75.8, -10.5),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Moscow took Smolensk in 1514, the Commonwealth in 1611, and the tsar again in 1654.
    (
        "Grand Duchy of Lithuania",
        &rect(30.8, 54.0, 34.4, 55.6),
        YearCe(1514.),
        YearCe(1611.),
    ),
    (
        "Poland-Lithuania",
        &rect(30.8, 54.0, 34.4, 55.6),
        YearCe(1514.),
        YearCe(1611.),
    ),
    (
        "Grand Duchy of Lithuania",
        &rect(30.8, 54.0, 34.4, 55.6),
        YearCe(1654.),
        YearCe::INFINITY,
    ),
    // The French took Dieppe back in 1435.
    (
        "Kingdom of England",
        &rect(0.5, 49.6, 1.6, 50.2),
        YearCe(1435.),
        YearCe::INFINITY,
    ),
    // The Ottomans took Constantine in 1528, Tlemcen in 1553, Bejaia in 1555, and Tunis and the
    // Fezzan's edge for good in 1574.
    (
        "Ottoman",
        &rect(5.4, 35.4, 7.5, 37.2),
        ALWAYS,
        YearCe(1528.),
    ),
    (
        "Ottoman",
        &rect(-2.0, 34.4, -0.2, 35.2),
        ALWAYS,
        YearCe(1553.),
    ),
    (
        "Ottoman",
        &rect(4.8, 36.5, 5.4, 37.0),
        ALWAYS,
        YearCe(1555.),
    ),
    (
        "Ottoman",
        &rect(7.5, 29.5, 11.6, 37.5),
        ALWAYS,
        YearCe(1574.),
    ),
    (
        "Regency of Algiers",
        &rect(5.4, 35.4, 7.5, 37.2),
        ALWAYS,
        YearCe(1528.),
    ),
    (
        "Regency of Algiers",
        &rect(-2.0, 34.4, -0.2, 35.2),
        ALWAYS,
        YearCe(1553.),
    ),
    (
        "Regency of Algiers",
        &rect(4.8, 36.5, 5.4, 37.0),
        ALWAYS,
        YearCe(1555.),
    ),
    (
        "Regency of Algiers",
        &rect(7.5, 29.5, 11.6, 37.5),
        ALWAYS,
        YearCe(1574.),
    ),
    // Aksum never held Alodia.
    (
        "Kingdom of Aksum",
        &rect(31.5, 14.0, 34.0, 17.0),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Sunni Ali took Timbuktu in 1468 and Djenné after it. Songhai never kept Hausaland or old
    // Mali, and Kebbi broke away in 1516.
    (
        "Songhai",
        &rect(-6.0, 12.5, -1.5, 18.0),
        ALWAYS,
        YearCe(1468.),
    ),
    (
        "Songhai",
        &rect(7.1, 10.0, 10.5, 13.7),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Songhai",
        &rect(3.5, 11.5, 7.1, 13.7),
        YearCe(1516.),
        YearCe::INFINITY,
    ),
    (
        "Songhai",
        &rect(-10.0, 10.0, -6.5, 12.6),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Saadis took Azemmour from the Portuguese in 1541 and Fez from the Wattasids in 1549, and
    // lost the north to Dila in 1641.
    (
        "Saadi",
        &rect(-8.6, 33.0, -8.1, 33.6),
        ALWAYS,
        YearCe(1541.),
    ),
    (
        "Saadi",
        &rect(-7.0, 33.2, -3.5, 35.6),
        ALWAYS,
        YearCe(1549.),
    ),
    (
        "Saadi",
        &rect(-7.0, 33.2, -3.5, 35.6),
        YearCe(1641.),
        YearCe::INFINITY,
    ),
    // The Dzungars took Kashgaria in 1680.
    (
        "Dzungar",
        &rect(73.5, 36.0, 80.5, 42.0),
        ALWAYS,
        YearCe(1680.),
    ),
    // Trebizond never held Caffa, a Genoese town, and Theodoro held the hills above the khan's
    // Bakhchisarai.
    (
        "Empire of Trebizond",
        &rect(33.5, 44.4, 36.7, 46.0),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Principality of Theodoro",
        &rect(33.7, 44.7, 34.1, 44.9),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Cuttack was the Eastern Gangas' and Gajapatis' capital, not the Gonds'.
    (
        "Gondwana",
        &rect(84.5, 19.0, 87.5, 22.0),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Debrecen was Transylvania's until 1660.
    (
        "Ottoman",
        &rect(21.2, 47.2, 22.2, 47.9),
        ALWAYS,
        YearCe(1660.),
    ),
    // The Wari never ruled the Moche valley or Lambayeque.
    (
        "Wari",
        &rect(-80.2, -9.5, -78.0, -5.5),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Mughal emperors held the Deccan and the Carnatic in name only from 1724, when the Nizam
    // broke away, and Gujarat from 1758.
    (
        "Mughal",
        &rect(73.0, 8.0, 81.5, 20.6),
        YearCe(1724.),
        YearCe::INFINITY,
    ),
    (
        "Mughal",
        &rect(74.8, 20.4, 77.5, 22.0),
        YearCe(1724.),
        YearCe::INFINITY,
    ),
    (
        "Mughal",
        &rect(68.0, 20.0, 74.7, 24.4),
        YearCe(1758.),
        YearCe::INFINITY,
    ),
    // The Arabs took Fars from the Sasanians by 650, and Dvin for good in 652.
    (
        "Rashidun",
        &rect(50.5, 25.0, 64.0, 38.0),
        ALWAYS,
        YearCe(643.),
    ),
    (
        "Rashidun",
        &rect(44.0, 39.6, 45.2, 40.5),
        ALWAYS,
        YearCe(652.),
    ),
    // Lisbon was the Visigoths', south of the Suebi.
    (
        "Kingdom of the Suebi",
        &rect(-9.6, 38.4, -8.6, 39.2),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Mahmud of Ghazni ended the emirate at Mansura in 1025.
    (
        "Sind Sultanate",
        &rect(66.0, 23.6, 71.0, 28.5),
        YearCe(1025.),
        YearCe(1336.),
    ),
    // Portuguese Angola was Luanda, its river and a few forts. Kongo stayed its own kingdom until
    // 1888, and Ndongo's capital fell in 1671.
    (
        "Portuguese",
        &rect(13.4, -7.2, 16.6, -5.7),
        ALWAYS,
        YearCe(1888.),
    ),
    (
        "Portuguese",
        &rect(15.0, -10.3, 16.4, -8.8),
        ALWAYS,
        YearCe(1671.),
    ),
    // The Marathas took Bijapur only in 1760, never held Kutch, and lost Thana to the British in
    // December 1774.
    (
        "Maratha",
        &rect(74.90, 15.60, 77.50, 17.60),
        ALWAYS,
        YearCe(1760.),
    ),
    (
        "Maratha",
        &rect(68.00, 22.80, 71.20, 24.60),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Maratha",
        &rect(72.70, 18.85, 73.10, 19.45),
        YearCe(1775.),
        YearCe::INFINITY,
    ),
    // Vijayanagara took Goa from the Bahmanis in 1380.
    (
        "Vijayanagara",
        &rect(73.50, 14.80, 74.40, 15.90),
        ALWAYS,
        YearCe(1380.),
    ),
    // Reggio stayed Byzantine while the Fatimids ruled across the strait.
    (
        "Fatimid",
        &rect(15.62, 37.80, 16.70, 38.70),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Arabs took Cyrenaica in 642.
    (
        "Rashidun",
        &rect(19.00, 30.00, 25.20, 33.30),
        ALWAYS,
        YearCe(642.),
    ),
    // Genoa held Caffa and Sudak until the Ottomans took them for themselves in 1475.
    (
        "Crimean Khanate",
        &rect(34.80, 44.75, 35.60, 45.20),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Mongol",
        &rect(34.80, 44.75, 35.60, 45.20),
        YearCe(1266.),
        YearCe(1475.),
    ),
    // The Mughals held Balkh only in 1646 and 1647, and the Parthians never Bukhara.
    (
        "Mughal",
        &rect(60.00, 34.90, 72.00, 38.60),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Parthian",
        &rect(63.00, 39.00, 70.00, 42.00),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Savoy took Alessandria from Milan in 1707.
    (
        "Duchy of Milan",
        &rect(8.10, 44.70, 8.95, 45.60),
        YearCe(1707.),
        YearCe::INFINITY,
    ),
    // Settlers' towns stood on the eastern plains before 1870: Texas from its statehood, eastern
    // Kansas and Nebraska from 1854, and the Red River colony of 1812. Taos is a pueblo.
    (
        "Plains peoples",
        &rect(-99.00, 25.80, -93.40, 33.30),
        YearCe(1845.),
        YearCe::INFINITY,
    ),
    (
        "Plains peoples",
        &rect(-97.00, 38.50, -95.20, 43.00),
        YearCe(1854.),
        YearCe::INFINITY,
    ),
    (
        "Plains peoples",
        &rect(-97.60, 49.60, -96.80, 50.20),
        YearCe(1812.),
        YearCe::INFINITY,
    ),
    (
        "Plains peoples",
        &rect(-106.20, 36.10, -105.20, 36.80),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Mughals' last conquests fell away first: the Karnatak to its nawab and to Mysore, Nagpur
    // to the Marathas in 1739, and the Punjab to the Durranis in 1752.
    (
        "Mughal",
        &rect(74.00, 8.00, 80.50, 15.40),
        YearCe(1710.),
        YearCe::INFINITY,
    ),
    (
        "Mughal",
        &rect(78.00, 20.00, 81.00, 22.00),
        YearCe(1739.),
        YearCe::INFINITY,
    ),
    (
        "Mughal",
        &rect(69.00, 28.40, 76.50, 34.50),
        YearCe(1752.),
        YearCe::INFINITY,
    ),
    // France took Dieppe back in 1435.
    (
        "Kingdom of England",
        &rect(0.20, 49.30, 1.30, 50.10),
        YearCe(1435.),
        YearCe::INFINITY,
    ),
    // Tournai went to Austria in 1713.
    (
        "Kingdom of France",
        &rect(3.20, 50.50, 3.60, 50.75),
        YearCe(1713.),
        YearCe(1792.),
    ),
    // The French held the Circars from 1753.
    (
        "French",
        &rect(80.30, 15.80, 82.20, 17.40),
        ALWAYS,
        YearCe(1753.),
    ),
    // Siam took Martaban from the Taungoo in 1595, for twenty years.
    (
        "Taungoo",
        &rect(97.20, 15.50, 98.40, 17.00),
        YearCe(1595.),
        YearCe(1615.),
    ),
    // The Ottomans never held Morocco, and Russia took the Crimea in 1783.
    (
        "Ottoman",
        &rect(-13.50, 27.50, -2.00, 36.00),
        ALWAYS,
        YearCe::INFINITY,
    ),
    (
        "Russian Empire",
        &rect(32.40, 44.30, 36.70, 46.10),
        ALWAYS,
        YearCe(1783.),
    ),
    // Clive's men took Masulipatam from the French in 1759; Madras had had a factory there.
    (
        "Madras Presidency",
        &rect(80.30, 15.80, 82.20, 17.40),
        ALWAYS,
        YearCe(1759.),
    ),
    // Golkonda and Telangana belonged to the Bahmani and Qutb Shahi sultans, north of the Krishna.
    (
        "Vijayanagara",
        &rect(77.5, 16.8, 80.5, 18.8),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Bayezid I took Kayseri and the Eretnid lands only in 1398.
    (
        "Ottoman",
        &rect(33.5, 37.5, 40.5, 40.8),
        ALWAYS,
        YearCe(1398.),
    ),
    // The Ghurids took Khorasan and northern India, never Kerman or Hormuz.
    (
        "Ghurid",
        &rect(55.5, 26.0, 60.0, 31.5),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // The Marwanids held Amid (Diyarbakır) from 983 until the Seljuks took it in 1085.
    (
        "Byzantine",
        &rect(39.5, 37.3, 41.8, 38.6),
        YearCe(983.),
        YearCe::INFINITY,
    ),
    // Naresuan raided Pegu and besieged Toungoo in 1600 but withdrew; Ayutthaya held only Martaban
    // and Tenasserim.
    (
        "Ayutthaya",
        &rect(95.0, 16.5, 97.1, 19.6),
        ALWAYS,
        YearCe::INFINITY,
    ),
    // Gao had broken free of Mali well before 1450, after the Tuareg took Timbuktu in 1433.
    (
        "Mali",
        &rect(-1.5, 15.0, 2.5, 17.8),
        YearCe(1430.),
        YearCe::INFINITY,
    ),
    // Lan Na expelled the Burmese Taungoo garrison from Chiang Mai in 1727.
    (
        "Taungoo",
        &rect(98.4, 18.2, 99.6, 19.5),
        YearCe(1727.),
        YearCe::INFINITY,
    ),
    // Abu Sa'id Uthman II restored Zayyanid rule in Tlemcen from 1348 to 1352 between the two
    // Marinid occupations.
    (
        "Marinid",
        &rect(-2.0, 34.4, -0.5, 35.4),
        YearCe(1348.),
        YearCe(1352.),
    ),
];

const ALWAYS: YearCe = YearCe(f64::NEG_INFINITY);
const EVERYWHERE: [[f64; 2]; 4] = rect(-180.0, -90.0, 180.0, 90.0);

/// Whether a border or a region that gives `who` this place in `year` is wrong.
pub(super) fn denied(who: &str, lon: f64, lat: f64, year: YearCe) -> bool {
    DENIED.iter().any(|&(name, outline, from, until)| {
        who.starts_with(name) && from <= year && year < until && inside(outline, lon, lat)
    })
}

/// Every dated row of this module's tables, for the check that a stop shows it: name, from, until.
#[cfg(test)]
pub(super) fn dated_rows() -> Vec<(String, YearCe, YearCe)> {
    DENIED.iter().map(|d| (d.0.to_owned(), d.2, d.3)).collect()
}
