"""Check every present-day district against the shipped road geometry and tile mask."""

import json
import math
from pathlib import Path
import struct

import pytest
import zstandard

import modern_road_codec as codec

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data/roads/modern"
ASSETS = ROOT / "crates/timefly/assets/modern-roads"


def test_modern_roads_lossless_and_framed():
    rows = [
        [42, 2026, 2027, 6, 1, 0, 0, 0, [[100, -500], [101, -498]]],
        [2**60 + 1, 2026, 2027, 1.625, 2, 1, 0, 1, [[-99, -491], [-95, -492]]],
    ]
    data = codec.encode(rows)
    assert codec.decode(data) == rows
    for n in range(len(data)):
        with pytest.raises(ValueError):
            codec.decode(data[:n])
    with pytest.raises(ValueError):
        codec.decode(data + bytes(8))
    with pytest.raises(ValueError):
        codec.encode([[1, 1929, *rows[0][2:]]])


def _tile(lat, lon):
    return int((lon + 180) / 360 * 16384), int(
        (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) * 8192
    )


def _nearby_street(index, lon, lat, *, path=False):
    # A surveyed tile alone doesn't guarantee streets. Require a non-tunnel
    # street vertex within 1 km, from a pack the game's index would select.
    x, y = lon * 1e7, lat * 1e7
    dy = math.degrees(1000 / 6371000) * 1e7
    dx = dy / math.cos(math.radians(lat))

    def overlaps(rect):
        w, s, e, n, start, end = rect
        return (
            w <= x + dx
            and s <= y + dy
            and e >= x - dx
            and n >= y - dy
            and (start, end) == (2026, 2027)
        )

    for i, rect in enumerate(index):
        if not overlaps(rect):
            continue
        pack = (ASSETS / f"{i}.rds").read_bytes()
        magic, count = struct.unpack_from("<4sI", pack)
        assert magic == b"TRD1" and 1 <= count <= 32
        offset = 8 + count * 4
        for size in struct.unpack_from(f"<{count}I", pack, 8):
            if overlaps(struct.unpack_from("<4i2d", pack, offset)):
                data = zstandard.decompress(pack[offset + 32 : offset + size])
                for row in codec.decode(data):
                    if (
                        row[5] != 2
                        and not row[6]
                        and bool(row[7]) == path
                        and any(
                            ((u - x) / dx) ** 2 + ((v - y) / dy) ** 2 <= 1
                            for u, v in row[-1]
                        )
                    ):
                        return True
            offset += size
    return False


def test_shipped_district_roads_and_coverage():
    pins = json.loads((DATA / "tiles.json").read_bytes())
    tiles = {(x, y) for x, y, _ in pins}
    assert len(tiles) == len(pins) == 105_107
    assert (DATA / "coverage.bin").read_bytes() == b"".join(
        struct.pack("<I", x << 16 | y) for x, y in sorted(tiles)
    )
    index = json.loads((DATA / "index.json").read_bytes())
    tables = ROOT / "data/buildings/modern"
    districts = json.loads((tables / "districts.json").read_bytes())
    models = json.loads((tables / "models.json").read_bytes())
    models += json.loads((tables / "model-edges.json").read_bytes())
    models += json.loads((tables / "travel.json").read_bytes())
    models += json.loads((tables / "natural.json").read_bytes())
    models += json.loads((tables / "neighbourhoods.json").read_bytes())
    models += json.loads((tables / "city-gaps.json").read_bytes())
    models += json.loads((tables / "historic-cities.json").read_bytes())
    models += json.loads((tables / "model-additions.json").read_bytes())
    models += json.loads((tables / "rock-art.json").read_bytes())
    models += json.loads((tables / "rock-art-2.json").read_bytes())
    models += json.loads((tables / "rock-art-3.json").read_bytes())
    models += json.loads((tables / "rock-art-4.json").read_bytes())
    models += json.loads((tables / "waterloo.json").read_bytes())
    models += json.loads((tables / "pisa.json").read_bytes())
    models += json.loads((tables / "mines.json").read_bytes())
    models += json.loads((tables / "sedlec.json").read_bytes())
    models += json.loads((tables / "mines-2.json").read_bytes())
    models += json.loads((tables / "yogini.json").read_bytes())
    for path in sorted(tables.glob("heritage-*.json")):
        models += json.loads(path.read_bytes())
    models += json.loads((tables / "arctic.json").read_bytes())
    models += json.loads((tables / "escalator-towns.json").read_bytes())
    models += json.loads((tables / "metro-downtowns.json").read_bytes())
    models += json.loads((tables / "metro-downtowns-2.json").read_bytes())
    models += json.loads((tables / "jersey-city.json").read_bytes())
    models += json.loads((DATA / "old-cities.json").read_bytes())
    for district in districts + models:
        lat, lon = district["center"]
        dy = math.degrees(district["half_width_m"] / 6371000)
        dx = dy / math.cos(math.radians(lat))
        left, top = _tile(lat + dy, lon - dx)
        right, bottom = _tile(lat - dy, lon + dx)
        for x in range(left, right + 1):
            for y in range(top, bottom + 1):
                assert (x, y) in tiles, district["id"]
    for district in districts:
        lat, lon = district["center"]
        dy = math.degrees(district["half_width_m"] / 6371000)
        dx = dy / math.cos(math.radians(lat))
        assert _nearby_street(index, lon, lat), district["id"]
        # Probe 4 km out on each axis. A coast can put both midpoints in
        # water (Kuwait City), so also try points along the same edges.
        for x, y in ((1, 0), (0, 1)):
            assert any(
                _nearby_street(
                    index,
                    lon + (along * x + offset * y) * dx,
                    lat + (along * y + offset * x) * dy,
                )
                for offset in (0, -0.5, 0.5)
                for along in (-0.8, 0.8)
            ), district["id"]


