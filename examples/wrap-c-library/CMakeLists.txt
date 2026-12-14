# wrap-c-library - the WP6 adoption proof (adoption-closeout plan section
# 14.1): an EXISTING C library (cJSON, MIT, pinned in NOTICE) wrapped as a
# ModuKit bundle, built OUT OF TREE against the installed package.
#
#   cmake -S examples/wrap-c-library -B <build> -G Ninja \
#         -DCMAKE_PREFIX_PATH=<installed-ModuKit-prefix>
#   cmake --build <build>            # the pack adapter writes modukit.toml
#   modukit-bundle install --root <host-root> <build>/bundles/wrap-cjson
#   <build>/wrap-c-host <host-root>/bundles/com.example.modukit.wrap-cjson/0.1.0
#
# The standing proof is scripts/demo-wrap-c.sh; this file only names the
# artifacts (no second build system: cJSON is compiled here from the
# vendored sources, its own CMakeLists is not vendored).
cmake_minimum_required(VERSION 3.25)
project(wrap_c_library LANGUAGES C)

find_package(ModuKit 0.1 REQUIRED COMPONENTS core)

set(MODUKIT_BUNDLE_ID "com.example.modukit.wrap-cjson")
set(MODUKIT_BUNDLE_VERSION "0.1.0")

# The adapter is a thin wrapper: one service whose call slot really runs the
# library (parse + summarize). The library sources compile into the bundle.
add_library(wrap-cjson SHARED
    src/bundle.c
    third_party/cjson/cJSON.c)
set_target_properties(wrap-cjson PROPERTIES
    C_STANDARD 11
    C_STANDARD_REQUIRED ON
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/wrap-cjson"
    MODUKIT_BUNDLE_ID "${MODUKIT_BUNDLE_ID}"
    MODUKIT_BUNDLE_VERSION "${MODUKIT_BUNDLE_VERSION}")
target_include_directories(wrap-cjson PRIVATE
    "${ModuKit_INCLUDE_DIR}"
    "${CMAKE_BINARY_DIR}/gen"
    "${CMAKE_CURRENT_SOURCE_DIR}/third_party/cjson")

# Generated identity header (the ONE id value, rendered into C strings).
configure_file(cmake/bundle_identity.h.in
    "${CMAKE_BINARY_DIR}/gen/bundle_identity.h" @ONLY)

# Pack adapter: same manifest shape as the in-repo build (W4). The CLI comes
# from PATH; pass -DMODUKIT_BUNDLE_CLI=<path> when it lives elsewhere.
find_program(MODUKIT_BUNDLE_CLI modukit-bundle)
if(MODUKIT_BUNDLE_CLI)
  add_custom_command(TARGET wrap-cjson POST_BUILD
      COMMAND "${MODUKIT_BUNDLE_CLI}" pack "$<TARGET_FILE_DIR:wrap-cjson>"
              --id "${MODUKIT_BUNDLE_ID}"
              --version "${MODUKIT_BUNDLE_VERSION}"
              --artifact "$<TARGET_FILE_NAME:wrap-cjson>"
      COMMENT "pack wrap-cjson -> modukit.toml (modukit-bundle pack)"
      VERBATIM)
else()
  message(WARNING
      "modukit-bundle not on PATH: wrap-cjson builds but does not pack; "
      "add the CLI to PATH or pass -DMODUKIT_BUNDLE_CLI=<path>")
endif()

# The demonstration host: install -> resolve -> start -> service_call ->
# stop -> uninstall through the installed HostEmbedV1 face.
add_executable(wrap-c-host host.c)
target_link_libraries(wrap-c-host PRIVATE ModuKit::core)
target_compile_definitions(wrap-c-host PRIVATE
    MODUKIT_BUNDLE_ID="${MODUKIT_BUNDLE_ID}")
