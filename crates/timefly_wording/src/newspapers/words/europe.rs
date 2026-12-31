//! Headlines in Finnish, Hungarian, Greek and Turkish.

use super::super::Press;

pub(super) const FINNISH: Press = Press {
    from: 1850,
    names: ["AAMUKÄRPÄNEN", "SURRR!"],
    headlines: [
        (0, "Mies sanoi päivää; naapuri muutti pois"), // Man said hello; neighbor moved away
        (1950, "Sauna oli liian kuuma, väittää turisti"), // Sauna was too hot, claims tourist
        (0, "Hirvi jonotti kahden metrin päässä muista"), // Moose queued two meters from everyone else
        (0, "Kesä peruttu lumen vuoksi"),                 // Summer canceled because of snow
        (0, "Hyttynen vei miehen, palautti heti"), // Mosquito carried man off, returned him at once
        (1880, "Kahvi loppui: kansa kokoontui torille"), // Coffee ran out: the people gathered in the square
        (0, "Karhu heräsi, katsoi ulos ja nukahti"), // Bear woke up, looked outside and went back to sleep
        (0, "Järvi hukassa; löytyi tuhat muuta"),    // Lake lost; a thousand others found
        (0, "Kaksi ihmistä samalla penkillä: asia tutkitaan"), // Two people on the same bench: matter being looked into
        (0, "Puhuva koira on mieluummin hiljaa"),              // Talking dog would rather be quiet
    ],
};

pub(super) const HUNGARIAN: Press = Press {
    from: 1861,
    names: ["REGGELI LÉGY", "ZÜMMM!"],
    headlines: [
        (0, "Elfogyott a paprika: gyász a faluban"), // Out of paprika: village in mourning
        (0, "A kutya ugatott, a karaván megállt"), // The dog barked, the caravan stopped (a saying has it go on)
        (0, "Megszökött a gulyás a bográcsból"),   // The goulash escaped from the kettle
        (0, "Nagymama szerint mindenki túl sovány"), // Everyone is too thin, says grandma
        (0, "Elaludt a kakas, késett a nap"),      // Rooster overslept, the sun was late
        (0, "A sárkány elvesztette a hetedik fejét"), // The dragon has lost his seventh head
        (0, "Visszahozta a létrát a szomszéd: gyanús"), // Neighbor brought back the ladder: suspicious
        (0, "Akkorát táncoltak, hogy kidőlt a csárda"), // They danced so hard that the inn fell down
        (0, "A ló elszaladt, a kocsis utána küldte a számlát"), // The horse ran away, the driver sent the bill after it
        (0, "A beszélő kutya nem nyilatkozik"), // The talking dog makes no statement
    ],
};

pub(super) const GREEK: Press = Press {
    from: 1850,
    names: ["Η ΠΡΩΙΝΗ ΜΥΓΑ", "ΖΖΖΖ!"],
    headlines: [
        (0, "Είπε «σε πέντε λεπτά» και ήρθε το Πάσχα"), // Said in five minutes and came at Easter
        (0, "Κατσίκα στη στέγη ζητά θέα στη θάλασσα"),  // Goat on the roof wants a sea view
        (0, "Χταπόδι κέρδισε στο τάβλι με οκτώ χέρια"), // Octopus won at backgammon with eight hands
        (0, "Γιαγιά: «Δεν έφαγες τίποτα» μετά από έξι πιάτα"), // Grandma: You have eaten nothing, after six plates
        (0, "Ο Δίας ζητά συγγνώμη για τη βροχή"),              // Zeus apologizes for the rain
        (0, "Πέταξε ο γάιδαρος· το είδε όλο το χωριό"), // The donkey flew; the whole village saw it (a saying)
        (0, "Ένας καφές κράτησε τρεις μέρες"),          // One coffee lasted three days
        (0, "Ο Μινώταυρος χάθηκε στον λαβύρινθο"),      // The Minotaur got lost in the labyrinth
        (0, "Γάτα εξελέγη δήμαρχος και κοιμάται"),      // Cat was elected mayor and is asleep
        (0, "Ο σκύλος που μιλά δεν σχολιάζει"),         // The talking dog does not comment
    ],
};

pub(super) const TURKISH: Press = Press {
    from: 1928,
    names: ["SABAH SİNEĞİ", "VIZZZ!"],
    headlines: [
        (0, "Hoca eşeğe düz bindi, herkes şaşırdı"), // The Hodja rode his donkey facing forward, everyone amazed
        (0, "Göl maya tuttu: yoğurt bedava"), // The lake has turned: free yogurt (the Hodja's joke)
        (0, "Kedi dükkânı devraldı, uyuyor"), // Cat took over the shop, is asleep
        (0, "Martı simidi kaptı, çay istedi"), // Seagull grabbed the bread ring, asked for tea
        (0, "«Beş dakikaya geliyorum» dedi, bayramda geldi"), // Said I'll be there in five minutes, came at the holiday
        (0, "Çay bitti, toplantı dağıldı"), // The tea ran out, the meeting broke up
        (0, "Komşu tabağı boş geri verdi: mahalle şokta"), // Neighbor gave the plate back empty: district in shock
        (0, "Deve hendeği atladı, kimse inanmadı"), // The camel jumped the ditch, nobody believed it (a saying)
        (0, "Kazan doğurdu, ikizler sağlıklı"), // The cauldron gave birth, the twins are well (the Hodja's joke)
        (0, "Konuşan köpek: «Yorum yok»"),      // Talking dog: No comment
    ],
};
