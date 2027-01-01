#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "rasterio", "zstandard"]
# ///
"""Bake PHYLACINE 1.2.1 mammal range rasters into `data/ecology/phylacine_ranges.bin`.

Source:
  Faurby, S., Davis, M., Pedersen, R. O., Schowanek, S. D., Antonelli, A., & Svenning, J.C.
  (2018). PHYLACINE 1.2: The Phylogenetic Atlas of Mammal Macroecology. Ecology 99(11):2626,
  https://doi.org/10.1002/ecy.2443 (Dryad archival v1.2.0: https://doi.org/10.5061/dryad.bp26v20).
  Updated release v1.2.1: Faurby et al. (2020), https://doi.org/10.5281/zenodo.3690867,
  https://github.com/MegaPast2Future/PHYLACINE_1.2/releases/download/v1.2.1/PHYLACINE_1.2.1.zip
  Licence: CC0 1.0.

Usage:
    python3 tools/bakers/bake_phylacine_ranges.py
    python3 tools/bakers/bake_phylacine_ranges.py --input data/raw/phylacine/PHYLACINE_1.2.1.zip \\
        --output data/ecology/phylacine_ranges.bin --report

Binary layout (`TFP1`, little-endian):
  - magic:           4 bytes (`b"TFP1"`)
  - rows:            u16 (142)
  - cols:            u16 (360)
  - origin_x:        f64 (-17367529.0, EPSG:6933 Behrmann CEA west edge in metres)
  - origin_y:        f64 (7348382.0, north edge in metres)
  - step_x:          f64 (96486.27222222222, metres/col)
  - step_y:          f64 (-96514.95774647887, metres/row, north to south)
  - entry_count:     u16 (sorted alphabetically by UTF-8 key)
  - payload_raw_len: u32 (uncompressed bitmask bytes = plane_count * ceil(rows * cols / 8))
  - directory: repeated `entry_count` times:
      - key_len:       u8
      - key:           `key_len` UTF-8 bytes
      - flags:         u8 (bit 0 = has Present_natural plane, bit 1 = has Current plane)
      - natural_plane: u16 (0xFFFF when absent)
      - current_plane: u16 (0xFFFF when absent)
  - payload: single zstd frame (level 19, single-threaded) containing `plane_count` bitmasks,
    each `ceil(rows * cols / 8)` bytes, row-major north-to-south, col-major west-to-east, MSB-first.
"""

from __future__ import annotations

import argparse
import csv
import io
import struct
import sys
import zipfile
from pathlib import Path

import numpy as np
import zstandard as zstd
from rasterio.io import MemoryFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced  # noqa: E402

REPO = Path(__file__).resolve().parents[2]
DEFAULT_INPUT = REPO / "data" / "raw" / "phylacine" / "PHYLACINE_1.2.1.zip"
DEFAULT_OUTPUT = REPO / "data" / "ecology" / "phylacine_ranges.bin"

MAGIC = b"TFP1"
HEADER_FMT = "<4sHHddddHI"
EXPECTED_SHAPE = (142, 360)
EXPECTED_CRS = "EPSG:6933"
EXPECTED_TRANSFORM = (
    96486.27222222222,
    0.0,
    -17367529.0,
    0.0,
    -96514.95774647887,
    7348382.0,
    0.0,
    0.0,
    1.0,
)
ABSENT_PLANE = 0xFFFF
FLAG_NATURAL = 1
FLAG_CURRENT = 2
ZSTD_LEVEL = 19

