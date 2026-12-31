mod support;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::thread;

use serde_json::{json, Value};
use support::Blog;

const OLD_DATE: &str = "2020-01-01T09:00:00+09:00";

fn publish_new(blog: &Blog, slug: &str, title: &str) {
    blog.ok(&["new", slug, "--title", title]);
    blog.ok(&["publish", slug]);
}

#[test]
fn publish_commits_only_the_bundle_and_pushes_it() {
    let blog = Blog::new();
    blog.ok(&["new", "한글-글", "--title", "첫 글"]);
    blog.ok(&["set", "한글-글", "--date", OLD_DATE]);
    blog.write("content/posts/한글-글/그림.png", "x");
    blog.write("config.toml", &(blog.read("config.toml") + "# 작업 중\n"));
    blog.write("staged.txt", "x");
    blog.git(&["add", "staged.txt"]);

    let result = blog.ok(&["publish", "한글-글"]);
    let head = blog.git(&["rev-parse", "HEAD"]).trim().to_owned();
    assert_eq!(
        result,
        json!({
            "slug": "한글-글",
            "url": "https://example.test/posts/한글-글/",
            "action": "publish",
            "commit": head,
            "pushed": true,
            "live": null,
        })
    );
    assert_eq!(blog.git(&["rev-list", "--count", "HEAD"]).trim(), "2");
    assert_eq!(
        blog.git(&["log", "-1", "--format=%s"]).trim(),
        "Publish: 첫 글"
    );
    let files = blog.git(&["show", "--name-only", "--format=", "-z", "HEAD"]);
    let files: Vec<_> = files.split_terminator('\0').collect();
    assert_eq!(
        files,
        [
            "content/posts/한글-글/index.md",
            "content/posts/한글-글/그림.png"
        ]
    );
    assert_eq!(
        blog.git(&["status", "--porcelain"]),
        " M config.toml\nA  staged.txt\n"
    );
    let remote = blog.git(&["ls-remote", "origin", "refs/heads/main"]);
    assert!(remote.starts_with(&head), "{remote}");

    let post = blog.ok(&["show", "한글-글"]);
    assert_eq!(post["draft"], false);
    assert_ne!(post["date"], OLD_DATE);
    assert_eq!(post["updated"], Value::Null);
    assert!(!blog
        .read("content/posts/한글-글/index.md")
        .contains("draft"));
}

#[test]
fn republishing_needs_a_change_and_records_updated() {
    let blog = Blog::new();
    publish_new(&blog, "a", "글");
    let (exit, error) = blog.fail(&["publish", "a"]);
    assert_eq!((exit, &error["code"]), (1, &json!("NOTHING_TO_PUBLISH")));

    let date = blog.ok(&["show", "a"])["date"].clone();
    blog.ok_with_stdin(&["set", "a", "--file", "-"], "고친 본문\n");
    let result = blog.ok(&["publish", "a", "--no-push"]);
    assert_eq!(result["action"], "update");
    assert_eq!(result["pushed"], false);
    assert_eq!(blog.git(&["log", "-1", "--format=%s"]).trim(), "Update: 글");
    let post = blog.ok(&["show", "a"]);
    assert_eq!(post["date"], date);
    assert!(post["updated"].is_string());
    assert_eq!(blog.ok(&["status"])["unpushed_commits"], 1);
}

#[test]
fn keep_date_leaves_the_draft_date() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "t"]);
    blog.ok(&["set", "a", "--date", OLD_DATE]);
    blog.ok(&["publish", "a", "--keep-date", "--no-push"]);
    assert_eq!(blog.ok(&["show", "a"])["date"], OLD_DATE);
}

#[test]
fn publish_refuses_a_post_that_fails_the_check() {
    let blog = Blog::new();
    blog.ok_with_stdin(&["new", "a", "--title", "t", "--file", "-"], "![x](x.png)");
    let before = blog.read("content/posts/a/index.md");
    let (exit, error) = blog.fail(&["publish", "a"]);
    assert_eq!((exit, &error["code"]), (1, &json!("CHECK_FAILED")));
    assert_eq!(error["details"][0]["code"], "MISSING_FILE");
    assert_eq!(blog.read("content/posts/a/index.md"), before);
    assert_eq!(blog.git(&["rev-list", "--count", "HEAD"]).trim(), "1");
}

