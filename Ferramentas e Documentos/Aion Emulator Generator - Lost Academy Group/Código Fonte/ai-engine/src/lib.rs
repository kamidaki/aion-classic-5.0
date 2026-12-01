use chrono::Utc;
use eg_core::{
    AiTriggerCandidate, AiTriggerKind, AppLogger, EgError, EgResult, GeminiSettings,
    StagedAiProposal, StagedProposalStatus, TaskCancellation, TaskHandle, mask_secret,
    redact_secrets, sha256_bytes,
};
use eg_database::{AiCacheRecord, Database};
use eg_emulator_analyzer::parse_java_source;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AiTaskKind {
    InterpretDiff,
    AnalyzeUnknownStructure,
    ExplainBehavior,
    SuggestImplementation,
    GenerateJavaClass,
    GeneratePacketCmSm,
    GenerateNpcAi,
    GenerateQuestScript,
    ReviewCorrection,
    AnalyzeCompileError,
    SuggestArchitecture,
}

impl AiTaskKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InterpretDiff => "INTERPRET_DIFF",
            Self::AnalyzeUnknownStructure => "ANALYZE_UNKNOWN_STRUCTURE",
            Self::ExplainBehavior => "EXPLAIN_BEHAVIOR",
            Self::SuggestImplementation => "SUGGEST_IMPLEMENTATION",
            Self::GenerateJavaClass => "GENERATE_JAVA_CLASS",
            Self::GeneratePacketCmSm => "GENERATE_PACKET_CM_SM",
            Self::GenerateNpcAi => "GENERATE_NPC_AI",
            Self::GenerateQuestScript => "GENERATE_QUEST_SCRIPT",
            Self::ReviewCorrection => "REVIEW_CORRECTION",
            Self::AnalyzeCompileError => "ANALYZE_COMPILE_ERROR",
            Self::SuggestArchitecture => "SUGGEST_ARCHITECTURE",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub task_kind: AiTaskKind,
    pub prompt: String,
    pub evidence_context: String,
    pub bypass_cache: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiValidationResult {
    pub passed: bool,
    pub java_blocks_checked: usize,
    pub xml_blocks_checked: usize,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub model: String,
    pub offline_fallback: bool,
    pub cache_hit: bool,
    pub content: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub estimated_cost_usd: f64,
    pub validation: AiValidationResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiHealthStatus {
    pub configured: bool,
    pub masked_key: String,
    pub model: String,
    pub base_url: String,
    pub daily_cost_usd: f64,
    pub max_daily_cost_usd: f64,
    #[serde(default)]
    pub daily_calls_used: usize,
    #[serde(default)]
    pub max_daily_calls: usize,
    #[serde(default)]
    pub autonomous_enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AutonomousAgentRunReport {
    pub triggers_evaluated: usize,
    pub proposals_reused_from_cache: usize,
    pub proposals_generated_live: usize,
    pub proposals_failed_validation: usize,
    pub skipped_due_to_budget_or_offline: usize,
    pub total_cost_usd: f64,
    pub proposals: Vec<StagedAiProposal>,
    pub notes: Vec<String>,
}

pub struct GeminiClient {
    settings: GeminiSettings,
    db: Database,
    logger: AppLogger,
}

impl GeminiClient {
    pub fn new(settings: GeminiSettings, db: Database, logger: AppLogger) -> Self {
        Self {
            settings,
            db,
            logger,
        }
    }

    pub fn api_key_from_env() -> Option<String> {
        eg_core::get_env_var("GEMINI_API_KEY")
    }

    /// Lightweight live connectivity verification (`GET /models/{model}`) without spending tokens.
    pub async fn test_connection(&self, cancel: Option<&TaskCancellation>) -> EgResult<String> {
        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }
        let Some(api_key) = Self::api_key_from_env() else {
            return Err(EgError::Ai(
                "GEMINI_API_KEY não encontrada no .env nem nas variáveis do sistema (modo offline).".into(),
            ));
        };
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.settings.timeout_seconds.min(20)))
            .build()
            .map_err(|e| EgError::Ai(format!("Falha ao construir cliente HTTP: {e}")))?;

        let mut active_model = self.settings.model.clone();
        let url = format!(
            "{}/models/{}",
            self.settings.api_base_url.trim_end_matches('/'),
            active_model
        );

        let mut resp = client
            .get(&url)
            .header("x-goog-api-key", &api_key)
            .send()
            .await
            .map_err(|e| EgError::Ai(format!("Falha de rede ao consultar Gemini: {}", redact_secrets(&e.to_string()))))?;

        if resp.status().as_u16() == 404 {
            let err_txt = resp.text().await.unwrap_or_default();
            let tried = vec![active_model.clone()];
            if let Some(fallback_model) =
                discover_fallback_gemini_model(&client, &self.settings.api_base_url, &api_key, &err_txt, &tried).await
            {
                active_model = fallback_model;
                let retry_url = format!(
                    "{}/models/{}",
                    self.settings.api_base_url.trim_end_matches('/'),
                    active_model
                );
                resp = client
                    .get(&retry_url)
                    .header("x-goog-api-key", &api_key)
                    .send()
                    .await
                    .map_err(|e| EgError::Ai(format!("Falha de rede ao consultar Gemini: {}", redact_secrets(&e.to_string()))))?;
            } else {
                return Err(EgError::Ai(format!(
                    "Gemini respondeu HTTP 404 — {}",
                    redact_secrets(&err_txt).chars().take(240).collect::<String>()
                )));
            }
        }

        let status = resp.status();
        if status.is_success() {
            let body: serde_json::Value = resp.json().await.unwrap_or_default();
            let display = body["displayName"]
                .as_str()
                .unwrap_or(&active_model);
            let msg = format!(
                "Conexão Gemini ONLINE verificada (HTTP 200 | modelo: {} [{}] | chave: {})",
                display,
                active_model,
                mask_secret(&api_key)
            );
            self.logger.info("AI", &msg);
            Ok(msg)
        } else {
            let err_body = redact_secrets(&resp.text().await.unwrap_or_default());
            Err(EgError::Ai(format!(
                "Gemini respondeu HTTP {} — {}",
                status.as_u16(),
                err_body.chars().take(240).collect::<String>()
            )))
        }
    }

    pub fn health(&self) -> AiHealthStatus {
        let key_opt = Self::api_key_from_env();
        let (daily_calls, daily_cost) = self.db.get_ai_daily_usage().unwrap_or((0, 0.0));
        AiHealthStatus {
            configured: key_opt.is_some(),
            masked_key: key_opt
                .as_deref()
                .map(mask_secret)
                .unwrap_or_else(|| "(modo offline — sem chave)".to_string()),
            model: self.settings.model.clone(),
            base_url: self.settings.api_base_url.clone(),
            daily_cost_usd: daily_cost,
            max_daily_cost_usd: self.settings.max_daily_cost_usd,
            daily_calls_used: daily_calls,
            max_daily_calls: self.settings.autonomous_max_daily_calls as usize,
            autonomous_enabled: self.settings.autonomous_agent_enabled,
        }
    }

    /// Executes an evidence-grounded Gemini AI request with:
    /// - Offline fallback when GEMINI_API_KEY is absent
    /// - Strict context truncation & secret redaction
    /// - Daily cost budget guard
    /// - SQLite response cache
    /// - Retry with exponential backoff & cancellation support
    /// - Post-generation Java 25 AST + XML structural validation!
    pub async fn execute(
        &self,
        req: &AiRequest,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<AiResponse> {
        let safe_prompt = redact_secrets(&req.prompt);
        let safe_ctx = truncate_context(
            &redact_secrets(&req.evidence_context),
            self.settings.max_context_chars,
        );

        // Offline graceful fallback when no API key is set
        let Some(api_key) = Self::api_key_from_env() else {
            let offline_msg = build_offline_response(req.task_kind, &safe_prompt, &safe_ctx);
            let validation = validate_ai_output(&offline_msg);
            return Ok(AiResponse {
                model: "offline-local-analyzer".to_string(),
                offline_fallback: true,
                cache_hit: false,
                content: offline_msg,
                prompt_tokens: 0,
                completion_tokens: 0,
                estimated_cost_usd: 0.0,
                validation,
            });
        };

        let cache_key = sha256_bytes(
            format!(
                "{}|{}|{}|{}",
                self.settings.model,
                req.task_kind.as_str(),
                safe_prompt,
                safe_ctx
            )
            .as_bytes(),
        );

        // Cache lookup
        if self.settings.cache_enabled && !req.bypass_cache {
            if let Some(hit) = self.db.get_ai_cache(&cache_key)? {
                let validation = validate_ai_output(&hit.response_text);
                self.logger.info(
                    "AI",
                    format!("Cache hit Gemini para {} ({})", req.task_kind.as_str(), &cache_key[..10]),
                );
                return Ok(AiResponse {
                    model: hit.model,
                    offline_fallback: false,
                    cache_hit: true,
                    content: hit.response_text,
                    prompt_tokens: hit.prompt_tokens,
                    completion_tokens: hit.completion_tokens,
                    estimated_cost_usd: hit.estimated_cost_usd,
                    validation,
                });
            }
        }

        // Daily cost guard
        let daily_cost = self.db.ai_daily_cost_usd().unwrap_or(0.0);
        if self.settings.max_daily_cost_usd > 0.0 && daily_cost >= self.settings.max_daily_cost_usd {
            return Err(EgError::Ai(format!(
                "Limite diário de custo Gemini atingido (${daily_cost:.4} / ${:.2}). Ajuste GEMINI_MAX_DAILY_COST_USD ou use modo offline.",
                self.settings.max_daily_cost_usd
            )));
        }

        let system_instruction = "Você é o assistente técnico do Aion Emulator Generator (Lost Academy Group). \
REGRA CRÍTICA: Você NÃO é a fonte primária da verdade. Use EXCLUSIVAMENTE as evidências reais do cliente e do emulador fornecidas no contexto. \
NUNCA invente opcodes, campos de pacotes, nomes de métodos ou estruturas inexistentes. \
Sempre separe fatos observados ([OBSERVED]) de hipóteses/inferências ([INFERRED]) e sinalize claramente evidências ausentes.";

        let combined_user_text = format!(
            "Tarefa: {}\n\nSolicitação:\n{}\n\nEvidências Reais (Cliente / Emulador / Ghidra):\n{}",
            req.task_kind.as_str(),
            safe_prompt,
            safe_ctx
        );

        let mut active_model = self.settings.model.clone();
        let mut tried_models: Vec<String> = vec![active_model.clone()];
        let body = serde_json::json!({
            "system_instruction": {
                "parts": [{ "text": system_instruction }]
            },
            "contents": [{
                "role": "user",
                "parts": [{ "text": combined_user_text }]
            }],
            "generationConfig": {
                "temperature": 0.2,
                "maxOutputTokens": 4096
            }
        });

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.settings.timeout_seconds))
            .build()
            .map_err(|e| EgError::Ai(format!("Falha ao construir cliente HTTP: {e}")))?;

        let mut attempt = 0u32;
        let max_attempts = (self.settings.max_retries + 3).max(4);
        let mut last_err = String::new();

        while attempt < max_attempts {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            attempt += 1;

            let url = format!(
                "{}/models/{}:generateContent",
                self.settings.api_base_url.trim_end_matches('/'),
                active_model
            );

            let resp = client
                .post(&url)
                .header("x-goog-api-key", &api_key)
                .header("content-type", "application/json")
                .json(&body)
                .send()
                .await;

            match resp {
                Ok(r) if r.status().is_success() => {
                    let json: serde_json::Value = r
                        .json()
                        .await
                        .map_err(|e| EgError::Ai(format!("Resposta JSON Gemini inválida: {e}")))?;
                    let text = extract_gemini_text(&json);
                    let safe_text = redact_secrets(&text);
                    let prompt_tokens = json["usageMetadata"]["promptTokenCount"]
                        .as_u64()
                        .unwrap_or((combined_user_text.len() / 4) as u64);
                    let completion_tokens = json["usageMetadata"]["candidatesTokenCount"]
                        .as_u64()
                        .unwrap_or((safe_text.len() / 4) as u64);
                    let cost = estimate_cost_usd(prompt_tokens, completion_tokens);

                    let validation = validate_ai_output(&safe_text);
                    if self.settings.cache_enabled {
                        let _ = self.db.put_ai_cache(&AiCacheRecord {
                            prompt_hash: cache_key.clone(),
                            model: active_model.clone(),
                            response_text: safe_text.clone(),
                            prompt_tokens,
                            completion_tokens,
                            estimated_cost_usd: cost,
                            created_at: Utc::now(),
                        });
                    }
                    let _ = self.db.record_operation(
                        "AI",
                        req.task_kind.as_str(),
                        if validation.passed { "OK" } else { "WARN_VALIDATION" },
                        &format!(
                            "model={}, tokens={}/{}, cost=${:.5}, valid={}",
                            active_model,
                            prompt_tokens,
                            completion_tokens,
                            cost,
                            validation.passed
                        ),
                    );
                    self.logger.info(
                        "AI",
                        format!(
                            "Gemini {} concluído (model={}, tokens={}/{}, valid={})",
                            req.task_kind.as_str(),
                            active_model,
                            prompt_tokens,
                            completion_tokens,
                            validation.passed
                        ),
                    );
                    return Ok(AiResponse {
                        model: active_model,
                        offline_fallback: false,
                        cache_hit: false,
                        content: safe_text,
                        prompt_tokens,
                        completion_tokens,
                        estimated_cost_usd: cost,
                        validation,
                    });
                }
                Ok(r) => {
                    let status = r.status();
                    let err_body = redact_secrets(&r.text().await.unwrap_or_default());
                    if matches!(status.as_u16(), 404 | 429 | 503) {
                        if let Some(fb) = discover_fallback_gemini_model(
                            &client,
                            &self.settings.api_base_url,
                            &api_key,
                            &err_body,
                            &tried_models,
                        )
                        .await
                        {
                            self.logger.warn(
                                "AI",
                                format!(
                                    "Modelo '{}' retornou HTTP {}; alternando automaticamente para '{}'",
                                    active_model,
                                    status.as_u16(),
                                    fb
                                ),
                            );
                            tried_models.push(fb.clone());
                            active_model = fb;
                            continue;
                        }
                    }
                    last_err = format!(
                        "HTTP {} — {}",
                        status.as_u16(),
                        err_body.chars().take(240).collect::<String>()
                    );
                    if !status.is_server_error() && status.as_u16() != 429 {
                        break;
                    }
                }
                Err(e) => {
                    last_err = redact_secrets(&e.to_string());
                }
            }

            if attempt < max_attempts {
                let backoff_ms = 500u64 * (1u64 << (attempt - 1).min(5));
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
            }
        }

        Err(EgError::Ai(format!(
            "Falha na chamada Gemini após {attempt} tentativa(s): {last_err}"
        )))
    }
}

