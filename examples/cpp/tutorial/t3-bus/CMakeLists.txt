# t3 - the bus (see t3.cpp for the lesson).
add_library(t3-bus SHARED t3.cpp)
set_target_properties(t3-bus PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t3-bus PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t3-bus")
target_include_directories(t3-bus PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(t3-bus PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.t3.bus"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(t3-bus)
modukit_pack_bundle(t3-bus)
