//! Headlines in Polish, Czech, Slovak, Croatian, Bulgarian, Ukrainian and Russian.

use super::super::Press;

pub(super) const POLISH: Press = Press {
    from: 1770,
    names: ["MUCHA CODZIENNA", "BZYK!"],
    headlines: [
        (0, "Bocian pomylił adres; dziecko zadowolone"), // Stork got the address wrong; the baby is happy
        (0, "Smok zjadł owcę i prosi o przepis"), // Dragon ate the sheep and asks for the recipe
        (0, "Pieróg uciekł z garnka: trwa obława"), // Dumpling escaped from the pot: manhunt on
        (0, "Babcia nakarmiła armię; zostało na jutro"), // Grandma fed an army; there is some left for tomorrow
        (0, "Żubr wszedł na pocztę i nie chce wyjść"), // Bison walked into the post office and will not leave
        (0, "Kogut zaspał, cała wieś spóźniona"),      // Rooster overslept, whole village late
        (0, "Pies mówi ludzkim głosem, ale tylko w Wigilię"), // Dog talks like a person, but only on Christmas Eve
        (0, "Kiszony ogórek wygrał wybory"),                  // Pickled cucumber won the election
        (1900, "Pociąg przyjechał za wcześnie i przeprosił"), // Train came too early and apologized
        (0, "Sąsiad oddał drabinę; policja bada sprawę"), // Neighbor gave back the ladder; police are looking into it
    ],
};

pub(super) const CZECH: Press = Press {
    from: 1861,
    names: ["RANNÍ MOUCHA", "BZZZ!"],
    headlines: [
        (0, "Krtek rozkopal náměstí, dostal medaili"), // Mole dug up the square, got a medal
        (0, "Pivo došlo: vyhlášen smutek"),            // Out of beer: mourning declared
        (0, "Vodník vytopil sousedy"),                 // Water sprite flooded the neighbors
        (0, "Houbař našel houbu větší než les"), // Mushroom picker found a mushroom bigger than the forest
        (1920, "Kapr utekl z vany den před Vánocemi"), // Carp escaped from the bathtub the day before Christmas
        (0, "Knedlík se kutálel až do Brna"),          // Dumpling rolled all the way to Brno
        (0, "Golem si zapomněl klíče"),                // The Golem forgot his keys
        (0, "Jablko padlo daleko od stromu"),          // Apple fell far from the tree
        (0, "Soused vrátil žebřík, ulice v šoku"), // Neighbor returned the ladder, street in shock
        (0, "Mluvící pes odmítl vypovídat"),       // Talking dog refused to testify
    ],
};

pub(super) const SLOVAK: Press = Press {
    from: 1919,
    names: ["RANNÁ MUCHA", "BZZZ!"],
    headlines: [
        (0, "Medveď zišiel do dediny na halušky"), // Bear came down to the village for dumplings
        (0, "Bača stratil ovcu a našiel dve"),     // Shepherd lost a sheep and found two
        (0, "Sneh v januári všetkých prekvapil"),  // Snow in January surprised everyone
        (0, "Vodník sa sťažuje na vlhko"),         // Water sprite complains about the damp
        (0, "Babka porazila draka varechou"),      // Granny beat the dragon with a wooden spoon
        (0, "Kohút zaspal, slnko počkalo"),        // Rooster overslept, the sun waited
        (0, "Turista vyšiel na kopec a zabudol prečo"), // Hiker climbed the hill and forgot why
        (0, "Bryndza ušla z pivnice po vlastných"), // Sheep cheese left the cellar on its own feet
        (0, "Vlak prišiel načas, kronikár omdlel"), // Train came on time, town chronicler fainted
        (0, "Hovoriaci pes to nechce komentovať"), // Talking dog does not want to comment
    ],
};

