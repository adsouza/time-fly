//! Titles in Arabic, Persian, Hindi, Bengali and Swahili.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const ARABIC: Shelf = Shelf {
    titles: &[
        t(750, "كليلة ودجاجة", "ابن المقفص", Hen),
        t(900, "ألف نومة ونومة", "شهرزاد النعسانة", Moon),
        t(1110, "مقامات الجمل", "الحريري النعسان", Dromedary),
        t(1933, "عودة البطيخ", "توفيق الجوعان", Watermelon),
        t(1956, "بين الفطيرتين", "نجيب محشي", Pie),
        t(1961, "اللص والقطط", "نجيب محشي", Kittens),
    ],
};

pub(super) const PERSIAN: Shelf = Shelf {
    titles: &[
        t(1010, "آش‌نامه", "فردوسی گرسنه", Bowl),
        t(1177, "منطق‌المرغ", "عطار مرغداری", Hen),
        t(1258, "گربه‌ستان", "سعدی خواب‌آلود", SleepyCat),
        t(1937, "بوف پرخور", "صادق حکایت", Owl),
        t(1968, "ماهی سیاه پرحرف", "صمد ماهی‌رنگی", Fish),
        t(1973, "دایی جان ناپلئونی", "ایرج شیرینی‌زاد", Cake),
    ],
};

pub(super) const HINDI: Shelf = Shelf {
    titles: &[
        t(300, "लंचतंत्र", "पंडित भूखा शर्मा", Bowl),
        t(1100, "बंदर पच्चीसी", "राजा केलाराम", Monkey),
        t(1888, "चटनीकांता", "देवकीनंदन खट्टी", Pot),
        t(1935, "चायशाला", "हरिवंश राय खर्राटे", Teacup),
        t(1936, "गोभीदान", "मुंशी प्याज़चंद", Cabbage),
        t(1968, "राग बकरी", "श्रीलाल सुस्त", Goat),
    ],
};

pub(super) const BENGALI: Shelf = Shelf {
    titles: &[
        t(1760, "গোপাল ভাঁড়ের গাধা", "ভাঁড়ার ঘর", Donkey),
        t(1865, "বিড়ালনন্দিনী", "বঙ্কিমচন্দ্র চা-টোপাধ্যায়", Cat),
        t(1907, "ঠাকুরমার ঝোল", "দক্ষিণারঞ্জন মাছমজুমদার", Fish),
        t(1910, "গরু", "রবি ঘুমঠাকুর", Cow),
        t(1917, "দেবহাঁস", "শরৎচন্দ্র চটপটিধ্যায়", Duck),
        t(1929, "পথের পাঁচ আলু", "বিভূতিভূষণ বেগুনপাধ্যায়", Potato),
    ],
};

pub(super) const SWAHILI: Shelf = Shelf {
    titles: &[
        t(1890, "Kobe Ashinda Tena", "Sungura Mchovu", Turtle),
        t(1915, "Abunuwasi na Punda Mjuaji", "Hekaya za Kale", Donkey),
        t(1928, "Alfu Chai na Chai", "Shehe Razadi", Teacup),
        t(1929, "Mashimo ya Panya Suleimani", "H. Raida Hagadi", Mouse),
        t(1952, "Adili na Ndizi Zake", "Shabani Roboti", Banana),
        t(1960, "Mzimu wa Watu wa Kulala", "Mohamed S. Usingizi", Moon),
    ],
};
