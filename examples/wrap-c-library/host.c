/* wrap-c-host - WP6 Slice A: run the wrapped-library bundle end to end.
 *
 * argv[1] is either the bundle directory (the packer's output) or the
 * manifest file. The manifest's `artifact` is bundle-relative; this host
 * resolves it against the manifest's directory before the kernel sees it.
 *
 * The proof is the library's REAL output: service_call("summarize") on
 * {"alpha":1,"beta":2,"gamma":3} must answer {"keys":3,"sum":6}.
 *
 * Prints `WRAP-C-HOST PASS` only when every step asserted clean.
 */
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "modukit_embed.h"

/* The compiler definition the CMakeLists pins (one source: the bundle id
 * property rendered into both the descriptor header and this define). */
#define BUNDLE_ID MODUKIT_BUNDLE_ID
#define REQUEST "{\"alpha\":1,\"beta\":2,\"gamma\":3}"
#define EXPECTED "{\"keys\":3,\"sum\":6}"

#define PATH_CAP 4096
#define TEXT_CAP (64 * 1024)

static int failures = 0;

static void check(int ok, const char *what) {
  if (ok) {
    printf("ok:   %s\n", what);
  } else {
    printf("FAIL: %s\n", what);
    ++failures;
  }
}

static int read_text(const char *path, char *buf, size_t cap) {
  FILE *f = fopen(path, "rb");
  if (f == NULL) {
    return 0;
  }
  const size_t n = fread(buf, 1, cap - 1, f);
  const int extra = fgetc(f) != EOF;
  fclose(f);
  if (extra) {
    return 0;
  }
  buf[n] = '\0';
  return 1;
}

/* Bundle-relative `artifact` -> absolute, in place (the packer writes the
 * entry bundle-relative; the kernel requires an existing file path). */
static int absolutize(const char *dir, const char *toml, char *out, size_t cap) {
  const char *key = "\nartifact = \"";
  const char *at = strstr(toml, key);
  if (at == NULL) {
    return 0;
  }
  at += strlen(key);
  if (strchr(at, '"') == NULL) {
    return 0;
  }
  const int absolute =
      at[0] == '/' || (isalpha((unsigned char)at[0]) && at[1] == ':');
  const int head = (int)(at - toml);
  const int n = snprintf(out, cap, "%.*s%s%s%s", head, toml,
                         absolute ? "" : dir, absolute ? "" : "/", at);
  return n > 0 && (size_t)n < cap;
}

int main(int argc, char **argv) {
  if (argc < 2) {
    fprintf(stderr, "usage: %s <bundle-dir-or-manifest>\n", argv[0]);
    return 2;
  }
  char dir[PATH_CAP];
  char path[PATH_CAP + 32];
  char raw[TEXT_CAP];
  if (snprintf(dir, sizeof(dir), "%s", argv[1]) <= 0) {
    return 2;
  }
  if (snprintf(path, sizeof(path), "%s/modukit.toml", dir) <= 0 ||
      !read_text(path, raw, sizeof(raw))) {
    if (snprintf(path, sizeof(path), "%s", argv[1]) <= 0 ||
        !read_text(path, raw, sizeof(raw))) {
      fprintf(stderr, "WRAP-C-HOST FAIL: cannot read a manifest at %s\n", argv[1]);
      return 1;
    }
    char *slash = strrchr(dir, '/');
    if (slash == NULL) {
      snprintf(dir, sizeof(dir), ".");
    } else if (slash == dir) {
      dir[1] = '\0';
    } else {
      *slash = '\0';
    }
  }
  static char manifest[TEXT_CAP + PATH_CAP];
  if (!absolutize(dir, raw, manifest, sizeof(manifest))) {
    fprintf(stderr, "WRAP-C-HOST FAIL: the manifest carries no artifact line\n");
    return 1;
  }

  check(modukit_embed_abi_version() == (int32_t)MODUKIT_EMBED_ABI_VERSION,
        "embed ABI handshake");
  const char *id = NULL;
  check(modukit_install(manifest, &id) == 0 && id != NULL &&
            strcmp(id, BUNDLE_ID) == 0,
        "install the wrapped bundle -> canonical id");
  if (failures != 0) {
    printf("WRAP-C-HOST FAIL (%d, install door)\n", failures);
    return 1;
  }
  check(modukit_resolve(id) == 0, "resolve -> ABI v1 handshake green");
  check(modukit_start(id) == 0, "start -> ACTIVE");
  int32_t state = -1;
  check(modukit_state(id, &state) == 0 && state == MODUKIT_STATE_ACTIVE,
        "state == ACTIVE (4)");

  const uint8_t request[] = REQUEST;
  uint8_t response[512];
  const int32_t call =
      modukit_service_call(BUNDLE_ID, "summarize", request,
                           sizeof(request) - 1, response, sizeof(response));
  check(call == (int32_t)(sizeof(EXPECTED) - 1) &&
            memcmp(response, EXPECTED, sizeof(EXPECTED) - 1) == 0,
        "service_call summarize answers the cJSON summary verbatim");
  if (call >= 0) {
    printf("library output: %.*s\n", (int)call, (const char *)response);
  }

  /* An embedded NUL is refused, never parsed as a truncated request. */
  const uint8_t nul_request[] = "{\"alpha\":1}\0{\"beta\":2}";
  check(modukit_service_call(BUNDLE_ID, "summarize", nul_request,
                             sizeof(nul_request) - 1, response,
                             sizeof(response)) == -MODUKIT_SERVICE_CALL_FAILED,
        "a request with an embedded NUL is refused");

  check(modukit_stop(id) == 0, "stop -> RESOLVED");
  check(modukit_uninstall(id) == 0, "uninstall -> UNINSTALLED");
  if (failures != 0) {
    printf("WRAP-C-HOST FAIL (%d)\n", failures);
    return 1;
  }
  printf("WRAP-C-HOST PASS (cJSON 1.7.18 summarize -> %s)\n", EXPECTED);
  return 0;
}
