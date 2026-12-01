use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DEFAULT_CLIENT_PATH: &str = r"D:\GameForge\aionclassic";
pub const DEFAULT_EMULATOR_PATH: &str =
    r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\game-server-gameforge";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-3.8-flash";
pub const DEFAULT_GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
            Self::Informational => "INFORMATIONAL",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConfidenceLevel {
    Observed,
    High,
    Medium,
    Low,
    Inferred,
}

impl ConfidenceLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Observed => "OBSERVED",
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
            Self::Inferred => "INFERRED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiffDecision {
    Pending,
    Fix,
    Ignore,
    IntentionalCustom,
    InvestigateLater,
}

impl DiffDecision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Fix => "FIX",
            Self::Ignore => "IGNORE",
            Self::IntentionalCustom => "INTENTIONAL_CUSTOM",
            Self::InvestigateLater => "INVESTIGATE_LATER",
        }
    }
}

/// Epistemic certainty classification for every diagnostic (Section 3).
/// Enforces the core rule: absence of evidence is NEVER treated as evidence of absence.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum DiagnosticCertainty {
    /// Contradiction proved by observed runtime/PCAP/binary/AST evidence against active code.
    ConfirmedIncompatible,
    /// Strong structural heuristic or terrain/single-source anomaly needing operator check.
    Probable,
    /// Missing proof (e.g. hypothesis CSV row with 0 captures, packed binary, helper-delegated packet).
    #[default]
    UnknownInsufficientEvidence,
    /// Symbol absent from analyzed sources without proof the target client requires it.
    NotFoundInSource,
}

impl DiagnosticCertainty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ConfirmedIncompatible => "CONFIRMED",
            Self::Probable => "PROBABLE",
            Self::UnknownInsufficientEvidence => "INCONCLUSIVE",
            Self::NotFoundInSource => "NOT_FOUND",
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::ConfirmedIncompatible => "CONFIRMADO",
            Self::Probable => "PROVÁVEL",
            Self::UnknownInsufficientEvidence => "INCONCLUSIVO • SEM EVIDÊNCIA",
            Self::NotFoundInSource => "NÃO ENCONTRADO",
        }
    }
}

/// Ordered stages of the automatic progressive startup pipeline (Section 2).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PipelineStageId {
    ClientDiscovery,
    ClientStructureAndData,
    EmulatorDiscoveryAndAst,
    BinaryVerificationAndGhidra,
    ProtocolAndFlowReconstruction,
    StaticDataAndSpawnComparison,
    AutonomousGeminiReview,
    DiffConsolidation,
}

impl PipelineStageId {
    pub const ALL: [PipelineStageId; 8] = [
        Self::ClientDiscovery,
        Self::ClientStructureAndData,
        Self::EmulatorDiscoveryAndAst,
        Self::BinaryVerificationAndGhidra,
        Self::ProtocolAndFlowReconstruction,
        Self::StaticDataAndSpawnComparison,
        Self::AutonomousGeminiReview,
        Self::DiffConsolidation,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Self::ClientDiscovery => "stage_1_client_discovery",
            Self::ClientStructureAndData => "stage_2_client_structure",
            Self::EmulatorDiscoveryAndAst => "stage_3_emulator_ast",
            Self::BinaryVerificationAndGhidra => "stage_4_ghidra_binaries",
            Self::ProtocolAndFlowReconstruction => "stage_5_protocol_flows",
            Self::StaticDataAndSpawnComparison => "stage_6_static_data_spawns",
            Self::AutonomousGeminiReview => "stage_7_gemini_agent",
            Self::DiffConsolidation => "stage_8_diff_consolidation",
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::ClientDiscovery => "Identificação do Cliente",
            Self::ClientStructureAndData => "Estruturas e PAKs do Cliente",
            Self::EmulatorDiscoveryAndAst => "Auditoria AST Java 25 do Emulador",
            Self::BinaryVerificationAndGhidra => "Binários & Engenharia Reversa (Ghidra)",
            Self::ProtocolAndFlowReconstruction => "Reconstrução de Fluxos de Pacotes",
            Self::StaticDataAndSpawnComparison => "Static Data & Altura de Spawns",
            Self::AutonomousGeminiReview => "Agente Gemini AI (Segundo Plano)",
            Self::DiffConsolidation => "Consolidação de DIFFs & Recomendações",
        }
    }

    /// Explicit 8-to-6 mapping to the visual Nano Banana horizontal pipeline stepper pills.
    pub fn ui_group(&self) -> UiStageGroup {
        match self {
            Self::ClientDiscovery | Self::ClientStructureAndData => UiStageGroup::Client,
            Self::EmulatorDiscoveryAndAst => UiStageGroup::Emulator,
            Self::BinaryVerificationAndGhidra => UiStageGroup::Ghidra,
            Self::ProtocolAndFlowReconstruction | Self::StaticDataAndSpawnComparison => {
                UiStageGroup::PacketFlows
            }
            Self::AutonomousGeminiReview => UiStageGroup::GeminiAi,
            Self::DiffConsolidation => UiStageGroup::DiffsReady,
        }
    }
}

