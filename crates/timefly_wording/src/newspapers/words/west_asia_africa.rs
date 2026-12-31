//! Headlines in Arabic, Persian, Hindi, Bengali and Swahili.

use super::super::Press;

pub(super) const ARABIC: Press = Press {
    from: 1875,
    names: ["الذبابة اليومية", "طنين"],
    headlines: [
        (0, "جحا يبيع حماره ثم يشتريه"), // Juha sells his donkey, then buys it
        (0, "جمل يرفض العمل يوم الأحد"),  // Camel refuses to work on Sunday
        (0, "قال «خمس دقائق» وعاد بعد العيد"), // Said five minutes, came back after the holiday
        (0, "قطة تفتح دكانا وتنام فيه"), // Cat opens a shop and sleeps in it
        (0, "حمار يفوز في نقاش مع صاحبه"), // Donkey wins an argument with its owner
        (0, "الجدة بعد الطبق السابع: لم تأكل شيئا"), // Grandma after the seventh plate: You have eaten nothing
        (0, "مارد المصباح يطلب إجازة"),              // Genie of the lamp asks for a vacation
        (0, "انتهت القهوة وبقي الضيوف"), // The coffee is gone and the guests are still here
        (0, "ببغاء يفشي أسرار الحي كله"), // Parrot gives away the whole district's secrets
        (0, "الكلب المتكلم:\nلا تعليق"),  // The talking dog: No comment
        (0, "يعسوب يظهر من العدم ويشرب القهوة"), // Dragonfly appears from nothing and drinks the coffee
        (0, "يعسوب يختفي أمام عيون السوق كله"), // Dragonfly vanishes before the eyes of the whole market
        (0, "جحا: رأيت اليعسوب يختفي، واسألوا حماري"), // Juha: I saw the dragonfly vanish, ask my donkey
        (0, "اختفى اليعسوب، ومارد المصباح ينفي"), // The dragonfly has vanished, and the genie of the lamp denies it
    ],
};

pub(super) const PERSIAN: Press = Press {
    from: 1900,
    names: ["مگس بامدادی", "وزوز"],
    headlines: [
        (0, "ملا خرش را پیدا کرد؛ سوارش بود"), // The Mullah found his donkey; he was riding it
        (0, "تعارف سه روز طول کشید؛ غذا سرد شد"), // The polite refusals lasted three days; the food got cold
        (0, "گربه روی قالی خوابید؛ قالی فروخته نشد"), // Cat slept on the carpet; the carpet was not sold
        (0, "گفت پنج دقیقه دیگر؛ نوروز رسید"),        // Said five more minutes; New Year arrived
        (0, "دزد آمد و فقط پلو را برد"),              // A thief came and took only the rice
        (0, "شتر روی پشت بام پیدا شد"),               // Camel found on the roof (Rumi's tale)
        (0, "مادربزرگ: هنوز چیزی نخوردی"),            // Grandma: You still have not eaten anything
        (0, "غول چراغ مرخصی خواست"),                  // The genie of the lamp asked for time off
        (0, "چای تمام شد؛ مهمان ماند"),               // The tea ran out; the guest stayed
        (0, "سگ سخنگو: حرفی ندارم"),                  // The talking dog: I have nothing to say
        (0, "سنجاقک از غیب رسید؛ چای آوردند"), // Dragonfly came out of nowhere; tea was brought
        (0, "سنجاقک جلوی چشم همه غیب شد؛ گربه خواب بود"), // Dragonfly vanished before everyone's eyes; the cat was asleep
        (0, "پلک زد و سنجاقک رفت؛ مهمان ماند"), // He blinked and the dragonfly was gone; the guest stayed
        (0, "سنجاقک ناپدید شد؛ غول چراغ خبر ندارد"), // Dragonfly disappeared; the genie of the lamp knows nothing
    ],
};

