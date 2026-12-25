/* Optional uncertainty interface of ricemath-teos10. It includes the plain header,
 * which it does not change. Each measured type has its own guard, so another
 * ricemath library header may define the same type in either include order.
 * Note: 0 means nothing to report; otherwise kind + 256 * (input position + 1).
 * Kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * A kind alone is a seam with no named input. A call with a note returns status 0.
 * New error kinds: RM_TEOS10_INVALID_STD_DEV and RM_TEOS10_STD_DEV_UNAVAILABLE.
 */
#ifndef RICEMATH_TEOS10_UNCERTAIN_H
#define RICEMATH_TEOS10_UNCERTAIN_H
#include "ricemath_teos10.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_TEOS10_INVALID_STD_DEV 7
#define RM_TEOS10_STD_DEV_UNAVAILABLE 8
#define RM_TEOS10_NOTE_NONE 0
#define RM_TEOS10_NOTE_NEAR_LIMIT 1
#define RM_TEOS10_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Static text for a note; do not free it. Positions above 9 give a generic text. */
const char *rm_teos10_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#include "ricemath_teos10_propagate.h"
#include "ricemath_teos10_measured.h"
#endif
