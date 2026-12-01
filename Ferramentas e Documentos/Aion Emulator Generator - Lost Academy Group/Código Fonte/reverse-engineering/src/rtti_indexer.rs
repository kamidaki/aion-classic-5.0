use eg_client_parser::{PeInspection, inspect_pe_bytes};
use eg_core::{EgError, EgResult};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RttiQuestClassEvidence {
    pub quest_id: u32,
    pub full_symbol: String,
    pub npc_or_role: String,
    pub is_area_trigger: bool,
    pub type_desc_rva: u32,
    pub vtable_va: Option<String>,
    pub unique_method_vas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RttiInstanceClassEvidence {
    pub instance_prefix: String,
    pub full_symbol: String,
    pub role_tag: String,
    pub type_desc_rva: u32,
    pub vtable_va: Option<String>,
    pub unique_method_vas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RttiIndexSummary {
    pub dll_name: String,
    pub image_base: u64,
    pub total_rtti_classes: usize,
    pub total_quest_classes: usize,
    pub distinct_quest_ids: usize,
    pub total_instance_classes: usize,
    pub distinct_instance_prefixes: usize,
    pub primary_vtables_resolved: usize,
    pub quest_evidence: BTreeMap<u32, Vec<RttiQuestClassEvidence>>,
    pub instance_evidence: BTreeMap<String, Vec<RttiInstanceClassEvidence>>,
}

struct SectionSpan {
    va_start: u32,
    va_end: u32,
    raw_start: usize,
    raw_size: usize,
    is_exec: bool,
}

impl SectionSpan {
    fn rva_to_off(&self, rva: u32) -> Option<usize> {
        if rva >= self.va_start && rva < self.va_end {
            let delta = (rva - self.va_start) as usize;
            if delta < self.raw_size {
                return Some(self.raw_start + delta);
            }
        }
        None
    }

    fn off_to_rva(&self, off: usize) -> Option<u32> {
        if off >= self.raw_start && off < self.raw_start + self.raw_size {
            return Some(self.va_start + (off - self.raw_start) as u32);
        }
        None
    }
}

/// Offline PE64 MSVC RTTI + primary VTable indexer.
/// Parses `TypeDescriptor` (`.?AV...@@`), locates primary `RTTICompleteObjectLocator` (`signature == 1`,
/// `offset == 0`) with 32-bit RVAs relative to `image_base`, resolves primary VTables, and deduplicates
/// inherited base-class virtual methods (`freq > 5`) so only quest/instance-specific overrides are attributed.
pub fn index_pe64_msvc_rtti(dll_path: &Path) -> EgResult<(PeInspection, RttiIndexSummary)> {
    let bytes = std::fs::read(dll_path).map_err(|e| EgError::io(dll_path, e))?;
    let pe = inspect_pe_bytes(&bytes)?;
    let dll_name = dll_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown.dll".into());

    if pe.packed_or_protected || !pe.is_pe64 {
        return Ok((
            pe.clone(),
            RttiIndexSummary {
                dll_name,
                image_base: pe.image_base,
                total_rtti_classes: 0,
                total_quest_classes: 0,
                distinct_quest_ids: 0,
                total_instance_classes: 0,
                distinct_instance_prefixes: 0,
                primary_vtables_resolved: 0,
                quest_evidence: BTreeMap::new(),
                instance_evidence: BTreeMap::new(),
            },
        ));
    }

    let sections = parse_section_spans(&bytes, &pe);
    let rva_to_off = |rva: u32| -> Option<usize> {
        sections.iter().find_map(|s| s.rva_to_off(rva))
    };
    let off_to_rva = |off: usize| -> Option<u32> {
        sections.iter().find_map(|s| s.off_to_rva(off))
    };
    let is_exec_va = |va: u64| -> bool {
        if va < pe.image_base {
            return false;
        }
        let rva = (va - pe.image_base) as u32;
        sections
            .iter()
            .any(|s| s.is_exec && rva >= s.va_start && rva < s.va_end)
    };

    // 1. Scan for MSVC TypeDescriptor strings `.?AV<name>@@\0`
    //    In MSVC x64 TypeDescriptor layout:
    //      +0x00: void* pVFTable (8 bytes)
    //      +0x08: void* spare (8 bytes)
    //      +0x10: char name[] (".?AV...@@\0")
    let mut td_rva_to_name: HashMap<u32, String> = HashMap::new();
    let needle = b".?AV";
    let mut pos = 0usize;
    while pos + 8 < bytes.len() {
        let Some(rel) = find_subslice(&bytes[pos..], needle) else {
            break;
        };
        let str_off = pos + rel;
        pos = str_off + 4;
        // Locate `@@\0` within 256 bytes
        let max_end = (str_off + 256).min(bytes.len());
        let mut end_off = None;
        for i in (str_off + 4)..max_end.saturating_sub(2) {
            if bytes[i] == b'@' && bytes[i + 1] == b'@' && bytes[i + 2] == 0 {
                end_off = Some(i);
                break;
            }
            if bytes[i] < 0x20 || bytes[i] > 0x7E {
                break;
            }
        }
        let Some(end) = end_off else {
            continue;
        };
        if str_off < 16 {
            continue;
        }
        let td_off = str_off - 16;
        let Some(td_rva) = off_to_rva(td_off) else {
            continue;
        };
        let raw_name = String::from_utf8_lossy(&bytes[str_off + 4..end]).to_string();
        td_rva_to_name.insert(td_rva, raw_name);
    }

    // 2. Scan read-only data sections for primary RTTICompleteObjectLocator (x64):
    //      +0x00: u32 signature == 1
    //      +0x04: u32 offset == 0 (primary base / non-secondary multiple inheritance)
    //      +0x08: u32 cdOffset
    //      +0x0C: u32 pTypeDescriptor (RVA)
    //      +0x10: u32 pClassDescriptor (RVA)
    //      +0x14: u32 pSelf (RVA == COL's own RVA!)
    let mut col_va_to_td_rva: HashMap<u64, u32> = HashMap::new();
    for sec in &sections {
        if sec.is_exec || sec.raw_size < 24 {
            continue;
        }
        let start = sec.raw_start;
        let end = (sec.raw_start + sec.raw_size).min(bytes.len()).saturating_sub(24);
        let mut off = start;
        while off <= end {
            let sig = u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
            if sig == 1 {
                let offset = u32::from_le_bytes([
                    bytes[off + 4],
                    bytes[off + 5],
                    bytes[off + 6],
                    bytes[off + 7],
                ]);
                let td_rva = u32::from_le_bytes([
                    bytes[off + 12],
                    bytes[off + 13],
                    bytes[off + 14],
                    bytes[off + 15],
                ]);
                let p_self = u32::from_le_bytes([
                    bytes[off + 20],
                    bytes[off + 21],
                    bytes[off + 22],
                    bytes[off + 23],
                ]);
                if offset == 0 && td_rva_to_name.contains_key(&td_rva) {
                    if let Some(col_rva) = sec.off_to_rva(off) {
                        if p_self == col_rva {
                            let col_va = pe.image_base.wrapping_add(col_rva as u64);
                            col_va_to_td_rva.insert(col_va, td_rva);
                        }
                    }
                }
            }
            off += 4;
        }
    }

    // 3. Locate primary VTables: `[col_va][fn0][fn1]...` inside non-exec data sections.
    let mut td_rva_to_vtable: HashMap<u32, (u64, Vec<u64>)> = HashMap::new();
    let mut method_freq: HashMap<u64, usize> = HashMap::new();
    if !col_va_to_td_rva.is_empty() {
        for sec in &sections {
            if sec.is_exec || sec.raw_size < 16 {
                continue;
            }
            let start = sec.raw_start;
            let end = (sec.raw_start + sec.raw_size).min(bytes.len()).saturating_sub(16);
            let mut off = start;
            while off <= end {
                let ptr = u64::from_le_bytes([
                    bytes[off],
                    bytes[off + 1],
                    bytes[off + 2],
                    bytes[off + 3],
                    bytes[off + 4],
                    bytes[off + 5],
                    bytes[off + 6],
                    bytes[off + 7],
                ]);
                if let Some(&td_rva) = col_va_to_td_rva.get(&ptr) {
                    let vtable_off = off + 8;
                    if let Some(vt_rva) = sec.off_to_rva(vtable_off) {
                        let vt_va = pe.image_base.wrapping_add(vt_rva as u64);
                        let mut methods = Vec::new();
                        let mut slot = vtable_off;
                        while slot + 8 <= sec.raw_start + sec.raw_size && methods.len() < 48 {
                            let fn_va = u64::from_le_bytes([
                                bytes[slot],
                                bytes[slot + 1],
                                bytes[slot + 2],
                                bytes[slot + 3],
                                bytes[slot + 4],
                                bytes[slot + 5],
                                bytes[slot + 6],
                                bytes[slot + 7],
                            ]);
                            if !is_exec_va(fn_va) {
                                break;
                            }
                            methods.push(fn_va);
                            *method_freq.entry(fn_va).or_insert(0) += 1;
                            slot += 8;
                        }
                        if !methods.is_empty() {
                            td_rva_to_vtable.entry(td_rva).or_insert((vt_va, methods));
                        }
                    }
                }
                off += 8;
            }
        }
    }

    let _ = &rva_to_off; // keep helper clean

    // 4. Classify Quest & Instance classes and attach deduplicated override method VAs (`freq <= 5`)
    let mut quest_evidence: BTreeMap<u32, Vec<RttiQuestClassEvidence>> = BTreeMap::new();
    let mut instance_evidence: BTreeMap<String, Vec<RttiInstanceClassEvidence>> = BTreeMap::new();
    let mut total_quest_classes = 0usize;
    let mut total_instance_classes = 0usize;

    for (&td_rva, full_symbol) in &td_rva_to_name {
        let (vtable_va, unique_method_vas) = match td_rva_to_vtable.get(&td_rva) {
            Some((vt, methods)) => {
                let unique: Vec<String> = methods
                    .iter()
                    .copied()
                    .filter(|m| method_freq.get(m).copied().unwrap_or(0) <= 5)
                    .take(12)
                    .map(|va| format!("0x{va:016x}"))
                    .collect();
                (Some(format!("0x{vt:016x}")), unique)
            }
            None => (None, Vec::new()),
        };

        // Match QUEST_ID_<num>
        if let Some(qid) = extract_quest_id_from_symbol(full_symbol) {
            let head = full_symbol.split('@').next().unwrap_or(full_symbol);
            let is_area = head.eq_ignore_ascii_case("CQ_area_")
                || full_symbol.contains("QNS_area_")
                || head.to_ascii_lowercase().contains("area");
            let npc_or_role = head
                .strip_prefix("CQ")
                .or_else(|| head.strip_prefix('C'))
                .unwrap_or(head)
                .trim_matches('_')
                .to_string();
            quest_evidence.entry(qid).or_default().push(RttiQuestClassEvidence {
                quest_id: qid,
                full_symbol: full_symbol.clone(),
                npc_or_role,
                is_area_trigger: is_area,
                type_desc_rva: td_rva,
                vtable_va: vtable_va.clone(),
                unique_method_vas: unique_method_vas.clone(),
            });
            total_quest_classes += 1;
            continue;
        }

        // Match Instance controllers/triggers/doors/chests/bosses (`CID*`, `CAI_ID*`, `CBID*`)
        if let Some((prefix, role_tag)) = extract_instance_prefix_and_role(full_symbol) {
            instance_evidence
                .entry(prefix.clone())
                .or_default()
                .push(RttiInstanceClassEvidence {
                    instance_prefix: prefix,
                    full_symbol: full_symbol.clone(),
                    role_tag,
                    type_desc_rva: td_rva,
                    vtable_va,
                    unique_method_vas,
                });
            total_instance_classes += 1;
        }
    }

    for list in quest_evidence.values_mut() {
        list.sort_by(|a, b| a.full_symbol.cmp(&b.full_symbol));
    }
    for list in instance_evidence.values_mut() {
        list.sort_by(|a, b| a.full_symbol.cmp(&b.full_symbol));
    }

    Ok((
        pe.clone(),
        RttiIndexSummary {
            dll_name,
            image_base: pe.image_base,
            total_rtti_classes: td_rva_to_name.len(),
            total_quest_classes,
            distinct_quest_ids: quest_evidence.len(),
            total_instance_classes,
            distinct_instance_prefixes: instance_evidence.len(),
            primary_vtables_resolved: td_rva_to_vtable.len(),
            quest_evidence,
            instance_evidence,
        },
    ))
}

fn parse_section_spans(bytes: &[u8], pe: &PeInspection) -> Vec<SectionSpan> {
    let mut out = Vec::with_capacity(pe.sections.len());
    let pe_off = if bytes.len() >= 0x40 {
        u32::from_le_bytes([bytes[0x3C], bytes[0x3D], bytes[0x3E], bytes[0x3F]]) as usize
    } else {
        return out;
    };
    if pe_off + 24 > bytes.len() {
        return out;
    }
    let opt_size = u16::from_le_bytes([bytes[pe_off + 20], bytes[pe_off + 21]]) as usize;
    let sec_table_off = pe_off + 24 + opt_size;
    for (idx, s) in pe.sections.iter().enumerate() {
        let off = sec_table_off + idx * 40;
        let chars = if off + 40 <= bytes.len() {
            u32::from_le_bytes([
                bytes[off + 36],
                bytes[off + 37],
                bytes[off + 38],
                bytes[off + 39],
            ])
        } else {
            0
        };
        let is_exec = (chars & 0x2000_0000) != 0 || s.name == ".text";
        let span_size = s.virtual_size.max(s.raw_size);
        out.push(SectionSpan {
            va_start: s.virtual_address,
            va_end: s.virtual_address.saturating_add(span_size),
            raw_start: s.raw_offset as usize,
            raw_size: s.raw_size as usize,
            is_exec,
        });
    }
    out
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn extract_quest_id_from_symbol(sym: &str) -> Option<u32> {
    let idx = sym.find("QUEST_ID_")?;
    let tail = &sym[idx + 9..];
    let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}

fn extract_instance_prefix_and_role(sym: &str) -> Option<(String, String)> {
    let head = sym.split('@').next().unwrap_or(sym);
    let stripped = if let Some(r) = head.strip_prefix("CAI_") {
        r
    } else if let Some(r) = head.strip_prefix("CB") {
        r
    } else if let Some(r) = head.strip_prefix('C') {
        r
    } else {
        return None;
    };
    if !stripped.starts_with("ID") || stripped.len() < 5 {
        return None;
    }
    let prefix = stripped.split('_').next()?.to_string();
    if prefix.len() < 4 || !prefix[2..].chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let lower = stripped.to_ascii_lowercase();
    let role = if lower.contains("boss") || lower.contains("tahabata") || lower.contains("dragon") {
        "BOSS"
    } else if lower.contains("door") || lower.contains("gate") || lower.contains("lever") {
        "DOOR_MECHANISM"
    } else if lower.contains("chest") || lower.contains("treasure") || lower.contains("box") || lower.contains("reward") {
        "TREASURE_REWARD"
    } else if lower.contains("timer") || lower.contains("sensoryarea") {
        "TIMER_TRIGGER"
    } else if lower.contains("teleport") || lower.contains("portal") || lower.contains("entrance") || lower.contains("exit") {
        "PORTAL_ENTRANCE"
    } else if lower.contains("artifact") || lower.contains("cannon") || lower.contains("surkana") {
        "INTERACTIVE_OBJECT"
    } else {
        "INSTANCE_NPC_SCRIPT"
    };
    Some((prefix, role.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quest_ids_and_instance_roles_from_msvc_rtti() {
        assert_eq!(
            extract_quest_id_from_symbol("CQAnteros@QNS_Anteros@QNSQUEST_ID_10242"),
            Some(10242)
        );
        assert_eq!(
            extract_quest_id_from_symbol("CQ_area_@QNS_area_@QNSQUEST_ID_41818"),
            Some(41818)
        );
        let (pref, role) =
            extract_instance_prefix_and_role("CAI_IDShip_1F_BossRoom_Door").unwrap();
        assert_eq!(pref, "IDShip");
        assert_eq!(role, "BOSS");
        let (pref2, role2) =
            extract_instance_prefix_and_role("CIDAB1_1221_TreasureBox_A").unwrap();
        assert_eq!(pref2, "IDAB1");
        assert_eq!(role2, "TREASURE_REWARD");
    }
}
