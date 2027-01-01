#!/usr/bin/env bash
# The #[ignore]d tests that read the real bake (globe, tiles and climate under
# crates/timefly/assets/data/), split into the ones CI runs (ci.yml's `real-data` job) and the
# ones left to hand runs (surveys that only print, timings, diagnosis dumps, exhaustive sweeps).
#
#   real-data-tests.sh check [ROOT]   fail unless every ignored test whose reason names the real
#                                     bake, the climate grids or assets/ is on exactly one list,
#                                     and every listed test exists, ignored, where it is listed
#   real-data-tests.sh run [ARGS...]  run the CI list, one cargo test per test binary, with
#                                     ARGS before `--` (e.g. --profile ci-test)
#
# `run` reads three variables:
#   REAL_DATA_SUITE=all|core|game     core: the timefly_core and timefly_worldgen binaries;
#                                     game: the rest (default all)
#   REAL_DATA_SHARD=K/N               run the K-th of N shards of the suite, balanced by COST
#                                     (default 1/1)
#   REAL_DATA_RIVERS=true|false       false leaves out RIVER_HISTORY (default true)
#
# A new real-data test fails `check` until it is added to RUN or MANUAL below.
set -euo pipefail

# "package test-binary function", for crates/<package>/tests/<test-binary>.rs.
RUN=(
  "timefly_worldgen real_bake_region modern_path_on_the_real_bake"
  "timefly_worldgen real_bake_region everest_tile_keeps_its_peak_in_f16"
  "timefly_worldgen real_bake_region volcano_flight_floors_on_real_tiles"
  "timefly_worldgen real_bake_region volcano_catalog_on_real_tiles"
  "timefly_worldgen real_bake_region volcano_island_reconstructions_on_real_tiles"
  "timefly_worldgen real_bake_region dry_snowline_on_the_real_bake"
  "timefly_worldgen real_bake_region grand_canyon_relief"
  "timefly_worldgen real_bake_region listed_falls_stand_in_their_rivers"
  "timefly_worldgen real_bake_region rivers_that_meet_are_one_water"
  "timefly_worldgen real_bake_region glaciers_lie_where_they_are_mapped"
  "timefly_worldgen real_bake_region ice_shelves_end_when_they_broke_up"
  "timefly_worldgen real_bake_region churchill_falls_stands_in_its_river_before_the_power_station"
  "timefly_worldgen real_bake_region san_franciscos_hills_stand_at_their_surveyed_heights"
  "timefly_worldgen real_bake_region desert_band_share"
  "timefly_worldgen real_bake_region todays_lakes_on_the_real_overview"
  "timefly_worldgen real_bake_region past_closed_basins_keep_to_todays_lakes"
  "timefly_worldgen real_bake_region unsounded_lakes_are_deep_in_past_eras"
  "timefly_worldgen real_bake_region weishan_lake_holds_water_from_the_canal_on"
  "timefly_worldgen real_bake_region the_lenas_arms_part_without_crossing"
  "timefly_worldgen real_bake_region ice_age_central_europe_is_tundra_or_steppe"
  "timefly_worldgen real_bake_region ice_age_shelf_is_tundra_or_steppe"
  "timefly_worldgen real_bake_region sahara_at_10_ka_is_greener_where_the_grids_are_wetter"
  "timefly_worldgen real_bake_region the_indus_in_2260_bce_has_villages_above_the_floodplain"
  "timefly_worldgen real_bake_region harappan_towns_stand_by_their_rivers"
  "timefly_worldgen real_bake_region sumerian_towns_stand_by_the_euphrates"
  "timefly_worldgen real_bake_region the_yellow_river_ran_past_xuzhou_to_the_yellow_sea"
  "timefly_worldgen real_bake_region the_brahmaputra_ran_past_mymensingh"
  "timefly_worldgen real_bake_region the_niles_old_branches_ran_past_bubastis_and_naukratis"
  "timefly_worldgen real_bake_region the_tigris_ran_past_girsu_and_lagash"
  "timefly_worldgen real_bake_region the_yellow_river_ran_north_past_dezhou"
  "timefly_worldgen real_bake_region the_indus_ran_past_nasarpur"
  "timefly_worldgen real_bake_region the_mississippi_ran_down_its_older_courses"
  "timefly_worldgen real_bake_region ancient_towns_build_at_their_archaeological_sites_in_eurasia"
  "timefly_worldgen real_bake_region ancient_towns_build_at_their_archaeological_sites_in_africa"
  "timefly_worldgen real_bake_region ancient_towns_build_at_their_archaeological_sites_in_the_americas"
  "timefly_worldgen real_bake_region saadiyat_joins_the_guggenheim_terrace"
  "timefly_worldgen real_bake_region sermermiut_stands_on_the_north_shore_in_1776"
  "timefly_worldgen real_bake_region nuuk_stands_on_its_peninsula_in_the_present"
  "timefly_worldgen real_bake_region metro_chronology_places_districts_at_the_occupied_site_in_the_americas_and_asia"
  "timefly_worldgen real_bake_region metro_chronology_places_districts_at_the_occupied_site_in_the_levant"
  "timefly_worldgen real_bake_region metro_chronology_places_districts_at_the_occupied_site_elsewhere"
  "timefly_worldgen real_bake_region serdica_stands_dry_above_the_iskar_gorge"
  "timefly_worldgen real_bake_region venice_stands_low_over_its_lagoon"
  "timefly_worldgen real_bake_region venices_canals_open_on_the_lagoon"
  "timefly_worldgen real_bake_region new_yorks_ferries_sail_on_drawn_water"
  "timefly_worldgen real_bake_region new_yorks_older_ferries_sail_on_drawn_water"
  "timefly_worldgen real_bake_region the_worlds_ferries_sail_on_drawn_water"
  "timefly_worldgen real_bake_region the_natchez_sails_on_drawn_water"
  "timefly_worldgen real_bake_region lighthouses_stand_on_their_own_side_of_the_drawn_shore"
  "timefly_worldgen real_bake_region tanks_drive_on_dry_ground_no_steeper_than_they_climb"
  "timefly_worldgen real_bake_region wrecks_lie_under_water_at_their_charted_depths"
  "timefly_worldgen real_bake_region chittagong_has_a_riverside_market_in_1526"
  "timefly_worldgen real_bake_region beirut_has_one_port_landing_in_each_city_layout"
  "timefly_worldgen real_bake_region jericho_moves_between_the_tell_wadi_qelt_and_the_modern_oasis"
  "timefly_worldgen real_bake_region rivers_stop_at_the_coast"
  "timefly_worldgen real_bake_region real_era_pass_crosses_the_worker_wire"
  "timefly_worldgen real_bake_region bioko_has_one_shoreline"
  "timefly_worldgen real_bake_region gallipoli_beach_crosses_sea_level_between_texel_centres"
  "timefly_worldgen real_bake_region sibling_streams_do_not_run_side_by_side"
  "timefly_worldgen real_bake_region the_sea_of_galilee_drains_down_the_jordan"
  "timefly_worldgen real_bake_region qinghai_lake_ends_at_its_shore_and_holds_no_fields"
  "timefly_worldgen real_bake_region lakes_are_drawn_along_their_mapped_shores"
  "timefly_worldgen real_bake_region rivers_meet_their_reservoir_and_estuary_as_one_water"
  "timefly_worldgen real_bake_region a_river_with_mapped_banks_is_drawn_once"
  "timefly_worldgen real_bake_region a_dams_river_runs_through_its_canyon_and_on"
  "timefly_worldgen real_bake_region the_mississippi_reaches_the_gulf_past_new_orleans"
  "timefly_worldgen real_bake_region rivers_through_raised_survey_land_keep_their_water"
  "timefly_worldgen real_bake_region narrow_harbours_draw_their_water_and_the_thames_is_drawn_once"
  "timefly_worldgen real_bake_region governors_island_stands_above_harbour_swash"
  "timefly_worldgen real_bake_region new_yorks_courts_are_level"
  "timefly_worldgen real_bake_region built_up_shores_keep_to_the_survey_from_any_region"
  "timefly_worldgen real_bake_region coastal_cities_stand_out_of_the_sea"
  "timefly_worldgen real_bake_region new_orleans_draws_its_lakes_and_keeps_the_mississippi"
  "timefly_worldgen real_bake_region rivers_do_not_cross_themselves_in_the_niger_delta"
  "timefly_worldgen real_bake_region no_shallow_sea_stands_on_the_ice_in_east_antarctica"
  "timefly_worldgen real_bake_region the_bare_shelf_coast_off_hainan_is_not_ruled_straight"
  "timefly_worldgen real_bake_region every_penguin_colony_has_a_shore_on_the_real_bake"
  "timefly_worldgen real_bake_region the_great_walrus_haulouts_have_shores_on_the_real_bake"
  "timefly_worldgen real_bake_region shores_are_rock_shingle_or_sand_on_the_real_bake"
  "timefly_worldgen real_bake_region the_hudson_has_turtles_on_its_rocks_and_whales_and_dolphins_on_the_real_bake"
  "timefly_worldgen real_bake_region monitors_live_on_the_banks_of_africa_and_asia_on_the_real_bake"
  "timefly_worldgen real_bake_region sea_animals_marked_from_the_air_are_the_ones_met_up_close"
  "timefly_worldgen real_bake_region every_vessel_sails_its_water_in_its_era_and_not_outside_it"
  "timefly_worldgen real_bake_region fine_ground_reads_the_same_cold_cached_and_from_a_neighbour"
  "timefly_worldgen real_bake_region lakes_fit_the_same_with_the_eras_cache_and_without"
  "timefly region_bench bench_coast_runs_follow_real_coasts"
  "timefly region_loading regions_at_the_cultural_stops_take_their_pass_and_agree"
  "timefly region_loading the_time_boxed_pass_is_the_threaded_one_on_the_real_bake"
)

