//! R7 whole-note reading layout.
//!
//! Turns one published Markdown note into a self-contained HTML document.
//! The renderer is deliberately deterministic and offline: no model calls, no
//! network access, no scripts. Every element is derived from the real body
//! structure and real metadata so the same note always renders the same way.

use super::checkpoint::sha256_bytes;

pub(crate) const RENDERER: &str = "editorial-layout.r7";
pub(crate) const TEMPLATE: &str = "r7";

const LAYOUT_CSS: &str = include_str!("editorial_layout.css");

pub struct LayoutInput<'a> {
    pub title: &'a str,
    pub body: &'a str,
    pub tags: &'a [String],
    pub source_label: &'a str,
    pub source_author: &'a str,
    pub source_url: &'a str,
    pub published_at: &'a str,
    pub generated_at: &'a str,
}

pub struct RenderedLayout {
    pub html: String,
    pub body_hash: String,
    pub visual_count: usize,
}

/// Unified body hash: trimmed bytes of the canonical body (`ensure_body`).
pub fn body_hash(body: &str) -> String {
    sha256_bytes(body.trim().as_bytes())
}

#[derive(Debug, Clone)]
enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
enum Block {
    Paragraph(String),
    Subheading { level: usize, text: String },
    List { ordered: bool, start: Option<u64>, items: Vec<String> },
    Quote(Vec<String>),
    Code { lang: String, text: String },
    Table { header: Vec<String>, align: Vec<Alignment>, rows: Vec<Vec<String>> },
    Image { alt: String, src: String, title: Option<String> },
    Rule,
    Skip,
}

#[derive(Debug, Clone)]
struct Chapter {
    num: String,
    title: String,
    blocks: Vec<Block>,
}

pub fn render(input: &LayoutInput<'_>) -> RenderedLayout {
    let lines = normalize_source(input.body);
    let parsed = parse_blocks(&lines, input.title);
    let title = if parsed.title.trim().is_empty() {
        let fallback = input.title.trim();
        if fallback.is_empty() {
            "未命名".to_string()
        } else {
            fallback.to_string()
        }
    } else {
        parsed.title.clone()
    };
    let tags = clean_tags(input.tags);
    let char_count = count_chars(&parsed);

    let mut renderer = Renderer {
        source_label: input.source_label.trim(),
        source_author: input.source_author.trim(),
        source_url: input.source_url.trim(),
        title: &title,
        plate_counter: 0,
        chapter_title: String::new(),
    };

    // Lead: first paragraph becomes the standfirst, the rest stay as lead-p.
    let mut standfirst: Option<String> = None;
    let mut lead_more_blocks: Vec<Block> = Vec::new();
    for block in &parsed.lead {
        if standfirst.is_none() {
            if let Block::Paragraph(text) = block {
                standfirst = Some(text.clone());
                continue;
            }
        }
        lead_more_blocks.push(block.clone());
    }
    let mut lead_more_html = String::new();
    for block in &lead_more_blocks {
        match block {
            Block::Paragraph(text) => {
                lead_more_html.push_str(&format!(
                    "<p class=\"lead-p\">{}</p>\n",
                    inline_to_html(text)
                ));
            }
            other => {
                lead_more_html.push_str(&renderer.render_block(other));
            }
        }
    }

    let toc_html = render_toc(&parsed.chapters);
    let masthead = render_masthead(
        &title,
        &tags,
        input,
        char_count,
        parsed.chapters.len(),
        &standfirst,
        &toc_html,
    );

    let mut chapters_html = String::new();
    if !lead_more_html.trim().is_empty() {
        chapters_html.push_str(&format!(
            "<section class=\"chapter lead-more\">\n<div class=\"frame\">\n<div class=\"chapter-grid\">\n{lead_more_html}</div>\n</div>\n</section>\n"
        ));
    }
    for (index, chapter) in parsed.chapters.iter().enumerate() {
        renderer.chapter_title = chapter.title.clone();
        let mut first_paragraph = true;
        let mut blocks_html = String::new();
        for block in &chapter.blocks {
            blocks_html.push_str(&renderer.render_block_with_first(block, &mut first_paragraph));
        }
        let id = format!("ch-{:02}", index + 1);
        chapters_html.push_str(&format!(
            "<section class=\"chapter\" id=\"{id}\">\n<div class=\"frame\">\n<div class=\"chapter-grid\">\n<div class=\"ch-rule\"></div>\n<div class=\"ch-num\" aria-hidden=\"true\">{num}</div>\n<h2 class=\"ch-title\">{title}</h2>\n{blocks_html}</div>\n</div>\n</section>\n",
            num = escape_html(&chapter.num),
            title = inline_to_html(&chapter.title),
        ));
    }

    let coda_html = match &parsed.coda {
        Some(text) => format!(
            "<section class=\"coda\" id=\"coda\">\n<div class=\"frame\">\n<div class=\"coda-grid\">\n<div class=\"coda-mark\"><span class=\"co-sq\" aria-hidden=\"true\"></span><span class=\"coda-k\">尾声</span></div>\n<p class=\"coda-p\">{}<span class=\"end-mark\" aria-hidden=\"true\"></span></p>\n</div>\n</div>\n</section>\n",
            inline_to_html(text)
        ),
        None => String::new(),
    };

    let plate_count = renderer.plate_counter;
    let pull_count = count_pulls_in_chapters(&parsed);

    let colophon = render_colophon(
        input,
        &tags,
        char_count,
        parsed.chapters.len(),
        plate_count,
        pull_count,
    );

    let main_content = format!(
        "<main id=\"top\">\n{masthead}\n{chapters_html}{coda_html}</main>\n"
    );
    let visual_count = main_content.matches("class=\"plate\"").count()
        + main_content.matches("class=\"pull\"").count();

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"zh-CN\" data-theme=\"neutral\" data-mode=\"light\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title} ｜ 文溯</title>\n<style>\n{LAYOUT_CSS}\n</style>\n</head>\n<body>\n{main_content}{colophon}</body>\n</html>\n",
        title = escape_html(&title),
    );

    RenderedLayout {
        html,
        body_hash: body_hash(input.body),
        visual_count,
    }
}

struct ParsedNote {
    title: String,
    lead: Vec<Block>,
    chapters: Vec<Chapter>,
    coda: Option<String>,
}