fn assert_production_failure(blog: &Blog, action: &str, slug: &str) {
    let path = format!("content/posts/{slug}/index.md");
    let before = blog.read(&path);
    let head = blog.git(&["rev-parse", "HEAD"]);
    let (exit, error) = blog.fail(&[action, slug]);
    assert_eq!((exit, &error["code"]), (1, &json!("CHECK_FAILED")));
    assert_eq!(error["details"][0]["code"], "BUILD_FAILED");
    assert_eq!(blog.read(&path), before);
    assert_eq!(blog.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(blog.git(&["diff", "--cached", "--name-only"]), "");
}

#[test]
fn publish_restores_draft_linking_to_another_draft() {
    let blog = Blog::new();
    blog.ok(&["new", "b", "--title", "B"]);
    blog.ok_with_stdin(
        &["new", "a", "--title", "A", "--file", "-"],
        "[B](@/posts/b/index.md)",
    );
    assert_eq!(blog.ok(&["check", "a"])["ok"], true);
    assert_production_failure(&blog, "publish", "a");
}

#[test]
fn unpublish_restores_target_of_published_link() {
    let blog = Blog::new();
    publish_new(&blog, "b", "B");
    blog.ok_with_stdin(
        &["new", "a", "--title", "A", "--file", "-"],
        "[B](@/posts/b/index.md)",
    );
    blog.ok(&["publish", "a"]);
    assert_production_failure(&blog, "unpublish", "b");
}

#[test]
fn staged_bundle_changes_survive_both_commands() {
    let blog = Blog::new();
    publish_new(&blog, "a", "A");
    let path = "content/posts/a/index.md";
    blog.ok(&["set", "a", "--title", "staged"]);
    blog.git(&["add", path]);
    let staged = blog.read(path);
    blog.ok(&["set", "a", "--title", "working"]);
    let working = blog.read(path);
    for action in ["publish", "unpublish"] {
        assert_eq!(blog.fail(&[action, "a"]).1["code"], "STAGED_CHANGES");
        assert_eq!(blog.git(&["show", ":content/posts/a/index.md"]), staged);
        assert_eq!(blog.read(path), working);
    }
}

#[test]
fn deploy_workflow_requires_main_for_push_only() {
    let blog = Blog::new();
    blog.write(".github/workflows/deploy.yml", "on: push\n");
    publish_new(&blog, "b", "B");
    blog.ok(&["new", "a", "--title", "A"]);
    let head = blog.git(&["rev-parse", "HEAD"]);
    for switch in [&["switch", "-c", "feature"][..], &["switch", "--detach"]] {
        blog.git(switch);
        for args in [["publish", "a"], ["unpublish", "b"]] {
            assert_eq!(blog.fail(&args).1["code"], "WRONG_BRANCH");
            assert_eq!(blog.git(&["rev-parse", "HEAD"]), head);
        }
    }
    assert_eq!(blog.ok(&["publish", "a", "--no-push"])["pushed"], false);
}

#[test]
fn publishing_draft_with_new_date_clears_updated() {
    let blog = Blog::new();
    blog.write(
        "content/posts/a/index.md",
        "+++\ntitle = 'A'\ndate = 2020-01-01\nupdated = 2020-01-02\ndraft = true\n+++\n",
    );
    blog.ok(&["publish", "a"]);
    assert_eq!(blog.ok(&["show", "a"])["updated"], Value::Null);
}

#[test]
fn failed_commit_restores_the_post() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "t"]);
    let before = blog.read("content/posts/a/index.md");
    blog.write(
        ".git/hooks/pre-commit",
        "#!/bin/sh\necho 거부 >&2\nexit 1\n",
    );
    let hook = blog.root().join(".git/hooks/pre-commit");
    std::fs::set_permissions(hook, PermissionsExt::from_mode(0o755)).unwrap();

    let (exit, error) = blog.fail(&["publish", "a"]);
    assert_eq!((exit, &error["code"]), (1, &json!("GIT_FAILED")));
    assert!(error["message"].as_str().unwrap().contains("거부"));
    assert_eq!(blog.read("content/posts/a/index.md"), before);
    assert_eq!(blog.git(&["diff", "--cached", "--name-only"]), "");
}

#[test]
fn failed_push_reports_the_local_commit() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "t"]);
    blog.git(&["remote", "set-url", "origin", "../gone.git"]);
    let (exit, error) = blog.fail(&["publish", "a"]);
    assert_eq!((exit, &error["code"]), (1, &json!("GIT_FAILED")));
    let head = blog.git(&["rev-parse", "HEAD"]);
    assert_eq!(error["details"]["commit"], head.trim());
    assert_eq!(blog.ok(&["show", "a"])["draft"], false);
}

#[test]
fn unpublish_returns_the_post_to_draft() {
    let blog = Blog::new();
    publish_new(&blog, "a", "글");
    let result = blog.ok(&["unpublish", "a"]);
    assert_eq!(result["action"], "unpublish");
    assert_eq!(result["pushed"], true);
    assert_eq!(
        blog.git(&["log", "-1", "--format=%s"]).trim(),
        "Unpublish: 글"
    );
    assert_eq!(blog.git(&["status", "--porcelain"]), "");
    assert_eq!(blog.ok(&["show", "a"])["draft"], true);
    let (exit, error) = blog.fail(&["unpublish", "a"]);
    assert_eq!((exit, &error["code"]), (1, &json!("ALREADY_DRAFT")));
}

#[test]
fn status_summarises_posts_and_git() {
    let blog = Blog::new();
    publish_new(&blog, "공개", "글");
    blog.ok(&["new", "초안", "--title", "t"]);
    blog.write("content/posts/공개/그림.png", "");
    assert_eq!(
        blog.ok(&["status"]),
        json!({
            "root": blog.root(),
            "base_url": "https://example.test",
            "branch": "main",
            "drafts": 1,
            "published": 1,
            "changed_posts": ["공개", "초안"],
            "unpushed_commits": 0,
        })
    );
    blog.git(&["branch", "--unset-upstream"]);
    assert_eq!(blog.ok(&["status"])["unpushed_commits"], Value::Null);
}

#[test]
fn wait_confirms_the_public_page() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let blog = Blog::with_base_url(&format!("http://{}", listener.local_addr().unwrap()));
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = String::new();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        reader.read_line(&mut request).unwrap();
        while reader.read_line(&mut String::new()).unwrap() > 2 {}
        let page = "<h1>A &amp; B&#39;s 글</h1>";
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
            page.len()
        )
        .unwrap();
        request
    });
    blog.ok(&["new", "한글", "--title", "A & B's 글"]);
    let result = blog.ok(&["publish", "한글", "--wait"]);
    assert_eq!(result["live"], true);
    let request = server.join().unwrap();
    assert!(
        request.starts_with("GET /posts/%ED%95%9C%EA%B8%80/ "),
        "{request}"
    );
}