async fn discover_fallback_gemini_model(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    err_body: &str,
    already_tried: &[String],
) -> Option<String> {
    // 1. Parse explicit model recommendation from Google's HTTP 404 message (e.g. `use models/gemini-3.8-flash`)
    for marker in ["use models/", "models/gemini-"] {
        if let Some(pos) = err_body.find(marker) {
            let rest = if marker.starts_with("use ") {
                &err_body[pos + "use models/".len()..]
            } else {
                &err_body[pos + "models/".len()..]
            };
            let cand: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
                .collect();
            if cand.starts_with("gemini-")
                && !already_tried.iter().any(|t| t == &cand)
                && !err_body.contains(&format!("This model models/{cand} is no longer"))
            {
                return Some(cand);
            }
        }
    }

    // 2. Query live `/v1beta/models` endpoint to find the next untried active Flash/Pro text model
    let list_url = format!("{}/models", base_url.trim_end_matches('/'));
    if let Ok(resp) = client
        .get(&list_url)
        .header("x-goog-api-key", api_key)
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = json["models"].as_array() {
                    let mut flash_candidates: Vec<String> = Vec::new();
                    for m in arr {
                        let supports_gen = m["supportedGenerationMethods"]
                            .as_array()
                            .map(|methods| {
                                methods
                                    .iter()
                                    .any(|v| v.as_str() == Some("generateContent"))
                            })
                            .unwrap_or(false);
                        if !supports_gen {
                            continue;
                        }
                        if let Some(full) = m["name"].as_str() {
                            let short = full.strip_prefix("models/").unwrap_or(full);
                            if short.contains("flash")
                                && !short.contains("exp")
                                && !short.contains("tts")
                                && !short.contains("image")
                                && !short.contains("audio")
                                && !already_tried.iter().any(|t| t == short)
                            {
                                flash_candidates.push(short.to_string());
                            }
                        }
                    }
                    flash_candidates.sort();
                    if let Some(best) = flash_candidates.pop() {
                        return Some(best);
                    }
                }
            }
        }
    }
    None
}

