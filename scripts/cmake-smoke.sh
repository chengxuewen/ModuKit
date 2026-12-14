#!/usr/bin/env bash
# cmake-smoke (B4b-2): three-state cold-tree gate.
#   no cmake            -> SKIP (exit 0)
#   default             -> configure + build + ctest + two negative paths
#   --configure-only    -> configure + two negative paths (the ci leg)
# Negative paths: (1) missing PolyOrch submodule; (2) stale PolyOrch version
# floor. The `MODUKIT_USE_PIXI=OFF`/no-cargo probe is not falsifiable here because
# PolyOrch resolves the pixi cargo by absolute path, so the version-floor probe
# takes its place (recorded in docs/plans/_archive/ve-parity/PLAN.md B4b-2).
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.."

MODE=full
[ "${1:-}" = "--configure-only" ] && MODE=configure

ENV_BIN="$PWD/.pixi/envs/default/bin"
CM="$ENV_BIN/cmake"
[ -x "$CM" ] || CM=$(command -v cmake || true)
if [ -z "$CM" ] || [ ! -x "$CM" ]; then
    echo "CMAKE-SMOKE SKIP (no cmake; run pixi install first)"
    exit 0
fi
CT="$(dirname "$CM")/ctest"
export PATH="$ENV_BIN:$HOME/.pixi/bin:$PATH"
# Mirror pixi activation: the conda compiler is required by the abseil headers
# that ship with protobuf 7.x; the system g++ on Ubuntu 20.04 is too old.
if [ -x "$ENV_BIN/x86_64-conda-linux-gnu-cc" ]; then
    export CC="$ENV_BIN/x86_64-conda-linux-gnu-cc"
    export CXX="$ENV_BIN/x86_64-conda-linux-gnu-c++"
fi

B=build/scratch/cmake-smoke
NEG1=build/scratch/cmake-smoke-neg-polyorch
NEG2=build/scratch/cmake-smoke-neg-floor
HOST=build/scratch/cmake-smoke-neg-floor-host
mkdir -p build/scratch   # the territory is runtime-created; never assume leftovers
rm -rf "$B" "$NEG1" "$NEG2" "$HOST"

configure() {  # $1 = build dir, $2 = log
    "$CM" -S . -B "$1" -G Ninja -DCMAKE_BUILD_TYPE=Debug >"$2" 2>&1
}

if ! configure "$B" build/scratch/cmake-smoke-configure.log; then
    echo "CMAKE-SMOKE ✗ bare configure"
    tail -5 build/scratch/cmake-smoke-configure.log
    exit 1
fi