def test_model_streets_in_shipped_packs():
    # The mine and the Tassili plateau have no nearby transport line. Check the
    # other sparse sites for their actual paths or tracks, without counting them
    # as roads.
    paths = {
        "wudang-golden-hall",
        # A tower among the fields, reached by a farm track.
        "manaca-iznaga",
        "taishan-south-gate",
        # A rock bridge in the desert, reached by tracks in the sand.
        "wadi-rum",
        "petra-treasury",
        "luetzerath",
        "kizhi",
        "paro-taktsang",
        "crossing-nongriat",
        "pink-terrace",
        "white-terrace",
        # Desert archaeological mound reached only by tracks.
        "uruk-anu-ziggurat",
        "uruk-eanna-precinct",
        "uruk-irigal-sanctuary",
        # Island ruins of Kilwa Kisiwani, reached by footpaths from the landing.
        "kilwa-great-mosque",
        # Desert rock art reached only by tracks.
        "dabous-giraffes",
        "jebel-misma-camels",
        # Rock art in canyon, forest and mountain reserves, reached on foot.
        "cerro-azul-lindosa",
        "cueva-pintada",
        "game-pass-shelter",
        # Rock art in the Ennedi and Acacus deserts and on summer pasture in the Altai.
        "manda-gueli",
        "uan-muhuggiag",
        "tsagaan-salaa",
        # Caves in the rain forest of Borneo, at the end of a boardwalk.
        "niah-west-mouth",
        # On a bare cape of the Calanques.
        "cosquer",
        # A walk among dragons, and a wood on a ridge.
        "rinca-dragon-walk",
        "hamiguitan",
        # The ruins of Delos, an island without roads, and a summit chapel on Olympus.
        "delos-delians-temple",
        "delos-lions",
        "olympus-prophet-elias",
        # Deep in the forest of Campeche, at the end of a track.
        "calakmul-structure-ii",
        "calakmul-structure-i",
        # A desert ridge, and terraces in the cloud forest of eastern Peru.
        "chankillo-thirteen-towers",
        "gran-pajaten",
        # An islet's fort, a bank between flooded fields, and a forest lodge.
        "sindhudurg-fort",
        "keoladeo-heronry",
        "manas-mathanguri",
        "adams-peak",
        "sinharaja-giant-tree",
        "yen-tu-bronze-pagoda",
        # A climb in the Diamond Mountains.
        "kuryong-falls",
        # A flat-topped hill and two painted rocks out in the bush.
        "mapungubwe-hill",
        "nswatugi-cave",
        "tsodilo-hills",
        # A lighthouse out in the sea, with a walk over the rock at low tide.
        "cordouan-lighthouse",
        # Only paths: rocks, cliffs and caves around the world.
        "bungle-bungle-domes",
        "puerto-princesa-river-mouth",
        "mulu-deer-cave",
        "rabbitkettle-tufa-mound",
        # Only paths: China's mountains.
        "huangshan-welcoming-pine",
        "sanqingshan-python",
        "fanjingshan-golden-summit",
        # Only paths: mountains and glaciers around the world.
        "tengboche-monastery",
        "hemkund-sahib",
        "donkeys-ears",
        "margherita-peak",
        # Only paths: deserts around the world.
        "deadvlei",
        "badain-jaran-temple",
        "cerro-colorado-crater",
        "singing-dune",
        "maheno-wreck",
        # Only paths: African grassland and lakes.
        "moru-gong-rock",
        "pendjari-waterhole",
        # Only paths: forests of the Congo and Guinea.
        "dja-bouamir",
        "dzanga-bai",
        "tiwai-island",
        # Only paths: southern and eastern African wilds.
        "kosi-fish-traps",
        "mulanje-chambe",
        "bwindi-buhoma",
        # Only paths: reefs and islands of the west.
        "half-moon-caye",
        "xlapak-canal",
        "malpelo",
        # Only paths: reefs and islands of the east.
        "amedee-lighthouse",
        "jellyfish-lake",
        "socotra-dragon-trees",
        # Only paths: coasts and wetlands.
        "banc-darguin-iouik",
        "ichkeul",
        # Only paths: cold and lonely islands.
        "campbell-loneliest-tree",
        "gough-station",
        # Only paths: the Amazon and Atlantic forests.
        "voltzberg",
        "pantanal-jabiru",
        "superagui",
        # Only paths: the Central American and Caribbean forests.
        "chirripo-crestones",
        "cana-gold-mine",
        "boiling-lake",
        "nanny-town",
        "monarch-firs",
        # Only paths: the forests of East Asia and Oceania.
        "jomon-sugi",
        "minamijima",
        # Only paths: the steppes, mountains and forests of inner Asia.
        "ukok-mound",
        "aksu-canyon",
        # Only paths: the cold north and of North American forests and swamps.
        "blagodatnoye",
        "tall-trees",
        # Only paths: Bulgaria, Greece and Cyprus.
        "simonopetra-monastery",
        # Only paths: northern Russia, Belarus, Ukraine and Estonia.
        "porzhensky-pogost",
        "besov-nos",
        # Only paths: Latvia, Lithuania, Denmark and Greenland.
        "hvalsey-church",
        # Only paths: Spanish and Gibraltarian caves, painted rocks and island.
        "atapuerca-cutting",
        # Only paths: cliffs, rocks and bogs from Ireland to Corsica.
        "skagefla-farm",
        # Only paths: peaks, falls and caves from the Jungfrau to Lapland.
        "gavarnie-falls",
        "martinsloch",
        "manpupuner",
        "madriu-orri",
        # Only paths: old woods, dunes and wetlands of Europe.
        "rothwald-beeches",
        "bialowieza-bison",
        "srebarna-pelicans",
        "donana-lynx",
        "fisht-wisent",
        # Only paths: forests, rivers, caves and furrows of Kenya on the.
        "sheldrick-falls",
        "mara-crossing",
        # Only paths: lakes, standing stones, oases, temples and a pyramid of.
        "serabit-el-khadim",
        # Only paths: a quarry, an observatory, tombs, churches, a cave.
        "abuna-yemata-guh",
        "ura-kidane-mehret",
        # Only paths: two caves, a ring of stones, a hill, two city walls, a.
        "gombe",
        # Only paths: two forests, a porters' inn, a dinosaur dig, three mosques.
        "akchour-bridge",
        # Only paths: a water temple, a marble hill, a Roman fort, town walls.
        "tisavar-fort",
        # Only paths: two islands, a wood, a tomb and a palace of Madagascar, and.
        "nosy-iranja",
        # Only paths: a stone fort of Uganda, two stone towns, red cliffs, a rock.
        "chilojo-cliffs",
        "mount-binga",
        "carabane-church",
        "sarpan",
        # Only paths: two mosques, two churches, a fort wall, a sacred hut, an.
        "bafing-makana",
        "lake-debo",
        # Only paths: two lost gold towns of Mauritania, and two palaces, a mud.
        "kumbi-saleh",
        # Only paths: a palm grove, two lakes and a pond, river islands, a stone.
        "mekrou",
        # Only paths: a rainforest and a memorial of Cameroon, iron ovens, an.
        "tele-nugar",
        "korup",
        # Only paths: a rock with engraved circles and a memorial of Angola, two.
        "bangombe-reactor",
        "bateke-plateau",
        # Only paths: a beach of Gabon, a penguin island, a painted shelter, a.
        "brandberg-white-lady",
        "deception-valley",
        "nyae-nyae",
        "gcwihaba-caves",
        # Only paths: the camp at Kalambo Falls, the king's mound at Lealui, a.
        "bangweulu",
        "kasanka-bat-forest",
        "lower-zambezi",
        "mutinondo",
        # Only paths: two fossil beds of Zambia, Kubu Island and Moremi Gorge in.
        "kubu-island",
        "moremi-gorge",
        # Only paths: all twelve places of the Comoros on the Tentative List: a.
        "karthala",
        "dzialandze",
        # Only paths: a ruined temple on a plateau.
        "qohaito",
        # Only paths: a mangrove island.
        "moucha-mangrove",
        # Only paths: a juniper forest, two antelopes' hills and a lake's stone.
        "day-forest",
        "assamo-beira",
        "lake-abbe",
        # Only paths: the royal drums, a sacred wood, the rock where Livingstone.
        "bushbushle",
        "hobyo-dunes",
        # Only paths: standing stones, a rock covered in antelopes, an iron.
        "bouar-megaliths",
        "aka-camp",
        # Only paths: a stone village on a marble hill, a village of tall stone.
        "al-jumaymah-pool",
        # Only paths: Jerash's oval plaza, the Roman towns of Gadara, Pella and.
        "qasr-bshir",
        # Only paths: a desert prince's palace by the Sea of Galilee, the White.
        "hula-lake",
        "har-karkom",
        # Only paths: the white mountain town of Al-Qarrah, Tarim's tall mud.
        "shabwa",
        # Only paths: the incense port of Qana, Queen Arwa's mosque in Jiblah.
        "qana-port",
        "sharma-beach",
        # Only paths: Yemen's terraces, the forts of Rustaq and al-Hazm, the.
        "babak-fort",
        # Only paths: the shrines of Bayazid in Bastam and Imam Reza in Mashhad.
        "damavand",
        # Only paths: Ganjali Khan's square in Kerman, the Agha Bozorg Mosque in.
        "sabalan",
        # Only paths: Korykos Sea Castle, Akdamar Church, the Canakkale Martyrs'.
        "akdamar-church",
        # Only paths: the Tombs of Umm an-Nar and Shimal, the Sun Temple of.
        "sir-bu-nair",
        # Only paths: the Khatm al-Melaha Rock Carvings, Mleiha, the Tombs of.
        "hawar-islands",
    }
    index = json.loads((DATA / "index.json").read_bytes())
    catalog = ROOT / "data/landmarks"
    entries = json.loads((catalog / "landmarks.json").read_bytes())["entries"]
    entries += json.loads((catalog / "stadiums.json").read_bytes())["stadiums"]
    missing = set()
    for site in entries:
        lat, lon = site["anchor"]
        if not _nearby_street(index, lon, lat):
            missing.add(site["id"])
            if site["id"] in paths:
                assert _nearby_street(index, lon, lat, path=True), site["id"]
    # These have no mapped way to them: by river, by sea, through the jungle, and over rock.
    assert missing == paths | {
        # No mapped way: the Khatm al-Melaha Rock Carvings, Mleiha, the Tombs of.
        "hatta-tombs",
        # No mapped way: the Arg of Karim Khan in Shiraz, Ferdowsi's tomb in Tous.
        "touran",
        # No mapped way: the Great Wall of Gorgan, Izadkhast, Narin Castle in.
        "gorgan-wall",
        # No mapped way: Ganjali Khan's square in Kerman, the Agha Bozorg Mosque in.
        "khabr",
        "jashak-salt-dome",
        # No mapped way: the shrines of Bayazid in Bastam and Imam Reza in Mashhad.
        "lake-hamoun",
        "harra-forest",
        # No mapped way: Yemen's terraces, the forts of Rustaq and al-Hazm, the.
        "bar-al-hakman",
        "daymaniyat",
        # No mapped way: the incense port of Qana, Queen Arwa's mosque in Jiblah.
        "wadi-hadramawt",
        # No mapped way: the white mountain town of Al-Qarrah, Tarim's tall mud.
        "habban",
        # No mapped way: the empty village of Lifta, the spring of Ein Kerem, walled.
        "qarnawu",
        "jabal-iraf",
        # No mapped way: Jerash's oval plaza, the Roman towns of Gadara, Pella and.
        "jordan-harra",
        # No mapped way: a desert palace, a school's gate, the barracks with the.
        "wasit-gate",
        # No mapped way: a stone village on a marble hill, a village of tall stone.
        "kherfi-beehives",
        "khaybar-kite",
        "farasan-islands",
        "wadi-al-disah",
        # No mapped way: farmers' tombs, a square full of cisterns, a great cave, a.
        "ghirza-tombs",
        # No mapped way: standing stones, a rock covered in antelopes, an iron.
        "mbaere-bodingue",
        "gola-forest",
        "sudd",
        # No mapped way: a juniper forest, two antelopes' hills and a lake's stone.
        "djalelo-gerenuk",
        "bunce-island",
        "rusizi-delta",
        # No mapped way: a hippos' pool, an elephants' forest, a cliff of engravings.
        "badiar-pool",
        "fazao-elephants",
        "abourma-engravings",
        # No mapped way: all twelve places of the Comoros on the Tentative List: a.
        "livingstone-bats",
        "moheli-islets",
        "simamboini-mangrove",
        # No mapped way: two fossil beds of Zambia, Kubu Island and Moremi Gorge in.
        "luangwa-fossil-beds",
        "manyikeni",
        "lake-chilwa",
        # No mapped way: the camp at Kalambo Falls, the king's mound at Lealui, a.
        "chirundu-fossil-forest",
        "kafue-flats",
        # No mapped way: a beach of Gabon, a penguin island, a painted shelter, a.
        "loango-beach",
        "mercury-island",
        "succulent-karoo",
        "toutswemogala",
        # No mapped way: a rock with engraved circles and a memorial of Angola, two.
        "matupi-cave",
        "upemba",
        "lomami",
        "birougou",
        # No mapped way: temples, a palace, an island town, a church of pilgrims, a.
        "gala-abou-ahmed",
        "deriba",
        "jebel-al-dair",
        "al-hassania",
        "dinder",
        # No mapped way: a rainforest and a memorial of Cameroon, iron ovens, an.
        "ouara",
        "begon",
        "djourab",
        "zakouma",
        # No mapped way: a round hall, two mud mosques and a village of Burkina.
        "nki-bai",
        # No mapped way: a palm grove, two lakes and a pond, river islands, a stone.
        "jobaria-dig",
        "dramandougou",
        # No mapped way: two lost gold towns of Mauritania, and two palaces, a mud.
        "tegdaoust",
        "termit",
        "gadabedji",
        # No mapped way: two mosques, two churches, a fort wall, a sacred hut, an.
        "lac-magui",
        "gourma-elephants",
        # No mapped way: a pink lake and a peanut port of Senegal, two parks, a hill.
        "es-souk",
        # No mapped way: a stone fort of Uganda, two stone towns, red cliffs, a rock.
        "mavhuradonha",
        "cekeen-tumuli",
        # No mapped way: two islands, a wood, a tomb and a palace of Madagascar, and.
        "nosy-lonjo",
        "mahafaly-tomb",
        "bigo-ditches",
        # No mapped way: a water temple, a marble hill, a Roman fort, town walls.
        "el-mekta",
        # No mapped way: two mountains, a lake, a mosque, an arch, two desert towns.
        "garet-el-djenoun",
        "lake-tonga",
        # No mapped way: dragon trees, a lagoon, seals, two towers, a church, two.
        "ajgal-dragon-trees",
        "khnifiss",
        "cabo-blanco-seals",
        "aghem-draa",
        # No mapped way: two forests, a porters' inn, a dinosaur dig, three mosques.
        "tendaguru",
        # No mapped way: two caves, a ring of stones, a hill, two city walls, a.
        "lake-chad",
        "cross-river-gorillas",
        "gashaka-gumti",
        # No mapped way: a quarry, an observatory, tombs, churches, a cave.
        "dababiya",
        # No mapped way: temples, monasteries, a fort, the Nile's gauge and two very.
        "cave-of-swimmers",
        "regenfeld",
        # No mapped way: castles, monasteries, tombs, an oasis town and three wild.
        "sikait",
        "widan-el-faras",
        # No mapped way: lakes, standing stones, oases, temples and a pyramid of.
        "mount-kulal",
        # No mapped way: forests, rivers, caves and furrows of Kenya on the.
        "tana-delta",
        # No mapped way: peaks, falls and caves from the Jungfrau to Lapland.
        "laponia-reindeer",
        # No mapped way: Latvia, Lithuania, Denmark and Greenland.
        "aasivissuit-camp",
        # No mapped way: the cold north and of North American forests and swamps.
        "putorana-reindeer",
        "margerie-glacier",
        "beaver-dam",
        "artery-lake",
        # No mapped way: the steppes, mountains and forests of inner Asia.
        "tsugeer-dunes",
        "torey-lakes",
        "korgalzhyn-flamingos",
        "bayanbulak-swans",
        "usoi-dam",
        "tigrovaya-balka",
        "golestan-forest",
        # No mapped way: the forests of East Asia and Oceania.
        "anmon-falls",
        "wuyipeng-pandas",
        # No mapped way: the Central American and Caribbean forests.
        "rio-platano-carvings",
        "tilupo-falls",
        # No mapped way: the Amazon and Atlantic forests.
        "velho-airao",
        "chiribiquete",
        "arcoiris-falls",
        "alerce-abuelo",
        # No mapped way: cold and lonely islands.
        "heard-atlas-cove",
        "lusitania-bay-penguins",
        "port-jeanne-darc",
        "balls-pyramid",
        "henderson-north-beach",
        # No mapped way: coasts and wetlands.
        "poilao-turtles",
        "shekhertek-temple",
        "netidhopani",
        # No mapped way: reefs and islands of the east.
        "low-isles-light",
        "tubbataha-ranger-station",
        "aldabra-tortoises",
        "sanganeb-lighthouse",
        # No mapped way: reefs and islands of the west.
        "isla-rasa",
        "san-ignacio-whales",
        "barcena-volcano",
        "darwins-arch",
        # No mapped way: southern and eastern African wilds.
        "okavango-mokoro",
        # No mapped way: forests of the Congo and Guinea.
        "salonga-bonobos",
        "odzala-bai",
        "tai-nut-crackers",
        "mount-nimba",
        # No mapped way: African grassland and lakes.
        "great-nile-migration",
        "central-island-craters",
        "djoudj-pelicans",
        # No mapped way: deserts around the world.
        "shahdad-kaluts",
        "lencois-lagoons",
        "uruq-dunes",
        "ounianga-lakes",
        # No mapped way: rocks, cliffs and caves around the world.
        "lena-pillars",
        # A plane that came down on top of a table mountain.
        "jimmie-angels-plane",
        # A chief's burial island off Efate, reached by boat.
        "eretoka",
        # An empty village on a small island of Haida Gwaii, reached by boat.
        "sgang-gwaay",
        # A caravan town at the edge of the Empty Quarter.
        "qaryat-al-faw",
        # A fort on its own island in the harbour, reached by ferry.
        "fort-sumter",
        # An empty mining island, all wall and ruins.
        "hashima-island",
        "garzweiler-ii",
        "sefar-great-god",
        "pusharo-petroglyphs",
        "ha-long-fighting-cocks",
        "son-doong",
        "gol-mod-tomb",
        "carstensz-glacier",
        "tiwega-furnaces",
        # Two islands without a road for cars, and a heap of shells among mangroves.
        "goree-island",
        "kunta-kinteh-island",
        "dioron-boumak",
        # Bare hills, and two high edges far from any town.
        "fincha-habera",
        "hadar-lucy",
        "jinbar-falls",
        # A camp among the dunes.
        "khomani-camp",
        # Concrete boxes standing in the sea.
        "arromanches-mulberry",
        # Offshore oil rigs and piers standing in the sea.
        "summerland-oil-field",
        "neft-dashlari",
        "ship-shoal-32",
        "ekofisk",
        "troll-a",
        "hibernia",
        "thunder-horse",
        # Onshore oilfield landmarks not yet in a modern-streets survey bake.
        "drake-well",
        "spindletop",
        "bibi-heybat",
        # A fortress drowned by Lake Nasser.
        "buhen-fortress",
        # Cities under the sea.
        "canopus",
        "thonis-heracleion",
        # Remote Paleolithic hominin caves with no mapped road.
        "denisova-cave",
        "liang-bua",
        "shanidar-cave",
        # No mapped way: a beach in a park, an island with its own lark.
        "conkouati",
        "raso-islet",
    }


