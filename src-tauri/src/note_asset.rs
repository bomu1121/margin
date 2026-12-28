//! Local Markdown note assets.
//!
//! Native Markdown writes images relative to the note file. Reading them as
//! data URLs keeps the WebView on the app origin, works under the existing CSP,
//! and never exposes an arbitrary filesystem read command.

use std::fs;
use std::path::{Component, Path, PathBuf};

use base64::Engine;

const MAX_IMAGE_BYTES: usize = 12 * 1024 * 1024;

fn mime_for(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "avif" => Some("image/avif"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

fn normalize_relative(input: &str) -> Result<PathBuf, String> {
    let normalized = input.trim().replace('\\', "/");
    if normalized.is_empty() || normalized.starts_with('/') || normalized.starts_with("//") {
        return Err("图片路径不合法".to_string());
    }
    let mut output = PathBuf::new();
    for component in Path::new(&normalized).components() {
        match component {
            Component::Normal(part) => output.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !output.pop() {
                    return Err("图片路径越出笔记库".to_string());
                }
            }
            _ => return Err("图片路径不合法".to_string()),
        }
    }
    if output.as_os_str().is_empty() {
        return Err("图片路径不合法".to_string());
    }
    Ok(output)
}

pub fn note_asset_data(vault: &Path, note_rel_path: &str, source: &str) -> Result<String, String> {
    let clean_source = source
        .trim()
        .split(|value| value == '?' || value == '#')
        .next()
        .unwrap_or("")
        .trim();
    if clean_source.is_empty() {
        return Err("图片路径为空".to_string());
    }
    let lower = clean_source.to_ascii_lowercase();
    if lower.starts_with("http:")
        || lower.starts_with("https:")
        || lower.starts_with("data:")
        || lower.starts_with("blob:")
        || lower.starts_with("asset:")
        || lower.starts_with("//")
    {
        return Err("只解析笔记库内的相对图片路径".to_string());
    }

    let note_rel = normalize_relative(note_rel_path)?;
    let note_dir = note_rel.parent().unwrap_or_else(|| Path::new(""));
    let target_rel = normalize_relative(
        &note_dir.join(clean_source.replace('\\', "/")).to_string_lossy(),
    )?;
    let extension = target_rel
        .extension()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "图片扩展名不支持".to_string())?;
    let mime = mime_for(extension).ok_or_else(|| "图片扩展名不支持".to_string())?;

    let vault_root = fs::canonicalize(vault).map_err(|error| format!("读取笔记库失败：{error}"))?;
    let full = vault.join(&target_rel);
    let full_resolved =
        fs::canonicalize(&full).map_err(|error| format!("图片还没有同步到本机：{error}"))?;
    if !full_resolved.starts_with(&vault_root) {
        return Err("图片路径越出笔记库".to_string());
    }
    let metadata = fs::metadata(&full_resolved).map_err(|error| format!("读取图片失败：{error}"))?;
    if !metadata.is_file() {
        return Err("图片路径不是文件".to_string());
    }
    if metadata.len() as usize > MAX_IMAGE_BYTES {
        return Err(format!("图片超过 {} MB", MAX_IMAGE_BYTES / 1024 / 1024));
    }
    let bytes = fs::read(&full_resolved).map_err(|error| format!("读取图片失败：{error}"))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_vault() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yebian-note-asset-{}-{}",
            std::process::id(),
            Uuid::new_v4()
        ));
        fs::create_dir_all(dir.join("notes/assets")).unwrap();
        dir
    }

    #[test]
    fn resolves_images_relative_to_the_note_folder() {
        let vault = temp_vault();
        fs::write(vault.join("notes/assets/pic.png"), b"\x89PNG\r\n\x1a\nfake").unwrap();
        let data = note_asset_data(&vault, "notes/sub/note.md", "../assets/pic.png").unwrap();
        assert!(data.starts_with("data:image/png;base64,"));
        let _ = fs::remove_dir_all(vault);
    }

    #[test]
    fn rejects_escape_absolute_and_remote_paths() {
        let vault = temp_vault();
        fs::write(vault.join("notes/assets/pic.png"), b"x").unwrap();
        assert!(note_asset_data(&vault, "notes/sub/note.md", "../../../../secret.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "/etc/passwd.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "https://example.com/a.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "../notes/assets/note.md").is_err());
        let _ = fs::remove_dir_all(vault);
    }
}
