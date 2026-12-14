/* consumer.c - WP6 Slice C: the dependent bundle of the two-bundle app.
 *
 * It registers ONE service ("whoami") and declares NOTHING about its
 * dependency at the binary level: a required dependency is a manifest fact
 * (`[[requires]]`), so the same .so boots standalone or parked waiting.
 */
#include <string.h>

#include "modukit_bundle.h"
#include "bundle_identity.h"

#define SERVICE_ID MODUKIT_BUNDLE_ID
#define BAD_REQUEST (-101)

static int32_t whoami_call(const char *method, const uint8_t *input,
                           size_t input_len, uint8_t *output,
                           size_t output_cap) {
  if (method == NULL || output == NULL || (input_len > 0 && input == NULL)) {
    return BAD_REQUEST;
  }
  if (strcmp(method, "whoami") != 0) {
    return BAD_REQUEST;
  }
  const size_t len = strlen(SERVICE_ID);
  if (len > output_cap) {
    return BAD_REQUEST; /* needing more is a negative, never a truncation */
  }
  memcpy(output, SERVICE_ID, len);
  return (int32_t)len;
}

static int32_t consumer_start(const struct modukit_host_abi_v1 *host) {
  if (host == NULL) {
    return -1;
  }
  if (host->size < sizeof(modukit_host_abi_v1)) {
    return -2;
  }
  {
    const int64_t rid =
        host->register_service(host->user, SERVICE_ID, whoami_call);
    return rid < 0 ? -3 : 0;
  }
}

static int32_t consumer_stop(void) {
  return 0; /* cooperative no-op; idempotent by construction (rule 6) */
}

static const modukit_bundle_abi_v1 DESCRIPTOR = {
    MODUKIT_ABI_VERSION,           /* abi_version - handshake guard 2 */
    sizeof(modukit_bundle_abi_v1), /* size - handshake guard 3 */
    "two-bundle-consumer",         /* name (metadata only) */
    MODUKIT_BUNDLE_ID,             /* id == the manifest id (one source) */
    MODUKIT_BUNDLE_VERSION,        /* version - generated */
    consumer_start,                /* start - handshake guard 4 */
    consumer_stop,                 /* stop - handshake guard 4 */
};

/* The single exported entry symbol (04 section 3 symbol discipline). */
const modukit_bundle_abi_v1 *modukit_bundle_init(void) {
  return &DESCRIPTOR;
}
