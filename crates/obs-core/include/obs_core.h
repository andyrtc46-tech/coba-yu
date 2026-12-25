#ifndef OBS_CORE_H
#define OBS_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct FrameStats ObsCoreFrameStats;
typedef struct BitrateSwitcher ObsCoreSwitcher;

uint32_t obs_core_recommend_bitrate_kbps(
    uint32_t width,
    uint32_t height,
    uint32_t fps,
    uint32_t bpp_milli
);

int32_t obs_core_is_valid_stream_url(const char *url);

ObsCoreFrameStats *obs_core_frame_stats_new(void);
void obs_core_frame_stats_free(ObsCoreFrameStats *stats);
void obs_core_frame_stats_record(ObsCoreFrameStats *stats, int32_t dropped);
uint32_t obs_core_frame_stats_drop_rate_permille(const ObsCoreFrameStats *stats);

ObsCoreSwitcher *obs_core_switcher_new(
    uint32_t low_kbps,
    uint32_t disconnect_kbps,
    uint32_t hysteresis_samples
);
void obs_core_switcher_free(ObsCoreSwitcher *sw);
/* Returns 0 = Normal, 1 = Low, 2 = Disconnect */
int32_t obs_core_switcher_update(ObsCoreSwitcher *sw, uint32_t bitrate_kbps);

#ifdef __cplusplus
}
#endif

#endif /* OBS_CORE_H */
