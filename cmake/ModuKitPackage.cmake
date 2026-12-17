# ModuKitPackage.cmake - the installable public package (WP3 §12).
#
# What is public: the static C ABI library (`ModuKit::core`), the cdylib exit
# (`ModuKit::embed`, optional), the header-only C++ wrapper (`ModuKit::cpp`),
# the two contract headers, a CMake package config (config + version) and a
# pkg-config descriptor. The v1 surface itself is untouched: this file only
# names files for `cmake --install`.
#
# The artifact paths are read from the LANE handles (PolyOrch sets
# POLYORCH_RUST_LIB / IMPORTED_LOCATION on them) - never guessed from a preset
# path. Rust's staticlib and cdylib land beside each other in the same cargo
# target directory, which is where the second name is taken from.
#
# Windows naming rule (the plan's "top unknown"): rustc emits the staticlib as
# `modukit_core.lib` AND the cdylib import library as `modukit_core.dll.lib`;
# the static one is installed as `modukit_core_static.lib` so the pair can
# never collide. The system-library list for static linking is derived from
# the first real consumer link error on each platform (the Linux list below is
# the measured one; the Windows list awaits its first Windows link).

function(_modukit_package_artifact handle out_var)
  get_target_property(_art "${handle}" POLYORCH_RUST_LIB)
  if(NOT _art)
    get_target_property(_art "${handle}" IMPORTED_LOCATION)
  endif()
  set(${out_var} "${_art}" PARENT_SCOPE)
endfunction()

