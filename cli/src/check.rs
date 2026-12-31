use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};
use serde::Serialize;

use crate::bundle;
use crate::error::{Error, Result, BAD_FRONT_MATTER};
use crate::html;
use crate::post::Post;
use crate::site::{valid_taxonomy_term, Site};

const MAX_DESCRIPTION: usize = 150;

#[derive(Serialize)]
pub struct Problem {
    /// 사이트 전체 빌드 문제이면 null.
    slug: Option<String>,
    code: &'static str,
    message: String,
}

#[derive(Serialize)]
pub struct Report {
    pub ok: bool,
    checked: usize,
    pub problems: Vec<Problem>,
}

pub fn run(site: &Site, slug: Option<&str>, build: bool) -> Result<Report> {
    let slugs = match slug {
        Some(slug) => vec![slug.to_owned()],
        None => site.slugs()?,
    };
    let mut problems = Vec::new();
    for slug in &slugs {
        let found = match Post::load(site, slug).and_then(|post| check_post(site, slug, &post)) {
            Ok(found) => found,
            Err(error) if error.code == BAD_FRONT_MATTER => vec![(error.code, error.message)],
            Err(error) => return Err(error),
        };
        problems.extend(found.into_iter().map(|(code, message)| Problem {
            slug: Some(slug.clone()),
            code,
            message,
        }));
    }
    if build {
        problems.extend(build_problem(site, true)?);
    }
    Ok(Report {
        ok: problems.is_empty(),
        checked: slugs.len(),
        problems,
    })
}

fn check_post(site: &Site, slug: &str, post: &Post) -> Result<Vec<(&'static str, String)>> {
    let info = post.info()?;
    let dir = site.bundle_dir(slug);
    let mut problems = Vec::new();
    if info.title.is_none_or(|title| title.trim().is_empty()) {
        problems.push(("EMPTY_TITLE", "title이 없거나 비어 있습니다.".to_owned()));
    }
    if info.date.is_none() {
        problems.push(("MISSING_DATE", "date가 없습니다.".to_owned()));
    }
    let length = info.description.map_or(0, |text| text.chars().count());
    if length > MAX_DESCRIPTION {
        problems.push((
            "DESCRIPTION_TOO_LONG",
            format!("description은 {MAX_DESCRIPTION}자 이하여야 합니다. 현재 {length}자입니다."),
        ));
    }
    if info.category.len() > 1 {
        problems.push((
            "TOO_MANY_CATEGORIES",
            format!(
                "categories는 하나만 쓸 수 있습니다: {}",
                info.category.join(", ")
            ),
        ));
    }
    for term in info.category.iter().chain(&info.tags) {
        if !valid_taxonomy_term(term) {
            problems.push((
                "INVALID_TAXONOMY_TERM",
                format!("URL에 쓸 수 없는 태그 또는 카테고리입니다: {term:?}"),
            ));
        }
    }
    if let Some(file) = info
        .thumbnail
        .filter(|file| !is_thumbnail_file(site, slug, file))
    {
        problems.push((
            "MISSING_THUMBNAIL",
            format!("extra.thumbnail 경로가 잘못되었거나 파일이 없습니다: {file}"),
        ));
    }
    for target in relative_targets(post.body()) {
        if !is_bundle_file(&dir, &target) {
            problems.push((
                "MISSING_FILE",
                format!("본문이 가리키는 파일이 글 폴더에 없습니다(대소문자 구분): {target}"),
            ));
        }
    }
    Ok(problems)
}

pub fn is_bundle_file(dir: &Path, file: &str) -> bool {
    bundle::contains(dir, file) && dir.join(file).is_file()
}

pub fn is_thumbnail_file(site: &Site, slug: &str, file: &str) -> bool {
    if file.contains(['#', '?', '%', '"', '\'', '<', '>', '\\'])
        || file.contains(|c: char| c.is_whitespace() || c.is_control())
        || file
            .as_bytes()
            .last_chunk::<3>()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(b".md"))
    {
        return false;
    }
    if let Some(rel) = file.strip_prefix("covers/") {
        let assets = site.root.join("static");
        return bundle::contains(&assets, "covers") && is_bundle_file(&assets.join("covers"), rel);
    }
    is_bundle_file(&site.bundle_dir(slug), file)
}

/// 본문의 이미지와 링크 중 글 폴더 안의 파일을 가리켜야 하는 경로.
fn relative_targets(body: &str) -> BTreeSet<String> {
    // 표와 각주를 켜야 Zola와 같은 구문을 링크로 인식한다.
    let options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES;
    let mut targets = BTreeSet::new();
    let mut raw_html = String::new();
    for event in Parser::new_ext(body, options) {
        match event {
            Event::Start(
                Tag::Image {
                    link_type,
                    dest_url,
                    ..
                }
                | Tag::Link {
                    link_type,
                    dest_url,
                    ..
                },
            ) if link_type != LinkType::Email => targets.extend(relative_path(&dest_url)),
            Event::Html(text) | Event::InlineHtml(text) => raw_html.push_str(&text),
            _ => {}
        }
    }
    targets.extend(
        html::image_sources(&raw_html)
            .iter()
            .filter_map(|source| relative_path(source)),
    );
    targets
}

/// URL, 앵커, 절대 경로, Zola 내부 링크이면 None.
fn relative_path(target: &str) -> Option<String> {
    let target = target.trim();
    let path = &target[..target.find(['?', '#']).unwrap_or(target.len())];
    let has_scheme = path.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    if path.is_empty() || path.starts_with('/') || path.starts_with("@/") || has_scheme {
        return None;
    }
    Some(percent_decode_str(path).decode_utf8_lossy().into_owned())
}

pub fn production_build_problem(site: &Site) -> Result<Option<Problem>> {
    build_problem(site, false)
}

fn build_problem(site: &Site, drafts: bool) -> Result<Option<Problem>> {
    let out = tempfile::tempdir().map_err(|e| Error::io("임시 폴더", &e))?;
    let mut command = Command::new("zola");
    command.arg("build");
    if drafts {
        command.arg("--drafts");
    }
    let result = command
        .args(["--force", "-o"])
        .arg(out.path())
        .current_dir(&site.root)
        .env("NO_COLOR", "1")
        .output();
    let problem = |code, message| Problem {
        slug: None,
        code,
        message,
    };
    match result {
        Ok(output) if output.status.success() => Ok(None),
        Ok(output) => Ok(Some(problem(
            "BUILD_FAILED",
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Some(problem(
            "ZOLA_MISSING",
            "PATH에서 zola를 찾을 수 없습니다.".to_owned(),
        ))),
        Err(e) => Err(Error::io("zola 실행", &e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_only_bundle_relative_targets() {
        let body = r#"
![그림](%EA%B0%80.png "제목") [파일](files/a.pdf#page=2) ![참조][ref]
[웹](https://a.b/c) [메일](mailto:a@b.c) <a@b.c> [앵커](#x) [절대](/x.png) [내부](@/posts/a/index.md)
[빈 링크]() `![코드](inline.png)` 각주[^1] <img src="html.png">

[ref]: ref.png
[^1]: 설명

| 표 |
|---|
| ![셀](cell.png) |

~~~md
![울타리](fenced.png)
<img src="fenced2.png">
~~~
"#;
        let targets: Vec<_> = relative_targets(body).into_iter().collect();
        assert_eq!(
            targets,
            ["cell.png", "files/a.pdf", "html.png", "ref.png", "가.png"]
        );
    }
}