# Time Fly lookup key -> PHYLACINE 1.2.1 accepted binomials (unioned per group).
GROUPS: dict[str, tuple[str, ...]] = {
    # Perched mammals
    "common_marmoset": ("Callithrix_jacchus",),
    "koala": ("Phascolarctos_cinereus",),
    "ring_tailed_lemur": ("Lemur_catta",),
    "three_toed_sloth": ("Bradypus_variegatus",),
    # Modern mammals
    "panda": ("Ailuropoda_melanoleuca",),
    "african_elephant": ("Loxodonta_africana",),
    "asian_elephant": ("Elephas_maximus",),
    "giraffe": ("Giraffa_camelopardalis",),
    "african_rhino": ("Ceratotherium_simum", "Diceros_bicornis"),
    "indian_rhino": ("Rhinoceros_unicornis",),
    "zebra": ("Equus_quagga", "Equus_grevyi", "Equus_zebra"),
    "moose": ("Alces_alces",),
    "kangaroo": ("Macropus_rufus", "Macropus_giganteus", "Macropus_fuliginosus"),
    "tapir": ("Tapirus_bairdii", "Tapirus_terrestris", "Tapirus_pinchaque"),
    "grizzly": ("Ursus_arctos",),
    "polar_bear": ("Ursus_maritimus",),
    "gorilla": ("Gorilla_gorilla", "Gorilla_beringei"),
    "orangutan": ("Pongo_pygmaeus", "Pongo_abelii"),
    "walrus": ("Odobenus_rosmarus",),
    "tiger": ("Panthera_tigris",),
    "lion": ("Panthera_leo",),
    "leopard": ("Panthera_pardus",),
    "snow_leopard": ("Panthera_uncia",),
    "armadillo": ("Dasypus_novemcinctus",),
    "giant_anteater": ("Myrmecophaga_tridactyla",),
    "sun_bear": ("Helarctos_malayanus",),
    # Hippos
    "common_hippo": ("Hippopotamus_amphibius",),
    "malagasy_hippo": ("Hippopotamus_lemerlei", "Hippopotamus_madagascariensis"),
    # Monkeys and gibbons
    "spider_monkey": ("Ateles_geoffroyi",),
    "black_spider_monkey": (
        "Ateles_paniscus",
        "Ateles_chamek",
        "Ateles_belzebuth",
        "Ateles_marginatus",
    ),
    "guereza": ("Colobus_guereza",),
    "douc": ("Pygathrix_nemaeus",),
    "hanuman_langur": (
        "Semnopithecus_entellus",
        "Semnopithecus_dussumieri",
        "Semnopithecus_priam",
        "Semnopithecus_schistaceus",
        "Semnopithecus_hector",
        "Semnopithecus_hypoleucos",
        "Semnopithecus_ajax",
    ),
    "lar_gibbon": ("Hylobates_lar",),
    # Aquatic mammals (manatee retains Atlantic/Caribbean box envelope to clip coarse Panama cell)
    "manatee": ("Trichechus_manatus", "Trichechus_inunguis", "Trichechus_senegalensis"),
    # Late-Quaternary (<= 130 ka) cenozoic mammals
    "woolly_mammoth": ("Mammuthus_primigenius",),
    "columbian_mammoth": ("Mammuthus_columbi",),
    "mastodon": ("Mammut_americanum",),
    "woolly_rhino": ("Coelodonta_antiquitatis",),
    "cave_lion": ("Panthera_spelaea",),
    "cave_bear": ("Ursus_spelaeus",),
    "giant_deer": ("Megaloceros_giganteus",),
    "elasmotherium": ("Elasmotherium_sibiricum",),
    "aurochs": ("Bos_primigenius",),
    "american_bison": ("Bison_bison",),
    "european_bison": ("Bison_bonasus",),
    "giant_buffalo": ("Pelorovis_antiquus",),
    "wild_yak": ("Bos_mutus",),
    "muskox": ("Ovibos_moschatus",),
    "ground_sloth": (
        "Catonyx_cuvieri",
        "Eremotherium_laurillardi",
        "Glossotherium_robustum",
        "Lestodon_armatus",
        "Megalonyx_jeffersonii",
        "Megatherium_americanum",
        "Megatherium_tarijense",
        "Mylodon_darwinii",
        "Nothrotheriops_shastensis",
        "Paramylodon_harlani",
        "Scelidodon_chiliensis",
        "Scelidotherium_leptocephalum",
        "Valgipes_bucklandi",
    ),
    "glyptodont": (
        "Doedicurus_clavicaudatus",
        "Glyptodon_clavipes",
        "Glyptodon_reticulatus",
        "Glyptotherium_cylindricum",
        "Glyptotherium_floridanum",
        "Hoplophorus_euphractus",
        "Neosclerocalyptus_paskoenis",
        "Neuryurus_trabeculatus",
        "Panochthus_tuberculatus",
    ),
    "smilodon": ("Smilodon_fatalis", "Smilodon_populator"),
    "diprotodon": ("Diprotodon_optatum",),
    "marsupial_lion": ("Thylacoleo_carnifex",),
    "straight_tusk": ("Elephas_antiquus", "Elephas_namadicus"),
    "stegodon": ("Stegodon_orientalis", "Stegodon_florensis", "Stegodon_trigonocephalus"),
}

# Synonyms verified against PHYLACINE's Synonymy_table_with_unaccepted_species.csv
# (plus taxonomic equivalents outside IUCN 2016-3 noted separately).
SYNONYMS_IN_TABLE: dict[str, str] = {
    "Loxodonta_cyclotis": "Loxodonta_africana",
    "Uncia_uncia": "Panthera_uncia",
    "Bos_grunniens": "Bos_mutus",
}

