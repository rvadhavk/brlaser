#!/bin/sh
# Differential test: build the original C++ brlaser and compare its output
# with the Rust filter on randomly generated rasters (and refresh the golden
# fixtures with --update-fixtures). Needs: git, cmake, a C++ compiler,
# libcups development files (cups-config), cargo.
#
# The Rust filter deliberately differs from upstream in a few places (see
# ChangeLog). Each difference has a patch in tools/upstream-patches/ that
# makes the C++ driver do the same thing, and those patches are applied
# before building, so this still checks every other byte.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
work=${WORK:-$(mktemp -d)}
cases=${CASES:-25}

cargo build --release --manifest-path "$here/Cargo.toml"
rust="$here/target/release/rastertobrlaser"

if [ ! -x "$work/build/rastertobrlaser" ]; then
  git clone -q https://github.com/pdewacht/brlaser "$work/upstream"
  for p in "$here"/tools/upstream-patches/*.patch; do
    [ -e "$p" ] && git -C "$work/upstream" apply "$p"
  done
  cmake -S "$work/upstream" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_POLICY_VERSION_MINIMUM=3.5 >/dev/null
  cmake --build "$work/build" --target rastertobrlaser >/dev/null
fi
cpp="$work/build/rastertobrlaser"
cc -O2 -o "$work/gen" "$here/tools/gen-raster.c" $(cups-config --cflags --libs)

if [ "${1:-}" = "--update-fixtures" ]; then
  for f in "$here"/tests/fixtures/*.ras; do
    n=$(basename "$f" .ras)
    "$cpp" 7 rajeev "Fixture $n" 1 "" "$f" > "${f%.ras}.prn" 2>/dev/null
  done
  echo "fixtures updated"
fi

fail=0; n=0
for mode in 0 1 2 3; do
  seed=1
  while [ $seed -le $cases ]; do
    "$work/gen" "$work/in.ras" $mode $seed $((1 + seed % 5))
    "$cpp" 42 user "Doc $seed" 1 "" "$work/in.ras" > "$work/c.out" 2>/dev/null && ce=0 || ce=$?
    "$rust" 42 user "Doc $seed" 1 "" "$work/in.ras" > "$work/r.out" 2>/dev/null && re=0 || re=$?
    n=$((n + 1))
    if ! cmp -s "$work/c.out" "$work/r.out" || [ $ce != $re ]; then
      echo "MISMATCH mode=$mode seed=$seed (exit $ce vs $re)"; fail=$((fail + 1))
    fi
    seed=$((seed + 1))
  done
done
echo "$n cases, $fail mismatches"
[ $fail -eq 0 ]
