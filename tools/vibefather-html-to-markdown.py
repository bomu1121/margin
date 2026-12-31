#!/usr/bin/env python3
"""Convert user-saved local VibeFather article HTML into Markdown notes.

This script only reads files explicitly passed on the command line and their
local *_files asset folders. It copies referenced images into the note vault by
default so they join normal vault cloud sync. It never performs network requests.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
from dataclasses import dataclass, field
from datetime import date
from html.parser import HTMLParser
from pathlib import Path


VOID_TAGS = {
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link",
    "meta", "param", "source", "track", "wbr",
}


@dataclass
class Node:
    tag: str = ""
    attrs: dict[str, str] = field(default_factory=dict)
    parent: "Node | None" = None
    text: str | None = None
    children: list["Node"] = field(default_factory=list)

    def cls(self) -> str:
        return self.attrs.get("class", "")

    def add(self, node: "Node") -> None:
        node.parent = self
        self.children.append(node)

    def text_content(self) -> str:
        if self.text is not None:
            return self.text
        return "".join(child.text_content() for child in self.children)

    def elements(self) -> list["Node"]:
        return [child for child in self.children if child.tag]

    def find_all(self, tags: set[str] | None = None, cls_contains: str | None = None) -> list["Node"]:
        result: list[Node] = []

        def walk(node: Node) -> None:
            for child in node.elements():
                if (tags is None or child.tag in tags) and (cls_contains is None or cls_contains in child.cls()):
                    result.append(child)
                walk(child)

        walk(self)
        return result

    def find(self, tags: set[str] | None = None, cls_contains: str | None = None) -> "Node | None":
        matches = self.find_all(tags, cls_contains)
        return matches[0] if matches else None


class HtmlParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.root = Node("root")
        self.current = self.root

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        node = Node(tag, {key: value or "" for key, value in attrs}, self.current)
        self.current.add(node)
        if tag not in VOID_TAGS:
            self.current = node

    def handle_startendtag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.current.add(Node(tag, {key: value or "" for key, value in attrs}, self.current))

    def handle_endtag(self, tag: str) -> None:
        if tag in VOID_TAGS:
            return
        node: Node | None = self.current
        while node is not None and node.tag != tag:
            node = node.parent
        if node is not None and node.parent is not None:
            self.current = node.parent

    def handle_data(self, data: str) -> None:
        if data:
            self.current.add(Node("#text", parent=self.current, text=data))


def parse_html(text: str) -> Node:
    parser = HtmlParser()
    parser.feed(text)
    return parser.root


def norm(value: str) -> str:
    return re.sub(r"\s+", " ", value).strip()


def plain_text(node: Node | None, skip_tags: set[str] | None = None, skip_cls: set[str] | None = None) -> str:
    if node is None:
        return ""
    if node.text is not None:
        return node.text
    if node.tag in (skip_tags or set()):
        return ""
    if node.tag and any(token in node.cls().split() for token in (skip_cls or set())):
        return ""
    return "".join(plain_text(child, skip_tags, skip_cls) for child in node.children)


def raw_text(node: Node | None) -> str:
    if node is None:
        return ""
    if node.text is not None:
        return node.text
    return "".join(raw_text(child) for child in node.children)


def escape_md_text(value: str) -> str:
    value = value.replace("\\", "\\\\")
    for char in ("*", "_", "`", "[", "]", "<"):
        value = value.replace(char, "\\" + char)
    return value


def inline_children(node: Node) -> str:
    return "".join(render_inline(child) for child in node.children)


def render_inline(node: Node) -> str:
    if node.text is not None:
        return escape_md_text(norm(node.text))
    tag = node.tag
    if tag in ("svg", "script", "style", "button"):
        return ""
    if tag in ("strong", "b"):
        inner = inline_children(node).strip()
        return f"**{inner}**" if inner else ""
    if tag in ("em", "i"):
        inner = inline_children(node).strip()
        return f"*{inner}*" if inner else ""
    if tag == "code":
        code = norm(raw_text(node))
        ticks = "`" * max(1, max((len(run) for run in re.findall(r"`+", code)), default=0) + 1)
        pad = " " if code.startswith("`") or code.endswith("`") else ""
        return f"{ticks}{pad}{code}{pad}{ticks}"
    if tag == "br":
        return "<br>"
    if tag == "img":
        alt = norm(node.attrs.get("alt", ""))
        src = node.attrs.get("src", "")
        return f"![{escape_md_text(alt)}]({src})" if src else escape_md_text(alt)
    if tag == "a":
        label = inline_children(node).strip()
        href = node.attrs.get("href", "").strip()
        if not href or "vibefather.ai" in href:
            return label
        return f"[{label}]({href})"
    return inline_children(node)


def render_inline_block(node: Node) -> str:
    value = inline_children(node).strip()
    return re.sub(r"[ \t]{2,}", " ", value)


def max_backtick_run(value: str) -> int:
    return max((len(run) for run in re.findall(r"`+", value)), default=0)


def fence_for(value: str) -> str:
    return "`" * max(3, max_backtick_run(value) + 1)


def is_widget(node: Node) -> bool:
    if node.tag != "div":
        return False
    text = norm(node.text_content())
    if "正在加载互动实操工坊" in text:
        return True
    return "min-h-[360px]" in node.cls() and not node.find(tags={"pre", "table", "figure"})


@dataclass
class ConvertContext:
    html_path: Path
    media_dir: Path
    note_path: Path
    url_to_title: dict[str, str]
    copy_images: bool
    warnings: list[str] = field(default_factory=list)
    images: list[str] = field(default_factory=list)

    def copy_image(self, src: str) -> str | None:
        raw = src.strip()
        if not raw:
            return None
        source = (self.html_path.parent / raw).resolve()
        if not source.exists():
            self.warnings.append(f"缺少本地图片：{raw}")
            return None
        name = source.name
        target = self.media_dir / name
        if target.exists() and target.read_bytes() != source.read_bytes():
            stem = re.sub(r"[^a-zA-Z0-9._-]+", "-", self.html_path.stem).strip("-")[:24]
            target = self.media_dir / f"{stem}-{name}"
        if self.copy_images:
            self.media_dir.mkdir(parents=True, exist_ok=True)
            if not target.exists():
                shutil.copyfile(source, target)
        self.images.append(target.name)
        try:
            return Path(os.path.relpath(target, self.note_path.parent)).as_posix()
        except ValueError:
            return target.as_posix()


def render_aside(aside: Node) -> str:
    title = ""
    for div in aside.find_all(tags={"div"}):
        spans = div.find_all(tags={"span"})
        if spans:
            candidate = render_inline_block(spans[0])
            if candidate:
                title = candidate
                break
    paragraphs = [render_inline_block(p) for p in aside.find_all(tags={"p"})]
    paragraphs = [p for p in paragraphs if p]
    lines: list[str] = []
    if title:
        lines.append(f"**{title}**")
        lines.append("")
    for index, paragraph in enumerate(paragraphs):
        if index:
            lines.append("")
        lines.append(paragraph)
    return "\n".join("> " + line if line else ">" for line in lines)


def render_figure(figure: Node, ctx: ConvertContext) -> str:
    image = figure.find(tags={"img"})
    if not image:
        return ""
    caption_node = figure.find(tags={"figcaption"})
    caption = render_inline_block(caption_node) if caption_node else ""
    alt = norm(image.attrs.get("alt", "")) or norm(caption) or "配图"
    link = ctx.copy_image(image.attrs.get("src", ""))
    if not link:
        return f"<small>配图说明：{caption}</small>" if caption else ""
    output = f"![{escape_md_text(alt)}]({link})"
    if caption:
        output += f"\n\n<small>配图说明：{caption}</small>"
    return output


def render_list(list_node: Node) -> str:
    ordered = list_node.tag == "ol"
    items: list[str] = []
    index = 0
    for child in list_node.elements():
        if child.tag != "li":
            continue
        index += 1
        content = render_inline_block(child)
        if not content:
            continue
        items.append(f"{index}. {content}" if ordered else f"- {content}")
    return "\n".join(items)


def render_table(table: Node) -> str:
    rows: list[list[str]] = []
    for tr in table.find_all(tags={"tr"}):
        cells: list[str] = []
        for cell in tr.elements():
            if cell.tag not in ("th", "td"):
                continue
            value = render_inline_block(cell).replace("|", "\\|").replace("\n", "<br>")
            cells.append(value)
        if cells:
            rows.append(cells)
    if not rows:
        return ""
    width = max(len(row) for row in rows)
    rows = [row + [""] * (width - len(row)) for row in rows]
    output = ["| " + " | ".join(rows[0]) + " |", "| " + " | ".join(["---"] * width) + " |"]
    output.extend("| " + " | ".join(row) + " |" for row in rows[1:])
    return "\n".join(output)


def render_prompt_card(card: Node) -> str:
    header = card.find(tags={"div"}, cls_contains="border-b")
    spans = header.find_all(tags={"span"}) if header else []
    title = render_inline_block(spans[0]) if spans else "提示词"
    badge = render_inline_block(spans[1]) if len(spans) > 1 else ""
    button = header.find(tags={"button"}) if header else None
    label = norm(plain_text(button, skip_tags={"svg"})) if button else "复制"
    pre = card.find(tags={"pre"})
    code = raw_text(pre).replace("\r\n", "\n").strip("\n") if pre else ""
    footer_node = card.find(tags={"p"})
    footer = render_inline_block(footer_node) if footer_node else ""
    fence = fence_for(code)
    output = f"{fence}vf-prompt {title} | {badge} | {label}\n{code}\n{fence}"
    if footer:
        output += "\n\n" + footer
    return output


def render_pro_section(section: Node) -> str:
    header = section.elements()[0]
    chip_text = "Pro 实战速用包"
    tagline_node = None
    for span in header.find_all(tags={"span"}):
        if "pro-chip" in span.cls():
            continue
        if "text-xs" in span.cls() or "text-muted" in span.cls():
            tagline_node = span
            break
    tagline = render_inline_block(tagline_node) if tagline_node else ""
    if tagline and not re.search(r"[。.!！?？]$", tagline):
        tagline += "。"
    h3 = header.find(tags={"h3"})
    title = render_inline_block(h3) if h3 else "Pro 指令包"
    desc_node = header.find(tags={"p"})
    desc = render_inline_block(desc_node) if desc_node else ""

    pre = section.find(tags={"pre"})
    prompt_code = raw_text(pre).replace("\r\n", "\n").strip("\n") if pre else ""
    prompt_box = pre.parent if pre else None
    prompt_head = prompt_box.elements()[0] if prompt_box else None
    status_node = prompt_head.find(tags={"span"}) if prompt_head else None
    status = render_inline_block(status_node) if status_node else "Pro 指令包"
    prompt_button = prompt_head.find(tags={"button"}) if prompt_head else None
    prompt_label = norm(plain_text(prompt_button, skip_tags={"svg"})) if prompt_button else "复制"
    fence = fence_for(prompt_code)
    output = [f"## {chip_text}", tagline, f"### {title}", desc]
    output.append(f"{fence}vf-prompt {status} | | {prompt_label}\n{prompt_code}\n{fence}")

    wrap = section.find(tags={"div"}, cls_contains="mt-4 space-y-3")
    command_bar = None
    if wrap:
        for child in wrap.elements():
            if child.find(tags={"pre"}):
                continue
            if "npx " in norm(child.text_content()):
                command_bar = child
                break
    if command_bar:
        cmd_node = command_bar.find(tags={"span"}, cls_contains="truncate")
        command = norm(cmd_node.text_content()) if cmd_node else ""
        cmd_button = command_bar.find(tags={"button"})
        cmd_label = norm(plain_text(cmd_button, skip_tags={"svg"})) if cmd_button else "复制命令"
        if command:
            cmd_fence = fence_for(command)
            output.append(
                f"{cmd_fence}vf-command 配套模板命令（本次只记录原文，没有执行） | {cmd_label}\n{command}\n{cmd_fence}"
            )
    return "\n\n".join(part for part in output if part)


def render_blocks(container: Node, ctx: ConvertContext) -> str:
    chunks: list[str] = []
    for child in container.elements():
        tag = child.tag
        cls = child.cls()
        if tag == "h2":
            heading = norm(plain_text(child, skip_tags={"svg"}))
            if heading:
                chunks.append(f"## {heading}")
        elif tag in ("h3", "h4"):
            heading = norm(plain_text(child, skip_tags={"svg"}))
            if heading:
                chunks.append(f"{'#' * int(tag[1])} {heading}")
        elif tag == "p":
            text = render_inline_block(child)
            if text:
                chunks.append(text)
        elif tag == "aside":
            value = render_aside(child)
            if value:
                chunks.append(value)
        elif tag == "figure":
            value = render_figure(child, ctx)
            if value:
                chunks.append(value)
        elif tag in ("ul", "ol"):
            value = render_list(child)
            if value:
                chunks.append(value)
        elif tag == "table":
            value = render_table(child)
            if value:
                chunks.append(value)
        elif tag == "pre":
            code = raw_text(child).replace("\r\n", "\n").strip("\n")
            fence = fence_for(code)
            chunks.append(f"{fence}text\n{code}\n{fence}")
        elif tag == "section":
            value = render_blocks(child, ctx)
            if value:
                chunks.append(value)
        elif tag == "div":
            if is_widget(child):
                continue
            if child.find(tags={"pre"}) and child.find(tags={"button"}) and "overflow-hidden" in cls:
                chunks.append(render_prompt_card(child))
                continue
            table = child.find(tags={"table"})
            if table:
                value = render_table(table)
                if value:
                    chunks.append(value)
                continue
            # Unknown container: recurse so no prose is silently lost.
            if child.elements():
                ctx.warnings.append(f"未识别容器，已递归转换：<div class='{cls[:60]}'>")
                value = render_blocks(child, ctx)
                if value:
                    chunks.append(value)
                continue
            text = render_inline_block(child)
            if text:
                chunks.append(text)
        else:
            text = render_inline_block(child)
            if text:
                ctx.warnings.append(f"未识别标签 <{tag}>，已按行内文本保留")
                chunks.append(text)
    return "\n\n".join(chunk for chunk in chunks if chunk.strip())


def render_faq_section(section: Node) -> str:
    parts = ["## 常见问题"]
    for details in section.find_all(tags={"details"}):
        summary = details.find(tags={"summary"})
        if not summary:
            continue
        question = norm(plain_text(summary, skip_tags={"svg"}, skip_cls={"faq-plus"}))
        question = re.sub(r"[+＋\-−]+$", "", question).strip()
        answer_node = details.find(tags={"p"})
        answer = render_inline_block(answer_node) if answer_node else ""
        if question:
            block = f"### {question}"
            if answer:
                block += f"\n\n> {answer}"
            parts.append(block)
    return "\n\n".join(parts)


def normalize_url(value: str) -> str:
    return value.strip().split("#", 1)[0].rstrip("/")


def render_related_section(section: Node, ctx: ConvertContext) -> str:
    parts = ["## 顺便把这些关联概念也搞明白", ""]
    items: list[str] = []
    for anchor in section.find_all(tags={"a"}):
        href = normalize_url(anchor.attrs.get("href", ""))
        title = ctx.url_to_title.get(href, "")
        if not title:
            paragraphs = anchor.find_all(tags={"p"})
            title = norm(paragraphs[0].text_content()) if paragraphs else ""
            if href:
                ctx.warnings.append(f"关联概念未匹配到本地笔记：{href}（回退标题：{title}）")
        if title:
            items.append(f"- [[{title}]]")
    parts.append("\n".join(items))
    return "\n".join(parts).rstrip()


def convert_article(html_path: Path, ctx: ConvertContext) -> tuple[str, dict[str, str]]:
    root = parse_html(html_path.read_text(encoding="utf-8", errors="replace"))
    articles = [node for node in root.find_all(tags={"article"}) if node.find(tags={"h1"})]
    if not articles:
        raise ValueError(f"找不到正文 article：{html_path}")
    article = articles[0]
    header = article.elements()[0]
    kicker_node = header.find(tags={"div"}, cls_contains="gap-x-2.5")
    kicker = norm(plain_text(kicker_node)) if kicker_node else ""
    kicker = re.sub(r"\s*·\s*", " · ", kicker)
    title_node = header.find(tags={"h1"})
    title = norm(plain_text(title_node)) if title_node else ""
    subtitle_node = header.find(tags={"p"}, cls_contains="text-muted")
    subtitle = render_inline_block(subtitle_node) if subtitle_node else ""
    lead_node = header.find(tags={"p"}, cls_contains="rounded-r-xl")
    lead = render_inline_block(lead_node) if lead_node else ""

    body = article.find(tags={"div"}, cls_contains="space-y-12")
    body_sections = [child for child in body.elements() if child.tag == "section"] if body else []
    sections_md: list[str] = []
    for section in body_sections:
        rendered = render_blocks(section, ctx)
        if rendered:
            sections_md.append(rendered)
    for section in article.elements():
        if section.tag != "section":
            continue
        heading = section.find(tags={"h2"})
        heading_text = norm(plain_text(heading)) if heading else ""
        if heading_text == "记住这几条就够用了":
            rendered = render_blocks(section, ctx)
            if rendered:
                sections_md.append(rendered)
            break
    for section in article.elements():
        if section.tag != "section":
            continue
        if "border-pro" in section.cls():
            sections_md.append(render_pro_section(section))
            break
    for section in article.elements():
        if section.tag != "section":
            continue
        heading = section.find(tags={"h2"})
        heading_text = norm(plain_text(heading)) if heading else ""
        if heading_text == "常见问题":
            sections_md.append(render_faq_section(section))
            break
    for section in article.elements():
        if section.tag != "section":
            continue
        heading = section.find(tags={"h2"})
        heading_text = norm(plain_text(heading)) if heading else ""
        if heading_text == "顺便把这些关联概念也搞明白":
            sections_md.append(render_related_section(section, ctx))
            break

    lead_md = "\n\n".join(part for part in (subtitle, f"> {lead}" if lead else "") if part)
    body_md = "\n\n".join(sections_md)
    markdown = (
        f"# {title}\n\n"
        f"<!-- vf-title: {title} -->\n"
        f"<!-- vf-kicker: {kicker} -->\n\n"
        f"{lead_md}\n\n"
        f"{body_md}\n"
    )
    meta = {
        "title": title,
        "kicker": kicker,
        "subtitle": subtitle,
        "sections": str(len(sections_md)),
        "chars": str(len(re.sub(r"\s+", "", markdown))),
    }
    return markdown, meta


def read_note_frontmatter(note_path: Path) -> dict[str, str]:
    text = note_path.read_text(encoding="utf-8", errors="replace")
    match = re.match(r"^---\r?\n(.*?)\r?\n---\r?\n", text, re.S)
    if not match:
        return {}
    values: dict[str, str] = {}
    for line in match.group(1).splitlines():
        field = re.match(r'^([^\s:][^:]*):\s*"?(.*?)"?\s*$', line)
        if field:
            values[field.group(1).strip()] = field.group(2).strip()
    return values


def update_frontmatter(note_path: Path, canonical_url: str, source_page: str, today: str) -> str:
    text = note_path.read_text(encoding="utf-8", errors="replace")
    match = re.match(r"^---\r?\n(.*?)\r?\n---\r?\n", text, re.S)
    if not match:
        raise ValueError(f"目标笔记缺少 frontmatter：{note_path}")
    lines = match.group(1).replace("\r\n", "\n").splitlines()
    existing_keys = set()
    for line in lines:
        field = re.match(r"^([^\s:][^:]*):", line)
        if field:
            existing_keys.add(field.group(1).strip())
    replacements = {
        "来源": "用户手动保存的本地 HTML",
        "原始链接": canonical_url,
        "来源页面": source_page,
        "更新日期": today,
    }
    output: list[str] = []
    inserted: set[str] = set()

    def insert_missing_after_source() -> None:
        for extra in ("原始链接", "来源页面"):
            if extra not in existing_keys and extra not in inserted:
                output.append(f'{extra}: "{replacements[extra]}"')
                inserted.add(extra)

    for line in lines:
        field = re.match(r"^([^\s:][^:]*):", line)
        key = field.group(1).strip() if field else ""
        if key in replacements:
            output.append(f'{key}: "{replacements[key]}"')
            if key == "来源":
                insert_missing_after_source()
            continue
        output.append(line.replace("状态/待补全", "状态/已补全"))
    if "状态/已补全" not in "\n".join(output):
        # Existing notes all carry the pending tag; keep a safe fallback.
        if "tags:" in output:
            output.append('  - "状态/已补全"')
        else:
            output.append("tags:")
            output.append('  - "状态/已补全"')
    return "\n".join(output)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("html_files", nargs="+", type=Path)
    parser.add_argument("--vault", default="sample-vault/VibeFather学习", type=Path)
    parser.add_argument(
        "--media-dir",
        type=Path,
        default=None,
        help="笔记图片保存目录；默认放在笔记库内，随笔记一同云同步",
    )
    parser.add_argument("--public-dir", type=Path, default=None, help=argparse.SUPPRESS)
    parser.add_argument("--write", action="store_true", help="写入笔记并复制本地图片；默认只检查")
    parser.add_argument("--stdout", action="store_true", help="输出转换后的 Markdown（单文件时）")
    parser.add_argument("--exclude-url", action="append", default=[])
    parser.add_argument("--only-url", default="")
    args = parser.parse_args()

    vault = args.vault
    media_dir = args.media_dir or args.public_dir or (vault / "媒体")
    try:
        media_dir.resolve().relative_to(vault.resolve())
    except ValueError:
        print("WARN: 图片目录不在 --vault 内，云同步不会自动包含这些图片", file=sys.stderr)
    notes = sorted(vault.rglob("*.md"))
    url_to_note: dict[str, tuple[Path, str]] = {}
    url_to_title: dict[str, str] = {}
    for note_path in notes:
        meta = read_note_frontmatter(note_path)
        url = normalize_url(meta.get("原始链接", ""))
        if url and "教程/" in note_path.as_posix():
            title = meta.get("标题", note_path.stem)
            url_to_note[url] = (note_path, title)
            url_to_title[url] = title

    excluded = {normalize_url(url) for url in args.exclude_url}
    today = date.today().isoformat()
    failures = 0
    for html_path in args.html_files:
        raw_html = html_path.read_text(encoding="utf-8", errors="replace")
        canonical_match = (
            re.search(r'<link[^>]+rel="canonical"[^>]+href="([^"]+)"', raw_html)
            or re.search(r'<meta[^>]+property="og:url"[^>]+content="([^"]+)"', raw_html)
        )
        canonical_url = normalize_url(canonical_match.group(1)) if canonical_match else ""
        if not canonical_url:
            print(f"SKIP（无 canonical URL）: {html_path.name}")
            continue
        if canonical_url in excluded or (args.only_url and canonical_url != normalize_url(args.only_url)):
            continue
        target = url_to_note.get(canonical_url)
        if not target:
            print(f"SKIP（无对应概念笔记）: {canonical_url} <- {html_path.name}")
            failures += 1
            continue
        note_path, _ = target
        root = parse_html(raw_html)
        title_node = root.find(tags={"title"})
        source_page = norm(plain_text(title_node)) if title_node else html_path.stem
        ctx = ConvertContext(
            html_path=html_path,
            media_dir=media_dir,
            note_path=note_path,
            url_to_title=url_to_title,
            copy_images=args.write,
        )
        markdown, meta = convert_article(html_path, ctx)
        frontmatter = update_frontmatter(note_path, canonical_url, source_page, today)
        final = f"---\n{frontmatter}\n---\n\n{markdown}"
        status = "WRITE" if args.write else "CHECK"
        print(
            f"{status}: {note_path.relative_to(vault)} <- {html_path.name}\n"
            f"  title={meta['title']} | sections={meta['sections']} | chars={meta['chars']} | images={ctx.images}"
        )
        for warning in ctx.warnings:
            print(f"  WARN: {warning}")
        if args.write:
            note_path.write_text(final, encoding="utf-8", newline="\n")
        if args.stdout:
            sys.stdout.write(final)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