pub(super) const CROATIAN: Press = Press {
    from: 1861,
    names: ["JUTARNJA MUHA", "BZZZ!"],
    headlines: [
        (0, "Propuh kriv za sve, tvrdi baka"), // The draft is to blame for everything, says grandma
        (0, "Magarac odbio poslušati, dobio plaću"), // Donkey refused to obey, got a salary
        (0, "Popio kavu za pet minuta: traže ga"), // Drank his coffee in five minutes: he is wanted
        (0, "Unuk rekao da nije gladan; baka u šoku"), // Grandson said he was not hungry; grandma in shock
        (0, "Galeb ukrao ribu i tražio limun"),        // Seagull stole the fish and asked for lemon
        (0, "Vjetar odnio krov; susjed zahvaljuje"),   // Wind took the roof; neighbor says thanks
        (0, "Koza na krovu traži bolji pogled"),       // Goat on the roof wants a better view
        (0, "Nitko više ne zna tko je počeo svađu"),   // Nobody remembers who started the quarrel
        (0, "Rekao «evo me odmah» prije tri dana"),    // Said here I come three days ago
        (0, "Pas koji govori traži odvjetnika"),       // The talking dog wants a lawyer
    ],
};

pub(super) const BULGARIAN: Press = Press {
    from: 1878,
    names: ["УТРИННА МУХА", "БЪЗЗЗ!"],
    headlines: [
        (0, "Баба Марта поиска отпуск"), // Granny March asked for a vacation
        (0, "Кимна с глава; никой не го разбра"), // He nodded; nobody understood him (a nod means no here)
        (0, "Магаре спечели спор със стопанина си"), // Donkey won an argument with its owner
        (0, "Киселото мляко избяга от гърнето"),  // The yogurt ran away from the pot
        (0, "Петелът се успа, слънцето почака"),  // Rooster overslept, the sun waited
        (0, "Съсед върна стълбата след 20 години"), // Neighbor returned the ladder after 20 years
        (0, "Мечката танцува, но иска заплата"),  // The bear dances, but wants a salary
        (0, "Кукерите изгониха зимата, тя се върна"), // Mummers chased winter away, it came back
        (0, "Доматът е плод; салатата протестира"), // The tomato is a fruit; the salad protests
        (0, "Говорещо куче отказа коментар"),     // Talking dog declined to comment
    ],
};

pub(super) const UKRAINIAN: Press = Press {
    from: 1917,
    names: ["РАНКОВА МУХА", "ДЗИЗЗЗ!"],
    headlines: [
        (0, "Вареник утік зі сметани"), // Dumpling escaped from the sour cream
        (0, "Кіт відмовився ловити мишей у вихідний"), // Cat refused to catch mice on its day off
        (0, "Жених отримав гарбуза і відкрив ферму"), // Suitor was given a pumpkin (a refusal) and started a farm
        (0, "Лелека помилився хатою"),                // Stork got the wrong house
        (0, "Кум позичив драбину й не злазить"), // Friend borrowed the ladder and will not come down
        (0, "Бабуся перемогла мороз компотом"),  // Grandma beat the frost with stewed fruit
        (0, "Ложка стоїть у борщі третій день"), // Spoon has been standing in the borscht for three days
        (0, "Півень проспав, сонце вибачилося"), // Rooster overslept, the sun apologized
        (0, "Сусід зайшов на хвилинку й лишився до весни"), // Neighbor dropped in for a minute and stayed till spring
        (0, "Пес, що говорить, просить тиші"),              // The talking dog asks for silence
    ],
};

pub(super) const RUSSIAN: Press = Press {
    from: 1800,
    names: ["УТРЕННЯЯ МУХА", "ЖУЖЖ!"],
    headlines: [
        (0, "Медведь сдал балалайку в ремонт"), // Bear took his balalaika to be repaired
        (1830, "Кот учёный ушёл с цепи погулять"), // The learned cat has left his chain for a stroll (Pushkin)
        (1935, "Баба-яга сменила ступу на метро"), // Baba Yaga gave up her mortar for the subway
        (0, "Щука исполнила желания и просит отпуск"), // The pike has granted the wishes and wants a vacation
        (0, "Самовар убежал вслед за молоком"),        // The samovar ran off after the milk
        (0, "Репку вытянули; репка недовольна"), // The turnip was pulled out; the turnip is not pleased
        (0, "Лето прошло в среду с двух до трёх"), // Summer was held on Wednesday from two to three
        (0, "Сосед вернул книгу; хозяин плачет"), // Neighbor returned the book; owner in tears
        (0, "Последний пельмень: переговоры продолжаются"), // The last dumpling: talks continue
        (0, "Говорящий пёс: «Мне никто не верил»"), // Talking dog: Nobody believed me
    ],
};
