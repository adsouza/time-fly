"""Generate the canyon dams' gorges (data/hydrology/gorges.json, ids gdw-N) and their walls
(data/landmarks/dam_walls.json) from Copernicus GLO-90 and the reservoir table.

Usage:
    git show 45d89b6:data/landmarks/dam_walls.json > fitted_walls.json   # PR 352's wall fit
    python3 tools/bakers/bake_dam_gorges.py --dem DIR --fitted fitted_walls.json

DIR holds the GLO-90 tiles round the dams (Copernicus_DSM_COG_30_<N|S>yy_00_<E|W>xxx_00_DEM.tif,
from s3://copernicus-dem-90m). The fitted walls are the generator of PR 352's round 4 (the wall's
line across the valley at each reservoir's dam), kept in that branch's history.


For each dam (anchor, yaw from the generated wall fit): the river's path below the wall follows the
DSM's drainage (priority flood); the arm above it follows the reservoir's flat water surface to where
the arm is wider than the 1' terrain can miss. Floors: the DSM's lower envelope downstream less the
river's depth; upstream, the tailwater floor rising at the river's grade to the drawn ground.
"""
import heapq, json, math, os, sys
import re
import numpy as np, rasterio, rasterio.merge
from scipy import ndimage
from scipy.ndimage import map_coordinates
from skimage.graph import route_through_array
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

DEM = None  # set from --dem
HALF_DEG = 0.25
DEPTH = 3.0
GAP_MIN = 30.0          # gap (drawn ground over tailwater) below which a dam needs no gorge
STOP_GAP = 12.0         # the downstream reach ends where the drawn ground comes within this of the floor
STOP_RUN_M = 2500.0     # ... for this long
MAX_DOWN_M, MAX_UP_M = 6_000.0, 15_000.0
ARM_WIDE_M = 1300.0     # the arm reach ends where the lake is wider than this
STEP_M = 300.0
RAMP_M = 1500.0
RAMP_DOWN_M = 3000.0
M = 111195.0

@traced
def tile(lat, lon):
    la, lo = math.floor(lat), math.floor(lon)
    ns = f"{'N' if la >= 0 else 'S'}{abs(la):02d}"; ew = f"{'E' if lo >= 0 else 'W'}{abs(lo):03d}"
    return f'{DEM}/Copernicus_DSM_COG_30_{ns}_00_{ew}_00_DEM.tif'

@traced
def mosaic(lat, lon):
    paths = {tile(lat + a, lon + b) for a in (-HALF_DEG, 0, HALF_DEG) for b in (-HALF_DEG, 0, HALF_DEG)}
    srcs = [rasterio.open(p) for p in sorted(paths) if os.path.exists(p)]
    if not srcs:
        return None
    # Tiles above 50° have coarser longitude spacing: merge onto the finest grid.
    res = min(abs(s.transform.a) for s in srcs), min(abs(s.transform.e) for s in srcs)
    arr, tr = rasterio.merge.merge(srcs, bounds=(lon - HALF_DEG, lat - HALF_DEG, lon + HALF_DEG, lat + HALF_DEG),
                                   res=res, nodata=-32767)
    a = arr[0].astype(float)
    a[a < -1000] = np.nan
    return a, tr