def test_fringe_grid_needs_length_and_perpendicular_support():
    from bake_suburban_streets import _profile

    bins = [0.0] * 180
    bins[36] = 4000.0
    assert _profile(bins) is None
    bins[36] += 4000.0
    assert _profile(bins) == (36, 100, 0)
    bins[126] = 2000.0
    assert _profile(bins) == (36, 100, 20)
    assert _profile([100.0] * 180)[1] < 30


def test_fringe_only_contains_survey_edges():
    tiles = {(x, y) for x, y, _ in json.loads((DATA / "tiles.json").read_bytes())}
    fringe = json.loads((DATA / "fringe.json").read_bytes())
    assert fringe and len({(r[0], r[1]) for r in fringe}) == len(fringe)
    for x, y, bearing, share, weaker in fringe:
        assert (x, y) in tiles
        assert any(
            p not in tiles for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
        )
        assert 0 <= bearing < 90 and 0 <= weaker <= share <= 100


def test_grade_follows_junctions_and_does_not_jump_to_a_crossing():
    from metro_flyovers import grades

    a, b, c, d = (0, 0), (1000, 0), (5000, 0), (10000, 0)
    # The second deck crosses a lower one between its vertices.
    u, v = (500, -500), (500, 500)
    ways = [(2, [a, b]), (0, [b, c]), (0, [c, d]), (1, [u, v])]
    lift = grades(ways)
    assert lift == grades(reversed(ways))
    assert lift[u] == lift[v] == 32
    assert lift[a] == lift[b] == 64
    assert 0 < lift[d] < lift[c] < lift[b]


