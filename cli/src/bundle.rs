use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path};

/// `dir` 안에 상대 경로 `target`이 있는지 확인한다.
///
/// macOS 파일 시스템은 대소문자를 구분하지 않지만 GitHub Pages는 구분하므로
/// 대소문자만 다른 이름은 없는 것으로 본다. `dir` 밖을 가리키는 경로도 마찬가지다.
pub fn contains(dir: &Path, target: &str) -> bool {
    if !fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) {
        return false;
    }
    let mut current = dir.to_path_buf();
    for component in Path::new(target).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if current != dir => {
                current.pop();
            }
            Component::Normal(name) => {
                current.push(name);
                if !fs::symlink_metadata(&current).is_ok_and(|meta| !meta.is_symlink())
                    || !has_entry(current.parent().unwrap(), name)
                {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

fn has_entry(dir: &Path, name: &OsStr) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    let folded = name.to_string_lossy().to_lowercase();
    let mut differs_in_case = false;
    for entry in entries.flatten() {
        let found = entry.file_name();
        if found == name {
            return true;
        }
        differs_in_case |= found.to_string_lossy().to_lowercase() == folded;
    }
    // 여기서 이름이 전혀 다르면 한글 자모 분리(NFD)처럼 정규화만 다른 경우다.
    !differs_in_case
}