@traced
def priority_flood_parents(h, floor_first=False, outlet=None):
    """Parent (flat index of the cell that flooded it) for every cell, and the cells in the order
    they were flooded (every cell after its parent); edges and NaN drain out. With floor_first,
    cells under the same spill level flood lowest first, so a filled hollow (a valley behind a
    dam on the DEM) drains along its floor rather than outward from the spill point. With an
    outlet (a flat index), everything drains to that one cell instead, so a river entering
    across the edge of the box carries its whole reach rather than leaving by the edge."""
    R, C = h.shape
    parent = np.full(R * C, -1, dtype=np.int64)
    seen = np.zeros(R * C, dtype=bool)
    hf = np.where(np.isnan(h), -1e9, h).ravel()
    pq = []
    if outlet is not None:
        seen[outlet] = True; heapq.heappush(pq, (hf[outlet], 0, 0, outlet))
    else:
        for r in range(R):
            for c in (0, C - 1):
                i = r * C + c; seen[i] = True; heapq.heappush(pq, (hf[i], 0, 0, i))
        for c in range(C):
            for r in (0, R - 1):
                i = r * C + c
                if not seen[i]:
                    seen[i] = True; heapq.heappush(pq, (hf[i], 0, 0, i))
        nan = np.isnan(h).ravel()
        for i in np.flatnonzero(nan):
            if not seen[i]:
                seen[i] = True; heapq.heappush(pq, (-1e9, 0, 0, i))
    k = 0
    order = []
    while pq:
        z, _, _, i = heapq.heappop(pq)
        order.append(i)
        r, c = divmod(i, C)
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                if dr == 0 and dc == 0: continue
                rr, cc = r + dr, c + dc
                if 0 <= rr < R and 0 <= cc < C:
                    j = rr * C + cc
                    if not seen[j]:
                        seen[j] = True; parent[j] = i; k += 1
                        heapq.heappush(pq, (max(hf[j], z), hf[j] if floor_first else 0, k, j))
    return parent, np.array(order, dtype=np.int64)


@traced
def accumulation(parent, order):
    """Cells draining through each cell (itself included), from the flood order run backwards."""
    acc = np.ones(len(parent), dtype=np.int64)
    for i in order[::-1]:
        p = parent[i]
        if p >= 0:
            acc[p] += acc[i]
    return acc

