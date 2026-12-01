#ifndef EG_NATIVE_H
#define EG_NATIVE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Self-inverse Aion Classic PAK first-32-byte XOR transform using the verified 1056-byte table.
 * Returns number of bytes transformed (min(32, len)).
 */
size_t eg_pak_xor_prefix(uint8_t *buf, size_t len, uint32_t compressed_len);

/**
 * Standard IEEE 802.3 CRC-32 (init=0xFFFFFFFF, poly=0xEDB88320, final XOR=0xFFFFFFFF).
 */
uint32_t eg_crc32_ieee(const uint8_t *buf, size_t len);

/**
 * Aion FX namelist_*.index CRC-32 variant (init=0, poly=0xEDB88320, NO final XOR).
 */
uint32_t eg_crc32_aion_fx(const uint8_t *buf, size_t len);

/**
 * Fast native scan for NUL-terminated ASCII identifiers starting with `prefix` (e.g. "S_" or "C_").
 * Writes matched byte offsets into `out_offsets` up to `max_offsets` and returns total stored.
 */
size_t eg_scan_ascii_ident_prefix(
    const uint8_t *haystack,
    size_t haystack_len,
    const uint8_t *prefix,
    size_t prefix_len,
    size_t min_ident_len,
    size_t max_ident_len,
    uint64_t *out_offsets,
    size_t max_offsets
);

#ifdef __cplusplus
}
#endif

#endif /* EG_NATIVE_H */