def test_freeway_profile_validation_and_legacy_geometry():
    rows = [[42, 2026, 2027, 12, 1, 1, 0, 0, [[100, -500], [101, -498]]]]
    body = codec.encode(rows)
    profile = bytes([128, 10, 64, 66])
    data = codec.with_profiles(body, profile)
    assert codec.decode(data) == rows
    assert codec.split_profiles(data) == (body, profile)
    assert codec.profiles(body, profile) == {0: (10, bytes([64, 66]))}
    for invalid in (
        profile[:1],
        profile[:-1],
        profile * 2,
        bytes([1, 8]),
        bytes([0, 1]),
        bytes([0, 64]),
    ):
        with pytest.raises(ValueError):
            codec.decode(codec.with_profiles(body, invalid))
    for n in range(len(data)):
        with pytest.raises(ValueError):
            codec.decode(data[:n])


def test_shipped_freeway_layers_match_audit_and_four_level_interchange():
    from collections import Counter
    from metro_flyovers import _frames

    la = {
        247169132: 1,
        1482526462: 1,
        247168552: 2,
        1483854842: 2,
        1482527432: 3,
        1482527532: 3,
    }
    seen = {}
    levels = Counter()
    decoder = zstandard.ZstdDecompressor()
    for path in ASSETS.glob("*.rds"):
        for _, raw in _frames(path):
            body, extra = codec.split_profiles(decoder.decompress(raw))
            if not extra:
                continue
            n = body[3]
            for i, (flags, heights) in codec.profiles(body, extra).items():
                level = flags & 7
                levels[str(level)] += 1
                key = int.from_bytes(body[4 + i : 4 + n * 8 : n], "little")
                if key in la:
                    assert flags & 8
                    assert bool(flags & 16) == (level == 2)
                    assert min(heights) >= level * 32
                    seen[key] = level
    assert seen == la
    assert (
        levels
        == json.loads((DATA / "audit.json").read_bytes())["freeway_rows_by_layer"]
    )


