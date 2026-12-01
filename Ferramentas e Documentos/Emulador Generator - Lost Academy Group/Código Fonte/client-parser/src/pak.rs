use eg_core::{EgError, EgResult};
use flate2::read::DeflateDecoder;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const OBF_LFH: [u8; 4] = [0xAF, 0xB4, 0xFC, 0xFB]; // ~PK\x03\x04
const OBF_CDH: [u8; 4] = [0xAF, 0xB4, 0xFE, 0xFD]; // ~PK\x01\x02
const OBF_EOCD: [u8; 4] = [0xAF, 0xB4, 0xFA, 0xF9]; // ~PK\x05\x06

const PLAIN_LFH: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];
const PLAIN_CDH: [u8; 4] = [0x50, 0x4B, 0x01, 0x02];
const PLAIN_EOCD: [u8; 4] = [0x50, 0x4B, 0x05, 0x06];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PakKind {
    AionObfuscated,
    PlainZip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PakEntryInfo {
    pub name: String,
    pub compression_method: u16,
    pub crc32: u32,
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub local_header_offset: u64,
    pub flags: u16,
}

#[derive(Debug, Clone)]
pub struct PakArchive {
    pub kind: PakKind,
    pub entries: Vec<PakEntryInfo>,
}

impl PakArchive {
    /// Opens an Aion `.pak` (obfuscated or plain ZIP) and indexes its central directory
    /// without loading or decompressing payloads into memory.
    pub fn open(path: &Path) -> EgResult<Self> {
        let mut f = File::open(path).map_err(|e| EgError::io(path, e))?;
        let file_len = f.metadata().map_err(|e| EgError::io(path, e))?.len();
        if file_len < 22 {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: format!("Arquivo muito pequeno ({file_len} bytes)"),
            });
        }

        // Read up to last 65558 bytes to find EOCD safely (never do global byte replacement!)
        let tail_len = file_len.min(65536 + 22) as usize;
        let tail_start = file_len - tail_len as u64;
        f.seek(SeekFrom::Start(tail_start))
            .map_err(|e| EgError::io(path, e))?;
        let mut tail = vec![0u8; tail_len];
        f.read_exact(&mut tail).map_err(|e| EgError::io(path, e))?;

        let (kind, eocd_pos) = if let Some(pos) = rfind_sig(&tail, &OBF_EOCD) {
            (PakKind::AionObfuscated, pos)
        } else if let Some(pos) = rfind_sig(&tail, &PLAIN_EOCD) {
            (PakKind::PlainZip, pos)
        } else {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: "Assinatura EOCD (.pak ou ZIP) não encontrada".into(),
            });
        };

        if eocd_pos + 22 > tail.len() {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: "Cabeçalho EOCD truncado".into(),
            });
        }

        let eocd = &tail[eocd_pos..];
        let total_entries = u16::from_le_bytes([eocd[10], eocd[11]]) as usize;
        let cd_size = u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]) as usize;
        let cd_offset = u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]) as u64;

        if cd_offset.saturating_add(cd_size as u64) > file_len {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: format!(
                    "Central Directory fora dos limites do arquivo (offset={cd_offset}, size={cd_size}, file={file_len})"
                ),
            });
        }

        f.seek(SeekFrom::Start(cd_offset))
            .map_err(|e| EgError::io(path, e))?;
        let mut cd_buf = vec![0u8; cd_size];
        f.read_exact(&mut cd_buf)
            .map_err(|e| EgError::io(path, e))?;

        let expected_cd_sig = match kind {
            PakKind::AionObfuscated => &OBF_CDH,
            PakKind::PlainZip => &PLAIN_CDH,
        };

        let mut entries = Vec::with_capacity(total_entries);
        let mut cur = 0usize;
        for _ in 0..total_entries {
            if cur + 46 > cd_buf.len() {
                break;
            }
            if &cd_buf[cur..cur + 4] != expected_cd_sig {
                return Err(EgError::Parse {
                    format: "AION_PAK".into(),
                    message: format!("Assinatura Central Directory inválida em offset +{cur}"),
                });
            }
            let flags = u16::from_le_bytes([cd_buf[cur + 8], cd_buf[cur + 9]]);
            let method = u16::from_le_bytes([cd_buf[cur + 10], cd_buf[cur + 11]]);
            let crc32 = u32::from_le_bytes([
                cd_buf[cur + 16],
                cd_buf[cur + 17],
                cd_buf[cur + 18],
                cd_buf[cur + 19],
            ]);
            let comp_size = u32::from_le_bytes([
                cd_buf[cur + 20],
                cd_buf[cur + 21],
                cd_buf[cur + 22],
                cd_buf[cur + 23],
            ]);
            let uncomp_size = u32::from_le_bytes([
                cd_buf[cur + 24],
                cd_buf[cur + 25],
                cd_buf[cur + 26],
                cd_buf[cur + 27],
            ]);
            let name_len = u16::from_le_bytes([cd_buf[cur + 28], cd_buf[cur + 29]]) as usize;
            let extra_len = u16::from_le_bytes([cd_buf[cur + 30], cd_buf[cur + 31]]) as usize;
            let comment_len = u16::from_le_bytes([cd_buf[cur + 32], cd_buf[cur + 33]]) as usize;
            let lfh_offset = u32::from_le_bytes([
                cd_buf[cur + 42],
                cd_buf[cur + 43],
                cd_buf[cur + 44],
                cd_buf[cur + 45],
            ]) as u64;

            let name_start = cur + 46;
            let name_end = name_start + name_len;
            if name_end > cd_buf.len() {
                break;
            }
            let name = String::from_utf8_lossy(&cd_buf[name_start..name_end])
                .replace('\\', "/")
                .to_string();

            entries.push(PakEntryInfo {
                name,
                compression_method: method,
                crc32,
                compressed_size: comp_size,
                uncompressed_size: uncomp_size,
                local_header_offset: lfh_offset,
                flags,
            });
            cur = name_end + extra_len + comment_len;
        }

        Ok(Self { kind, entries })
    }

    /// Reads, decrypts (XOR-32 via C ABI when obfuscated), decompresses, and CRC32-verifies one entry.
    pub fn read_entry(&self, pak_path: &Path, entry: &PakEntryInfo) -> EgResult<Vec<u8>> {
        let mut f = File::open(pak_path).map_err(|e| EgError::io(pak_path, e))?;
        f.seek(SeekFrom::Start(entry.local_header_offset))
            .map_err(|e| EgError::io(pak_path, e))?;

        let mut lfh = [0u8; 30];
        f.read_exact(&mut lfh).map_err(|e| EgError::io(pak_path, e))?;

        let expected_lfh = match self.kind {
            PakKind::AionObfuscated => &OBF_LFH,
            PakKind::PlainZip => &PLAIN_LFH,
        };
        if &lfh[0..4] != expected_lfh {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: format!(
                    "Local File Header inválido para '{}' em offset {}",
                    entry.name, entry.local_header_offset
                ),
            });
        }

        let name_len = u16::from_le_bytes([lfh[26], lfh[27]]) as u64;
        let extra_len = u16::from_le_bytes([lfh[28], lfh[29]]) as u64;
        let data_offset = entry.local_header_offset + 30 + name_len + extra_len;
        f.seek(SeekFrom::Start(data_offset))
            .map_err(|e| EgError::io(pak_path, e))?;

        let mut compressed = vec![0u8; entry.compressed_size as usize];
        f.read_exact(&mut compressed)
            .map_err(|e| EgError::io(pak_path, e))?;

        if self.kind == PakKind::AionObfuscated {
            eg_native::pak_xor_prefix_in_place(&mut compressed, entry.compressed_size);
        }

        let out = match entry.compression_method {
            0 => compressed,
            8 => {
                let mut decoder = DeflateDecoder::new(&compressed[..]);
                let mut buf = Vec::with_capacity(entry.uncompressed_size as usize);
                decoder.read_to_end(&mut buf).map_err(|e| EgError::Parse {
                    format: "AION_PAK".into(),
                    message: format!("Falha DEFLATE em '{}': {e}", entry.name),
                })?;
                buf
            }
            other => {
                return Err(EgError::Parse {
                    format: "AION_PAK".into(),
                    message: format!("Método de compressão não suportado ({other}) em '{}'", entry.name),
                });
            }
        };

        if out.len() != entry.uncompressed_size as usize {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: format!(
                    "Tamanho descomprimido divergente em '{}': esperado {}, obtido {}",
                    entry.name,
                    entry.uncompressed_size,
                    out.len()
                ),
            });
        }
        let actual_crc = eg_native::crc32_ieee(&out);
        if actual_crc != entry.crc32 {
            return Err(EgError::Parse {
                format: "AION_PAK".into(),
                message: format!(
                    "CRC-32 inválido em '{}': esperado 0x{:08X}, obtido 0x{:08X}",
                    entry.name, entry.crc32, actual_crc
                ),
            });
        }
        Ok(out)
    }

    pub fn find_entry_ci(&self, target_name: &str) -> Option<&PakEntryInfo> {
        let needle = target_name.replace('\\', "/").to_ascii_lowercase();
        self.entries.iter().find(|e| {
            let lower = e.name.to_ascii_lowercase();
            lower == needle || lower.ends_with(&format!("/{needle}"))
        })
    }
}

