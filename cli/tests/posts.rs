mod support;

use serde_json::{json, Value};
use support::{blog_command, failure, success, Blog};

#[test]
fn new_post_round_trips_through_list_and_show() {
    let blog = Blog::new();
    let body = "\u{feff}\n# 안녕\n\n본문 끝줄";
    let created = blog.ok_with_stdin(
        &[
            "new",
            "한글-글",
            "--title",
            "제목 \"하나\"",
            "--tag",
            "rust, zola",
            "--tag",
            "rust,도구",
            "--category",
            "연재",
            "--description",
            "소개",
            "--file",
            "-",
        ],
        body,
    );
    assert_eq!(created["slug"], "한글-글");
    assert_eq!(created["title"], "제목 \"하나\"");
    assert_eq!(created["draft"], true);
    assert_eq!(created["tags"], json!(["rust", "zola", "도구"]));
    assert_eq!(created["category"], "연재");
    assert_eq!(created["description"], "소개");
    assert_eq!(created["updated"], Value::Null);
    assert_eq!(created["thumbnail"], Value::Null);
    assert_eq!(created["url"], "https://example.test/posts/한글-글/");
    let path = blog.root().join("content/posts/한글-글/index.md");
    assert_eq!(created["path"], path.to_str().unwrap());
    let date = created["date"].as_str().unwrap();
    assert_eq!(date.len(), "2026-12-25T18:30:00+09:00".len());
    assert!(date.ends_with("+09:00"), "{date}");

    assert_eq!(
        blog.ok(&["list"]),
        json!({ "count": 1, "posts": [created] })
    );
    let mut shown = blog.ok(&["show", "한글-글"]);
    assert_eq!(
        shown.as_object_mut().unwrap().remove("body").unwrap(),
        "\n# 안녕\n\n본문 끝줄"
    );
    assert_eq!(shown, created);
    assert_eq!(blog.ok(&["check"])["ok"], true);
}

#[test]
fn new_refuses_existing_slug() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "처음"]);
    let (exit, error) = blog.fail(&["new", "a", "--title", "다시"]);
    assert_eq!((exit, &error["code"]), (1, &json!("ALREADY_EXISTS")));
    assert_eq!(blog.ok(&["show", "a"])["title"], "처음");
}

#[test]
fn new_refuses_slugs_that_would_not_match_the_url() {
    let blog = Blog::new();
    for slug in ["2026-12-25-글", "왜?", "c#", "_index", "tags", "categories"] {
        let (exit, error) = blog.fail(&["new", slug, "--title", "t"]);
        assert_eq!((exit, &error["code"]), (2, &json!("INVALID_ARGUMENT")));
    }
    assert_eq!(blog.ok(&["list"])["count"], 0);
}

