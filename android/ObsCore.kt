package com.cobayu.obscore

/**
 * Kotlin wrapper stub for libobs_core.so (C ABI defined in obs_core.h).
 *
 * Pair this with a thin JNI bridge calling the native C functions:
 * - obs_core_recommend_bitrate_kbps
 * - obs_core_is_valid_stream_url
 * - obs_core_frame_stats_*
 * - obs_core_switcher_*
 */
object ObsCore {
    init {
        System.loadLibrary("obs_core")
    }

    external fun recommendBitrateKbps(
        width: Int,
        height: Int,
        fps: Int,
        bppMilli: Int = 100
    ): Int

    external fun isValidStreamUrl(url: String): Boolean

    external fun switcherNew(
        lowKbps: Int = 1500,
        disconnectKbps: Int = 300,
        hysteresisSamples: Int = 2
    ): Long

    /** Returns 0 = Normal, 1 = Low, 2 = Disconnect. */
    external fun switcherUpdate(handle: Long, bitrateKbps: Int): Int

    external fun switcherFree(handle: Long)
}