# Not run in CI: they print for a person to read, time a stage against a wall-clock bound a shared
# runner can't keep, or cover every case of something CI samples (every_vessel_is_drawn_..., by the
# owner's choice). A test that holds the data to something else belongs on RUN.
MANUAL=(
  "timefly_worldgen real_bake_region rewrite_the_lighthouse_moves"
  "timefly_worldgen real_bake_region every_walrus_haulout_has_a_shore_on_the_real_bake"
  "timefly_worldgen real_bake_region volcanic_region_prep_times"
  "timefly_worldgen real_bake_region ten_ma_channels"
  "timefly_worldgen real_bake_region covered_land_fallback_survey"
  "timefly_worldgen real_bake_region bench_region_candidates"
  "timefly_worldgen real_bake_region river_fit_survey"
  "timefly_worldgen real_bake_region grand_canyon_map"
  "timefly_worldgen real_bake_region holocene_cooling_against_today"
  "timefly_worldgen real_bake_region climate_cost_over_the_sea"
  "timefly_worldgen real_bake_region panama_sea_dashes_dump"
  "timefly_worldgen real_bake_region panama_divide_dump"
  "timefly_worldgen real_bake_region shot_rivers_dump"
  "timefly_worldgen real_bake_region past_lakes_on_the_real_overview"
  "timefly_worldgen real_bake_region hill_base_dump"
  "timefly region_loading real_region_timing"
  "timefly region_loading aegean_time_boxed_slices"
  "timefly region_loading real_continental_pass_timing"
  "timefly region_loading cultural_stop_holds_on_the_real_bake"
  "timefly region_loading indus_bench_poses"
  "timefly region_loading indus_town_low_path"
  "timefly region_loading kit_poses"
  "timefly region_loading dense_town_poses"
  "timefly region_loading web_settlement_budget"
  "timefly region_loading clearing_plants"
  "timefly region_loading playground_spots"
  "timefly region_bench plant_tiles_after_a_hops_fast_drop"
  "timefly plant_pop_in low_path_plant_pop_in"
  "timefly region_loading every_vessel_is_drawn_on_water_in_its_region"
  "timefly region_loading landmark_seat_probe"
  "timefly region_loading ground_profile_probe"
)

