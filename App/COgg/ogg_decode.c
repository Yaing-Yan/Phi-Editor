// Small wrapper around stb_vorbis (public domain, see stb_vorbis.c).
#include "stb_vorbis.inc"

#include "ogg_decode.h"
#include <stdlib.h>

int phi_ogg_decode(const uint8_t *data, size_t length,
                   int16_t **out_samples, int *out_channels,
                   int *out_sample_rate, int *out_frames) {
    if (!data || length == 0 || !out_samples || !out_channels || !out_sample_rate || !out_frames) {
        return 0;
    }
    int error = 0;
    stb_vorbis *vorbis = stb_vorbis_open_memory(data, (int)length, &error, NULL);
    if (!vorbis) {
        return 0;
    }
    stb_vorbis_info info = stb_vorbis_get_info(vorbis);
    int channels = info.channels > 0 ? info.channels : 1;
    int frames_total = (int)stb_vorbis_stream_length_in_samples(vorbis);
    if (frames_total <= 0) {
        frames_total = 44100 * 600; // generous upper bound when unknown
    }
    size_t capacity = (size_t)frames_total * (size_t)channels;
    int16_t *buffer = (int16_t *)malloc(capacity * sizeof(int16_t));
    if (!buffer) {
        stb_vorbis_close(vorbis);
        return 0;
    }
    int produced = stb_vorbis_get_samples_short_interleaved(vorbis, channels, buffer, (int)capacity);
    stb_vorbis_close(vorbis);
    if (produced <= 0) {
        free(buffer);
        return 0;
    }
    *out_samples = buffer;
    *out_channels = channels;
    *out_sample_rate = (int)info.sample_rate;
    *out_frames = produced;
    return 1;
}

void phi_ogg_free(int16_t *samples) {
    free(samples);
}
