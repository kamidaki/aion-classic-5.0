pub mod analyzer;
pub mod generator;

pub use analyzer::{
    OfficialOpcodeRow, PacketComparisonStatus, PacketEvidenceComparison, ProtocolAuditReport,
    ProtocolEngine, load_official_opcode_csv,
};
pub use generator::{
    GeneratedPacketBundle, PacketFieldSpec, PacketFieldType, PacketGenerationOutcome,
    PacketSpecInput, generate_cm_packet, generate_sm_packet,
};