TAXONOMIC_EQUIVALENTS: dict[str, str] = {
    "Osphranter_rufus": "Macropus_rufus",
    "Syncerus_antiquus": "Pelorovis_antiquus",
    "Palaeoloxodon_antiquus": "Elephas_antiquus",
    "Palaeoloxodon_namadicus": "Elephas_namadicus",
}

UNMAPPED_MAMMALS: dict[str, str] = {
    "IcelandicHorse": "Introduced domestic/free-roaming horse (since 870 CE); not wild PHYLACINE",
    "Llama": "Domesticated/herded Andean llama (Lama_glama lumped into wild Lama_guanicoe)",
    "bactrian_camel": "Caravan camels; wild Camelus_ferus covers only 50 Gobi cells",
    "dromedary": "Caravan camels; Camelus_dromedarius is extinct in the wild (cur=0) and introduced in Australia",
    "platypus": "Retains finer boxes for pre-1900 lower Murray extirpation and 1928 Kangaroo Island introduction",
    "Bison_priscus": "Absent from PHYLACINE 1.2.1 (lumped into Bison lineage per metadata PDF)",
    "Hippopotamus_laloumena": "Absent from PHYLACINE 1.2.1 (Malagasy hippos use H. lemerlei and H. madagascariensis)",
}


def _read_csv(zf: zipfile.ZipFile, member: str) -> list[dict[str, str]]:
    with zf.open(member) as raw:
        text = io.TextIOWrapper(raw, encoding="utf-8-sig", newline="")
        return list(csv.DictReader(text))


def _check_synonyms(syn_rows: list[dict[str, str]]) -> None:
    for old_name, accepted in SYNONYMS_IN_TABLE.items():
        old_g, old_s = old_name.split("_", 1)
        found = False
        for row in syn_rows:
            if row["Binomial.1.2"] != accepted:
                continue
            pairs = (
                (row.get("Genus.1.1", ""), row.get("Species.1.1", "")),
                (row.get("Genus.1.0", ""), row.get("Species.1.0", "")),
                (row.get("EltonTraits.1.0.Genus", ""), row.get("EltonTraits.1.0.Species", "")),
                (row.get("IUCN.2016.3.Genus", ""), row.get("IUCN.2016.3.Species", "")),
                (row.get("Genus.1.2", ""), row.get("Species.1.2", "")),
            )
            if (old_g, old_s) in pairs:
                found = True
                break
        if not found:
            raise ValueError(f"Synonym {old_name} -> {accepted} not confirmed by PHYLACINE table")


def _read_raster(zf: zipfile.ZipFile, member: str, expected_cells: int | None = None) -> np.ndarray:
    data = zf.read(member)
    with MemoryFile(data) as mem:
        with mem.open() as ds:
            if ds.shape != EXPECTED_SHAPE:
                raise ValueError(f"{member}: shape {ds.shape} != {EXPECTED_SHAPE}")
            if str(ds.crs) != EXPECTED_CRS:
                raise ValueError(f"{member}: CRS {ds.crs} != {EXPECTED_CRS}")
            tf = tuple(ds.transform)
            if not all(abs(a - b) <= 1e-6 for a, b in zip(tf, EXPECTED_TRANSFORM, strict=True)):
                raise ValueError(f"{member}: transform {tf} != {EXPECTED_TRANSFORM}")
            arr = ds.read(1)
    # Note: v1.2.1 edited Current/Ceratotherium_simum and Current/Diceros_bicornis carry a
    # float32 nodata sentinel (-3.4e38) in header metadata rather than -1.7e308, but pixels
    # remain strictly binary {0.0, 1.0}.
    unique = set(np.unique(arr).tolist())
    if not unique.issubset({0.0, 1.0}):
        raise ValueError(f"{member}: non-binary raster values {sorted(unique)[:10]}")
    mask = arr == 1.0
    if expected_cells is not None and int(mask.sum()) != expected_cells:
        raise ValueError(
            f"{member}: occupied cell count {int(mask.sum())} != Spatial_metadata.csv {expected_cells}"
        )
    return mask


def _pack_mask(mask: np.ndarray) -> bytes:
    return np.packbits(mask.ravel(), bitorder="big").tobytes()


