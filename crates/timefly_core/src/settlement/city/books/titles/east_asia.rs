//! Titles in Chinese, Japanese, Korean and the languages of South-East Asia. A script without
//! spaces says where its lines break.

use super::super::Art::*;
use super::super::{Shelf, t};

pub(super) const CHINESE_SIMPLIFIED: Shelf = Shelf {
    titles: &[
        t(1522, "三锅演义", "罗罐中", Pot),
        t(1589, "水壶传", "施耐热", Teapot),
        t(1592, "西瓜记", "吴吃恩", Watermelon),
        t(1791, "红薯梦", "曹雪芹菜", Potato),
        t(1921, "阿Q正餐", "鲁面", Noodles),
        t(1936, "骆驼粽子", "老蛇", Camel),
    ],
};

pub(super) const CHINESE_TRADITIONAL: Shelf = Shelf {
    titles: &[
        t(1250, "三隻鯨", "王應鱗", Whale),
        t(1592, "西柚記", "吳乘涼", Orange),
        t(1740, "聊齋誌蟻", "蒲鬆餅", Ant),
        t(1818, "鏡花猿", "李汝蕉", Monkey),
        t(1957, "燒鵝\n英雄傳", "金融", Duck),
        t(1960, "城南狗事", "林海汪", Dog),
    ],
};

pub(super) const JAPANESE: Shelf = Shelf {
    titles: &[
        t(1002, "枕投げ草子", "清少納豆", Pillow),
        t(1008, "玄米物語", "紫芋式部", Bowl),
        t(1702, "奥の\nかえる道", "松尾バナナ", Frog),
        t(1905, "吾輩は\n猫舌である", "夏目そうめん", Cat),
        t(1924, "注文の遅い\n料理店", "宮沢けんちん汁", Noodles),
        t(1948, "人参失格", "太宰おさつ", Carrot),
    ],
};

pub(super) const KOREAN: Shelf = Shelf {
    titles: &[
        t(1612, "홍길동\n전 부치기", "허기", Pancakes),
        t(1687, "구운 만두", "김만두", Dumplings),
        t(1750, "토끼 낮잠전", "작자 낮잠중", Rabbit),
        t(1924, "운수 졸린 날", "현진건빵", Moon),
        t(1936, "메밀국수\n불 무렵", "이호식", Noodles),
        t(1936, "닭날개", "이상한 닭", Hen),
    ],
};

pub(super) const THAI: Shelf = Shelf {
    titles: &[
        t(1700, "ขุนช้าง\nกินแตง", "กวีขี้เซา", Elephant),
        t(1807, "นิราศ\nเมืองแกง", "สุนทรหมู", Pot),
        t(1822, "พระอภัย\nมะนาว", "สุนทรหมู", Orange),
        t(1931, "ผู้ชนะ\nสิบจาน", "ยาขนม", Noodles),
        t(1936, "แมวเก่า", "ไม้ เมืองแมว", Cat),
        t(1937, "ข้างหลังครัว", "ศรีหิวข้าว", Spoon),
    ],
};

pub(super) const VIETNAMESE: Shelf = Shelf {
    titles: &[
        t(1750, "Trạng Lợn giảm cân", "Khuyết Danh Khuyết Cơm", Pig),
        t(1820, "Truyện Kiến", "Nguyễn Dưa", Ant),
        t(1854, "Lục Cơm Nguội", "Nguyễn Đình Chiên", Bowl),
        t(1936, "Số đói", "Vũ Trọng Phở", Noodles),
        t(1937, "Tắt bếp", "Ngô Nướng", Pot),
        t(1941, "Chí Mèo", "Nam Cá", Cat),
        t(1941, "Dế Mèn ngủ nướng ký", "Tô Hủ Tiếu", Beetle),
    ],
};

pub(super) const INDONESIAN: Shelf = Shelf {
    titles: &[
        t(1700, "Hikayat Hang Tahu", "Anonim Lapar", Bowl),
        t(1920, "Asap dan Sengsara", "Merari Segar", Sausage),
        t(1922, "Siti Nurbuaya", "Marah Melulu", Crocodile),
        t(1928, "Salah Suapan", "Abdul Manis", Noodles),
        t(1936, "Lapar Terkembang", "Sutan Takdir Alispisang", Banana),
        t(1943, "Aku Kucing", "Chairil Ngantuk", SleepyCat),
    ],
};
