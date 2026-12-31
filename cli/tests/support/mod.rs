use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;

/// 로컬 bare 저장소를 origin으로 둔 임시 블로그.
pub struct Blog {
    temp: TempDir,
}

impl Blog {
    pub fn new() -> Self {
        Self::with_base_url("https://example.test")
    }

    pub fn with_base_url(base_url: &str) -> Self {
        let blog = Self {
            temp: tempfile::tempdir().unwrap(),
        };
        blog.write(
            "config.toml",
            &format!(
                "base_url = \"{base_url}\"\ntaxonomies = [{{ name = \"tags\" }}, {{ name = \"categories\" }}]\n\n[slugify]\npaths = \"safe\"\ntaxonomies = \"safe\"\n"
            ),
        );
        blog.write("content/posts/_index.md", "+++\nsort_by = \"date\"\n+++\n");
        blog.write("templates/page.html", "<h1>{{ page.title }}</h1>");
        for name in [
            "index",
            "section",
            "tags/list",
            "tags/single",
            "categories/list",
            "categories/single",
        ] {
            blog.write(&format!("templates/{name}.html"), "ok");
        }

        blog.git(&["init", "-q", "--bare", "-b", "main", "../origin.git"]);
        blog.git(&["init", "-q", "-b", "main"]);
        blog.git(&["config", "user.name", "Tester"]);
        blog.git(&["config", "user.email", "tester@example.test"]);
        blog.git(&["remote", "add", "origin", "../origin.git"]);
        blog.git(&["add", "-A"]);
        blog.git(&["commit", "-q", "-m", "init"]);
        blog.git(&["push", "-q", "-u", "origin", "main"]);
        blog
    }

    pub fn root(&self) -> PathBuf {
        self.temp.path().canonicalize().unwrap().join("site")
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.temp.path().join("site").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        let output = isolated(Command::new("git").args(args))
            .current_dir(self.root())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = blog_command(&self.root());
        command.args(args);
        command
    }

    /// 성공해야 하는 명령을 실행하고 stdout의 JSON을 돌려준다.
    pub fn ok(&self, args: &[&str]) -> Value {
        success(self.command(args).output().unwrap())
    }

    pub fn ok_with_stdin(&self, args: &[&str], input: &str) -> Value {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        success(child.wait_with_output().unwrap())
    }

    /// 실패해야 하는 명령을 실행하고 종료 코드와 `error` 객체를 돌려준다.
    pub fn fail(&self, args: &[&str]) -> (i32, Value) {
        failure(self.command(args).output().unwrap())
    }
}

pub fn blog_command(cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_blog"));
    isolated(&mut command)
        .current_dir(cwd)
        .env_remove("BLOG_ROOT")
        .env("TZ", "Asia/Seoul");
    command
}

pub fn success(output: Output) -> Value {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

pub fn failure(output: Output) -> (i32, Value) {
    assert!(output.stdout.is_empty(), "{output:?}");
    let mut json: Value = serde_json::from_slice(&output.stderr).unwrap();
    let error = json["error"].take();
    for key in ["code", "message", "hint"] {
        assert!(error[key].is_string(), "{key}: {error}");
    }
    (output.status.code().unwrap(), error)
}

fn isolated(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
}
