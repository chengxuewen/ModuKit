# t3 - the bus (see t3.cpp for the lesson).
add_library(t3-bus-bundle SHARED t3.cpp)
set_target_properties(t3-bus-bundle PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t3-bus-bundle PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t3-bus-bundle")
target_include_directories(t3-bus-bundle PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")
