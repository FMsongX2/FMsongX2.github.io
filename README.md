# hajung.log

<https://fmsongx2.github.io> 블로그의 원본입니다. [Zola](https://www.getzola.org) 0.23.6으로 빌드하고, `main`에 푸시하면 GitHub Actions가 GitHub Pages에 배포합니다. 화면은 [Chirpy](https://github.com/cotes2020/jekyll-theme-chirpy) 테마를 Zola로 옮긴 것입니다.

## 구조

| 경로 | 내용 |
|---|---|
| `config.toml` | 사이트 주소, 블로그 제목, 프로필(`[extra]`) |
| `content/posts/<slug>/index.md` | 글. 이미지는 같은 폴더에 둡니다. |
| `content/about/_index.md` | 정보 탭 본문 |
| `templates/`, `styles/`, `static/` | 화면. `static/style.css`는 `styles/`에서 만든 파일입니다. |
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
categories = ["Cloud"]
tags = ["gcp", "iam"]

[extra]
thumbnail = "cover.png"
+++
```

`draft = true`인 글은 배포되지 않습니다. 글 본문의 `{{ }}`와 `{% %}`는 템플릿으로 처리하지 않고 그대로 보여 줍니다.

## 스타일 수정

이 블로그만의 스타일은 `styles/style.scss`에 적고, 원본인 `styles/chirpy/`는 고치지 않습니다. 고친 뒤 컴파일해서 `static/style.css`까지 커밋합니다. Zola에 내장된 Sass 컴파일러는 Chirpy 스타일의 일부 규칙을 빠뜨려서 쓰지 않습니다.

```sh
npx sass@2.3.0 --no-source-map --style=compressed styles/style.scss static/style.css
```

## 주소

| 화면 | 주소 |
|---|---|
| 글 목록 | `/`, `/page/2/` |
| 글 | `/posts/<slug>/` |
| 카테고리 목록과 카테고리 | `/categories/`, `/posts/categories/<이름>/` |
| 태그 목록과 태그 | `/tags/`, `/posts/tags/<태그>/` |
| 아카이브 | `/archives/` |
| 정보 | `/about/` |

## 라이선스

외부에서 가져온 테마, 아이콘, 글꼴의 출처와 라이선스는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
