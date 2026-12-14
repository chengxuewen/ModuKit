/* two-bundle-host - WP6 Slice C: compose two bundles and prove the order.
 *
 * argv[1] = the packed provider bundle directory (Slice A, cJSON)
 * argv[2] = the packed consumer bundle directory (this example)
 *
 * Order proof (adoption-closeout plan section 14.3, WP1 wait semantics):
 *   1. install the consumer FIRST; its manifest carries
 *      `[[requires]] service = <provider>` with the default `wait` policy;
 *   2. resolve -> refused, the consumer parks RESOLVED and waiting;
 *   3. a manual start is refused (DEPENDENCY_MISSING) and the state stays
 *      RESOLVED;
 *   4. install + resolve + start the provider -> on the provider's start
 *      RETURN the consumer is advanced and becomes ACTIVE (verb-tail drain);
 *   5. the consumer's own service answers on the wire.
 *
 * DEMO_TWO_BUNDLE_SABOTAGE: omit the provider - the consumer must stay
 * RESOLVED; the host prints the sabotage marker and exits 1 (the leg's red).
 *
 * Prints `TWO-BUNDLE PASS` only when every step asserted clean.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "modukit_embed.h"

#define PROVIDER_SERVICE PROVIDER_ID

static int failures = 0;

static void check(int ok, const char *what) {
  if (ok) {
    printf("ok:   %s\n", what);
  } else {
    printf("FAIL: %s\n", what);
    ++failures;
  }
}

/* A path goes into a TOML basic string: backslash and quote are escaped. */
static int toml_escape(const char *in, char *out, size_t cap) {
  size_t n = 0;
  for (const char *p = in; *p != '\0'; ++p) {
    const int escaped = *p == '\\' || *p == '"';
    if (n + 1 + (size_t)escaped + 1 > cap) {
      return 0;
    }
    if (escaped) {
      out[n++] = '\\';
    }
    out[n++] = *p;
  }
  out[n] = '\0';
  return 1;
}

/* One in-memory manifest: the consumer carries the dependency declaration,
 * the provider does not. `artifact` is bundle-relative (the packer's shape)
 * and this host prefixes the bundle directory. */
static int manifest_for(char *out, size_t cap, const char *id, const char *dir,
                        const char *artifact, int require_provider) {
  static char safe_dir[8192];
  if (!toml_escape(dir, safe_dir, sizeof(safe_dir))) {
    return 0;
  }
  int n;
  if (require_provider) {
    n = snprintf(out, cap,
                 "id = \"%s\"\nversion = \"%s\"\n\n[entry]\nkind = \"dl\"\n"
                 "artifact = \"%s/%s\"\n\n[[requires]]\nservice = \"%s\"\n"
                 "required = true\n",
                 id, BUNDLE_VERSION, safe_dir, artifact, PROVIDER_SERVICE);
  } else {
    n = snprintf(out, cap,
                 "id = \"%s\"\nversion = \"%s\"\n\n[entry]\nkind = \"dl\"\n"
                 "artifact = \"%s/%s\"\n",
                 id, BUNDLE_VERSION, safe_dir, artifact);
  }
  return n > 0 && (size_t)n < cap;
}