/// 6 high-level UI stepper groups matching the Nano Banana visual reference.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UiStageGroup {
    Client,
    Emulator,
    Ghidra,
    PacketFlows,
    GeminiAi,
    DiffsReady,
}

impl UiStageGroup {
    pub const ALL: [UiStageGroup; 6] = [
        Self::Client,
        Self::Emulator,
        Self::Ghidra,
        Self::PacketFlows,
        Self::GeminiAi,
        Self::DiffsReady,
    ];

    pub fn pill_title(&self) -> &'static str {
        match self {
            Self::Client => "1. Cliente",
            Self::Emulator => "2. Emulador",
            Self::Ghidra => "3. Ghidra",
            Self::PacketFlows => "4. Fluxo Pacotes",
            Self::GeminiAi => "5. Gemini AI",
            Self::DiffsReady => "6. DIFFs Prontos",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum StageStatus {
    #[default]
    Pending,
    Running,
    Completed,
    CachedReused,
    Degraded,
    Skipped,
    Paused,
    Failed,
}

impl StageStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Running => "RUNNING",
            Self::Completed => "COMPLETED",
            Self::CachedReused => "CACHED",
            Self::Degraded => "DEGRADED",
            Self::Skipped => "SKIPPED",
            Self::Paused => "PAUSED",
            Self::Failed => "FAILED",
        }
    }

    pub fn is_done(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CachedReused | Self::Degraded | Self::Skipped
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStageState {
    pub stage: PipelineStageId,
    pub status: StageStatus,
    pub processed: usize,
    pub total: usize,
    pub current_item: String,
    pub summary: String,
    pub fingerprint: String,
    pub duration_ms: u64,
    pub degradation_reason: Option<String>,
    pub updated_at: DateTime<Utc>,
}

impl PipelineStageState {
    pub fn pending(stage: PipelineStageId) -> Self {
        Self {
            stage,
            status: StageStatus::Pending,
            processed: 0,
            total: 0,
            current_item: String::new(),
            summary: "Aguardando etapas anteriores".to_string(),
            fingerprint: String::new(),
            duration_ms: 0,
            degradation_reason: None,
            updated_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineCheckpoint {
    pub stage_key: String,
    pub status: StageStatus,
    pub fingerprint: String,
    pub summary: String,
    pub payload_json: String,
    pub duration_ms: u64,
    pub updated_at: DateTime<Utc>,
}

/// Autonomous background Gemini trigger categories (Section 6).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AiTriggerKind {
    NewGhidraPacketDiscovered,
    PacketStructureReconstructed,
    MissingJavaImplementation,
    ConfirmedClientEmulatorDivergence,
    IncompleteClassOrStub,
    UnreconstructedPacketFlow,
    VersionAdaptationNeeded,
}

impl AiTriggerKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NewGhidraPacketDiscovered => "GHIDRA_NEW_PACKET",
            Self::PacketStructureReconstructed => "PACKET_STRUCTURE_RECONSTRUCTED",
            Self::MissingJavaImplementation => "MISSING_JAVA_IMPL",
            Self::ConfirmedClientEmulatorDivergence => "CONFIRMED_DIVERGENCE",
            Self::IncompleteClassOrStub => "INCOMPLETE_CLASS_STUB",
            Self::UnreconstructedPacketFlow => "UNRECONSTRUCTED_FLOW",
            Self::VersionAdaptationNeeded => "VERSION_ADAPTATION",
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::NewGhidraPacketDiscovered => "Novo pacote identificado no Ghidra",
            Self::PacketStructureReconstructed => "Estrutura de pacote reconstruída",
            Self::MissingJavaImplementation => "Implementação Java equivalente ausente",
            Self::ConfirmedClientEmulatorDivergence => "Divergência confirmada Cliente ↔ Emulador",
            Self::IncompleteClassOrStub => "Classe Java incompleta ou provisória",
            Self::UnreconstructedPacketFlow => "Fluxo de processamento parcial",
            Self::VersionAdaptationNeeded => "Adaptação para versão do Cliente",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiTriggerCandidate {
    pub trigger_id: String,
    pub kind: AiTriggerKind,
    pub priority: u8,
    pub title: String,
    pub target_relative_path: String,
    pub symbol: String,
    pub evidence_bundle: String,
    pub existing_code_snippet: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum StagedProposalStatus {
    #[default]
    ValidatedReady,
    ValidationWarnings,
    ValidationFailed,
    ApprovedApplied,
    Rejected,
    Stale,
}

impl StagedProposalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ValidatedReady => "VALIDATED_READY",
            Self::ValidationWarnings => "VALIDATION_WARNINGS",
            Self::ValidationFailed => "VALIDATION_FAILED",
            Self::ApprovedApplied => "APPROVED_APPLIED",
            Self::Rejected => "REJECTED",
            Self::Stale => "STALE",
        }
    }
}

/// Reviewable AI engineering proposal persisted in isolated staging (`runtime/ai_staging/`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StagedAiProposal {
    pub proposal_id: String,
    pub prompt_hash: String,
    pub trigger_kind: AiTriggerKind,
    pub title: String,
    pub layman_explanation: String,
    pub technical_rationale: String,
    pub target_relative_path: String,
    pub staging_file_path: String,
    pub proposed_code: Option<String>,
    pub raw_ai_response: String,
    pub model: String,
    pub status: StagedProposalStatus,
    pub validation_issues: Vec<String>,
    pub estimated_cost_usd: f64,
    pub cache_hit: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub source: String,
    pub location: String,
    pub summary: String,
    pub confidence: ConfidenceLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientProfile {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub detected_version: String,
    pub country_code: Option<u32>,
    pub region_tag: String,
    pub architecture: String,
    pub locales: Vec<String>,
    pub primary_binaries: Vec<String>,
    pub unpacked_binary_override: Option<String>,
    pub official_opcodes_dir: Option<String>,
    pub notes: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ClientProfile {
    pub fn default_gameforge_50(root_path: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: "client-default-gf50".to_string(),
            name: "GameForge Aion Classic 5.0 (Padrão)".to_string(),
            root_path: root_path.into(),
            detected_version: "Aion Classic 5.0 (EU)".to_string(),
            country_code: Some(2),
            region_tag: "europe".to_string(),
            architecture: "x86_64".to_string(),
            locales: vec!["ENG".to_string(), "DEU".to_string(), "FRA".to_string()],
            primary_binaries: vec![r"bin64\Game.dll".to_string(), r"bin64\Aion.bin".to_string()],
            unpacked_binary_override: None,
            official_opcodes_dir: Some(
                r"D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Opcodes Oficiais - Classic 5.0"
                    .to_string(),
            ),
            notes: "Perfil inicial configurável — alterável para qualquer versão ou diretório."
                .to_string(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorProfile {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub language: String,
    pub target_runtime: String,
    pub build_system: String,
    pub architecture_template: String,
    pub static_data_rel: String,
    pub handlers_rel: String,
    pub source_rel: String,
    pub notes: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl EmulatorProfile {
    pub fn default_gameforge_gs(root_path: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: "emulator-default-gf50".to_string(),
            name: "Game Server GameForge (Java 25)".to_string(),
            root_path: root_path.into(),
            language: "Java".to_string(),
            target_runtime: "Java 25".to_string(),
            build_system: "Maven".to_string(),
            architecture_template: "aion-classic-java25-modular".to_string(),
            static_data_rel: r"data\static_data".to_string(),
            handlers_rel: r"data\handlers".to_string(),
            source_rel: "src".to_string(),
            notes: "Perfil inicial apontando para game-server-gameforge (somente leitura por padrão)."
                .to_string(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameVersionProfile {
    pub id: String,
    pub display_name: String,
    pub version_code: String,
    pub protocol_version: u32,
    pub static_server_packet_code: u8,
    pub client_opcode_xor: u16,
    pub server_opcode_xor: u16,
    pub opcode_offset: u16,
    pub key_xor_mask: u32,
    pub key_add_offset: u32,
    pub country_code_default: u32,
    pub max_packet_size: usize,
    pub regional_override_folder: String,
    pub class_count: usize,
}

impl GameVersionProfile {
    pub fn aion_classic_50_eu() -> Self {
        Self {
            id: "aion-classic-5.0-eu".to_string(),
            display_name: "Aion Classic 5.0 (EU / GameForge)".to_string(),
            version_code: "5.0.0".to_string(),
            protocol_version: 500,
            static_server_packet_code: 0x65,
            client_opcode_xor: 0x36,
            server_opcode_xor: 0xD4,
            opcode_offset: 0xC4,
            key_xor_mask: 0xCD92E451,
            key_add_offset: 0x3FF2CC87,
            country_code_default: 2,
            max_packet_size: 8192,
            regional_override_folder: "europe".to_string(),
            class_count: 25,
        }
    }

    pub fn decode_client_opcode(&self, wire_op: u16) -> u16 {
        (wire_op ^ self.client_opcode_xor).wrapping_sub(self.opcode_offset)
    }

    pub fn encode_client_opcode(&self, logical_op: u16) -> u16 {
        logical_op.wrapping_add(self.opcode_offset) ^ self.client_opcode_xor
    }

    pub fn encode_server_opcode(&self, logical_op: u16) -> u16 {
        logical_op.wrapping_add(self.opcode_offset) ^ self.server_opcode_xor
    }

    pub fn decode_server_opcode(&self, wire_op: u16) -> u16 {
        (wire_op ^ self.server_opcode_xor).wrapping_sub(self.opcode_offset)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityProfile {
    pub id: String,
    pub name: String,
    pub client_profile_id: String,
    pub emulator_profile_id: String,
    pub game_version_profile_id: String,
    pub read_only_mode: bool,
    pub simulation_mode: bool,
    pub preserve_intentional_customizations: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl CompatibilityProfile {
    pub fn default_profile() -> Self {
        let now = Utc::now();
        Self {
            id: "compat-default-gf50".to_string(),
            name: "Classic 5.0 EU ↔ game-server-gameforge".to_string(),
            client_profile_id: "client-default-gf50".to_string(),
            emulator_profile_id: "emulator-default-gf50".to_string(),
            game_version_profile_id: "aion-classic-5.0-eu".to_string(),
            read_only_mode: true,
            simulation_mode: true,
            preserve_intentional_customizations: true,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSession {
    pub id: String,
    pub kind: String,
    pub client_profile_id: String,
    pub emulator_profile_id: String,
    pub client_version: String,
    pub emulator_version: String,
    pub tools_used: Vec<String>,
    pub status: String,
    pub files_analyzed: usize,
    pub divergences_found: usize,
    pub missing_files: usize,
    pub corrections_available: usize,
    pub components_generated: usize,
    pub summary_json: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl AnalysisSession {
    pub fn new(
        kind: impl Into<String>,
        client_profile_id: impl Into<String>,
        emulator_profile_id: impl Into<String>,
        client_version: impl Into<String>,
        emulator_version: impl Into<String>,
        tools_used: Vec<String>,
    ) -> Self {
        Self {
            id: format!("sess-{}", Uuid::new_v4().simple()),
            kind: kind.into(),
            client_profile_id: client_profile_id.into(),
            emulator_profile_id: emulator_profile_id.into(),
            client_version: client_version.into(),
            emulator_version: emulator_version.into(),
            tools_used,
            status: "RUNNING".to_string(),
            files_analyzed: 0,
            divergences_found: 0,
            missing_files: 0,
            corrections_available: 0,
            components_generated: 0,
            summary_json: "{}".to_string(),
            started_at: Utc::now(),
            finished_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReverseEngineeringSession {
    pub id: String,
    pub client_profile_id: String,
    pub binary_path: String,
    pub binary_sha256: String,
    pub binary_size: u64,
    pub architecture: String,
    pub ghidra_version: String,
    pub packed_detected: bool,
    pub status: String,
    pub functions_count: usize,
    pub symbols_count: usize,
    pub strings_count: usize,
    pub opcodes_extracted: usize,
    pub cache_hit: bool,
    pub report_path: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspacePathsConfig {
    pub client_path: String,
    pub emulator_path: String,
    pub analysis_output_path: String,
    pub generator_output_path: String,
    pub external_tools_path: String,
}

fn default_true() -> bool {
    true
}

fn default_auto_ai_calls() -> u32 {
    6
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiSettings {
    pub model: String,
    pub api_base_url: String,
    pub timeout_seconds: u64,
    pub max_retries: u32,
    pub max_daily_cost_usd: f64,
    pub max_context_chars: usize,
    pub cache_enabled: bool,
    #[serde(default = "default_true")]
    pub autonomous_agent_enabled: bool,
    #[serde(default = "default_auto_ai_calls")]
    pub autonomous_max_daily_calls: u32,
}

impl Default for GeminiSettings {
    fn default() -> Self {
        Self {
            model: DEFAULT_GEMINI_MODEL.to_string(),
            api_base_url: DEFAULT_GEMINI_BASE_URL.to_string(),
            timeout_seconds: 60,
            max_retries: 2,
            max_daily_cost_usd: 5.0,
            max_context_chars: 24_000,
            cache_enabled: true,
            autonomous_agent_enabled: true,
            autonomous_max_daily_calls: 6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub paths: WorkspacePathsConfig,
    pub active_client_profile_id: String,
    pub active_emulator_profile_id: String,
    pub active_version_profile_id: String,
    pub active_compatibility_profile_id: String,
    pub max_worker_threads: usize,
    pub read_only_mode: bool,
    pub simulation_mode: bool,
    #[serde(default = "default_true")]
    pub auto_run_pipeline_on_startup: bool,
    #[serde(default = "default_true")]
    pub layman_mode_default: bool,
    pub gemini: GeminiSettings,
}

impl AppConfig {
    pub fn default_with_dirs(
        default_analysis_out: String,
        default_generator_out: String,
        default_tools_dir: String,
    ) -> Self {
        let client_path = crate::get_env_var("CLIENT_PATH")
            .unwrap_or_else(|| DEFAULT_CLIENT_PATH.to_string());
        let emulator_path = crate::get_env_var("EMULATOR_PATH")
            .unwrap_or_else(|| DEFAULT_EMULATOR_PATH.to_string());
        let analysis_output_path = crate::get_env_var("ANALYSIS_OUTPUT_PATH")
            .unwrap_or(default_analysis_out);
        let generator_output_path = crate::get_env_var("GENERATOR_OUTPUT_PATH")
            .unwrap_or(default_generator_out);
        let external_tools_path = crate::get_env_var("EXTERNAL_TOOLS_PATH")
            .unwrap_or(default_tools_dir);

        let env_threads = crate::get_env_var("EG_MAX_WORKER_THREADS")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        let auto_threads = std::thread::available_parallelism()
            .map(|n| (n.get() / 2).clamp(2, 8))
            .unwrap_or(4);

        let mut gemini = GeminiSettings::default();
        if let Some(m) = crate::get_env_var("GEMINI_MODEL") {
            gemini.model = m;
        }
        if let Some(u) = crate::get_env_var("GEMINI_API_BASE_URL") {
            gemini.api_base_url = u;
        }
        if let Some(t) = crate::get_env_var("GEMINI_TIMEOUT_SECONDS") {
            if let Ok(v) = t.parse::<u64>() {
                gemini.timeout_seconds = v.clamp(5, 300);
            }
        }
        if let Some(r) = crate::get_env_var("GEMINI_MAX_RETRIES") {
            if let Ok(v) = r.parse::<u32>() {
                gemini.max_retries = v.clamp(0, 6);
            }
        }
        if let Some(c) = crate::get_env_var("GEMINI_MAX_DAILY_COST_USD") {
            if let Ok(v) = c.parse::<f64>() {
                gemini.max_daily_cost_usd = v.max(0.0);
            }
        }

        Self {
            paths: WorkspacePathsConfig {
                client_path,
                emulator_path,
                analysis_output_path,
                generator_output_path,
                external_tools_path,
            },
            active_client_profile_id: "client-default-gf50".to_string(),
            active_emulator_profile_id: "emulator-default-gf50".to_string(),
            active_version_profile_id: "aion-classic-5.0-eu".to_string(),
            active_compatibility_profile_id: "compat-default-gf50".to_string(),
            max_worker_threads: if env_threads == 0 {
                auto_threads
            } else {
                env_threads.clamp(1, 32)
            },
            read_only_mode: true,
            simulation_mode: true,
            auto_run_pipeline_on_startup: true,
            layman_mode_default: true,
            gemini,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_50_opcode_roundtrip_matches_crypt_java() {
        let p = GameVersionProfile::aion_classic_50_eu();
        // Verified from Crypt.java and opcodes_game_client_5.0.csv:
        // CM_VERSION_CHECK: logical 0 -> wire 0x00F2
        assert_eq!(p.encode_client_opcode(0), 0x00F2);
        assert_eq!(p.decode_client_opcode(0x00F2), 0);
        // CM_ENTER_WORLD: logical 24 (0x18) -> wire 0x00EA
        assert_eq!(p.encode_client_opcode(24), 0x00EA);
        assert_eq!(p.decode_client_opcode(0x00EA), 24);
        // CM_TIME_CHECK: logical 18 (0x12) -> wire 0x00E0
        assert_eq!(p.encode_client_opcode(18), 0x00E0);
        assert_eq!(p.decode_client_opcode(0x00E0), 18);
        // SM_VERSION_CHECK: logical 0 -> wire 0x0010
        assert_eq!(p.encode_server_opcode(0), 0x0010);
        assert_eq!(p.decode_server_opcode(0x0010), 0);
        // SM_NPC_INFO: logical 14 (0x0E) -> wire 0x0006
        assert_eq!(p.encode_server_opcode(14), 0x0006);
        assert_eq!(p.decode_server_opcode(0x0006), 14);
    }
}
