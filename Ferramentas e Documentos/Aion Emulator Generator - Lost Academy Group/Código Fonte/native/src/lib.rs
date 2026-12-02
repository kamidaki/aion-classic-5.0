//! Safe Rust FFI bindings to the C11 native helper library (`eg_native.c`).
//! Provides verified, high-throughput Aion PAK XOR-32 transforms, IEEE/Aion-FX CRC-32,
//! and binary identifier scanning over large PE images.

unsafe extern "C" {
    fn eg_pak_xor_prefix(buf: *mut u8, len: usize, compressed_len: u32) -> usize;
    fn eg_crc32_ieee(buf: *const u8, len: usize) -> u32;
    fn eg_crc32_aion_fx(buf: *const u8, len: usize) -> u32;
    fn eg_scan_ascii_ident_prefix(
        haystack: *const u8,
        haystack_len: usize,
        prefix: *const u8,
        prefix_len: usize,
        min_ident_len: usize,
        max_ident_len: usize,
        out_offsets: *mut u64,
        max_offsets: usize,
    ) -> usize;
}

/// Applies the self-inverse Aion `.pak` first-32-byte XOR transform in-place.
pub fn pak_xor_prefix_in_place(buf: &mut [u8], compressed_len: u32) -> usize {
    if buf.is_empty() {
        return 0;
    }
    // SAFETY: `buf.as_mut_ptr()` is valid for `buf.len()` writable bytes.
    unsafe { eg_pak_xor_prefix(buf.as_mut_ptr(), buf.len(), compressed_len) }
}

/// Computes standard IEEE 802.3 CRC-32 (used to validate extracted `.pak` entries).
pub fn crc32_ieee(data: &[u8]) -> u32 {
    if data.is_empty() {
        return 0;
    }
    // SAFETY: `data.as_ptr()` is valid for `data.len()` readable bytes.
    unsafe { eg_crc32_ieee(data.as_ptr(), data.len()) }
}

/// Computes Aion FX `namelist_*.index` CRC-32 (init = 0, no final XOR) over uppercase ASCII/Latin-1.
pub fn crc32_aion_fx(name: &str) -> u32 {
    let upper = name.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    if bytes.is_empty() {
        return 0;
    }
    // SAFETY: `bytes.as_ptr()` is valid for `bytes.len()` readable bytes.
    unsafe { eg_crc32_aion_fx(bytes.as_ptr(), bytes.len()) }
}

/// Scans a binary slice for NUL-terminated uppercase ASCII identifiers matching `prefix`
/// (e.g., `b"S_"` or `b"C_"` in `Game.dll`), returning `(file_offset, string)` pairs.
pub fn scan_ascii_ident_prefix(
    haystack: &[u8],
    prefix: &[u8],
    min_len: usize,
    max_len: usize,
    max_matches: usize,
) -> Vec<(u64, String)> {
    if haystack.is_empty() || prefix.is_empty() || max_matches == 0 {
        return Vec::new();
    }
    let mut offsets = vec![0u64; max_matches];
    // SAFETY: pointers and lengths are valid for the duration of the call.
    let count = unsafe {
        eg_scan_ascii_ident_prefix(
            haystack.as_ptr(),
            haystack.len(),
            prefix.as_ptr(),
            prefix.len(),
            min_len,
            max_len,
            offsets.as_mut_ptr(),
            offsets.len(),
        )
    };
    let mut out = Vec::with_capacity(count);
    for &off in &offsets[..count] {
        let start = off as usize;
        if let Some(rel_end) = haystack[start..].iter().position(|&b| b == 0) {
            if let Ok(s) = std::str::from_utf8(&haystack[start..start + rel_end]) {
                out.push((off, s.to_string()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pak_xor_is_self_inverse() {
        let original = b"Aion Classic 5.0 PAK compressed payload test buffer!!".to_vec();
        let mut buf = original.clone();
        let changed = pak_xor_prefix_in_place(&mut buf, original.len() as u32);
        assert_eq!(changed, 32);
        assert_ne!(buf[..32], original[..32]);
        assert_eq!(buf[32..], original[32..]);
        pak_xor_prefix_in_place(&mut buf, original.len() as u32);
        assert_eq!(buf, original);
    }

    #[test]
    fn pak_xor_table_index_958_matches_official_classic50() {
        // Regression test: index 958 must be 0xA0 (required by WorldId.xml & client_instance_cooltime.xml)
        let mut buf = [0u8; 1];
        pak_xor_prefix_in_place(&mut buf, 958);
        assert_eq!(buf[0], 0xA0);
    }

    #[test]
    fn crc32_ieee_standard_check_value() {
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF43926);
    }

    #[test]
    fn crc32_aion_fx_is_case_insensitive_and_nonzero() {
        let a = crc32_aion_fx("fx_skill_hit");
        let b = crc32_aion_fx("FX_SKILL_HIT");
        assert_eq!(a, b);
        assert_ne!(a, 0);
    }

    #[test]
    fn scan_finds_packet_identifiers() {
        let blob = b"\x00\x01S_VERSION_CHECK\x00junk\x00S_PUT_NPC\x00NO_S_FAKE\x00C_USE_SKILL\x00";
        let s_hits = scan_ascii_ident_prefix(blob, b"S_", 4, 48, 32);
        assert_eq!(s_hits.len(), 2);
        assert_eq!(s_hits[0].1, "S_VERSION_CHECK");
        assert_eq!(s_hits[1].1, "S_PUT_NPC");
        let c_hits = scan_ascii_ident_prefix(blob, b"C_", 4, 48, 32);
        assert_eq!(c_hits.len(), 1);
        assert_eq!(c_hits[0].1, "C_USE_SKILL");
    }
}
