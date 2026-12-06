/* Open Delirium++ hybrid additions. World coordinates are Z-up, native units.
 * Requires a 0.9.3 hybrid SDK built with this feature milestone. */
#ifndef OPEN_DELIRIUM_BEHAVIOURS_H
#define OPEN_DELIRIUM_BEHAVIOURS_H
#include "delirium_physics.h"
#ifdef __cplusplus
extern "C" {
#endif
typedef struct NmAnimal NmAnimal;
NM_API int32_t nm_agent_hazard_awareness(NmAgent*, int32_t enabled, int32_t object_bracing);
/* enabled, shape ID, TTI, urgency, multiple threats, left/right phase,
 * hazard-free seconds. Phase 0 none, 1 intercept, 2 contact cushion. */
NM_API int32_t nm_agent_hazard_status(const NmAgent*, float* out, int32_t length);
NM_API int32_t nm_animal_count(void);
NM_API int32_t nm_animal_name(int32_t index, char* out, int32_t length);
/* controller: 0 authored upstream, 1 partial RDR2 reconstruction. */
NM_API NmAnimal* nm_animal_create(const NmWorld*, int32_t index, const float* xyz, float facing, int32_t controller);
NM_API void nm_animal_destroy(NmAnimal*);
NM_API int32_t nm_animal_step(NmAnimal*, const NmWorld*, float dt);
/* Return required float capacity when out is NULL; otherwise write xyz/xyzw. */
NM_API int32_t nm_animal_frames(const NmAnimal*, float* out, int32_t capacity);
NM_API int32_t nm_animal_hit(NmAnimal*, int32_t part, const float* xyz, const float* impulse, float damage);
NM_API int32_t nm_animal_set(NmAnimal*, const char* name, const char* value);
NM_API int32_t nm_animal_state(const NmAnimal*, char* out, int32_t length);
#ifdef __cplusplus
}
#endif
#endif
