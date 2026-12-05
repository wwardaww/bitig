#ifndef BITIG_H
#define BITIG_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Input script modes supported by Bitig IME.
 */
enum BitigInputMode {
    BITIG_MODE_LATIN = 0,
    BITIG_MODE_CHAGATAI = 1,
    BITIG_MODE_OTTOMAN = 2,
    BITIG_MODE_GOKTURK = 3
};

/**
 * Opaque stateful IME session handle.
 * Create one engine per input context or synchronize externally.
 */
typedef struct BitigEngine BitigEngine;

/**
 * Allocates and initializes a new stateful Bitig IME session.
 */
BitigEngine *bitig_engine_new(void);

/**
 * Frees an engine allocated by bitig_engine_new(). Safe with NULL.
 */
void bitig_engine_free(BitigEngine *engine);

/**
 * Sets the active script mode (0=Latin, 1=Chagatai, 2=Ottoman, 3=Gokturk).
 * Invalid values fall back to BITIG_MODE_LATIN.
 */
void bitig_set_mode(BitigEngine *engine, uint8_t mode);

/**
 * Returns the active script mode (0..3). Returns BITIG_MODE_LATIN if engine is NULL.
 */
uint8_t bitig_get_mode(const BitigEngine *engine);

/**
 * Appends a UTF-8 character or string to the preedit buffer and refreshes candidates.
 * Returns true if the preedit state changed, false if ignored (NULL, invalid UTF-8, or Latin mode).
 */
bool bitig_push_utf8(BitigEngine *engine, const char *text);

/**
 * Deletes the last Unicode scalar value from the preedit buffer and refreshes candidates.
 * Returns true if a character was removed, false if empty or NULL.
 */
bool bitig_backspace(BitigEngine *engine);

/**
 * Clears the preedit buffer and resets candidate selection.
 */
void bitig_clear(BitigEngine *engine);

/**
 * Moves candidate selection by delta (+1 next, -1 previous) with wrap-around.
 * Returns true if candidates exist and selection updated.
 */
bool bitig_move_selection(BitigEngine *engine, int32_t delta);

/**
 * Returns a newly allocated UTF-8 JSON string describing the current preedit state:
 * {
 *   "preedit": "...",
 *   "mode": "chagatai" | "ottoman" | "gokturk" | "latin",
 *   "mode_id": 0..3,
 *   "selected_index": 0,
 *   "candidates": [
 *     { "text": "...", "label": "...", "note": "..." }
 *   ]
 * }
 * Caller MUST free the returned pointer with bitig_string_free().
 */
char *bitig_get_preedit_json(const BitigEngine *engine);

/**
 * Selects the candidate at 0-based `index`, clears the preedit buffer, and returns
 * the committed UTF-8 string. Falls back to selected candidate or raw preedit if out of range.
 * Caller MUST free the returned pointer with bitig_string_free().
 */
char *bitig_select_index(BitigEngine *engine, size_t index);

/**
 * Commits the currently selected candidate (or raw preedit if no candidates),
 * clears the preedit buffer, and returns the committed UTF-8 string.
 * Caller MUST free the returned pointer with bitig_string_free().
 */
char *bitig_commit_raw(BitigEngine *engine);

/**
 * Frees any C string returned by bitig_get_preedit_json(), bitig_select_index(),
 * or bitig_commit_raw(). Safe with NULL.
 */
void bitig_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* BITIG_H */
