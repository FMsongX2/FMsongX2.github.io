use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use percent_encoding::{utf8_percent_encode, CONTROLS};
use serde::Serialize;
use serde_json::json;

use crate::check;
use crate::error::{Error, Result};
use crate::git::Git;
use crate::html;
use crate::post::Post;
use crate::site::{validate_slug, Site};
use crate::time;

const POLL_INTERVAL: Duration = Duration::from_secs(10);
const POLL_LIMIT: Duration = Duration::from_secs(5 * 60);

#[derive(Serialize)]
pub struct Outcome {
    slug: String,
    url: String,
    action: &'static str,
    commit: String,
    pushed: bool,
    /// 배포를 확인하지 않았으면 null.
    live: Option<bool>,
}

pub struct PublishOptions {
    pub keep_date: bool,
    pub push: bool,
    pub wait: bool,
}

pub fn publish(site: &Site, slug: &str, options: &PublishOptions) -> Result<Outcome> {
    let git = preflight(site, slug, options.push)?;
    let report = check::run(site, Some(slug), true)?;
    if !report.ok {
        return Err(Error::new(
            "CHECK_FAILED",
            format!(
                "검사에서 문제 {}건이 나와 발행하지 않았습니다.",
                report.problems.len()
            ),
            "details의 문제를 고친 뒤 `blog check`로 확인하세요.",
        )
        .with_details(json!(report.problems)));
    }
    let mut post = Post::load(site, slug)?;
    let info = post.info()?;
    let title = info.title.unwrap_or_default();
    let (action, label) = if info.draft {
        post.remove_root("draft")?;
        if !options.keep_date {
            post.set_root("date", time::now()?);
            post.remove_root("updated")?;
        }
        ("publish", "Publish")
    } else {
        if !git.bundle_changed(slug)? {
            return Err(Error::new(
                "NOTHING_TO_PUBLISH",
                format!("이미 발행했고 커밋할 변경이 없는 글입니다: {slug}"),
                "글을 고친 뒤 다시 실행하세요. 커밋만 하고 올리지 않았다면 `git push`를 실행하세요.",
            ));
        }
        post.set_root("updated", time::now()?);
        ("update", "Update")
    };
    let commit = commit(site, &git, slug, &post, &format!("{label}: {title}"))?;
    if options.push {
        push(&git, &commit)?;
    }
    let live = if options.push && options.wait {
        wait_until_live(&info.url, &title)
    } else {
        None
    };
    Ok(Outcome {
        slug: info.slug,
        url: info.url,
        action,
        commit,
        pushed: options.push,
        live,
    })
}

pub fn unpublish(site: &Site, slug: &str, push_commit: bool) -> Result<Outcome> {
    let git = preflight(site, slug, push_commit)?;
    let mut post = Post::load(site, slug)?;
    let info = post.info()?;
    if info.draft {
        return Err(Error::new(
            "ALREADY_DRAFT",
            format!("이미 초안인 글입니다: {slug}"),
            "발행하려면 `blog publish`를 실행하세요.",
        ));
    }
    post.set_root("draft", true);
    let title = info.title.unwrap_or_else(|| slug.to_owned());
    let commit = commit(site, &git, slug, &post, &format!("Unpublish: {title}"))?;
    if push_commit {
        push(&git, &commit)?;
    }
    Ok(Outcome {
        slug: info.slug,
        url: info.url,
        action: "unpublish",
        commit,
        pushed: push_commit,
        live: None,
    })
}

fn preflight<'a>(site: &'a Site, slug: &str, push: bool) -> Result<Git<'a>> {
    validate_slug(slug)?;
    let git = Git { root: &site.root };
    if git.has_staged_changes(slug)? {
        return Err(Error::new(
            "STAGED_CHANGES",
            format!("글 폴더에 스테이징된 변경이 있습니다: {slug}"),
            "해당 변경을 먼저 커밋하거나 스테이징에서 빼세요.",
        ));
    }
    if push
        && site.root.join(".github/workflows/deploy.yml").is_file()
        && git.branch()?.as_deref() != Some("main")
    {
        return Err(Error::new(
            "WRONG_BRANCH",
            "배포하려면 main 브랜치에서 푸시해야 합니다.",
            "main으로 전환하거나 로컬 커밋만 하려면 --no-push를 쓰세요.",
        ));
    }
    Ok(git)
}

fn commit(site: &Site, git: &Git, slug: &str, post: &Post, message: &str) -> Result<String> {
    let build = post
        .save()
        .and_then(|()| check::production_build_problem(site));
    match build {
        Ok(None) => {}
        Ok(Some(problem)) => {
            post.restore()?;
            return Err(Error::new(
                "CHECK_FAILED",
                "초안을 제외한 사이트 빌드에 실패했습니다.",
                "details의 문제를 고친 뒤 다시 실행하세요.",
            )
            .with_details(json!([problem])));
        }
        Err(error) => {
            post.restore()?;
            return Err(error);
        }
    }
    git.commit_bundle(slug, message).map_err(|mut error| {
        let restored = post.restore().and(git.unstage_bundle(slug));
        if let Err(failed) = restored {
            error.message += &format!(" (되돌리기 실패: {})", failed.message);
        }
        error
    })?;
    git.head()
}

fn push(git: &Git, commit: &str) -> Result<()> {
    git.push().map_err(|error| {
        Error {
            hint: "커밋은 로컬에 남아 있습니다. 원인을 해결한 뒤 `git push`를 실행하세요.".into(),
            ..error
        }
        .with_details(json!({ "commit": commit }))
    })
}

/// 글 제목이 담긴 페이지가 200으로 응답할 때까지 기다린다. curl을 실행할 수 없으면 None.
fn wait_until_live(url: &str, title: &str) -> Option<bool> {
    let url = utf8_percent_encode(url, CONTROLS).to_string();
    let deadline = Instant::now() + POLL_LIMIT;
    loop {
        let output = Command::new("curl")
            .args(["-gsSL", "--max-time", "20", "-w", "\n%{http_code}", &url])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let is_live = text
            .rsplit_once('\n')
            .is_some_and(|(page, status)| status == "200" && html::unescape(page).contains(title));
        if is_live {
            return Some(true);
        }
        if Instant::now() + POLL_INTERVAL > deadline {
            return Some(false);
        }
        thread::sleep(POLL_INTERVAL);
    }
}
