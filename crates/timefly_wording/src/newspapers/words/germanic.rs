//! Headlines in German, Dutch, Swedish, Danish and Norwegian.

use super::super::Press;

pub(super) const GERMAN: Press = Press {
    from: 1750,
    names: ["DIE TÄGLICHE FLIEGE", "SUMM!"],
    headlines: [
        (0, "Mann lacht im Amt: Ermittlungen laufen"), // Man laughs in government office: inquiry under way
        (1960, "Zug pünktlich: Reisende verpassen ihn"), // Train on time: passengers miss it
        (0, "Huhn überquert Straße ordnungsgemäß"), // Hen crosses road in accordance with the rules
        (1890, "Gartenzwerg tritt aus dem Verein aus"), // Garden gnome resigns from the club
        (0, "Wurst hat zwei Enden: Forscher ratlos"), // Sausage has two ends: researchers baffled
        (0, "Mann beißt Hund, Hund beißt sich durch"), // Man bites dog, dog soldiers on
        (1990, "Handtuch belegt Liege seit 1987"),  // Towel has been reserving deckchair since 1987
        (0, "Schlossgespenst kündigt: zu viel Kehrwoche"), // Castle ghost gives notice: too much sweeping duty
        (0, "Wolf zahlt Großmutter Schadenersatz"),        // Wolf pays grandmother damages
        (0, "Sprechender Hund: «Kein Kommentar»"),         // Talking dog: No comment
        (0, "Libelle erscheint aus dem Nichts, ohne Termin"), // Dragonfly appears from nowhere, without an appointment
        (0, "Libelle verschwindet vor aller Augen: Formular fehlt"), // Dragonfly vanishes before all eyes: form missing
        (0, "Zeuge: «Eben war die Libelle noch da»"), // Witness: The dragonfly was here a moment ago
        (0, "Libelle löst sich in Luft auf; Luft unverändert"), // Dragonfly dissolves into air; air unchanged
    ],
};

pub(super) const DUTCH: Press = Press {
    from: 1750,
    names: ["DE DAGELIJKSE VLIEG", "ZOEM!"],
    headlines: [
        (1930, "Man zonder fiets gevonden"), // Man without bicycle found
        (0, "Kaas rolt weg: heel het dorp erachteraan"), // Cheese rolls away: whole village after it
        (0, "Koe staat in de sloot en vindt het prima"), // Cow stands in the ditch and is fine with it
        (0, "Zon schijnt: niemand weet wat te doen"),    // Sun shines: nobody knows what to do
        (0, "Reiger steelt haring en vraagt om uitjes"), // Heron steals herring, asks for onions
        (0, "Dijk lekt; vinger met vakantie"),           // Dike leaks; finger on vacation
        (0, "Tulp duurder dan het huis eromheen"), // Tulip costs more than the house around it
        (0, "Buurman leent ladder en komt niet meer beneden"), // Neighbor borrows ladder, never comes down
        (1850, "Gast neemt twee koekjes: familie verbijsterd"), // Guest takes two cookies: family stunned
        (0, "Pratende hond heeft niets te zeggen"),             // Talking dog has nothing to say
        (0, "Libel verschijnt uit het niets en wil koffie"), // Dragonfly appears from nowhere and wants coffee
        (1880, "Libel verdwijnt voor zijn ogen; fiets staat er nog"), // Dragonfly vanishes before his eyes; bicycle still there
        (0, "Hele dorp zag libel verdwijnen; koe keek net weg"), // Whole village saw dragonfly vanish; cow had just looked away
        (0, "«Doe gewoon», zegt vrouw tegen verdwijnende libel"), // Just act normal, says woman to vanishing dragonfly
    ],
};