# Roughly how long each test takes in CI (seconds, four at a time on a 4-vCPU runner, measured on
# the two core shards of run 49683854182, 2026-12-16; the split city tests, the vessels and the
# modern path scaled from those by their work after the trims that day), for balancing
# REAL_DATA_SHARD; a test not listed counts as DEFAULT_COST. Only the order of magnitude matters: a shard's tests run four at a
# time, so the longest one sets its floor.
DEFAULT_COST=10
COST=(
  "listed_falls_stand_in_their_rivers 60"
  "rivers_that_meet_are_one_water 60"
  "churchill_falls_stands_in_its_river_before_the_power_station 30"
  "lakes_are_drawn_along_their_mapped_shores 40"
  "shores_are_rock_shingle_or_sand_on_the_real_bake 83"
  "metro_chronology_places_districts_at_the_occupied_site_elsewhere 113"
  "metro_chronology_places_districts_at_the_occupied_site_in_the_levant 99"
  "metro_chronology_places_districts_at_the_occupied_site_in_the_americas_and_asia 92"
  "serdica_stands_dry_above_the_iskar_gorge 37"
  "venice_stands_low_over_its_lagoon 37"
  "venices_canals_open_on_the_lagoon 37"
  "new_yorks_ferries_sail_on_drawn_water 40"
  "new_yorks_older_ferries_sail_on_drawn_water 120"
  "the_worlds_ferries_sail_on_drawn_water 90"
  "the_natchez_sails_on_drawn_water 35"
  "lighthouses_stand_on_their_own_side_of_the_drawn_shore 30"
  "tanks_drive_on_dry_ground_no_steeper_than_they_climb 90"
  "wrecks_lie_under_water_at_their_charted_depths 40"
  "modern_path_on_the_real_bake 40"
  "the_tigris_ran_past_girsu_and_lagash 193"
  "the_mississippi_ran_down_its_older_courses 183"
  "every_vessel_sails_its_water_in_its_era_and_not_outside_it 115"
  "the_niles_old_branches_ran_past_bubastis_and_naukratis 161"
  "every_penguin_colony_has_a_shore_on_the_real_bake 140"
  "the_great_walrus_haulouts_have_shores_on_the_real_bake 25"
  "beirut_has_one_port_landing_in_each_city_layout 136"
  "ancient_towns_build_at_their_archaeological_sites_in_africa 52"
  "ancient_towns_build_at_their_archaeological_sites_in_eurasia 37"
  "ancient_towns_build_at_their_archaeological_sites_in_the_americas 25"
  "the_indus_ran_past_nasarpur 107"
  "the_yellow_river_ran_north_past_dezhou 98"
  "the_brahmaputra_ran_past_mymensingh 87"
  "harappan_towns_stand_by_their_rivers 83"
  "jericho_moves_between_the_tell_wadi_qelt_and_the_modern_oasis 83"
  "the_yellow_river_ran_past_xuzhou_to_the_yellow_sea 77"
  "narrow_harbours_draw_their_water_and_the_thames_is_drawn_once 66"
  "sumerian_towns_stand_by_the_euphrates 62"
  "sermermiut_stands_on_the_north_shore_in_1776 58"
  "rivers_stop_at_the_coast 40"
  "volcano_flight_floors_on_real_tiles 36"
  "rivers_through_raised_survey_land_keep_their_water 34"
  "new_orleans_draws_its_lakes_and_keeps_the_mississippi 32"
  "rivers_do_not_cross_themselves_in_the_niger_delta 30"
  "volcano_island_reconstructions_on_real_tiles 27"
  "no_shallow_sea_stands_on_the_ice_in_east_antarctica 23"
  "unsounded_lakes_are_deep_in_past_eras 40"
  "past_closed_basins_keep_to_todays_lakes 23"
  "weishan_lake_holds_water_from_the_canal_on 20"
  "chittagong_has_a_riverside_market_in_1526 21"
  "the_bare_shelf_coast_off_hainan_is_not_ruled_straight 20"
  "ice_age_shelf_is_tundra_or_steppe 19"
  "sahara_at_10_ka_is_greener_where_the_grids_are_wetter 17"
  "todays_lakes_on_the_real_overview 16"
  "sibling_streams_do_not_run_side_by_side 15"
  "bioko_has_one_shoreline 14"
  "gallipoli_beach_crosses_sea_level_between_texel_centres 13"
)