fn extract_gemini_text(json: &serde_json::Value) -> String {
    let mut out = String::new();
    if let Some(parts) = json["candidates"][0]["content"]["parts"].as_array() {
        for p in parts {
            if let Some(t) = p["text"].as_str() {
                out.push_str(t);
            }
        }
    }
    if out.is_empty() {
        "(Resposta vazia retornada pelo modelo Gemini)".to_string()
    } else {
        out
    }
}

fn estimate_cost_usd(prompt_tokens: u64, completion_tokens: u64) -> f64 {
    // Conservative Flash-tier pricing estimate ($0.15 / 1M input, $0.60 / 1M output)
    (prompt_tokens as f64 * 0.15 + completion_tokens as f64 * 0.60) / 1_000_000.0
}

fn truncate_context(ctx: &str, max_chars: usize) -> String {
    if ctx.len() <= max_chars {
        ctx.to_string()
    } else {
        let mut s: String = ctx.chars().take(max_chars).collect();
        s.push_str("\n[CONTEXT_TRUNCATED_BY_BUDGET]");
        s
    }
}

fn build_offline_response(kind: AiTaskKind, prompt: &str, ctx: &str) -> String {
    format!(
        "[MODO OFFLINE — GEMINI DESATIVADO]\n\
Tarefa solicitada: {}\n\
Resumo do pedido: {}\n\
Evidências locais recebidas: {} caracteres.\n\n\
A plataforma continua operando integralmente com os motores locais em Rust (Client Analyzer, Ghidra Engine, Java 25 AST Analyzer, Diff Engine, Protocol Engine, Static Data Engine, Correction Engine e Emulator Generator).\n\
Para habilitar assistência generativa, configure `GEMINI_API_KEY` no arquivo `.env` local (nunca versionado no Git).",
        kind.as_str(),
        prompt.chars().take(200).collect::<String>(),
        ctx.len()
    )
}

