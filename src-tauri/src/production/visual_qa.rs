//! Real-browser layout QA for generated note visuals.
//!
//! The renderer is deterministic, but CSS is still CSS: a long Chinese label
//! can overflow a fixed column, a nested flex can clip text, or a custom
//! accent can make a 575px block unreadable at 350px. This module renders the
//! blocks in the WebView2/Edge engine that the app already uses and reads
//! measured geometry back through `--dump-dom`.
//!
//! It is deliberately optional. If Edge is not available, the caller keeps the
//! structured specs and renders them anyway; the note must not fail just
//! because a QA binary is missing.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VisualCheck {
    pub index: usize,
    pub width: u32,
    pub mode: String,
    pub height: u32,
    pub overflow: usize,
    pub clipped: usize,
    #[serde(default)]
    pub edge: usize,
    pub min_font: f64,
    pub body_min_font: f64,
    #[serde(default)]
    pub errors: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// A screenshot of one rendered visual block at one width/theme pair. The
/// bytes are PNG; the visual judge turns them into data URLs only when it is
/// about to call the vision model, so the QA path itself stays network-free.
#[derive(Debug, Clone)]
pub struct VisualShot {
    pub index: usize,
    pub width: u32,
    pub mode: String,
    pub height: u32,
    pub png: Vec<u8>,
}

impl VisualCheck {
    pub fn pass(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn label(&self) -> String {
        format!("{}px/{}", self.width, self.mode)
    }
}

/// Measure every rendered block at the widths the note UI actually uses:
/// full-width reading (1120px on a 1440 window), the 575px reference column,
/// and a 350px narrow window, in light and dark themes.
pub async fn measure(
    blocks: &[String],
    token: &CancellationToken,
) -> Result<Vec<VisualCheck>, String> {
    if blocks.is_empty() {
        return Ok(Vec::new());
    }
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    let blocks = blocks.to_vec();
    let checks = tokio::task::spawn_blocking(move || measure_blocking(&blocks))
        .await
        .map_err(|error| format!("视觉 QA 线程失败：{error}"))??;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    Ok(checks)
}

/// Measure every block in its own document. Skill HTML owns its own CSS and
/// may use selectors that collide across blocks; the app renders each visual
/// in its own iframe, so QA must do the same to avoid cross-block leakage.
pub async fn measure_isolated(
    blocks: &[String],
    token: &CancellationToken,
) -> Result<Vec<VisualCheck>, String> {
    if blocks.is_empty() {
        return Ok(Vec::new());
    }
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    let blocks = blocks.to_vec();
    let checks = tokio::task::spawn_blocking(move || measure_isolated_blocking(&blocks))
        .await
        .map_err(|error| format!("视觉 QA 线程失败：{error}"))??;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    Ok(checks)
}

fn measure_isolated_blocking(blocks: &[String]) -> Result<Vec<VisualCheck>, String> {
    let edge =
        edge_path().ok_or_else(|| "没有找到 Microsoft Edge，跳过真实渲染验收".to_string())?;
    let mut checks = Vec::new();
    let mut errors = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        for width in [1120u32, 575u32, 350u32] {
            let page = build_page(std::slice::from_ref(block), width);
            match run_edge(&edge, &page, width) {
                Ok(dom) => match extract_metrics(&dom) {
                    Ok(json) => match serde_json::from_str::<Vec<VisualCheck>>(&json) {
                        Ok(mut parsed) => {
                            for check in &mut parsed {
                                check.index = index;
                            }
                            checks.append(&mut parsed);
                        }
                        Err(error) => errors.push(format!(
                            "第 {} 张图 {width}px QA 结果无法解析：{error}",
                            index + 1
                        )),
                    },
                    Err(error) => errors.push(format!(
                        "第 {} 张图 {width}px：{error}（DOM {} B）",
                        index + 1,
                        dom.len()
                    )),
                },
                Err(error) => errors.push(format!("第 {} 张图 {width}px：{error}", index + 1)),
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("；"));
    }
    if checks.is_empty() {
        return Err("视觉 QA 没有返回结果".into());
    }
    Ok(checks)
}

/// Capture the three review views used by the aesthetic judge: desktop light,
/// reading-column light, and reading-column dark. Geometry QA still measures
/// 1120/575/350 in both themes; the judge does not need nine near-duplicate
/// screenshots, but it does need to see both hierarchy and narrow contrast.
pub async fn capture(
    blocks: &[String],
    indices: &[usize],
    token: &CancellationToken,
) -> Result<Vec<VisualShot>, String> {
    if blocks.is_empty() || indices.is_empty() {
        return Ok(Vec::new());
    }
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    let blocks = blocks.to_vec();
    let indices = indices.to_vec();
    let shots = tokio::task::spawn_blocking(move || capture_blocking(&blocks, &indices))
        .await
        .map_err(|error| format!("视觉截图线程失败：{error}"))??;
    if token.is_cancelled() {
        return Err("已取消".into());
    }
    Ok(shots)
}

fn measure_blocking(blocks: &[String]) -> Result<Vec<VisualCheck>, String> {
    let edge =
        edge_path().ok_or_else(|| "没有找到 Microsoft Edge，跳过真实渲染验收".to_string())?;
    let debug_dir = std::env::var_os("YEBIAN_VISUAL_QA_DEBUG").map(PathBuf::from);
    let mut checks = Vec::new();
    let mut errors = Vec::new();
    for width in [1120u32, 575u32, 350u32] {
        let page = build_page(blocks, width);
        if let Some(dir) = &debug_dir {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join(format!("qa-{width}.html")), &page);
        }
        match run_edge(&edge, &page, width) {
            Ok(dom) => {
                if let Some(dir) = &debug_dir {
                    let _ = std::fs::write(dir.join(format!("qa-{width}.dom.html")), &dom);
                }
                match extract_metrics(&dom) {
                    Ok(json) => match serde_json::from_str::<Vec<VisualCheck>>(&json) {
                        Ok(mut parsed) => checks.append(&mut parsed),
                        Err(error) => errors.push(format!("{width}px QA 结果无法解析：{error}")),
                    },
                    Err(error) => errors.push(format!("{width}px：{error}（DOM {} B）", dom.len())),
                }
            }
            Err(error) => errors.push(format!("{width}px：{error}")),
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("；"));
    }
    if checks.is_empty() {
        return Err("视觉 QA 没有返回结果".into());
    }
    Ok(checks)
}