function(modukit_install_package)
  if(NOT TARGET modukit-core-static)
    message(STATUS "modukit package: static lane absent -- install rules skipped")
    return()
  endif()
  include(CMakePackageConfigHelpers)

  _modukit_package_artifact(modukit-core-static _modukit_static)
  if(NOT _modukit_static)
    message(STATUS "modukit package: the static lane exposes no artifact -- install rules skipped")
    return()
  endif()
  get_filename_component(_modukit_lib_dir "${_modukit_static}" DIRECTORY)

  if(WIN32)
    set(_modukit_static_name "modukit_core_static.lib")
    set(_modukit_shared_name "modukit_core.dll")
    set(_modukit_implib_name "modukit_core.dll.lib")
    set(_modukit_static_libs "ws2_32;userenv;ntdll;bcrypt;advapi32")
    set(_modukit_pc_private "-lws2_32 -luserenv -lntdll -lbcrypt -ladvapi32")
  else()
    set(_modukit_static_name "libmodukit_core${CMAKE_STATIC_LIBRARY_SUFFIX}")
    set(_modukit_shared_name "libmodukit_core${CMAKE_SHARED_LIBRARY_SUFFIX}")
    set(_modukit_implib_name "")
    set(_modukit_static_libs "dl;pthread;m")
    set(_modukit_pc_private "-ldl -lpthread -lm")
  endif()

  install(FILES "${_modukit_static}" DESTINATION lib
      RENAME "${_modukit_static_name}" COMPONENT core)
  install(FILES "${_modukit_lib_dir}/${_modukit_shared_name}"
      DESTINATION lib COMPONENT embed OPTIONAL)
  if(WIN32)
    install(FILES "${_modukit_lib_dir}/${_modukit_implib_name}"
        DESTINATION lib COMPONENT embed OPTIONAL)
  endif()
  install(FILES
      "${CMAKE_SOURCE_DIR}/contracts/modukit_embed.h"
      "${CMAKE_SOURCE_DIR}/contracts/modukit_bundle.h"
      DESTINATION include/modukit COMPONENT core)

  # B6 generated host bindings (component `bindings`): the Python ctypes floor
  # and JS facade are the checked-in codegen goldens (regen: scripts/
  # regen-golden.sh / protoc-gen-modukit --embed_header); the JS napi bridge
  # is the built modukit-js lane artifact. Out-of-tree Python/JS hosts use
  # only these prefix files plus the core library.
  set(_modukit_golden_dir "${CMAKE_SOURCE_DIR}/crates/modukit-codegen/testdata/golden")
  install(FILES "${_modukit_golden_dir}/modukit_embed.py"
      DESTINATION bindings/py COMPONENT bindings)
  install(FILES "${_modukit_golden_dir}/modukit_embed.js"
      DESTINATION bindings/js COMPONENT bindings)
  install(FILES
      "${CMAKE_SOURCE_DIR}/bindings/py/bundle_runtime.py"
      DESTINATION bindings/py COMPONENT bindings)
  install(FILES
      "${CMAKE_SOURCE_DIR}/bindings/js/bundle_runtime.mjs"
      DESTINATION bindings/js COMPONENT bindings)
  if(TARGET modukit-js)
    _modukit_package_artifact(modukit-js _modukit_js_bridge)
    if(_modukit_js_bridge)
      install(FILES "${_modukit_js_bridge}" DESTINATION bindings/js
          RENAME "modukit_js.node" COMPONENT bindings OPTIONAL)
    endif()
  else()
    message(STATUS "modukit package: modukit-js lane absent -- JS native bridge not installed")
  endif()

  # Operator/developer tools (B2, adoption-last-mile): copy the already-built
  # lane artifacts into <prefix>/bin. No cargo invocation runs at install time.
  # The binaries link only the platform libc/runtime (modukit-core is statically
  # compiled into them; no ModuKit shared-library RPATH is needed), and the
  # Rust runtime is linked statically. `modukit-run` is the runner path for
  # exe manifests: point `entry.runner` at `<prefix>/bin/modukit-run`.
  set(_modukit_tools
      "modukit-cli-bin:modukit"
      "modukit-bundle-bin:modukit-bundle"
      "modukit-host-bin:modukit-host"
      "modukit-run-bin:modukit-run"
      "modukit-debug-reader-bin:modukit-debug-reader")
  foreach(_tool IN LISTS _modukit_tools)
    string(REPLACE ":" ";" _tool_parts "${_tool}")
    list(GET _tool_parts 0 _tool_handle)
    list(GET _tool_parts 1 _tool_name)
    if(TARGET ${_tool_handle})
      _modukit_package_artifact(${_tool_handle} _tool_art)
      if(_tool_art)
        install(PROGRAMS "${_tool_art}" DESTINATION bin
            RENAME "${_tool_name}${CMAKE_EXECUTABLE_SUFFIX}" COMPONENT tools)
      endif()
    else()
      message(STATUS "modukit package: tool lane ${_tool_handle} absent -- ${_tool_name} not installed")
    endif()
  endforeach()

  # The C++ wrapper header is generated at build time by the shelf. Only the
  # self-contained wrapper is installed: the message-face headers
  # (com_modukit_demo.hpp + protobuf gencode) stay build-side - protobuf is
  # not a package dependency, and an installed header must compile alone.
  if(TARGET modukit_cpp)
    install(FILES "${CMAKE_BINARY_DIR}/bindings/cpp/include/modukit_embed.hpp"
        DESTINATION include/modukit/cpp COMPONENT cpp)
  endif()

  set(MODUKIT_STATIC_NAME "${_modukit_static_name}")
  set(MODUKIT_SHARED_NAME "${_modukit_shared_name}")
  set(MODUKIT_IMPLIB_NAME "${_modukit_implib_name}")
  set(MODUKIT_STATIC_LIBS "${_modukit_static_libs}")
  configure_package_config_file(
      "${CMAKE_SOURCE_DIR}/cmake/ModuKitConfig.cmake.in"
      "${CMAKE_BINARY_DIR}/package/ModuKitConfig.cmake"
      INSTALL_DESTINATION lib/cmake/ModuKit)
  write_basic_package_version_file(
      "${CMAKE_BINARY_DIR}/package/ModuKitConfigVersion.cmake"
      VERSION "${PROJECT_VERSION}"
      COMPATIBILITY SameMinorVersion)
  install(FILES
      "${CMAKE_BINARY_DIR}/package/ModuKitConfig.cmake"
      "${CMAKE_BINARY_DIR}/package/ModuKitConfigVersion.cmake"
      DESTINATION lib/cmake/ModuKit COMPONENT core)

  set(MODUKIT_PC_PRIVATE "${_modukit_pc_private}")
  configure_file("${CMAKE_SOURCE_DIR}/cmake/modukit.pc.in"
      "${CMAKE_BINARY_DIR}/package/modukit.pc" @ONLY)
  install(FILES "${CMAKE_BINARY_DIR}/package/modukit.pc"
      DESTINATION lib/pkgconfig COMPONENT core)
endfunction()