# Tests that build the same continental passes (real_bake_region's past_pass keeps each one it
# builds for the rest of the process, about 11 s each): each line's tests go to one shard, as one
# unit of their summed COST, so the passes they share are built once. "unit-name test test ...".
SHARE=(
  "ancient-rivers the_niles_old_branches_ran_past_bubastis_and_naukratis the_tigris_ran_past_girsu_and_lagash the_yellow_river_ran_north_past_dezhou the_mississippi_ran_down_its_older_courses every_vessel_sails_its_water_in_its_era_and_not_outside_it"
  "later-rivers the_yellow_river_ran_past_xuzhou_to_the_yellow_sea weishan_lake_holds_water_from_the_canal_on the_lenas_arms_part_without_crossing the_brahmaputra_ran_past_mymensingh the_indus_ran_past_nasarpur sermermiut_stands_on_the_north_shore_in_1776 real_era_pass_crosses_the_worker_wire new_orleans_draws_its_lakes_and_keeps_the_mississippi"
)

# The rivers' older courses, checked stop by stop over many regions (about half the core suite's
# CPU time on 2026-12-15). CI runs them on pushes to main and on PRs that can move a river
# (ci.yml's `changes` job), and passes REAL_DATA_RIVERS=false otherwise.
RIVER_HISTORY=(
  the_niles_old_branches_ran_past_bubastis_and_naukratis
  the_tigris_ran_past_girsu_and_lagash
  the_yellow_river_ran_north_past_dezhou
  the_yellow_river_ran_past_xuzhou_to_the_yellow_sea
  the_brahmaputra_ran_past_mymensingh
  the_mississippi_ran_down_its_older_courses
  the_indus_ran_past_nasarpur
  sumerian_towns_stand_by_the_euphrates
)