def test_parking_aisles_leave_a_frame_and_profiles_follow_their_rows():
    from strip_parking_aisles import strip_frame

    road = [2026, 2027, 6, 1, 1, 0, 0, [[0, 0], [100, 0]]]
    rows = [[key, *road] for key in (12, 22, 32, 42)]
    # Rows 1 and 3 are bridges with a level's lift; the last also has end cuts.
    extra = bytes([1 | 128, 1, 32, 40, 3 | 128, 1 | 64, 5, 251, 32, 50])
    raw = codec.with_profiles(codec.encode(rows), extra)
    assert strip_frame(raw, {52}) == (raw, 0)
    stripped, dropped = strip_frame(raw, {12, 32})
    body, left = codec.split_profiles(stripped)
    assert dropped == 2
    assert codec.decode(body) == [rows[1], rows[3]]
    assert codec.profiles(body, left) == {0: (1, bytes([32, 40])), 1: (65, bytes([32, 50]))}
    # A profiled row stays, and a frame of nothing but aisles goes.
    assert strip_frame(raw, {12, 22, 32, 42})[1] == 2
    assert strip_frame(codec.encode(rows[:2]), {12, 22}) == (None, 2)


def _tile_of(*ways):
    """A transportation layer of `(id, service tag, points)` roads."""
    return {
        "extent": 4096,
        "features": [
            {
                "id": key,
                "properties": {"class": "service", **({"service": service} if service else {})},
                "geometry": {"type": "LineString", "coordinates": points},
            }
            for key, service, points in ways
        ],
    }


