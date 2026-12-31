//! Headlines in Spanish, French, Portuguese, Italian and Romanian.

use super::super::Press;

pub(super) const SPAIN: Press = Press {
    from: 1770,
    names: ["LA MOSCA DIARIA", "¡ZUM ZUM!"],
    headlines: [
        (0, "Se echa la siesta y despierta en jueves"), // Man takes a nap, wakes up on Thursday
        (0, "Un toro torea al torero y sale a hombros"), // Bull fights the bullfighter, is carried out in triumph
        (0, "Baja un momento a por pan y vuelve en mayo"), // Pops out for bread, comes back in May
        (1850, "¿Tortilla con cebolla? Dimite el alcalde"), // Omelette with onion? Mayor resigns
        (0, "Gallina cruza la calle y no da explicaciones"), // Hen crosses the road, gives no explanation
        (0, "Un molino vence a un caballero y pide revancha"), // Windmill beats knight, wants a rematch
        (0, "Un burro aprueba el examen; su dueño, no"), // Donkey passes the exam; its owner does not
        (1960, "Cenan a las seis: eran turistas"),       // They dined at six: they were tourists
        (0, "El fantasma del castillo pide que llamen antes"), // Castle ghost asks people to knock first
        (0, "Perro parlante: «Sin comentarios»"),              // Talking dog: No comment
        (0, "Aparece una libélula de la nada y pide la vez"), // Dragonfly appears from nowhere, asks who is last in line
        (0, "Libélula se esfuma ante sus ojos: «Y sin vino»"), // Dragonfly vanishes before his eyes: And without wine
        (0, "Todos vieron la libélula, menos el que parpadeó"), // Everyone saw the dragonfly, except the one who blinked
        (0, "Una libélula se esfuma en la plaza y el toro aplaude"), // Dragonfly vanishes in the ring and the bull applauds
    ],
};

pub(super) const LATIN_AMERICA: Press = Press {
    from: 1830,
    names: ["EL MOSCO DIARIO", "¡BZZZ!"],
    headlines: [
        (0, "Llama escupe al alcalde y gana la elección"), // Llama spits at the mayor, wins the election
        (0, "Dijo «ahorita voy» y llegó diez años después"), // Said coming right now, arrived ten years later
        (0, "Perro callejero inaugura el mercado"),          // Stray dog opens the market
        (0, "Gallo canta a las tres; el barrio pide otra"), // Rooster sings at three; neighborhood wants an encore
        (1995, "El chupacabras se declara vegetariano"), // The goat-sucker says it is a vegetarian
        (0, "Abuela le gana un pleito al volcán"), // Grandmother wins lawsuit against the volcano
        (0, "Burro renuncia: «Yo también tengo sueños»"), // Donkey quits: I have dreams too
        (0, "Loro delata al ladrón y pide recompensa"), // Parrot names the thief, asks for the reward
        (1930, "Árbitro no vio nada, ni el estadio"),   // Referee saw nothing, not even the stadium
        (0, "Vaca cruza la frontera sin declarar la leche"), // Cow crosses the border without declaring the milk
        (0, "Libélula aparece de la nada y el loro lo niega"), // Dragonfly appears from nowhere and the parrot denies it
        (0, "Libélula se desvanece: «Ahorita vuelve», dice testigo"), // Dragonfly fades away: Back in a moment, says witness
        (0, "Abuela vio aparecer la libélula y le sirvió café"), // Grandmother saw the dragonfly appear and poured it coffee
        (1930, "Libélula desaparece en la cancha; culpan al árbitro"), // Dragonfly disappears on the pitch; referee blamed
    ],
};

pub(super) const FRANCE: Press = Press {
    from: 1777,
    names: ["LE MOUCHERON DU MATIN", "BZZZ !"],
    headlines: [
        (0, "L'escargot est arrivé : il était parti lundi"), // The snail has arrived: it left on Monday
        (1880, "Grève des grévistes : tout le monde travaille"), // Strikers on strike: everyone is working
        (1920, "Il rend sa baguette : elle était trop droite"), // He returns his baguette: it was too straight
        (0, "Un fromage s'évade ; on le suit à l'odeur"), // Cheese escapes; it is tracked by its smell
        (0, "Il dit bonjour à toute la ville : arrêté"), // He says hello to the whole town: arrested
        (0, "Un coq condamné pour tapage matinal"), // Rooster convicted of disturbing the morning
        (0, "Deux voisins sont d'accord : enquête ouverte"), // Two neighbors agree: inquiry opened
        (0, "Un pigeon critique la cuisine ; il a raison"), // Pigeon criticizes the cooking; it is right
        (0, "Le chien qui parle exige un déjeuner"),        // The talking dog demands lunch
        (1848, "Une vache élue maire au premier tour"),     // Cow elected mayor in the first round
        (0, "Une libellule surgit de nulle part, sans dire bonjour"), // Dragonfly appears from nowhere, without saying hello
        (
            0,
            "Une libellule disparaît sous ses yeux : il finit son fromage",
        ), // Dragonfly vanishes before his eyes: he finishes his cheese
        (0, "Libellule volatilisée : trois témoins, quatre versions"), // Dragonfly gone into thin air: three witnesses, four versions
        (1880, "La libellule a disparu :\nelle serait en grève"), // The dragonfly has vanished: it is said to be on strike
    ],
};