/// Validates Java and XML fenced code blocks produced by Gemini before presenting/applying.
pub fn validate_ai_output(text: &str) -> AiValidationResult {
    let mut java_checked = 0usize;
    let mut xml_checked = 0usize;
    let mut issues = Vec::new();

    let mut in_fence: Option<String> = None;
    let mut buf = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(lang) = trimmed.strip_prefix("```") {
            if in_fence.is_none() {
                in_fence = Some(lang.trim().to_ascii_lowercase());
                buf.clear();
            } else {
                let block_lang = in_fence.take().unwrap_or_default();
                if block_lang == "java" {
                    java_checked += 1;
                    match parse_java_source("AiGenerated.java", &buf) {
                        Ok(ast) if ast.syntax_error_count > 0 => {
                            issues.push(format!(
                                "Bloco Java #{java_checked} contém {} erro(s) sintático(s) no parser Java 25.",
                                ast.syntax_error_count
                            ));
                        }
                        Err(e) => issues.push(format!("Erro validando bloco Java #{java_checked}: {e}")),
                        _ => {}
                    }
                } else if block_lang == "xml" {
                    xml_checked += 1;
                    let mut reader = Reader::from_str(&buf);
                    let mut rbuf = Vec::new();
                    loop {
                        match reader.read_event_into(&mut rbuf) {
                            Ok(Event::Eof) => break,
                            Err(e) => {
                                issues.push(format!("Bloco XML #{xml_checked} malformado: {e}"));
                                break;
                            }
                            _ => {}
                        }
                        rbuf.clear();
                    }
                }
                buf.clear();
            }
        } else if in_fence.is_some() {
            buf.push_str(line);
            buf.push('\n');
        }
    }

    AiValidationResult {
        passed: issues.is_empty(),
        java_blocks_checked: java_checked,
        xml_blocks_checked: xml_checked,
        issues,
    }
}

