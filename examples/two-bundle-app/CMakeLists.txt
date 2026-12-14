# two-bundle-app - WP6 Slice C (adoption-closeout plan section 14.3): the
# Slice A bundle (cJSON, reused as the PROVIDER) plus a small C consumer that
# REQUIRES its service. Built out of tree against the installed package.
#
#   cmake -S examples/two-bundle-app -B <build> -G Ninja \
#         -DCMAKE_PREFIX_PATH=<installed-ModuKit-prefix>
#   cmake --build <build>
#   <build>/two-bundle-host <build>/bundles/wrap-cjson <build>/bundles/two-bundle-consumer
#
# The standing proof is scripts/demo-two-bundle.sh (both orders + the refusal).
cmake_minimum_required(VERSION 3.25)
project(two_bundle_app LANGUAGES C)

find_package(ModuKit 0.1 REQUIRED COMPONENTS core)

set(MODUKIT_BUNDLE_VERSION "0.1.0")
set(PROVIDER_ID "com.example.modukit.wrap-cjson")
set(CONSUMER_ID "com.example.modukit.two-bundle.consumer")

# ---- provider: the Slice A sources, compiled as the same bundle id --------
set(MODUKIT_BUNDLE_ID "${PROVIDER_ID}")
configure_file(cmake/bundle_identity.h.in
    "${CMAKE_BINARY_DIR}/gen/provider/bundle_identity.h" @ONLY)

add_library(wrap-cjson SHARED
    "${CMAKE_CURRENT_SOURCE_DIR}/../wrap-c-library/src/bundle.c"
    "${CMAKE_CURRENT_SOURCE_DIR}/../wrap-c-library/third_party/cjson/cJSON.c")
set_target_properties(wrap-cjson PROPERTIES
    C_STANDARD 11
    C_STANDARD_REQUIRED ON
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/wrap-cjson"
    MODUKIT_BUNDLE_ID "${PROVIDER_ID}"
    MODUKIT_BUNDLE_VERSION "${MODUKIT_BUNDLE_VERSION}")
target_include_directories(wrap-cjson PRIVATE
    "${ModuKit_INCLUDE_DIR}"
    "${CMAKE_BINARY_DIR}/gen/provider"
    "${CMAKE_CURRENT_SOURCE_DIR}/../wrap-c-library/third_party/cjson")

# ---- consumer: its own id, one service, no binary-level dependency --------
set(MODUKIT_BUNDLE_ID "${CONSUMER_ID}")
configure_file(cmake/bundle_identity.h.in
    "${CMAKE_BINARY_DIR}/gen/consumer/bundle_identity.h" @ONLY)

add_library(two-bundle-consumer SHARED src/consumer.c)
set_target_properties(two-bundle-consumer PROPERTIES
    C_STANDARD 11
    C_STANDARD_REQUIRED ON
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/two-bundle-consumer"
    MODUKIT_BUNDLE_ID "${CONSUMER_ID}"
    MODUKIT_BUNDLE_VERSION "${MODUKIT_BUNDLE_VERSION}")
target_include_directories(two-bundle-consumer PRIVATE
    "${ModuKit_INCLUDE_DIR}"
    "${CMAKE_BINARY_DIR}/gen/consumer")

# ---- pack adapter for both bundles (same shape as the in-repo build) ------
find_program(MODUKIT_BUNDLE_CLI modukit-bundle)
if(MODUKIT_BUNDLE_CLI)
  foreach(_t wrap-cjson two-bundle-consumer)
    get_target_property(_id ${_t} MODUKIT_BUNDLE_ID)
    add_custom_command(TARGET ${_t} POST_BUILD
        COMMAND "${MODUKIT_BUNDLE_CLI}" pack "$<TARGET_FILE_DIR:${_t}>"
                --id "${_id}"
                --version "${MODUKIT_BUNDLE_VERSION}"
                --artifact "$<TARGET_FILE_NAME:${_t}>"
        COMMENT "pack ${_t} -> modukit.toml (modukit-bundle pack)"
        VERBATIM)
  endforeach()
else()
  message(WARNING
      "modukit-bundle not on PATH: the bundles build but do not pack; "
      "add the CLI to PATH or pass -DMODUKIT_BUNDLE_CLI=<path>")
endif()

# ---- the composition host -------------------------------------------------
add_executable(two-bundle-host host.c)
target_link_libraries(two-bundle-host PRIVATE ModuKit::core)
target_compile_definitions(two-bundle-host PRIVATE
    PROVIDER_ID="${PROVIDER_ID}"
    CONSUMER_ID="${CONSUMER_ID}"
    BUNDLE_VERSION="${MODUKIT_BUNDLE_VERSION}"
    PROVIDER_ARTIFACT="$<TARGET_FILE_NAME:wrap-cjson>"
    CONSUMER_ARTIFACT="$<TARGET_FILE_NAME:two-bundle-consumer>")
