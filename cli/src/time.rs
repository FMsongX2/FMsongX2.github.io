use jiff::{civil, tz::TimeZone, Timestamp, ZonedDateTime};
use toml_edit::Datetime;

use crate::error::{Error, Result};

pub fn now() -> Result<Datetime> {
    to_toml(&ZonedDateTime::now())
}

/// RFC 3339 시각을 이 컴퓨터의 시간대로 옮긴다.
pub fn parse_rfc3339(text: &str) -> Result<Datetime> {
    let timestamp: Timestamp = text.parse().map_err(|error| {
        Error::usage(
            format!("날짜를 해석할 수 없습니다: {text} ({error})"),
            "시간대가 포함된 RFC 3339 형식으로 쓰세요. 예: 2026-12-25T18:30:00+09:00",
        )
    })?;
    to_toml(&timestamp.to_zoned_datetime(TimeZone::system()))
}

/// 정렬용 시각. 시간대가 없는 값은 Zola와 같이 UTC로 본다.
pub fn instant(text: &str) -> Option<Timestamp> {
    text.parse().ok().or_else(|| {
        let local: civil::DateTime = text.parse().ok()?;
        Some(local.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp())
    })
}

fn to_toml(time: &ZonedDateTime) -> Result<Datetime> {
    let text = time.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string();
    text.parse().map_err(|error| {
        Error::usage(
            format!("TOML로 표현할 수 없는 시각입니다: {text} ({error})"),
            "0000년부터 9999년 사이의 시각을 쓰세요.",
        )
    })
}