@traced
def bake_archive(
    archive_path: Path,
    groups: dict[str, tuple[str, ...]] = GROUPS,
) -> tuple[bytes, list[tuple[str, int, int, int]]]:
    """Read PHYLACINE zip and return `(binary_blob, stats)`.

    Each row in `stats` is `(key, species_count, present_natural_cells, current_cells)`.
    """
    with zipfile.ZipFile(archive_path, "r") as zf:
        meta_rows = _read_csv(zf, "Data/Ranges/Spatial_metadata.csv")
        meta = {r["Binomial.1.2"]: r for r in meta_rows}
        if groups is GROUPS:
            syn_rows = _read_csv(zf, "Data/Taxonomy/Synonymy_table_with_unaccepted_species.csv")
            _check_synonyms(syn_rows)

        # Cache per-species masks so no GeoTIFF is decoded twice.
        raw_planes: list[bytes] = []
        directory = bytearray()
        stats: list[tuple[str, int, int, int]] = []
        sorted_keys = sorted(groups)
        for key in sorted_keys:
            spp = groups[key]
            key_bytes = key.encode("utf-8")
            if not key_bytes or len(key_bytes) > 255:
                raise ValueError(f"invalid key length: {key!r}")
            nat_union = np.zeros(EXPECTED_SHAPE, dtype=bool)
            cur_union = np.zeros(EXPECTED_SHAPE, dtype=bool)
            for sp in spp:
                if sp not in meta:
                    raise ValueError(f"{key}: species {sp} missing from Spatial_metadata.csv")
                row = meta[sp]
                nat_union |= _read_raster(
                    zf,
                    f"Data/Ranges/Present_natural/{sp}.tif",
                    int(row["Number.Cells.Present.Natural.Range"]),
                )
                cur_union |= _read_raster(
                    zf,
                    f"Data/Ranges/Current/{sp}.tif",
                    int(row["Number.Cells.Current.Range"]),
                )
            flags = 0
            nat_idx = ABSENT_PLANE
            cur_idx = ABSENT_PLANE
            if nat_union.any():
                nat_idx = len(raw_planes)
                raw_planes.append(_pack_mask(nat_union))
                flags |= FLAG_NATURAL
            if cur_union.any():
                cur_idx = len(raw_planes)
                raw_planes.append(_pack_mask(cur_union))
                flags |= FLAG_CURRENT
            if flags == 0:
                raise ValueError(f"{key}: both Present_natural and Current are empty")
            if len(raw_planes) >= ABSENT_PLANE:
                raise ValueError("plane count exceeds u16 directory capacity")
            directory.extend(struct.pack("<B", len(key_bytes)))
            directory.extend(key_bytes)
            directory.extend(struct.pack("<BHH", flags, nat_idx, cur_idx))
            stats.append((key, len(spp), int(nat_union.sum()), int(cur_union.sum())))

    payload_raw = b"".join(raw_planes)
    compressor = zstd.ZstdCompressor(level=ZSTD_LEVEL, threads=1)
    payload_zstd = compressor.compress(payload_raw)
    header = struct.pack(
        HEADER_FMT,
        MAGIC,
        EXPECTED_SHAPE[0],
        EXPECTED_SHAPE[1],
        EXPECTED_TRANSFORM[2],
        EXPECTED_TRANSFORM[5],
        EXPECTED_TRANSFORM[0],
        EXPECTED_TRANSFORM[4],
        len(sorted_keys),
        len(payload_raw),
    )
    return header + bytes(directory) + payload_zstd, stats


@traced
def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--input", type=Path, default=DEFAULT_INPUT, help="PHYLACINE_1.2.1.zip")
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT, help="Output .bin path")
    parser.add_argument("--report", action="store_true", help="Print species/cell summary")
    args = parser.parse_args(argv)

    blob, stats = bake_archive(args.input)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(blob)

    if args.report:
        total_spp = len({s for spp in GROUPS.values() for s in spp})
        print(f"PHYLACINE 1.2.1: {len(stats)} groups, {total_spp} distinct species -> {args.output}")
        print(f"Output bytes: {len(blob):,}")
        for key, n_spp, n_nat, n_cur in stats:
            print(f"  {key:22s} spp={n_spp:2d}  Present_natural={n_nat:4d}  Current={n_cur:4d}")
        print("Verified synonyms in table:", SYNONYMS_IN_TABLE)
        print("Taxonomic equivalents:", TAXONOMIC_EQUIVALENTS)
        print("Unmapped mammals (kept on curated boxes):")
        for name, reason in UNMAPPED_MAMMALS.items():
            print(f"  {name}: {reason}")
    else:
        print(f"Wrote {len(stats)} groups ({len(blob):,} bytes) -> {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
