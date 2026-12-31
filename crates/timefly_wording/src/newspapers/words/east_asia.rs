//! Headlines in Chinese, Japanese, Korean, Thai, Vietnamese and Indonesian. Those that would
//! break in the middle of a word say where their lines start.

use super::super::Press;

pub(super) const CHINESE_SIMPLIFIED: Press = Press {
    from: 1875,
    names: ["苍蝇日报", "嗡嗡报"],
    headlines: [
        (0, "大爷遛鸟\n鸟遛大爷"), // Old man walks his bird, bird walks the old man
        (1955, "熊猫第一天上班\n就睡着了"), // Panda falls asleep on first day at work
        (0, "他说马上到\n明年才到"), // He said right away, arrived next year
        (0, "兔子又输给乌龟"),     // Hare loses to tortoise again
        (1995, "广场舞太响\n月亮搬家"), // Square dancing too loud, the moon moves out
        (0, "饺子下锅\n集体潜逃"), // Dumplings put in the pot, all escape together
        (0, "鱼上钩了\n钓鱼的掉下去了"), // The fish bit, the angler fell in
        (0, "豆腐砸伤石头"),       // Tofu injures rock
        (0, "公鸡睡过头\n太阳迟到"), // Rooster oversleeps, the sun is late
        (0, "会说话的狗：\n无可奉告"), // Talking dog: No comment
        (0, "蜻蜓凭空出现\n大爷擦了擦眼镜"), // Dragonfly appears out of thin air, old man wipes his glasses
        (0, "蜻蜓当众消失\n警方只找到风"),   // Dragonfly vanishes in public, police find only wind
        (0, "眨了一下眼\n蜻蜓不见了"),       // One blink, and the dragonfly is gone
        (0, "蜻蜓点水\n水还在蜻蜓没了"), // Dragonfly touches the water (a saying): water still there, dragonfly gone
    ],
};

pub(super) const CHINESE_TRADITIONAL: Press = Press {
    from: 1875,
    names: ["蒼蠅日報", "嗡嗡報"],
    headlines: [
        (1980, "貓咪當店長\n業績第一"), // Cat becomes shop manager, best sales of all
        (0, "他說快到了\n其實還沒出門"), // He said almost there, had not left home
        (0, "龜兔再賽\n兔子又睡著了"),  // Tortoise and hare race again, hare asleep again
        (0, "鄰居太吵\n鬼搬走了"),      // Neighbors too noisy, the ghost moved out
        (0, "豬上屋頂\n不肯下來"),      // Pig on the roof, will not come down
        (0, "帶了雨傘\n雨就停了"),      // Brought an umbrella, the rain stopped
        (0, "包子露餡\n全店道歉"), // Bun gives itself away (its filling shows), shop apologizes
        (0, "月餅太硬\n月亮缺角"), // Mooncake too hard, the moon is chipped
        (0, "公雞睡過頭\n太陽遲到"), // Rooster oversleeps, the sun is late
        (0, "會說話的狗：\n無可奉告"), // Talking dog: No comment
        (0, "蜻蜓憑空出現\n貓咪假裝沒看到"), // Dragonfly appears out of thin air, cat pretends not to have seen
        (0, "蜻蜓瞬間消失\n魔術師否認"),     // Dragonfly vanishes in an instant, magician denies it
        (0, "全村看見蜻蜓消失\n只有村長眨眼"), // Whole village sees dragonfly vanish, only the headman blinked
        (0, "蜻蜓忽然不見\n鬼說不是他"),       // Dragonfly suddenly gone, ghost says it was not him
    ],
};

