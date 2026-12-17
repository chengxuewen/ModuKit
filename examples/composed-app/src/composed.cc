/* composed-app - B5 coherent composed example (C++ native band).
 *
 * One exe-placement native bundle exercising the v4 runtime context:
 *   - service registration with properties (modukit.composed / echo,status);
 *   - bus self-echo publish + recv on com.example.composed.heartbeat;
 *   - config read of the declared `greeting` key (host overrides applied at
 *     boot through the ConfigAdmin path);
 *   - absolute-deadline timer scheduling on the kernel clock;
 *   - structured INFO logs through the runtime context (host --log-file).
 *
 * The scenario script (examples/composed-app/run.sh) drives it through
 * modukit-bundle pack/install/update/uninstall, modukit-host --root ops,
 * recording/replay, and modukit config set/get.
 */
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "modukit_bundle.h"

#ifndef COMPOSED_VERSION
#define COMPOSED_VERSION "0.1.0"
#endif

namespace {

constexpr const char *kId = "com.example.composed";
constexpr const char *kServiceId = "com.example.composed";
constexpr const char *kTopic = "com.example.composed.heartbeat";
constexpr const char *kStatusTopic = "com.example.composed.status";
constexpr const char *kSeed = "composed-heartbeat";

const modukit_runtime_context_v1 *g_ctx = nullptr;
uint64_t g_timer_token = 0;

void log_info(const char *message) {
  if (g_ctx != nullptr) {
    g_ctx->log(g_ctx->user, MODUKIT_LOG_INFO, kId, message);
  }
}

extern "C" int32_t composed_call(const char *method, const uint8_t *input,
                                 size_t input_len, uint8_t *output,
                                 size_t output_cap) {
  if (method == nullptr || output == nullptr ||
      (input_len > 0 && input == nullptr)) {
    return -101;
  }
  if (std::strcmp(method, "echo") == 0) {
    if (input_len > output_cap) {
      return -102;
    }
    if (input_len > 0) {
      std::memcpy(output, input, input_len);
    }
    return static_cast<int32_t>(input_len);
  }
  if (std::strcmp(method, "status") == 0) {
    char text[256];
    const int n = std::snprintf(
        text, sizeof(text), "version=%s timer_token=%llu", COMPOSED_VERSION,
        static_cast<unsigned long long>(g_timer_token));
    if (n <= 0 || static_cast<size_t>(n) > output_cap) {
      return -103;
    }
    std::memcpy(output, text, static_cast<size_t>(n));
    return static_cast<int32_t>(n);
  }
  return -1;
}

extern "C" int32_t composed_start(const modukit_host_abi_v1 *host) {
  if (host == nullptr) {
    return -1;
  }
  if (host->size < sizeof(modukit_host_abi_v4)) {
    return -2;
  }
  const auto *v4 = reinterpret_cast<const modukit_host_abi_v4 *>(host);
  if (v4->acquire_context == nullptr) {
    return -3;
  }
  const modukit_runtime_context_v1 *ctx = v4->acquire_context(v4->user);
  if (ctx == nullptr || ctx->abi_version != MODUKIT_RUNTIME_CONTEXT_VERSION ||
      ctx->size < sizeof(modukit_runtime_context_v1)) {
    return -4;
  }
  g_ctx = ctx;
  if (ctx->register_service(ctx->user, kServiceId,
                            "tier=composed\tranking=5",
                            composed_call) < 0) {
    return -5;
  }

  /* Bus self-echo inside start (borrowed table, 01 section 3 rule 2). */
  if (v4->bus_subscribe != nullptr && v4->bus_publish != nullptr &&
      v4->bus_recv != nullptr) {
    int32_t queue = -1;
    const int32_t sub_q = v4->bus_subscribe(v4->user, kTopic, &queue);
    if (sub_q == queue && queue >= 1) {
      if (v4->bus_publish(v4->user, kTopic, 0,
                          reinterpret_cast<const uint8_t *>(kSeed),
                          std::strlen(kSeed)) == 0) {
        uint8_t buf[64];
        size_t got = 0;
        v4->bus_recv(v4->user, queue, buf, sizeof(buf), &got);
        log_info("bus seed published");
      }
    }
  }

  /* Timer: absolute deadline one second past the kernel clock now. */
  int64_t now_ns = 0;
  if (v4->clock_now != nullptr && v4->timer_schedule != nullptr &&
      v4->clock_now(v4->user, &now_ns) == 0) {
    if (v4->timer_schedule(
            v4->user, static_cast<uint64_t>(now_ns) + 1000000000ULL,
            "composed-tick", &g_timer_token) == 0 &&
        g_timer_token != 0) {
      log_info("timer scheduled");
    }
  }

  char message[192];
  std::snprintf(message, sizeof(message), "started %s timer=%llu",
                COMPOSED_VERSION,
                static_cast<unsigned long long>(g_timer_token));
  log_info(message);
  if (v4->bus_publish != nullptr) {
    char status[192];
    const int n = std::snprintf(
        status, sizeof(status), "started %s timer=%llu",
        COMPOSED_VERSION,
        static_cast<unsigned long long>(g_timer_token));
    if (n > 0) {
      v4->bus_publish(v4->user, kStatusTopic, 0,
                      reinterpret_cast<const uint8_t *>(status),
                      static_cast<size_t>(n));
    }
  }
  return 0;
}

extern "C" int32_t composed_stop(void) {
  g_ctx = nullptr;
  return 0;
}

const modukit_bundle_abi_v1 DESCRIPTOR = {
    MODUKIT_ABI_VERSION_V4,
    sizeof(modukit_bundle_abi_v1),
    "composed-app",
    kId,
    COMPOSED_VERSION,
    composed_start,
    composed_stop,
};

}  // namespace

extern "C" const modukit_bundle_abi_v1 *modukit_bundle_init(void) {
  return &DESCRIPTOR;
}