#[test]
fn list_filters_and_sorts_by_instant() {
    let blog = Blog::new();
    for (slug, date, draft, tag) in [
        ("old", "2026-01-01T09:00:00+09:00", false, "a"),
        // 09:30+09:00보다 표기는 이르지만 실제로는 더 늦은 시각이다.
        ("new", "2026-01-01T01:00:00Z", true, "b"),
        ("mid", "2026-01-01T09:30:00+09:00", false, "b"),
    ] {
        blog.write(
            &format!("content/posts/{slug}/index.md"),
            &format!("+++\ntitle = \"{slug}\"\ndate = {date}\ndraft = {draft}\n[taxonomies]\ntags = [\"{tag}\"]\n+++\n"),
        );
    }
    let slugs = |args: &[&str]| -> Vec<String> {
        let list = blog.ok(args);
        let posts = list["posts"].as_array().unwrap();
        assert_eq!(list["count"], posts.len());
        posts
            .iter()
            .map(|post| post["slug"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(slugs(&["list"]), ["new", "mid", "old"]);
    assert_eq!(slugs(&["list", "--drafts"]), ["new"]);
    assert_eq!(slugs(&["list", "--published"]), ["mid", "old"]);
    assert_eq!(slugs(&["list", "--published", "--tag", "b"]), ["mid"]);
}

#[test]
fn list_names_the_file_with_broken_front_matter() {
    let blog = Blog::new();
    blog.write("content/posts/yaml/index.md", "---\ntitle: x\n---\n");
    let (exit, error) = blog.fail(&["list"]);
    assert_eq!((exit, &error["code"]), (1, &json!("BAD_FRONT_MATTER")));
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("yaml/index.md"), "{message}");
}

#[test]
fn set_changes_only_the_requested_fields() {
    let blog = Blog::new();
    let original = r#"+++
# 맨 위 주석
title = "원래 제목" # 제목 주석
weight = 3
date = 2026-01-01T09:00:00+09:00
# 소개 위 주석
description = "지울 소개"

[taxonomies]
tags = ["a"]
categories = ["연재"]

[extra]
custom   =   { keep = true }
+++
본문 +++ 은

그대로  
"#;
    blog.write("content/posts/a/index.md", original);
    blog.write("content/posts/a/cover.png", "");
    let post = blog.ok(&[
        "set",
        "a",
        "--title",
        "새 제목",
        "--no-description",
        "--tag",
        "x,y",
        "--no-category",
        "--date",
        "2026-02-01T00:00:00Z",
        "--thumbnail",
        "cover.png",
    ]);
    assert_eq!(post["title"], "새 제목");
    assert_eq!(post["category"], Value::Null);
    assert_eq!(post["thumbnail"], "cover.png");
    let expected = original
        .replace("원래 제목", "새 제목")
        .replace("2026-01-01T09", "2026-02-01T09")
        .replace("description = \"지울 소개\"\n", "")
        .replace("[\"a\"]", "[\"x\", \"y\"]")
        .replace("categories = [\"연재\"]\n", "")
        .replace("true }\n", "true }\nthumbnail = \"cover.png\"\n");
    assert_eq!(blog.read("content/posts/a/index.md"), expected);
}

#[test]
fn set_replaces_body_and_rejects_bad_input() {
    let blog = Blog::new();
    blog.ok_with_stdin(&["new", "a", "--title", "t", "--file", "-"], "이전");
    blog.ok_with_stdin(&["set", "a", "--file", "-"], "다음\n");
    assert_eq!(blog.ok(&["show", "a"])["body"], "다음\n");

    let before = blog.read("content/posts/a/index.md");
    for args in [
        &["set", "a"][..],
        &["set", "a", "--title", " "],
        &["set", "a", "--title", "한\n줄"],
        &["set", "a", "--date", "2026-01-01"],
        &["set", "a", "--thumbnail", "none.png"],
        &["set", "a", "--thumbnail", "../_index.md"],
        &["set", "a", "--category", "s", "--no-category"],
    ] {
        let (exit, error) = blog.fail(args);
        assert_eq!((exit, &error["code"]), (2, &json!("INVALID_ARGUMENT")));
    }
    assert_eq!(blog.read("content/posts/a/index.md"), before);
}

#[test]
fn check_reports_missing_files_until_they_exist() {
    let blog = Blog::new();
    let body = "![그림](fig.png)\n\n```md\n![예시](fenced.png)\n```\n";
    blog.ok_with_stdin(&["new", "a", "--title", "t", "--file", "-"], body);
    let output = blog.command(&["check", "a"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], false);
    assert_eq!(report["checked"], 1);
    let problems = report["problems"].as_array().unwrap();
    assert_eq!(problems.len(), 1, "{report}");
    assert_eq!(problems[0]["slug"], "a");
    assert_eq!(problems[0]["code"], "MISSING_FILE");
    assert!(problems[0]["message"].as_str().unwrap().contains("fig.png"));

    // GitHub Pages는 대소문자를 구분한다.
    blog.write("content/posts/a/FIG.png", "");
    let output = blog
        .command(&["check", "a", "--no-build"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));

    std::fs::remove_file(blog.root().join("content/posts/a/FIG.png")).unwrap();
    blog.write("content/posts/a/fig.png", "");
    assert_eq!(
        blog.ok(&["check", "a"]),
        json!({ "ok": true, "checked": 1, "problems": [] })
    );
}

#[test]
fn check_collects_metadata_and_build_problems() {
    let blog = Blog::new();
    blog.write("content/posts/bad/index.md", "본문뿐\n");
    blog.write(
        "content/posts/meta/index.md",
        &format!(
            "+++\ntitle = \" \"\ndescription = \"{}\"\n[taxonomies]\ncategories = [\"a\", \"b\"]\n[extra]\nthumbnail = \"no.png\"\n+++\n",
            "가".repeat(151)
        ),
    );
    blog.write(
        "content/posts/limit/index.md",
        &format!(
            "+++\ntitle = \"t\"\ndate = 2026-01-01\ndescription = \"{}\"\n+++\n",
            "가".repeat(150)
        ),
    );
    let output = blog.command(&["check"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["checked"], 3);
    let found: Vec<_> = report["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["slug"].as_str(), p["code"].as_str().unwrap()))
        .collect();
    assert_eq!(
        found,
        [
            (Some("bad"), "BAD_FRONT_MATTER"),
            (Some("meta"), "EMPTY_TITLE"),
            (Some("meta"), "MISSING_DATE"),
            (Some("meta"), "DESCRIPTION_TOO_LONG"),
            (Some("meta"), "TOO_MANY_CATEGORIES"),
            (Some("meta"), "MISSING_THUMBNAIL"),
            (None, "BUILD_FAILED"),
        ]
    );
}

#[test]
fn errors_are_json_with_documented_exit_codes() {
    let blog = Blog::new();
    let (exit, error) = blog.fail(&["show", "none"]);
    assert_eq!((exit, &error["code"]), (1, &json!("NOT_FOUND")));
    for slug in ["a/b", "../a", ".a", "a b", "_index", ""] {
        let (exit, error) = blog.fail(&["show", slug]);
        assert_eq!((exit, &error["code"]), (2, &json!("INVALID_ARGUMENT")));
    }
    for args in [&[][..], &["nope"], &["new", "a"], &["list", "--nope"]] {
        let (exit, _) = blog.fail(args);
        assert_eq!(exit, 2, "{args:?}");
    }
    let help = blog.command(&["--help"]).output().unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8(help.stdout).unwrap().contains("publish"));
}

#[test]
fn finds_the_site_from_nested_directory_env_and_option() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "t"]);
    let elsewhere = tempfile::tempdir().unwrap();

    let nested = blog.root().join("content/posts/a");
    let list = success(blog_command(&nested).arg("list").output().unwrap());
    assert_eq!(list["count"], 1);

    let mut from_env = blog_command(elsewhere.path());
    from_env.arg("list").env("BLOG_ROOT", blog.root());
    assert_eq!(success(from_env.output().unwrap())["count"], 1);

    let mut from_option = blog_command(elsewhere.path());
    from_option.args(["list", "--root"]).arg(blog.root());
    assert_eq!(success(from_option.output().unwrap())["count"], 1);

    let (exit, error) = failure(blog_command(elsewhere.path()).arg("list").output().unwrap());
    assert_eq!((exit, &error["code"]), (1, &json!("NO_SITE")));
}

