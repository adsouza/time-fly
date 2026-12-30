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
    # The year its first trains ran: a station that is older was another railway's first.
    since: int = 0
    # The kinds of track that the map has it on.
    tracks: str = "subway"
    # Its stations one after another, where the source has no neighbours for them.
    order: str = ""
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
    # The font of those letters: Noto Sans for this script.
    font: str = "SC"
    # Stations in a line's plan where its trains don't stop, by its route; `*` is for every line.
    skip: dict = field(default_factory=dict)
    # The years that stations opened on a line, where the sources' rule has them wrong.
    opened: dict = field(default_factory=dict)
    # The sign and the name under it of stations whose labels are not theirs, by the label.
    named: dict = field(default_factory=dict)
    # What stations were called up to a year, by their names, and on their signs where that is another.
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
        for key in options.keys() & {"platform_m", "since"}:
            options[key] = int(options[key])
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

SHANGHAI = City(
    division="Shanghai",
    table="shanghai_subway.json",
    box=(120.86, 30.84, 122.02, 31.46),
    origin=(31.23, 121.47),
    lines=read_lines("""
        SH1 1 Q1326478 | 富锦路 | 莘庄 | platform_m=186
        SH2 2 Q1325437 | 蟠祥路 | 浦东1号2号航站楼 | platform_m=186
        SH3 3 Q1326495 | 江杨北路 | 上海南站
        SH4 4 Q1326504 | 宜山路 | 宜山路
        SH5 5 Q1331322 | 莘庄 | 奉贤新城
        SH5M 5 Q1331322 | 莘庄 | 闵行开发区 | branch_of=SH5
        SH6 6 Q631135 | 港城路 | 东方体育中心 | platform_m=90
        SH7 7 Q2707909 | 美兰湖 | 花木路
        SH8 8 Q1152341 | 市光路 | 沈杜公路
        SH9 9 Q1152370 | 上海松江站 | 曹路
        SH10 10 Q528209 | 虹桥火车站 | 基隆路
        SH10H 10 Q528209 | 航中路 | 基隆路 | branch_of=SH10
        SH11 11 Q2636308 | 花桥 | 迪士尼
        SH11J 11 Q2636308 | 嘉定北 | 迪士尼 | branch_of=SH11
        SH12 12 Q877180 | 七莘路 | 金海路
        SH13 13 Q607539 | 金运路 | 张江路
        SH14 14 Q6553074 | 封浜 | 桂桥路 | platform_m=186
        SH15 15 Q6553078 | 顾村公园 | 紫竹高新区
        SH16 16 Q5954911 | 龙阳路 | 滴水湖
        SH17 17 Q6553108 | 虹桥火车站 | 西岑
        SH18 18 Q6553089 | 康文路 | 航头
    """),
    signs=("zh-hans", "zh-cn", "zh"),
    latin="en",
    words=BEIJING.words,
    named={
        "上海火车站": ("上海火车站", "Shanghai Railway Station"),
        "上海松江站": ("上海松江站", "Shanghai Songjiang Railway Station"),
        "一大会址·黄陂南路": ("一大会址·黄陂南路", "First CPC Congress - S. Huangpi Road"),
        "一大会址·新天地": ("一大会址·新天地", "First CPC Congress - Xintiandi"),
        "吳中路": ("吴中路", "Wuzhong Road"),
        "雙柏路": ("双柏路", "Shuangbai Road"),
        "祁華路": ("祁华路", "Qihua Road"),
        "呼蘭路": ("呼兰路", "Hulan Road"),
        "政立路": ("上海财经大学", "Shanghai University of Finance and Economics"),
        "蟠祥路": ("蟠祥路", "Panxiang Road"),
    },
    platform_m=140,
    bare=True,
)

