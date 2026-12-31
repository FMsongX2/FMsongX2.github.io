use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Serialize, Serializer};
use toml_edit::{Array, Document, DocumentMut, Item, TableLike, Value};

use crate::bundle;
use crate::error::{Error, Result};
use crate::site::{validate_slug, Site};

const TAXONOMIES: &str = "taxonomies";
const EXTRA: &str = "extra";

/// 명령 출력에 쓰는 글 정보.
#[derive(Serialize)]
pub struct PostInfo {
    pub slug: String,
    pub title: Option<String>,
    pub date: Option<String>,
    pub updated: Option<String>,
    pub draft: bool,
    pub tags: Vec<String>,
    #[serde(serialize_with = "first_only")]
    pub category: Vec<String>,
    pub description: Option<String>,
    pub thumbnail: Option<String>,
    pub path: PathBuf,
    pub url: String,
}

fn first_only<S: Serializer>(
    category: &[String],
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    category.first().serialize(serializer)
}

/// index.md 한 개. 수정하지 않은 TOML 서식과 본문은 그대로 보존한다.
pub struct Post {
    slug: String,
    path: PathBuf,
    url: String,
    /// 여는 `+++` 줄까지.
    head: String,
    front: DocumentMut,
    /// 닫는 `+++` 줄부터 끝까지.
    tail: String,
    /// 읽은 그대로의 파일 내용.
    raw: String,
}