fn parse_blocks(lines: &[String], fallback_title: &str) -> ParsedNote {
    let mut title = String::new();
    let mut lead: Vec<Block> = Vec::new();
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut saw_h1 = false;
    let mut i = 0usize;

    let push_block = |block: Block,
                      lead: &mut Vec<Block>,
                      chapters: &mut Vec<Chapter>| {
        if let Some(chapter) = chapters.last_mut() {
            chapter.blocks.push(block);
        } else {
            lead.push(block);
        }
    };

    while i < lines.len() {
        let line = &lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some((fence_char, fence_len, lang)) = fence_open(line) {
            let mut content = Vec::new();
            let mut j = i + 1;
            while j < lines.len() && !is_fence_close(&lines[j], fence_char, fence_len) {
                content.push(lines[j].as_str());
                j += 1;
            }
            let text = content.join("\n");
            let next = if j < lines.len() { j + 1 } else { j };
            let lower_lang = lang.to_ascii_lowercase();
            if lower_lang == "html" && looks_like_legacy_visual(&text) {
                push_block(Block::Skip, &mut lead, &mut chapters);
            } else {
                push_block(Block::Code { lang, text }, &mut lead, &mut chapters);
            }
            i = next;
            continue;
        }
        if !saw_h1 && lead.is_empty() && chapters.is_empty() {
            if let Some(rest) = trimmed.strip_prefix("# ") {
                title = rest.trim().to_string();
                saw_h1 = true;
                i += 1;
                continue;
            }
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            let (num, heading) = parse_heading(rest);
            let index = chapters.len() + 1;
            chapters.push(Chapter {
                num: num.unwrap_or_else(|| format!("{:02}", index)),
                title: if heading.is_empty() {
                    "未命名章节".to_string()
                } else {
                    heading
                },
                blocks: Vec::new(),
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            let (num, heading) = parse_heading(rest);
            let index = chapters.len() + 1;
            chapters.push(Chapter {
                num: num.unwrap_or_else(|| format!("{:02}", index)),
                title: if heading.is_empty() {
                    "未命名章节".to_string()
                } else {
                    heading
                },
                blocks: Vec::new(),
            });
            i += 1;
            continue;
        }
        if let Some(hashes) = heading_hashes(trimmed) {
            let level = hashes;
            let text = trimmed[level..].trim().to_string();
            if !text.is_empty() {
                push_block(
                    Block::Subheading { level, text },
                    &mut lead,
                    &mut chapters,
                );
            }
            i += 1;
            continue;
        }
        if is_rule(trimmed) {
            push_block(Block::Rule, &mut lead, &mut chapters);
            i += 1;
            continue;
        }
        if line.trim_start().starts_with('>') {
            let (block, next) = collect_quote(lines, i);
            push_block(block, &mut lead, &mut chapters);
            i = next;
            continue;
        }
        if is_table_start(lines, i) {
            let (block, next) = collect_table(lines, i);
            push_block(block, &mut lead, &mut chapters);
            i = next;
            continue;
        }
        if list_marker(line).is_some() {
            let (block, next) = collect_list(lines, i);
            push_block(block, &mut lead, &mut chapters);
            i = next;
            continue;
        }
        if let Some((alt, src, img_title)) = parse_standalone_image(line) {
            push_block(
                Block::Image {
                    alt,
                    src,
                    title: img_title,
                },
                &mut lead,
                &mut chapters,
            );
            i += 1;
            continue;
        }
        // Paragraph: gather continuation lines until a blank line or another block.
        let mut paragraph = String::new();
        let mut j = i;
        while j < lines.len() {
            let current = &lines[j];
            if current.trim().is_empty() {
                break;
            }
            if j > i && starts_block(lines, j) {
                break;
            }
            append_markdown_line(&mut paragraph, strip_block_marker(current).to_string());
            j += 1;
        }
        if !paragraph.trim().is_empty() {
            push_block(Block::Paragraph(paragraph), &mut lead, &mut chapters);
        }
        i = if j > i { j } else { i + 1 };
    }

    // Coda: only when a real multi-chapter note ends on a short plain paragraph.
    let mut coda: Option<String> = None;
    if chapters.len() >= 2 {
        if let Some(last) = chapters.last_mut() {
            let can_move = last.blocks.len() >= 2;
            let should_move = can_move
                && matches!(last.blocks.last(), Some(Block::Paragraph(text)) if {
                    let plain = plain_text(text);
                    !plain.trim().is_empty() && plain.chars().count() <= 160
                });
            if should_move {
                if let Some(Block::Paragraph(text)) = last.blocks.pop() {
                    coda = Some(text);
                }
            }
        }
    }

    let _ = fallback_title;
    ParsedNote {
        title,
        lead,
        chapters,
        coda,
    }
}

fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        let value = tag.trim();
        if value.is_empty()
            || value == "自动制作"
            || value.starts_with("UP主")
            || value.starts_with("UP：")
            || value.starts_with("来源/")
        {
            continue;
        }
        if !out.iter().any(|item| item == value) {
            out.push(value.to_string());
        }
    }
    out
}

fn normalize_source(body: &str) -> Vec<String> {
    let text = remove_html_comments(strip_front_matter(body));
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(|line| line.trim_end().to_string())
        .collect()
}

fn strip_front_matter(body: &str) -> &str {
    let normalized = body.strip_prefix('\u{feff}').unwrap_or(body);
    let mut lines = normalized.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return normalized;
    };
    if first.trim() != "---" {
        return normalized;
    }
    let mut consumed = first.len();
    for line in lines {
        consumed += line.len();
        if line.trim() == "---" {
            return &normalized[consumed..];
        }
    }
    normalized
}

fn remove_html_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let Some(start) = rest.find("<!--") else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        match after.find("-->") {
            Some(end) => {
                out.push('\n');
                rest = &after[end + 3..];
            }
            None => {
                // Unterminated comment: drop the remainder instead of leaking it.
                break;
            }
        }
    }
    out
}

fn looks_like_legacy_visual(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    [
        "class=\"ybv",
        "class='ybv",
        "class=\"ybw",
        "class='ybw",
        "class=\"yb-visual",
        "class='yb-visual",
        "data-yebian-visual",
        ".ybv{",
        ".ybw{",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn fence_open(line: &str) -> Option<(char, usize, String)> {
    let trimmed = line.trim_start();
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let run = trimmed.chars().take_while(|c| *c == ch).count();
    if run < 3 {
        return None;
    }
    let lang = trimmed[run..].trim().to_string();
    Some((ch, run, lang))
}

fn is_fence_close(line: &str, ch: char, len: usize) -> bool {
    let trimmed = line.trim();
    let run = trimmed.chars().take_while(|c| *c == ch).count();
    run >= len && trimmed[run..].trim().is_empty()
}

fn heading_hashes(trimmed: &str) -> Option<usize> {
    let count = trimmed.chars().take_while(|c| *c == '#').count();
    if count < 3 {
        return None;
    }
    // Require whitespace (or end) after the hashes so `#tag` is not a heading.
    let rest = &trimmed[count..];
    if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
        Some(count)
    } else {
        None
    }
}

fn parse_heading(raw: &str) -> (Option<String>, String) {
    let trimmed = raw.trim();
    let digit_len = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digit_len > 0 && digit_len <= 4 {
        let rest = &trimmed[digit_len..];
        let mut chars = rest.chars();
        match chars.next() {
            None => return (Some(trimmed[..digit_len].to_string()), String::new()),
            Some(ch) if ch.is_whitespace() || matches!(ch, '.' | '、' | '．' | ':' | '：') => {
                let heading = rest
                    .trim_start_matches(|c: char| {
                        c.is_whitespace() || matches!(c, '.' | '、' | '．' | ':' | '：')
                    })
                    .trim()
                    .to_string();
                return (Some(trimmed[..digit_len].to_string()), heading);
            }
            _ => {}
        }
    }
    (None, trimmed.to_string())
}

fn is_rule(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let first = compact.chars().next().unwrap_or(' ');
    matches!(first, '-' | '*' | '_') && compact.chars().all(|c| c == first)
}

fn indent_of(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ' || *c == '\t').count()
}

fn list_marker(line: &str) -> Option<(bool, u64, usize, String)> {
    let indent = indent_of(line);
    let content = line.trim_start();
    if let Some(rest) = content
        .strip_prefix("- ")
        .or_else(|| content.strip_prefix("* "))
        .or_else(|| content.strip_prefix("+ "))
    {
        return Some((false, 0, indent, rest.trim_start().to_string()));
    }
    let digit_len = content.chars().take_while(|c| c.is_ascii_digit()).count();
    if digit_len > 0 && digit_len <= 9 {
        let rest = &content[digit_len..];
        if let Some(after) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            if let Ok(number) = content[..digit_len].parse::<u64>() {
                return Some((true, number, indent, after.trim_start().to_string()));
            }
        }
    }
    None
}

