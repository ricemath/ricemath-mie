/* Included by harness.c so the existing gate also compiles the replay. */
#include <stdlib.h>
#include <inttypes.h>
static int replay(HMODULE module, const char *path);
static int replay(HMODULE module, const char *path) {
    (void)module;
    FILE *input = fopen(path, "r");
    if (input == NULL) { fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    (void)fclose(input);
    fprintf(stderr, "Replay requires all 44 registered UDFs\n");
    return 1;
}