impl Post {
    pub fn load(site: &Site, slug: &str) -> Result<Self> {
        validate_slug(slug)?;
        let dir = site.bundle_dir(slug);
        let path = dir.join("index.md");
        if !bundle::contains(&site.posts_dir(), slug)
            || !bundle::contains(&dir, "index.md")
            || !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file())
        {
            return Err(not_found(slug));
        }
        let raw = fs::read_to_string(&path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => not_found(slug),
            ErrorKind::InvalidData => Error::front_matter(&path, "UTF-8 파일이 아닙니다."),
            _ => Error::io(path.display(), &e),
        })?;
        let (head, front, tail) = split(&raw).ok_or_else(|| {
            Error::front_matter(&path, "`+++`로 감싼 TOML 메타데이터가 없습니다.")
        })?;
        let front = front
            .parse()
            .map_err(|e: toml_edit::TomlError| Error::front_matter(&path, e))?;
        Ok(Self {
            slug: slug.to_owned(),
            url: site.url(slug),
            head: head.to_owned(),
            front,
            tail: tail.to_owned(),
            path,
            raw,
        })
    }

    /// 아직 저장하지 않은 빈 글.
    pub fn empty(site: &Site, slug: &str) -> Self {
        Self {
            slug: slug.to_owned(),
            path: site.bundle_dir(slug).join("index.md"),
            url: site.url(slug),
            head: "+++\n".into(),
            front: DocumentMut::new(),
            tail: "+++\n".into(),
            raw: String::new(),
        }
    }

    pub fn save(&self) -> Result<()> {
        fs::write(&self.path, self.render()).map_err(|e| Error::io(self.path.display(), &e))
    }

    /// 저장한 변경을 버리고 읽었을 때의 내용으로 되돌린다.
    pub fn restore(&self) -> Result<()> {
        fs::write(&self.path, &self.raw).map_err(|e| Error::io(self.path.display(), &e))
    }

    fn render(&self) -> String {
        let mut front = self.front.to_string();
        if !front.is_empty() && !front.ends_with('\n') {
            front.push('\n');
        }
        format!("{}{front}{}", self.head, self.tail)
    }

    /// 닫는 `+++` 뒤의 Markdown. 구분용 빈 줄 하나는 뺀다.
    pub fn body(&self) -> &str {
        let rest = self.tail.split_once('\n').map_or("", |(_, rest)| rest);
        rest.strip_prefix("\r\n")
            .or_else(|| rest.strip_prefix('\n'))
            .unwrap_or(rest)
    }

    pub fn set_body(&mut self, body: &str) {
        self.tail = if body.is_empty() {
            "+++\n".into()
        } else {
            format!("+++\n\n{body}")
        };
    }

    pub fn info(&self) -> Result<PostInfo> {
        let root = self.front.as_table();
        let taxonomies = self.section(TAXONOMIES)?;
        let extra = self.section(EXTRA)?;
        Ok(PostInfo {
            slug: self.slug.clone(),
            title: self.string(root, "title")?,
            date: self.date("date")?,
            updated: self.date("updated")?,
            draft: match root.get("draft") {
                None => false,
                Some(item) => item
                    .as_bool()
                    .ok_or_else(|| self.wrong_type("draft", "true 또는 false"))?,
            },
            tags: self.strings(taxonomies, "tags")?,
            category: self.strings(taxonomies, "categories")?,
            description: self.string(root, "description")?,
            thumbnail: match extra {
                Some(extra) => self.string(extra, "thumbnail")?,
                None => None,
            },
            path: self.path.clone(),
            url: self.url.clone(),
        })
    }

    pub fn set_root(&mut self, key: &str, value: impl Into<Value>) {
        set(self.front.as_table_mut(), key, value.into());
    }

    pub fn set_tags(&mut self, tags: &[String]) -> Result<()> {
        self.set_in(TAXONOMIES, "tags", tags.iter().collect::<Array>())
    }

    pub fn set_category(&mut self, name: &str) -> Result<()> {
        self.set_in(TAXONOMIES, "categories", Array::from_iter([name]))
    }

    pub fn set_thumbnail(&mut self, file: &str) -> Result<()> {
        self.set_in(EXTRA, "thumbnail", file)
    }

    pub fn remove_root(&mut self, key: &str) -> Result<()> {
        self.remove(None, key)
    }

    pub fn remove_category(&mut self) -> Result<()> {
        self.remove(Some(TAXONOMIES), "categories")
    }

    pub fn remove_thumbnail(&mut self) -> Result<()> {
        self.remove(Some(EXTRA), "thumbnail")
    }

    fn set_in(&mut self, section: &str, key: &str, value: impl Into<Value>) -> Result<()> {
        self.section(section)?;
        let item = self.front.entry(section).or_insert_with(toml_edit::table);
        if let Some(table) = item.as_table_like_mut() {
            set(table, key, value.into());
        }
        Ok(())
    }

    /// 키가 있는 줄만 지운다. toml_edit의 remove는 윗줄 주석까지 지우므로
    /// 일반 테이블에서는 원문 위치로 잘라 낸다.
    fn remove(&mut self, section: Option<&str>, key: &str) -> Result<()> {
        if let Some(Item::Value(Value::InlineTable(inline))) =
            section.and_then(|name| self.front.get_mut(name))
        {
            inline.remove(key);
            return Ok(());
        }
        let mut text = self.front.to_string();
        let range = {
            let parsed =
                Document::parse(text.as_str()).map_err(|e| Error::front_matter(&self.path, e))?;
            let table = match section {
                None => Some(parsed.as_table()),
                Some(name) => parsed.get(name).and_then(Item::as_table),
            };
            table
                .and_then(|table| table.get_key_value(key))
                .and_then(|(key, item)| Some(key.span()?.start..item.span()?.end))
        };
        let Some(range) = range else {
            return Ok(());
        };
        let start = text[..range.start].rfind('\n').map_or(0, |i| i + 1);
        let end = text[range.end..]
            .find('\n')
            .map_or(text.len(), |i| range.end + i + 1);
        text.replace_range(start..end, "");
        self.front = text
            .parse()
            .map_err(|e: toml_edit::TomlError| Error::front_matter(&self.path, e))?;
        Ok(())
    }

    fn section(&self, name: &str) -> Result<Option<&dyn TableLike>> {
        self.front
            .get(name)
            .map(|item| {
                item.as_table_like()
                    .ok_or_else(|| self.wrong_type(name, "테이블"))
            })
            .transpose()
    }

    fn string(&self, table: &dyn TableLike, key: &str) -> Result<Option<String>> {
        table
            .get(key)
            .map(|item| {
                item.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| self.wrong_type(key, "문자열"))
            })
            .transpose()
    }

    fn strings(&self, table: Option<&dyn TableLike>, key: &str) -> Result<Vec<String>> {
        let Some(item) = table.and_then(|table| table.get(key)) else {
            return Ok(Vec::new());
        };
        item.as_array()
            .and_then(|array| {
                array
                    .iter()
                    .map(|v| v.as_str().map(str::to_owned))
                    .collect()
            })
            .ok_or_else(|| self.wrong_type(key, "문자열 배열"))
    }

    fn date(&self, key: &str) -> Result<Option<String>> {
        self.front
            .get(key)
            .map(|item| {
                item.as_datetime()
                    .map(ToString::to_string)
                    .or_else(|| item.as_str().map(str::to_owned))
                    .filter(|text| crate::time::instant(text).is_some())
                    .ok_or_else(|| self.wrong_type(key, "날짜"))
            })
            .transpose()
    }

    fn wrong_type(&self, key: &str, expected: &str) -> Error {
        Error::front_matter(&self.path, format!("`{key}` 값은 {expected}이어야 합니다."))
    }
}

/// 값만 바꾸고 줄 끝 주석 등 주변 서식은 남긴다.
fn set(table: &mut dyn TableLike, key: &str, mut value: Value) {
    match table.get_mut(key).and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            table.insert(key, Item::Value(value));
        }
    }
}

fn split(raw: &str) -> Option<(&str, &str, &str)> {
    let start = raw.find(|c: char| c != '\u{feff}' && !c.is_whitespace())?;
    let front_start = start + raw[start..].find('\n')? + 1;
    if raw[start..front_start].trim_end() != "+++" {
        return None;
    }
    let mut offset = front_start;
    for line in raw[front_start..].split_inclusive('\n') {
        if line.trim_end() == "+++" {
            return Some((
                &raw[..front_start],
                &raw[front_start..offset],
                &raw[offset..],
            ));
        }
        offset += line.len();
    }
    None
}

fn not_found(slug: &str) -> Error {
    Error::new(
        "NOT_FOUND",
        format!("글을 찾을 수 없습니다: {slug}"),
        "`blog list`로 slug를 확인하세요.",
    )
}