#[test]
fn set_accepts_shared_cover_and_rejects_invalid_paths() {
    let blog = Blog::new();
    blog.write("static/covers/gcp.png", "");
    blog.write("static/style.css", "");
    blog.ok(&["new", "a", "--title", "t"]);

    let updated = blog.ok(&["set", "a", "--thumbnail", "covers/gcp.png"]);
    assert_eq!(updated["thumbnail"], "covers/gcp.png");
    assert_eq!(blog.ok(&["check", "a"])["ok"], true);

    blog.write("content/posts/a/covers/private.png", "");
    blog.write("content/posts/a/notes.MD", "");
    for ch in ['#', '?', '%', '"', '\'', '<', '>', ' ', '\t', '\x01'] {
        let file = format!("cover{ch}1.png");
        blog.write(&format!("content/posts/a/{file}"), "");
        assert_eq!(
            blog.fail(&["set", "a", "--thumbnail", &file]).1["code"],
            "INVALID_ARGUMENT"
        );
    }
    for bad in [
        "covers/missing.png",
        "covers/GCP.png",
        "covers/../style.css",
        "covers/private.png",
        "index.md",
        "notes.MD",
    ] {
        let (exit, error) = blog.fail(&["set", "a", "--thumbnail", bad]);
        assert_eq!(
            (exit, &error["code"]),
            (2, &json!("INVALID_ARGUMENT")),
            "{bad}"
        );
    }
    assert_eq!(blog.ok(&["show", "a"])["thumbnail"], "covers/gcp.png");
}

