add_library(cpp-example SHARED src/cpp-example.cc)
set_target_properties(cpp-example PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "test-bundles/cpp/cpp-example")
set_target_properties(cpp-example PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/cpp-example")
target_link_libraries(cpp-example PRIVATE modukit_cpp)

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(cpp-example PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.modukit.cpp-example"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(cpp-example)
modukit_pack_bundle(cpp-example)
