"""The cities whose subways bake_city_subways.py bakes: their lines, by their items in Wikidata, and
what is not in the sources or wrong in them.
"""

from dataclasses import dataclass, field

from subway_hall import Frame
from timefly_bake.log import traced

# The last year whose stations are in; a line's later ones are left out.
LAST_YEAR = 2026


@dataclass
class Line:
    """A line: its route's id in the game, its sign, its items in Wikidata (its own first) and its
    two ends (its trains go round where they are one)."""

    route: str
    sign: str
    items: list
    ends: tuple
    # How long its platforms are (m), where they are not as long as most of the city's.
    platform_m: float = 0
    # A station on the way, where a line has two ways between its ends.
    via: str = ""
    # The route whose stations it shares where both stop: another branch of one line.
    branch_of: str = ""

    @property
    def loop(self):
        return self.ends[0] == self.ends[1]


@dataclass
class City:
    division: str  # The game's name for it.
    table: str  # Its file in data/railways.
    box: tuple  # west, south, east, north
    origin: tuple  # latitude, longitude
    lines: list
    # The labels in Wikidata that name a station on its signs, best first, and under it in letters
    # that all can read, where that is another.
    signs: tuple
    latin: str = ""
    # What the signs and the riders' newspapers say besides the stations' names, in letters that
    # need a drawing.
    words: str = ""
    # Stations in a line's plan where its trains don't stop, by its route; `*` is for every line.
    skip: dict = field(default_factory=dict)
    # The years that stations opened on a line, where the sources' rule has them wrong.
    opened: dict = field(default_factory=dict)
    # The sign and the name under it of stations whose labels are not theirs, by the label.
    named: dict = field(default_factory=dict)
    # What stations were called up to a year.
    was: dict = field(default_factory=dict)
    # Its tracks lie side by side between two platforms this wide (m); else a platform lies between
    # them where there is room.
    sides_m: float = 0
    # How long most platforms are (m).
    platform_m: float = 120
    # Stations farther apart than this (m) are never in each other's way.
    apart_m: float = 700
    # The elevation model's buildings are taken off the ground.
    bare: bool = True

    @property
    def frame(self):
        return Frame(*self.origin)


@traced
def read_lines(table):
    """Lines from rows of `route sign items | first end | last end | more`."""
    found = []
    for row in table.strip().splitlines():
        head, first, last, *more = (part.strip() for part in row.split("|"))
        route, sign, *items = head.split()
        options = dict(part.split("=", 1) for part in more)
        if "platform_m" in options:
            options["platform_m"] = float(options["platform_m"])
        found.append(Line(route, sign, items, (first, last), **options))
    return found


BEIJING = City(
    division="Beijing",
    table="beijing_subway.json",
    box=(115.95, 39.62, 116.88, 40.30),
    origin=(39.93, 116.40),
    lines=read_lines("""
        BJ1 1 Q748987 | 苹果园 | 环球度假区
        BJ2 2 Q680973 | 西直门 | 西直门
        BJ3 3 Q6553113 | 东四十条 | 东坝北 | platform_m=186
        BJ4 4 Q304264 | 安河桥北 | 公益西桥
        BJ5 5 Q647340 | 天通苑北 | 宋家庄
        BJ6 6 Q6553138 | 金安桥 | 潞城 | platform_m=158
        BJ7 7 Q6553149 | 北京西 | 环球度假区 | platform_m=158
        BJ8 8 Q847771 | 朱辛庄 | 瀛海
        BJ9 9 Q5929508 | 国家图书馆 | 郭公庄
        BJ10 10 Q847886 | 巴沟 | 巴沟
        BJ11 11 Q6553057 | 模式口 | 新首钢
        BJ12 12 Q26262009 | 四季青桥 | 东坝北 | platform_m=186
        BJ13 13 Q847744 | 西直门 | 东直门
        BJ14 14 Q6553070 | 张郭庄 | 善各庄 | platform_m=140
        BJ15 15 Q734917 | 清华东路西口 | 俸伯
        BJ16 16 Q6553080 | 北安河 | 宛平城 | platform_m=186
        BJ17 17 Q24834015 | 未来科学城北 | 嘉会湖 | platform_m=186
        BJ18 18 Q135581001 Q847744 | 马连洼 | 天通苑东
        BJ19 19 Q6553202 | 牡丹园 | 新宫 | platform_m=186
        BJDX DX Q5242742 | 公益西桥 | 天宫院
        BJCP CP Q5066697 | 蓟门桥 | 昌平西山口
        BJFS FS Q5433860 | 东管头南 | 阎村东
        BJYZ YZ Q5944471 | 宋家庄 | 亦庄火车
        BJAE AE Q847767 | 北新桥 | 3号航站楼
        BJDA DA Q19840478 | 草桥 | 大兴机场 | platform_m=186
    """),
    signs=("zh-hans", "zh-cn", "zh"),
    latin="en",
    words="地铁出入口开往方向号线内外环分钟进站苍蝇日报嗡",
    # Only other lines stop there yet.
    skip={"BJ8": {"大红门"}, "BJ18": {"西二旗", "大钟寺"}},
    bare=False,
)

