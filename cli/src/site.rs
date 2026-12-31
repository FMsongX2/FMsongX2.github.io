use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil;
use toml_edit::DocumentMut;

use crate::error::{Error, Result};

const POSTS: &str = "content/posts";

pub struct Site {
    pub root: PathBuf,
    pub base_url: String,
    keep_dates: bool,
}

impl Site {
    /// `--root`, `BLOG_ROOT`, 현재 디렉터리의 상위 순서로 사이트 루트를 찾는다.
    pub fn locate(explicit: Option<PathBuf>) -> Result<Self> {
        let named = explicit.or_else(|| {
            env::var_os("BLOG_ROOT")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        });
        let root = match named {
            Some(dir) if is_root(&dir) => dir,
            Some(dir) => return Err(no_site(&dir)),
            None => {
                let cwd = env::current_dir().map_err(|e| Error::io("현재 디렉터리", &e))?;
                match cwd.ancestors().find(|dir| is_root(dir)) {
                    Some(dir) => dir.to_path_buf(),
                    None => return Err(no_site(&cwd)),
                }
            }
        };
        let root = root
            .canonicalize()
            .map_err(|e| Error::io(root.display(), &e))?;
        Self::open(root)
    }

    fn open(root: PathBuf) -> Result<Self> {
        let path = root.join("config.toml");
        let text = fs::read_to_string(&path).map_err(|e| Error::io(path.display(), &e))?;
        let bad_config = |reason: String| {
            Error::new(
                "BAD_CONFIG",
                format!("{}: {reason}", path.display()),
                "config.toml에 `base_url = \"https://...\"`이 있는지 확인하세요.",
            )
        };
        let config: DocumentMut = text
            .parse()
            .map_err(|e: toml_edit::TomlError| bad_config(e.to_string()))?;
        let base_url = config
            .get("base_url")
            .and_then(|item| item.as_str())
            .ok_or_else(|| bad_config("문자열 base_url이 없습니다.".into()))?
            .trim_end_matches('/')
            .to_owned();
        let keep_dates = config
            .get("slugify")
            .and_then(|item| item.get("paths_keep_dates"))
            .and_then(|item| item.as_bool())
            .unwrap_or(false);
        Ok(Self {
            root,
            base_url,
            keep_dates,
        })
    }

    pub fn posts_dir(&self) -> PathBuf {
        self.root.join(POSTS)
    }

    pub fn bundle_dir(&self, slug: &str) -> PathBuf {
        self.posts_dir().join(slug)
    }

    pub fn url(&self, slug: &str) -> String {
        format!("{}/posts/{slug}/", self.base_url)
    }

    /// index.md가 있는 글 폴더 이름 전부.
    pub fn slugs(&self) -> Result<Vec<String>> {
        let dir = self.posts_dir();
        let fail = |e: &std::io::Error| Error::io(dir.display(), e);
        let mut slugs = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| fail(&e))? {
            let entry = entry.map_err(|e| fail(&e))?;
            if !entry.path().join("index.md").is_file() {
                continue;
            }
            let name = entry.file_name().into_string().map_err(|name| {
                Error::new(
                    "INVALID_SLUG",
                    format!("폴더 이름이 UTF-8이 아닙니다: {}", name.to_string_lossy()),
                    "content/posts 아래 폴더 이름을 UTF-8로 바꾸세요.",
                )
            })?;
            if !name.starts_with('.') {
                slugs.push(name);
            }
        }
        slugs.sort();
        Ok(slugs)
    }

    /// 새 글의 slug가 Zola를 거쳐도 그대로 URL이 되는지 확인한다.
    pub fn validate_new_slug(&self, slug: &str) -> Result<()> {
        validate_slug(slug)?;
        if slug.ends_with('.') || slug.contains([':', '?', '*', '"', '<', '>', '|', '#', '%']) {
            return Err(Error::usage(
                format!("URL에 그대로 쓸 수 없는 slug입니다: {slug}"),
                "`: ? * \" < > | # %`와 끝의 `.`를 빼세요.",
            ));
        }
        let has_date_prefix = slug
            .get(..10)
            .is_some_and(|prefix| prefix.parse::<civil::Date>().is_ok())
            && slug[10..].starts_with(['-', '_', 'T']);
        if has_date_prefix && !self.keep_dates {
            return Err(Error::usage(
                format!("날짜로 시작하는 slug입니다: {slug}"),
                "Zola가 폴더 이름 앞의 날짜를 URL에서 지웁니다. 날짜 없는 slug를 쓰세요.",
            ));
        }
        Ok(())
    }
}

/// git 경로 인자로 쓰는, 사이트 루트 기준 상대 경로.
pub fn bundle_path(slug: &str) -> String {
    format!("{POSTS}/{slug}")
}

pub fn validate_slug(slug: &str) -> Result<()> {
    let forbidden = |c: char| matches!(c, '/' | '\\') || c.is_whitespace() || c.is_control();
    // `/posts/tags/` and `/posts/categories/` belong to the tag and category pages.
    if slug.is_empty()
        || matches!(slug, "_index" | "tags" | "categories")
        || slug.starts_with(['.', '-'])
        || slug.contains(forbidden)
    {
        return Err(Error::usage(
            format!("사용할 수 없는 slug입니다: {slug:?}"),
            "slug는 비어 있지 않아야 하고 `/`, `\\`, 공백, 제어 문자를 포함하거나 `.`, `-`로 시작할 수 없습니다. `_index`, `tags`, `categories`도 쓸 수 없습니다.",
        ));
    }
    Ok(())
}

pub fn valid_taxonomy_term(term: &str) -> bool {
    !term.contains(['#', '%', '/', '?', '\\']) && !term.contains(char::is_control)
}

fn is_root(dir: &Path) -> bool {
    dir.join("config.toml").is_file()
        && fs::symlink_metadata(dir.join("content")).is_ok_and(|meta| meta.is_dir())
        && fs::symlink_metadata(dir.join(POSTS)).is_ok_and(|meta| meta.is_dir())
}

fn no_site(dir: &Path) -> Error {
    Error::new(
        "NO_SITE",
        format!("블로그 루트를 찾을 수 없습니다: {}", dir.display()),
        "config.toml과 content/posts가 있는 폴더를 --root 또는 BLOG_ROOT로 지정하세요.",
    )
}