fn strip_block_marker(line: &str) -> &str {
    let t = line.trim_start();
    let bytes = t.as_bytes();
    if bytes.first() != Some(&b'[') {
        return line;
    }
    let mut idx = 1usize;
    let digits_start = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == digits_start || idx >= bytes.len() || bytes[idx] != b']' {
        return line;
    }
    idx += 1;
    if idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        t[idx..].trim_start()
    } else {
        line
    }
}

fn is_cjk(ch: char) -> bool {
    (ch as u32) >= 0x2E80
}

fn append_markdown_line(buffer: &mut String, next: String) {
    if buffer.is_empty() {
        buffer.push_str(&next);
        return;
    }
    let last = buffer.chars().last().unwrap_or(' ');
    let first = next.chars().next().unwrap_or(' ');
    if !is_cjk(last) && !is_cjk(first) && !last.is_whitespace() {
        buffer.push(' ');
    }
    buffer.push_str(&next);
}

fn starts_block(lines: &[String], index: usize) -> bool {
    let line = &lines[index];
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return true;
    }
    if fence_open(line).is_some() {
        return true;
    }
    if trimmed.starts_with('#') {
        return true;
    }
    if is_rule(trimmed) {
        return true;
    }
    if line.trim_start().starts_with('>') {
        return true;
    }
    if list_marker(line).is_some() {
        return true;
    }
    if is_table_start(lines, index) {
        return true;
    }
    if parse_standalone_image(line).is_some() {
        return true;
    }
    false
}

fn collect_list(lines: &[String], start: usize) -> (Block, usize) {
    let Some((ordered, first_num, base_indent, _)) = list_marker(&lines[start]) else {
        return (Block::Paragraph(strip_block_marker(&lines[start]).to_string()), start + 1);
    };
    let mut items: Vec<String> = Vec::new();
    let mut i = start;
    while i < lines.len() {
        let line = &lines[i];
        if line.trim().is_empty() {
            break;
        }
        if let Some((item_ordered, _, indent, rest)) = list_marker(line) {
            if item_ordered != ordered || indent + 1 < base_indent {
                break;
            }
            if indent > base_indent + 1 && !items.is_empty() {
                if let Some(last) = items.last_mut() {
                    append_markdown_line(last, strip_block_marker(&rest).to_string());
                }
            } else {
                items.push(strip_block_marker(&rest).to_string());
            }
            i += 1;
            continue;
        }
        if indent_of(line) > base_indent && !starts_block(lines, i) {
            if let Some(last) = items.last_mut() {
                append_markdown_line(last, strip_block_marker(line.trim()).to_string());
            } else {
                break;
            }
            i += 1;
            continue;
        }
        break;
    }
    let start_value = if ordered && first_num != 1 {
        Some(first_num)
    } else {
        None
    };
    (
        Block::List {
            ordered,
            start: start_value,
            items,
        },
        i,
    )
}

fn collect_quote(lines: &[String], start: usize) -> (Block, usize) {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut i = start;
    while i < lines.len() {
        let trimmed_start = lines[i].trim_start();
        if let Some(rest) = trimmed_start.strip_prefix('>') {
            let rest = rest.strip_prefix(' ').unwrap_or(rest).trim();
            if rest.is_empty() {
                if !current.is_empty() {
                    paragraphs.push(std::mem::take(&mut current));
                }
            } else {
                append_markdown_line(&mut current, strip_block_marker(rest).to_string());
            }
            i += 1;
            continue;
        }
        if !lines[i].trim().is_empty()
            && !current.is_empty()
            && !starts_block(lines, i)
        {
            append_markdown_line(&mut current, strip_block_marker(lines[i].trim()).to_string());
            i += 1;
            continue;
        }
        break;
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    (Block::Quote(paragraphs), i)
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let mut cells: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = trimmed.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if chars.peek() == Some(&'|') {
                current.push('|');
                chars.next();
                continue;
            }
            current.push(ch);
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    if trimmed.starts_with('|') && !cells.is_empty() {
        cells.remove(0);
    }
    if trimmed.ends_with('|') && cells.last().map(String::is_empty).unwrap_or(false) {
        cells.pop();
    }
    cells
}

fn parse_alignments(cells: &[String]) -> Option<Vec<Alignment>> {
    if cells.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(cells.len());
    for cell in cells {
        let value = cell.trim();
        let left = value.starts_with(':');
        let right = value.ends_with(':');
        let core = value.trim_matches(':');
        if core.is_empty() || !core.chars().all(|c| c == '-') {
            return None;
        }
        out.push(match (left, right) {
            (true, true) => Alignment::Center,
            (false, true) => Alignment::Right,
            _ => Alignment::Left,
        });
    }
    Some(out)
}

fn is_table_start(lines: &[String], index: usize) -> bool {
    if index + 1 >= lines.len() {
        return false;
    }
    let header_line = &lines[index];
    if !header_line.contains('|') || header_line.trim().is_empty() {
        return false;
    }
    let header = split_table_row(header_line);
    let align = split_table_row(&lines[index + 1]);
    if header.is_empty() || align.len() != header.len() {
        return false;
    }
    parse_alignments(&align).is_some()
}

fn collect_table(lines: &[String], start: usize) -> (Block, usize) {
    let header = split_table_row(&lines[start]);
    let align = parse_alignments(&split_table_row(&lines[start + 1])).unwrap_or_default();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut i = start + 2;
    while i < lines.len() {
        let line = &lines[i];
        if line.trim().is_empty() || !line.contains('|') {
            break;
        }
        let mut cells = split_table_row(line);
        cells.resize(header.len(), String::new());
        rows.push(cells);
        i += 1;
    }
    (Block::Table { header, align, rows }, i)
}

fn parse_image_at(text: &str, start: usize) -> Option<(String, String, Option<String>, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'!') || bytes.get(start + 1) != Some(&b'[') {
        return None;
    }
    let alt_end = text[start + 2..].find(']')? + start + 2;
    if bytes.get(alt_end + 1) != Some(&b'(') {
        return None;
    }
    let dest_end = find_closing_paren(text, alt_end + 2)?;
    let alt = text[start + 2..alt_end].to_string();
    let (dest, title) = parse_destination(&text[alt_end + 2..dest_end]);
    Some((alt, dest, title, dest_end + 1))
}

