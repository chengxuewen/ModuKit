# Assembly layer (D66 - five-part order modeled on the VisiaEngine consumer shape).
# Binding lanes + examples + install ride this graph later per docs/plans/_archive/stage-1/PLAN.md.

cmake_minimum_required(VERSION 3.25)   # PolyOrch embed floor (D66; VisiaEngine D39 equivalent)

# Version single source: the workspace Cargo.toml (do not copy iceoryx2's five-literal debt -
# mismatch = hard configure error; D67 grammar, VisiaEngine root pattern)
file(READ "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml" _ws)
string(REGEX MATCH "version = \"([0-9]+\\.[0-9]+\\.[0-9]+)\"" _m "${_ws}")
if(NOT _m)
  message(FATAL_ERROR "Failed to read the Cargo.toml workspace version (single-source contract broken)")
endif()

project(modukit VERSION ${CMAKE_MATCH_1} LANGUAGES CXX)   # CXX identity required before the PolyOrch embed (PlatformSupport contract, observed first-red M1)

# IDE grouping switch + folder-root prefix (hearing #42 A-ruling; plan B5):
# the ONE authority for the modukit/ subtree grouping. Trailing-slash
# convention: embedded = "modukit/", standalone = "" (disk-mirror names stay
# verbatim). FATAL guard: a cmake floor below 3.21 would leave
# PROJECT_IS_TOP_LEVEL undefined and silently mis-group the whole tree.
set_property(GLOBAL PROPERTY USE_FOLDERS ON)   # without this the FOLDER properties on every lane/button are ignored by the IDE
if(NOT DEFINED PROJECT_IS_TOP_LEVEL)
  message(FATAL_ERROR
    "PROJECT_IS_TOP_LEVEL is undefined - the cmake_minimum_required floor must stay "
    ">= 3.21 for IDE grouping (hearing #42)")
endif()
if(PROJECT_IS_TOP_LEVEL)
  set(MODUKIT_IDE_ROOT "")
else()
  set(MODUKIT_IDE_ROOT "modukit/")
endif()
message(STATUS "ModuKit IDE root prefix: '${MODUKIT_IDE_ROOT}' (top-level=${PROJECT_IS_TOP_LEVEL})")

enable_testing()                       # must run before ALL add_subdirectory calls (measured lesson)

include(cmake/ModuKitPolyOrch.cmake)
modukit_ensure_polyorch()              # sentinel embed: reuse superbuild copy first-wins, else gitlink pin
modukit_ensure_polyorch_rust()         # T-B1 translation: MODUKIT_USE_PIXI -> polyorch_rust_setup(FROM pixi)

include(cmake/ModuKitGates.cmake)
modukit_gates_codemodel_probe()      # W4 evidence: File API codemodel dump for the FOLDER assertion
include(cmake/ModuKitPolyOrchCrates.cmake)
modukit_polyorch_crates()          # M8.5 W2-W4 lane wiring: five cargo lanes + stage1_demo button + ctest bridge (D66)
include(cmake/ModuKitDemoTwins.cmake)
modukit_add_demo_twins()           # ctest twins for the demo legs (repo-audit HIGH 2026-11-04)
include(cmake/ModuKitBundleIdentity.cmake)
# modukit_bundle_identity() is called by each bundle target's CMakeLists (W3)
include(cmake/ModuKitBundlePack.cmake)
modukit_pack_rs_bundles()          # W4 cargo adapter: the shippable rs fixture copies
include(cmake/ModuKitPackage.cmake)  # WP3: the installable public package (rules only)

# C++ face switch (preset overhaul 2026-11-23): the shelf/fixtures/demo enter the
# graph ON by default; any preset, -D flag or GUI toggle can drop them without
# touching the toolchain route. Auto-skip on missing protoc still applies inside.
option(MODUKIT_BUILD_CPP "register the C++ shelf, fixture band and embed demo in the graph" ON)
if(MODUKIT_BUILD_CPP)
  add_subdirectory(bindings/cpp)      # Stage-4 M1 cpp shelf: generated faces + modukit_cpp + ctest probe (auto-skips without the env protoc)
  add_subdirectory(test-bundles/cpp)  # Stage-4 M1 cpp fixture band: the .so pair the probe dlopens
  add_subdirectory(examples/cpp)     # Stage-4 M1 embed demo: HostEmbedV1 face end-to-end (auto-skips without the cpp shelf/lanes)
endif()

# C face switch (onboarding-plan E2, ruling A1 B-expanded): the C fixture
# band and the C host demo enter the graph ON by default. The C language is
# enabled at the ROOT scope ONLY when the band is on (a subdirectory-level
# enable leaves CMAKE_C_COMPILE_OBJECT unset - observed cold 2026-11-24), so
# a MODUKIT_BUILD_C=OFF configure never probes a C compiler.
option(MODUKIT_BUILD_C "register the C fixture band and the C embed demo in the graph" ON)
if(MODUKIT_BUILD_C)
  enable_language(C)
  add_subdirectory(test-bundles/c)   # E2 C fixture band: the .so the C host demo dlopens
  add_subdirectory(examples/c)       # E2 C embed demo: the embed face from plain C (auto-skips without the band)
endif()
# add_subdirectory(crates/...) stays off - the lanes ride the helper surface, cargo keeps its workspace authority (D65)

# WP3: install rules are registered LAST so every target a subdirectory defined
# (modukit_cpp included) is visible to `cmake --install`.
modukit_install_package()