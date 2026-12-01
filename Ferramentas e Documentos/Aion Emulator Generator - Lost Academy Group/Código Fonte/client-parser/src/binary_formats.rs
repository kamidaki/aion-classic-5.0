use eg_core::{EgError, EgResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxHeaderInfo {
    pub magic: String,
    pub version: u32,
    pub subtype: u32,
    pub record_count: u32,
    pub record_size_hint: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathDatInfo {
    pub header_bytes: usize,
    pub block1_len: i32,
    pub block2_len: i32,
    pub file_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeSectionInfo {
    pub name: String,
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub raw_size: u32,
    pub raw_offset: u32,
    pub entropy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeInspection {
    pub is_pe64: bool,
    pub architecture: String,
    pub machine: u16,
    pub timestamp: u32,
    pub entry_point_rva: u32,
    pub image_base: u64,
    pub export_dir_rva: u32,
    pub import_dir_rva: u32,
    pub security_dir_rva: u32,
    pub tls_dir_rva: u32,
    pub file_entropy: f64,
    pub sections: Vec<PeSectionInfo>,
    pub packed_or_protected: bool,
    pub protection_reasons: Vec<String>,
}

pub fn shannon_entropy(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let mut counts = [0u64; 256];
    for &b in bytes {
        counts[b as usize] += 1;
    }
    let total = bytes.len() as f64;
    let mut h = 0.0f64;
    for &c in &counts {
        if c > 0 {
            let p = (c as f64) / total;
            h -= p * p.log2();
        }
    }
    (h * 10_000.0).round() / 10_000.0
}

pub fn inspect_fx_header(bytes: &[u8]) -> EgResult<FxHeaderInfo> {
    if bytes.len() < 15 {
        return Err(EgError::Parse {
            format: "AION_FX".into(),
            message: "Cabeçalho FX menor que 15 bytes".into(),
        });
    }
    let magic = String::from_utf8_lossy(&bytes[0..3]).to_string();
    if magic != "CRY" && magic != "FXC" {
        return Err(EgError::Parse {
            format: "AION_FX".into(),
            message: format!("Magic FX inesperado: '{magic}'"),
        });
    }
    let version = u32::from_le_bytes([bytes[3], bytes[4], bytes[5], bytes[6]]);
    let subtype = u32::from_le_bytes([bytes[7], bytes[8], bytes[9], bytes[10]]);
    let record_count = u32::from_le_bytes([bytes[11], bytes[12], bytes[13], bytes[14]]);
    let record_size_hint = if magic == "CRY" {
        if record_count > 0 {
            (bytes.len().saturating_sub(15)) / (record_count as usize)
        } else {
            3007
        }
    } else if subtype == 6 {
        1580
    } else {
        1394
    };

    Ok(FxHeaderInfo {
        magic,
        version,
        subtype,
        record_count,
        record_size_hint,
    })
}

pub fn inspect_path_dat(bytes: &[u8]) -> EgResult<PathDatInfo> {
    if bytes.len() < 136 {
        return Err(EgError::Parse {
            format: "AION_PATHDAT".into(),
            message: "Arquivo *-path.dat menor que 136 bytes".into(),
        });
    }
    let block1_len = i32::from_le_bytes([bytes[128], bytes[129], bytes[130], bytes[131]]);
    let b2_off = 132usize.saturating_add(block1_len.max(0) as usize);
    let block2_len = if b2_off + 4 <= bytes.len() {
        i32::from_le_bytes([
            bytes[b2_off],
            bytes[b2_off + 1],
            bytes[b2_off + 2],
            bytes[b2_off + 3],
        ])
    } else {
        0
    };
    Ok(PathDatInfo {
        header_bytes: 128,
        block1_len,
        block2_len,
        file_size: bytes.len(),
    })
}

/// Parses PE32 / PE32+ headers offline, computes per-section Shannon entropy, and flags
/// obfuscated/packed images (e.g., Themida/WinLicense/NCSoft protector on Game.dll & Aion.bin).
pub fn inspect_pe_bytes(bytes: &[u8]) -> EgResult<PeInspection> {
    if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
        return Err(EgError::Parse {
            format: "PE".into(),
            message: "Assinatura DOS 'MZ' ausente".into(),
        });
    }
    let pe_off = u32::from_le_bytes([bytes[0x3C], bytes[0x3D], bytes[0x3E], bytes[0x3F]]) as usize;
    if pe_off + 24 > bytes.len() || &bytes[pe_off..pe_off + 4] != b"PE\0\0" {
        return Err(EgError::Parse {
            format: "PE".into(),
            message: "Assinatura 'PE\\0\\0' inválida".into(),
        });
    }

    let coff = &bytes[pe_off + 4..pe_off + 24];
    let machine = u16::from_le_bytes([coff[0], coff[1]]);
    let num_sections = u16::from_le_bytes([coff[2], coff[3]]) as usize;
    let timestamp = u32::from_le_bytes([coff[4], coff[5], coff[6], coff[7]]);
    let opt_size = u16::from_le_bytes([coff[16], coff[17]]) as usize;

    let opt_off = pe_off + 24;
    if opt_off + opt_size > bytes.len() || opt_size < 96 {
        return Err(EgError::Parse {
            format: "PE".into(),
            message: "Optional Header PE truncado".into(),
        });
    }
    let opt = &bytes[opt_off..opt_off + opt_size];
    let opt_magic = u16::from_le_bytes([opt[0], opt[1]]);
    let is_pe64 = opt_magic == 0x20B;
    let architecture = match machine {
        0x8664 => "x86_64".to_string(),
        0x014C => "x86".to_string(),
        0xAA64 => "arm64".to_string(),
        other => format!("machine_0x{other:04X}"),
    };

    let entry_point_rva = u32::from_le_bytes([opt[16], opt[17], opt[18], opt[19]]);
    let (image_base, dd_off) = if is_pe64 {
        let base = u64::from_le_bytes([
            opt[24], opt[25], opt[26], opt[27], opt[28], opt[29], opt[30], opt[31],
        ]);
        (base, 112usize)
    } else {
        let base = u32::from_le_bytes([opt[28], opt[29], opt[30], opt[31]]) as u64;
        (base, 96usize)
    };

    let read_dd = |idx: usize| -> u32 {
        let off = dd_off + idx * 8;
        if off + 4 <= opt.len() {
            u32::from_le_bytes([opt[off], opt[off + 1], opt[off + 2], opt[off + 3]])
        } else {
            0
        }
    };
    let read_dd_size = |idx: usize| -> u32 {
        let off = dd_off + idx * 8 + 4;
        if off + 4 <= opt.len() {
            u32::from_le_bytes([opt[off], opt[off + 1], opt[off + 2], opt[off + 3]])
        } else {
            0
        }
    };

    let export_dir_rva = read_dd(0);
    let import_dir_rva = read_dd(1);
    let import_dir_size = read_dd_size(1);
    let security_dir_rva = read_dd(4);
    let tls_dir_rva = read_dd(9);

    let sec_table_off = opt_off + opt_size;
    let mut sections = Vec::with_capacity(num_sections);
    let mut protection_reasons = Vec::new();
    let mut standard_text_found = false;

    for i in 0..num_sections {
        let off = sec_table_off + i * 40;
        if off + 40 > bytes.len() {
            break;
        }
        let s = &bytes[off..off + 40];
        let raw_name = &s[0..8];
        let name_end = raw_name.iter().position(|&b| b == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&raw_name[..name_end]).to_string();
        if name == ".text" {
            standard_text_found = true;
        }
        let virtual_size = u32::from_le_bytes([s[8], s[9], s[10], s[11]]);
        let virtual_address = u32::from_le_bytes([s[12], s[13], s[14], s[15]]);
        let raw_size = u32::from_le_bytes([s[16], s[17], s[18], s[19]]);
        let raw_offset = u32::from_le_bytes([s[20], s[21], s[22], s[23]]);

        let ent = if raw_size > 0 && (raw_offset as usize) < bytes.len() {
            let end = (raw_offset as usize)
                .saturating_add(raw_size as usize)
                .min(bytes.len());
            shannon_entropy(&bytes[raw_offset as usize..end])
        } else {
            0.0
        };

        if name.trim().is_empty()
            || (!name.starts_with('.')
                && !matches!(
                    name.as_str(),
                    "CODE" | "DATA" | "BSS" | "INIT" | "PAGE" | "TEXT" | "_TEXT" | "RDATA" | "_RDATA" | "CONST"
                ))
        {
            protection_reasons.push(format!(
                "Seção PE com nome anômalo/ofuscado: '{}' (entropia {:.2})",
                name, ent
            ));
        }
        if ent >= 7.25 && raw_size >= 65536 {
            protection_reasons.push(format!(
                "Seção '{}' possui entropia alta ({:.2}, {} bytes)",
                name, ent, raw_size
            ));
        }

        sections.push(PeSectionInfo {
            name,
            virtual_size,
            virtual_address,
            raw_size,
            raw_offset,
            entropy: ent,
        });
    }

    let file_entropy = shannon_entropy(bytes);
    if !standard_text_found && num_sections > 0 {
        protection_reasons.push("Seção padrão '.text' ausente (indício de packer/protetor)".into());
    }
    // Only treat a minimal IAT as a packer indicator when combined with missing `.text`,
    // obfuscated sections, or high entropy — CryEngine plugin DLLs like `ScriptDLL64.dll`
    // legitimately have small IATs because they receive engine APIs via `GetInterface()`.
    if import_dir_rva != 0
        && import_dir_size > 0
        && import_dir_size <= 160
        && bytes.len() > 500_000
        && (!standard_text_found || !protection_reasons.is_empty() || file_entropy >= 7.0)
    {
        protection_reasons.push(format!(
            "Tabela de imports extremamente reduzida ({import_dir_size} bytes) para binário de {} bytes (IAT possivelmente protegida)",
            bytes.len()
        ));
    }

    let packed_or_protected = !protection_reasons.is_empty();

    Ok(PeInspection {
        is_pe64,
        architecture,
        machine,
        timestamp,
        entry_point_rva,
        image_base,
        export_dir_rva,
        import_dir_rva,
        security_dir_rva,
        tls_dir_rva,
        file_entropy,
        sections,
        packed_or_protected,
        protection_reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_bounds_are_valid() {
        assert_eq!(shannon_entropy(&[0u8; 256]), 0.0);
        let uniform: Vec<u8> = (0..=255u8).collect();
        assert!((shannon_entropy(&uniform) - 8.0).abs() < 0.001);
    }

    #[test]
    fn fx_header_parser_recognizes_cry_and_fxc() {
        let mut raw = b"FXC".to_vec();
        raw.extend_from_slice(&2u32.to_le_bytes());
        raw.extend_from_slice(&6u32.to_le_bytes());
        raw.extend_from_slice(&42u32.to_le_bytes());
        let info = inspect_fx_header(&raw).unwrap();
        assert_eq!(info.magic, "FXC");
        assert_eq!(info.record_count, 42);
        assert_eq!(info.record_size_hint, 1580);
    }
}
