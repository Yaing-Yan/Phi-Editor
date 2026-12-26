#ifndef PHI_OGG_DECODE_H
#define PHI_OGG_DECODE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Decode an Ogg Vorbis buffer into interleaved signed 16-bit PCM.
///
/// On success returns 1 and fills `*out_samples` (caller frees with
/// `phi_ogg_free`), `*out_channels`, `*out_sample_rate` and `*out_frames`
/// (frames per channel, i.e. samples / channels).
/// Returns 0 when the buffer is not a valid Ogg Vorbis stream.
int phi_ogg_decode(const uint8_t *data, size_t length,
                   int16_t **out_samples, int *out_channels,
                   int *out_sample_rate, int *out_frames);

void phi_ogg_free(int16_t *samples);

#ifdef __cplusplus
}
#endif

#endif
