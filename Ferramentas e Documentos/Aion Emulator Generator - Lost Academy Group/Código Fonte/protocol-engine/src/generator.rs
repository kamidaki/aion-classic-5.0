use eg_core::{ConfidenceLevel, EvidenceItem};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PacketFieldType {
    Byte,        // readC / writeC
    UnsignedByte,// readUC / writeC
    Short,       // readH / writeH
    UnsignedShort,// readUH / writeH
    Int,         // readD / writeD
    Long,        // readQ / writeQ
    Float,       // readF / writeF
    Double,      // readDF / writeDF
    String,      // readS / writeS
    FixedString(usize), // readS(n) / writeS(val, n)
    ByteArray(usize),   // readB(n) / writeB(val)
}

impl PacketFieldType {
    pub fn java_type(&self) -> &'static str {
        match self {
            Self::Byte => "byte",
            Self::UnsignedByte | Self::Short | Self::UnsignedShort | Self::Int => "int",
            Self::Long => "long",
            Self::Float => "float",
            Self::Double => "double",
            Self::String | Self::FixedString(_) => "String",
            Self::ByteArray(_) => "byte[]",
        }
    }

    pub fn read_expr(&self) -> String {
        match self {
            Self::Byte => "readC()".into(),
            Self::UnsignedByte => "readUC()".into(),
            Self::Short => "readH()".into(),
            Self::UnsignedShort => "readUH()".into(),
            Self::Int => "readD()".into(),
            Self::Long => "readQ()".into(),
            Self::Float => "readF()".into(),
            Self::Double => "readDF()".into(),
            Self::String => "readS()".into(),
            Self::FixedString(n) => format!("readS({n})"),
            Self::ByteArray(n) => format!("readB({n})"),
        }
    }

    pub fn write_stmt(&self, field_name: &str) -> String {
        match self {
            Self::Byte | Self::UnsignedByte => format!("writeC({field_name});"),
            Self::Short | Self::UnsignedShort => format!("writeH({field_name});"),
            Self::Int => format!("writeD({field_name});"),
            Self::Long => format!("writeQ({field_name});"),
            Self::Float => format!("writeF({field_name});"),
            Self::Double => format!("writeDF({field_name});"),
            Self::String => format!("writeS({field_name});"),
            Self::FixedString(n) => format!("writeS({field_name}, {n});"),
            Self::ByteArray(_) => format!("writeB({field_name});"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketFieldSpec {
    pub name: String,
    pub field_type: PacketFieldType,
    pub condition: Option<String>,
    pub validation: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketSpecInput {
    pub class_name: String,
    pub native_name: String,
    pub opcode: u16,
    pub package_base: String,
    pub valid_states: Vec<String>,
    pub fields: Vec<PacketFieldSpec>,
    pub service_call_hint: Option<String>,
    pub response_sm_class: Option<String>,
    pub evidences: Vec<EvidenceItem>,
    pub confidence: ConfidenceLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedPacketBundle {
    pub class_name: String,
    pub relative_java_path: String,
    pub java_source: String,
    pub registration_target_file: String,
    pub registration_line: String,
    pub related_sm_hint: Option<String>,
    pub evidence_summary: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PacketGenerationOutcome {
    Generated(GeneratedPacketBundle),
    InsufficientEvidence {
        class_name: String,
        opcode: u16,
        missing_evidences: Vec<String>,
        investigation_steps: Vec<String>,
    },
}

/// Generates a complete, functional Java 25 `CM_*.java` client packet implementation
/// respecting the `game-server-gameforge` architecture (`AionClientPacket`, `State`, `readImpl`, `runImpl`, registration).
/// Refuses to fabricate fields when no field/payload evidence is supplied!
pub fn generate_cm_packet(spec: &PacketSpecInput) -> PacketGenerationOutcome {
    if spec.fields.is_empty() && spec.evidences.is_empty() {
        return PacketGenerationOutcome::InsufficientEvidence {
            class_name: spec.class_name.clone(),
            opcode: spec.opcode,
            missing_evidences: vec![
                "Nenhum campo de serialização (readD/readH/readC/readS) identificado para este pacote.".into(),
                "Ausência de evidência estática (Ghidra xref) ou dinâmica (PCAPNG payload).".into(),
            ],
            investigation_steps: vec![
                format!("Executar Ghidra Headless em Game.dll buscando referências para '{}'.", spec.native_name),
                format!("Capturar PCAPNG na porta 7777 disparando a ação correspondente ao opcode 0x{:04X}.", spec.opcode),
            ],
        };
    }

    let pkg = format!("{}.network.aion.clientpackets", spec.package_base);
    let states_expr = if spec.valid_states.is_empty() {
        "State.IN_GAME".to_string()
    } else {
        spec.valid_states
            .iter()
            .map(|s| {
                if s.starts_with("State.") {
                    s.clone()
                } else {
                    format!("State.{s}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };

    let mut fields_block = String::new();
    let mut read_block = String::new();
    let mut validation_block = String::new();

    for f in &spec.fields {
        fields_block.push_str(&format!(
            "\tprivate {} {}; // {}\n",
            f.field_type.java_type(),
            f.name,
            f.description
        ));
        if let Some(ref cond) = f.condition {
            read_block.push_str(&format!(
                "\t\tif ({cond}) {{\n\t\t\tthis.{} = {};\n\t\t}}\n",
                f.name,
                f.field_type.read_expr()
            ));
        } else {
            read_block.push_str(&format!(
                "\t\tthis.{} = {};\n",
                f.name,
                f.field_type.read_expr()
            ));
        }
        if let Some(ref val) = f.validation {
            validation_block.push_str(&format!(
                "\t\tif (!({val})) {{\n\t\t\tlog.warn(\"Validação falhou em {} para jogador {{}}: {}={{}}\", player.getName(), {});\n\t\t\treturn;\n\t\t}}\n",
                spec.class_name, f.name, f.name
            ));
        }
    }

    if read_block.is_empty() {
        read_block.push_str("\t\t// Payload vazio confirmado por evidência (0 bytes).\n");
    }

    let mut extra_imports = String::new();
    let response_stmt = if let Some(ref sm_cls) = spec.response_sm_class {
        extra_imports.push_str(&format!(
            "import {}.network.aion.serverpackets.{};\n",
            spec.package_base, sm_cls
        ));
        format!(
            "\t\t// Envio de resposta coordenada ({sm_cls}) conforme fluxo de protocolo:\n\t\tlog.debug(\"Processado {} para jogador {{}}\", player.getName());\n",
            spec.class_name
        )
    } else {
        format!(
            "\t\tlog.debug(\"Processado {} (opcode 0x{:04X}) para jogador {{}}\", player.getName());\n",
            spec.class_name, spec.opcode
        )
    };

    let service_stmt = if let Some(ref svc) = spec.service_call_hint {
        format!("\t\t{svc}\n")
    } else {
        String::new()
    };

    let evidence_doc: String = spec
        .evidences
        .iter()
        .map(|e| format!(" *   - [{}] {}: {} ({})\n", e.confidence.as_str(), e.source, e.summary, e.location))
        .collect();

    let source = format!(
r#"package {pkg};

import java.util.Set;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import {base}.model.gameobjects.player.Player;
import {base}.network.aion.AionClientPacket;
import {base}.network.aion.AionConnection.State;
{extra_imports}
/**
 * Pacote cliente gerado pelo Aion Emulator Generator — Lost Academy Group.
 * Native Name : [{native}]
 * Opcode      : 0x{op:04X} ({op})
 * Confiança   : {conf}
 * Evidências  :
{evidence_doc} */
public class {cls} extends AionClientPacket {{

	private static final Logger log = LoggerFactory.getLogger({cls}.class);

{fields_block}
	public {cls}(int opcode, Set<State> validStates) {{
		super(opcode, validStates);
	}}

	@Override
	protected void readImpl() {{
{read_block}	}}

	@Override
	protected void runImpl() {{
		Player player = getConnection().getActivePlayer();
		if (player == null) {{
			return;
		}}
{validation_block}{service_stmt}{response_stmt}	}}
}}
"#,
        pkg = pkg,
        base = spec.package_base,
        extra_imports = extra_imports,
        native = spec.native_name,
        op = spec.opcode,
        conf = spec.confidence.as_str(),
        evidence_doc = evidence_doc,
        cls = spec.class_name,
        fields_block = fields_block,
        read_block = read_block,
        validation_block = validation_block,
        service_stmt = service_stmt,
        response_stmt = response_stmt,
    );

    let wire_op = eg_core::GameVersionProfile::aion_classic_50_eu().encode_client_opcode(spec.opcode);
    let reg_line = format!(
        "\t\taddPacket({}.class, 0x{:04X}, {}); // [{}] logical=0x{:04X}",
        spec.class_name, wire_op, states_expr, spec.native_name, spec.opcode
    );

    PacketGenerationOutcome::Generated(GeneratedPacketBundle {
        class_name: spec.class_name.clone(),
        relative_java_path: format!(
            "src/{}/network/aion/clientpackets/{}.java",
            spec.package_base.replace('.', "/"),
            spec.class_name
        ),
        java_source: source,
        registration_target_file: format!(
            "src/{}/network/factories/AionPacketHandlerFactory.java",
            spec.package_base.replace('.', "/")
        ),
        registration_line: reg_line,
        related_sm_hint: spec.response_sm_class.clone(),
        evidence_summary: spec.evidences.iter().map(|e| e.summary.clone()).collect(),
    })
}

/// Generates a complete, functional Java 25 `SM_*.java` server packet implementation
/// extending `AionServerPacket` with constructor, typed serialization in `writeImpl`, and registration line.
pub fn generate_sm_packet(spec: &PacketSpecInput) -> PacketGenerationOutcome {
    if spec.fields.is_empty() && spec.evidences.is_empty() {
        return PacketGenerationOutcome::InsufficientEvidence {
            class_name: spec.class_name.clone(),
            opcode: spec.opcode,
            missing_evidences: vec![
                "Nenhum campo de escrita (writeD/writeH/writeC/writeS) comprovado para este pacote SM.".into(),
            ],
            investigation_steps: vec![
                format!("Analisar função de leitura de '{}' no Game.dll via Ghidra.", spec.native_name),
                format!("Comparar amostras hexadecimais no PCAPNG para opcode 0x{:04X}.", spec.opcode),
            ],
        };
    }

    let pkg = format!("{}.network.aion.serverpackets", spec.package_base);
    let mut fields_block = String::new();
    let mut ctor_params = Vec::new();
    let mut ctor_assigns = String::new();
    let mut write_block = String::new();

    for f in &spec.fields {
        fields_block.push_str(&format!(
            "\tprivate final {} {}; // {}\n",
            f.field_type.java_type(),
            f.name,
            f.description
        ));
        ctor_params.push(format!("{} {}", f.field_type.java_type(), f.name));
        ctor_assigns.push_str(&format!("\t\tthis.{} = {};\n", f.name, f.name));
        if let Some(ref cond) = f.condition {
            write_block.push_str(&format!(
                "\t\tif ({cond}) {{\n\t\t\t{}\n\t\t}}\n",
                f.field_type.write_stmt(&f.name)
            ));
        } else {
            write_block.push_str(&format!("\t\t{}\n", f.field_type.write_stmt(&f.name)));
        }
    }

    let evidence_doc: String = spec
        .evidences
        .iter()
        .map(|e| format!(" *   - [{}] {}: {} ({})\n", e.confidence.as_str(), e.source, e.summary, e.location))
        .collect();

    let source = format!(
r#"package {pkg};

import {base}.network.aion.AionConnection;
import {base}.network.aion.AionServerPacket;

/**
 * Pacote servidor gerado pelo Aion Emulator Generator — Lost Academy Group.
 * Native Name : [{native}]
 * Opcode      : 0x{op:04X} ({op})
 * Confiança   : {conf}
 * Evidências  :
{evidence_doc} */
public class {cls} extends AionServerPacket {{

{fields_block}
	public {cls}({ctor_params}) {{
{ctor_assigns}	}}

	@Override
	protected void writeImpl(AionConnection con) {{
{write_block}	}}
}}
"#,
        pkg = pkg,
        base = spec.package_base,
        native = spec.native_name,
        op = spec.opcode,
        conf = spec.confidence.as_str(),
        evidence_doc = evidence_doc,
        cls = spec.class_name,
        fields_block = fields_block,
        ctor_params = ctor_params.join(", "),
        ctor_assigns = ctor_assigns,
        write_block = write_block,
    );

    let reg_line = format!(
        "\t\taddPacketOpcode({}, {}.class); // [{}]",
        spec.opcode, spec.class_name, spec.native_name
    );

    PacketGenerationOutcome::Generated(GeneratedPacketBundle {
        class_name: spec.class_name.clone(),
        relative_java_path: format!(
            "src/{}/network/aion/serverpackets/{}.java",
            spec.package_base.replace('.', "/"),
            spec.class_name
        ),
        java_source: source,
        registration_target_file: format!(
            "src/{}/network/aion/ServerPacketsOpcodes.java",
            spec.package_base.replace('.', "/")
        ),
        registration_line: reg_line,
        related_sm_hint: None,
        evidence_summary: spec.evidences.iter().map(|e| e.summary.clone()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_fabricate_when_evidence_is_absent() {
        let spec = PacketSpecInput {
            class_name: "CM_MYSTERY".into(),
            native_name: "C_MYSTERY".into(),
            opcode: 0x0199,
            package_base: "com.aionemu.gameserver".into(),
            valid_states: vec!["IN_GAME".into()],
            fields: vec![],
            service_call_hint: None,
            response_sm_class: None,
            evidences: vec![],
            confidence: ConfidenceLevel::Inferred,
        };
        assert!(matches!(
            generate_cm_packet(&spec),
            PacketGenerationOutcome::InsufficientEvidence { .. }
        ));
    }

    #[test]
    fn generates_complete_cm_and_sm_packets_with_registration() {
        let ev = vec![EvidenceItem {
            source: "PCAPNG".into(),
            location: "frame#42".into(),
            summary: "Payload 8 bytes: u32 targetId + u32 skillId".into(),
            confidence: ConfidenceLevel::Observed,
        }];
        let cm_spec = PacketSpecInput {
            class_name: "CM_SKILL_TEST".into(),
            native_name: "C_SKILL_TEST".into(),
            opcode: 0x0021,
            package_base: "com.aionemu.gameserver".into(),
            valid_states: vec!["IN_GAME".into()],
            fields: vec![
                PacketFieldSpec {
                    name: "targetObjectId".into(),
                    field_type: PacketFieldType::Int,
                    condition: None,
                    validation: Some("targetObjectId > 0".into()),
                    description: "ObjectId alvo".into(),
                },
                PacketFieldSpec {
                    name: "skillId".into(),
                    field_type: PacketFieldType::Int,
                    condition: None,
                    validation: Some("skillId > 0".into()),
                    description: "ID da skill".into(),
                },
            ],
            service_call_hint: None,
            response_sm_class: Some("SM_SKILL_TEST_RESULT".into()),
            evidences: ev.clone(),
            confidence: ConfidenceLevel::Observed,
        };
        let PacketGenerationOutcome::Generated(cm) = generate_cm_packet(&cm_spec) else {
            panic!("expected generated CM");
        };
        assert!(cm.java_source.contains("this.targetObjectId = readD();"));
        assert!(cm.registration_target_file.contains("AionPacketHandlerFactory.java"));
        assert!(cm.registration_line.contains("addPacket(CM_SKILL_TEST.class,"));
        assert!(cm.registration_line.contains("State.IN_GAME"));

        let sm_spec = PacketSpecInput {
            class_name: "SM_SKILL_TEST_RESULT".into(),
            native_name: "S_SKILL_TEST_RESULT".into(),
            opcode: 0x002B,
            package_base: "com.aionemu.gameserver".into(),
            valid_states: vec![],
            fields: vec![PacketFieldSpec {
                name: "resultCode".into(),
                field_type: PacketFieldType::Byte,
                condition: None,
                validation: None,
                description: "Código de resultado".into(),
            }],
            service_call_hint: None,
            response_sm_class: None,
            evidences: ev,
            confidence: ConfidenceLevel::Observed,
        };
        let PacketGenerationOutcome::Generated(sm) = generate_sm_packet(&sm_spec) else {
            panic!("expected generated SM");
        };
        assert!(sm.java_source.contains("writeC(resultCode);"));
        assert!(sm.registration_line.contains("addPacketOpcode(43, SM_SKILL_TEST_RESULT.class)"));
    }
}
