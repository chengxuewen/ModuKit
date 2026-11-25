# t7 - bus-mediated composition (see t7.cpp for the lesson).
add_library(t7-compose-bundle SHARED t7.cpp)
set_target_properties(t7-compose-bundle PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t7-compose-bundle PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t7-compose-bundle")
target_include_directories(t7-compose-bundle PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")
