# blog

이 저장소의 Zola 블로그 글을 관리하는 CLI입니다. 코딩 에이전트가 쓰기 쉽도록 결과를 JSON으로 출력합니다.

## 설치

저장소 루트에서 실행합니다. `git`, `zola`가 PATH에 있어야 하고 `publish --wait`에는 `curl`도 필요합니다.

```sh
cargo install --path cli
```

## 명령

| 명령 | 하는 일 |
|---|---|
| `blog new <slug> --title <제목> [--tag a,b] [--category <이름>] [--description <소개>] [--file <경로\|->]` | 초안을 만듭니다. |
| `blog list [--drafts \| --published] [--tag <태그>] [--category <이름>]` | 글 목록을 최신순으로 출력합니다. |
| `blog show <slug>` | 글 정보와 본문을 출력합니다. |
| `blog set <slug> [옵션]` | 지정한 항목만 고칩니다. |
| `blog check [<slug>] [--no-build]` | 메타데이터, 본문이 가리키는 파일, 사이트 빌드를 검사합니다. |
| `blog publish <slug> [--keep-date] [--no-push] [--wait]` | 초안을 발행하거나 발행한 글의 수정본을 커밋하고 푸시합니다. |
| `blog unpublish <slug> [--no-push]` | 발행한 글을 초안으로 되돌려 커밋하고 푸시합니다. |
| `blog status` | 글 수, 커밋하지 않은 글, 푸시하지 않은 커밋 수를 출력합니다. |
| `blog preview [--port 1111]` | 초안을 포함해 `zola serve`를 실행합니다. |

`set` 옵션은 `--title`, `--description`/`--no-description`, `--tag`, `--category`/`--no-category`, `--date <RFC 3339>`, `--thumbnail <파일>`/`--no-thumbnail`, `--file <경로|->`입니다. `--tag`는 태그 전체를 바꾸며 `--tag ""`는 모두 지웁니다. `--thumbnail`에는 글 폴더(`content/posts/<slug>/`) 안의 파일이나 `static/covers/` 안의 공용 로고(예: `covers/gcp.png`)를 쓸 수 있습니다.

`--file -`는 본문을 표준 입력에서 읽습니다. 이미지는 `content/posts/<slug>/`에 직접 넣고 본문에서 파일 이름으로 참조합니다.

```sh
blog new rust-cli --title "Rust로 CLI 만들기" --tag rust,cli --file draft.md
cp cover.png content/posts/rust-cli/
blog set rust-cli --thumbnail cover.png
blog publish rust-cli --wait
```

## 사이트 찾기

`--root <폴더>`, 환경 변수 `BLOG_ROOT`, 현재 폴더에서 위로 올라가며 찾은 첫 사이트 순서로 정합니다. 사이트 루트에는 `config.toml`과 `content/posts/`가 있어야 합니다.

## slug

폴더 이름이자 URL입니다. 한글을 쓸 수 있습니다. 공백, 제어 문자, `/`, `\`를 포함하거나 `.`, `-`로 시작할 수 없습니다. `_index`, `tags`, `categories`는 예약된 이름이라 쓸 수 없습니다.

`new`는 Zola가 URL에서 바꾸거나 주소에서 특별한 뜻을 갖는 이름도 거절합니다. `: ? * " < > | # %`를 포함한 이름, `.`로 끝나는 이름, `2026-12-25-글`처럼 날짜로 시작하는 이름입니다. `config.toml`에 `slugify.paths_keep_dates = true`가 있으면 날짜로 시작해도 됩니다.

## 검사와 발행

태그와 카테고리에 `#`, `%`, `/`, `?`, `\`와 제어 문자를 쓸 수 없습니다. 글 폴더와 `index.md`, 본문 파일, 썸네일 경로에 심볼릭 링크를 쓸 수 없습니다. `covers/`로 시작하는 썸네일은 `static/covers/`에서만 찾습니다. 썸네일은 `.md`가 아닌 일반 파일이어야 하며 경로에 공백, 제어 문자, `#`, `?`, `%`, `"`, `'`, `<`, `>`, `\`를 쓸 수 없습니다.

`check`는 초안을 포함해 빌드합니다. `publish`와 `unpublish`는 커밋 전에 변경된 상태로 초안을 제외한 빌드도 검사하고, 실패하면 글을 원래대로 되돌립니다. 초안을 발행할 때 `--keep-date`가 없으면 `date`를 새로 쓰고 이전 `updated`를 지웁니다.

글 폴더에 스테이징된 변경이 있으면 `STAGED_CHANGES`로 중단합니다. `.github/workflows/deploy.yml`이 있으면 `main`에서만 푸시할 수 있습니다(`WRONG_BRANCH`). 로컬 커밋만 하려면 `--no-push`를 쓰세요.

## 출력과 종료 코드

성공하면 stdout에 JSON 하나를 출력합니다. `preview`, `--help`, `--version`은 예외입니다. 실패하면 stderr에 다음 형식으로 출력합니다.

```json
{"error":{"code":"NOT_FOUND","message":"글을 찾을 수 없습니다: a","hint":"`blog list`로 slug를 확인하세요."}}
```

| 종료 코드 | 뜻 |
|---|---|
| 0 | 성공 |
| 1 | 실행 오류. `check`에서 문제를 찾았을 때도 1이며, 이때 결과 JSON은 stdout에 나옵니다. |
| 2 | 인자 오류(`INVALID_ARGUMENT`) |

`CHECK_FAILED`의 `details`에는 검사 문제 목록이 들어 있습니다. 푸시만 실패한 `GIT_FAILED`의 `details.commit`은 로컬에 남은 커밋입니다. 원인을 해결한 뒤 `git push`를 실행하세요.

`publish`의 `live`는 공개 URL에서 글 제목을 확인하면 `true`, 5분 안에 확인하지 못하면 `false`, 확인하지 않았으면 `null`입니다. 이미 공개된 글을 수정한 경우에는 이전 내용이 보이는 동안에도 `true`가 될 수 있습니다.
