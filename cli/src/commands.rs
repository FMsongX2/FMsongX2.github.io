use std::cmp::Reverse;
use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::check::is_thumbnail_file;
use crate::error::{Error, Result};
use crate::git::Git;
use crate::post::{Post, PostInfo};
use crate::site::{valid_taxonomy_term, Site};
use crate::time;
use crate::{ListArgs, NewArgs, SetFields};

#[derive(Serialize)]
pub struct PostList {
    count: usize,
    posts: Vec<PostInfo>,
}

#[derive(Serialize)]
pub struct PostWithBody {
    #[serde(flatten)]
    info: PostInfo,
    body: String,
}

#[derive(Serialize)]
pub struct Status {
    root: PathBuf,
    base_url: String,
    branch: Option<String>,
    drafts: usize,
    published: usize,
    changed_posts: Vec<String>,
    unpushed_commits: Option<u64>,
}

pub fn new(site: &Site, args: &NewArgs) -> Result<PostInfo> {
    site.validate_new_slug(&args.slug)?;
    let mut post = Post::empty(site, &args.slug);
    post.set_root("title", required_line("--title", &args.title)?);
    post.set_root("date", time::now()?);
    if let Some(description) = &args.description {
        post.set_root("description", single_line("--description", description)?);
    }
    post.set_root("draft", true);
    let tags = clean_tags(&args.tag)?;
    if !tags.is_empty() {
        post.set_tags(&tags)?;
    }
    if let Some(category) = &args.category {
        post.set_category(taxonomy_term(required_line("--category", category)?)?)?;
    }
    if let Some(file) = &args.file {
        post.set_body(&read_body(file)?);
    }

    let dir = site.bundle_dir(&args.slug);
    fs::create_dir(&dir).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => Error::new(
            "ALREADY_EXISTS",
            format!("이미 있는 글 폴더입니다: {}", dir.display()),
            "다른 slug를 쓰거나 `blog set`으로 기존 글을 고치세요.",
        ),
        _ => Error::io(dir.display(), &e),
    })?;
    if let Err(error) = post.save() {
        // 만들다 만 폴더가 남으면 다시 실행할 때 ALREADY_EXISTS로 막힌다.
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    post.info()
}

pub fn list(site: &Site, args: &ListArgs) -> Result<PostList> {
    let mut posts = all_posts(site)?;
    posts.retain(|post| {
        !(args.drafts && !post.draft)
            && !(args.published && post.draft)
            && args.tag.as_ref().is_none_or(|tag| post.tags.contains(tag))
            && args
                .category
                .as_ref()
                .is_none_or(|category| post.category.contains(category))
    });
    posts.sort_by_cached_key(|post| Reverse(post.date.as_deref().and_then(time::instant)));
    Ok(PostList {
        count: posts.len(),
        posts,
    })
}

pub fn show(site: &Site, slug: &str) -> Result<PostWithBody> {
    let post = Post::load(site, slug)?;
    Ok(PostWithBody {
        info: post.info()?,
        body: post.body().to_owned(),
    })
}

pub fn set(site: &Site, slug: &str, fields: &SetFields) -> Result<PostInfo> {
    let mut post = Post::load(site, slug)?;
    if let Some(title) = &fields.title {
        post.set_root("title", required_line("--title", title)?);
    }
    if let Some(description) = &fields.description {
        post.set_root("description", single_line("--description", description)?);
    }
    if fields.no_description {
        post.remove_root("description")?;
    }
    if let Some(tags) = &fields.tag {
        post.set_tags(&clean_tags(tags)?)?;
    }
    if let Some(category) = &fields.category {
        post.set_category(taxonomy_term(required_line("--category", category)?)?)?;
    }
    if fields.no_category {
        post.remove_category()?;
    }
    if let Some(date) = &fields.date {
        post.set_root("date", time::parse_rfc3339(date)?);
    }
    if let Some(file) = &fields.thumbnail {
        if !is_thumbnail_file(site, slug, file) {
            return Err(Error::usage(
                format!("썸네일로 쓸 수 없는 경로입니다: {file}"),
                "이미지를 index.md 옆에 두거나 static/covers/ 안의 공용 로고(예: covers/gcp.png)를 대소문자까지 맞게 쓰세요.",
            ));
        }
        post.set_thumbnail(file)?;
    }
    if fields.no_thumbnail {
        post.remove_thumbnail()?;
    }
    if let Some(file) = &fields.file {
        post.set_body(&read_body(file)?);
    }
    let info = post.info()?;
    post.save()?;
    Ok(info)
}

