# ModuKitBundleIdentity.cmake - the generated bundle identity (bundle-pack-plan
# W3, ruling R2). A bundle target names its id ONCE as the target property
# MODUKIT_BUNDLE_ID (version defaults to the project version); this helper
# renders templates/bundle_identity.h.in into a per-target include directory,
# so the compiled descriptor strings and the packer's manifest (W4 reads the
# same two properties) cannot desynchronize.
#
# Usage, after the target exists:
#   set_target_properties(<t> PROPERTIES MODUKIT_BUNDLE_ID "com.example.x")
#   modukit_bundle_identity(<t>)

function(modukit_bundle_identity target)
  get_target_property(_id ${target} MODUKIT_BUNDLE_ID)
  if(NOT _id)
    message(FATAL_ERROR "modukit_bundle_identity: ${target} has no MODUKIT_BUNDLE_ID")
  endif()
  get_target_property(_version ${target} MODUKIT_BUNDLE_VERSION)
  if(NOT _version)
    set(_version "${PROJECT_VERSION}")
  endif()
  set(_dir "${CMAKE_BINARY_DIR}/gen/${target}")
  file(MAKE_DIRECTORY "${_dir}")
  set(MODUKIT_BUNDLE_ID "${_id}")
  set(MODUKIT_BUNDLE_VERSION "${_version}")
  configure_file("${CMAKE_SOURCE_DIR}/templates/bundle_identity.h.in"
                 "${_dir}/bundle_identity.h" @ONLY)
  target_include_directories(${target} PRIVATE "${_dir}")
endfunction()
