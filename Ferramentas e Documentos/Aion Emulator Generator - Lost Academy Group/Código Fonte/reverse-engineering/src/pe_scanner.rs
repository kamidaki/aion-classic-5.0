use eg_client_parser::{PeInspection, inspect_pe_bytes};
use eg_core::{EgError, EgResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeOpcodeHit {
    pub name: String,
    pub direction: String,
    pub opcode: Option<u16>,
    pub string_file_offset: u64,
    pub code_rva: Option<u64>,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativePeScanResult {
    pub pe: PeInspection,
    pub s_packet_strings: usize,
    pub c_packet_strings: usize,
    pub opcode_hits: Vec<NativeOpcodeHit>,
}

/// Performs fast native PE64/PE32 inspection + C ABI string scan (`S_*` and `C_*`) +
/// x86-64 RIP-relative `LEA` opcode recovery (matching verified `gamedll_s_opcodes.py` logic).
pub fn scan_pe_for_aion_protocol(path: &Path) -> EgResult<NativePeScanResult> {
    let bytes = std::fs::read(path).map_err(|e| EgError::io(path, e))?;
    let pe = inspect_pe_bytes(&bytes)?;

    let s_hits = eg_native::scan_ascii_ident_prefix(&bytes, b"S_", 5, 52, 4096);
    let c_hits = eg_native::scan_ascii_ident_prefix(&bytes, b"C_", 5, 52, 4096);

    let mut rva_to_name: BTreeMap<u64, (String, String, u64)> = BTreeMap::new();
    for (off, name) in &s_hits {
        if let Some(rva) = file_offset_to_rva(&pe, *off) {
            rva_to_name.insert(rva, (name.clone(), "S->C".to_string(), *off));
        }
    }
    for (off, name) in &c_hits {
        if let Some(rva) = file_offset_to_rva(&pe, *off) {
            rva_to_name.insert(rva, (name.clone(), "C->S".to_string(), *off));
        }
    }

    let mut resolved: BTreeMap<String, NativeOpcodeHit> = BTreeMap::new();

    // Scan executable/code sections for x86-64 RIP-relative LEA targeting S_*/C_* string RVAs
    if pe.is_pe64 && !rva_to_name.is_empty() {
        for sec in &pe.sections {
            let start = sec.raw_offset as usize;
            let len = sec.raw_size as usize;
            if len < 16 || start + len > bytes.len() {
                continue;
            }
            let slice = &bytes[start..start + len];
            let mut i = 0usize;
            while i + 7 < slice.len() {
                let b0 = slice[i];
                if (b0 == 0x48 || b0 == 0x4C) && slice[i + 1] == 0x8D {
                    let modrm = slice[i + 2];
                    // RIP-relative addressing: mod=00, rm=101 -> (modrm & 0xC7) == 0x05
                    if (modrm & 0xC7) == 0x05 {
                        let rel = i32::from_le_bytes([
                            slice[i + 3],
                            slice[i + 4],
                            slice[i + 5],
                            slice[i + 6],
                        ]);
                        let rip_rva = (sec.virtual_address as i64) + (i as i64) + 7;
                        let target_rva = (rip_rva + rel as i64) as u64;
                        if let Some((name, dir, str_off)) = rva_to_name.get(&target_rva) {
                            let op = find_nearby_opcode_imm(&slice[i + 7..(i + 32).min(slice.len())]);
                            let code_rva = (sec.virtual_address as u64) + (i as u64);
                            resolved
                                .entry(name.clone())
                                .and_modify(|existing| {
                                    if existing.opcode.is_none() && op.is_some() {
                                        existing.opcode = op;
                                        existing.code_rva = Some(code_rva);
                                    }
                                })
                                .or_insert_with(|| NativeOpcodeHit {
                                    name: name.clone(),
                                    direction: dir.clone(),
                                    opcode: op,
                                    string_file_offset: *str_off,
                                    code_rva: Some(code_rva),
                                    evidence: format!(
                                        "RIP-relative LEA em RVA 0x{code_rva:X} → string '{name}' @ 0x{str_off:X}"
                                    ),
                                });
                        }
                    }
                }
                i += 1;
            }
        }
    }

    // Also retain string-only hits up to a reasonable display cap if no LEA matched (e.g. packed binaries)
    for (off, name) in s_hits.iter().take(200) {
        resolved.entry(name.clone()).or_insert_with(|| NativeOpcodeHit {
            name: name.clone(),
            direction: "S->C".to_string(),
            opcode: None,
            string_file_offset: *off,
            code_rva: None,
            evidence: format!("String ASCII localizada em offset 0x{off:X} (sem LEA resolvido)"),
        });
    }
    for (off, name) in c_hits.iter().take(200) {
        resolved.entry(name.clone()).or_insert_with(|| NativeOpcodeHit {
            name: name.clone(),
            direction: "C->S".to_string(),
            opcode: None,
            string_file_offset: *off,
            code_rva: None,
            evidence: format!("String ASCII localizada em offset 0x{off:X} (sem LEA resolvido)"),
        });
    }

    Ok(NativePeScanResult {
        pe,
        s_packet_strings: s_hits.len(),
        c_packet_strings: c_hits.len(),
        opcode_hits: resolved.into_values().collect(),
    })
}

fn file_offset_to_rva(pe: &PeInspection, file_off: u64) -> Option<u64> {
    for sec in &pe.sections {
        let start = sec.raw_offset as u64;
        let end = start + sec.raw_size as u64;
        if file_off >= start && file_off < end {
            return Some((sec.virtual_address as u64) + (file_off - start));
        }
    }
    None
}

fn find_nearby_opcode_imm(window: &[u8]) -> Option<u16> {
    let mut k = 0usize;
    while k + 6 <= window.len() {
        // C7 85 disp32 imm32 -> mov dword [rbp+disp32], imm32
        if window[k] == 0xC7 && window[k + 1] == 0x85 && k + 10 <= window.len() {
            let imm = u32::from_le_bytes([
                window[k + 6],
                window[k + 7],
                window[k + 8],
                window[k + 9],
            ]);
            if imm < 0x400 {
                return Some(imm as u16);
            }
        }
        // C7 44 24 disp8 imm32 -> mov dword [rsp+disp8], imm32
        if window[k] == 0xC7
            && window[k + 1] == 0x44
            && window[k + 2] == 0x24
            && k + 8 <= window.len()
        {
            let imm = u32::from_le_bytes([
                window[k + 4],
                window[k + 5],
                window[k + 6],
                window[k + 7],
            ]);
            if imm < 0x400 {
                return Some(imm as u16);
            }
        }
        k += 1;
    }
    None
}