fn capture_blocking(blocks: &[String], indices: &[usize]) -> Result<Vec<VisualShot>, String> {
    let edge =
        edge_path().ok_or_else(|| "没有找到 Microsoft Edge，无法生成评审截图".to_string())?;
    let debug_dir = std::env::var_os("YEBIAN_VISUAL_QA_DEBUG").map(PathBuf::from);
    let mut shots = Vec::new();
    let views = [(1120u32, "light"), (575u32, "light"), (575u32, "dark")];

    for &index in indices {
        let block = blocks
            .get(index)
            .ok_or_else(|| format!("视觉截图索引越界：{index}"))?;
        let mut heights = std::collections::HashMap::new();
        for width in [1120u32, 575u32] {
            let page = build_page(std::slice::from_ref(block), width);
            let dom = run_edge(&edge, &page, width)?;
            let checks: Vec<VisualCheck> = extract_metrics(&dom).and_then(|json| {
                serde_json::from_str(&json)
                    .map_err(|error| format!("视觉截图测量结果无法解析：{error}"))
            })?;
            for check in checks {
                heights.insert((width, check.mode.clone()), check.height);
            }
        }

        for (width, mode) in views {
            let measured = heights
                .get(&(width, mode.to_string()))
                .copied()
                .filter(|height| *height > 0)
                .ok_or_else(|| format!("第 {} 张图缺少 {width}px/{mode} 高度", index + 1))?;
            let page = build_shot_page(block, width, mode);
            let png = run_edge_screenshot(&edge, &page, width, measured + 2)?;
            if let Some(dir) = &debug_dir {
                let _ = std::fs::create_dir_all(dir);
                let _ = std::fs::write(
                    dir.join(format!("judge-{}-{width}-{mode}.png", index + 1)),
                    &png,
                );
            }
            shots.push(VisualShot {
                index,
                width,
                mode: mode.to_string(),
                height: measured,
                png,
            });
        }
    }
    Ok(shots)
}

