//! Headlines in the English of North America, the British Isles, Australia and New Zealand, and
//! everywhere else.

use super::super::Press;

pub(super) const AMERICAN: Press = Press {
    from: 1750,
    names: ["THE DAILY FLY", "BUZZ"],
    headlines: [
        (1845, "Florida Man Bites Talking Dog"),
        (0, "Talking Dog:\nNo Comment"),
        (1904, "Pigeon Rides Express Train, Still Late"),
        (0, "Local Man Loses Argument With Mirror"),
        (0, "Cow Elected Mayor in Landslide"),
        (1845, "Texan Admits Something Is Bigger Elsewhere"),
        (0, "Bear Returns Picnic Basket, Asks for Mustard"),
        (1920, "Rat Rents Studio, Already Has Roommates"),
        (1887, "Groundhog Sees Own Shadow, Sues"),
        (0, "Experts Agree: Monday Is Contagious"),
        (0, "Man Sees Dragonfly Vanish, Blames Breakfast"),
        (0, "Whole Town Sees Dragonfly Vanish; Sheriff Blinked"),
        (0, "Farmer: Dragonfly Was Here, Then It Wasn't"),
        (
            1845,
            "Dragonfly Appears in Thin Air; Florida Man Not Involved",
        ),
    ],
};

pub(super) const BRITISH: Press = Press {
    from: 1750,
    names: ["THE MORNING MIDGE", "THE BUZZ"],
    headlines: [
        (0, "Man Joins Queue, Never Learns What For"),
        (0, "Sun Seen Over Britain; Public Alarmed"),
        (1850, "Biscuit Lost in Tea: Nation Mourns"),
        (0, "Duck Barred From Pub Over Unpaid Bill"),
        (0, "Castle Ghost Complains of Noisy Visitors"),
        (0, "Badger Elected to Parish Council"),
        (0, "Sheep Blocks Lane, Demands Apology"),
        (1820, "Man Says Sorry to Lamp Post; Post Forgives Him"),
        (1845, "Talking Dog Would Rather Not Say"),
        (1870, "Rain Stops Play; Players Relieved"),
        (0, "Dragonfly Appears From Nowhere, Fails to Queue"),
        (0, "Woman Sees Dragonfly Vanish, Puts Kettle On"),
        (0, "Dragonfly Vanishes Mid-Sermon; Vicar Carries On"),
        (0, "Vanishing Dragonfly: Witness Had Only Had Tea"),
    ],
};

pub(super) const ANTIPODEAN: Press = Press {
    from: 1830,
    names: ["THE DAILY BLOWIE", "THE BUZZER"],
    headlines: [
        (1870, "Magpie Swoops Postman, Keeps Hat"),
        (1970, "Drop Bear Denies Dropping"),
        (1890, "Kangaroo Wins Boxing Title, Hops Off With Belt"),
        (0, "Sheep Outvote Farmers Again"),
        (1932, "Emu Wins War, Declines Interview"),
        (0, "Spider Pays Rent, Wants Bigger Room"),
        (0, "Man Finds Snake in Boot; Boot Fits Snake"),
        (1950, "Parrot Steals Passport, Flies Anyway"),
        (0, "Wombat Digs Shortcut to England"),
        (0, "Crocodile Returns Hat, Not Owner"),
        (0, "Dragonfly Vanishes; Sheep Saw Nothing"),
        (0, "Dragonfly Appears Out of Nowhere, Which Is Miles Away"),
        (0, "Bloke Swears Dragonfly Vanished, Swears Again"),
        (0, "Dragonfly Pops Out of Thin Air, Startles Spider"),
    ],
};

pub(super) const WORLD: Press = Press {
    from: 1870,
    names: ["THE TROPICAL FLY", "THE BUZZ"],
    headlines: [
        (0, "Goat Arrives on Time; Wedding Does Not"),
        (0, "Rooster Sacked for Waking at Noon"),
        (0, "Monkey Returns Mango, Wants Refund"),
        (1960, "Power Is Back; Nobody Can Find the Switch"),
        (0, "Uncle Says Five Minutes, Arrives Next Year"),
        (0, "Aunties Solve Case Before Police Arrive"),
        (0, "Talking Dog Refuses to Name Names"),
        (0, "Mosquito Found Inside Net, Blames Map"),
        (0, "Great Rice Feud Ends in Second Helpings"),
        (0, "Ghost Moves Out: Neighbours Too Loud"),
        (0, "Dragonfly Vanishes in Market; Fish Seller Suspected"),
        (0, "Dragonfly Appears From Nowhere; Aunties Already Knew"),
        (0, "Uncle Saw Dragonfly Vanish, Tells It Longer Each Day"),
        (0, "Dragonfly Gone in a Blink; Village Stops Blinking"),
    ],
};