pub(super) const HINDI: Press = Press {
    from: 1880,
    names: ["दैनिक मक्खी", "भिन भिन"],
    headlines: [
        (0, "गाय ने रास्ता रोका, सबने नमस्ते किया"), // Cow blocked the road, everyone greeted her
        (0, "बंदर चश्मा ले गया, अब अखबार पढ़ता है"), // Monkey took the glasses, now reads the paper
        (0, "पाँच मिनट बोला, अगले साल आया"),      // Said five minutes, came next year
        (0, "चाय खत्म,\nबैठक भंग"),                // Tea finished, meeting dissolved
        (0, "मौसी ने शादी तय की, दूल्हा बेखबर"),    // Auntie arranged the wedding, groom has no idea
        (0, "आम के पेड़ पर पूरा स्कूल मिला"),         // Whole school found up a mango tree
        (0, "हाथी दुकान में घुसा, उधार माँगा"),      // Elephant walked into the shop, asked for credit
        (1900, "रेल समय पर आई, यात्री घर पर थे"),  // Train came on time, passengers were at home
        (0, "भूत ने घर छोड़ा: पड़ोसी शोर करते हैं"),   // Ghost left the house: the neighbors are noisy
        (0, "बोलने वाला कुत्ता चुप है"),             // The talking dog is silent
        (0, "व्याध पतंग हवा से निकला, चाय माँगी"),  // Dragonfly came out of the air, asked for tea
        (0, "आँखों के सामने व्याध पतंग गायब, बंदर पर शक"), // Dragonfly gone before their eyes, monkey suspected
        (0, "पलक झपकी, व्याध पतंग गायब; गाय वहीं खड़ी"), // One blink and the dragonfly was gone; the cow still stands there
        (0, "व्याध पतंग गायब हुआ, मौसी को पहले से पता था"), // Dragonfly vanished, Auntie knew beforehand
    ],
};

pub(super) const BENGALI: Press = Press {
    from: 1870,
    names: ["দৈনিক মাছি", "ভনভন"],
    headlines: [
        (0, "ইলিশ পালাল, সঙ্গে সর্ষেও"), // The hilsa fish ran away, and the mustard with it
        (0, "আড্ডা শেষ হল তিন দিন পর"), // The chat ended after three days
        (0, "বেড়াল মাছ পাহারা দিল, মাছ নেই"), // Cat guarded the fish, the fish is gone
        (0, "ভূত ভাড়া দেয়নি, মালিক ভয়ে চুপ"), // Ghost has not paid rent, landlord too scared to ask
        (0, "ছাতা আনতেই বৃষ্টি থামল"),    // Rain stopped as soon as the umbrella came
        (0, "রসগোল্লা গড়িয়ে নদীতে"),   // Sweet dumpling rolls into the river
        (0, "দাদু ঘুমিয়ে তর্কে জিতলেন"), // Grandpa won the argument asleep
        (0, "বাঘ নৌকায় উঠে ভাড়া দিল"),   // Tiger boarded the boat and paid the fare
        (0, "পাঁচ মিনিট বলে গেল, এক বছর পর এল"), // Left for five minutes, came back a year later
        (0, "কথা বলা কুকুর কিছু বলবে না"), // The talking dog will not say anything
        (0, "ফড়িং হঠাৎ হাজির, চা চাইল"), // Dragonfly suddenly turned up, asked for tea
        (0, "চোখের সামনে ফড়িং উধাও, বেড়াল নির্দোষ"), // Dragonfly gone before their eyes, cat innocent
        (0, "ফড়িং উধাও, আড্ডায় তিন দিন তর্ক"), // Dragonfly gone, three days of argument over tea
        (0, "দাদু দেখলেন ফড়িং মিলিয়ে গেল, চশমা ছাড়াই"), // Grandpa saw the dragonfly melt away, without his glasses
    ],
};

pub(super) const SWAHILI: Press = Press {
    from: 1930,
    names: ["NZI WA KILA SIKU", "ZZZZ!"],
    headlines: [
        (0, "Mbuzi apanda basi na kulipa nauli"), // Goat boards the bus and pays the fare
        (0, "Nyani arudisha embe, adai pesa zake"), // Baboon returns the mango, wants his money back
        (0, "Sungura amshinda tembo kwa maneno"),   // Hare beats elephant with words
        (0, "Alisema «nakuja», akafika mwaka uliofuata"), // Said I'm coming, arrived the following year
        (0, "Kiboko akataa kutoka bwawani"),              // Hippo refuses to leave the pool
        (0, "Jogoo alala, jua lachelewa"),                // Rooster sleeps in, the sun is late
        (0, "Fisi acheka, hajui kwa nini"),               // Hyena laughs, does not know why
        (0, "Chai yaisha, mkutano wavunjika"),            // Tea runs out, meeting breaks up
        (0, "Twiga achungulia ghorofani, aomba chai"),    // Giraffe looks in upstairs, asks for tea
        (0, "Mbwa anayeongea: «Sina la kusema»"),         // Talking dog: I have nothing to say
        (0, "Kereng'ende atokea ghafla; kiboko ashtuka"), // Dragonfly appears suddenly; hippo is startled
        (0, "Kereng'ende atoweka mbele ya macho ya soko zima"), // Dragonfly vanishes before the eyes of the whole market
        (0, "Mbuzi aliona kereng'ende akitoweka, hasemi"), // Goat saw the dragonfly vanish, is not talking
        (0, "Kereng'ende aja na kutoweka; fisi acheka tena"), // Dragonfly comes and vanishes; hyena laughs again
    ],
};