pub(super) const JAPANESE: Press = Press {
    from: 1880,
    names: ["日刊ハエ新聞", "ブンブン"],
    headlines: [
        (1955, "電車が一分遅れ\n全国に謝罪"), // Train one minute late, apology to the whole country
        (0, "タヌキ\n葉っぱで支払う"),        // Raccoon dog pays with leaves
        (1990, "猫が駅長に就任\nすぐ昼寝"),   // Cat becomes stationmaster, naps at once
        (0, "河童\n川に流される"),            // Water imp swept away by the river (a saying)
        (0, "雪女\nこたつで溶ける"),          // Snow woman melts at the heated table
        (0, "鹿\nせんべいの値上げに抗議"),    // Deer protest the price of crackers
        (0, "サル\n温泉から出てこない"),      // Monkey will not come out of the hot spring
        (0, "うなぎ\nつかんだ人を離さず"),    // Eel will not let go of the man who grabbed it
        (0, "鬼\n豆まきの豆を完食"),          // Demon eats all the beans thrown to drive him out
        (0, "しゃべる犬\n「何も言えない」"),  // Talking dog: I can't say anything
        (0, "トンボ忽然と消える\n忍者は関与を否定"), // Dragonfly suddenly vanishes, ninja deny involvement
        (0, "トンボ空中から出現\n猫だけ気づく"), // Dragonfly appears out of midair, only the cat notices
        (0, "目の前でトンボ消失\nタヌキに疑い"), // Dragonfly vanishes before their eyes, raccoon dog suspected
        (0, "トンボ消える\n回した指だけ残る"), // Dragonfly vanishes, only the twirled finger is left (twirling one is said to catch it)
    ],
};

pub(super) const KOREAN: Press = Press {
    from: 1898,
    names: ["아침 파리", "윙윙"],
    headlines: [
        (0, "호랑이, 곶감이\n무서워 이사"), // Tiger moves house, scared of dried persimmons (a folk tale)
        (0, "토끼 또 낮잠\n거북이 또 우승"), // Hare naps again, tortoise wins again
        (0, "너무 익은 김치\n제 발로 걸어 나와"), // Overripe kimchi walks out on its own feet
        (0, "까치, 반가운\n손님 주소 착각"), // Magpie gets welcome guest's address wrong
        (0, "도깨비, 방망이\n두고 외출"),   // Goblin goes out without his magic club
        (0, "금방 온다더니\n아직 이불 속"), // Said he'd be right there, still under the covers
        (0, "할머니 “밥 먹었니”\n백만 번 돌파"), // Grandma's Have you eaten? passes one million
        (0, "닭이 늦잠\n해도 지각"),        // Rooster oversleeps, the sun is late too
        (0, "떡 하나 줬더니\n호랑이가 둘"), // Gave a tiger a rice cake, now there are two (a folk tale)
        (0, "말하는 개\n“할 말 없다”"),     // Talking dog: Nothing to say
        (0, "잠자리 불쑥 나타나\n호랑이도 깜짝"), // Dragonfly pops up, even the tiger jumps
        (0, "눈앞에서 사라진 잠자리\n도깨비 “난 아냐”"), // Dragonfly vanishes before their eyes, goblin: Not me
        (0, "눈 깜빡하니\n잠자리가 없다"),               // One blink, and the dragonfly is gone
        (0, "잠자리 사라져\n온 동네 잠 설쳐"), // Dragonfly (or bed) vanishes, whole neighborhood sleeps badly
    ],
};

pub(super) const THAI: Press = Press {
    from: 1900,
    names: ["แมลงวันรายวัน", "หึ่งหึ่ง"],
    headlines: [
        (0, "ช้างเข้าร้าน\nขอส้มตำไม่เผ็ด"), // Elephant walks into a restaurant, wants papaya salad not spicy
        (0, "ลิงขโมยกล้วย\nแล้วทอนเงินให้"), // Monkey steals bananas, then gives change
        (0, "บอกว่าใกล้ถึงแล้ว\nแต่ยังไม่ตื่น"), // Said almost there, but is still asleep
        (0, "ผีย้ายบ้าน\nเพื่อนบ้านเสียงดัง"), // Ghost moves house: noisy neighbors
        (0, "แมวนอนทับข่าว\nวันนี้จึงไม่มีข่าว"), // Cat is lying on the news, so there is none today
        (0, "ควายชนะหมากรุก\nเจ้าของขอแก้มือ"), // Buffalo wins at chess, owner wants a rematch
        (0, "ฝนตกเฉพาะ\nบ้านที่ตากผ้า"),   // Rain falls only on houses with laundry out
        (0, "ไก่ตื่นสาย\nพระอาทิตย์รอ"),    // Rooster wakes late, the sun waits
        (0, "จระเข้ยิ้ม\nหมอฟันวิ่งหนี"),     // Crocodile smiles, dentist runs away
        (0, "หมาพูดได้\nแต่ไม่อยากพูด"),    // Dog can talk, but does not want to
        (0, "แมลงปอโผล่จากอากาศ\nแมวยังไม่ตื่น"), // Dragonfly pops out of the air, cat still asleep
        (0, "แมลงปอหายต่อหน้า\nผีบอกไม่เกี่ยว"), // Dragonfly vanishes before their faces, ghost says it had no part in it
        (0, "กะพริบตาทีเดียว\nแมลงปอหายไปแล้ว"), // One blink, and the dragonfly is gone
        (0, "ช้างเห็นแมลงปอหาย\nช้างไม่เคยลืม"), // Elephant saw the dragonfly vanish, elephants never forget
    ],
};