fn rfind_sig(buf: &[u8], sig: &[u8; 4]) -> Option<usize> {
    if buf.len() < 4 {
        return None;
    }
    let mut i = buf.len() - 4;
    loop {
        if &buf[i..i + 4] == sig {
            return Some(i);
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::DeflateEncoder;
    use std::io::Write;
    use tempfile::tempdir;

    fn build_synthetic_aion_pak(entry_name: &str, payload: &[u8], obfuscated: bool) -> Vec<u8> {
        let crc = eg_native::crc32_ieee(payload);
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(payload).unwrap();
        let mut comp = enc.finish().unwrap();
        let comp_len = comp.len() as u32;
        if obfuscated {
            eg_native::pak_xor_prefix_in_place(&mut comp, comp_len);
        }

        let name_b = entry_name.as_bytes();
        let (lfh_sig, cdh_sig, eocd_sig) = if obfuscated {
            (OBF_LFH, OBF_CDH, OBF_EOCD)
        } else {
            (PLAIN_LFH, PLAIN_CDH, PLAIN_EOCD)
        };

        let mut out = Vec::new();
        out.extend_from_slice(&lfh_sig);
        out.extend_from_slice(&20u16.to_le_bytes()); // version
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&8u16.to_le_bytes()); // deflate
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_len.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_b);
        out.extend_from_slice(&comp);

        let cd_offset = out.len() as u32;
        out.extend_from_slice(&cdh_sig);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&8u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_len.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // lfh_offset
        out.extend_from_slice(name_b);
        let cd_size = (out.len() as u32) - cd_offset;

        out.extend_from_slice(&eocd_sig);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn parses_obfuscated_and_plain_paks_with_crc_verification() {
        let dir = tempdir().unwrap();
        let payload = b"<client_items><client_item><id>100000001</id><name>sword_test</name></client_item></client_items>";

        for (fname, obf) in [("items.pak", true), ("plain.pak", false)] {
            let p = dir.path().join(fname);
            std::fs::write(&p, build_synthetic_aion_pak("client_items.xml", payload, obf)).unwrap();
            let pak = PakArchive::open(&p).unwrap();
            assert_eq!(pak.entries.len(), 1);
            let extracted = pak.read_entry(&p, &pak.entries[0]).unwrap();
            assert_eq!(extracted, payload);
        }
    }
}