fn check_problems(blog: &Blog) -> Vec<Value> {
    let output = blog
        .command(&["check", "a", "--no-build"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let mut report: Value = serde_json::from_slice(&output.stdout).unwrap();
    serde_json::from_value(report["problems"].take()).unwrap()
}

#[test]
fn rejects_symlinked_posts_and_assets() {
    use std::os::unix::fs::symlink;

    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "original"]);
    let posts = blog.root().join("content/posts");
    symlink("a", posts.join("alias")).unwrap();
    std::fs::create_dir(posts.join("linked")).unwrap();
    symlink("../a/index.md", posts.join("linked/index.md")).unwrap();
    for slug in ["alias", "linked"] {
        assert_eq!(
            blog.fail(&["set", slug, "--title", "changed"]).1["code"],
            "NOT_FOUND"
        );
    }
    assert_eq!(blog.ok(&["show", "a"])["title"], "original");

    blog.write("outside/real.png", "image");
    symlink("../../../outside/real.png", posts.join("a/link.png")).unwrap();
    symlink("../../../outside", posts.join("a/images")).unwrap();
    for file in ["link.png", "images/real.png"] {
        assert!(posts.join("a").join(file).is_file());
        assert_eq!(
            blog.fail(&["set", "a", "--thumbnail", file]).1["code"],
            "INVALID_ARGUMENT"
        );
    }
    blog.ok_with_stdin(&["set", "a", "--file", "-"], "![x](images/real.png)");
    assert_eq!(check_problems(&blog)[0]["code"], "MISSING_FILE");
}

#[test]
fn check_rejects_directory_images_but_accepts_nested_files() {
    let blog = Blog::new();
    blog.ok_with_stdin(
        &["new", "a", "--title", "t", "--file", "-"],
        "![x](files) [pdf](files/a.pdf#page=2)",
    );
    blog.write("content/posts/a/files/a.pdf", "pdf");
    let problems = check_problems(&blog);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0]["code"], "MISSING_FILE");
    assert!(problems[0]["message"].as_str().unwrap().ends_with("files"));
}

#[test]
fn unsafe_taxonomy_terms_fail_new_set_and_check() {
    let blog = Blog::new();
    blog.ok(&["new", "a", "--title", "t"]);
    for term in ["C#", "A/B", "100%", "a?b", r"a\b", "a\tb"] {
        for (option, key) in [("--tag", "tags"), ("--category", "categories")] {
            for args in [
                &["new", "b", "--title", "t", option, term][..],
                &["set", "a", option, term],
            ] {
                let (exit, error) = blog.fail(args);
                assert_eq!((exit, &error["code"]), (2, &json!("INVALID_ARGUMENT")));
            }
            blog.write(
                "content/posts/a/index.md",
                &format!(
                    "+++\ntitle = 't'\ndate = 2020-01-01\n[taxonomies]\n{key} = [{term:?}]\n+++\n"
                ),
            );
            assert_eq!(check_problems(&blog)[0]["code"], "INVALID_TAXONOMY_TERM");
        }
    }
}