pub(super) const VIETNAMESE: Press = Press {
    from: 1910,
    names: ["RUỒI BUỔI SÁNG", "VO VE"],
    headlines: [
        (0, "Trâu đi chợ, mặc cả giỏi hơn chủ"), // Buffalo goes to market, haggles better than its owner
        (0, "Cóc kiện trời, trời mưa ngay"),     // Toad sues heaven, it rains at once (a folk tale)
        (0, "Bảo «sắp đến rồi», vẫn chưa ra khỏi nhà"), // Said almost there, had not left home
        (0, "Gà gáy muộn, mặt trời xin lỗi"),    // Rooster crows late, the sun apologizes
        (0, "Mèo trông cá, cá biến mất"),        // Cat minds the fish, the fish vanishes
        (1920, "Phở nguội, cả phố buồn"),        // Cold noodle soup, whole street sad
        (0, "Rùa lại thắng, thỏ đòi đua lần ba"), // Tortoise wins again, hare wants a third race
        (0, "Cá cắn câu rồi kéo luôn người câu"), // Fish takes the hook, then the angler too
        (0, "Vịt lạc đường, vào nhà dân hỏi thăm"), // Lost duck goes into a house to ask the way
        (0, "Chó biết nói: «Không bình luận»"),  // Talking dog: No comment
        (0, "Chuồn chuồn chuồn mất ngay trước mắt"), // Dragonfly slips away right before their eyes (its name sounds like slip, slip)
        (0, "Chuồn chuồn biến mất, chẳng ai biết có mưa không"), // Dragonfly vanishes, nobody knows if it will rain (a saying tells by how high they fly)
        (0, "Chuồn chuồn bỗng hiện ra, trâu giật mình"), // Dragonfly suddenly appears, buffalo startled
        (0, "Cả chợ thấy chuồn chuồn biến mất, trừ con mèo"), // Whole market sees dragonfly vanish, except the cat
    ],
};

pub(super) const INDONESIAN: Press = Press {
    from: 1900,
    names: ["LALAT PAGI", "NGIIING!"],
    headlines: [
        (0, "Kancil menipu buaya lagi; buaya pasrah"), // Mouse-deer tricks crocodile again; crocodile gives up
        (0, "Katanya sudah di jalan, ternyata masih mandi"), // Said on my way, was still in the bath
        (1980, "Kambing naik ojek, minta helm"), // Goat takes a motorcycle taxi, asks for a helmet
        (0, "Monyet mengembalikan mangga, minta ganti"), // Monkey returns mango, wants another
        (0, "Ayam kesiangan, matahari menunggu"), // Rooster oversleeps, the sun waits
        (0, "Hantu pindah rumah: tetangga terlalu berisik"), // Ghost moves house: neighbors too noisy
        (0, "Durian jatuh, seluruh kampung datang"),         // Durian falls, whole village comes
        (0, "Kucing tidur di warung, diangkat jadi bos"), // Cat sleeps in the food stall, is made boss
        (0, "Hujan turun begitu jemuran digantung"), // Rain falls as soon as the laundry is hung
        (0, "Anjing yang bisa bicara memilih diam"), // The dog that can talk chooses silence
        (0, "Capung muncul entah dari mana, minta kopi"), // Dragonfly appears from who knows where, asks for coffee
        (0, "Capung lenyap di depan mata; hantu membantah"), // Dragonfly vanishes before their eyes; ghost denies it
        (0, "Sekampung lihat capung hilang, kecuali yang berkedip"), // Whole village saw dragonfly vanish, except those who blinked
        (0, "Kancil bersumpah capung hilang; buaya tak percaya"), // Mouse-deer swears the dragonfly vanished; crocodile does not believe it
    ],
};