/// Checks generated Java/code for dangerous APIs that an autonomous AI proposal MUST NEVER introduce.
pub fn scan_dangerous_java_apis(code: &str) -> Vec<String> {
    const BLOCKLIST: &[(&str, &str)] = &[
        ("Runtime.getRuntime", "Execução de processos do SO via Runtime.getRuntime"),
        ("ProcessBuilder", "Execução arbitrária de comandos via ProcessBuilder"),
        ("System.exit", "Encerramento abrupto da JVM via System.exit"),
        ("Files.delete", "Exclusão direta de arquivos via Files.delete"),
        ("FileOutputStream", "Escrita arbitrária de arquivos via FileOutputStream"),
        ("ScriptEngineManager", "Execução dinâmica de scripts via ScriptEngineManager"),
    ];
    let mut hits = Vec::new();
    for (needle, desc) in BLOCKLIST {
        if code.contains(needle) {
            hits.push(format!("API perigosa bloqueada: {needle} ({desc})"));
        }
    }
    hits
}

/// Returns true if a file path might contain secrets/credentials and MUST NEVER be sent to Gemini.
pub fn is_sensitive_config_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase().replace('\\', "/");
    lower.ends_with(".env")
        || lower.contains("/.env")
        || lower.ends_with(".properties")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("credential")
        || lower.contains("myls.")
        || lower.contains("mycs.")
        || lower.contains("mygs.")
}

/// Autonomous background Gemini Engineering Agent (Section 6).
/// Evaluates prioritized internal triggers, enforces pessimistic SQLite daily call/USD budgets,
/// scrubs secrets, validates generated code via tree-sitter Java 25 AST + XML + dangerous-API blocklist,
/// and stages reviewable proposals exclusively in `runtime/ai_staging/` — NEVER modifying the emulator directly.
pub struct AutonomousAiAgent {
    client: GeminiClient,
    settings: GeminiSettings,
    db: Database,
    logger: AppLogger,
}