fn parse_link_at(text: &str, start: usize) -> Option<(String, String, Option<String>, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'[') {
        return None;
    }
    // Do not treat wikilinks as markdown links.
    if bytes.get(start + 1) == Some(&b'[') {
        return None;
    }
    let label_end = text[start + 1..].find(']')? + start + 1;
    if bytes.get(label_end + 1) != Some(&b'(') {
        return None;
    }
    let dest_end = find_closing_paren(text, label_end + 2)?;
    let label = text[start + 1..label_end].to_string();
    let (dest, title) = parse_destination(&text[label_end + 2..dest_end]);
    Some((label, dest, title, dest_end + 1))
}

fn find_closing_paren(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                if depth == 0 {
                    return Some(i);
                }
                depth -= 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_destination(inside: &str) -> (String, Option<String>) {
    let trimmed = inside.trim();
    if let Some(rest) = trimmed.strip_prefix('<') {
        if let Some(end) = rest.find('>') {
            let title = parse_title(rest[end + 1..].trim());
            return (rest[..end].to_string(), title);
        }
    }
    match trimmed.find(|c: char| c.is_whitespace()) {
        Some(pos) => {
            let dest = trimmed[..pos].to_string();
            let title = parse_title(trimmed[pos..].trim());
            (dest, title)
        }
        None => (trimmed.to_string(), None),
    }
}

fn parse_title(rest: &str) -> Option<String> {
    let chars: Vec<char> = rest.chars().collect();
    if chars.len() >= 2 {
        let first = chars[0];
        let last = chars[chars.len() - 1];
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            return Some(chars[1..chars.len() - 1].iter().collect());
        }
    }
    None
}

fn parse_standalone_image(line: &str) -> Option<(String, String, Option<String>)> {
    let trimmed = line.trim();
    let (alt, src, title, end) = parse_image_at(trimmed, 0)?;
    if end == trimmed.len() {
        Some((alt, src, title))
    } else {
        None
    }
}

fn safe_href(url: &str) -> bool {
    let value = url.trim();
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn safe_img_src(url: &str) -> bool {
    let value = url.trim();
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("data:image/")
}

fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn inline_to_html(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '`' {
            if let Some(end) = find_char(&chars, i + 1, '`') {
                let inner: String = chars[i + 1..end].iter().collect();
                out.push_str("<code>");
                out.push_str(&escape_html(&inner));
                out.push_str("</code>");
                i = end + 1;
                continue;
            }
        }
        if ch == '!' && chars.get(i + 1) == Some(&'[') {
            let rest: String = chars[i..].iter().collect();
            if let Some((alt, src, title, end)) = parse_image_at(&rest, 0) {
                let consumed = rest[..end].chars().count();
                if safe_img_src(&src) {
                    let title_attr = title
                        .as_ref()
                        .map(|value| format!(" title=\"{}\"", escape_html(value)))
                        .unwrap_or_default();
                    out.push_str(&format!(
                        "<img class=\"c-img\" src=\"{}\" alt=\"{}\" loading=\"lazy\"{title_attr}>",
                        escape_html(src.trim()),
                        escape_html(&alt)
                    ));
                } else {
                    out.push_str(&escape_html(&alt));
                }
                i += consumed;
                continue;
            }
        }
        if ch == '[' && chars.get(i + 1) == Some(&'[') {
            let rest: String = chars[i + 2..].iter().collect();
            if let Some(end) = rest.find("]]") {
                let inner = &rest[..end];
                let label = inner.split('|').nth(1).unwrap_or(inner).trim();
                out.push_str(&format!(
                    "<span class=\"wikilink\">{}</span>",
                    escape_html(label)
                ));
                i += 2 + rest[..end].chars().count() + 2;
                continue;
            }
        }
        if ch == '[' {
            let rest: String = chars[i..].iter().collect();
            if let Some((label, dest, _title, end)) = parse_link_at(&rest, 0) {
                let consumed = rest[..end].chars().count();
                let label_html = inline_to_html(&label);
                if safe_href(&dest) {
                    out.push_str(&format!(
                        "<a href=\"{}\" rel=\"noopener noreferrer\">{label_html}</a>",
                        escape_html(dest.trim())
                    ));
                } else {
                    out.push_str(&label_html);
                }
                i += consumed;
                continue;
            }
        }
        if ch == '~' && chars.get(i + 1) == Some(&'~') {
            if let Some(end) = find_seq(&chars, i + 2, &['~', '~']) {
                if end > i + 2 {
                    let inner: String = chars[i + 2..end].iter().collect();
                    out.push_str("<del>");
                    out.push_str(&inline_to_html(&inner));
                    out.push_str("</del>");
                    i = end + 2;
                    continue;
                }
            }
        }
        if ch == '*' || ch == '_' {
            let doubled = chars.get(i + 1) == Some(&ch);
            let marker = if doubled { 2 } else { 1 };
            if let Some(end) = find_emphasis_close(&chars, i + marker, ch, doubled) {
                if end > i + marker {
                    let inner: String = chars[i + marker..end].iter().collect();
                    let tag = if doubled { "strong" } else { "em" };
                    out.push_str(&format!("<{tag}>"));
                    out.push_str(&inline_to_html(&inner));
                    out.push_str(&format!("</{tag}>"));
                    i = end + marker;
                    continue;
                }
            }
        }
        // Plain literal run until the next inline special character.
        let mut literal = String::new();
        while i < chars.len() {
            let c = chars[i];
            if matches!(c, '`' | '!' | '[' | '*' | '_' | '~') {
                break;
            }
            if c == '\n' {
                literal.push(' ');
            } else {
                literal.push(c);
            }
            i += 1;
        }
        if literal.is_empty() {
            literal.push(ch);
            i += 1;
        }
        out.push_str(&escape_html(&literal));
    }
    out
}

