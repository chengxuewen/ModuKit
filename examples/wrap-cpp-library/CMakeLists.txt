# wrap-cpp-library - adoption-followups B1: an EXISTING C library (cJSON,
# MIT, pinned in NOTICE) wrapped as a C++ bundle, built OUT OF TREE against
# the installed package.
#
#   cmake -S examples/wrap-cpp-library -B <build> -G Ninja \
#         -DCMAKE_PREFIX_PATH=<installed-ModuKit-prefix>
#   cmake --build <build>            # the pack adapter writes modukit.toml
#   modukit-bundle install --root <host-root> <build>/bundles/wrap-cjson-cpp
#   <build>/wrap-cpp-host <host-root>/bundles/com.example.modukit.wrap-cjson-cpp/0.1.0
#
# The standing proof is scripts/demo-wrap-cpp.sh; this file only names the
# artifacts (one build system: cJSON is compiled here from the vendored
# sources, its own CMakeLists is not vendored).
cmake_minimum_required(VERSION 3.25)
project(wrap_cpp_library LANGUAGES C CXX)

find_package(ModuKit 0.1 REQUIRED COMPONENTS core cpp)

set(MODUKIT_BUNDLE_ID "com.example.modukit.wrap-cjson-cpp")
set(MODUKIT_BUNDLE_VERSION "0.1.0")

add_library(wrap-cjson-cpp SHARED
    src/bundle.cc
    third_party/cjson/cJSON.c)
set_target_properties(wrap-cjson-cpp PROPERTIES
    CXX_STANDARD 20
    CXX_STANDARD_REQUIRED ON
    C_STANDARD 11
    C_STANDARD_REQUIRED ON
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/wrap-cjson-cpp"
    MODUKIT_BUNDLE_ID "${MODUKIT_BUNDLE_ID}"
    MODUKIT_BUNDLE_VERSION "${MODUKIT_BUNDLE_VERSION}")
target_include_directories(wrap-cjson-cpp PRIVATE
    "${ModuKit_INCLUDE_DIR}"
    "${CMAKE_BINARY_DIR}/gen"
    "${CMAKE_CURRENT_SOURCE_DIR}/third_party/cjson")

# Generated identity header (the ONE id value, rendered into C strings).
configure_file(cmake/bundle_identity.h.in
    "${CMAKE_BINARY_DIR}/gen/bundle_identity.h" @ONLY)

# Pack adapter: same manifest shape as the in-repo build. The CLI comes
# from PATH; pass -DMODUKIT_BUNDLE_CLI=<path> when it lives elsewhere.
find_program(MODUKIT_BUNDLE_CLI modukit-bundle)
if(MODUKIT_BUNDLE_CLI)
  add_custom_command(TARGET wrap-cjson-cpp POST_BUILD
      COMMAND "${MODUKIT_BUNDLE_CLI}" pack "$<TARGET_FILE_DIR:wrap-cjson-cpp>"
              --id "${MODUKIT_BUNDLE_ID}"
              --version "${MODUKIT_BUNDLE_VERSION}"
              --artifact "$<TARGET_FILE_NAME:wrap-cjson-cpp>"
      COMMENT "pack wrap-cjson-cpp -> modukit.toml (modukit-bundle pack)"
      VERBATIM)
else()
  message(FATAL_ERROR
      "modukit-bundle not found. Install the ModuKit package (cmake --install "
      "... --prefix <prefix>), put <prefix>/bin on PATH, or pass "
      "-DMODUKIT_BUNDLE_CLI=<path-to-modukit-bundle>.")
endif()

# The demonstration host: install -> resolve -> start -> service_call ->
# stop -> uninstall through the installed ModuKit::cpp wrapper.
add_executable(wrap-cpp-host host.cc)
set_target_properties(wrap-cpp-host PROPERTIES
    CXX_STANDARD 20
    CXX_STANDARD_REQUIRED ON)
target_link_libraries(wrap-cpp-host PRIVATE ModuKit::cpp)
target_compile_definitions(wrap-cpp-host PRIVATE
    MODUKIT_BUNDLE_ID="${MODUKIT_BUNDLE_ID}")
