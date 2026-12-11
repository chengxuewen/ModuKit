// External C++ consumer (WP3 P2) - built OUT OF TREE against ModuKit::cpp
// (the header-only wrapper over the installed C ABI). Same walk as main.c,
// through the typed Status channel.
#include <cstdio>
#include <cstring>

#include "modukit_embed.hpp"

namespace {

constexpr const char *kId = "com.example.modukit.demo";
constexpr const char *kVersion = "0.1.0";
constexpr int32_t kActive = 4;

int fail(const char *what, int32_t rc) {
  std::fprintf(stderr, "EXTERNAL-CONSUMER-CPP FAIL (%s rc=%d)\n", what,
               static_cast<int>(rc));
  return 1;
}

}  // namespace

int main(int argc, char **argv) {
  const modukit::Kernel kernel;
  std::printf("EXTERNAL-CONSUMER-CPP abi=%d\n",
              static_cast<int>(kernel.abi_version()));
  if (kernel.abi_version() != static_cast<int32_t>(MODUKIT_EMBED_ABI_VERSION)) {
    return fail("abi handshake", kernel.abi_version());
  }
  if (argc < 2) {
    std::printf("EXTERNAL-CONSUMER-CPP PASS (link only)\n");
    return 0;
  }

  char manifest[2048];
  const int n = std::snprintf(
      manifest, sizeof manifest,
      "id = \"%s\"\nversion = \"%s\"\n[entry]\nkind = \"dl\"\nartifact = \"%s\"\n",
      kId, kVersion, argv[1]);
  if (n <= 0 || static_cast<size_t>(n) >= sizeof manifest) {
    return fail("manifest assembly", n);
  }

  const char *id = nullptr;
  auto st = kernel.install(manifest, &id);
  if (!st.ok() || id == nullptr || std::strcmp(id, kId) != 0) {
    return fail("install", st.raw());
  }
  if (!(st = kernel.resolve(id)).ok()) {
    return fail("resolve", st.raw());
  }
  if (!(st = kernel.start(id)).ok()) {
    return fail("start", st.raw());
  }
  int32_t state = -1;
  if (!(st = kernel.state(id, &state)).ok() || state != kActive) {
    return fail("state (want ACTIVE)", st.raw());
  }
  std::printf("EXTERNAL-CONSUMER-CPP state=%d\n", static_cast<int>(state));
  if (!(st = kernel.stop(id)).ok()) {
    return fail("stop", st.raw());
  }
  if (!(st = kernel.uninstall(id)).ok()) {
    return fail("uninstall", st.raw());
  }
  std::printf(
      "EXTERNAL-CONSUMER-CPP PASS (install/resolve/start/stop/uninstall)\n");
  return 0;
}