pub(super) const SWEDISH: Press = Press {
    from: 1770,
    names: ["DAGENS FLUGA", "SURR!"],
    headlines: [
        (0, "Älg gick in i affären och köade snällt"), // Moose walked into the shop and queued nicely
        (0, "Man pratade med granne; båda mår bra"),   // Man talked to neighbor; both are well
        (0, "Sommaren kom på en tisdag"),              // Summer came on a Tuesday
        (1920, "Kaffet slut: landet i chock"),         // Out of coffee: country in shock
        (0, "Troll vill ha betalt för bron"),          // Troll wants to be paid for the bridge
        (1960, "Hyllan klar, tre skruvar över"),       // Shelf finished, three screws left over
        (0, "Surströmming öppnad, grannbyn utrymd"), // Fermented herring opened, next village evacuated
        (1900, "Tomten begär övertid"),              // Santa asks for overtime pay
        (1890, "Ko på rymmen skickade vykort"),      // Runaway cow sent a postcard
        (0, "Talande hund: «Ingen frågade mig»"),    // Talking dog: Nobody asked me
        (0, "Trollslända dök upp ur tomma intet och fick kaffe"), // Dragonfly appeared from nowhere and was given coffee
        (0, "Trollslända försvann; trollen nekar till allt"), // Dragonfly (a troll's spindle) vanished; the trolls deny everything
        (0, "Såg trollslända gå upp i rök, sa inget till någon"), // Saw dragonfly go up in smoke, told nobody
        (0, "Trollsländan borta på en blinkning; älgen vittnar"), // The dragonfly gone in a blink; the moose will testify
    ],
};

pub(super) const DANISH: Press = Press {
    from: 1770,
    names: ["DEN DAGLIGE FLUE", "BZZZ!"],
    headlines: [
        (0, "Gris på flugt efterlod et høfligt brev"), // Escaped pig left a polite letter
        (1900, "Cykel stjålet, fundet og stjålet igen"), // Bicycle stolen, found and stolen again
        (0, "Rugbrød tabt på gulvet: gulvet gik i stykker"), // Rye bread dropped on the floor: the floor broke
        (1913, "Havfrue træt af at sidde på sten"),          // Mermaid tired of sitting on a rock
        (1837, "Kejserens nye tøj udsolgt; ingen har set det"), // Emperor's new clothes sold out; nobody has seen them
        (0, "Bakke fundet: danskere tager på bjergtur"), // Hill found: Danes go mountaineering
        (0, "Det blæste ikke i går; mange faldt om"),    // No wind yesterday; many fell over
        (1925, "Måge stjal pølsen og bad om sennep"), // Seagull stole the sausage and asked for mustard
        (0, "Grim ælling vandt skønhedskonkurrence"), // Ugly duckling won beauty contest
        (0, "Talende hund ønsker ikke at udtale sig"), // Talking dog does not wish to comment
        (0, "Guldsmed forsvandt i luften; smykkerne er her endnu"), // Dragonfly (or goldsmith) vanished into the air; the jewels are still here
        (0, "Guldsmed dukkede op af den blå luft; måge blev bleg"), // Dragonfly appeared out of the blue; seagull turned pale
        (0, "Så guldsmed forsvinde: «Nå», sagde manden"), // Saw dragonfly vanish: Oh well, said the man
        (0, "Guldsmed væk på et øjeblik; vinden nægter alt"), // Dragonfly gone in a moment; the wind denies everything
    ],
};

pub(super) const NORWEGIAN: Press = Press {
    from: 1790,
    names: ["DAGENS FLUE", "SURR!"],
    headlines: [
        (0, "Mann møtte mann på tur; begge snudde"), // Man met man on a hike; both turned back
        (1870, "Elg tok toget og kom først fram"),   // Moose took the train and got there first
        (0, "Brunost stjålet: trollene nekter"),     // Brown cheese stolen: the trolls deny it
        (0, "Født med ski på beina; mor lettet"),    // Born with skis on; mother relieved
        (0, "Fjellet flyttet seg; kartet får skylden"), // Mountain moved; the map gets the blame
        (0, "Sola kom fram, skolen stengt"),         // Sun came out, school closed
        (0, "Fisken var større, sverger alle"),      // The fish was bigger, everyone swears
        (0, "Geit på taket nekter å komme ned"),     // Goat on the roof refuses to come down
        (0, "Det regnet ikke i Bergen i går"),       // It did not rain in Bergen yesterday
        (0, "Snakkende hund: «Ingen kommentar»"),    // Talking dog: No comment
        (0, "Øyenstikker dukket opp fra intet, uten ski"), // Dragonfly appeared from nowhere, without skis
        (0, "Øyenstikker forsvant rett foran øynene på geita"), // Dragonfly vanished right before the goat's eyes
        (0, "Så øyenstikker forsvinne på tur; gikk videre"), // Saw dragonfly vanish on a hike; walked on
        (0, "Øyenstikkeren var større før den forsvant"), // The dragonfly was bigger before it vanished
    ],
};
