# t7 - bus-mediated composition (see t7.cpp for the lesson).
add_library(t7-compose SHARED t7.cpp)
set_target_properties(t7-compose PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t7-compose PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t7-compose")
target_include_directories(t7-compose PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(t7-compose PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.t7.compose"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(t7-compose)
modukit_pack_bundle(t7-compose)
