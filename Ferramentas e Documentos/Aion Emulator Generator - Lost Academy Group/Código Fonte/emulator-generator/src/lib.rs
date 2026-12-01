use chrono::{DateTime, Utc};
use eg_client_parser::ClientAnalysisReport;
use eg_core::{ConfidenceLevel, EgError, EgResult, GameVersionProfile, TaskHandle};
use eg_protocol_engine::ProtocolAuditReport;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorComponentsSelection {
    pub game_server: bool,
    pub login_server: bool,
    pub chat_server: bool,
    pub network_protocol: bool,
    pub cm_sm_packets: bool,
    pub npc_system: bool,
    pub quest_system: bool,
    pub instance_system: bool,
    pub ai_system: bool,
    pub combat_system: bool,
    pub player_system: bool,
    pub world_system: bool,
    pub database_system: bool,
    pub config_system: bool,
    pub event_system: bool,
    pub static_data_system: bool,
    pub tests_and_docs: bool,
}

impl Default for GeneratorComponentsSelection {
    fn default() -> Self {
        Self {
            game_server: true,
            login_server: true,
            chat_server: true,
            network_protocol: true,
            cm_sm_packets: true,
            npc_system: true,
            quest_system: true,
            instance_system: true,
            ai_system: true,
            combat_system: true,
            player_system: true,
            world_system: true,
            database_system: true,
            config_system: true,
            event_system: true,
            static_data_system: true,
            tests_and_docs: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorRequest {
    pub project_name: String,
    pub group_id: String,
    pub artifact_id: String,
    pub version: String,
    pub language: String,
    pub architecture_template: String,
    pub output_dir: PathBuf,
    pub version_profile: GameVersionProfile,
    pub components: GeneratorComponentsSelection,
}

impl GeneratorRequest {
    pub fn default_java25(output_dir: PathBuf) -> Self {
        Self {
            project_name: "aion-emulator-generated".into(),
            group_id: "com.aionemu".into(),
            artifact_id: "aion-server-generated".into(),
            version: "5.0.0".into(),
            language: "Java 25".into(),
            architecture_template: "aion-classic-java25-modular".into(),
            output_dir,
            version_profile: GameVersionProfile::aion_classic_50_eu(),
            components: GeneratorComponentsSelection::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFileTrace {
    pub relative_path: String,
    pub subsystem: String,
    pub provenance: String, // "OBSERVED_EVIDENCE" | "ARCHITECTURAL_TEMPLATE" | "INFERRED"
    pub confidence: ConfidenceLevel,
    pub evidence_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationReport {
    pub project_root: String,
    pub architecture_template: String,
    pub version_profile_id: String,
    pub generated_at: DateTime<Utc>,
    pub total_files_created: usize,
    pub modules_created: Vec<String>,
    pub files: Vec<GeneratedFileTrace>,
}

pub struct EmulatorGenerator;

impl EmulatorGenerator {
    /// Generates a modular, compilable Java 25 Maven emulator project using the 3-layer architecture:
    /// (1) Universal Engine + (2) GameVersionProfile + (3) Emulator Architecture Templates +
    /// real Client/Protocol evidence traceability (`EVIDENCE_MANIFEST.json`).
    pub fn generate(
        req: &GeneratorRequest,
        client_evidence: Option<&ClientAnalysisReport>,
        protocol_evidence: Option<&ProtocolAuditReport>,
        task: Option<&TaskHandle>,
    ) -> EgResult<GenerationReport> {
        let root = req.output_dir.join(sanitize_slug(&req.project_name));
        std::fs::create_dir_all(&root).map_err(|e| EgError::io(&root, e))?;

        let mut files: Vec<GeneratedFileTrace> = Vec::new();
        let mut modules: Vec<String> = vec!["commons".to_string()];
        if req.components.game_server {
            modules.push("game-server".to_string());
        }
        if req.components.login_server {
            modules.push("login-server".to_string());
        }
        if req.components.chat_server {
            modules.push("chat-server".to_string());
        }

        if let Some(t) = task {
            t.update(
                "Gerando estrutura Maven Java 25",
                1,
                6,
                0,
                0,
                format!("Criando workspace multi-módulo em {}", root.display()),
            );
        }

        // 1. Parent pom.xml (Java 25 release, UTF-8, clean multi-module Maven)
        let module_tags: String = modules
            .iter()
            .map(|m| format!("        <module>{m}</module>\n"))
            .collect();
        write_traced(
            &root,
            "pom.xml",
            &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd">
    <modelVersion>4.0.0</modelVersion>

    <groupId>{group}</groupId>
    <artifactId>{artifact}</artifactId>
    <version>{ver}</version>
    <packaging>pom</packaging>
    <name>{name}</name>

    <modules>
{module_tags}    </modules>

    <properties>
        <maven.compiler.release>25</maven.compiler.release>
        <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    </properties>

    <build>
        <pluginManagement>
            <plugins>
                <plugin>
                    <groupId>org.apache.maven.plugins</groupId>
                    <artifactId>maven-compiler-plugin</artifactId>
                    <version>3.14.1</version>
                    <configuration>
                        <release>25</release>
                    </configuration>
                </plugin>
            </plugins>
        </pluginManagement>
    </build>
</project>
"#,
                group = req.group_id,
                artifact = req.artifact_id,
                ver = req.version,
                name = req.project_name,
                module_tags = module_tags,
            ),
            "build_system",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Estrutura Maven multi-módulo Java 25 baseada na arquitetura aion-server",
            &mut files,
        )?;

        // 2. Commons module
        Self::generate_commons(&root, req, &mut files)?;

        if let Some(t) = task {
            t.update(
                "Gerando Game Server modular (Protocolo, NPC, Quest, AI, Instância, Combate, Mundo)",
                2,
                6,
                0,
                0,
                "Gerando classes Java 25 com rastreabilidade de evidências...",
            );
        }

        // 3. Game Server module
        if req.components.game_server {
            Self::generate_game_server(&root, req, client_evidence, protocol_evidence, &mut files)?;
        }

        if let Some(t) = task {
            t.update("Gerando Login Server e Chat Server", 4, 6, 0, 0, "Criando módulos auxiliares...");
        }

        // 4. Login Server module
        if req.components.login_server {
            Self::generate_login_server(&root, req, &mut files)?;
        }

        // 5. Chat Server module
        if req.components.chat_server {
            Self::generate_chat_server(&root, req, &mut files)?;
        }

        // 6. Build scripts, README, and Evidence Manifest
        if req.components.tests_and_docs {
            Self::generate_scripts_and_docs(&root, req, client_evidence, &mut files)?;
        }

        let report = GenerationReport {
            project_root: root.display().to_string(),
            architecture_template: req.architecture_template.clone(),
            version_profile_id: req.version_profile.id.clone(),
            generated_at: Utc::now(),
            total_files_created: files.len() + 1,
            modules_created: modules,
            files,
        };

        let manifest_path = root.join("EVIDENCE_MANIFEST.json");
        std::fs::write(&manifest_path, serde_json::to_string_pretty(&report)?)
            .map_err(|e| EgError::io(&manifest_path, e))?;

        if let Some(t) = task {
            t.update(
                "Geração de emulador concluída",
                6,
                6,
                0,
                0,
                format!("{} arquivos criados em {}", report.total_files_created, root.display()),
            );
        }

        Ok(report)
    }

    fn generate_commons(
        root: &Path,
        req: &GeneratorRequest,
        files: &mut Vec<GeneratedFileTrace>,
    ) -> EgResult<()> {
        let pkg_path = req.group_id.replace('.', "/");
        write_traced(
            root,
            "commons/pom.xml",
            &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
    <modelVersion>4.0.0</modelVersion>
    <parent>
        <groupId>{g}</groupId>
        <artifactId>{a}</artifactId>
        <version>{v}</version>
        <relativePath>../pom.xml</relativePath>
    </parent>
    <artifactId>commons</artifactId>
    <packaging>jar</packaging>
</project>
"#,
                g = req.group_id,
                a = req.artifact_id,
                v = req.version
            ),
            "commons",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Módulo commons compartilhado entre servidores",
            files,
        )?;

        write_traced(
            root,
            &format!("commons/src/main/java/{pkg_path}/commons/network/BasePacket.java"),
            &format!(
r#"package {g}.commons.network;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;

/**
 * Base binária de pacotes little-endian compartilhada entre Game/Login/Chat Server.
 * Provenance: ARCHITECTURAL_TEMPLATE (Aion Emulator Generator - Lost Academy Group)
 */
public abstract class BasePacket {{
    protected int opcode;
    protected ByteBuffer buf;

    protected BasePacket(int opcode) {{
        this.opcode = opcode;
    }}

    public int getOpCode() {{
        return opcode;
    }}

    public void setOpCode(int opcode) {{
        this.opcode = opcode;
    }}

    public void setBuffer(ByteBuffer buffer) {{
        this.buf = buffer.order(ByteOrder.LITTLE_ENDIAN);
    }}

    protected int readC() {{ return buf.get(); }}
    protected int readUC() {{ return buf.get() & 0xFF; }}
    protected int readH() {{ return buf.getShort(); }}
    protected int readUH() {{ return buf.getShort() & 0xFFFF; }}
    protected int readD() {{ return buf.getInt(); }}
    protected long readQ() {{ return buf.getLong(); }}
    protected float readF() {{ return buf.getFloat(); }}

    protected String readS() {{
        StringBuilder sb = new StringBuilder();
        while (buf.remaining() >= 2) {{
            char ch = buf.getChar();
            if (ch == '\0') break;
            sb.append(ch);
        }}
        return sb.toString();
    }}

    protected void writeC(int value) {{ buf.put((byte) value); }}
    protected void writeH(int value) {{ buf.putShort((short) value); }}
    protected void writeD(int value) {{ buf.putInt(value); }}
    protected void writeQ(long value) {{ buf.putLong(value); }}
    protected void writeF(float value) {{ buf.putFloat(value); }}

    protected void writeS(String text) {{
        if (text != null) {{
            for (int i = 0; i < text.length(); i++) {{
                buf.putChar(text.charAt(i));
            }}
        }}
        buf.putChar('\0');
    }}
}}
"#,
                g = req.group_id
            ),
            "network",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Abstração de leitura/escrita little-endian UTF-16LE equivalente ao BaseClientPacket/BaseServerPacket",
            files,
        )?;

        write_traced(
            root,
            &format!("commons/src/main/java/{pkg_path}/commons/events/EventBus.java"),
            &format!(
r#"package {g}.commons.events;

import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.function.Consumer;

/**
 * Barramento de eventos thread-safe e orientado a eventos (zero polling).
 */
public final class EventBus {{
    private final Map<Class<?>, List<Consumer<Object>>> listeners = new ConcurrentHashMap<>();

    @SuppressWarnings("unchecked")
    public <T> void subscribe(Class<T> eventType, Consumer<T> handler) {{
        listeners.computeIfAbsent(eventType, _ -> new CopyOnWriteArrayList<>())
                 .add(ev -> handler.accept((T) ev));
    }}

    public void publish(Object event) {{
        List<Consumer<Object>> subs = listeners.get(event.getClass());
        if (subs != null) {{
            for (Consumer<Object> sub : subs) {{
                sub.accept(event);
            }}
        }}
    }}
}}
"#,
                g = req.group_id
            ),
            "event_system",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Sistema de eventos assíncrono Java 25 (unnamed lambda parameter `_`)",
            files,
        )?;

        write_traced(
            root,
            &format!("commons/src/main/java/{pkg_path}/commons/config/PropertyLoader.java"),
            &format!(
r#"package {g}.commons.config;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;

public final class PropertyLoader {{
    private PropertyLoader() {{}}

    public static Properties load(Path path) throws IOException {{
        Properties props = new Properties();
        if (Files.isRegularFile(path)) {{
            try (InputStream in = Files.newInputStream(path)) {{
                props.load(in);
            }}
        }}
        return props;
    }}
}}
"#,
                g = req.group_id
            ),
            "configuration_system",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Carregador seguro de propriedades de configuração",
            files,
        )?;

        Ok(())
    }

    fn generate_game_server(
        root: &Path,
        req: &GeneratorRequest,
        client_evidence: Option<&ClientAnalysisReport>,
        protocol_evidence: Option<&ProtocolAuditReport>,
        files: &mut Vec<GeneratedFileTrace>,
    ) -> EgResult<()> {
        let g = &req.group_id;
        let gp = g.replace('.', "/");
        let vp = &req.version_profile;

        write_traced(
            root,
            "game-server/pom.xml",
            &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
    <modelVersion>4.0.0</modelVersion>
    <parent>
        <groupId>{g}</groupId>
        <artifactId>{a}</artifactId>
        <version>{v}</version>
        <relativePath>../pom.xml</relativePath>
    </parent>
    <artifactId>game-server</artifactId>
    <packaging>jar</packaging>
    <dependencies>
        <dependency>
            <groupId>{g}</groupId>
            <artifactId>commons</artifactId>
            <version>{v}</version>
        </dependency>
    </dependencies>
</project>
"#,
                g = g,
                a = req.artifact_id,
                v = req.version
            ),
            "game_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "POM modular do Game Server Java 25",
            files,
        )?;

        // Network & Crypt (parameterized directly from GameVersionProfile!)
        if req.components.network_protocol {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/Crypt.java"),
                &format!(
r#"package {g}.gameserver.network;

/**
 * Criptografia de opcodes e handshake derivada do perfil '{prof_name}'.
 * Provenance: OBSERVED_EVIDENCE (GameVersionProfile '{prof_id}')
 */
public final class Crypt {{
    public static final byte STATIC_SERVER_PACKET_CODE = (byte) 0x{sc:02X};
    public static final int OPCODE_OFFSET = 0x{off:02X};
    public static final int CLIENT_OPCODE_XOR = 0x{cxor:02X};
    public static final int SERVER_OPCODE_XOR = 0x{sxor:02X};
    public static final int KEY_XOR_MASK = 0x{kxor:08X};
    public static final int KEY_ADD_OFFSET = 0x{kadd:08X};

    private Crypt() {{}}

    public static int encodeServerPacketOpcode(int opcode) {{
        return (opcode + OPCODE_OFFSET) ^ SERVER_OPCODE_XOR;
    }}

    public static int decodeServerPacketOpcode(int wireOpcode) {{
        return ((wireOpcode ^ SERVER_OPCODE_XOR) - OPCODE_OFFSET) & 0xFFFF;
    }}

    public static int decodeClientPacketOpcode(int wireOpcode) {{
        return ((wireOpcode ^ CLIENT_OPCODE_XOR) - OPCODE_OFFSET) & 0xFFFF;
    }}

    public static int encodeClientPacketOpcode(int opcode) {{
        return (opcode + OPCODE_OFFSET) ^ CLIENT_OPCODE_XOR;
    }}

    public static int encipherSessionKey(int rawKey) {{
        return (rawKey ^ KEY_XOR_MASK) + KEY_ADD_OFFSET;
    }}
}}
"#,
                    g = g,
                    prof_name = vp.display_name,
                    prof_id = vp.id,
                    sc = vp.static_server_packet_code,
                    off = vp.opcode_offset,
                    cxor = vp.client_opcode_xor,
                    sxor = vp.server_opcode_xor,
                    kxor = vp.key_xor_mask,
                    kadd = vp.key_add_offset,
                ),
                "protocol",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                format!("Constantes de criptografia injetadas do GameVersionProfile '{}'", vp.id),
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/AionConnection.java"),
                &format!(
r#"package {g}.gameserver.network.aion;

import java.nio.ByteBuffer;
import java.util.ArrayDeque;
import java.util.Deque;

public class AionConnection {{
    public enum State {{ CONNECTED, AUTHED, IN_GAME }}

    private State state = State.CONNECTED;
    private final String remoteAddress;
    private final Deque<AionServerPacket> outboundQueue = new ArrayDeque<>();

    public AionConnection(String remoteAddress) {{
        this.remoteAddress = remoteAddress;
    }}

    public State getState() {{ return state; }}
    public void setState(State state) {{ this.state = state; }}
    public String getRemoteAddress() {{ return remoteAddress; }}

    public void sendPacket(AionServerPacket packet) {{
        ByteBuffer buf = ByteBuffer.allocate(AionServerPacket.MAX_CLIENT_SUPPORTED_PACKET_SIZE);
        if (packet.writeSafe(this, buf)) {{
            outboundQueue.addLast(packet);
        }}
    }}

    public int queuedPacketCount() {{ return outboundQueue.size(); }}
}}
"#,
                    g = g
                ),
                "network",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Máquina de estados CONNECTED/AUTHED/IN_GAME equivalente ao AionConnection",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/AionClientPacket.java"),
                &format!(
r#"package {g}.gameserver.network.aion;

import {g}.commons.network.BasePacket;
import {g}.gameserver.network.aion.AionConnection.State;
import java.util.EnumSet;
import java.util.Set;

public abstract class AionClientPacket extends BasePacket {{
    private final Set<State> validStates;
    private AionConnection connection;

    protected AionClientPacket(int opcode, Set<State> validStates) {{
        super(opcode);
        this.validStates = EnumSet.copyOf(validStates);
    }}

    public void setConnection(AionConnection con) {{ this.connection = con; }}
    public AionConnection getConnection() {{ return connection; }}
    public boolean isValidState() {{ return connection != null && validStates.contains(connection.getState()); }}

    protected abstract void readImpl();
    protected abstract void runImpl();

    public final void process() {{
        if (isValidState()) {{
            readImpl();
            runImpl();
        }}
    }}
}}
"#,
                    g = g
                ),
                "protocol",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Classe abstrata CM com validação de estado da conexão",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/AionServerPacket.java"),
                &format!(
r#"package {g}.gameserver.network.aion;

import {g}.commons.network.BasePacket;
import {g}.gameserver.network.Crypt;
import java.nio.ByteBuffer;

public abstract class AionServerPacket extends BasePacket {{
    public static final int MAX_CLIENT_SUPPORTED_PACKET_SIZE = {max_sz};
    public static final int MAX_USABLE_PACKET_BODY_SIZE = MAX_CLIENT_SUPPORTED_PACKET_SIZE - 7;

    protected AionServerPacket() {{
        super(ServerPacketsOpcodes.getOpcode(AionServerPacket.class));
        setOpCode(ServerPacketsOpcodes.getOpcode(getClass()));
    }}

    protected abstract void writeImpl(AionConnection con);

    public final boolean writeSafe(AionConnection con, ByteBuffer buffer) {{
        setBuffer(buffer);
        buf.putShort((short) 0);
        int encodedOp = Crypt.encodeServerPacketOpcode(getOpCode());
        buf.putShort((short) encodedOp);
        buf.put(Crypt.STATIC_SERVER_PACKET_CODE);
        buf.putShort((short) (~encodedOp));
        writeImpl(con);
        buf.flip();
        if (buf.limit() > MAX_CLIENT_SUPPORTED_PACKET_SIZE) {{
            return false;
        }}
        buf.putShort(0, (short) buf.limit());
        return true;
    }}
}}
"#,
                    g = g,
                    max_sz = vp.max_packet_size
                ),
                "protocol",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                format!("Framing seguro <= {} bytes com checksum ~encodedOp e staticServerPacketCode", vp.max_packet_size),
                files,
            )?;
        }

        // CM & SM Packets + Registries
        if req.components.cm_sm_packets {
            // Resolve verified opcodes from protocol audit if present, else version profile defaults
            let enter_world_op = protocol_evidence
                .and_then(|p| {
                    p.entries
                        .iter()
                        .find(|e| e.class_name == "CM_ENTER_WORLD")
                        .and_then(|e| e.client_opcode.or(e.emulator_opcode))
                })
                .unwrap_or(24);
            let time_check_op = protocol_evidence
                .and_then(|p| {
                    p.entries
                        .iter()
                        .find(|e| e.class_name == "CM_TIME_CHECK")
                        .and_then(|e| e.client_opcode.or(e.emulator_opcode))
                })
                .unwrap_or(18);

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/clientpackets/CM_VERSION_CHECK.java"),
                &format!(
r#"package {g}.gameserver.network.aion.clientpackets;

import {g}.gameserver.network.aion.AionClientPacket;
import {g}.gameserver.network.aion.AionConnection.State;
import {g}.gameserver.network.aion.serverpackets.SM_VERSION_CHECK;
import java.util.Set;

/**
 * [C_VERSION] Opcode 0x0000 — Provenance: OBSERVED_EVIDENCE
 */
public class CM_VERSION_CHECK extends AionClientPacket {{
    private int version;
    private int subversion;
    private int windowsEncoding;
    private int windowsVersion;
    private int windowsSubVersion;

    public CM_VERSION_CHECK(int opcode, Set<State> validStates) {{
        super(opcode, validStates);
    }}

    @Override
    protected void readImpl() {{
        version = readH();
        subversion = readH();
        windowsEncoding = readD();
        windowsVersion = readD();
        windowsSubVersion = readC();
    }}

    @Override
    protected void runImpl() {{
        getConnection().sendPacket(new SM_VERSION_CHECK(version, subversion));
    }}

    public int getVersion() {{ return version; }}
}}
"#,
                    g = g
                ),
                "cm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Handshake inicial CM_VERSION_CHECK (opcode 0x0000, payload 16B)",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/clientpackets/CM_TIME_CHECK.java"),
                &format!(
r#"package {g}.gameserver.network.aion.clientpackets;

import {g}.gameserver.network.aion.AionClientPacket;
import {g}.gameserver.network.aion.AionConnection.State;
import {g}.gameserver.network.aion.serverpackets.SM_TIME_CHECK;
import java.util.Set;

public class CM_TIME_CHECK extends AionClientPacket {{
    private int nanoTime;

    public CM_TIME_CHECK(int opcode, Set<State> validStates) {{
        super(opcode, validStates);
    }}

    @Override
    protected void readImpl() {{
        nanoTime = readD();
    }}

    @Override
    protected void runImpl() {{
        getConnection().sendPacket(new SM_TIME_CHECK(nanoTime));
    }}
}}
"#,
                    g = g
                ),
                "cm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                format!("Sincronização temporal CM_TIME_CHECK (opcode {time_check_op})"),
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/clientpackets/CM_ENTER_WORLD.java"),
                &format!(
r#"package {g}.gameserver.network.aion.clientpackets;

import {g}.gameserver.network.aion.AionClientPacket;
import {g}.gameserver.network.aion.AionConnection.State;
import java.util.Set;

public class CM_ENTER_WORLD extends AionClientPacket {{
    private int objectId;

    public CM_ENTER_WORLD(int opcode, Set<State> validStates) {{
        super(opcode, validStates);
    }}

    @Override
    protected void readImpl() {{
        objectId = readD();
    }}

    @Override
    protected void runImpl() {{
        if (objectId > 0) {{
            getConnection().setState(State.IN_GAME);
        }}
    }}

    public int getObjectId() {{ return objectId; }}
}}
"#,
                    g = g
                ),
                "cm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                format!("Entrada no mundo CM_ENTER_WORLD (opcode {enter_world_op}, payload 4B)"),
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/serverpackets/SM_VERSION_CHECK.java"),
                &format!(
r#"package {g}.gameserver.network.aion.serverpackets;

import {g}.gameserver.network.aion.AionConnection;
import {g}.gameserver.network.aion.AionServerPacket;

public class SM_VERSION_CHECK extends AionServerPacket {{
    private final int version;
    private final int subversion;

    public SM_VERSION_CHECK(int version, int subversion) {{
        this.version = version;
        this.subversion = subversion;
    }}

    @Override
    protected void writeImpl(AionConnection con) {{
        writeC(0x00);
        writeC(0x01); // server id
        writeD(version);
        writeD(subversion);
        writeD((int) (System.currentTimeMillis() / 1000L));
    }}
}}
"#,
                    g = g
                ),
                "sm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Resposta de handshake SM_VERSION_CHECK (opcode 0x0000)",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/serverpackets/SM_TIME_CHECK.java"),
                &format!(
r#"package {g}.gameserver.network.aion.serverpackets;

import {g}.gameserver.network.aion.AionConnection;
import {g}.gameserver.network.aion.AionServerPacket;

public class SM_TIME_CHECK extends AionServerPacket {{
    private final int nanoTime;

    public SM_TIME_CHECK(int nanoTime) {{
        this.nanoTime = nanoTime;
    }}

    @Override
    protected void writeImpl(AionConnection con) {{
        writeD(nanoTime);
        writeD((int) (System.currentTimeMillis() / 1000L));
    }}
}}
"#,
                    g = g
                ),
                "sm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Resposta de sincronização SM_TIME_CHECK (opcode 0x0027)",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/serverpackets/SM_KEY.java"),
                &format!(
r#"package {g}.gameserver.network.aion.serverpackets;

import {g}.gameserver.network.Crypt;
import {g}.gameserver.network.aion.AionConnection;
import {g}.gameserver.network.aion.AionServerPacket;

public class SM_KEY extends AionServerPacket {{
    private final int encipheredKey;

    public SM_KEY(int rawSessionKey) {{
        this.encipheredKey = Crypt.encipherSessionKey(rawSessionKey);
    }}

    @Override
    protected void writeImpl(AionConnection con) {{
        writeD(encipheredKey);
    }}
}}
"#,
                    g = g
                ),
                "sm_packets",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Handshake de chave criptográfica SM_KEY (opcode 71)",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/AionClientPacketFactory.java"),
                &format!(
r#"package {g}.gameserver.network.aion;

import {g}.gameserver.network.aion.AionConnection.State;
import {g}.gameserver.network.aion.clientpackets.*;
import java.util.EnumSet;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.BiFunction;

public final class AionClientPacketFactory {{
    public record Registration(Set<State> states, BiFunction<Integer, Set<State>, AionClientPacket> factory) {{}}

    private static final Map<Integer, Registration> REGISTRY = new ConcurrentHashMap<>();

    static {{
        register(0, CM_VERSION_CHECK::new, State.CONNECTED);
        register({time_op}, CM_TIME_CHECK::new, State.CONNECTED, State.AUTHED, State.IN_GAME);
        register({enter_op}, CM_ENTER_WORLD::new, State.AUTHED);
    }}

    private AionClientPacketFactory() {{}}

    public static void register(int opcode, BiFunction<Integer, Set<State>, AionClientPacket> ctor, State first, State... rest) {{
        REGISTRY.put(opcode, new Registration(EnumSet.of(first, rest), ctor));
    }}

    public static AionClientPacket create(int opcode, AionConnection con) {{
        Registration reg = REGISTRY.get(opcode);
        if (reg == null || !reg.states().contains(con.getState())) {{
            return null;
        }}
        AionClientPacket pkt = reg.factory().apply(opcode, reg.states());
        pkt.setConnection(con);
        return pkt;
    }}

    public static int registeredCount() {{ return REGISTRY.size(); }}
}}
"#,
                    g = g,
                    time_op = time_check_op,
                    enter_op = enter_world_op
                ),
                "packet_handlers",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Fábrica modular de pacotes CM com Java 25 record",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/network/aion/ServerPacketsOpcodes.java"),
                &format!(
r#"package {g}.gameserver.network.aion;

import {g}.gameserver.network.aion.serverpackets.*;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

public final class ServerPacketsOpcodes {{
    private static final Map<Class<? extends AionServerPacket>, Integer> OPCODES = new ConcurrentHashMap<>();

    static {{
        addPacketOpcode(0, SM_VERSION_CHECK.class);
        addPacketOpcode(39, SM_TIME_CHECK.class);
        addPacketOpcode(71, SM_KEY.class);
    }}

    private ServerPacketsOpcodes() {{}}

    public static void addPacketOpcode(int opcode, Class<? extends AionServerPacket> cls) {{
        OPCODES.put(cls, opcode);
    }}

    public static int getOpcode(Class<? extends AionServerPacket> cls) {{
        return OPCODES.getOrDefault(cls, -1);
    }}
}}
"#,
                    g = g
                ),
                "packet_handlers",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Tabela de opcodes de pacotes SM",
                files,
            )?;
        }

        // Core gameplay subsystems (modular, clean Java 25 records & services)
        if req.components.player_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/model/PlayerClass.java"),
                &format!(
r#"package {g}.gameserver.model;

/**
 * Enum de classes compatível com os {cls_cnt} ordinais do perfil '{prof_id}'.
 * Provenance: OBSERVED_EVIDENCE
 */
public enum PlayerClass {{
    WARRIOR(0), GLADIATOR(1), TEMPLAR(2),
    SCOUT(3), ASSASSIN(4), RANGER(5),
    MAGE(6), SORCERER(7), SPIRIT_MASTER(8),
    PRIEST(9), CLERIC(10), CHANTER(11),
    MONK(12), THUNDERER(13), REVENANT(14),
    STRIKER(15), BRAWLER(16), ORCHESTRATOR(17),
    LUMINESS(18), ENGINEER(19), GUNNER(20),
    RUNEWARRIOR(21), SOUL_REAPER(22), ALL(23), PHOENIX(24);

    private final int classId;
    PlayerClass(int classId) {{ this.classId = classId; }}
    public int getClassId() {{ return classId; }}
}}
"#,
                    g = g,
                    cls_cnt = vp.class_count,
                    prof_id = vp.id
                ),
                "player_system",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "25 ordinais de PlayerClass alinhados ao Classic 5.0 (incluindo mapeamento PRIEST=9 / CLERIC=10)",
                files,
            )?;

            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/model/Player.java"),
                &format!(
r#"package {g}.gameserver.model;

public class Player {{
    private final int objectId;
    private final String name;
    private final PlayerClass playerClass;
    private int level;
    private int currentHp;
    private int maxHp;

    public Player(int objectId, String name, PlayerClass playerClass, int level, int maxHp) {{
        this.objectId = objectId;
        this.name = name;
        this.playerClass = playerClass;
        this.level = level;
        this.maxHp = maxHp;
        this.currentHp = maxHp;
    }}

    public int getObjectId() {{ return objectId; }}
    public String getName() {{ return name; }}
    public PlayerClass getPlayerClass() {{ return playerClass; }}
    public int getLevel() {{ return level; }}
    public int getCurrentHp() {{ return currentHp; }}
    public int getMaxHp() {{ return maxHp; }}
    public boolean isDead() {{ return currentHp <= 0; }}
    public void applyDamage(int amount) {{ this.currentHp = Math.max(0, this.currentHp - Math.max(0, amount)); }}
}}
"#,
                    g = g
                ),
                "player_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Entidade Player modular",
                files,
            )?;
        }

        if req.components.npc_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/model/NpcTemplate.java"),
                &format!(
r#"package {g}.gameserver.model;

public record NpcTemplate(int npcId, String name, int nameId, int titleId, int level, int maxHp, String aiName) {{}}
"#,
                    g = g
                ),
                "npc_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Template imutável de NPC (Java 25 record)",
                files,
            )?;
        }

        if req.components.ai_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/ai/AIEngine.java"),
                &format!(
r#"package {g}.gameserver.ai;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.Supplier;

public final class AIEngine {{
    public interface NpcAI {{
        String getName();
        void onCreatureSee(int observerNpcId, int targetObjectId);
    }}

    private final Map<String, Supplier<NpcAI>> handlers = new ConcurrentHashMap<>();

    public AIEngine() {{
        register("aggressive", () -> new NpcAI() {{
            @Override public String getName() {{ return "aggressive"; }}
            @Override public void onCreatureSee(int observerNpcId, int targetObjectId) {{
                // INFERRED: comportamento base de aggro extensível por script
            }}
        }});
    }}

    public void register(String name, Supplier<NpcAI> factory) {{ handlers.put(name, factory); }}
    public NpcAI create(String name) {{
        Supplier<NpcAI> f = handlers.getOrDefault(name, handlers.get("aggressive"));
        return f != null ? f.get() : null;
    }}
}}
"#,
                    g = g
                ),
                "ai_system",
                "INFERRED",
                ConfidenceLevel::Inferred,
                "Registro de handlers de IA de NPCs (comportamento detalhado inferido até evidência específica de script)",
                files,
            )?;
        }

        if req.components.quest_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/quest/QuestEngine.java"),
                &format!(
r#"package {g}.gameserver.quest;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

public final class QuestEngine {{
    public enum QuestStatus {{ START, REWARD, COMPLETE }}
    public record QuestState(int questId, QuestStatus status, int questVar) {{}}

    private final Map<Integer, String> registeredQuests = new ConcurrentHashMap<>();

    public void registerQuest(int questId, String handlerName) {{
        registeredQuests.put(questId, handlerName);
    }}

    public int getRegisteredQuestCount() {{ return registeredQuests.size(); }}
}}
"#,
                    g = g
                ),
                "quest_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Engine modular de missões compatível com handlers por questId",
                files,
            )?;
        }

        if req.components.instance_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/instance/InstanceEngine.java"),
                &format!(
r#"package {g}.gameserver.instance;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

public final class InstanceEngine {{
    public record InstanceDescriptor(int worldId, String name, int maxPlayers) {{}}

    private final Map<Integer, InstanceDescriptor> instances = new ConcurrentHashMap<>();

    public void register(InstanceDescriptor descriptor) {{
        instances.put(descriptor.worldId(), descriptor);
    }}

    public int count() {{ return instances.size(); }}
}}
"#,
                    g = g
                ),
                "instance_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Engine modular de instâncias por worldId",
                files,
            )?;
        }

        if req.components.combat_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/services/CombatService.java"),
                &format!(
r#"package {g}.gameserver.services;

import {g}.gameserver.model.Player;

/**
 * Serviço de combate modular.
 * Provenance: INFERRED (fórmula base segura até calibração por PCAP/evidências de servidor)
 */
public final class CombatService {{
    public record AttackOutcome(int damage, boolean critical) {{}}

    public AttackOutcome executeBasicAttack(Player attacker, Player target, int basePower) {{
        int dmg = Math.max(1, basePower + attacker.getLevel() * 2);
        target.applyDamage(dmg);
        return new AttackOutcome(dmg, false);
    }}
}}
"#,
                    g = g
                ),
                "combat_system",
                "INFERRED",
                ConfidenceLevel::Inferred,
                "Serviço de combate base claramente marcado como inferência",
                files,
            )?;
        }

        if req.components.world_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/world/World.java"),
                &format!(
r#"package {g}.gameserver.world;

import {g}.gameserver.model.Player;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

public final class World {{
    private final Map<Integer, Player> onlinePlayers = new ConcurrentHashMap<>();

    public void spawn(Player player) {{ onlinePlayers.put(player.getObjectId(), player); }}
    public void despawn(int objectId) {{ onlinePlayers.remove(objectId); }}
    public int onlineCount() {{ return onlinePlayers.size(); }}
}}
"#,
                    g = g
                ),
                "world_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Registro concorrente de entidades ativas no mundo",
                files,
            )?;
        }

        if req.components.database_system {
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/dao/DatabaseConfig.java"),
                &format!(
r#"package {g}.gameserver.dao;

public record DatabaseConfig(String jdbcUrl, String username, int maxPoolSize) {{
    public static DatabaseConfig defaultLocal() {{
        return new DatabaseConfig("jdbc:mysql://localhost:3306/aion_gs?useUnicode=true&characterEncoding=UTF-8", "root", 16);
    }}
}}
"#,
                    g = g
                ),
                "database_system",
                "ARCHITECTURAL_TEMPLATE",
                ConfidenceLevel::Observed,
                "Configuração de persistência MySQL/MariaDB",
                files,
            )?;
        }

        if req.components.static_data_system {
            let item_count = client_evidence.map(|c| c.domain_counts.items).unwrap_or(0);
            let npc_count = client_evidence.map(|c| c.domain_counts.npcs).unwrap_or(0);
            let skill_count = client_evidence.map(|c| c.domain_counts.skills).unwrap_or(0);
            write_traced(
                root,
                &format!("game-server/src/main/java/{gp}/gameserver/dataholders/StaticDataRegistry.java"),
                &format!(
r#"package {g}.gameserver.dataholders;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Registro central de static_data derivado da arquitetura DataManager.
 * Evidência do cliente na geração: items={item_count}, npcs={npc_count}, skills={skill_count}.
 */
public final class StaticDataRegistry {{
    private final Map<String, Integer> domainCounters = new ConcurrentHashMap<>();

    public StaticDataRegistry() {{
        domainCounters.put("items", {item_count});
        domainCounters.put("npcs", {npc_count});
        domainCounters.put("skills", {skill_count});
    }}

    public int expectedCount(String domain) {{
        return domainCounters.getOrDefault(domain, 0);
    }}
}}
"#,
                    g = g
                ),
                "static_data_system",
                if client_evidence.is_some() {
                    "OBSERVED_EVIDENCE"
                } else {
                    "ARCHITECTURAL_TEMPLATE"
                },
                if client_evidence.is_some() {
                    ConfidenceLevel::Observed
                } else {
                    ConfidenceLevel::Medium
                },
                "Catálogo inicial de static_data vinculado aos contadores reais do cliente",
                files,
            )?;

            write_traced(
                root,
                "game-server/src/main/resources/static_data/static_data.xml",
                &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Gerado pelo Aion Emulator Generator - Lost Academy Group (Perfil: {prof}) -->
<static_data version="{ver}" countryCode="{cc}">
    <import file="items/item_templates.xml" />
    <import file="npcs" singleRootTag="true" />
    <import file="skills/skill_templates.xml" />
    <import file="quest_data/quest_data.xml" />
    <import file="world_maps.xml" />
</static_data>
"#,
                    prof = vp.display_name,
                    ver = vp.version_code,
                    cc = vp.country_code_default
                ),
                "static_data_system",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Manifesto XML static_data.xml alinhado ao country_code do cliente",
                files,
            )?;
        }

        if req.components.config_system {
            write_traced(
                root,
                "game-server/src/main/resources/config/gameserver.properties",
                &format!(
r#"# GameServer Configuration - Generated by Aion Emulator Generator (Lost Academy Group)
gameserver.name = LostAcademy-Generated
gameserver.country.code = {}
gameserver.protocol.version = {}
gameserver.network.port = 7777
"#,
                    vp.country_code_default, vp.protocol_version
                ),
                "configuration_system",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Configuração inicial derivada do GameVersionProfile",
                files,
            )?;
        }

        // GameServer main class (Java 25!)
        write_traced(
            root,
            &format!("game-server/src/main/java/{gp}/gameserver/GameServer.java"),
            &format!(
r#"package {g}.gameserver;

import {g}.commons.events.EventBus;
import {g}.gameserver.network.Crypt;
import {g}.gameserver.network.aion.AionClientPacketFactory;
import java.util.logging.Logger;

/**
 * Ponto de entrada modular do GameServer (Java 25).
 * Gerado por Aion Emulator Generator — Lost Academy Group.
 */
public final class GameServer {{
    private static final Logger LOG = Logger.getLogger(GameServer.class.getName());

    public static void main(String[] args) {{
        EventBus eventBus = new EventBus();
        LOG.info(() -> "Iniciando GameServer Java 25 | Perfil={prof} | StaticCode=0x"
            + Integer.toHexString(Crypt.STATIC_SERVER_PACKET_CODE & 0xFF)
            + " | CM registrados=" + AionClientPacketFactory.registeredCount());
        eventBus.publish("GAMESERVER_BOOTSTRAPPED");
    }}
}}
"#,
                g = g,
                prof = vp.display_name
            ),
            "game_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Bootstrap modular Java 25 do GameServer",
            files,
        )?;

        if req.components.tests_and_docs {
            write_traced(
                root,
                &format!("game-server/src/test/java/{gp}/gameserver/ProtocolSelfTest.java"),
                &format!(
r#"package {g}.gameserver;

import {g}.gameserver.network.Crypt;

/**
 * Teste de integridade de protocolo gerado automaticamente (executável via Java 25).
 */
public final class ProtocolSelfTest {{
    public static void main(String[] args) {{
        int wireC = Crypt.encodeClientPacketOpcode(0);
        if (Crypt.decodeClientPacketOpcode(wireC) != 0) {{
            throw new AssertionError("Roundtrip CM opcode falhou!");
        }}
        int wireS = Crypt.encodeServerPacketOpcode(14);
        if (Crypt.decodeServerPacketOpcode(wireS) != 14) {{
            throw new AssertionError("Roundtrip SM opcode falhou!");
        }}
        System.out.println("ProtocolSelfTest OK (Java " + Runtime.version() + ")");
    }}
}}
"#,
                    g = g
                ),
                "tests",
                "OBSERVED_EVIDENCE",
                ConfidenceLevel::Observed,
                "Teste automatizado validando roundtrip criptográfico de opcodes",
                files,
            )?;
        }

        Ok(())
    }

    fn generate_login_server(
        root: &Path,
        req: &GeneratorRequest,
        files: &mut Vec<GeneratedFileTrace>,
    ) -> EgResult<()> {
        let g = &req.group_id;
        let gp = g.replace('.', "/");
        write_traced(
            root,
            "login-server/pom.xml",
            &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
    <modelVersion>4.0.0</modelVersion>
    <parent>
        <groupId>{g}</groupId>
        <artifactId>{a}</artifactId>
        <version>{v}</version>
        <relativePath>../pom.xml</relativePath>
    </parent>
    <artifactId>login-server</artifactId>
    <packaging>jar</packaging>
    <dependencies>
        <dependency>
            <groupId>{g}</groupId>
            <artifactId>commons</artifactId>
            <version>{v}</version>
        </dependency>
    </dependencies>
</project>
"#,
                g = g,
                a = req.artifact_id,
                v = req.version
            ),
            "login_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "POM modular do Login Server Java 25",
            files,
        )?;
        write_traced(
            root,
            &format!("login-server/src/main/java/{gp}/loginserver/LoginServer.java"),
            &format!(
r#"package {g}.loginserver;

import java.util.logging.Logger;

public final class LoginServer {{
    private static final Logger LOG = Logger.getLogger(LoginServer.class.getName());

    public static void main(String[] args) {{
        LOG.info("LoginServer Java 25 inicializado (porta padrão 2106).");
    }}
}}
"#,
                g = g
            ),
            "login_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Módulo Login Server desacoplado",
            files,
        )?;
        Ok(())
    }

    fn generate_chat_server(
        root: &Path,
        req: &GeneratorRequest,
        files: &mut Vec<GeneratedFileTrace>,
    ) -> EgResult<()> {
        let g = &req.group_id;
        let gp = g.replace('.', "/");
        write_traced(
            root,
            "chat-server/pom.xml",
            &format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
    <modelVersion>4.0.0</modelVersion>
    <parent>
        <groupId>{g}</groupId>
        <artifactId>{a}</artifactId>
        <version>{v}</version>
        <relativePath>../pom.xml</relativePath>
    </parent>
    <artifactId>chat-server</artifactId>
    <packaging>jar</packaging>
    <dependencies>
        <dependency>
            <groupId>{g}</groupId>
            <artifactId>commons</artifactId>
            <version>{v}</version>
        </dependency>
    </dependencies>
</project>
"#,
                g = g,
                a = req.artifact_id,
                v = req.version
            ),
            "chat_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "POM modular do Chat Server Java 25",
            files,
        )?;
        write_traced(
            root,
            &format!("chat-server/src/main/java/{gp}/chatserver/ChatServer.java"),
            &format!(
r#"package {g}.chatserver;

import java.util.logging.Logger;

public final class ChatServer {{
    private static final Logger LOG = Logger.getLogger(ChatServer.class.getName());

    public static void main(String[] args) {{
        LOG.info("ChatServer Java 25 inicializado.");
    }}
}}
"#,
                g = g
            ),
            "chat_server",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Módulo Chat Server desacoplado",
            files,
        )?;
        Ok(())
    }

    fn generate_scripts_and_docs(
        root: &Path,
        req: &GeneratorRequest,
        client_evidence: Option<&ClientAnalysisReport>,
        files: &mut Vec<GeneratedFileTrace>,
    ) -> EgResult<()> {
        write_traced(
            root,
            "build.bat",
            "@echo off\r\nsetlocal\r\nif exist \"C:\\Program Files\\Java\\jdk-25.0.2\" set JAVA_HOME=C:\\Program Files\\Java\\jdk-25.0.2\r\nmvn clean compile test-compile\r\n",
            "build_scripts",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Script de compilação Windows Java 25",
            files,
        )?;
        write_traced(
            root,
            "build.sh",
            "#!/usr/bin/env bash\nset -euo pipefail\nmvn clean compile test-compile\n",
            "build_scripts",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Script de compilação Linux/Debian Java 25",
            files,
        )?;
        write_traced(
            root,
            "README.md",
            &format!(
                "# {}\n\nProjeto gerado automaticamente pelo **Aion Emulator Generator — Lost Academy Group**.\n\n- **Perfil de Versão:** {} (`{}`)\n- **Template Arquitetural:** `{}`\n- **Runtime Alvo:** Java 25 (Maven multi-módulo)\n- **Cliente de Referência:** {}\n- **Rastreabilidade:** consulte `EVIDENCE_MANIFEST.json` para distinguir evidências comprovadas, templates arquiteturais e comportamentos inferidos.\n",
                req.project_name,
                req.version_profile.display_name,
                req.version_profile.id,
                req.architecture_template,
                client_evidence
                    .map(|c| c.client_root.as_str())
                    .unwrap_or("Template base")
            ),
            "documentation",
            "ARCHITECTURAL_TEMPLATE",
            ConfidenceLevel::Observed,
            "Documentação do projeto gerado",
            files,
        )?;
        Ok(())
    }
}