int main(int argc, char **argv) {
  if (argc < 3) {
    fprintf(stderr, "usage: %s <provider-bundle-dir> <consumer-bundle-dir>\n",
            argv[0]);
    return 2;
  }
  static char consumer_manifest[4096];
  static char provider_manifest[4096];
  if (!manifest_for(consumer_manifest, sizeof(consumer_manifest), CONSUMER_ID,
                    argv[2], CONSUMER_ARTIFACT, 1) ||
      !manifest_for(provider_manifest, sizeof(provider_manifest), PROVIDER_ID,
                    argv[1], PROVIDER_ARTIFACT, 0)) {
    fprintf(stderr, "TWO-BUNDLE FAIL: manifest assembly overflow\n");
    return 1;
  }

  check(modukit_embed_abi_version() == (int32_t)MODUKIT_EMBED_ABI_VERSION,
        "embed ABI handshake");

  /* 1. consumer first. */
  const char *cid = NULL;
  check(modukit_install(consumer_manifest, &cid) == 0 && cid != NULL &&
            strcmp(cid, CONSUMER_ID) == 0,
        "install the consumer first -> canonical id");
  if (failures != 0) {
    printf("TWO-BUNDLE FAIL (%d, install door)\n", failures);
    return 1;
  }

  /* 2. resolve parks it RESOLVED and waiting (WP1 R1/R3). */
  const int32_t resolve_rc = modukit_resolve(cid);
  int32_t state = -1;
  check(resolve_rc < 0, "resolve with the provider absent -> refused");
  check(modukit_state(cid, &state) == 0 && state == MODUKIT_STATE_RESOLVED,
        "state == RESOLVED (6) while waiting");
  printf("resolve rc=%d (state %d)\n", (int)resolve_rc, (int)state);

  /* 3. a manual start while waiting is refused, state unchanged. */
  const int32_t start_rc = modukit_start(cid);
  check(start_rc < 0, "manual start while waiting -> refused");
  check(modukit_state(cid, &state) == 0 && state == MODUKIT_STATE_RESOLVED,
        "still RESOLVED after the refusal");
  printf("start rc=%d (state %d)\n", (int)start_rc, (int)state);

  if (getenv("DEMO_TWO_BUNDLE_SABOTAGE") != NULL) {
    printf("TWO-BUNDLE SABOTAGE PASS (provider omitted -> consumer stays "
           "RESOLVED, start refused %d)\n",
           (int)start_rc);
    return 1; /* the lever's expected red */
  }

  /* 4. provider in: install -> resolve -> start; the consumer advances on
   * the provider's start RETURN (verb-tail drain), not on a later poll. */
  const char *pid = NULL;
  check(modukit_install(provider_manifest, &pid) == 0 && pid != NULL &&
            strcmp(pid, PROVIDER_ID) == 0,
        "install the provider");
  check(modukit_resolve(pid) == 0, "provider resolve");
  check(modukit_start(pid) == 0, "provider start");
  check(modukit_state(pid, &state) == 0 && state == MODUKIT_STATE_ACTIVE,
        "provider state == ACTIVE (4)");
  check(modukit_state(cid, &state) == 0 && state == MODUKIT_STATE_ACTIVE,
        "consumer ACTIVE on the provider start return");
  printf("consumer state after provider start: %d\n", (int)state);

  /* 5a. the consumer's registration is visible in the registry. */
  size_t find_len = 0;
  const char *filter = "(service.id=" CONSUMER_ID ")";
  const int32_t need = modukit_embed_find_services(filter, NULL, 0, &find_len);
  uint8_t *found = malloc(find_len + 1);
  int consumer_found = 0;
  if (need > 0 && found != NULL) {
    size_t copied = find_len;
    if (modukit_embed_find_services(filter, found, find_len, &copied) == need) {
      found[copied] = '\0';
      consumer_found = strstr((const char *)found, CONSUMER_ID) != NULL;
    }
  }
  free(found);
  check(consumer_found, "consumer service registered (find_services row)");

  /* 5b. the consumer's own service answers on the wire. Two native services
   * are live at once; the call door addresses the id the caller names (D113). */
  const char consumer_expected[] = CONSUMER_ID;
  uint8_t consumer_reply[256];
  const int32_t consumer_call =
      modukit_service_call(CONSUMER_ID, "whoami", NULL, 0, consumer_reply,
                           sizeof(consumer_reply));
  check(consumer_call == (int32_t)(sizeof(consumer_expected) - 1) &&
            memcmp(consumer_reply, consumer_expected,
                   sizeof(consumer_expected) - 1) == 0,
        "consumer service answers by its own id while the provider is live");
  printf("consumer whoami rc=%d\n", (int)consumer_call);

  /* 5c. the provider's service answers too - the composed application
   * serves both. */
  const uint8_t request[] = "{\"alpha\":1,\"beta\":2,\"gamma\":3}";
  const char expected[] = "{\"keys\":3,\"sum\":6}";
  uint8_t response[256];
  const int32_t call = modukit_service_call(PROVIDER_ID, "summarize", request,
                                            sizeof(request) - 1, response,
                                            sizeof(response));
  check(call == (int32_t)(sizeof(expected) - 1) &&
            memcmp(response, expected, sizeof(expected) - 1) == 0,
        "provider service answers while both are ACTIVE");
  printf("provider summarize rc=%d\n", (int)call);

  /* Teardown: consumer first, then the provider. */
  check(modukit_stop(cid) == 0, "stop the consumer");
  check(modukit_uninstall(cid) == 0, "uninstall the consumer");
  check(modukit_stop(pid) == 0, "stop the provider");
  check(modukit_uninstall(pid) == 0, "uninstall the provider");

  if (failures != 0) {
    printf("TWO-BUNDLE FAIL (%d)\n", failures);
    return 1;
  }
  printf("TWO-BUNDLE PASS (consumer Resolved first, ACTIVE on the provider "
         "start return)\n");
  return 0;
}