def test_an_aisle_between_two_cut_roads_stays():
    from aisle_links import links

    # Miller Field's lot: the lane through it, the drive up to it, and the aisle that ran on
    # from both. A unit is 0.45 m there.
    lane = (1, None, [[1641, 2625], [1700, 2600], [1800, 2560]])
    drive = (2, "driveway", [[1645, 2649], [1680, 2690]])
    aisle = (3, "parking_aisle", [[1500, 2700], [1645, 2649], [1647, 2641], [1641, 2625], [1560, 2600]])
    kept = links(_tile_of(lane, drive, aisle), 6168)
    # Both ends find it, and it is kept once, without the rest of the aisle.
    assert [f["id"] for f, _ in kept] == [3]
    assert sorted(kept[0][1]) == [(1641, 2625), (1645, 2649), (1647, 2641)]
    # It bends at the middle point, and it ends at both roads.
    assert kept[0][1][1] == (1647, 2641)

    # Nothing to join: one road alone, or a road that goes on where the aisle leaves it.
    assert links(_tile_of(lane, aisle), 6168) == []
    through = (1, None, [[1500, 2625], [1641, 2625], [1800, 2625]])
    assert links(_tile_of(through, aisle), 6168) == []
    # A row of parking between two roads is too long to keep.
    far = (2, None, [[1500, 2700], [1480, 2720]])
    assert links(_tile_of(lane, far, aisle), 6168) == []
    # The way turns off one aisle into the next, and stops at the nearest road.
    along = (3, "parking_aisle", [[1641, 2625], [1641, 2650]])
    across = (4, "parking_aisle", [[1600, 2640], [1700, 2640]])
    street = (5, None, [[1660, 2500], [1660, 2800]])
    kept = links(_tile_of(lane, along, across, street), 6168)
    assert [(f["id"], points) for f, points in kept] == [
        (3, [(1641, 2625), (1641, 2640)]),
        (4, [(1641, 2640), (1660, 2640)]),
    ]