@traced
def one(w, r, walls):
    lat0, lon0 = w['anchor']; yaw = math.radians(w['yaw_deg'])
    mz = mosaic(lat0, lon0)
    if mz is None: return 'no dem'
    a, tr = mz
    R, C = a.shape
    kx = M * math.cos(math.radians(lat0)) * abs(tr.a)   # metres per pixel, x
    ky = M * abs(tr.e)
    cell = (kx + ky) / 2
    def rc(lat, lon):
        c, rr = ~tr * (lon, lat); return int(rr), int(c)
    def ll(rr, c):
        lon, lat = tr * (c + 0.5, rr + 0.5); return lat, lon
    def off(x, z):
        bz = yaw + math.pi / 2
        dn = x * math.cos(yaw) + z * math.cos(bz); de = x * math.sin(yaw) + z * math.sin(bz)
        return lat0 + dn / M, lon0 + de / (M * math.cos(math.radians(lat0)))
    # Drawn ground: 1' block means, bilinear.
    k = max(1, round((1 / 60) / abs(tr.e))); kc = max(1, round((1 / 60) / abs(tr.a)))
    H, W = R // k * k, C // kc * kc
    blk = np.nanmean(a[:H, :W].reshape(H // k, k, W // kc, kc), axis=(1, 3))
    def drawn(rr, c):
        return float(map_coordinates(blk, [[rr / k - 0.5], [c / kc - 0.5]], order=1, mode='nearest')[0])
    level = r['level_m']
    # Which side is downstream: the lake side sits at the level, the tail side well below it.
    def side_min(sign):
        vals = []
        for z in range(150, 901, 60):
            for x in range(-int(w['length_m'] / 2), int(w['length_m'] / 2) + 1, 60):
                rr, c = rc(*off(x, sign * z))
                if 0 <= rr < R and 0 <= c < C and np.isfinite(a[rr, c]):
                    vals.append(a[rr, c])
        return min(vals) if vals else np.nan
    lo_down, lo_up = side_min(-1), side_min(1)
    flipped = False
    if lo_up < lo_down - 10:
        flipped = True
        yaw = yaw + math.pi
    if not (min(lo_up, lo_down) < level - 8):
        return f'no tailwater below the level ({lo_down:.0f}/{lo_up:.0f} vs {level})'
    # --- downstream: from the lowest cell 150-900 m below the wall, follow the drainage.
    best = None
    for z in range(150, 901, 60):
        for x in range(-int(w['length_m'] / 2), int(w['length_m'] / 2) + 1, 60):
            rr, c = rc(*off(x, -z))
            if 0 <= rr < R and 0 <= c < C and np.isfinite(a[rr, c]) and (best is None or a[rr, c] < best[0]):
                best = (a[rr, c], rr, c)
    if best is None: return 'no tailwater'
    parent, order = priority_flood_parents(a)
    i = best[1] * C + best[2]
    down = []
    length = 0.0
    while i >= 0 and length < MAX_DOWN_M:
        rr, c = divmod(i, C)
        if down:
            pr, pc = down[-1]
            length += math.hypot((rr - pr) * ky, (c - pc) * kx)
        down.append((rr, c))
        i = parent[i]
    if len(down) < 10: return 'short downstream path'
    # Wall-face start: the tailwater start, joined to the dam's anchor.
    ar, ac = rc(lat0, lon0)
    # --- upstream: the lake's flat surface joined to a point 300 m above the wall.
    lake = np.isfinite(a) & (np.abs(a - level) <= 1.5)
    lab, _ = ndimage.label(lake)
    seed = None
    for z in range(150, 1201, 60):
        for x in range(-int(w['length_m'] / 2), int(w['length_m'] / 2) + 1, 60):
            rr, c = rc(*off(x, z))
            if 0 <= rr < R and 0 <= c < C and lab[rr, c]:
                seed = (rr, c); break
        if seed: break
    up = []
    if seed:
        arm = lab == lab[seed]
        dist = ndimage.distance_transform_edt(arm) * cell
        # the arm's far end: the widest point of the lake joined to the seed
        far = np.unravel_index(np.argmax(dist), dist.shape)
        cost = np.where(arm, 1.0 / (1.0 + dist / 60.0) ** 2, 1e6)
        idx, _ = route_through_array(cost, far, seed, fully_connected=True, geometric=True)
        # keep from the first point (going downstream) after which the arm stays narrower than ARM_WIDE_M
        wide = [dist[p] * 2 > ARM_WIDE_M for p in idx]
        start = 0
        for j in range(len(idx) - 1, -1, -1):
            if wide[j]:
                start = j; break
        up = idx[start:]
        # cap length
        L = 0.0; keep = [up[-1]]
        for p, q in zip(up[::-1][1:], up[::-1][:-1]):
            L += math.hypot((p[0] - q[0]) * ky, (p[1] - q[1]) * kx)
            if L > MAX_UP_M: break
            keep.append(p)
        up = keep[::-1]
    elif r.get('fill_year'):
        # No lake surface on the DEM above the wall (it predates the filling, or its surface is off
        # the table's level): follow the drainage upstream instead, from the busiest cell 150-900 m above
        # the wall along the busiest inflow, so the reservoir's water still reaches the wall.
        parent, order = priority_flood_parents(a, floor_first=True, outlet=best[1] * C + best[2])
        acc = accumulation(parent, order)
        start = None
        # at least 600 m either side: a fitted wall's yaw can be off enough to miss the river
        span = max(int(w['length_m'] / 2), 600)
        for z in range(150, 901, 60):
            for x in range(-span, span + 1, 60):
                rr, c = rc(*off(x, z))
                if 0 <= rr < R and 0 <= c < C and np.isfinite(a[rr, c]):
                    i = rr * C + c
                    if start is None or acc[i] > acc[start]:
                        start = i
        # Only as far as the reservoir would drown: stop once the drainage climbs out of the water
        # (three cells running at or above a metre under the level), never up a dry side valley.
        trace = []
        L = 0.0
        above = 0
        i = start
        while i is not None and L <= MAX_UP_M:
            rr, c = divmod(i, C)
            above = above + 1 if not (a[rr, c] < level - 1.0) else 0
            if above >= 3:
                trace = trace[:len(trace) - 2]
                break
            if trace:
                pr, pc = trace[-1]
                L += math.hypot((rr - pr) * ky, (c - pc) * kx)
            trace.append((rr, c))
            nxt = None
            for dr_ in (-1, 0, 1):
                for dc_ in (-1, 0, 1):
                    q_r, q_c = rr + dr_, c + dc_
                    if (dr_ or dc_) and 0 <= q_r < R and 0 <= q_c < C:
                        j = q_r * C + q_c
                        if parent[j] == i and (nxt is None or acc[j] > acc[nxt]):
                            nxt = j
            i = nxt
        if len(trace) >= 10:
            up = trace[::-1]
    # Path: up (lake) -> anchor -> down (tailwater drainage), simplified to 20 m and cut into pieces
    # of at most STEP_M, so the line keeps to the river's bends.
    from shapely.geometry import LineString
    def xy(lat, lon): return ((lon - lon0) * M * math.cos(math.radians(lat0)), (lat - lat0) * M)
    def to_ll(x, y):
        lat = lat0 + y / M; return lat, lon0 + x / (M * math.cos(math.radians(lat0)))
    dam_xy = (0.0, 0.0)
    def cut(cells):
        line = [xy(*ll(*p)) for p in cells]
        if len(line) < 2: return line
        g = LineString(line).simplify(20.0)
        out = [g.coords[0]]
        for p, q in zip(g.coords[:-1], g.coords[1:]):
            n = max(1, math.ceil(math.dist(p, q) / STEP_M))
            out += [(p[0] + (q[0] - p[0]) * t / n, p[1] + (q[1] - p[1]) * t / n) for t in range(1, n + 1)]
        return out
    upl = cut(up + [(ar, ac)]) if up else [dam_xy]
    dnl = cut([(ar, ac)] + down)
    upl[-1] = dam_xy; dnl[0] = dam_xy
    pts = upl[:-1] + dnl
    di = len(upl) - 1
    s = [0.0]
    for p, q in zip(pts[1:], pts[:-1]): s.append(s[-1] + math.dist(p, q))
    s = np.array(s) - s[di]
    LL = [to_ll(*p) for p in pts]
    dr = np.array([drawn(*rc(*p)) for p in LL])
    # The river's profile from the drainage cells themselves: a 25th percentile over ~1.2 km, made
    # to fall monotonically (pool-adjacent violators), so lone low pixels can't drop the floor.
    dz = np.array([a[p] for p in down], dtype=float)
    ds = [0.0]
    for p, q in zip(down[1:], down[:-1]): ds.append(ds[-1] + math.hypot((p[0] - q[0]) * ky, (p[1] - q[1]) * kx))
    ds = np.array(ds) + math.hypot((down[0][0] - ar) * ky, (down[0][1] - ac) * kx)
    win = max(3, int(1500 / cell))
    prof = np.array([np.nanpercentile(dz[max(0, j - win // 2): j + win // 2 + 1], 10) for j in range(len(dz))])
    # PAV for a non-increasing fit
    vals, wts, cnt = [], [], []
    for v in prof:
        vals.append(v); wts.append(1.0); cnt.append(1)
        while len(vals) > 1 and vals[-2] < vals[-1]:
            v2 = (vals[-2] * wts[-2] + vals[-1] * wts[-1]) / (wts[-2] + wts[-1])
            wts[-2] += wts[-1]; cnt[-2] += cnt[-1]; vals[-2] = v2; vals.pop(); wts.pop(); cnt.pop()
    fit = np.concatenate([[v] * c for v, c in zip(vals, cnt)])
    # map the drainage profile onto the simplified line by distance along (the two differ by the
    # bends the simplification cut, a few percent)
    fl = np.full(len(LL), np.nan)
    scale = ds[-1] / max(s[-1], 1.0)
    for j in range(di, len(LL)):
        fl[j] = np.interp(s[j] * scale, ds, fit)
    # stop downstream where the drawn ground has come within STOP_GAP of the floor for STOP_RUN_M
    end = len(LL) - 1; run = 0.0
    for j in range(di + 1, len(LL)):
        run = run + (s[j] - s[j - 1]) if dr[j] - fl[j] < STOP_GAP else 0.0
        if run >= STOP_RUN_M:
            end = j; break
    grade = max(0.0002, min(0.005, (fl[di] - fl[end]) / max(s[end], 1.0)))
    for j in range(di - 1, -1, -1):
        fl[j] = fl[j + 1] + grade * (s[j + 1] - s[j])
    first = di
    for j in range(0, di):
        if fl[j] < dr[j] - 5:
            first = j; break
    first = max(0, first - 1)
    fl = fl - DEPTH
    # Ramps at the ends, so the trench doesn't stop in a cliff: over RAMP_M the floor climbs to the
    # drawn ground (upstream no higher than a metre under the lake's level, which must cover it).
    def ramp(js, top):
        if not js: return
        j0 = js[0]
        for j in js:
            t = min(1.0, abs(s[j] - s[j0]) / RAMP_M)
            fl[j] = max(fl[j], fl[j0] + (top(j) - fl[j0]) * t)
    up_top = lambda j: min(dr[j], level - 1.0)
    jr = [j for j in range(first, di) if s[j] - s[first] <= RAMP_M]
    if jr and dr[first] - fl[first] > 15:
        j_start = jr[-1]
        ramp(list(range(j_start, first - 1, -1)), up_top)
    jd = [j for j in range(end, di, -1) if s[end] - s[j] <= RAMP_DOWN_M]
    wet_end = end
    if jd and dr[end] - fl[end] > 15:
        ramp(list(range(jd[-1], end + 1)), lambda j: dr[j])
        wet_end = jd[-1]  # the river stops where the dry ramp starts
    # Half width: the area within 8 m of the river's level round each drainage cell of the first
    # 3 km (a disc of 300 m), over the disc's diameter; median, clamped.
    rad = int(300 / cell)
    yy, xx = np.mgrid[-rad:rad + 1, -rad:rad + 1]
    disc = (yy * ky) ** 2 + (xx * kx) ** 2 <= 300.0 ** 2
    halves = []
    for j, (rr, c) in enumerate(down):
        if ds[j] > 3000: break
        if rr - rad < 0 or c - rad < 0 or rr + rad >= R or c + rad >= C: continue
        sub = a[rr - rad: rr + rad + 1, c - rad: c + rad + 1]
        low = (sub <= fit[j] + 8) & disc
        halves.append(low.sum() * kx * ky / 600.0 / 2)
    half = float(np.clip(np.median(halves) if halves else 50, 30, 120))
    idx = list(range(first, end + 1))
    if len(idx) < 3 or end <= di: return 'reach too short'
    dam = di - first
    points = [[round(LL[j][0], 5), round(LL[j][1], 5), round(float(fl[j]), 1), round(half, 0)] for j in idx]
    # water: river before the fill year everywhere; from it the lake over the arm, the river below
    fill = r.get('fill_year')
    n = len(points) - 1
    wet = wet_end - first
    waters = []
    if dam > 0 and fill:
        waters.append({'until': fill, 'first': 0, 'last': wet, 'depth_m': DEPTH,
                       'note': f"The river before {w['dam']} Dam closed"})
        waters.append({'from': fill, 'first': 0, 'last': dam, 'level_m': level,
                       'note': f"{r['name']} behind {w['dam']} Dam, at the game's level for it (from {fill})"})
        waters.append({'from': fill, 'first': dam, 'last': wet, 'depth_m': DEPTH,
                       'note': f"The river below {w['dam']} Dam"})
    else:
        waters.append({'first': 0, 'last': wet, 'depth_m': DEPTH, 'note': f"The river below {w['dam']} Dam"})
    return {'id': f"gdw-{w['gdw_id']}", 'name': f"The gorge at {w['dam']} Dam ({r['name']})",
            'from': -10000, 'points': points, 'waters': waters,
            '_dam': dam, '_flipped': flipped, '_up_m': -float(s[first]), '_down_m': float(s[end]), '_grade': grade,
            '_gap': None}


@traced
def screen(fitted):
    """gdw id -> gap (m): the drawn (1' mean) ground at the dam over the lowest DSM below it."""
    out = {}
    for w in json.load(open(fitted))['walls']:
        lat, lon = w['anchor']; yaw = math.radians(w['yaw_deg'])
        mz = mosaic(lat, lon)
        if mz is None: continue
        a, tr = mz
        k = max(1, round((1 / 60) / abs(tr.e))); kc = max(1, round((1 / 60) / abs(tr.a)))
        H, W = a.shape[0] // k * k, a.shape[1] // kc * kc
        blk = np.nanmean(a[:H, :W].reshape(H // k, k, W // kc, kc), axis=(1, 3))
        c, r = ~tr * (lon, lat)
        drawn = float(map_coordinates(blk, [[r / k - 0.5], [c / kc - 0.5]], order=1)[0])
        tail = []
        for z in range(150, 1600, 90):
            for x in range(-300, 301, 90):
                bz = yaw + math.pi / 2
                dn = x * math.cos(yaw) - z * math.cos(bz); de = x * math.sin(yaw) - z * math.sin(bz)
                cc, rr = ~tr * (lon + de / (M * math.cos(math.radians(lat))), lat + dn / M)
                rr, cc = int(rr), int(cc)
                if 0 <= rr < a.shape[0] and 0 <= cc < a.shape[1] and np.isfinite(a[rr, cc]):
                    tail.append(a[rr, cc])
        if tail:
            out[w['gdw_id']] = {'gdw_id': w['gdw_id'], 'gap': drawn - min(tail)}
    return out

@traced
def bake(root, fitted):
    res_path = f'{root}/data/hydrology/reservoir_lakes.json'
    walls = json.load(open(fitted))['walls']
    res = {r['gdw_id']: r for r in json.load(open(res_path))['reservoirs'] if 'gdw_id' in r}
    gaps = screen(fitted)
    gen_all = []
    for w in walls:
        if gaps.get(w['gdw_id'], {}).get('gap', 0) < GAP_MIN: continue
        try:
            e = one(w, res[w['gdw_id']], walls)
        except Exception as ex:  # noqa: BLE001 - a survey: report and go on
            print(w['gdw_id'], w['dam'], 'failed', ex); continue
        if isinstance(e, str):
            print(w['gdw_id'], w['dam'], e); continue
        gen_all.append(e)
    finish(root, fitted, gen_all)

@traced
def finish(root, fitted, gen_all):
    ROOT = root
    # Named landmarks with their own gorge (Itaipu, Akosombo, Glen Canyon, Hoover, Three Gorges); Dry Falls' line crosses Grand Coulee's.
    # The named Kariba, Grand Coulee and Tarbela reaches retain the surveyed crest crossing.
    DROP = {30, 61, 63, 105, 106, 146, 153, 311, 316}
    gen = [e for e in gen_all if int(e['id'][4:]) not in DROP]
    # A floor that disagrees with the published height (crest over floor more than 1.5 times it
    # plus 30 m, or under half of it) read the DSM wrongly (Glen Canyon's noise, Finchaa's escarpment).
    fw = {w['gdw_id']: w for w in json.load(open(fitted))['walls']}
    def agrees(e):
        w = fw[int(e['id'][4:])]
        h = w['crest_m'] - e['points'][e['_dam']][2]
        return 0.5 * w['height_m'] <= h <= 1.5 * w['height_m'] + 30
    for e in gen:
        if not agrees(e):
            print(e['id'], fw[int(e['id'][4:])]['dam'], 'floor disagrees with the published height')
    gen = [e for e in gen if agrees(e)]
    walls = {w['gdw_id']: w for w in json.load(open(fitted))['walls']}
    res = {r['gdw_id']: r for r in json.load(open(f'{ROOT}/data/hydrology/reservoir_lakes.json'))['reservoirs'] if 'gdw_id' in r}
    SOURCE = ("Generated by tools/bakers/bake_dam_gorges.py from Copernicus GLO-90 (DSM, 3 arc seconds; "
              "GLO-90 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under "
              "COPERNICUS by the European Union and ESA) and the reservoir table (Global Dam Watch v1.0 dam and "
              "level), 2026-12-11. The line below the wall follows the DSM's drainage for up to 6 km; above it, "
              "the reservoir's flat surface while its arm is narrower than 1.3 km. Floors: the drainage's 10th "
              "percentile over 1.5 km, made to fall downstream, less 3 m of river; upstream the floor rises at "
              "the reach's fall and ramps onto the drawn ground over 1.5 km (under the lake's level); downstream "
              "it ramps dry onto the drawn ground over 3 km where the drawn valley is still higher. Floor width: "
              "the land within 8 m of the river's level round the first 3 km, clamped to 60 to 240 m.")
    def dam_name(d):
        return d if d.lower().endswith(' dam') else f'{d} Dam'
    out = []
    for e in gen:
        g = int(e['id'][4:])
        w, r = walls[g], res[g]
        dn = dam_name(w['dam'])
        e['name'] = f"The gorge at {dn} ({r['name']})"
        for wt in e['waters']:
            wt['note'] = wt['note'].replace(f"{w['dam']} Dam", dn)
        e['source'] = SOURCE
        out.append({k: e[k] for k in ('id', 'name', 'source', 'from', 'points', 'waters')})
    gor = json.load(open(f'{ROOT}/data/hydrology/gorges.json'))
    gor['gorges'] = [x for x in gor['gorges'] if not x['id'].startswith('gdw-')] + out
    txt = json.dumps(gor, ensure_ascii=False, indent=1)
    # keep points one per line
    txt = re.sub(r'\[\n\s+(-?[\d.]+),\n\s+(-?[\d.]+),\n\s+(-?[\d.]+),\n\s+(-?[\d.]+)\n\s+\]', r'[\1, \2, \3, \4]', txt)
    open(f'{ROOT}/data/hydrology/gorges.json', 'w').write(txt + '\n')
    # walls: one per gorge, seated on the gorge's floor at the dam
    rows = []
    for e, src in zip(out, gen):
        g = int(e['id'][4:]); w = dict(walls[g]); r = res[g]
        p = e['points'][src['_dam']]
        floor, half = p[2], p[3]
        # the generator may have found the reservoir on the wall's other side
        lat0, lon0 = w['anchor']
        yaw = w['yaw_deg']
        if src.get('_flipped'):
            yaw = (yaw + 180.0) % 360.0
        crest = w['crest_m']
        h = round(crest - floor, 1)
        carved = 2 * (half + h / 1.25) + 40
        L = round(min(4000.0, max(w['length_m'], carved)), 0)
        rows.append({'gdw_id': g, 'dam': w['dam'], 'anchor': [round(p[0], 6), round(p[1], 6)],
                     'yaw_deg': round(yaw, 1), 'length_m': L, 'crest_m': crest, 'height_m': h,
                     'style': w['style'] if h < 60 or L / h >= 8 or w['style'] == 'concrete' else 'concrete',
                     'built': w['built']})
    walls_doc = {'version': 1,
                 'description': "Simple walls at the reservoir table's canyon dams (those with a generated gorge "
                                "in data/hydrology/gorges.json), standing on the gorge's floor from the reservoir's fill year.",
                 'sources': ["Global Dam Watch v1.0 (Lehner et al. 2024, CC BY 4.0): dam, barrier points and lengths; "
                             "Copernicus GLO-90 DSM (© DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH "
                             "2014-2018, provided under COPERNICUS by the European Union and ESA): the wall's line across "
                             "the valley and the gorge's floor; GRanD v1.3 fill years"],
                 'walls': rows}
    txt = json.dumps(walls_doc, ensure_ascii=False, indent=1)
    txt = re.sub(r'\{\n\s+("gdw_id".*?)\n\s+\}', lambda m: '{' + ' '.join(l.strip() for l in m.group(1).split('\n')) + '}', txt, flags=re.S)
    open(f'{ROOT}/data/landmarks/dam_walls.json', 'w').write(txt + '\n')
    print(len(out), 'gorges,', len(rows), 'walls; heights', sorted(r['height_m'] for r in rows)[:5], sorted(r['height_m'] for r in rows)[-5:])


if __name__ == '__main__':
    import argparse
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--dem', required=True)
    ap.add_argument('--fitted', required=True)
    ap.add_argument('--root', default=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
    args = ap.parse_args()
    configure(None)
    DEM = args.dem
    bake(args.root, args.fitted)
