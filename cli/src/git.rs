use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::error::{Error, Result};
use crate::site::bundle_path;

pub struct Git<'a> {
    pub root: &'a Path,
}

impl Git<'_> {
    /// 글 폴더만 커밋한다. 다른 변경은 건드리지 않는다.
    pub fn commit_bundle(&self, slug: &str, message: &str) -> Result<()> {
        let path = bundle_path(slug);
        self.run(&["add", "-A", "--", &path])?;
        self.run(&["commit", "-q", "-m", message, "--", &path])
            .map(drop)
    }

    pub fn unstage_bundle(&self, slug: &str) -> Result<()> {
        self.run(&["reset", "-q", "--", &bundle_path(slug)])
            .map(drop)
    }

    pub fn push(&self) -> Result<()> {
        self.run(&["push"]).map(drop)
    }

    pub fn has_staged_changes(&self, slug: &str) -> Result<bool> {
        Ok(!self
            .run(&["diff", "--cached", "--name-only", "--", &bundle_path(slug)])?
            .is_empty())
    }

    pub fn bundle_changed(&self, slug: &str) -> Result<bool> {
        Ok(!self.status(&bundle_path(slug))?.is_empty())
    }

    /// 커밋하지 않은 변경이 있는 글 폴더.
    pub fn changed_posts(&self) -> Result<BTreeSet<String>> {
        // porcelain 경로는 저장소 루트 기준이므로 사이트가 하위 폴더일 때를 맞춘다.
        let prefix = self.run(&["rev-parse", "--show-prefix"])?;
        let posts = format!("{}{}", prefix.trim_end_matches('\n'), bundle_path(""));
        Ok(self
            .status(&bundle_path(""))?
            .split('\0')
            .filter_map(|entry| entry.get(3..)?.strip_prefix(&posts)?.split_once('/'))
            .map(|(slug, _)| slug.to_owned())
            .collect())
    }

    /// 분리된 HEAD이면 None.
    pub fn branch(&self) -> Result<Option<String>> {
        let name = self.run(&["branch", "--show-current"])?;
        Ok(Some(name.trim().to_owned()).filter(|name| !name.is_empty()))
    }

    /// 업스트림이 없으면 None.
    pub fn unpushed_commits(&self) -> Option<u64> {
        self.run(&["rev-list", "--count", "@{upstream}..HEAD"])
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    pub fn head(&self) -> Result<String> {
        Ok(self.run(&["rev-parse", "HEAD"])?.trim().to_owned())
    }

    fn status(&self, path: &str) -> Result<String> {
        self.run(&[
            "status",
            "--porcelain",
            "-z",
            "--no-renames",
            "--untracked-files=all",
            "--",
            path,
        ])
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("git")
            .arg("--literal-pathspecs")
            .args(args)
            .current_dir(self.root)
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| failure(args, &e.to_string()))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if output.status.success() {
            return Ok(stdout.into_owned());
        }
        // `nothing to commit`처럼 stdout에만 이유를 쓰는 실패가 있다.
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = if stderr.trim().is_empty() {
            stdout
        } else {
            stderr
        };
        Err(failure(args, reason.trim()))
    }
}

fn failure(args: &[&str], reason: &str) -> Error {
    Error::new(
        "GIT_FAILED",
        format!("git {} 실패: {reason}", args[0]),
        "git 메시지의 원인을 해결한 뒤 다시 실행하세요.",
    )
}
