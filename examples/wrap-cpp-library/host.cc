/* wrap-cpp-host - adoption-followups B1: run the C++ wrapped-library bundle
 * end to end through the installed ModuKit::cpp wrapper.
 *
 * argv[1] is either the bundle directory (the packer's output) or the
 * manifest file. The manifest's `artifact` is bundle-relative; this host
 * resolves it against the manifest's directory before the kernel sees it.
 *
 * The proof is the library's REAL output: service_call("summarize") on
 * {"alpha":1,"beta":2,"gamma":3} must answer {"keys":3,"sum":6}.
 *
 * Prints `WRAP-CPP-HOST PASS` only when every step asserted clean.
 */
#include <cctype>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>

#include "modukit_embed.hpp"

#define BUNDLE_ID MODUKIT_BUNDLE_ID
constexpr std::string_view kRequest = "{\"alpha\":1,\"beta\":2,\"gamma\":3}";
constexpr std::string_view kExpected = "{\"keys\":3,\"sum\":6}";

namespace {

int failures = 0;

void check(bool ok, const char *what) {
  if (ok) {
    std::printf("ok:   %s\n", what);
  } else {
    std::printf("FAIL: %s\n", what);
    ++failures;
  }
}

std::string read_text(const std::filesystem::path &path) {
  std::ifstream in(path, std::ios::binary);
  std::ostringstream out;
  out << in.rdbuf();
  return out.str();
}

/* Bundle-relative `artifact` -> absolute (the packer writes the entry
 * bundle-relative; the kernel requires an existing file path). */
std::string absolutize(const std::string &dir, const std::string &toml) {
  const std::string key = "\nartifact = \"";
  const size_t at = toml.find(key);
  if (at == std::string::npos) {
    return {};
  }
  const size_t start = at + key.size();
  const size_t end = toml.find('"', start);
  if (end == std::string::npos) {
    return {};
  }
  const std::string value = toml.substr(start, end - start);
  const bool absolute =
      !value.empty() && (value[0] == '/' ||
                         (std::isalpha(static_cast<unsigned char>(value[0])) &&
                          value.size() > 1 && value[1] == ':'));
  if (absolute) {
    return toml;
  }
  return toml.substr(0, start) + dir + "/" + value + toml.substr(end);
}

}  // namespace

int main(int argc, char **argv) {
  if (argc < 2) {
    std::fprintf(stderr, "usage: %s <bundle-dir-or-manifest>\n", argv[0]);
    return 2;
  }
  const std::filesystem::path given(argv[1]);
  const std::filesystem::path manifest_file =
      std::filesystem::is_directory(given) ? given / "modukit.toml" : given;
  std::string dir = manifest_file.parent_path().string();
  if (dir.empty()) {
    dir = ".";
  }
  const std::string raw = read_text(manifest_file);
  if (raw.empty()) {
    std::fprintf(stderr, "WRAP-CPP-HOST FAIL: cannot read a manifest at %s\n",
                 argv[1]);
    return 1;
  }
  const std::string manifest = absolutize(dir, raw);
  if (manifest.empty()) {
    std::fprintf(stderr,
                 "WRAP-CPP-HOST FAIL: the manifest carries no artifact line\n");
    return 1;
  }

  const modukit::Kernel kernel;
  check(kernel.abi_version() ==
            static_cast<int32_t>(MODUKIT_EMBED_ABI_VERSION),
        "embed ABI handshake");
  const char *id = nullptr;
  auto st = kernel.install(manifest.c_str(), &id);
  check(st.ok() && id != nullptr && std::strcmp(id, BUNDLE_ID) == 0,
        "install the wrapped bundle -> canonical id");
  if (failures != 0) {
    std::printf("WRAP-CPP-HOST FAIL (%d, install door)\n", failures);
    return 1;
  }
  check(kernel.resolve(id).ok(), "resolve -> ABI v1 handshake green");
  check(kernel.start(id).ok(), "start -> ACTIVE");
  int32_t state = -1;
  st = kernel.state(id, &state);
  check(st.ok() &&
            state == static_cast<int32_t>(modukit::BundleState::STATE_ACTIVE),
        "state == ACTIVE (4)");

  std::vector<uint8_t> response(512);
  st = kernel.service_call(
      BUNDLE_ID, "summarize",
      reinterpret_cast<const uint8_t *>(kRequest.data()), kRequest.size(),
      response.data(), response.size());
  check(st.ok() && st.raw() == static_cast<int32_t>(kExpected.size()) &&
            std::memcmp(response.data(), kExpected.data(), kExpected.size()) ==
                0,
        "service_call summarize answers the cJSON summary verbatim");
  if (st.ok()) {
    std::printf("library output: %.*s\n", st.raw(),
                reinterpret_cast<const char *>(response.data()));
  }

  /* An embedded NUL is refused, never parsed as a truncated request. */
  const uint8_t nul_request[] = "{\"alpha\":1}\0{\"beta\":2}";
  st = kernel.service_call(BUNDLE_ID, "summarize", nul_request,
                           sizeof(nul_request) - 1, response.data(),
                           response.size());
  check(st.raw() ==
            -static_cast<int32_t>(modukit::KernelCode::SERVICE_CALL_FAILED),
        "a request with an embedded NUL is refused");

  check(kernel.stop(id).ok(), "stop -> RESOLVED");
  check(kernel.uninstall(id).ok(), "uninstall -> UNINSTALLED");
  if (failures != 0) {
    std::printf("WRAP-CPP-HOST FAIL (%d)\n", failures);
    return 1;
  }
  std::printf("WRAP-CPP-HOST PASS (cJSON 1.7.18 summarize -> %s)\n",
              std::string(kExpected).c_str());
  return 0;
}
