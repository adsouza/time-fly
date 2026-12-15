#!/usr/bin/env bash
# The #[ignore]d tests that read the real bake (globe, tiles and climate under
# crates/timefly/assets/data/), split into the ones CI runs (ci.yml's `real-data` job) and the
# ones left to hand runs (surveys that only print, timings, diagnosis dumps).
#
#   real-data-tests.sh check [ROOT]   fail unless every ignored test whose reason names the real
#                                     bake, the climate grids or assets/ is on exactly one list,
#                                     and every listed test exists, ignored, where it is listed
#   real-data-tests.sh run [ARGS...]  run the CI list, one cargo test per test binary, with
#                                     ARGS before `--` (e.g. --profile ci-test)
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
  "timefly_worldgen real_bake_region desert_band_share"
  "timefly_worldgen real_bake_region todays_lakes_on_the_real_overview"
  "timefly_worldgen real_bake_region past_closed_basins_keep_to_todays_lakes"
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
  "timefly_worldgen real_bake_region ancient_towns_build_at_their_archaeological_sites"
  "timefly_worldgen real_bake_region saadiyat_joins_the_guggenheim_terrace"
  "timefly_worldgen real_bake_region sermermiut_stands_on_the_north_shore_in_1776"
  "timefly_worldgen real_bake_region metro_chronology_places_districts_at_the_occupied_site"
  "timefly_worldgen real_bake_region chittagong_has_a_riverside_market_in_1526"
  "timefly_worldgen real_bake_region beirut_has_one_port_landing_in_each_city_layout"
  "timefly_worldgen real_bake_region jericho_moves_between_the_tell_wadi_qelt_and_the_modern_oasis"
  "timefly_worldgen real_bake_region rivers_stop_at_the_coast"
  "timefly_worldgen real_bake_region bioko_has_one_shoreline"
  "timefly_worldgen real_bake_region gallipoli_beach_crosses_sea_level_between_texel_centres"
  "timefly_worldgen real_bake_region sibling_streams_do_not_run_side_by_side"
  "timefly_worldgen real_bake_region the_sea_of_galilee_drains_down_the_jordan"
  "timefly_worldgen real_bake_region qinghai_lakes_water_and_shoals_hold_no_fields"
  "timefly_worldgen real_bake_region the_mississippi_reaches_the_gulf_past_new_orleans"
  "timefly_worldgen real_bake_region rivers_through_raised_survey_land_keep_their_water"
  "timefly_worldgen real_bake_region narrow_harbours_draw_their_water_and_the_thames_is_drawn_once"
  "timefly_worldgen real_bake_region new_orleans_draws_its_lakes_and_keeps_the_mississippi"
  "timefly_worldgen real_bake_region rivers_do_not_cross_themselves_in_the_niger_delta"
  "timefly_worldgen real_bake_region no_shallow_sea_stands_on_the_ice_in_east_antarctica"
  "timefly_worldgen real_bake_region the_bare_shelf_coast_off_hainan_is_not_ruled_straight"
  "timefly_worldgen real_bake_region every_penguin_colony_has_a_shore_on_the_real_bake"
  "timefly_worldgen real_bake_region sea_animals_marked_from_the_air_are_the_ones_met_up_close"
  "timefly_worldgen real_bake_region every_vessel_sails_its_water_in_its_era_and_not_outside_it"
  "timefly region_bench bench_coast_runs_follow_real_coasts"
  "timefly region_loading regions_at_the_cultural_stops_take_their_pass_and_agree"
)

# Not run in CI: they print for a person to read (no assertion on the data), or time a stage.
MANUAL=(
  "timefly_worldgen real_bake_region volcanic_region_prep_times"
  "timefly_worldgen real_bake_region ten_ma_channels"
  "timefly_worldgen real_bake_region covered_land_fallback_survey"
  "timefly_worldgen real_bake_region bench_region_candidates"
  "timefly_worldgen real_bake_region fine_ground_bench"
  "timefly_worldgen real_bake_region lake_fit_replay"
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
  return "$bad"
}

# One `cargo test` per test binary (bash 3 compatible: no associative arrays).
run() {
  local group pkg bin suite=${REAL_DATA_SUITE:-all} ran=0
  case "$suite" in
    all|core|game) ;;
    *) echo "unknown real-data suite: $suite" >&2; return 2 ;;
  esac
  local -a names cargo_args
  while read -r group; do
    read -r pkg bin <<<"$group"
    # Keep the two partitions complementary as new binaries are registered.
    if [[ $pkg == timefly_core || $pkg == timefly_worldgen ]]; then
      [[ $suite != game ]] || continue
      cargo_args=(-p "$pkg")
    else
      [[ $suite != core ]] || continue
      # Match the workspace features in the game runner's dependency cache.
      cargo_args=(--workspace)
    fi
    ran=1
    names=()
    while read -r _ _ fn; do names+=("$fn"); done < <(printf '%s\n' "${RUN[@]}" | grep "^$group ")
    (set -x; cargo test --locked "$@" "${cargo_args[@]}" --test "$bin" -- --ignored --exact "${names[@]}")
  done < <(printf '%s\n' "${RUN[@]}" | cut -d' ' -f1-2 | awk '!seen[$0]++')
  if [[ $ran == 0 ]]; then
    echo "empty real-data suite: $suite" >&2
    return 1
  fi
}

case "${1:-}" in
  check) shift; check "$@" ;;
  run) shift; run "$@" ;;
  *) echo "usage: $0 check [ROOT] | run [cargo test args...]" >&2; exit 2 ;;
esac
