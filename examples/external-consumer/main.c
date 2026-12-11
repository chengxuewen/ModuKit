/* External C consumer (WP3 P1) - built OUT OF TREE against the installed
 * ModuKit package. The only input is the install prefix; nothing from the
 * framework source tree is on the include path.
 *
 * Without an argument it proves the link (ABI handshake + PASS). With one it
 * also walks the lifecycle of a dl bundle: install -> resolve -> start ->
 * state -> stop -> uninstall.
 */
#include <stdio.h>
#include <string.h>

#include "modukit_embed.h"

#define EXTERNAL_ID "com.example.modukit.demo"
#define EXTERNAL_VERSION "0.1.0"
#define STATE_ACTIVE 4

static int fail(const char *what, int32_t rc) {
    fprintf(stderr, "EXTERNAL-CONSUMER FAIL (%s rc=%d)\n", what, (int)rc);
    return 1;
}

int main(int argc, char **argv) {
    const int32_t abi = modukit_embed_abi_version();
    printf("EXTERNAL-CONSUMER abi=%d\n", (int)abi);
    if (abi != (int32_t)MODUKIT_EMBED_ABI_VERSION) {
        return fail("abi handshake", abi);
    }
    if (argc < 2) {
        printf("EXTERNAL-CONSUMER PASS (link only)\n");
        return 0;
    }

    char manifest[2048];
    const int n = snprintf(manifest, sizeof manifest,
                           "id = \"" EXTERNAL_ID "\"\nversion = \"" EXTERNAL_VERSION
                           "\"\n[entry]\nkind = \"dl\"\nartifact = \"%s\"\n",
                           argv[1]);
    if (n <= 0 || (size_t)n >= sizeof manifest) {
        return fail("manifest assembly", n);
    }

    const char *id = NULL;
    int32_t rc = modukit_install(manifest, &id);
    if (rc != 0 || id == NULL) {
        return fail("install", rc);
    }
    if (strcmp(id, EXTERNAL_ID) != 0) {
        return fail("install identity", rc);
    }
    if ((rc = modukit_resolve(id)) != 0) {
        return fail("resolve", rc);
    }
    if ((rc = modukit_start(id)) != 0) {
        return fail("start", rc);
    }
    int32_t state = -1;
    if ((rc = modukit_state(id, &state)) != 0 || state != STATE_ACTIVE) {
        return fail("state (want ACTIVE)", state);
    }
    printf("EXTERNAL-CONSUMER state=%d\n", (int)state);
    if ((rc = modukit_stop(id)) != 0) {
        return fail("stop", rc);
    }
    if ((rc = modukit_uninstall(id)) != 0) {
        return fail("uninstall", rc);
    }
    printf("EXTERNAL-CONSUMER PASS (install/resolve/start/stop/uninstall)\n");
    return 0;
}