def test_miller_fields_lane_and_drive_meet():
    index = json.loads((DATA / "index.json").read_bytes())
    # Their ends in the source tile.
    lane, drive = [-741049665, 405698890], [-741049451, 405697912]
    decoder = zstandard.ZstdDecompressor()
    joined = False
    for i, (w, s, e, n, *_) in enumerate(index):
        if not (w <= lane[0] <= e and s <= lane[1] <= n):
            continue
        pack = (ASSETS / f"{i}.rds").read_bytes()
        count = struct.unpack_from("<I", pack, 4)[0]
        offset = 8 + count * 4
        for size in struct.unpack_from(f"<{count}I", pack, 8):
            for row in codec.decode(decoder.decompress(pack[offset + 32 : offset + size])):
                joined |= lane in row[-1] and drive in row[-1]
            offset += size
    assert joined


def test_freeway_mitres_match_split_ways_and_leave_forks_square():
    from metro_flyovers import end_cuts

    a, b, c = (-500, 0), (0, 0), (300, -400)
    assert end_cuts([[a, b], [b, c]]) == {(b, a): -32, (b, c): 32}
    assert not end_cuts([[a, b], [b, c], [b, (500, 0)]])


def test_high_trunk_decks_keep_their_order():
    from metro_flyovers import _deck_level

    assert _deck_level(12904560672, 8) == 6
    assert _deck_level(12904560612, 11) == 7
    assert _deck_level(12904560672, 3) == 3
    assert _deck_level(42, 8) == 8


def test_surveyed_old_centres_have_their_ways_between_buildings():
    from metro_flyovers import _frames

    audit = json.loads((DATA / "audit.json").read_bytes())
    for run in audit["ways_between_packs"]:
        found = set()
        for i in range(run["first"], run["first"] + run["packs"]):
            for header, _ in _frames(ASSETS / f"{i}.rds"):
                west, south, east, north, *_ = struct.unpack("<4i2d", header)
                x, y = _tile((south + north) / 2e7, (west + east) / 2e7)
                found.add(f"{x}-{y}")
        # A tile of fields or water may have none.
        assert found <= set(run["tiles"]) and len(found) > 0.9 * len(run["tiles"])


def test_no_surveyed_old_centre_lacks_its_ways_between_buildings():
    pytest.importorskip("mapbox_vector_tile")
    import restore_ways_between

    assert restore_ways_between._missing(json.loads((DATA / "audit.json").read_bytes())) == []