fn build_page(blocks: &[String], width: u32) -> String {
    let fonts = qa_font_css();
    let mut stages = String::new();
    for (index, block) in blocks.iter().enumerate() {
        stages.push_str(&format!(
            "<section class=\"ybq\" data-ybq data-index=\"{index}\">{block}</section>\n"
        ));
    }
    format!(
        r#"<!doctype html><html data-mode="light"><head><meta charset="utf-8"><style>
{fonts}
:root{{--paper:#f6f8fa;--surface:#fff;--ink:#1f2328;--ink-2:#57606a;--ink-3:#5f6b76;--line:#d8dee4;--line-2:#afb8c1;--blue:#0969da;--gold:#9a6700;--green:#1a7f37;--red:#cf222e;--sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",sans-serif;--serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;--mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace}}
:root[data-mode="dark"]{{--paper:#0d1117;--surface:#161b22;--ink:#e6edf3;--ink-2:#b1bac4;--ink-3:#8b949e;--line:#30363d;--line-2:#484f58;--blue:#4493f8;--gold:#d29922;--green:#3fb950;--red:#f85149;--sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",sans-serif;--serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;--mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace}}
*,*::before,*::after{{box-sizing:border-box}}
html,body{{margin:0;padding:0;background:var(--paper)}}
body{{font-family:"Microsoft YaHei","PingFang SC",system-ui,sans-serif}}
.ybq{{width:{width}px;margin:0 0 18px;padding:0}}
</style></head><body>
{stages}
<script>
async function measureAll() {{
try {{
  const bodySelectors='.ybv-tl-text,.ybv-step-text,.ybv-layer-text,.ybv-cmp-text,.ybv-cmp-val,.ybv-mx-text,.ybv-bar-label,.ybv-metric-text,.ybv-quote-text,[data-ybv-skill] p,[data-ybv-skill] li,[data-ybv-skill] td';
  function collect(){{
    return [...document.querySelectorAll('[data-ybq]')].map(stage=>{{
      const index=Number(stage.dataset.index);
      const block=stage.querySelector('.ybv');
      const mode=document.documentElement.dataset.mode||'light';
      if(!block) return {{index,width:{width},mode,height:0,overflow:1,clipped:0,edge:0,minFont:0,bodyMinFont:0,errors:['没有找到 .ybv'],warnings:[]}};
      const br=block.getBoundingClientRect();
      let overflow=0,clipped=0,edge=0,minFont=99,bodyMinFont=99,minFontEl='',bodyMinEl='';
      for(const el of [block,...block.querySelectorAll('*')]){{
        const cs=getComputedStyle(el);
        if(cs.display==='none'||cs.visibility==='hidden'||cs.opacity==='0') continue;
        const text=(el.innerText||'').trim();
        if(text){{
          const fs=parseFloat(cs.fontSize)||99;
          if(fs<minFont){{minFont=fs;minFontEl=el.className||el.tagName;}}
          if(el.matches(bodySelectors)&&fs<bodyMinFont){{bodyMinFont=fs;bodyMinEl=el.className||el.tagName;}}
        }}
        const r=el.getBoundingClientRect();
        if(r.width>0){{
          if(r.right>br.right+1||r.left<br.left-1) overflow++;
          if(text){{
            try{{
              const range=document.createRange();
              range.selectNodeContents(el);
              const rr=range.getBoundingClientRect();
              if(rr.width>0&&(rr.right>br.right+1||rr.left<br.left-1)) overflow++;
              if(rr.width>0&&(rr.left<br.left+1||rr.right>br.right-1)) edge++;
            }}catch(_error){{}}
          }}
        }}
        if((cs.overflowX==='hidden'||cs.overflowX==='clip')&&el.scrollWidth>el.clientWidth+1) clipped++;
      }}
      const height=Math.ceil(br.height);
      const errors=[],warnings=[];
      if(overflow) errors.push('有 '+overflow+' 个元素超出图块边界');
      if(clipped) errors.push('有 '+clipped+' 个元素文字被裁切');
      if(edge) errors.push('有 '+edge+' 处文字贴边（左右留白不足 1px）');
      if(bodyMinFont>0&&bodyMinFont<12.5) errors.push('正文字号 '+bodyMinFont.toFixed(1)+'px（'+bodyMinEl+'），小于 12.5px');
      if(minFont>0&&minFont<10.5) errors.push('标签字号 '+minFont.toFixed(1)+'px（'+minFontEl+'），小于 10.5px');
      if(height>1200) warnings.push('图块高 '+height+'px，超过 1200px');
      return {{index,width:{width},mode,height,overflow,clipped,edge,minFont:minFont===99?0:minFont,bodyMinFont:bodyMinFont===99?0:bodyMinFont,errors,warnings}};
    }});
  }}
  const light=collect();
  document.documentElement.dataset.mode='dark';
  const dark=collect();
  const pre=document.createElement('pre');
  pre.id='ybq';
  pre.textContent=JSON.stringify([...light,...dark]);
  document.body.appendChild(pre);
}} catch(error) {{
  const pre=document.createElement('pre');
  pre.id='ybq';
  pre.textContent='QA_SCRIPT_ERROR '+String(error&&error.stack||error);
  document.body.appendChild(pre);
}}
}}
Promise.race([document.fonts.ready,new Promise(resolve=>setTimeout(resolve,1500))]).then(measureAll);
</script></body></html>"#
    )
}

fn build_shot_page(block: &str, width: u32, mode: &str) -> String {
    let theme = if mode == "dark" { "dark" } else { "light" };
    let fonts = qa_font_css();
    format!(
        r#"<!doctype html><html data-mode="{theme}"><head><meta charset="utf-8"><style>
{fonts}
:root{{--paper:#f6f8fa;--surface:#fff;--ink:#1f2328;--ink-2:#57606a;--ink-3:#5f6b76;--line:#d8dee4;--line-2:#afb8c1;--blue:#0969da;--gold:#9a6700;--green:#1a7f37;--red:#cf222e;--sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",sans-serif;--serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;--mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace}}
:root[data-mode="dark"]{{--paper:#0d1117;--surface:#161b22;--ink:#e6edf3;--ink-2:#b1bac4;--ink-3:#8b949e;--line:#30363d;--line-2:#484f58;--blue:#4493f8;--gold:#d29922;--green:#3fb950;--red:#f85149;--sans:"Sora","Noto Sans SC","PingFang SC","Microsoft YaHei",sans-serif;--serif:"Newsreader","Noto Serif SC","Songti SC","SimSun",serif;--mono:"Bricolage Grotesque","Cascadia Code",Consolas,monospace}}
*,*::before,*::after{{box-sizing:border-box}}
html,body{{margin:0;padding:0;background:var(--paper)}}
body{{font-family:"Microsoft YaHei","PingFang SC",system-ui,sans-serif;overflow:hidden}}
.ybq{{width:{width}px;margin:0;padding:0}}
</style></head><body><section class="ybq" data-ybq>{block}</section></body></html>"#
    )
}

fn qa_font_css() -> String {
    let mut dirs = Vec::new();
    if let Ok(value) = std::env::var("YEBIAN_VISUAL_FONT_DIR") {
        dirs.push(PathBuf::from(value));
    }
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/assets/fonts"));
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("src/assets/fonts"));
        dirs.push(cwd.join("../src/assets/fonts"));
    }
    let Some(dir) = dirs
        .into_iter()
        .find(|dir| dir.join("noto-serif-sc-600.woff2").is_file())
    else {
        return String::new();
    };
    let faces = [
        ("Sora", 400, "sora-400.woff2"),
        ("Sora", 500, "sora-500.woff2"),
        ("Newsreader", 400, "newsreader-400.woff2"),
        ("Bricolage Grotesque", 400, "bricolage-400.woff2"),
        ("Bricolage Grotesque", 500, "bricolage-500.woff2"),
        ("Noto Serif SC", 400, "noto-serif-sc-400.woff2"),
        ("Noto Serif SC", 600, "noto-serif-sc-600.woff2"),
    ];
    faces
        .into_iter()
        .filter_map(|(family, weight, file)| {
            let url = url::Url::from_file_path(dir.join(file)).ok()?;
            Some(format!(
                "@font-face{{font-family:\"{family}\";font-style:normal;font-weight:{weight};font-display:block;src:url(\"{url}\") format(\"woff2\")}}"
            ))
        })
        .collect()
}

fn run_edge(edge: &Path, page: &str, width: u32) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!(
        "yebian-visual-qa-{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建 QA 目录失败：{error}"))?;
    let html = dir.join("index.html");
    let result = (|| {
        std::fs::write(&html, page).map_err(|error| format!("写入 QA 页面失败：{error}"))?;
        let url = url::Url::from_file_path(&html)
            .map_err(|_| "QA 页面路径无法转成 file URL".to_string())?;
        let profile = dir.join("profile");
        let mut command = Command::new(edge);
        command.args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-sync",
            "--disable-extensions",
            "--hide-scrollbars",
            &format!("--window-size={},1400", width.max(760) + 40),
            "--virtual-time-budget=2500",
            "--dump-dom",
        ]);
        command.arg(format!("--user-data-dir={}", profile.display()));
        command.arg(url.as_str());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command
            .output()
            .map_err(|error| format!("启动 Edge 失败：{error}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "Edge QA 退出失败：{}",
                stderr.chars().take(300).collect::<String>()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn run_edge_screenshot(
    edge: &Path,
    page: &str,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let dir = std::env::temp_dir().join(format!(
        "yebian-visual-shot-{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建截图目录失败：{error}"))?;
    let html = dir.join("index.html");
    let shot = dir.join("shot.png");
    let result = (|| {
        std::fs::write(&html, page).map_err(|error| format!("写入截图页面失败：{error}"))?;
        let url = url::Url::from_file_path(&html)
            .map_err(|_| "截图页面路径无法转成 file URL".to_string())?;
        let profile = dir.join("profile");
        let mut command = Command::new(edge);
        command.args([
            "--headless=new",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--hide-scrollbars",
            "--force-device-scale-factor=2",
            &format!("--window-size={width},{}", height.max(80)),
            "--virtual-time-budget=2500",
            &format!("--screenshot={}", shot.display()),
        ]);
        command.arg(format!("--user-data-dir={}", profile.display()));
        command.arg(url.as_str());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command
            .output()
            .map_err(|error| format!("启动 Edge 截图失败：{error}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "Edge 截图失败：{}",
                stderr.chars().take(300).collect::<String>()
            ));
        }
        let mut bytes = Vec::new();
        for _ in 0..20 {
            if let Ok(value) = std::fs::read(&shot) {
                if !value.is_empty() {
                    bytes = value;
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
            return Err("Edge 没有写出有效 PNG 截图".into());
        }
        Ok(bytes)
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn extract_metrics(dom: &str) -> Result<String, String> {
    let start = dom
        .find("<pre id=\"ybq\">")
        .or_else(|| dom.find("<pre id='ybq'>"))
        .ok_or_else(|| "Edge 没有返回 QA 指标（页面脚本可能未执行）".to_string())?;
    let body_start = dom[start..]
        .find('>')
        .map(|offset| start + offset + 1)
        .ok_or_else(|| "QA 指标节点不完整".to_string())?;
    let end = dom[body_start..]
        .find("</pre>")
        .map(|offset| body_start + offset)
        .ok_or_else(|| "QA 指标节点没有结束".to_string())?;
    Ok(unescape_html(&dom[body_start..end]))
}

fn unescape_html(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn edge_path() -> Option<PathBuf> {
    if let Ok(value) = std::env::var("YEBIAN_EDGE_PATH") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Some(path);
        }
    }
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
    ];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join(r"Microsoft\Edge\Application\msedge.exe"));
    }
    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    #[cfg(windows)]
    {
        let output = Command::new("where").arg("msedge").output().ok()?;
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty()) {
                let path = PathBuf::from(line);
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_from_dump_dom() {
        let dom = "<html><body><pre id=\"ybq\">[{\"index\":0,\"width\":575}]</pre></body></html>";
        assert_eq!(
            extract_metrics(dom).unwrap(),
            "[{\"index\":0,\"width\":575}]"
        );
    }

    #[test]
    fn escapes_are_decoded() {
        assert_eq!(unescape_html("&lt;b&gt;&amp;&quot;"), "<b>&\"");
    }

    #[test]
    fn qa_pages_match_app_box_model_and_wait_for_fonts() {
        let block = "<div class=\"ybv\"></div>".to_string();
        let page = build_page(std::slice::from_ref(&block), 575);
        assert!(page.contains("box-sizing:border-box"));
        assert!(page.contains("document.fonts.ready"));
        let shot = build_shot_page(&block, 575, "light");
        assert!(shot.contains("box-sizing:border-box"));
    }

    #[test]
    fn compare_table_stays_visible_until_the_479px_breakpoint() {
        let css = super::super::visual_style::VISUAL_CSS;
        let (wide, narrow) = css
            .split_once("@container (max-width:479px)")
            .expect("479px compare breakpoint");
        let wide_tail = wide
            .rsplit_once("@container (max-width:719px)")
            .expect("719px container query")
            .1;
        assert!(!wide_tail.contains(".ybv-cmp-head,.ybv-cmp-rows{display:none}"));
        assert!(narrow.contains(".ybv-cmp-head,.ybv-cmp-rows{display:none}"));
        assert!(narrow.contains(".ybv-cmp-narrow{display:grid"));
    }

    #[test]
    fn check_accepts_old_payload_without_edge_count() {
        let parsed: VisualCheck = serde_json::from_str(
            r#"{"index":0,"width":575,"mode":"light","height":100,"overflow":0,"clipped":0,"minFont":12,"bodyMinFont":13,"errors":[],"warnings":[]}"#,
        )
        .unwrap();
        assert_eq!(parsed.edge, 0);
    }

    /// Manual review helper for a real note: measure its kept visual blocks
    /// at all QA widths and write the three judge views to PNG. Set
    /// `YEBIAN_VISUAL_NOTE` and `YEBIAN_VISUAL_NOTE_OUT`, then run with
    /// `--ignored --nocapture`. This does not call any model.
    #[tokio::test]
    #[ignore = "reads a note and writes QA screenshots"]
    async fn capture_note_visuals_from_env() {
        let note_path = std::env::var("YEBIAN_VISUAL_NOTE").expect("YEBIAN_VISUAL_NOTE");
        let out_dir = std::env::var("YEBIAN_VISUAL_NOTE_OUT").expect("YEBIAN_VISUAL_NOTE_OUT");
        let note = std::fs::read_to_string(&note_path).expect("read note");
        let blocks = note_visual_blocks(&note);
        assert!(!blocks.is_empty(), "no visual blocks in {note_path}");
        let token = CancellationToken::new();
        let checks = measure(&blocks, &token).await.expect("geometry qa");
        let mut failed = 0usize;
        for check in &checks {
            if !check.pass() {
                failed += 1;
                eprintln!(
                    "FAIL {} #{}: {}",
                    check.label(),
                    check.index + 1,
                    check.errors.join("；")
                );
            }
        }
        let indices: Vec<usize> = (0..blocks.len()).collect();
        let shots = capture(&blocks, &indices, &token)
            .await
            .expect("capture screenshots");
        std::fs::create_dir_all(&out_dir).expect("create out dir");
        for shot in shots {
            let name = format!("note-{}-{}-{}.png", shot.index + 1, shot.width, shot.mode);
            std::fs::write(std::path::Path::new(&out_dir).join(name), shot.png)
                .expect("write shot");
        }
        println!(
            "note={} blocks={} checks={} failed={} out={}",
            note_path,
            blocks.len(),
            checks.len(),
            failed,
            out_dir
        );
    }

    fn note_visual_blocks(note: &str) -> Vec<String> {
        let lines: Vec<&str> = note.lines().collect();
        let mut blocks = Vec::new();
        let mut index = 0usize;
        while index < lines.len() {
            if lines[index].trim().eq_ignore_ascii_case("```html") {
                let mut end = index + 1;
                while end < lines.len() && lines[end].trim() != "```" {
                    end += 1;
                }
                if end < lines.len() {
                    let body = lines[index + 1..end].join("\n");
                    if body.contains("class=\"ybw\"") || body.contains("class=\"ybv") {
                        blocks.push(body);
                    }
                }
                index = end + 1;
                continue;
            }
            index += 1;
        }
        blocks
    }
}
