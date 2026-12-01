pub mod engine;
pub mod evidence_index;
pub mod manager;
pub mod pe_scanner;
pub mod rtti_indexer;
pub mod script_template;

pub use engine::{
    CallGraphEdge, DecompiledFunctionSnippet, ExtractedFunction, ExtractedOpcodeCandidate,
    ExtractedString, ExtractedStruct, ExtractedStructField, ExtractedSymbol, ExtractedXref,
    GhidraRunOptions, NativePacketFlow, ReverseEngineeringEngine, ReverseEngineeringReport,
};
pub use evidence_index::{ReverseEngineeringEvidenceIndex, ReverseEngineeringIndexReport};
pub use manager::{GhidraHealthStatus, GhidraManager};
pub use pe_scanner::{NativePeScanResult, scan_pe_for_aion_protocol};
pub use rtti_indexer::{
    RttiIndexSummary, RttiInstanceClassEvidence, RttiQuestClassEvidence, index_pe64_msvc_rtti,
};
pub use script_template::EXTRACT_AION_METADATA_JAVA;
