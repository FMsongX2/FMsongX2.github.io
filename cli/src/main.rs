mod bundle;
mod check;
mod commands;
mod error;
mod git;
mod html;
mod post;
mod publish;
mod site;
mod time;

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{Args, Parser, Subcommand};
use serde::Serialize;
use serde_json::json;

use error::{Error, Result};
use publish::PublishOptions;
use site::Site;

/// Zola 블로그의 글을 관리합니다. 성공하면 stdout에 JSON 하나를 출력합니다.
#[derive(Parser)]
#[command(name = "blog", version, arg_required_else_help = false)]
struct Cli {
    /// 블로그 루트. 없으면 BLOG_ROOT, 그다음 현재 폴더의 상위에서 찾습니다
    #[arg(long, global = true, value_name = "DIR")]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 초안을 만듭니다
    New(NewArgs),
    /// 글 목록을 최신순으로 출력합니다
    List(ListArgs),
    /// 글 정보와 본문을 출력합니다
    Show { slug: String },
    /// 지정한 항목만 고칩니다
    Set {
        slug: String,
        #[command(flatten)]
        fields: SetFields,
    },
    /// 글과 사이트 빌드를 검사합니다. 문제가 있으면 종료 코드 1입니다
    Check {
        slug: Option<String>,
        /// zola build를 생략합니다
        #[arg(long)]
        no_build: bool,
    },
    /// 초안을 발행하거나 발행한 글의 수정본을 올립니다
    Publish {
        slug: String,
        /// 초안의 date를 그대로 둡니다
        #[arg(long)]
        keep_date: bool,
        /// 커밋만 합니다
        #[arg(long)]
        no_push: bool,
        /// 푸시한 뒤 공개 URL에 글이 보일 때까지 최대 5분 기다립니다
        #[arg(long)]
        wait: bool,
    },
    /// 발행한 글을 초안으로 되돌립니다
    Unpublish {
        slug: String,
        /// 커밋만 합니다
        #[arg(long)]
        no_push: bool,
    },
    /// 사이트와 git 상태를 출력합니다
    Status,
    /// 초안을 포함해 zola serve를 실행합니다
    Preview {
        #[arg(long, default_value_t = 1111)]
        port: u16,
    },
}

#[derive(Args)]
struct NewArgs {
    slug: String,
    #[arg(long)]
    title: String,
    /// 쉼표로 구분하거나 여러 번 씁니다
    #[arg(long, value_delimiter = ',')]
    tag: Vec<String>,
    #[arg(long)]
    category: Option<String>,
    #[arg(long)]
    description: Option<String>,
    /// 본문 Markdown 파일. `-`는 표준 입력
    #[arg(long, value_name = "PATH")]
    file: Option<PathBuf>,
}

#[derive(Args)]
struct ListArgs {
    #[arg(long, conflicts_with = "published")]
    drafts: bool,
    #[arg(long)]
    published: bool,
    #[arg(long)]
    tag: Option<String>,
    #[arg(long)]
    category: Option<String>,
}

#[derive(Args)]
#[group(required = true, multiple = true)]
struct SetFields {
    #[arg(long)]
    title: Option<String>,
    #[arg(long, conflicts_with = "no_description")]
    description: Option<String>,
    #[arg(long)]
    no_description: bool,
    /// 태그 전체를 바꿉니다. 빈 문자열이면 모두 지웁니다
    #[arg(long, value_delimiter = ',')]
    tag: Option<Vec<String>>,
    #[arg(long, conflicts_with = "no_category")]
    category: Option<String>,
    #[arg(long)]
    no_category: bool,
    /// 시간대가 포함된 RFC 3339 시각
    #[arg(long, value_name = "RFC3339")]
    date: Option<String>,
    /// 글 폴더 안의 이미지 파일
    #[arg(long, value_name = "FILE", conflicts_with = "no_thumbnail")]
    thumbnail: Option<String>,
    #[arg(long)]
    no_thumbnail: bool,
    /// 본문을 바꿀 Markdown 파일. `-`는 표준 입력
    #[arg(long, value_name = "PATH")]
    file: Option<PathBuf>,
}

fn main() -> ExitCode {
    let result = match Cli::try_parse() {
        Ok(cli) => run(cli),
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            print_text(&e.to_string()).map(|()| 0)
        }
        Err(e) => Err(usage_error(&e)),
    };
    ExitCode::from(result.unwrap_or_else(|error| {
        eprintln!("{}", json!({ "error": error }));
        error.exit_code
    }))
}

fn run(cli: Cli) -> Result<u8> {
    let site = Site::locate(cli.root)?;
    match cli.command {
        Cmd::New(args) => print_json(&commands::new(&site, &args)?),
        Cmd::List(args) => print_json(&commands::list(&site, &args)?),
        Cmd::Show { slug } => print_json(&commands::show(&site, &slug)?),
        Cmd::Set { slug, fields } => print_json(&commands::set(&site, &slug, &fields)?),
        Cmd::Check { slug, no_build } => {
            let report = check::run(&site, slug.as_deref(), !no_build)?;
            print_json(&report)?;
            return Ok(u8::from(!report.ok));
        }
        Cmd::Publish {
            slug,
            keep_date,
            no_push,
            wait,
        } => {
            let options = PublishOptions {
                keep_date,
                push: !no_push,
                wait,
            };
            print_json(&publish::publish(&site, &slug, &options)?)
        }
        Cmd::Unpublish { slug, no_push } => {
            print_json(&publish::unpublish(&site, &slug, !no_push)?)
        }
        Cmd::Status => print_json(&commands::status(&site)?),
        Cmd::Preview { port } => Err(commands::preview(&site, port)),
    }?;
    Ok(0)
}

fn print_json(value: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string(value).map_err(|e| Error::io("JSON 출력", &e.into()))?;
    print_text(&(text + "\n"))
}

fn print_text(text: &str) -> Result<()> {
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| Error::io("표준 출력", &e))
}

fn usage_error(error: &clap::Error) -> Error {
    let text = error.to_string();
    let reason = text.split("\n\n").next().unwrap_or_default();
    let reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
    Error::usage(
        format!(
            "명령 인자가 올바르지 않습니다: {}",
            reason.trim_start_matches("error: ")
        ),
        "`blog --help` 또는 `blog <명령> --help`로 사용법을 확인하세요.",
    )
}
