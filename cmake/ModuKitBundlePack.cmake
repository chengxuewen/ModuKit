# ModuKitBundlePack.cmake - the cmake/cargo pack adapters (bundle-pack-plan
# W4, R3 = A-prime). Both adapters are thin: they read the identity from the
# build config and call ONE core (`modukit-bundle pack`).
#
# cmake side: `modukit_pack_bundle(<target>)` attaches a POST_BUILD step that
# packs the target's output directory, so `build/presets/<preset>/bundles/
# <name>/` carries `modukit.toml` next to the artifact. Identity and version
# come from the SAME target properties `modukit_bundle_identity()` renders
# into the descriptor header (W3), so the packed manifest and the compiled
# strings cannot desynchronize. Negative fixtures do not call this.
#
# cargo side: `modukit_pack_rs_bundles()` runs scripts/pack-rs-bundles.sh,
# which builds the shippable rs fixture copies (example, busv2, timerv3) and
# packs them with the metadata id. Test-only fixtures (provider, bad, liar)
# are excluded - they are never distributed.

# The cargo command: the routed toolchain when PolyOrch resolved it.
function(_modukit_pack_cargo out)
  if(POLYORCH_RUST_CARGO)
    set(${out} "${POLYORCH_RUST_CARGO}" PARENT_SCOPE)
  else()
    set(${out} "cargo" PARENT_SCOPE)
  endif()
endfunction()

function(modukit_pack_bundle target)
  get_target_property(_id ${target} MODUKIT_BUNDLE_ID)
  if(NOT _id)
    message(FATAL_ERROR "modukit_pack_bundle: ${target} has no MODUKIT_BUNDLE_ID")
  endif()
  get_target_property(_version ${target} MODUKIT_BUNDLE_VERSION)
  if(NOT _version)
    set(_version "${PROJECT_VERSION}")
  endif()
  get_target_property(_dir ${target} LIBRARY_OUTPUT_DIRECTORY)
  if(NOT _dir)
    set(_dir "${CMAKE_BINARY_DIR}/bundles/${target}")
  endif()
  _modukit_pack_cargo(_cargo)
  add_custom_command(TARGET ${target} POST_BUILD
      COMMAND ${CMAKE_COMMAND} -E env
              "CARGO_TARGET_DIR=${CMAKE_SOURCE_DIR}/build/cargo-target"
              "${_cargo}" run --quiet
              --manifest-path "${CMAKE_SOURCE_DIR}/crates/modukit-bundle/Cargo.toml"
              -- pack "${_dir}" --id "${_id}" --version "${_version}"
              --artifact "$<TARGET_FILE_NAME:${target}>"
      COMMENT "pack ${target} -> ${_dir}/modukit.toml (W4)"
      VERBATIM)
endfunction()

function(modukit_pack_rs_bundles)
  if(NOT POLYORCH_RUST_FOUND)
    message(STATUS "modukit pack: rust face off -- rs bundles skip")
    return()
  endif()
  add_custom_target(modukit-pack-rs-bundles ALL
      COMMAND ${CMAKE_COMMAND} -E env
              "CARGO_TARGET_DIR=${CMAKE_SOURCE_DIR}/build/cargo-target"
              bash "${CMAKE_SOURCE_DIR}/scripts/pack-rs-bundles.sh"
                   "${CMAKE_BINARY_DIR}/bundles"
      COMMENT "pack the shippable rs fixture copies (W4)"
      VERBATIM)
endfunction()