pub(super) const QUEBEC: Press = Press {
    from: 1800,
    names: ["LA MOUCHE NOIRE", "LE MARINGOUIN"],
    headlines: [
        (1970, "Un orignal entre au dépanneur et paie comptant"), // Moose walks into the corner store, pays cash
        (0, "L'été a eu lieu mardi"),                             // Summer took place on Tuesday
        (0, "Il pelletait depuis novembre : pas sa cour"), // He had been shoveling since November: not his yard
        (0, "Un castor refuse les plans du barrage"),      // Beaver rejects the plans for the dam
        (0, "Maringouin arrêté avec deux litres de sang"), // Mosquito arrested with two liters of blood
        (1965, "Poutine froide : le village en deuil"),    // Cold poutine: village in mourning
        (0, "Perdu dans la tempête, il était dans son salon"), // Lost in the storm, he was in his living room
        (0, "L'érable coule : on appelle le plombier"), // The maple is running: plumber called
        (1870, "Une oie manque le départ et prend le train"), // Goose misses the departure, takes the train
        (0, "Le chien qui parle parle trop"),                 // The talking dog talks too much
        (0, "Une libellule apparaît en plein mois de janvier"), // Dragonfly appears in the middle of January
        (0, "Une libellule disparaît ; les mouches noires restent"), // Dragonfly vanishes; the blackflies stay
        (0, "Libellule évaporée : l'orignal n'a rien vu"), // Dragonfly evaporated: the moose saw nothing
        (0, "Grand-mère voit surgir une libellule et met un couvert"), // Grandmother sees a dragonfly pop up and sets a place for it
    ],
};

pub(super) const PORTUGAL: Press = Press {
    from: 1810,
    names: ["A MOSCA DIÁRIA", "ZUMBIDO"],
    headlines: [
        (0, "Sardinha foge da brasa e pede asilo"), // Sardine flees the grill, asks for asylum
        (1880, "Descoberta a receita de bacalhau n.º 1002"), // Salt cod recipe no. 1002 discovered
        (0, "Galo de barro canta e acorda a aldeia"), // Clay rooster crows, wakes the village
        (1930, "Sai para um café e volta reformado"), // Goes out for a coffee, comes back retired
        (1901, "Elétrico sobe a colina e pede para descansar"), // Tram climbs the hill, asks for a rest
        (0, "Burro nega ser teimoso, e insiste"), // Donkey denies being stubborn, and insists
        (0, "Dom Sebastião atrasado; nevoeiro culpado"), // King Sebastian is late; fog to blame
        (0, "Gaivota rouba o almoço e deixa gorjeta"), // Seagull steals lunch, leaves a tip
        (0, "Vizinha sabe a notícia antes do jornal"), // Neighbor knows the news before the paper
        (0, "Cão falante prefere não comentar"),  // Talking dog prefers not to comment
        (0, "Libélula surge do nada à hora do café"), // Dragonfly appears from nowhere at coffee time
        (0, "Libélula desaparece à vista de todos; nevoeiro inocente"), // Dragonfly vanishes in plain sight; fog innocent
        (0, "Viu a libélula desaparecer; a vizinha já sabia"), // Saw the dragonfly vanish; the neighbor already knew
        (1850, "Libélula aparece e desaparece; o fado já tem letra"), // Dragonfly comes and goes; the fado already has its words
    ],
};

