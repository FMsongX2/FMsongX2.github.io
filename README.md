# FMsongX2.log

<https://fmsongx2.github.io> 블로그의 원본입니다. [Zola](https://www.getzola.org) 0.23.6으로 빌드하고, `main`에 푸시하면 GitHub Actions가 GitHub Pages에 배포합니다. 화면은 velog의 개인 블로그 화면을 따릅니다.

## 구조

| 경로 | 내용 |
|---|---|
| `config.toml` | 사이트 주소, 블로그 제목, 프로필(`[extra]`) |
| `content/posts/<slug>/index.md` | 글. 이미지는 같은 폴더에 둡니다. |
| `content/about.md` | 소개 탭 본문 |
| `templates/`, `sass/`, `static/` | 화면 |
| `cli/` | 글을 관리하는 `blog` CLI ([사용법](cli/README.md)) |

## 글 쓰기

```sh
brew install zola
cargo install --path cli

blog new first-post --title "첫 글" --tag rust
blog preview                      # http://127.0.0.1:1111, 초안 포함
blog publish first-post --wait    # 커밋, 푸시, 배포 확인
```

글 앞머리는 TOML입니다.

```toml
+++
title = "제목"
date = 2026-12-25T18:30:00+09:00
description = "목록에 보이는 소개글"
draft = true

[taxonomies]
tags = ["rust", "zola"]
series = ["시리즈 이름"]

[extra]
thumbnail = "cover.png"
+++
```

`draft = true`인 글은 배포되지 않습니다. 글 본문의 `{{ }}`와 `{% %}`는 템플릿으로 처리하지 않고 그대로 보여 줍니다.

## 주소

| 화면 | 주소 |
|---|---|
| 글 목록 | `/` |
| 글 | `/posts/<slug>/` |
| 태그별 글 | `/posts/tags/<태그>/` |
| 시리즈 목록 | `/series/` |
| 시리즈 | `/posts/series/<이름>/` |
| 소개 | `/about/` |

## 라이선스

외부에서 가져온 디자인, 아이콘, 글꼴의 출처와 라이선스는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
