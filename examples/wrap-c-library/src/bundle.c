/* wrap-c-library - WP6 Slice A: an EXISTING C library wrapped as a bundle.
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
#include <stdlib.h>
#include <string.h>

#include "modukit_bundle.h"
#include "bundle_identity.h"
#include "cJSON.h"

/* The service id equals the bundle id (the same one-value rule as the
 * scaffold templates: both come from the generated header). */
#define SERVICE_ID MODUKIT_BUNDLE_ID

/* Author negative code space (D27): below -100 stays out of the kernel's
 * dictionary. */
#define BAD_REQUEST (-101)
#define BAD_JSON (-102)
#define REPLY_TOO_SMALL (-103)
#define NO_MEMORY (-104)

/* The request is a NUL-terminated JSON text carried as bytes; the adapter
 * caps the size it will copy (the wire cap is small, 4 KiB is generous) and
 * refuses an embedded NUL rather than parsing a truncated request. */
#define INPUT_CAP 4096

static int32_t summarize_call(const char *method, const uint8_t *input,
                              size_t input_len, uint8_t *output,
                              size_t output_cap) {
  if (method == NULL || output == NULL || (input_len > 0 && input == NULL)) {
    return BAD_REQUEST;
  }
  if (strcmp(method, "summarize") != 0) {
    return BAD_REQUEST; /* unknown method - author code space */
  }
  if (input_len == 0 || input_len > INPUT_CAP) {
    return BAD_REQUEST;
  }

  char text[INPUT_CAP + 1];
  memcpy(text, input, input_len);
  text[input_len] = '\0';
  if (memchr(text, '\0', input_len) != NULL) {
    return BAD_REQUEST; /* an embedded NUL would silently cut the request */
  }

  cJSON *root = cJSON_Parse(text);
  if (root == NULL) {
    return BAD_JSON;
  }
  int keys = 0;
  double sum = 0.0;
  for (const cJSON *item = root->child; item != NULL; item = item->next) {
    ++keys;
    if (cJSON_IsNumber(item)) {
      sum += item->valuedouble;
    }
  }
  cJSON_Delete(root);

  cJSON *reply = cJSON_CreateObject();
  if (reply == NULL) {
    return NO_MEMORY;
  }
  if (cJSON_AddNumberToObject(reply, "keys", (double)keys) == NULL ||
      cJSON_AddNumberToObject(reply, "sum", sum) == NULL) {
    cJSON_Delete(reply);
    return NO_MEMORY;
  }
  char *encoded = cJSON_PrintUnformatted(reply);
  cJSON_Delete(reply);
  if (encoded == NULL) {
    return NO_MEMORY;
  }
  const size_t len = strlen(encoded);
  if (len > output_cap) {
    free(encoded);
    return REPLY_TOO_SMALL; /* needing more is a negative, never a truncation */
  }
  memcpy(output, encoded, len);
  free(encoded);
  return (int32_t)len;
}

/* Activation: register exactly one service through the borrowed host table
 * and keep nothing (01 section 3 rule 2: no ambient authority past this call). */
static int32_t summarize_start(const struct modukit_host_abi_v1 *host) {
  if (host == NULL) {
    return -1;
  }
  if (host->size < sizeof(modukit_host_abi_v1)) {
    return -2;
  }
  {
    const int64_t rid =
        host->register_service(host->user, SERVICE_ID, summarize_call);
    return rid < 0 ? -3 : 0;
  }
}

static int32_t summarize_stop(void) {
  return 0; /* cooperative no-op; idempotent by construction (rule 6) */
}

static const modukit_bundle_abi_v1 DESCRIPTOR = {
    MODUKIT_ABI_VERSION,           /* abi_version - handshake guard 2 */
    sizeof(modukit_bundle_abi_v1), /* size - handshake guard 3 */
    "wrap-cjson",                  /* name (metadata only) */
    MODUKIT_BUNDLE_ID,             /* id == the manifest id (one source) */
    MODUKIT_BUNDLE_VERSION,        /* version - generated */
    summarize_start,               /* start - handshake guard 4 */
    summarize_stop,                /* stop - handshake guard 4 */
};

/* The single exported entry symbol (04 section 3 symbol discipline). */
const modukit_bundle_abi_v1 *modukit_bundle_init(void) {
  return &DESCRIPTOR;
}
