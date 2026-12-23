#ifndef TAILREMOTE_CORE_H
#define TAILREMOTE_CORE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct MacKeyRouter TrvMacKeyRouter;

/* Memory */
void trv_string_free(char *s);

/* Logging */
void trv_log_start(void);
void trv_log_write(const char *message);
void trv_log_flush(void);
char *trv_log_path(void);

/* URL & origin */
char *trv_normalize_url(const char *raw);
char *trv_origin_string(const char *raw);
bool trv_is_same_origin(const char *a, const char *b);

/* Localization */
char *trv_detect_language(void);
char *trv_normalize_language(const char *code);
char *trv_available_languages_json(void);
char *trv_locale_json(const char *code);
char *trv_locale_string(const char *code, const char *section, const char *key);

/* Shared viewer JS snippets */
char *trv_dispatch_function(void);
char *trv_focus_login_script(void);
char *trv_blur_login_script(void);

/* macOS KeyRouter
 * event_kind: 0=KeyDown, 1=KeyUp, 2=FlagsChanged, 3=Media
 */
TrvMacKeyRouter *trv_mac_router_new(void);
void trv_mac_router_free(TrvMacKeyRouter *router);
void trv_mac_router_set_armed(TrvMacKeyRouter *router, bool armed);
bool trv_mac_router_armed(const TrvMacKeyRouter *router);
void trv_mac_router_set_caps_lock_remapped(TrvMacKeyRouter *router, bool remapped);
void trv_mac_router_forget_swallowed(TrvMacKeyRouter *router);
bool trv_mac_router_is_tracking(
    const TrvMacKeyRouter *router,
    int event_kind,
    int64_t code,
    bool down,
    bool is_repeat
);
bool trv_mac_router_is_caps_lock_stand_in(const TrvMacKeyRouter *router, int64_t key_code);
int64_t trv_mac_router_caps_lock_stand_in_key_code(void);
int trv_mac_router_modifier_is_down(int64_t key_code, uint64_t raw_flags, bool was_down);
char *trv_mac_router_route_json(
    TrvMacKeyRouter *router,
    int event_kind,
    int64_t code,
    bool down,
    bool is_repeat,
    uint64_t raw_flags
);
char *trv_mac_router_release_held_keys_json(TrvMacKeyRouter *router);
char *trv_mac_router_forward_js(
    const char *code,
    const char *key,
    const char *shifted_key,
    uint32_t legacy_key_code,
    uint32_t location,
    bool down,
    bool is_repeat,
    uint64_t raw_flags
);

#ifdef __cplusplus
}
#endif

#endif /* TAILREMOTE_CORE_H */