pub fn status(site: &Site) -> Result<Status> {
    let git = Git { root: &site.root };
    let posts = all_posts(site)?;
    let drafts = posts.iter().filter(|post| post.draft).count();
    Ok(Status {
        root: site.root.clone(),
        base_url: site.base_url.clone(),
        branch: git.branch()?,
        drafts,
        published: posts.len() - drafts,
        changed_posts: git.changed_posts()?.into_iter().collect(),
        unpushed_commits: git.unpushed_commits(),
    })
}

/// 현재 프로세스를 `zola serve`로 바꾼다. 실행하지 못했을 때만 돌아온다.
pub fn preview(site: &Site, port: u16) -> Error {
    let error = Command::new("zola")
        .args(["serve", "--drafts", "--port", &port.to_string()])
        .current_dir(&site.root)
        .exec();
    match error.kind() {
        ErrorKind::NotFound => Error::new(
            "ZOLA_MISSING",
            "PATH에서 zola를 찾을 수 없습니다.",
            "Zola를 설치한 뒤 다시 실행하세요.",
        ),
        _ => Error::io("zola 실행", &error),
    }
}

fn all_posts(site: &Site) -> Result<Vec<PostInfo>> {
    site.slugs()?
        .iter()
        .map(|slug| Post::load(site, slug)?.info())
        .collect()
}

fn single_line<'a>(option: &str, value: &'a str) -> Result<&'a str> {
    if value.contains(char::is_control) {
        return Err(Error::usage(
            format!("{option} 값에 줄바꿈이나 제어 문자가 있습니다."),
            "한 줄로 쓰세요.",
        ));
    }
    Ok(value.trim())
}

fn required_line<'a>(option: &str, value: &'a str) -> Result<&'a str> {
    let value = single_line(option, value)?;
    if value.is_empty() {
        return Err(Error::usage(
            format!("{option} 값이 비어 있습니다."),
            "내용이 있는 값을 쓰세요.",
        ));
    }
    Ok(value)
}

fn taxonomy_term(term: &str) -> Result<&str> {
    if !valid_taxonomy_term(term) {
        return Err(Error::usage(
            format!("URL에 쓸 수 없는 태그 또는 카테고리입니다: {term}"),
            "`# % / ? \\`와 제어 문자를 빼세요.",
        ));
    }
    Ok(term)
}

fn clean_tags(tags: &[String]) -> Result<Vec<String>> {
    let mut clean: Vec<String> = Vec::new();
    for tag in tags {
        let tag = taxonomy_term(single_line("--tag", tag)?)?;
        if !tag.is_empty() && !clean.iter().any(|seen| seen == tag) {
            clean.push(tag.to_owned());
        }
    }
    Ok(clean)
}

fn read_body(file: &Path) -> Result<String> {
    let bytes = if file == Path::new("-") {
        let mut bytes = Vec::new();
        std::io::stdin()
            .read_to_end(&mut bytes)
            .map(|_| bytes)
            .map_err(|e| Error::io("표준 입력", &e))?
    } else {
        fs::read(file).map_err(|e| Error::io(file.display(), &e))?
    };
    let text = String::from_utf8(bytes).map_err(|_| {
        Error::usage(
            format!("본문이 UTF-8이 아닙니다: {}", file.display()),
            "파일을 UTF-8로 저장한 뒤 다시 실행하세요.",
        )
    })?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(stripped) => stripped.to_owned(),
        None => text,
    })
}
