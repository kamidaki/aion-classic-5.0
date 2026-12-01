use chrono::Utc;
use eg_core::{
    AppLogger, EgError, EgResult, GeminiSettings, TaskCancellation, mask_secret, redact_secrets,
    sha256_bytes,
};
use eg_database::{AiCacheRecord, Database};
use eg_emulator_analyzer::parse_java_source;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::time::Duration;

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
        let url = format!(
            "{}/models/{}",
            self.settings.api_base_url.trim_end_matches('/'),
            self.settings.model
        );
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.settings.timeout_seconds.min(20)))
            .build()
            .map_err(|e| EgError::Ai(format!("Falha ao construir cliente HTTP: {e}")))?;

        let resp = client
            .get(&url)
            .header("x-goog-api-key", &api_key)
            .send()
            .await
            .map_err(|e| EgError::Ai(format!("Falha de rede ao consultar Gemini: {}", redact_secrets(&e.to_string()))))?;

        let status = resp.status();
        if status.is_success() {
            let body: serde_json::Value = resp.json().await.unwrap_or_default();
            let display = body["displayName"]
                .as_str()
                .unwrap_or(&self.settings.model);
            let msg = format!(
                "Conexão Gemini ONLINE verificada (HTTP 200 | modelo: {} | chave: {})",
                display,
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
        let daily_cost = self.db.ai_daily_cost_usd().unwrap_or(0.0);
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

        let url = format!(
            "{}/models/{}:generateContent",
            self.settings.api_base_url.trim_end_matches('/'),
            self.settings.model
        );
        let body = serde_json::json!({
            "system_instruction": {
                "parts": [{ "text": system_instruction }]
            },
            "contents": [{
                "role": "user",
                "parts": [{ "text": combined_user_text }]
            }],
            "generationConfig": {
                "temperature": 0.2
            }
        });

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.settings.timeout_seconds))
            .build()
            .map_err(|e| EgError::Ai(format!("Falha ao construir cliente HTTP: {e}")))?;

        let mut attempt = 0u32;
        let max_attempts = self.settings.max_retries + 1;
        let mut last_err = String::new();

        while attempt < max_attempts {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            attempt += 1;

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
                            model: self.settings.model.clone(),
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
                            self.settings.model,
                            prompt_tokens,
                            completion_tokens,
                            cost,
                            validation.passed
                        ),
                    );
                    self.logger.info(
                        "AI",
                        format!(
                            "Gemini {} concluído (tokens={}/{}, valid={})",
                            req.task_kind.as_str(),
                            prompt_tokens,
                            completion_tokens,
                            validation.passed
                        ),
                    );
                    return Ok(AiResponse {
                        model: self.settings.model.clone(),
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