impl AutonomousAiAgent {
    pub fn new(settings: GeminiSettings, db: Database, logger: AppLogger) -> Self {
        let client = GeminiClient::new(settings.clone(), db.clone(), logger.clone());
        Self {
            client,
            settings,
            db,
            logger,
        }
    }

    pub async fn run_autonomous_batch(
        &self,
        staging_root: &Path,
        candidates: &[AiTriggerCandidate],
        max_batch_calls: usize,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<AutonomousAgentRunReport> {
        let mut rep = AutonomousAgentRunReport::default();
        if !self.settings.autonomous_agent_enabled {
            rep.notes.push(
                "Agente autônomo Gemini está desativado nas configurações (autonomous_agent_enabled=false)."
                    .into(),
            );
            return Ok(rep);
        }
        if candidates.is_empty() {
            rep.notes
                .push("Nenhum gatilho pendente qualificado para acionamento autônomo do Gemini.".into());
            return Ok(rep);
        }

        std::fs::create_dir_all(staging_root).map_err(|e| EgError::io(staging_root, e))?;

        // Sort candidates by priority ascending (1 = highest) and filter sensitive paths
        let mut ordered: Vec<&AiTriggerCandidate> = candidates
            .iter()
            .filter(|c| !is_sensitive_config_path(&c.target_relative_path))
            .collect();
        ordered.sort_by_key(|c| c.priority);

        let batch_cap = max_batch_calls
            .min(self.settings.autonomous_max_daily_calls as usize)
            .max(1);
        let online = GeminiClient::api_key_from_env().is_some();
        let total = ordered.len().min(batch_cap);
        let mut live_calls_this_run = 0usize;

        for (idx, cand) in ordered.into_iter().take(batch_cap).enumerate() {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            rep.triggers_evaluated += 1;

            if let Some(t) = task {
                t.update(
                    "Agente Autônomo Gemini avaliando gatilhos",
                    idx + 1,
                    total.max(1),
                    0,
                    0,
                    format!("[{}] {}", cand.kind.as_str(), cand.symbol),
                );
            }

            let scrubbed_evidence = redact_secrets(&truncate_context(
                &cand.evidence_bundle,
                self.settings.max_context_chars.min(20_000),
            ));
            let scrubbed_existing = cand
                .existing_code_snippet
                .as_deref()
                .map(|s| redact_secrets(&truncate_context(s, 4_000)));

            let prompt_hash = sha256_bytes(
                format!(
                    "auto-v2|{}|{}|{}|{}|{}",
                    self.settings.model,
                    cand.kind.as_str(),
                    cand.target_relative_path,
                    cand.symbol,
                    scrubbed_evidence
                )
                .as_bytes(),
            );

            // 1. Deduplicate via persisted staged proposals cache (zero redundant API spend!)
            if let Ok(Some(existing)) = self.db.get_staged_ai_proposal_by_hash(&prompt_hash) {
                if !matches!(existing.status, StagedProposalStatus::Stale) {
                    rep.proposals_reused_from_cache += 1;
                    rep.proposals.push(existing);
                    continue;
                }
            }

            if !online {
                rep.skipped_due_to_budget_or_offline += 1;
                rep.notes.push(format!(
                    "Gatilho '{}' pulado (modo offline — GEMINI_API_KEY não ativa).",
                    cand.symbol
                ));
                continue;
            }

            if live_calls_this_run >= batch_cap {
                rep.skipped_due_to_budget_or_offline += 1;
                continue;
            }

            // 2. Pessimistic SQLite daily call + USD budget slot reservation
            let est_call_cost = 0.005; // conservative flash reservation
            let reserved = self.db.reserve_ai_budget_slot(
                self.settings.autonomous_max_daily_calls as usize,
                self.settings.max_daily_cost_usd,
                est_call_cost,
            )?;
            if !reserved {
                rep.skipped_due_to_budget_or_offline += 1;
                rep.notes.push(format!(
                    "Orçamento diário do Agente Autônomo atingido (máx {} chamadas / ${:.2}).",
                    self.settings.autonomous_max_daily_calls, self.settings.max_daily_cost_usd
                ));
                break;
            }

            let task_kind = match cand.kind {
                AiTriggerKind::NewGhidraPacketDiscovered
                | AiTriggerKind::PacketStructureReconstructed => AiTaskKind::GeneratePacketCmSm,
                AiTriggerKind::MissingJavaImplementation => AiTaskKind::GenerateJavaClass,
                AiTriggerKind::ConfirmedClientEmulatorDivergence => AiTaskKind::InterpretDiff,
                AiTriggerKind::IncompleteClassOrStub => AiTaskKind::SuggestImplementation,
                AiTriggerKind::UnreconstructedPacketFlow => AiTaskKind::ExplainBehavior,
                AiTriggerKind::VersionAdaptationNeeded => AiTaskKind::ReviewCorrection,
            };

            let mut prompt = format!(
                "Gatilho Autônomo: {} ({})\n\
Alvo no emulador: `{}` (símbolo `{}`)\n\
Título: {}\n\n\
Responda EM PORTUGUÊS com exatamente 3 seções claras:\n\
1. `RESUMO_LEIGO:` (1-2 frases simples explicando o impacto real no jogo para não-programadores)\n\
2. `ANALISE_TECNICA:` (justificativa técnica estritamente baseada nas evidências fornecidas; marque qualquer suposição como [INFERRED])\n\
3. Se houver evidência suficiente para propor código seguro Java 25 ou XML para `{}`, inclua EXATAMENTE UM bloco ```java ... ``` ou ```xml ... ``` completo e compilável, SEM usar Runtime/ProcessBuilder/System.exit/Files.delete. Se faltar evidência, NÃO invente campos — explique o que falta coletar.",
                cand.kind.label_pt(),
                cand.kind.as_str(),
                cand.target_relative_path,
                cand.symbol,
                cand.title,
                cand.target_relative_path
            );
            if let Some(ref existing_code) = scrubbed_existing {
                prompt.push_str(&format!(
                    "\n\nTrecho atual no emulador (`{}`):\n```java\n{}\n```",
                    cand.target_relative_path, existing_code
                ));
            }

            let ai_res = self
                .client
                .execute(
                    &AiRequest {
                        task_kind,
                        prompt,
                        evidence_context: scrubbed_evidence,
                        bypass_cache: false,
                    },
                    cancel,
                )
                .await;

            match ai_res {
                Ok(resp) => {
                    live_calls_this_run += 1;
                    let _ = self
                        .db
                        .reconcile_ai_budget_cost(est_call_cost, resp.estimated_cost_usd);
                    rep.total_cost_usd += resp.estimated_cost_usd;

                    let (layman_explanation, technical_rationale) =
                        parse_autonomous_sections(&resp.content, &cand.title);
                    let proposed_code = extract_first_code_block(&resp.content);

                    let mut validation_issues = resp.validation.issues.clone();
                    if let Some(ref code) = proposed_code {
                        validation_issues.extend(scan_dangerous_java_apis(code));
                    }

                    let status = if !resp.validation.passed
                        || validation_issues
                            .iter()
                            .any(|i| i.contains("API perigosa") || i.contains("erro(s) sintático"))
                    {
                        rep.proposals_failed_validation += 1;
                        StagedProposalStatus::ValidationFailed
                    } else if !validation_issues.is_empty() {
                        rep.proposals_generated_live += 1;
                        StagedProposalStatus::ValidationWarnings
                    } else {
                        rep.proposals_generated_live += 1;
                        StagedProposalStatus::ValidatedReady
                    };

                    let proposal_id = format!("ai-{}", &Uuid::new_v4().simple().to_string()[..12]);
                    let prop_dir = staging_root.join(&proposal_id);
                    std::fs::create_dir_all(&prop_dir).map_err(|e| EgError::io(&prop_dir, e))?;

                    let staging_file_path = if let Some(ref code) = proposed_code {
                        let ext = if cand
                            .target_relative_path
                            .to_ascii_lowercase()
                            .ends_with(".xml")
                        {
                            "xml"
                        } else {
                            "java"
                        };
                        let code_path = prop_dir.join(format!("proposed.{ext}"));
                        std::fs::write(&code_path, code).map_err(|e| EgError::io(&code_path, e))?;
                        code_path.display().to_string()
                    } else {
                        prop_dir.join("proposal.json").display().to_string()
                    };

                    let staged = StagedAiProposal {
                        proposal_id: proposal_id.clone(),
                        prompt_hash,
                        trigger_kind: cand.kind,
                        title: cand.title.clone(),
                        layman_explanation,
                        technical_rationale,
                        target_relative_path: cand.target_relative_path.clone(),
                        staging_file_path,
                        proposed_code,
                        raw_ai_response: resp.content,
                        model: resp.model,
                        status,
                        validation_issues,
                        estimated_cost_usd: resp.estimated_cost_usd,
                        cache_hit: resp.cache_hit,
                        created_at: Utc::now(),
                    };

                    let meta_path = prop_dir.join("proposal.json");
                    let _ = std::fs::write(&meta_path, serde_json::to_string_pretty(&staged)?);
                    self.db.upsert_staged_ai_proposal(&staged)?;
                    self.logger.info(
                        "AI_AGENT",
                        format!(
                            "Proposta autônoma '{}' staged em {} (status={}, custo=${:.5})",
                            staged.title,
                            prop_dir.display(),
                            staged.status.as_str(),
                            staged.estimated_cost_usd
                        ),
                    );
                    rep.proposals.push(staged);
                }
                Err(EgError::Cancelled) => return Err(EgError::Cancelled),
                Err(e) => {
                    let _ = self.db.reconcile_ai_budget_cost(est_call_cost, 0.0);
                    let msg = format!("Agente Gemini falhou no gatilho '{}': {e}", cand.symbol);
                    self.logger.warn("AI_AGENT", &msg);
                    rep.notes.push(msg);
                }
            }
        }

        Ok(rep)
    }
}

fn extract_first_code_block(text: &str) -> Option<String> {
    let mut in_fence = false;
    let mut buf = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if !in_fence {
                let lang = trimmed.trim_start_matches("```").trim().to_ascii_lowercase();
                if lang == "java" || lang == "xml" || lang.is_empty() {
                    in_fence = true;
                    buf.clear();
                }
            } else {
                let trimmed_code = buf.trim();
                if !trimmed_code.is_empty() {
                    return Some(format!("{trimmed_code}\n"));
                }
                in_fence = false;
            }
        } else if in_fence {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    None
}

fn parse_autonomous_sections(text: &str, fallback_title: &str) -> (String, String) {
    let mut layman = String::new();
    let mut tech = String::new();
    let mut section = 0u8; // 1 = layman, 2 = tech
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            break;
        }
        let up = t.to_ascii_uppercase();
        if up.contains("RESUMO_LEIGO") {
            section = 1;
            if let Some((_, rest)) = t.split_once(':') {
                let r = rest.trim().trim_matches('*').trim();
                if !r.is_empty() {
                    layman.push_str(r);
                }
            }
            continue;
        }
        if up.contains("ANALISE_TECNICA") || up.contains("ANÁLISE_TÉCNICA") {
            section = 2;
            if let Some((_, rest)) = t.split_once(':') {
                let r = rest.trim().trim_matches('*').trim();
                if !r.is_empty() {
                    tech.push_str(r);
                }
            }
            continue;
        }
        if section == 1 && !t.is_empty() {
            if !layman.is_empty() {
                layman.push(' ');
            }
            layman.push_str(t.trim_matches('*').trim());
        } else if section == 2 && !t.is_empty() {
            if !tech.is_empty() {
                tech.push('\n');
            }
            tech.push_str(t);
        }
    }
    if layman.is_empty() {
        layman = format!(
            "Análise gerada pelo Agente Gemini para '{}' pronta para revisão no DIFF.",
            fallback_title
        );
    }
    if tech.is_empty() {
        tech = text.chars().take(1200).collect();
    }
    (layman, tech)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn validates_java_and_xml_code_blocks_in_ai_output() {
        let good = "```java\npublic class Ok { void x() {} }\n```\n```xml\n<root><a/></root>\n```";
        let r_good = validate_ai_output(good);
        assert!(r_good.passed);
        assert_eq!(r_good.java_blocks_checked, 1);
        assert_eq!(r_good.xml_blocks_checked, 1);

        let bad = "```java\npublic class Bad { void x( {{{ \n```";
        let r_bad = validate_ai_output(bad);
        assert!(!r_bad.passed);
        assert!(!r_bad.issues.is_empty());

        let danger = scan_dangerous_java_apis("Runtime.getRuntime().exec(\"cmd\"); System.exit(1);");
        assert_eq!(danger.len(), 2);
        assert!(is_sensitive_config_path("config/myls.properties"));
        assert!(is_sensitive_config_path(".env"));
        assert!(!is_sensitive_config_path("src/com/aionemu/gameserver/network/Crypt.java"));
    }

    #[tokio::test]
    async fn operates_cleanly_in_offline_mode_without_api_key() {
        let dir = tempdir().unwrap();
        let db = Database::open(&dir.path().join("ai.sqlite")).unwrap();
        let client = GeminiClient::new(GeminiSettings::default(), db, AppLogger::new(None, 20));
        if GeminiClient::api_key_from_env().is_none() {
            let res = client
                .execute(
                    &AiRequest {
                        task_kind: AiTaskKind::InterpretDiff,
                        prompt: "Explicar divergência de opcode".into(),
                        evidence_context: "CM_ENTER_WORLD: 24 vs 8".into(),
                        bypass_cache: false,
                    },
                    None,
                )
                .await
                .unwrap();
            assert!(res.offline_fallback);
            assert!(res.validation.passed);
        }
    }
}
