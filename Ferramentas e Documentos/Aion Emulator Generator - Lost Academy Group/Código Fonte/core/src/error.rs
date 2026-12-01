use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EgError {
    #[error("Erro de E/S em '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Erro de E/S: {0}")]
    IoPlain(#[from] std::io::Error),

    #[error("Violação de segurança (path traversal ou caminho inválido): {0}")]
    SecurityViolation(String),

    #[error("Caminho não encontrado ou inválido: {0}")]
    PathInvalid(String),

    #[error("Erro de configuração: {0}")]
    Config(String),

    #[error("Erro de banco de dados: {0}")]
    Database(String),

    #[error("Erro de parser ({format}): {message}")]
    Parse { format: String, message: String },

    #[error("Erro de engenharia reversa / Ghidra: {0}")]
    ReverseEngineering(String),

    #[error("Erro na análise do emulador: {0}")]
    EmulatorAnalysis(String),

    #[error("Erro no motor de correção transacional: {0}")]
    Correction(String),

    #[error("Erro de protocolo: {0}")]
    Protocol(String),

    #[error("Erro no gerador de emulador: {0}")]
    Generator(String),

    #[error("Erro de IA / Gemini: {0}")]
    Ai(String),

    #[error("Erro de integração externa ({tool}): {message}")]
    Integration { tool: String, message: String },

    #[error("Operação cancelada pelo usuário")]
    Cancelled,

    #[error("Erro de serialização JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl EgError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

pub type EgResult<T> = Result<T, EgError>;