fn find_char(chars: &[char], from: usize, wanted: char) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == wanted {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_seq(chars: &[char], from: usize, wanted: &[char]) -> Option<usize> {
    let mut i = from;
    while i + wanted.len() <= chars.len() {
        if chars[i..i + wanted.len()] == *wanted {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_emphasis_close(
    chars: &[char],
    from: usize,
    marker: char,
    doubled: bool,
) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
            continue;
        }
        if chars[i] == marker {
            if doubled {
                if chars.get(i + 1) == Some(&marker) {
                    return Some(i);
                }
            } else if chars.get(i + 1) != Some(&marker) && chars.get(i.wrapping_sub(1)) != Some(&marker) {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Reduce inline markdown to readable plain text for length checks.
fn plain_text(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '`' {
            if let Some(end) = find_char(&chars, i + 1, '`') {
                out.extend(chars[i + 1..end].iter());
                i = end + 1;
                continue;
            }
        }
        if ch == '!' && chars.get(i + 1) == Some(&'[') {
            let rest: String = chars[i..].iter().collect();
            if let Some((alt, _src, _title, end)) = parse_image_at(&rest, 0) {
                out.push_str(&alt);
                i += rest[..end].chars().count();
                continue;
            }
        }
        if ch == '[' && chars.get(i + 1) == Some(&'[') {
            let rest: String = chars[i + 2..].iter().collect();
            if let Some(end) = rest.find("]]") {
                let inner = &rest[..end];
                out.push_str(inner.split('|').nth(1).unwrap_or(inner).trim());
                i += 2 + rest[..end].chars().count() + 2;
                continue;
            }
        }
        if ch == '[' {
            let rest: String = chars[i..].iter().collect();
            if let Some((label, _dest, _title, end)) = parse_link_at(&rest, 0) {
                out.push_str(&plain_text(&label));
                i += rest[..end].chars().count();
                continue;
            }
        }
        if matches!(ch, '*' | '_' | '~' | '`') {
            i += 1;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn format_number(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn format_date(value: &str) -> String {
    let trimmed = value.trim();
    let head: String = trimmed.chars().take(10).collect();
    if head.len() == 10 && head.chars().filter(|c| *c == '-').count() == 2 {
        head.replace('-', ".")
    } else {
        trimmed.to_string()
    }
}

fn count_chars(parsed: &ParsedNote) -> usize {
    let mut total = 0usize;
    let mut add_text = |text: &str| {
        total += plain_text(text)
            .chars()
            .filter(|c| !c.is_whitespace())
            .count();
    };
    for block in &parsed.lead {
        count_block_chars(block, &mut add_text);
    }
    for chapter in &parsed.chapters {
        add_text(&chapter.title);
        for block in &chapter.blocks {
            count_block_chars(block, &mut add_text);
        }
    }
    if let Some(coda) = &parsed.coda {
        add_text(coda);
    }
    total
}

fn count_block_chars<F: FnMut(&str)>(block: &Block, add: &mut F) {
    match block {
        Block::Paragraph(text) => add(text),
        Block::Subheading { text, .. } => add(text),
        Block::List { items, .. } => {
            for item in items {
                add(item);
            }
        }
        Block::Quote(paragraphs) => {
            for paragraph in paragraphs {
                add(paragraph);
            }
        }
        Block::Code { text, .. } => {
            let count = text.chars().filter(|c| !c.is_whitespace()).count();
            add(&"字".repeat(count));
        }
        Block::Table { header, rows, .. } => {
            for cell in header {
                add(cell);
            }
            for row in rows {
                for cell in row {
                    add(cell);
                }
            }
        }
        Block::Image { alt, .. } => {
            if !alt.trim().is_empty() {
                add(alt);
            }
        }
        Block::Rule | Block::Skip => {}
    }
}

fn count_pulls_in_chapters(parsed: &ParsedNote) -> usize {
    let mut pulls = 0usize;
    for chapter in &parsed.chapters {
        for block in &chapter.blocks {
            if let Block::Quote(paragraphs) = block {
                let joined = paragraphs.join(" ");
                let plain = plain_text(&joined);
                let len = plain.chars().count();
                if paragraphs.len() == 1 && len > 0 && len <= 120 {
                    pulls += 1;
                }
            }
        }
    }
    pulls
}

struct Renderer<'a> {
    source_label: &'a str,
    source_author: &'a str,
    source_url: &'a str,
    title: &'a str,
    plate_counter: usize,
    chapter_title: String,
}

impl<'a> Renderer<'a> {
    fn plate_number(&mut self) -> usize {
        self.plate_counter += 1;
        self.plate_counter
    }

    fn render_block(&mut self, block: &Block) -> String {
        let mut first = false;
        self.render_block_with_first(block, &mut first)
    }

    fn render_block_with_first(&mut self, block: &Block, first_paragraph: &mut bool) -> String {
        match block {
            Block::Paragraph(text) => {
                let class = if !*first_paragraph {
                    *first_paragraph = true;
                    "c-p is-first"
                } else {
                    "c-p"
                };
                format!("<p class=\"{class}\">{}</p>\n", inline_to_html(text))
            }
            Block::Subheading { level, text } => {
                let tag = if *level >= 4 { "h4" } else { "h3" };
                format!("<{tag} class=\"c-sub\">{}</{tag}>\n", inline_to_html(text))
            }
            Block::List {
                ordered,
                start,
                items,
            } => {
                let list_items: String = items
                    .iter()
                    .map(|item| format!("<li>{}</li>\n", inline_to_html(item)))
                    .collect();
                if *ordered {
                    let start_attr = start
                        .map(|value| format!(" start=\"{value}\""))
                        .unwrap_or_default();
                    format!("<ol class=\"c-steps\"{start_attr}>\n{list_items}</ol>\n")
                } else {
                    format!("<ul class=\"c-list\">\n{list_items}</ul>\n")
                }
            }
            Block::Quote(paragraphs) => {
                let joined = paragraphs.join(" ");
                let plain = plain_text(&joined);
                let len = plain.chars().count();
                if paragraphs.len() == 1 && len > 0 && len <= 120 {
                    let by = if !self.chapter_title.trim().is_empty() {
                        self.chapter_title.trim().to_string()
                    } else if !self.source_label.is_empty() {
                        self.source_label.to_string()
                    } else if !self.source_author.is_empty() {
                        self.source_author.to_string()
                    } else if !self.title.trim().is_empty() {
                        self.title.trim().to_string()
                    } else {
                        "笔记".to_string()
                    };
                    format!(
                        "<figure class=\"pull\">\n<span class=\"pull-mark\" aria-hidden=\"true\">“</span>\n<blockquote class=\"pull-text\">{}</blockquote>\n<figcaption class=\"pull-by\">{}</figcaption>\n</figure>\n",
                        inline_to_html(&paragraphs[0]),
                        escape_html(&by)
                    )
                } else {
                    let inner: String = paragraphs
                        .iter()
                        .map(|paragraph| format!("<p>{}</p>", inline_to_html(paragraph)))
                        .collect();
                    format!("<blockquote class=\"c-quote\">{inner}</blockquote>\n")
                }
            }
            Block::Code { lang, text } => {
                let class = if lang.trim().is_empty() {
                    "c-code".to_string()
                } else {
                    "c-code".to_string()
                };
                format!(
                    "<pre class=\"{class}\"><code>{}</code></pre>\n",
                    escape_html(text)
                )
            }
            Block::Table {
                header,
                align,
                rows,
            } => {
                let number = self.plate_number();
                let title = if self.chapter_title.trim().is_empty() {
                    "表格".to_string()
                } else {
                    self.chapter_title.trim().to_string()
                };
                let head_cells: String = header
                    .iter()
                    .enumerate()
                    .map(|(index, cell)| {
                        format!(
                            "<th{}>{}</th>",
                            align_attr(align.get(index)),
                            inline_to_html(cell)
                        )
                    })
                    .collect();
                let body_rows: String = rows
                    .iter()
                    .map(|row| {
                        let cells: String = row
                            .iter()
                            .enumerate()
                            .map(|(index, cell)| {
                                format!(
                                    "<td{}>{}</td>",
                                    align_attr(align.get(index)),
                                    inline_to_html(cell)
                                )
                            })
                            .collect();
                        format!("<tr>{cells}</tr>")
                    })
                    .collect();
                format!(
                    "<figure class=\"plate\" id=\"plate-{number:02}\">\n<div class=\"plate-rail\"><span>图版</span><b>{number:02}</b></div>\n<figcaption class=\"plate-head\"><div class=\"plate-k\">数据表</div><h3 class=\"plate-title\">{title}</h3></figcaption>\n<div class=\"table-wrap\"><table><thead><tr>{head_cells}</tr></thead><tbody>{body_rows}</tbody></table></div>\n<div class=\"plate-foot\">图版 {number:02} · 表格原文</div>\n</figure>\n",
                    title = escape_html(&title)
                )
            }
            Block::Image { alt, src, title } => {
                if !safe_img_src(src) {
                    return if alt.trim().is_empty() {
                        String::new()
                    } else {
                        format!("<p class=\"c-p\">{}</p>\n", escape_html(alt))
                    };
                }
                let number = self.plate_number();
                let alt_clean = alt.trim();
                let heading = if alt_clean.is_empty() {
                    String::new()
                } else {
                    format!("<h3 class=\"plate-title\">{}</h3>", escape_html(alt_clean))
                };
                let foot = match title {
                    Some(value) if !value.trim().is_empty() => escape_html(value.trim()),
                    _ => format!("图版 {number:02} · 原文配图"),
                };
                format!(
                    "<figure class=\"plate\" id=\"plate-{number:02}\">\n<div class=\"plate-rail\"><span>图版</span><b>{number:02}</b></div>\n<figcaption class=\"plate-head\"><div class=\"plate-k\">图片</div>{heading}</figcaption>\n<figure class=\"c-figure\"><img class=\"c-img\" src=\"{src}\" alt=\"{alt}\" loading=\"lazy\"></figure>\n<div class=\"plate-foot\">{foot}</div>\n</figure>\n",
                    src = escape_html(src.trim()),
                    alt = escape_html(&alt),
                )
            }
            Block::Rule => "<hr class=\"c-hr\">\n".to_string(),
            Block::Skip => String::new(),
        }
    }
}

fn align_attr(align: Option<&Alignment>) -> String {
    match align {
        Some(Alignment::Center) => " style=\"text-align:center\"".to_string(),
        Some(Alignment::Right) => " style=\"text-align:right\"".to_string(),
        _ => String::new(),
    }
}

fn render_toc(chapters: &[Chapter]) -> String {
    if chapters.is_empty() {
        return String::new();
    }
    let items: String = chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            format!(
                "<li><a href=\"#ch-{:02}\"><span class=\"toc-n\">{}</span><span class=\"toc-t\">{}</span></a></li>\n",
                index + 1,
                escape_html(&chapter.num),
                inline_to_html(&chapter.title)
            )
        })
        .collect();
    format!(
        "<nav class=\"toc\" aria-label=\"篇目\">\n<div class=\"toc-k\">篇目 · {} 节</div>\n<ol>\n{items}</ol>\n</nav>\n",
        chapters.len()
    )
}

#[allow(clippy::too_many_arguments)]
fn render_masthead(
    title: &str,
    tags: &[String],
    input: &LayoutInput<'_>,
    char_count: usize,
    chapter_count: usize,
    standfirst: &Option<String>,
    toc_html: &str,
) -> String {
    let source_label = input.source_label.trim();
    let source_author = input.source_author.trim();
    let source_url = input.source_url.trim();
    let published_at = input.published_at.trim();

    let kicker_tag = if let Some(first) = tags.first() {
        first.clone()
    } else if !source_label.is_empty() {
        source_label.to_string()
    } else {
        "笔记".to_string()
    };
    let mut topic_parts: Vec<String> = Vec::new();
    if tags.len() > 1 {
        topic_parts.push(tags[1..].join(" · "));
    }
    if !source_author.is_empty() && !topic_parts.iter().any(|item| item.contains(source_author)) {
        topic_parts.push(source_author.to_string());
    }
    if !source_label.is_empty()
        && tags.is_empty()
        && !topic_parts.iter().any(|item| item == source_label)
    {
        topic_parts.push(source_label.to_string());
    }
    let topic = topic_parts.join(" · ");
    let date = format_date(published_at);

    let mut kicker = format!("<span class=\"kicker-tag\">{}</span>", escape_html(&kicker_tag));
    kicker.push_str("\n<span class=\"kicker-line\" aria-hidden=\"true\"></span>");
    if !topic.is_empty() {
        kicker.push_str(&format!(
            "\n<span class=\"kicker-topic\">{}</span>",
            escape_html(&topic)
        ));
    }
    if !date.is_empty() {
        kicker.push_str(&format!(
            "\n<span class=\"kicker-date\">{}</span>",
            escape_html(&date)
        ));
    }

    let mut meta_items = String::new();
    let length_small = if chapter_count > 0 {
        format!("全文 · {chapter_count} 节")
    } else {
        "全文".to_string()
    };
    meta_items.push_str(&format!(
        "<div class=\"meta-item\"><span class=\"meta-k\">篇幅</span><span class=\"meta-v\">{} 字<small>{}</small></span></div>\n",
        format_number(char_count),
        escape_html(&length_small)
    ));
    if !published_at.is_empty() {
        meta_items.push_str(&format!(
            "<div class=\"meta-item\"><span class=\"meta-k\">发布</span><span class=\"meta-v\">{}</span></div>\n",
            escape_html(published_at)
        ));
    }
    if !source_label.is_empty() || !source_author.is_empty() || safe_href(source_url) {
        let value = if !source_label.is_empty() {
            source_label.to_string()
        } else if !source_author.is_empty() {
            source_author.to_string()
        } else {
            "原始链接".to_string()
        };
        let mut small = String::new();
        if !source_label.is_empty() && !source_author.is_empty() && source_author != source_label {
            small = format!("<small>{}</small>", escape_html(source_author));
        }
        let link = if safe_href(source_url) {
            format!(
                "<a class=\"meta-link\" href=\"{}\" rel=\"noopener noreferrer\">原文</a>",
                escape_html(source_url)
            )
        } else {
            String::new()
        };
        meta_items.push_str(&format!(
            "<div class=\"meta-item\"><span class=\"meta-k\">来源</span><span class=\"meta-v\">{}{small}{link}</span></div>\n",
            escape_html(&value)
        ));
    }

    let standfirst_html = standfirst
        .as_ref()
        .map(|text| format!("<p class=\"standfirst\">{}</p>\n", inline_to_html(text)))
        .unwrap_or_default();

    format!(
        "<section class=\"masthead\" id=\"masthead\">\n<div class=\"frame\">\n<div class=\"kicker-row\">\n{kicker}\n</div>\n<h1 class=\"title\">{title}</h1>\n<div class=\"opener\">\n<div class=\"meta\">\n{meta_items}</div>\n{standfirst_html}{toc_html}</div>\n</div>\n</section>\n",
        title = escape_html(title),
    )
}

fn render_colophon(
    input: &LayoutInput<'_>,
    tags: &[String],
    char_count: usize,
    chapter_count: usize,
    plate_count: usize,
    pull_count: usize,
) -> String {
    let source_label = input.source_label.trim();
    let source_author = input.source_author.trim();
    let source_url = input.source_url.trim();
    let published_at = input.published_at.trim();
    let generated_at = input.generated_at.trim();

    let length = if chapter_count > 0 {
        format!("{} 字 · {chapter_count} 节", format_number(char_count))
    } else {
        format!("{} 字", format_number(char_count))
    };

    let mut summary = format!("全文 {} 字", format_number(char_count));
    if chapter_count > 0 {
        summary.push_str(&format!("，共 {chapter_count} 节"));
    }
    let mut extras: Vec<String> = Vec::new();
    if plate_count > 0 {
        extras.push(format!("{plate_count} 幅图版"));
    }
    if pull_count > 0 {
        extras.push(format!("{pull_count} 则金句"));
    }
    if !extras.is_empty() {
        summary.push_str(&format!("，含 {}", extras.join("、")));
    }
    summary.push('。');

    let tags_html = if tags.is_empty() {
        String::new()
    } else {
        let items: String = tags
            .iter()
            .map(|tag| format!("<span>{}</span>", escape_html(tag)))
            .collect();
        format!("<div class=\"co-tags\">{items}</div>\n")
    };

    let mut rows = String::new();
    if !source_label.is_empty() || !source_author.is_empty() {
        let mut value = String::new();
        if !source_label.is_empty() {
            value.push_str(&escape_html(source_label));
        }
        if !source_author.is_empty() {
            if !value.is_empty() {
                value.push_str(" · ");
            }
            value.push_str(&escape_html(source_author));
        }
        if safe_href(source_url) {
            value.push_str(&format!(
                " · <a href=\"{}\" rel=\"noopener noreferrer\">原文</a>",
                escape_html(source_url)
            ));
        }
        rows.push_str(&format!("<dt>来源</dt><dd>{value}</dd>"));
    } else if safe_href(source_url) {
        rows.push_str(&format!(
            "<dt>来源</dt><dd><a href=\"{}\" rel=\"noopener noreferrer\">原文</a></dd>",
            escape_html(source_url)
        ));
    }
    if !published_at.is_empty() {
        rows.push_str(&format!(
            "<dt>发布</dt><dd>{}</dd>",
            escape_html(published_at)
        ));
    }
    rows.push_str(&format!("<dt>篇幅</dt><dd>{}</dd>", escape_html(&length)));
    if !tags.is_empty() {
        rows.push_str(&format!(
            "<dt>主题</dt><dd>{}</dd>",
            escape_html(&tags.join(" · "))
        ));
    }
    if !generated_at.is_empty() {
        rows.push_str(&format!(
            "<dt>排版</dt><dd>{}</dd>",
            escape_html(generated_at)
        ));
    }
    rows.push_str("<dt>版本</dt><dd>文溯 · 整篇阅读版式</dd>");

    format!(
        "<footer class=\"colophon\" id=\"colophon\">\n<div class=\"frame\">\n<div class=\"colophon-grid\">\n<div class=\"co-rule\"></div>\n<div class=\"co-mark\"><span class=\"co-sq\" aria-hidden=\"true\"></span><span>笔记存根</span></div>\n<div class=\"co-main\">\n<p class=\"co-p\">{summary}</p>\n{tags_html}</div>\n<aside class=\"co-side\" id=\"source\">\n<dl>{rows}</dl>\n</aside>\n<div class=\"co-end\"><span>文溯 · 整篇阅读版式</span><a href=\"#top\">回到开篇 <svg viewBox=\"0 0 12 12\" aria-hidden=\"true\"><path d=\"M6 10V2M2.5 5.5 6 2l3.5 3.5\"/></svg></a></div>\n</div>\n</div>\n</footer>\n",
        summary = escape_html(&summary),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input(body: &str) -> LayoutInput<'_> {
        LayoutInput {
            title: "示例笔记",
            body,
            tags: &[],
            source_label: "",
            source_author: "",
            source_url: "",
            published_at: "",
            generated_at: "2026-12-27T08:00:00Z",
        }
    }

    const SAMPLE: &str = "# 一次完整的示例\n\n开篇第一段用来做导语，里面有**重点**和*强调*，还有`inline code`。\n\n<!-- yebian-claims\n[]\n-->\n\n## 01  第一章 标题\n\n[0] 第一段正文，带一个[链接](https://example.com/a)和[[目标笔记|双链]]，以及~~删除线~~。\n\n[1] 第二段正文。\n\n### 小标题\n\n- 无序一\n- 无序二\n\n1. 步骤一\n2. 步骤二\n\n> 这是一句很短的金句，用来说明引用块。\n\n> 这是一段比较长的引用内容，用来验证长引用会落到普通的引用样式里面，而不是被当作金句展示，所以这里刻意写得足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长足够长。\n\n```rust\nfn main() { println!(\"hi\"); }\n```\n\n```html\n<div>普通 html 围栏</div>\n```\n\n| 列一 | 列二 |\n| :--- | ---: |\n| 甲 | 乙 |\n| 丙 | 丁 |\n\n![真实图片说明](https://example.com/pic.png \"图注\")\n\n---\n\n## 02  第二章 标题\n\n第二章的正文。\n\n最后一章的收束短句。\n";

    #[test]
    fn renders_structured_note_into_r7_shell() {
        let rendered = render(&sample_input(SAMPLE));
        let html = rendered.html;
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("data-theme=\"neutral\" data-mode=\"light\""));
        assert!(html.contains("<h1 class=\"title\">一次完整的示例</h1>"));
        assert!(html.contains("<p class=\"standfirst\">"));
        assert!(html.contains("class=\"toc\""));
        assert!(html.contains("<span class=\"toc-n\">01</span>"));
        assert!(html.contains("<span class=\"toc-n\">02</span>"));
        assert!(html.contains("<div class=\"ch-num\" aria-hidden=\"true\">01</div>"));
        assert!(html.contains("<h2 class=\"ch-title\">第一章 标题</h2>"));
        assert!(html.contains("<h3 class=\"c-sub\">小标题</h3>"));
        assert!(html.contains("<ul class=\"c-list\">"));
        assert!(html.contains("<ol class=\"c-steps\">"));
        assert!(html.contains("<figure class=\"pull\">"));
        assert!(html.contains("<blockquote class=\"c-quote\">"));
        assert!(html.contains("<pre class=\"c-code\"><code>fn main()"));
        assert!(html.contains("&lt;div&gt;普通 html 围栏&lt;/div&gt;"));
        assert!(html.contains("<div class=\"table-wrap\">"));
        assert!(html.contains("style=\"text-align:right\""));
        assert!(html.contains("class=\"plate\""));
        assert!(html.contains("src=\"https://example.com/pic.png\""));
        assert!(html.contains("alt=\"真实图片说明\""));
        assert!(html.contains("<hr class=\"c-hr\">"));
        assert!(html.contains("class=\"colophon\""));
        assert!(html.contains("href=\"#top\""));
        assert!(html.contains("文溯 · 整篇阅读版式"));
        // inline rendering
        assert!(html.contains("<strong>重点</strong>"));
        assert!(html.contains("<em>强调</em>"));
        assert!(html.contains("<code>inline code</code>"));
        assert!(html.contains("<a href=\"https://example.com/a\" rel=\"noopener noreferrer\">链接</a>"));
        assert!(html.contains("<span class=\"wikilink\">双链</span>"));
        assert!(html.contains("<del>删除线</del>"));
        // block marker + claims comment stripped
        assert!(!html.contains("[0] 第一段"));
        assert!(!html.contains("yebian-claims"));
        // coda
        assert!(html.contains("<section class=\"coda\" id=\"coda\">"));
        assert!(html.contains("最后一章的收束短句。"));
    }

    #[test]
    fn visual_count_matches_rendered_plates_and_pulls() {
        let rendered = render(&sample_input(SAMPLE));
        let plates = rendered.html.matches("class=\"plate\"").count();
        let pulls = rendered.html.matches("class=\"pull\"").count();
        assert_eq!(rendered.visual_count, plates + pulls);
        assert_eq!(plates, 2, "table + image");
        assert_eq!(pulls, 1);
    }

    #[test]
    fn coda_moves_only_short_last_paragraph_and_keeps_source_once() {
        let body = "# 标题\n\n## 01  一\n\n甲。\n\n## 02  二\n\n乙。\n\n末尾短句。\n";
        let rendered = render(&sample_input(body));
        assert!(rendered.html.contains("<section class=\"coda\" id=\"coda\">"));
        assert_eq!(rendered.html.matches("末尾短句。").count(), 1);

        let long_tail = "长".repeat(200);
        let body = format!("# 标题\n\n## 01  一\n\n甲。\n\n## 02  二\n\n乙。\n\n{long_tail}\n");
        let rendered = render(&sample_input(&body));
        assert!(!rendered.html.contains("<section class=\"coda\""));
        assert_eq!(rendered.html.matches(&long_tail).count(), 1);

        // Single chapter never produces a coda.
        let body = "# 标题\n\n## 01  一\n\n甲。\n\n末尾短句。\n";
        let rendered = render(&sample_input(body));
        assert!(!rendered.html.contains("<section class=\"coda\""));
        assert_eq!(rendered.html.matches("末尾短句。").count(), 1);
    }

    #[test]
    fn short_and_empty_documents_do_not_panic() {
        for body in ["", "# ", "# 只有标题", "没有标题也没有章节的一小段。"] {
            let rendered = render(&sample_input(body));
            assert!(rendered.html.contains("<footer class=\"colophon\""));
            assert_eq!(rendered.body_hash, body_hash(body));
        }
        let empty = render(&LayoutInput {
            title: "",
            body: "",
            tags: &[],
            source_label: "",
            source_author: "",
            source_url: "",
            published_at: "",
            generated_at: "",
        });
        assert!(empty.html.contains("<h1 class=\"title\">未命名</h1>"));
    }

    #[test]
    fn hash_is_deterministic_and_trims() {
        let a = render(&sample_input("# 标题\n\n正文\n"));
        let b = render(&sample_input("  # 标题\n\n正文  \n"));
        assert_eq!(a.body_hash, b.body_hash);
        assert_eq!(a.body_hash, body_hash("# 标题\n\n正文"));
        assert_eq!(a.html, b.html);
        let c = render(&sample_input("# 标题\n\n另一段\n"));
        assert_ne!(a.body_hash, c.body_hash);
    }

    #[test]
    fn xss_payloads_are_inert() {
        let body = "# 安全测试\n\n<script>alert(1)</script>\n\n[危险](javascript:alert(1)) 和 ![危险图](javascript:alert(1)) 以及 ![坏图](https://example.com/x.png \"图\\\" onerror=\\\"alert(1)\")。\n\n<img src=x onerror=alert(1)>\n\n[协议](data:text/html;base64,PHNjcmlwdD4=)\n";
        let rendered = render(&sample_input(body));
        let lower = rendered.html.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!rendered.html.contains("href=\"javascript"));
        assert!(!rendered.html.contains("src=\"javascript"));
        assert!(!rendered.html.contains("href=\"data:"));
        assert!(rendered.html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(rendered.html.contains("&lt;img src=x onerror=alert(1)&gt;"));
        assert!(!rendered.html.contains("\" onerror=\""));
    }

    #[test]
    fn legacy_visual_fence_is_skipped_but_plain_html_fence_is_escaped() {
        let body = "# 标题\n\n## 01  一\n\n正文。\n\n```html\n<div class=\"ybv old-visual\">OLD_VISUAL</div>\n```\n\n```html\n<div class=\"example\">普通片段</div>\n```\n";
        let rendered = render(&sample_input(body));
        assert!(!rendered.html.contains("OLD_VISUAL"));
        assert!(rendered.html.contains("&lt;div class=&quot;example&quot;&gt;普通片段&lt;/div&gt;"));
        assert!(!rendered.html.contains("<div class=\"example\">"));
    }

    #[test]
    fn no_hardcoded_prototype_sample_copy() {
        let rendered = render(&sample_input(SAMPLE));
        let html = rendered.html;
        for needle in [
            "Orca",
            "梁津晶",
            "9,140",
            "原型样张",
            "阅读版式原型",
            "class=\"dgm",
            "class=\"gate",
            "<html lang=\"zh-CN\" data-theme=\"warm\"",
            "swatch",
        ] {
            assert!(!html.contains(needle), "unexpected prototype copy: {needle}");
        }
    }

    #[test]
    fn chapter_number_and_unumbered_fallback_work() {
        let body = "# 标题\n\n## 03  带编号\n\n正文。\n\n## 无编号\n\n正文二。\n";
        let rendered = render(&sample_input(body));
        assert!(rendered.html.contains("<div class=\"ch-num\" aria-hidden=\"true\">03</div>"));
        assert!(rendered.html.contains("<div class=\"ch-num\" aria-hidden=\"true\">02</div>"));
        assert!(rendered.html.contains("<h2 class=\"ch-title\">带编号</h2>"));
        assert!(rendered.html.contains("<h2 class=\"ch-title\">无编号</h2>"));
    }
}