# Ignore reasons that mark a test as reading the real bake.
REASON='real bake|climate grids|under assets/'

# Every ignored test in ROOT's integration tests whose reason matches REASON, as
# "package test-binary function".
real_data_tests() {
  local root=$1 f pkg bin
  for f in "$root"/crates/*/tests/*.rs; do
    [ -e "$f" ] || continue
    pkg=$(basename "$(dirname "$(dirname "$f")")")
    bin=$(basename "$f" .rs)
    awk -v pkg="$pkg" -v bin="$bin" -v re="$REASON" '
      /^[[:space:]]*#\[ignore/ { want = ($0 ~ re); next }
      want && match($0, /fn [A-Za-z0-9_]+/) {
        print pkg, bin, substr($0, RSTART + 3, RLENGTH - 3); want = 0
      }' "$f"
  done
}

check() {
  local root=${1:-.} bad=0 entry pkg bin fn file
  local found listed
  found=$(real_data_tests "$root" | sort)
  listed=$(printf '%s\n' "${RUN[@]}" "${MANUAL[@]}" | sort)
  if dup=$(uniq -d <<<"$listed") && [ -n "$dup" ]; then
    echo "listed more than once: $dup" >&2
    bad=1
  fi
  while read -r entry; do
    [ -n "$entry" ] || continue
    echo "real-data test on neither list (add it to RUN or MANUAL in $0): $entry" >&2
    bad=1
  done < <(comm -23 <(echo "$found") <(sort -u <<<"$listed"))
  # Listed but not found: renamed, moved, un-ignored or its reason changed. A RUN entry that
  # matches nothing would make `cargo test --exact` run zero tests and pass.
  while read -r entry; do
    [ -n "$entry" ] || continue
    read -r pkg bin fn <<<"$entry"
    file="$root/crates/$pkg/tests/$bin.rs"
    echo "listed but not an ignored real-data test in $file: $fn" >&2
    bad=1
  done < <(comm -13 <(echo "$found") <(sort -u <<<"$listed"))
  # COST, SHARE and RIVER_HISTORY name tests on RUN, or a rename would silently stop
  # balancing, grouping or gating them; and a test is in at most one SHARE unit.
  local runs
  runs=$(printf '%s\n' "${RUN[@]}" | awk '{ print $3 }' | sort -u)
  while read -r fn; do
    [ -n "$fn" ] || continue
    echo "COST, SHARE or RIVER_HISTORY names a test not on RUN: $fn" >&2
    bad=1
  done < <(comm -23 <(printf '%s\n' "${COST[@]}" | awk '{ print $1 }' | cat - <(printf '%s\n' "${RIVER_HISTORY[@]}") <(share_tests) | sort -u) <(echo "$runs"))
  if dup=$(share_tests | sort | uniq -d) && [ -n "$dup" ]; then
    echo "in more than one SHARE unit: $dup" >&2
    bad=1
  fi
  return "$bad"
}

# Every test SHARE names, one a line (a test may repeat if listed twice).
share_tests() {
  printf '%s\n' "${SHARE[@]}" | awk '{ for (i = 2; i <= NF; i++) print $i }'
}

# The SHARE unit test function $1 belongs to, else the function itself.
unit_of() {
  local entry
  for entry in "${SHARE[@]}"; do
    if [[ " $entry " == *" $1 "* ]]; then
      echo "${entry%% *}"
      return
    fi
  done
  echo "$1"
}

# COST's seconds for test function $1, else DEFAULT_COST.
cost_of() {
  local entry name secs
  for entry in "${COST[@]}"; do
    read -r name secs <<<"$entry"
    if [[ $name == "$1" ]]; then
      echo "$secs"
      return
    fi
  done
  echo "$DEFAULT_COST"
}

# The suite's RUN entries for this shard, one "package test-binary function" a line: the
# suite's tests (less RIVER_HISTORY when REAL_DATA_RIVERS=false) in units (a SHARE line's tests
# together, any other test alone), longest unit first, each onto the shard with the least COST
# so far (ties to the lowest), and the K-th shard's kept.
shard_entries() {
  local suite=$1 rivers=$2 k=$3 n=$4 entry pkg bin fn r i best secs unit
  local -a picked loads
  picked=()
  for entry in "${RUN[@]}"; do
    read -r pkg bin fn <<<"$entry"
    if [[ $pkg == timefly_core || $pkg == timefly_worldgen ]]; then
      [[ $suite != game ]] || continue
    else
      [[ $suite != core ]] || continue
    fi
    if [[ $rivers == false ]]; then
      for r in "${RIVER_HISTORY[@]}"; do
        [[ $r != "$fn" ]] || continue 2
      done
    fi
    picked+=("$(unit_of "$fn") $(cost_of "$fn") $entry")
  done
  [[ ${#picked[@]} -gt 0 ]] || return 0
  loads=()
  for ((i = 0; i < n; i++)); do loads+=(0); done
  # Each unit's summed cost, longest first (ties by name), then its tests.
  while read -r secs unit; do
    best=0
    for ((i = 1; i < n; i++)); do
      if [[ ${loads[i]} -lt ${loads[best]} ]]; then best=$i; fi
    done
    loads[best]=$((loads[best] + secs))
    if [[ $best == $((k - 1)) ]]; then
      printf '%s\n' "${picked[@]}" | awk -v u="$unit" '$1 == u { print $3, $4, $5 }'
    fi
  done < <(printf '%s\n' "${picked[@]}" | awk '{ s[$1] += $2 } END { for (u in s) print s[u], u }' | sort -k1,1nr -k2,2)
}

# One `cargo test` per test binary (bash 3 compatible: no associative arrays).
run() {
  local group pkg bin suite=${REAL_DATA_SUITE:-all} rivers=${REAL_DATA_RIVERS:-true}
  local shard=${REAL_DATA_SHARD:-1/1} k n ran=0 entries
  case "$suite" in
    all|core|game) ;;
    *) echo "unknown real-data suite: $suite" >&2; return 2 ;;
  esac
  case "$rivers" in
    true|false) ;;
    *) echo "REAL_DATA_RIVERS is true or false, not: $rivers" >&2; return 2 ;;
  esac
  if [[ ! $shard =~ ^[1-9][0-9]*/[1-9][0-9]*$ ]]; then
    echo "REAL_DATA_SHARD is K/N, not: $shard" >&2
    return 2
  fi
  k=${shard%/*}
  n=${shard#*/}
  if [[ $k -gt $n ]]; then
    echo "REAL_DATA_SHARD $shard: no such shard" >&2
    return 2
  fi
  entries=$(shard_entries "$suite" "$rivers" "$k" "$n")
  echo "real-data suite $suite, shard $shard, river history $rivers:" \
    "$(grep -c . <<<"$entries" || true) tests" >&2
  local -a names cargo_args
  # Binaries in RUN's order; a binary with none of this shard's tests is skipped, since
  # `cargo test -- --ignored --exact` with no names would run every ignored test in it.
  while read -r group; do
    names=()
    while read -r _ _ fn; do names+=("$fn"); done < <(grep "^$group " <<<"$entries" || true)
    [[ ${#names[@]} -gt 0 ]] || continue
    read -r pkg bin <<<"$group"
    # Keep the two partitions complementary as new binaries are registered.
    if [[ $pkg == timefly_core || $pkg == timefly_worldgen ]]; then
      cargo_args=(-p "$pkg")
    else
      # Match the workspace features in the game runner's dependency cache.
      cargo_args=(--workspace)
    fi
    ran=1
    (set -x; cargo test --locked "$@" "${cargo_args[@]}" --test "$bin" -- --ignored --exact "${names[@]}")
  done < <(printf '%s\n' "${RUN[@]}" | cut -d' ' -f1-2 | awk '!seen[$0]++')
  if [[ $ran == 0 ]]; then
    echo "empty real-data suite: $suite, shard $shard" >&2
    return 1
  fi
}

case "${1:-}" in
  check) shift; check "$@" ;;
  run) shift; run "$@" ;;
  *) echo "usage: $0 check [ROOT] | run [cargo test args...]" >&2; exit 2 ;;
esac
