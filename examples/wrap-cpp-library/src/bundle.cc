/* wrap-cpp-library - adoption-followups B1: an EXISTING C library (cJSON)
 * wrapped as a C++ bundle.
 *
 * The wrapped library is cJSON 1.7.18 (MIT, pinned in NOTICE). The adapter
 * is deliberately thin: it registers ONE service whose call slot really
 * executes the library - parse the request JSON, walk the object, answer a
 * summary object. Nothing here re-implements JSON.
 *
 * Service: the bundle id itself, method "summarize".
 *   input : a JSON object, e.g. {"alpha":1,"beta":2,"gamma":3}
 *   output: {"keys":<member count>,"sum":<sum of numeric members>}
 */
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <string>

#include "bundle_identity.h"
#include "cJSON.h"
#include "modukit_bundle.h"

namespace {

/* The service id equals the bundle id (one-value rule: the generated
 * header feeds both the descriptor and this alias). */
constexpr char kServiceId[] = MODUKIT_BUNDLE_ID;

/* Author negative code space (D27): below -100 stays out of the kernel's
 * dictionary. */
constexpr int32_t kBadRequest = -101;
constexpr int32_t kBadJson = -102;
constexpr int32_t kReplyTooSmall = -103;
constexpr int32_t kNoMemory = -104;

/* The request is a NUL-terminated JSON text carried as bytes; the adapter
 * caps the size it will copy (the wire cap is small, 4 KiB is generous) and
 * refuses an embedded NUL rather than parsing a truncated request. */
constexpr size_t kInputCap = 4096;

}  // namespace

extern "C" int32_t wrap_cpp_summarize_call(const char *method,
                                           const uint8_t *input,
                                           size_t input_len, uint8_t *output,
                                           size_t output_cap) {
  if (method == nullptr || output == nullptr ||
      (input_len > 0 && input == nullptr)) {
    return kBadRequest;
  }
  if (std::strcmp(method, "summarize") != 0) {
    return kBadRequest; /* unknown method - author code space */
  }
  if (input_len == 0 || input_len > kInputCap) {
    return kBadRequest;
  }

  std::string text(reinterpret_cast<const char *>(input), input_len);
  if (text.find('\0') != std::string::npos) {
    return kBadRequest; /* an embedded NUL would silently cut the request */
  }

  cJSON *root = cJSON_Parse(text.c_str());
  if (root == nullptr) {
    return kBadJson;
  }
  int keys = 0;
  double sum = 0.0;
  for (const cJSON *item = root->child; item != nullptr; item = item->next) {
    ++keys;
    if (cJSON_IsNumber(item)) {
      sum += item->valuedouble;
    }
  }
  cJSON_Delete(root);

  cJSON *reply = cJSON_CreateObject();
  if (reply == nullptr) {
    return kNoMemory;
  }
  if (cJSON_AddNumberToObject(reply, "keys", static_cast<double>(keys)) ==
          nullptr ||
      cJSON_AddNumberToObject(reply, "sum", sum) == nullptr) {
    cJSON_Delete(reply);
    return kNoMemory;
  }
  char *encoded = cJSON_PrintUnformatted(reply);
  cJSON_Delete(reply);
  if (encoded == nullptr) {
    return kNoMemory;
  }
  const size_t len = std::strlen(encoded);
  if (len > output_cap) {
    std::free(encoded);
    return kReplyTooSmall; /* needing more is a negative, never a truncation */
  }
  std::memcpy(output, encoded, len);
  std::free(encoded);
  return static_cast<int32_t>(len);
}

/* Activation: register exactly one service through the borrowed host table
 * and keep nothing (01 section 3 rule 2: no ambient authority past this call). */
extern "C" int32_t wrap_cpp_summarize_start(const modukit_host_abi_v1 *host) {
  if (host == nullptr) {
    return -1;
  }
  if (host->size < sizeof(modukit_host_abi_v1)) {
    return -2;
  }
  const int64_t rid = host->register_service(host->user, kServiceId,
                                             wrap_cpp_summarize_call);
  return rid < 0 ? -3 : 0;
}

extern "C" int32_t wrap_cpp_summarize_stop(void) {
  return 0; /* cooperative no-op; idempotent by construction (rule 6) */
}

namespace {

const modukit_bundle_abi_v1 kDescriptor = {
    MODUKIT_ABI_VERSION,           /* abi_version - handshake guard 2 */
    sizeof(modukit_bundle_abi_v1), /* size - handshake guard 3 */
    "wrap-cjson-cpp",              /* name (metadata only) */
    MODUKIT_BUNDLE_ID,             /* id == the manifest id (one source) */
    MODUKIT_BUNDLE_VERSION,        /* version - generated */
    wrap_cpp_summarize_start,      /* start - handshake guard 4 */
    wrap_cpp_summarize_stop,       /* stop - handshake guard 4 */
};

}  // namespace

/* The single exported entry symbol (04 section 3 symbol discipline). */
extern "C" const modukit_bundle_abi_v1 *modukit_bundle_init(void) {
  return &kDescriptor;
}