SEOUL = City(
    division="Seoul",
    table="seoul_subway.json",
    box=(126.55, 37.20, 127.25, 37.78),
    origin=(37.55, 126.99),
    lines=read_lines("""
        SL1 1 Q92501 | 서울역 | 청량리 | platform_m=205 | order=서울역 시청 종각 종로3가 종로5가 동대문 동묘앞 신설동 제기동 청량리
        SL2 2 Q17501 | 시청 | 시청 | since=1980 | platform_m=205
        SL2S 2 Q17501 | 성수 | 신설동 | since=1980 | platform_m=125
        SL2C 2 Q17501 Q110854101 | 신도림 | 까치산 | since=1992 | platform_m=125 | order=신도림 도림천 양천구청 신정네거리 까치산
        SL3 3 Q20393 Q20391 Q626574 | 대화 | 오금 | since=1985 | tracks=subway light_rail standard_gauge | platform_m=205 | order=대화 주엽 정발산 마두 백석 대곡 화정 원당 원흥 삼송 지축 구파발 연신내 불광 녹번 홍제 무악재 독립문 경복궁 안국 종로3가 을지로3가 충무로 동대입구 약수 금호 옥수 압구정 신사 잠원 고속터미널 교대 남부터미널 양재 매봉 도곡 대치 학여울 대청 일원 수서 가락시장 경찰병원 오금
        SL4 4 Q489253 Q92502 | 진접 | 오이도 | since=1985 | tracks=subway light_rail standard_gauge | platform_m=205 | order=진접 오남 별내별가람 불암산 상계 노원 창동 쌍문 수유 미아 미아사거리 길음 성신여대입구 한성대입구 혜화 동대문 동대문역사문화공원 충무로 명동 회현 서울역 숙대입구 삼각지 신용산 이촌 동작 이수 사당 남태령 선바위 경마공원 대공원 과천 정부과천청사 인덕원 평촌 범계 금정 산본 수리산 대야미 반월 상록수 한대앞 중앙 고잔 초지 안산 능길 정왕 오이도
        SL5 5 Q92530 Q21060694 | 방화 | 하남검단산 | since=1995 | order=방화 개화산 김포공항 송정 마곡 발산 우장산 화곡 까치산 신정 목동 오목교 양평 영등포구청 영등포시장 신길 여의도 여의나루 마포 공덕 애오개 충정로 서대문 광화문 종로3가 을지로4가 동대문역사문화공원 청구 신금호 행당 왕십리 마장 답십리 장한평 군자 아차산 광나루 천호 강동 길동 굽은다리 명일 고덕 상일동 강일 미사 하남풍산 하남시청 하남검단산
        SL5M 5 Q92530 | 방화 | 마천 | since=1995 | branch_of=SL5
        SL6 6 Q92549 | 응암 | 신내 | since=2000
        SL7 7 Q22910 | 장암 | 석남 | since=1996
        SL8 8 Q45086 | 별내 | 모란 | since=1996 | tracks=subway light_rail standard_gauge | platform_m=125
        SL9 9 Q17503 | 개화 | 중앙보훈병원 | since=2009
        SLSB SB Q20388 | 신사 | 광교 | since=2011 | tracks=subway light_rail standard_gauge | platform_m=125 | order=신사 논현 신논현 강남 양재 양재시민의숲 청계산입구 판교 정자 미금 동천 수지구청 성복 상현 광교중앙 광교
        SLBD BD Q84389881 Q16266 Q16948 Q489480 | 청량리 | 인천 | since=1994 | tracks=subway light_rail standard_gauge | platform_m=205 | order=청량리 왕십리 서울숲 압구정로데오 강남구청 선정릉 선릉 한티 도곡 구룡 개포동 대모산입구 수서 복정 가천대 태평 모란 야탑 이매 서현 수내 정자 미금 오리 죽전 보정 구성 신갈 기흥 상갈 청명 영통 망포 매탄권선 수원시청 매교 수원 고색 오목천 어천 야목 사리 한대앞 중앙 고잔 초지 안산 능길 정왕 오이도 달월 월곶 소래포구 인천논현 호구포 남동인더스파크 원인재 연수 송도 인하대 숭의 신포 인천
        SLAX AX Q487643 | 서울역 | 인천공항2터미널 | since=2007 | tracks=subway standard_gauge unknown | platform_m=125
        SLUI UI Q3832795 | 북한산우이 | 신설동 | since=2017 | tracks=subway light_rail standard_gauge | platform_m=60
        SLSL SL Q3832768 | 샛강 | 관악산 | since=2022 | tracks=subway light_rail standard_gauge | platform_m=60 | order=샛강 대방 서울지방병무청 보라매 보라매공원 보라매병원 당곡 신림 서원 서울대벤처타운 관악산
        SLGG GG Q12589088 | 양촌 | 김포공항 | since=2019 | tracks=subway light_rail standard_gauge | platform_m=60
        SLI1 I1 Q487733 | 검단호수공원 | 송도달빛축제공원 | since=1999
        SLI2 I2 Q484739 | 검단오류 | 운연 | since=2016 | tracks=subway light_rail standard_gauge | platform_m=60
        SLGA GA Q22974067 | 운정중앙 | 동탄 | since=2024 | tracks=subway light_rail standard_gauge | platform_m=186 | order=운정중앙 킨텍스 대곡 연신내 서울역 수서 성남 구성 동탄
    """),
    platform_m=165,
    signs=("ko",),
    font="KR",
    latin="en",
    words="나가는곳타출입구번호선방면행도착잠시후분전역지하철파리일보윙내외순환",
    named={
        "서울": ("서울역", "Seoul Station"),
        "자양역 (서울)": ("자양", "Jayang"),
        "능길": ("능길", "Neunggil"),
    },
    was={
        "Jamsilsaenae": (2016, "Sincheon", "신천"),
        "Dongdaemun History & Culture Park": (2009, "Dongdaemun Stadium", "동대문운동장"),
    },
    opened={
        "SL2": {"선릉": 1982, "교대": 1982},
        "SL2S": {"신설동": 1980, "성수": 1980},
        "SL3": {"오금": 2010},
        "SL4": {"이수": 1985, "사당": 1985},
    },
)

CITIES = {"beijing": BEIJING, "paris": PARIS, "shanghai": SHANGHAI, "seoul": SEOUL}
