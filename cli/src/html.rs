/// HTML 조각에 있는 모든 `<img>`의 `src` 값. 주석 안은 건너뛴다.
pub fn image_sources(html: &str) -> Vec<String> {
    let mut sources = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        let is_image = rest.get(..3).is_some_and(|n| n.eq_ignore_ascii_case("img"))
            && rest[3..].starts_with(|c: char| c.is_ascii_whitespace() || c == '/');
        if is_image {
            let (source, after) = source_attribute(&rest[3..]);
            sources.extend(source.map(unescape));
            rest = after;
        }
    }
    sources
}

/// 태그 이름 뒤부터 `>`까지 속성을 읽어 `src` 값과 태그 뒤의 나머지를 돌려준다.
fn source_attribute(tag: &str) -> (Option<&str>, &str) {
    let is_gap = |c: char| c.is_ascii_whitespace() || c == '/';
    let mut source = None;
    let mut rest = tag.trim_start_matches(is_gap);
    while !rest.is_empty() && !rest.starts_with('>') {
        let first = rest.chars().next().map_or(0, char::len_utf8);
        let name_end = rest[first..]
            .find(|c: char| is_gap(c) || c == '=' || c == '>')
            .map_or(rest.len(), |i| i + first);
        let name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        if let Some(after) = rest.strip_prefix('=') {
            let value = after.trim_start();
            let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''));
            let (value, after) = match quote {
                Some(quote) => value[1..].split_once(quote).unwrap_or((&value[1..], "")),
                None => value.split_at(
                    value
                        .find(|c: char| c.is_ascii_whitespace() || c == '>')
                        .unwrap_or(value.len()),
                ),
            };
            if source.is_none() && name.eq_ignore_ascii_case("src") {
                source = Some(value);
            }
            rest = after;
        }
        rest = rest.trim_start_matches(is_gap);
    }
    (source, rest)
}

/// 템플릿이 텍스트를 이스케이프할 때 쓰는 문자 참조를 되돌린다.
pub fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#x2F;", "/")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_src_after_multibyte_attribute() {
        assert_eq!(image_sources(r#"<img 설명="그림" src="a.png">"#), ["a.png"]);
    }

    #[test]
    fn finds_sources_in_varied_markup() {
        let html = concat!(
            r#"<p><IMG alt="a > b" SRC='하나.png'/><img src=two.png>"#,
            r#"<!-- <img src="comment.png"> --><img data-src="lazy.png" src = "a&amp;b.png">"#,
            r#"<image src="svg.png"><img alt><img src="unterminated"#,
        );
        assert_eq!(
            image_sources(html),
            ["하나.png", "two.png", "a&b.png", "unterminated"]
        );
    }
}
