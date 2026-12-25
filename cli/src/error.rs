use std::fmt::Display;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

pub type Result<T> = std::result::Result<T, Error>;

pub const BAD_FRONT_MATTER: &str = "BAD_FRONT_MATTER";

/// stderr에 `{"error": ...}`로 출력되는 실패.
#[derive(Debug, Serialize)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
    pub hint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
    #[serde(skip)]
    pub exit_code: u8,
}

impl Error {
    pub fn new(code: &'static str, message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: hint.into(),
            details: None,
            exit_code: 1,
        }
    }

    /// 호출자가 인자를 고쳐야 하는 오류(종료 코드 2).
    pub fn usage(message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            exit_code: 2,
            ..Self::new("INVALID_ARGUMENT", message, hint)
        }
    }

    pub fn io(target: impl Display, error: &std::io::Error) -> Self {
        Self::new(
            "IO_ERROR",
            format!("{target}: {error}"),
            "경로와 파일 권한을 확인하세요.",
        )
    }

    pub fn front_matter(path: &Path, reason: impl Display) -> Self {
        Self::new(
            BAD_FRONT_MATTER,
            format!("{}: {reason}", path.display()),
            "파일 맨 앞의 `+++` 줄 사이에 올바른 TOML 메타데이터가 있어야 합니다.",
        )
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
}
