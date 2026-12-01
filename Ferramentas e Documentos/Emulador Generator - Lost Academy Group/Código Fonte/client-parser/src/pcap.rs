use eg_core::{EgError, EgResult, GameVersionProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

const STATIC_KEY: &[u8; 64] = b"nKO/WctQ0AVLbpzfBkS6NevDYT8ourG5CRlmdjyJ72aswx4EPq1UgZhFMXH?3iI9";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcapOpcodeStat {
    pub direction: String,
    pub logical_opcode: u16,
    pub wire_opcode: u16,
    pub count: usize,
    pub min_payload_len: usize,
    pub max_payload_len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcapReport {
    pub source_path: String,
    pub s_key_seed: Option<u32>,
    pub total_frames_decoded: usize,
    pub opcodes: Vec<PcapOpcodeStat>,
}

/// Decrypts one Aion Classic 5.0 GameServer packet body in-place and advances stream key.
pub fn decrypt_aion_packet_body(body: &mut [u8], key: &mut u64) {
    if body.is_empty() {
        return;
    }
    let k = key.to_le_bytes();
    for i in (1..body.len()).rev() {
        body[i] ^= k[i & 7] ^ STATIC_KEY[i & 63] ^ body[i - 1];
    }
    *key = key.wrapping_add(body.len() as u64);
    body[0] ^= k[0];
}

/// Derives initial 64-bit stream cipher key from `SM_KEY` seed using `GameVersionProfile`.
pub fn derive_stream_key(seed: u32, version: &GameVersionProfile) -> u64 {
    let s = (seed.wrapping_sub(version.key_add_offset) ^ version.key_xor_mask) as u64;
    s ^ 0x8754_6CA1_0000_0000
}

/// Parses an Ethernet/IPv4/TCP PCAPNG capture on Aion GameServer port 7777,
/// decodes `S_KEY` handshake, decrypts C->S and S->C packet streams, validates `~raw_op`,
/// and returns observed opcode census.
pub fn parse_aion_pcapng(path: &Path, version: &GameVersionProfile) -> EgResult<PcapReport> {
    let raw = std::fs::read(path).map_err(|e| EgError::io(path, e))?;
    if raw.len() < 12 {
        return Err(EgError::Parse {
            format: "PCAPNG".into(),
            message: "Arquivo PCAPNG truncado".into(),
        });
    }

    let mut s2c_stream = Vec::new();
    let mut c2s_stream = Vec::new();
    let mut pos = 0usize;

    while pos + 12 <= raw.len() {
        let block_type = u32::from_le_bytes([raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]]);
        let block_len =
            u32::from_le_bytes([raw[pos + 4], raw[pos + 5], raw[pos + 6], raw[pos + 7]]) as usize;
        if block_len < 12 || pos + block_len > raw.len() {
            break;
        }
        // Enhanced Packet Block (EPB = 0x00000006)
        if block_type == 0x0000_0006 && block_len >= 32 {
            let cap_len = u32::from_le_bytes([
                raw[pos + 20],
                raw[pos + 21],
                raw[pos + 22],
                raw[pos + 23],
            ]) as usize;
            let pkt_start = pos + 28;
            if pkt_start + cap_len <= pos + block_len {
                extract_tcp_7777(&raw[pkt_start..pkt_start + cap_len], &mut c2s_stream, &mut s2c_stream);
            }
        }
        pos += block_len;
    }

    let mut s_key_seed = None;
    let mut stats: BTreeMap<(String, u16), PcapOpcodeStat> = BTreeMap::new();
    let mut total_decoded = 0usize;

    // Extract S_KEY from first S->C frame (len == 11, unencrypted, seed u32 @ offset 7)
    if s2c_stream.len() >= 11 {
        let first_len = u16::from_le_bytes([s2c_stream[0], s2c_stream[1]]) as usize;
        if first_len == 11 {
            let seed = u32::from_le_bytes([
                s2c_stream[7],
                s2c_stream[8],
                s2c_stream[9],
                s2c_stream[10],
            ]);
            s_key_seed = Some(seed);
            let init_key = derive_stream_key(seed, version);

            // Decode remaining S->C frames
            decode_direction_stream(
                &s2c_stream[11..],
                init_key,
                "S->C",
                version.static_server_packet_code,
                version,
                &mut stats,
                &mut total_decoded,
            );
            // Decode C->S frames
            decode_direction_stream(
                &c2s_stream,
                init_key,
                "C->S",
                111,
                version,
                &mut stats,
                &mut total_decoded,
            );
        }
    }

    Ok(PcapReport {
        source_path: path.display().to_string(),
        s_key_seed,
        total_frames_decoded: total_decoded,
        opcodes: stats.into_values().collect(),
    })
}

fn decode_direction_stream(
    stream: &[u8],
    mut key: u64,
    dir: &str,
    expected_dir_byte: u8,
    version: &GameVersionProfile,
    stats: &mut BTreeMap<(String, u16), PcapOpcodeStat>,
    total_decoded: &mut usize,
) {
    let mut pos = 0usize;
    while pos + 2 <= stream.len() {
        let frame_len = u16::from_le_bytes([stream[pos], stream[pos + 1]]) as usize;
        if frame_len < 7 || pos + frame_len > stream.len() {
            break;
        }
        let mut body = stream[pos + 2..pos + frame_len].to_vec();
        pos += frame_len;
        decrypt_aion_packet_body(&mut body, &mut key);
        if body.len() < 5 {
            continue;
        }
        let wire_op = u16::from_le_bytes([body[0], body[1]]);
        let dir_byte = body[2];
        let checksum = u16::from_le_bytes([body[3], body[4]]);
        if dir_byte != expected_dir_byte || checksum != !wire_op {
            break;
        }
        let logical_op = if dir == "C->S" {
            version.decode_client_opcode(wire_op)
        } else {
            version.decode_server_opcode(wire_op)
        };
        let payload_len = body.len() - 5;
        *total_decoded += 1;
        stats
            .entry((dir.to_string(), logical_op))
            .and_modify(|s| {
                s.count += 1;
                s.min_payload_len = s.min_payload_len.min(payload_len);
                s.max_payload_len = s.max_payload_len.max(payload_len);
            })
            .or_insert(PcapOpcodeStat {
                direction: dir.to_string(),
                logical_opcode: logical_op,
                wire_opcode: wire_op,
                count: 1,
                min_payload_len: payload_len,
                max_payload_len: payload_len,
            });
    }
}

fn extract_tcp_7777(eth: &[u8], c2s: &mut Vec<u8>, s2c: &mut Vec<u8>) {
    if eth.len() < 14 + 20 + 20 {
        return;
    }
    let ethertype = u16::from_be_bytes([eth[12], eth[13]]);
    if ethertype != 0x0800 {
        return;
    }
    let ip = &eth[14..];
    if (ip[0] >> 4) != 4 || ip[9] != 6 {
        return;
    }
    let ihl = ((ip[0] & 0x0F) as usize) * 4;
    let total_len = u16::from_be_bytes([ip[2], ip[3]]) as usize;
    if ihl < 20 || total_len > ip.len() || ihl + 20 > total_len {
        return;
    }
    let tcp = &ip[ihl..total_len];
    let src_port = u16::from_be_bytes([tcp[0], tcp[1]]);
    let dst_port = u16::from_be_bytes([tcp[2], tcp[3]]);
    let data_off = ((tcp[12] >> 4) as usize) * 4;
    if data_off < 20 || data_off > tcp.len() {
        return;
    }
    let payload = &tcp[data_off..];
    if payload.is_empty() {
        return;
    }
    if dst_port == 7777 {
        c2s.extend_from_slice(payload);
    } else if src_port == 7777 {
        s2c.extend_from_slice(payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_encrypt_decrypt_roundtrip() {
        let ver = GameVersionProfile::aion_classic_50_eu();
        let seed = 0x1234_5678u32;
        let init_key = derive_stream_key(seed, &ver);

        let plain = vec![0xF2, 0x00, 111, 0x0D, 0xFF, 0x01, 0x02, 0x03];
        // Forward encrypt (matching Aion stream cipher)
        let mut enc = plain.clone();
        let k = init_key.to_le_bytes();
        enc[0] ^= k[0];
        for i in 1..enc.len() {
            enc[i] ^= k[i & 7] ^ STATIC_KEY[i & 63] ^ enc[i - 1];
        }
        let mut dec_key = init_key;
        decrypt_aion_packet_body(&mut enc, &mut dec_key);
        assert_eq!(enc, plain);
        assert_eq!(dec_key, init_key + plain.len() as u64);
    }
}