PARIS = City(
    division="Paris",
    table="paris_subway.json",
    box=(2.18, 48.70, 2.50, 48.98),
    origin=(48.86, 2.35),
    lines=read_lines("""
        PA1 1 Q13224 | La Défense | Château de Vincennes | platform_m=90
        PA2 2 Q50718 | Porte Dauphine | Nation
        PA3 3 Q50741 | Pont de Levallois - Bécon | Gallieni
        PA3B 3B Q50742 | Gambetta | Porte des Lilas
        PA4 4 Q50743 | Porte de Clignancourt | Bagneux - Lucie Aubrac | platform_m=90
        PA5 5 Q50745 | Bobigny - Pablo Picasso | Place d'Italie
        PA6 6 Q50746 | Charles de Gaulle - Étoile | Nation
        PA7 7 Q50748 | La Courneuve - 8 Mai 1945 | Villejuif - Louis Aragon
        PA7I 7 Q50748 | La Courneuve - 8 Mai 1945 | Mairie d'Ivry | branch_of=PA7
        PA7B 7B Q50749 | Louis Blanc | Danube
        PA8 8 Q50751 | Balard | Pointe du Lac
        PA9 9 Q50753 | Pont de Sèvres | Mairie de Montreuil
        PA10 10 Q50754 | Boulogne - Pont de Saint-Cloud | Gare d'Austerlitz | via=Église d'Auteuil
        PA10M 10 Q50754 | Boulogne - Pont de Saint-Cloud | Gare d'Austerlitz | via=Mirabeau | branch_of=PA10
        PA11 11 Q50756 | Châtelet | Rosny-Bois-Perrier
        PA12 12 Q50757 | Mairie d'Aubervilliers | Mairie d'Issy
        PA13 13 Q50759 | Saint-Denis - Université | Châtillon - Montrouge
        PA13C 13 Q50759 | Les Courtilles | Châtillon - Montrouge | branch_of=PA13
        PA14 14 Q50761 | Saint-Denis Pleyel | Aéroport d'Orly | platform_m=120
    """),
    signs=("fr",),
    # Closed since 1939 and never opened.
    skip={"*": {"Arsenal", "Champ de Mars", "Croix-Rouge", "Martin Nadaud", "Saint-Martin", "Haxo", "Porte Molitor"}},
    # The first is under a street its line passed from the start; five others closed in 1939 and
    # were opened again.
    opened={
        "PA1": {"Franklin D. Roosevelt": 1900},
        "PA10": {"Vaneau": 1962, "Cluny - La Sorbonne": 1988},
        "PA12": {"Rennes": 1968},
        "PA13": {"Miromesnil": 1973, "Champs-Élysées - Clemenceau": 1975, "Varenne": 1962, "Liège": 1968},
        "PA14": {
            "Porte de Clichy": 2021,
            "Saint-Lazare": 2003,
            "Madeleine": 1998,
            "Pyramides": 1998,
            "Châtelet": 1998,
            "Gare de Lyon": 1998,
            "Bercy": 1998,
            "Bibliothèque François-Mitterrand": 1998,
        },
    },
    was={
        "Charles de Gaulle - Étoile": (1969, "Étoile"),
        "Palais Royal - Musée du Louvre": (1988, "Palais Royal"),
        "Louvre - Rivoli": (1988, "Louvre"),
        "Champs-Élysées - Clemenceau": (1930, "Champs-Élysées"),
        "Franklin D. Roosevelt": (1945, "Marbeuf"),
        "Argentine": (1947, "Obligado"),
        "Reuilly - Diderot": (1930, "Rue de Reuilly"),
        "Bir-Hakeim": (1948, "Grenelle"),
        "Javel - André Citroën": (1958, "Javel"),
        "Colonel Fabien": (1944, "Combat"),
        "Assemblée nationale": (1988, "Chambre des Députés"),
        "Gare d'Austerlitz": (1978, "Gare d'Orléans - Austerlitz"),
        "Chaussée d'Antin - La Fayette": (1988, "Chaussée d'Antin"),
    },
    sides_m=4.0,
    platform_m=75,
    apart_m=330,
)

CITIES = {"beijing": BEIJING, "paris": PARIS}
