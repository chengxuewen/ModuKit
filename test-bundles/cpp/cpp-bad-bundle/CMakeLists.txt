add_library(cpp-bad-bundle SHARED src/cpp-bad-bundle.cc)
set_target_properties(cpp-bad-bundle PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "test-bundles/cpp/cpp-bad-bundle")
set_target_properties(cpp-bad-bundle PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/cpp-bad-bundle")
# deliberately no protobuf and no shelf link: the ABI-lie story is the
# descriptor alone (twin of the rs bad)
target_include_directories(cpp-bad-bundle PRIVATE "${CMAKE_SOURCE_DIR}/contracts")
