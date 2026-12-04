"""Read KK09's land_use (Kaplan & Krumhardt 2018, PANGAEA 10.1594/PANGAEA.893758, CC BY 3.0)
straight from its URL with HTTP range reads (nothing written to disk but the small output), keep
the chosen calendar years at full resolution, and write one .npz: per land_use variable a
(years, [other dims,] lat, lon) uint8 array of round(fraction x 254), 255 where there is no value,
plus lat, lon, years and the metadata found in the file (as JSON in "info").

Usage: python extract_kk09.py URL_OR_PATH OUT.npz [--years 1300,1400,...]
"""
import argparse, json, sys, time
import numpy as np
import h5py

DEFAULT_YEARS = [-1000, 0] + list(range(100, 1800, 100)) + [1800, 1850]


def open_source(src):
    if src.startswith("http"):
        import fsspec
        f = fsspec.open(src, "rb", block_size=8 * 2**20, cache_type="blockcache").open()
        return h5py.File(f, "r")
    return h5py.File(src, "r")


def attrs(obj):
    out = {}
    for k, v in obj.attrs.items():
        if k in ("DIMENSION_LIST", "REFERENCE_LIST"):
            continue
        if isinstance(v, bytes):
            v = v.decode("utf-8", "replace")
        elif isinstance(v, np.ndarray):
            v = v.tolist()
        elif isinstance(v, np.generic):
            v = v.item()
        out[k] = v if isinstance(v, (str, int, float, list)) else str(v)
    return out


def dim_names(h, var):
    names = []
    if "DIMENSION_LIST" in var.attrs:
        for refs in var.attrs["DIMENSION_LIST"]:
            names.append(h[refs[0]].name.rsplit("/", 1)[-1])
    return names


def main(argv=None):
    p = argparse.ArgumentParser()
    p.add_argument("src")
    p.add_argument("out")
    p.add_argument("--years", default=",".join(str(y) for y in DEFAULT_YEARS))
    a = p.parse_args(argv)
    want = [int(y) for y in a.years.split(",")]
    t0 = time.time()
    h = open_source(a.src)
    info = {"file_attrs": attrs(h), "vars": {}}
    def visit(name, obj):
        if isinstance(obj, h5py.Dataset):
            info["vars"][name] = {"shape": list(obj.shape), "dtype": str(obj.dtype),
                                  "chunks": list(obj.chunks) if obj.chunks else None,
                                  "dims": dim_names(h, obj), "attrs": attrs(obj)}
    h.visititems(visit)
    print(json.dumps(info, indent=1), flush=True)
    var_names = [n for n in info["vars"] if n.rsplit("/", 1)[-1].startswith("land_use")]
    if not var_names:
        sys.exit("no land_use variable")
    lat = h["lat"][:] if "lat" in h else h["latitude"][:]
    lon = h["lon"][:] if "lon" in h else h["longitude"][:]
    time_v = h["time"][:]
    tunits = info["vars"]["time"]["attrs"].get("units", "")
    print("time units:", tunits, "first/last:", time_v[:3], time_v[-3:], flush=True)
    # Calendar year CE of each time value (1 BCE = 0).
    tu = tunits.lower()
    if "bp" in tu or "before present" in tu or "before ad 1950" in tu:
        years = 1950 - time_v
    elif "since" in tu:
        base = tu.split("since")[1].strip()
        y0 = int(base.split("-")[0]) if base.split("-")[0].lstrip("-").isdigit() else 0
        if tu.startswith("year") or tu.startswith("common_year"):
            years = y0 + time_v
        elif tu.startswith("day"):
            years = y0 + time_v / 365.2425
        else:
            sys.exit(f"unknown time units {tunits}")
    else:
        years = time_v
    years = np.round(years).astype(int)
    print("years first/last:", years[:3], years[-3:], flush=True)
    idx = []
    for y in want:
        k = int(np.argmin(np.abs(years - y)))
        if abs(years[k] - y) > 5:
            sys.exit(f"no time step near {y}: nearest {years[k]}")
        idx.append(k)
    out = {"years": np.array(want), "lat": lat, "lon": lon,
           "info": np.array(json.dumps(info))}
    for vn in var_names:
        var = h[vn]
        dims = info["vars"][vn]["dims"]
        if len(dims) != var.ndim:
            dims = ["time"] + [f"d{i}" for i in range(var.ndim - 3)] + ["lat", "lon"]
        print("reading", vn, dims, var.shape, var.chunks, flush=True)
        fill = var.attrs.get("_FillValue", None)
        scale = var.attrs.get("scale_factor", None)
        offset = var.attrs.get("add_offset", None)
        tdim = dims.index("time") if "time" in dims else 0
        others = [d for i, d in enumerate(dims) if i != tdim and d not in ("lat", "lon", "latitude", "longitude")]
        arrays = {}
        for j, k in enumerate(idx):
            sl = [slice(None)] * var.ndim
            sl[tdim] = k
            raw = var[tuple(sl)]  # dims without time
            rest = [d for i, d in enumerate(dims) if i != tdim]
            raw = np.asarray(raw)
            miss = np.zeros(raw.shape, bool)
            if fill is not None:
                miss |= raw == np.asarray(fill).astype(raw.dtype)
            x = raw.astype(np.float64)
            if scale is not None:
                x = x * float(np.asarray(scale).ravel()[0])
            if offset is not None:
                x = x + float(np.asarray(offset).ravel()[0])
            miss |= ~np.isfinite(x) | (x < -0.01) | (x > 1.01)
            x[miss] = np.nan
            # Move lat, lon last.
            la = rest.index("lat") if "lat" in rest else rest.index("latitude")
            lo = rest.index("lon") if "lon" in rest else rest.index("longitude")
            order = [i for i in range(len(rest)) if i not in (la, lo)] + [la, lo]
            x = np.transpose(x, order)
            arrays.setdefault("scen", [i for i in order[:-2]])
            arrays.setdefault("data", []).append(x)
            print(f"  year {want[j]} (file {years[k]}) done, {time.time()-t0:.0f} s", flush=True)
        data = np.stack(arrays["data"])  # (years, [scenario,] lat, lon)
        code = np.where(np.isnan(data), 255, np.round(np.clip(data, 0, 1) * 254)).astype(np.uint8)
        out[vn.replace("/", "__")] = code
    np.savez_compressed(a.out, **out)
    print("wrote", a.out, f"{time.time()-t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
