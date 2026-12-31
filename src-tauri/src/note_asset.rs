//! Local Markdown note assets.
//!
//! Native Markdown images normally resolve relative to the note file, with a
//! vault-root fallback for root-relative and vault-qualified paths. Reading
//! them as data URLs keeps the WebView on the app origin, works under the
//! existing CSP, and never exposes an arbitrary filesystem read command.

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
        return Err("只解析笔记库内的图片路径".to_string());
    }

    let note_rel = normalize_relative(note_rel_path)?;
    let note_dir = note_rel.parent().unwrap_or_else(|| Path::new(""));
    let source_path = clean_source.replace('\\', "/");
    let mut candidates = Vec::new();
    if let Some(root_rel) = source_path.strip_prefix('/') {
        candidates.push(normalize_relative(root_rel)?);
    } else {
        let note_target = normalize_relative(&note_dir.join(&source_path).to_string_lossy())?;
        candidates.push(note_target.clone());
        if let Ok(root_target) = normalize_relative(&source_path) {
            if root_target != note_target {
                candidates.push(root_target);
            }
        }
    }
    let extension = candidates[0]
        .extension()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "图片扩展名不支持".to_string())?;
    let mime = mime_for(extension).ok_or_else(|| "图片扩展名不支持".to_string())?;

    let vault_root = fs::canonicalize(vault).map_err(|error| format!("读取笔记库失败：{error}"))?;
    let mut missing = None;
    for target_rel in candidates {
        let full = vault_root.join(&target_rel);
        let full_resolved = match fs::canonicalize(&full) {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                missing = Some(format!("图片还没有同步到本机：{error}"));
                continue;
            }
            Err(error) => return Err(format!("读取图片失败：{error}")),
        };
        if !full_resolved.starts_with(&vault_root) {
            return Err("图片路径越出笔记库".to_string());
        }
        let metadata =
            fs::metadata(&full_resolved).map_err(|error| format!("读取图片失败：{error}"))?;
        if !metadata.is_file() {
            return Err("图片路径不是文件".to_string());
        }
        if metadata.len() as usize > MAX_IMAGE_BYTES {
            return Err(format!("图片超过 {} MB", MAX_IMAGE_BYTES / 1024 / 1024));
        }
        let bytes = fs::read(&full_resolved).map_err(|error| format!("读取图片失败：{error}"))?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Ok(format!("data:{mime};base64,{encoded}"));
    }
    Err(missing.unwrap_or_else(|| "图片还没有同步到本机".to_string()))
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
    fn resolves_vault_root_images_and_root_relative_paths() {
        let vault = temp_vault();
        fs::write(vault.join("notes/assets/pic.png"), b"\x89PNG\r\n\x1a\nfake").unwrap();
        let root_relative =
            note_asset_data(&vault, "notes/sub/note.md", "/notes/assets/pic.png").unwrap();
        assert!(root_relative.starts_with("data:image/png;base64,"));
        let fallback =
            note_asset_data(&vault, "notes/sub/note.md", "notes/assets/pic.png").unwrap();
        assert_eq!(fallback, root_relative);
        let _ = fs::remove_dir_all(vault);
    }

    #[test]
    fn rejects_escape_absolute_and_remote_paths() {
        let vault = temp_vault();
        fs::write(vault.join("notes/assets/pic.png"), b"x").unwrap();
        assert!(note_asset_data(&vault, "notes/sub/note.md", "../../../../secret.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "/../secret.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "/etc/passwd.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "https://example.com/a.png").is_err());
        assert!(note_asset_data(&vault, "notes/note.md", "../notes/assets/note.md").is_err());
        let _ = fs::remove_dir_all(vault);
    }
}
