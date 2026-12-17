# B5 coherent composed example - C++ native bundle band.
#
# Out-of-tree CMake project built against the installed ModuKit package
# headers (modukit_bundle.h) and driven by the installed modukit tools.
cmake_minimum_required(VERSION 3.25)
project(modukit-composed-app LANGUAGES CXX)

set(COMPOSED_VERSION "0.1.0" CACHE STRING "bundle version reported by the descriptor")

find_package(ModuKit 0.1 REQUIRED COMPONENTS core)

add_library(composed SHARED src/composed.cc)
target_include_directories(composed PRIVATE "${ModuKit_INCLUDE_DIR}")
target_compile_features(composed PRIVATE cxx_std_20)
target_compile_definitions(composed PRIVATE COMPOSED_VERSION="${COMPOSED_VERSION}")
set_target_properties(composed PROPERTIES
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundle"
    OUTPUT_NAME "composed")
