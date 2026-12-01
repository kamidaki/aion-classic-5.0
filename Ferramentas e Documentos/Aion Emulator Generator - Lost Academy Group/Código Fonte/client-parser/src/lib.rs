pub mod analyzer;
pub mod binary_formats;
pub mod bxml;
pub mod pak;
pub mod pcap;
pub mod registry;
pub mod xml_text;

pub use analyzer::{
    ClientAnalysisReport, ClientAnalyzer, ClientBinaryInfo, ClientDomainCounts, ClientEntitySummary,
    ClientFileEntry, ClientLocaleSummary,
};
pub use binary_formats::{
    FxHeaderInfo, PathDatInfo, PeInspection, PeSectionInfo, inspect_fx_header, inspect_path_dat,
    inspect_pe_bytes, shannon_entropy,
};
pub use bxml::{BxmlNode, decode_bxml, decode_bxml_to_xml_string, is_bxml};
pub use pak::{PakArchive, PakEntryInfo, PakKind};
pub use pcap::{PcapOpcodeStat, PcapReport, parse_aion_pcapng};
pub use registry::{ArtifactKind, ClientFormatParser, ParsedArtifact, ParserRegistry};
pub use xml_text::{
    ClientStringEntry, ClientStringTable, ClientXmlRecord, QuestDialogHints, QuestMonsterCsvRow,
    decode_quest_html_bytes, decode_xml_bytes_to_utf8, extract_quest_dialog_hints,
    extract_xml_records, parse_quest_monster_csv, parse_string_table_xml, validate_xml_well_formed,
};