pub(super) const BRAZIL: Press = Press {
    from: 1830,
    names: ["O PERNILONGO", "ZUM-ZUM"],
    headlines: [
        (1950, "Capivara entra na piscina e ninguém reclama"), // Capybara gets in the pool, nobody complains
        (0, "Papagaio conta tudo e pede advogado"), // Parrot tells all, asks for a lawyer
        (0, "Saci compra um par de sapatos e devolve um"), // One-legged Saci buys a pair of shoes, returns one
        (0, "Disse «já estou chegando» e nem saiu de casa"), // Said almost there, had not left home
        (0, "Tucano entala o bico e perde a hora"),        // Toucan gets its beak stuck, runs late
        (1910, "Juiz apita, e o cachorro faz o gol"),      // Referee whistles, and the dog scores
        (0, "Vizinho devolve a escada; bairro chora"), // Neighbor returns the ladder; district in tears
        (0, "Chuva cai só em quem estendeu roupa"), // Rain falls only on those who hung out laundry
        (0, "Preguiça vence corrida marcada para ontem"), // Sloth wins race that was set for yesterday
        (0, "Cachorro falante: «Nada a declarar»"),       // Talking dog: Nothing to declare
        (0, "Libélula surge do nada e a capivara nem liga"), // Dragonfly appears from nowhere and the capybara does not care
        (0, "Libélula some na frente de todos; Saci é suspeito"), // Dragonfly vanishes in front of everyone; Saci is a suspect
        (0, "Vó vê libélula aparecer do nada e oferece bolo"), // Grandma sees dragonfly appear from nowhere, offers it cake
        (0, "Piscou, perdeu: libélula some no meio da feira"), // Blink and you miss it: dragonfly vanishes amid the market
    ],
};

pub(super) const ITALIAN: Press = Press {
    from: 1790,
    names: ["LA MOSCA QUOTIDIANA", "RONZIO"],
    headlines: [
        (1955, "Mette la panna nella carbonara: ricercato"), // Puts cream in the carbonara: wanted by police
        (0, "La nonna confessa: c'erano altre lasagne"), // Grandma confesses: there was more lasagna
        (1870, "Il treno arriva in orario: passeggeri confusi"), // Train arrives on time: passengers confused
        (0, "Gatto eletto sindaco, dorme in aula"), // Cat elected mayor, sleeps in the chamber
        (0, "Un piccione restaura la statua a modo suo"), // Pigeon restores the statue in its own way
        (0, "Parla con le mani in tasca: nessuno capisce"), // Talks with hands in pockets: nobody understands
        (1955, "Cappuccino dopo pranzo: turista espulso"), // Cappuccino after lunch: tourist expelled
        (0, "La torre: «È il resto che è storto»"), // The tower: It is everything else that leans
        (0, "Esce per cinque minuti, cena dalla zia"), // Goes out for five minutes, stays for dinner at his aunt's
        (0, "Il cane parlante non rilascia dichiarazioni"), // The talking dog makes no statement
        (0, "Libellula appare dal nulla; la nonna: «Hai mangiato?»"), // Dragonfly appears from nowhere; grandma: Have you eaten?
        (0, "Svanisce una libellula: il paese la racconta a gesti"), // Dragonfly vanishes: the village tells it in gestures
        (0, "Libellula sparita nel nulla; il gatto ha un alibi"), // Dragonfly vanished into nothing; the cat has an alibi
        (0, "Libellula compare, saluta e scompare"), // Dragonfly appears, says hello and disappears
    ],
};

pub(super) const ROMANIAN: Press = Press {
    from: 1860,
    names: ["MUSCA DE DIMINEAȚĂ", "BÂZZZ!"],
    headlines: [
        (0, "Vampir reclamat: a băut tot vinul"), // Complaint against vampire: he drank all the wine
        (0, "Ursul a intrat în sat și a cerut miere"), // Bear came into the village and asked for honey
        (0, "Capra vecinului a câștigat la loterie"),  // The neighbor's goat has won the lottery
        (0, "Barza a greșit casa; copilul e mulțumit"), // Stork got the wrong house; the baby is happy
        (1880, "Trenul de ieri a sosit, cu scuze"), // Yesterday's train has arrived, with apologies
        (0, "Bunica a învins iarna la puncte"),     // Grandma beat winter on points
        (0, "Câinele vorbitor cere un avocat"),     // The talking dog asks for a lawyer
        (0, "Cocoșul a cântat fals; satul vrea banii înapoi"), // Rooster sang off key; village wants its money back
        (0, "Mămăliga a explodat, în sfârșit"), // The polenta has exploded, at last (a saying has it never does)
        (0, "A ieșit după pâine și s-a întors cu o vacă"), // Went out for bread, came back with a cow
        (0, "O libelulă a apărut din senin și a speriat ursul"), // Dragonfly appeared out of the blue and scared the bear
        (0, "Libelula a dispărut sub ochii lui; țuica, nevinovată"), // Dragonfly vanished before his eyes; plum brandy not guilty
        (0, "Tot satul a văzut libelula dispărând; primarul clipea"), // Whole village saw the dragonfly vanish; the mayor was blinking
        (0, "Libelulă dispărută; vampirul jură că nu e el"), // Dragonfly missing; the vampire swears it was not him
    ],
};