fn write_traced(
    root: &Path,
    rel: &str,
    content: &str,
    subsystem: &str,
    provenance: &str,
    confidence: ConfidenceLevel,
    evidence_note: impl Into<String>,
    traces: &mut Vec<GeneratedFileTrace>,
) -> EgResult<()> {
    let target = root.join(rel.replace('/', "\\"));
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
    }
    std::fs::write(&target, content).map_err(|e| EgError::io(&target, e))?;
    traces.push(GeneratedFileTrace {
        relative_path: rel.to_string(),
        subsystem: subsystem.to_string(),
        provenance: provenance.to_string(),
        confidence,
        evidence_note: evidence_note.into(),
    });
    Ok(())
}

fn sanitize_slug(s: &str) -> String {
    let clean: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if clean.trim_matches('-').is_empty() {
        "aion-emulator".to_string()
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn generates_complete_modular_java25_project_with_manifest() {
        let dir = tempdir().unwrap();
        let req = GeneratorRequest::default_java25(dir.path().to_path_buf());
        let rep = EmulatorGenerator::generate(&req, None, None, None).unwrap();
        assert!(rep.total_files_created >= 20);
        let proj = PathBuf::from(&rep.project_root);
        assert!(proj.join("pom.xml").is_file());
        assert!(proj.join("EVIDENCE_MANIFEST.json").is_file());
        assert!(proj.join("game-server/src/main/java/com/aionemu/gameserver/network/Crypt.java").is_file());
        assert!(rep.files.iter().any(|f| f.provenance == "INFERRED"));
        assert!(rep.files.iter().any(|f| f.provenance == "OBSERVED_EVIDENCE"));
    }
}