if [ "$MODE" = "full" ]; then
    if ! "$CM" --build "$B" >build/scratch/cmake-smoke-build.log 2>&1; then
        echo "CMAKE-SMOKE ✗ build"
        tail -5 build/scratch/cmake-smoke-build.log
        exit 1
    fi
    if ! "$CT" --test-dir "$B" --output-on-failure >build/scratch/cmake-smoke-ctest.log 2>&1; then
        echo "CMAKE-SMOKE ✗ ctest"
        tail -8 build/scratch/cmake-smoke-ctest.log
        exit 1
    fi
    # W4 census (bundle-pack-plan): every packable bundle dir carries the
    # complete manifest. The tree is a product of the build above; an absent
    # tree prints a loud SKIP and is never counted green.
    if [ -d "$B/bundles" ]; then
        missing=""
        for name in cpp-example cpp-busv2 c-example t1-hello t2-echo t3-bus t7-compose \
                    example busv2 timerv3; do
            [ -f "$B/bundles/$name/modukit.toml" ] || missing="$missing $name"
        done
        if [ -n "$missing" ]; then
            echo "CMAKE-SMOKE ✗ pack census (no modukit.toml for:$missing)"
            exit 1
        fi
        echo "CMAKE-SMOKE ok pack census (10 bundle dirs carry modukit.toml)"
    else
        echo "CMAKE-SMOKE ! SKIP pack census (no bundles/ tree; not counted green)"
    fi

    # WP3 census (adoption-closeout plan §12): install the public package and
    # prove two OUT-OF-TREE consumers - find_package(ModuKit) and pkg-config.
    prefix="$PWD/build/scratch/modukit-install"
    cons="build/scratch/external-consumer"
    rm -rf "$prefix" "$cons"
    if ! "$CM" --install "$B" --prefix "$prefix" >build/scratch/cmake-smoke-install.log 2>&1; then
        echo "CMAKE-SMOKE ✗ cmake --install"
        tail -5 build/scratch/cmake-smoke-install.log
        exit 1
    fi
    for f in include/modukit/modukit_embed.h include/modukit/modukit_bundle.h \
             lib/cmake/ModuKit/ModuKitConfig.cmake \
             lib/cmake/ModuKit/ModuKitConfigVersion.cmake lib/pkgconfig/modukit.pc; do
        [ -e "$prefix/$f" ] || { echo "CMAKE-SMOKE ✗ install tree missing $f"; exit 1; }
    done
    if [ ! -f "$prefix/lib/libmodukit_core.a" ] && [ ! -f "$prefix/lib/modukit_core_static.lib" ]; then
        echo "CMAKE-SMOKE ✗ install tree carries no static library"
        exit 1
    fi
    # Windows naming rule (the plan's "top unknown"): the staticlib and the
    # cdylib import library must never share a name.
    case "$(uname -s)" in
        MINGW* | MSYS* | CYGWIN*)
            [ -f "$prefix/lib/modukit_core_static.lib" ] \
                || { echo "CMAKE-SMOKE ✗ Windows static name missing (modukit_core_static.lib)"; exit 1; }
            [ -f "$prefix/lib/modukit_core.dll" ] \
                || { echo "CMAKE-SMOKE ✗ Windows cdylib missing (modukit_core.dll)"; exit 1; }
            ;;
    esac
    # Self-containment: each installed header must compile ALONE.
    printf '#include "modukit_embed.h"\n#include "modukit_bundle.h"\n' \
        | "${CC:-cc}" -I"$prefix/include/modukit" -x c -fsyntax-only - \
        || { echo "CMAKE-SMOKE ✗ installed C header is not self-contained"; exit 1; }
    printf '#include "modukit_embed.hpp"\n' \
        | "${CXX:-c++}" -std=c++20 -I"$prefix/include/modukit/cpp" \
            -I"$prefix/include/modukit" -x c++ -fsyntax-only - \
        || { echo "CMAKE-SMOKE ✗ installed C++ header is not self-contained"; exit 1; }
    if ! "$CM" -S examples/external-consumer -B "$cons" -G Ninja \
            -DCMAKE_PREFIX_PATH="$prefix" >build/scratch/cmake-smoke-consumer.log 2>&1; then
        echo "CMAKE-SMOKE ✗ out-of-tree consumer configure"
        tail -8 build/scratch/cmake-smoke-consumer.log
        exit 1
    fi
    if ! "$CM" --build "$cons" >>build/scratch/cmake-smoke-consumer.log 2>&1; then
        echo "CMAKE-SMOKE ✗ out-of-tree consumer build"
        tail -8 build/scratch/cmake-smoke-consumer.log
        exit 1
    fi
    fixture="$PWD/$B/bundles/example/libexample.so"
    if ! "$cons/external-consumer" "$fixture" | grep -q "EXTERNAL-CONSUMER PASS"; then
        echo "CMAKE-SMOKE ✗ find_package C consumer did not walk the lifecycle"
        exit 1
    fi
    if ! "$cons/external-consumer-cpp" "$fixture" | grep -q "EXTERNAL-CONSUMER-CPP PASS"; then
        echo "CMAKE-SMOKE ✗ find_package C++ consumer did not walk the lifecycle"
        exit 1
    fi
    if command -v pkg-config >/dev/null 2>&1; then
        export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
        if ! "${CC:-cc}" examples/external-consumer/main.c \
                $(pkg-config --cflags --libs modukit) \
                -o build/scratch/pkgconfig-consumer >>build/scratch/cmake-smoke-consumer.log 2>&1; then
            echo "CMAKE-SMOKE ✗ pkg-config consumer did not compile/link"
            tail -8 build/scratch/cmake-smoke-consumer.log
            exit 1
        fi
        if ! LD_LIBRARY_PATH="$prefix/lib" build/scratch/pkgconfig-consumer "$fixture" \
                | grep -q "EXTERNAL-CONSUMER PASS"; then
            echo "CMAKE-SMOKE ✗ pkg-config consumer did not run"
            exit 1
        fi
        echo "CMAKE-SMOKE ok consumer census (find_package C/C++ + pkg-config)"
    else
        echo "CMAKE-SMOKE ! SKIP pkg-config consumer (pkg-config absent)"
    fi
fi

# Negative 1: the submodule must be a hard, readable failure.
if [ -d PolyOrch ]; then
    mv PolyOrch PolyOrch.smoke-hidden
    trap 'mv "$PWD/PolyOrch.smoke-hidden" "$PWD/PolyOrch" 2>/dev/null || true' EXIT INT TERM
    configure "$NEG1" build/scratch/cmake-smoke-neg-polyorch.log
    rc1=$?
    mv PolyOrch.smoke-hidden PolyOrch 2>/dev/null || true
    trap - EXIT INT TERM
    rm -rf "$NEG1"
    if [ "$rc1" -eq 0 ] || ! grep -q "PolyOrch submodule missing" build/scratch/cmake-smoke-neg-polyorch.log; then
        echo "CMAKE-SMOKE ✗ missing-PolyOrch negative path did not state the fix"
        exit 1
    fi
fi

# Negative 2: a stale PolyOrch sentinel must trip the 0.7.1 floor with the
# actionable message (the supplier CTEST keyword is what the lanes depend on).
mkdir -p "$HOST"
cat > "$HOST/CMakeLists.txt" <<EOF
cmake_minimum_required(VERSION 3.25)
project(neg_floor LANGUAGES CXX)
add_library(PolyOrch::PolyOrch INTERFACE IMPORTED GLOBAL)
set_property(TARGET PolyOrch::PolyOrch PROPERTY INTERFACE_POLYORCH_VERSION "0.1.1")
function(polyorch_rust_setup)
endfunction()
# PWD is the repo root (set at the top); a fixed ../.. would break the moment
# the scratch host dir changes depth (it did - hearing #46 moved it under
# build/scratch/, and the probe silently stopped firing).
add_subdirectory("${PWD}" modukit)
EOF
"$CM" -S "$HOST" -B "$NEG2" -G Ninja >build/scratch/cmake-smoke-neg-floor.log 2>&1
rc2=$?
rm -rf "$NEG2" "$HOST"
if [ "$rc2" -eq 0 ] || ! grep -q "needs PolyOrch >= 0.7.1" build/scratch/cmake-smoke-neg-floor.log; then
    echo "CMAKE-SMOKE ✗ stale-PolyOrch floor negative path did not fire"
    exit 1
fi

if [ "$MODE" = "full" ]; then
    echo "CMAKE-SMOKE ✓ (cold configure/build/ctest + missing-PolyOrch + version-floor)"
else
    echo "CMAKE-SMOKE ✓ (configure-only + missing-PolyOrch + version-floor)"
fi
