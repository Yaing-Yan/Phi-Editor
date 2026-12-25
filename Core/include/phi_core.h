#ifndef PHI_CORE_H
#define PHI_CORE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Run one command against the process-wide chart session.
///
/// `command` is a NUL-terminated UTF-8 string such as "open", "evaluate",
/// "edit" or "save". `args` is a NUL-terminated JSON object (or NULL for `{}`).
///
/// The result is a malloc'd NUL-terminated JSON string:
///   {"ok": true, ...}  or  {"ok": false, "error": "..."}
/// It must be released with `phi_free`.
char *phi_call(const char *command, const char *args);

/// Release a string returned by `phi_call`.
void phi_free(char *string);

/// Library version (static, do not free).
const char *phi_version(void);

#ifdef __cplusplus
}
#endif

#endif /* PHI_CORE_H */
