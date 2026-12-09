//! Deterministic renderer for the visual DSL.
//!
//! The model chooses a structure and fills fields; this file owns the actual
//! HTML and CSS. Keeping layout here is what makes typography, spacing, dark
//! mode and narrow-column behaviour stable across notes.

use super::visual::{
    BarValue, VisualColumn, VisualItem, VisualSpec, bar_value, format_number, item_value_text,
};
use super::visual_style::VISUAL_CSS;

/*
const VISUAL_CSS_LEGACY: &str = r#"
.ybw{container-type:inline-size;margin:0}
.ybv{--ybv-surface:var(--surface,#fff);--ybv-paper:var(--paper,#f6f8fa);--ybv-rail:var(--rail,#eef1f4);--ybv-ink:var(--ink,#1f2328);--ybv-ink-2:var(--ink-2,#57606a);--ybv-ink-3:var(--ink-3,#5f6b76);--ybv-line:var(--line,#d8dee4);--ybv-line-2:var(--line-2,#afb8c1);--ybv-blue:var(--blue,#0969da);--ybv-gold:var(--gold,#9a6700);--ybv-green:var(--green,#1a7f37);--ybv-red:var(--red,#cf222e);--ybv-accent:var(--ybv-blue);--ybv-accent-soft:color-mix(in srgb,var(--ybv-accent) 9%,transparent);--ybv-sans:"Microsoft YaHei","PingFang SC","Noto Sans CJK SC",system-ui,sans-serif;--ybv-serif:"Songti SC","SimSun","Noto Serif CJK SC",serif;--ybv-mono:"Cascadia Code",Consolas,"SFMono-Regular",monospace;position:relative;padding:18px 18px 16px;border:1px solid var(--ybv-line);border-radius:3px;background:linear-gradient(180deg,color-mix(in srgb,var(--ybv-surface) 97%,var(--ybv-paper)),var(--ybv-surface));color:var(--ybv-ink);font-family:var(--ybv-sans);font-size:15px;line-height:1.65;text-align:left;overflow:hidden;-webkit-print-color-adjust:exact;print-color-adjust:exact}
.ybv::before{content:"";position:absolute;left:0;top:0;width:88px;height:2px;background:var(--ybv-accent)}
.ybv.is-gold{--ybv-accent:var(--ybv-gold)}
.ybv.is-green{--ybv-accent:var(--ybv-green)}
.ybv.is-red{--ybv-accent:var(--ybv-red)}
.ybv.is-ink{--ybv-accent:var(--ybv-ink-2)}
.ybv-kicker{display:flex;align-items:center;gap:9px;font:600 11px/1 var(--ybv-mono);letter-spacing:.15em;color:var(--ybv-accent);text-transform:uppercase}
.ybv-kicker::after{content:"";height:1px;flex:1;background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-accent) 35%,transparent),transparent)}
.ybv-title{margin:9px 0 0;font-size:21px;line-height:1.35;font-weight:600;letter-spacing:-.01em}
.ybv-sub{margin:5px 0 0;font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2);max-width:52ch}
.ybv-body{margin-top:16px}
.ybv-foot{margin-top:14px;padding-top:10px;border-top:1px dashed var(--ybv-line);font-size:12px;line-height:1.55;color:var(--ybv-ink-3)}
.ybv-timeline{display:grid}
.ybv-tl-item{display:grid;grid-template-columns:64px minmax(0,1fr);gap:14px;padding-bottom:18px;--ybv-dot:var(--ybv-item-accent,var(--ybv-accent))}
.ybv-tl-item:last-child{padding-bottom:0}
.ybv-tl-date{padding-top:2px;text-align:right;font:600 11px/1.45 var(--ybv-mono);letter-spacing:.03em;color:var(--ybv-ink-3)}
.ybv-tl-content{position:relative;padding-left:18px}
.ybv-tl-content::before{content:"";position:absolute;left:-1px;top:1px;bottom:-18px;width:1px;background:var(--ybv-line)}
.ybv-tl-item:last-child .ybv-tl-content::before{bottom:0}
.ybv-tl-dot{position:absolute;left:-5px;top:4px;width:9px;height:9px;border-radius:50%;background:var(--ybv-surface);border:2px solid var(--ybv-dot);box-shadow:0 0 0 3px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-dot{background:var(--ybv-dot);box-shadow:0 0 0 4px var(--ybv-accent-soft)}
.ybv-tl-item.is-key .ybv-tl-title{color:var(--ybv-dot)}
.ybv-tl-title{font-size:15px;line-height:1.45;font-weight:600}
.ybv-tl-text{margin-top:3px;font-size:14px;line-height:1.65;color:var(--ybv-ink-2)}
.ybv-tl-meta{margin-top:4px;font:600 11px/1.45 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.03em}
.ybv-process{display:grid}
.ybv-step{display:grid;grid-template-columns:28px minmax(0,1fr);gap:12px;position:relative;padding-bottom:16px}
.ybv-step:last-child{padding-bottom:0}
.ybv-step::before{content:"";position:absolute;left:13px;top:26px;bottom:0;width:1px;background:var(--ybv-line)}
.ybv-step:last-child::before{display:none}
.ybv-step-num{position:relative;z-index:1;width:26px;height:26px;border-radius:50%;background:var(--ybv-accent-soft);color:var(--ybv-accent);font:600 11px/26px var(--ybv-mono);text-align:center}
.ybv-step.is-key .ybv-step-num{background:var(--ybv-accent);color:var(--ybv-surface)}
.ybv-step.is-key .ybv-step-title{color:var(--ybv-accent)}
.ybv-step-title{font-size:15px;line-height:1.45;font-weight:600;padding-top:2px}
.ybv-step-text{margin-top:3px;font-size:14px;line-height:1.65;color:var(--ybv-ink-2)}
.ybv-layers{display:grid;gap:8px}
.ybv-layer{display:grid;grid-template-columns:96px minmax(0,1fr);gap:12px;padding:10px 12px;border:1px solid var(--ybv-line);border-left:2px solid var(--ybv-item-accent,var(--ybv-accent));background:linear-gradient(90deg,var(--ybv-accent-soft),transparent 62%)}
.ybv-layer.is-key{background:linear-gradient(90deg,color-mix(in srgb,var(--ybv-item-accent,var(--ybv-accent)) 15%,transparent),transparent 68%);border-left-width:3px}
.ybv-layer-label{font:600 11px/1.45 var(--ybv-mono);letter-spacing:.05em;color:var(--ybv-item-accent,var(--ybv-accent));padding-top:2px}
.ybv-layer-title{font-size:14.5px;line-height:1.45;font-weight:600}
.ybv-layer-text{margin-top:2px;font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2)}
.ybv-compare{display:grid;gap:10px}
.ybv-cmp-head{display:grid;grid-template-columns:repeat(var(--cols,2),minmax(0,1fr));gap:10px}
.ybv-cmp-col{padding:12px;border:1px solid var(--ybv-line);border-top:2px solid var(--col-accent,var(--ybv-accent));background:linear-gradient(180deg,color-mix(in srgb,var(--col-accent,var(--ybv-accent)) 7%,transparent),transparent 72%)}
.ybv-cmp-label{font:600 11px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--col-accent,var(--ybv-accent));text-transform:uppercase}
.ybv-cmp-title{margin-top:5px;font-size:15px;line-height:1.4;font-weight:600}
.ybv-cmp-text{margin-top:3px;font-size:13.5px;line-height:1.6;color:var(--ybv-ink-2)}
.ybv-cmp-rows{display:grid;border-top:1px solid var(--ybv-line)}
.ybv-cmp-row{display:grid;grid-template-columns:92px repeat(var(--cols,2),minmax(0,1fr));gap:8px;align-items:baseline;padding:7px 0;border-bottom:1px dashed var(--ybv-line)}
.ybv-cmp-row:last-child{border-bottom:0}
.ybv-cmp-dim{font:600 11px/1.5 var(--ybv-mono);letter-spacing:.04em;color:var(--ybv-ink-3)}
.ybv-cmp-val{font-size:13px;line-height:1.5;color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-cmp-narrow{display:none}
.ybv-cmp-card{padding:11px;border:1px solid var(--ybv-line);border-left:2px solid var(--col-accent,var(--ybv-accent))}
.ybv-cmp-pair{display:grid;grid-template-columns:82px minmax(0,1fr);gap:8px;padding:5px 0;border-top:1px dashed var(--ybv-line);font-size:13px;line-height:1.5}
.ybv-cmp-pair b{font:600 10.5px/1.5 var(--ybv-mono);color:var(--ybv-ink-3);letter-spacing:.03em}
.ybv-cmp-pair span{color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-matrix{display:grid;gap:6px}
.ybv-mx-axis-y{font:600 11px/1.4 var(--ybv-mono);letter-spacing:.07em;color:var(--ybv-ink-3);text-align:right}
.ybv-mx-grid{display:grid;grid-template-columns:1fr 1fr;gap:1px;border:1px solid var(--ybv-line);background:var(--ybv-line)}
.ybv-mx-cell{min-height:104px;padding:12px;background:var(--ybv-surface);border-top:2px solid var(--cell-accent,var(--ybv-accent))}
.ybv-mx-cell.is-key{background:color-mix(in srgb,var(--cell-accent,var(--ybv-accent)) 8%,var(--ybv-surface))}
.ybv-mx-label{font:600 10.5px/1.4 var(--ybv-mono);letter-spacing:.06em;color:var(--cell-accent,var(--ybv-ink-3))}
.ybv-mx-title{margin-top:4px;font-size:14.5px;line-height:1.4;font-weight:600}
.ybv-mx-text{margin-top:3px;font-size:13px;line-height:1.55;color:var(--ybv-ink-2)}
.ybv-mx-axis-x{font:600 11px/1.4 var(--ybv-mono);letter-spacing:.07em;color:var(--ybv-ink-3);text-align:right}
.ybv-bars{display:grid;gap:2px}
.ybv-bar-row{display:grid;grid-template-columns:76px minmax(0,1fr) 58px;gap:10px;align-items:center;padding:6px 0}
.ybv-bar-row.is-key .ybv-bar-label{color:var(--ybv-accent);font-weight:600}
.ybv-bar-label{font-size:13.5px;line-height:1.4;color:var(--ybv-ink-2);overflow-wrap:anywhere}
.ybv-bar-track{height:10px;background:color-mix(in srgb,var(--ybv-line) 72%,transparent);overflow:hidden}
.ybv-bar-fill{height:100%;background:linear-gradient(90deg,var(--ybv-accent),color-mix(in srgb,var(--ybv-accent) 55%,var(--ybv-gold)))}
.ybv-bar-value{text-align:right;font:600 11px/1.4 var(--ybv-mono);color:var(--ybv-ink)}
.ybv-bar-note{margin:-2px 0 7px 86px;font-size:12px;line-height:1.5;color:var(--ybv-ink-3)}
.ybv-metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(138px,1fr));gap:1px;border:1px solid var(--ybv-line);background:var(--ybv-line)}
.ybv-metric{min-height:104px;padding:14px 12px;background:var(--ybv-surface)}
.ybv-metric-value{font:600 31px/1.1 var(--ybv-mono);letter-spacing:-.04em;color:var(--ybv-ink);overflow-wrap:anywhere}
.ybv-metric:first-child .ybv-metric-value,.ybv-metric.is-key .ybv-metric-value{color:var(--ybv-accent)}
.ybv-metric-label{margin-top:8px;font:600 11px/1.4 var(--ybv-mono);letter-spacing:.08em;color:var(--ybv-ink-3);text-transform:uppercase}
.ybv-metric-text{margin-top:3px;font-size:13px;line-height:1.55;color:var(--ybv-ink-2)}
.ybv-quote{padding:2px 0 0 22px;border-left:2px solid var(--ybv-accent)}
.ybv-quote blockquote{margin:0;font-family:var(--ybv-serif);font-size:23px;line-height:1.55;font-weight:500;letter-spacing:-.01em;color:var(--ybv-ink)}
.ybv-quote-attr{margin-top:10px;font:600 11px/1.5 var(--ybv-mono);letter-spacing:.06em;color:var(--ybv-ink-3)}
.ybv-quote-text{margin:9px 0 0;font-size:13.5px;line-height:1.65;color:var(--ybv-ink-2)}
@container (max-width:430px){
  .ybv{padding:15px 14px 14px}
  .ybv-title{font-size:19px}
  .ybv-tl-item{grid-template-columns:52px minmax(0,1fr);gap:10px}
  .ybv-tl-content{padding-left:16px}
  .ybv-layer{grid-template-columns:78px minmax(0,1fr);gap:9px;padding:9px 10px}
  .ybv-cmp-head,.ybv-cmp-rows{display:none}
  .ybv-cmp-narrow{display:grid;gap:8px}
  .ybv-mx-cell{padding:10px;min-height:auto}
  .ybv-bar-row{grid-template-columns:64px minmax(0,1fr) 52px;gap:8px}
  .ybv-bar-note{margin-left:72px}
  .ybv-metrics{grid-template-columns:repeat(auto-fit,minmax(120px,1fr))}
  .ybv-quote blockquote{font-size:20px}
}
@media print{.ybw{break-inside:avoid}}
"#;
*/

pub fn render_spec(spec: &VisualSpec) -> String {
    render_spec_at(spec, 1)
}

pub fn render_spec_at(spec: &VisualSpec, figure: usize) -> String {
    let tone_class = tone_class(&spec.tone);
    let mut out = String::new();
    out.push_str("<style>");
    out.push_str(VISUAL_CSS);
    out.push_str("</style><div class=\"ybw\"><div class=\"ybv");
    if !tone_class.is_empty() {
        out.push(' ');
        out.push_str(tone_class);
    }
    out.push_str(" is-kind-");
    out.push_str(&spec.kind);
    out.push_str("\">");
    out.push_str(&render_header(spec, figure));
    match spec.kind.as_str() {
        "timeline" => out.push_str(&render_timeline(spec)),
        "process" => out.push_str(&render_process(spec)),
        "layers" => out.push_str(&render_layers(spec)),
        "compare" => out.push_str(&render_compare(spec)),
        "matrix" => out.push_str(&render_matrix(spec)),
        "bars" => out.push_str(&render_bars(spec)),
        "metrics" => out.push_str(&render_metrics(spec)),
        "quote" => out.push_str(&render_quote(spec)),
        _ => {}
    }
    out.push_str(&render_footer(spec));
    out.push_str("</div></div>");
    out
}

fn render_header(spec: &VisualSpec, figure: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<div class=\"ybv-mast\"><span class=\"ybv-fig\">FIG. {figure:02}</span><span class=\"ybv-kicker\">{}</span><span class=\"ybv-mast-rule\"></span></div>",
        esc(&spec.eyebrow)
    ));
    let has_sub = !spec.subtitle.is_empty() && spec.kind != "quote";
    out.push_str(if has_sub {
        "<div class=\"ybv-head\">"
    } else {
        "<div class=\"ybv-head is-short\">"
    });
    if !spec.title.is_empty() {
        out.push_str(&format!(
            "<h3 class=\"ybv-title\">{}</h3>",
            esc(&spec.title)
        ));
    }
    if has_sub {
        out.push_str(&format!("<p class=\"ybv-sub\">{}</p>", esc(&spec.subtitle)));
    }
    out.push_str("</div>");
    out
}

fn render_footer(spec: &VisualSpec) -> String {
    if spec.note.is_empty() {
        String::new()
    } else {
        format!("<div class=\"ybv-foot\">{}</div>", esc(&spec.note))
    }
}

fn render_timeline(spec: &VisualSpec) -> String {
    let mut out = String::from("<div class=\"ybv-body ybv-timeline\">");
    for (index, item) in spec.items.iter().enumerate() {
        let label = if item.label.is_empty() {
            format!("{:02}", index + 1)
        } else {
            item.label.clone()
        };
        let key = if item.emphasis { " is-key" } else { "" };
        out.push_str(&format!(
            "<div class=\"ybv-tl-item{key}\" style=\"--ybv-item-accent:{}\"><div class=\"ybv-tl-date\">{}</div><div class=\"ybv-tl-content\"><span class=\"ybv-tl-dot\"></span>",
            tone_var(&item.tone),
            esc(&label)
        ));
        if !item.title.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-tl-title\">{}</div>",
                esc(&item.title)
            ));
        }
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-tl-text\">{}</div>",
                esc(&item.body)
            ));
        }
        if !item.meta.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-tl-meta\">{}</div>",
                esc(&item.meta)
            ));
        }
        out.push_str("</div></div>");
    }
    out.push_str("</div>");
    out
}

fn render_process(spec: &VisualSpec) -> String {
    let mut out = String::from("<div class=\"ybv-body ybv-process\">");
    for (index, item) in spec.items.iter().enumerate() {
        let label = if item.label.is_empty() {
            format!("{:02}", index + 1)
        } else {
            item.label.clone()
        };
        let key = if item.emphasis { " is-key" } else { "" };
        out.push_str(&format!(
            "<div class=\"ybv-step{key}\"><div class=\"ybv-step-num\">{}</div><div>",
            esc(&label)
        ));
        if !item.title.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-step-title\">{}</div>",
                esc(&item.title)
            ));
        }
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-step-text\">{}</div>",
                esc(&item.body)
            ));
        }
        out.push_str("</div></div>");
    }
    out.push_str("</div>");
    out
}

fn render_layers(spec: &VisualSpec) -> String {
    let mut out = String::from("<div class=\"ybv-body ybv-layers\">");
    for (index, item) in spec.items.iter().enumerate() {
        let key = if item.emphasis { " is-key" } else { "" };
        out.push_str(&format!(
            "<div class=\"ybv-layer{key}\" data-layer=\"{}\" style=\"--ybv-item-accent:{}\">",
            layer_number(item, index, spec.items.len()),
            tone_var(&item.tone)
        ));
        if !item.label.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-layer-label\">{}</div>",
                esc(&item.label)
            ));
        }
        out.push_str("<div>");
        if !item.title.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-layer-title\">{}</div>",
                esc(&item.title)
            ));
        }
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-layer-text\">{}</div>",
                esc(&item.body)
            ));
        }
        out.push_str("</div></div>");
    }
    out.push_str("</div>");
    out
}

fn render_compare(spec: &VisualSpec) -> String {
    let cols = spec.columns.len().clamp(2, 3);
    let mut out = format!("<div class=\"ybv-body ybv-compare\" style=\"--cols:{cols}\">");
    out.push_str(
        "<div class=\"ybv-cmp-head\"><div class=\"ybv-cmp-corner\"><span>对照</span></div>",
    );
    for column in spec.columns.iter().take(cols) {
        out.push_str(&render_compare_column(column));
    }
    out.push_str("</div>");
    if !spec.rows.is_empty() {
        out.push_str("<div class=\"ybv-cmp-rows\">");
        for row in &spec.rows {
            out.push_str(&format!(
                "<div class=\"ybv-cmp-row\"><div class=\"ybv-cmp-dim\">{}</div>",
                esc(&row.label)
            ));
            for index in 0..cols {
                let value = row
                    .values
                    .get(index)
                    .map(String::as_str)
                    .unwrap_or_default();
                out.push_str(&format!("<div class=\"ybv-cmp-val\">{}</div>", esc(value)));
            }
            out.push_str("</div>");
        }
        out.push_str("</div>");
    }
    out.push_str("<div class=\"ybv-cmp-narrow\">");
    for (index, column) in spec.columns.iter().take(cols).enumerate() {
        out.push_str(&format!(
            "<div class=\"ybv-cmp-card\" style=\"--col-accent:{}\">",
            tone_var(&column.tone)
        ));
        if !column.label.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-cmp-label\">{}</div>",
                esc(&column.label)
            ));
        }
        if !column.title.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-cmp-title\">{}</div>",
                esc(&column.title)
            ));
        }
        if !column.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-cmp-text\">{}</div>",
                esc(&column.body)
            ));
        }
        for row in &spec.rows {
            let value = row
                .values
                .get(index)
                .map(String::as_str)
                .unwrap_or_default();
            if !row.label.is_empty() || !value.is_empty() {
                out.push_str(&format!(
                    "<div class=\"ybv-cmp-pair\"><b>{}</b><span>{}</span></div>",
                    esc(&row.label),
                    esc(value)
                ));
            }
        }
        out.push_str("</div>");
    }
    out.push_str("</div></div>");
    out
}

fn render_compare_column(column: &VisualColumn) -> String {
    let mut out = format!(
        "<div class=\"ybv-cmp-col\" style=\"--col-accent:{}\">",
        tone_var(&column.tone)
    );
    if !column.label.is_empty() {
        out.push_str(&format!(
            "<div class=\"ybv-cmp-label\">{}</div>",
            esc(&column.label)
        ));
    }
    if !column.title.is_empty() {
        out.push_str(&format!(
            "<div class=\"ybv-cmp-title\">{}</div>",
            esc(&column.title)
        ));
    }
    if !column.body.is_empty() {
        out.push_str(&format!(
            "<div class=\"ybv-cmp-text\">{}</div>",
            esc(&column.body)
        ));
    }
    out.push_str("</div>");
    out
}

fn render_matrix(spec: &VisualSpec) -> String {
    let y_axis = if spec.y_axis.is_empty() {
        "影响"
    } else {
        &spec.y_axis
    };
    let x_axis = if spec.x_axis.is_empty() {
        "投入"
    } else {
        &spec.x_axis
    };
    let mut out = String::from("<div class=\"ybv-body ybv-matrix\">");
    out.push_str(&format!(
        "<div class=\"ybv-mx-axis-y\">↑ {}</div>",
        esc(y_axis)
    ));
    out.push_str("<div class=\"ybv-mx-grid\">");
    for item in spec.items.iter().take(4) {
        let key = if item.emphasis { " is-key" } else { "" };
        out.push_str(&format!(
            "<div class=\"ybv-mx-cell{key}\" style=\"--cell-accent:{}\">",
            tone_var(&item.tone)
        ));
        if !item.label.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-mx-label\">{}</div>",
                esc(&item.label)
            ));
        }
        if !item.title.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-mx-title\">{}</div>",
                esc(&item.title)
            ));
        }
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-mx-text\">{}</div>",
                esc(&item.body)
            ));
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out.push_str(&format!(
        "<div class=\"ybv-mx-axis-x\">{} →</div>",
        esc(x_axis)
    ));
    out.push_str("</div>");
    out
}

fn render_bars(spec: &VisualSpec) -> String {
    let values: Vec<(&VisualItem, BarValue)> = spec
        .items
        .iter()
        .filter_map(|item| bar_value(item, &spec.unit).map(|value| (item, value)))
        .collect();
    let max = values
        .iter()
        .map(|(_, value)| value.value)
        .fold(0.0f64, f64::max)
        .max(1.0);
    let (axis_multiplier, axis_suffix) = values
        .iter()
        .max_by(|left, right| left.1.value.total_cmp(&right.1.value))
        .map(|(_, value)| (value.multiplier, value.suffix.clone()))
        .unwrap_or((1.0, spec.unit.clone()));
    let axis_multiplier = axis_multiplier.max(1e-12);
    let mut out = String::from("<div class=\"ybv-body ybv-bars\">");
    out.push_str(&format!(
        "<div class=\"ybv-bar-scale\" aria-hidden=\"true\"><span></span><div class=\"ybv-bar-scale-track\"><span>0</span><span>{}{}</span><span>{}{}</span></div><span></span></div>",
        format_number(max / 2.0 / axis_multiplier),
        esc(&axis_suffix),
        format_number(max / axis_multiplier),
        esc(&axis_suffix)
    ));
    for (item, value) in &values {
        let width = (value.value / max * 100.0).clamp(4.0, 100.0);
        let mut display = value.display.clone();
        if display.is_empty() {
            display = format_number(value.value);
        }
        if !spec.unit.is_empty() && !display.ends_with(&spec.unit) {
            display.push_str(&spec.unit);
        }
        let key = if item.emphasis { " is-key" } else { "" };
        let label = if item.label.is_empty() {
            &item.title
        } else {
            &item.label
        };
        let tone = if item.tone.is_empty() {
            String::new()
        } else {
            format!(" style=\"--ybv-accent:{}\"", tone_var(&item.tone))
        };
        out.push_str(&format!(
            "<div class=\"ybv-bar-row{key}\"{tone}><div class=\"ybv-bar-label\">{}</div><div class=\"ybv-bar-track\"><div class=\"ybv-bar-fill\" style=\"width:{width:.1}%\"></div></div><div class=\"ybv-bar-value\">{}</div></div>",
            esc(label),
            esc(&display)
        ));
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-bar-note\">{}</div>",
                esc(&item.body)
            ));
        }
    }
    out.push_str("</div>");
    out
}

fn render_metrics(spec: &VisualSpec) -> String {
    let count = spec
        .items
        .iter()
        .filter(|item| !item_value_text(item).is_empty())
        .count();
    let mut out = format!("<div class=\"ybv-body ybv-metrics is-count-{count}\">");
    for item in &spec.items {
        let value = item_value_text(item);
        if value.is_empty() {
            continue;
        }
        let label = item.label.trim();
        let title = item.title.trim();
        let (number, unit) = metric_value_parts(&value, label);
        let caption = if metric_unit_label(label) {
            title
        } else if title.is_empty() {
            label
        } else {
            title
        };
        let key = if item.emphasis { " is-key" } else { "" };
        out.push_str(&format!("<div class=\"ybv-metric{key}\">"));
        out.push_str(&format!(
            "<div class=\"ybv-metric-value\"><span class=\"ybv-metric-number\">{}</span>{}</div>",
            esc(&number),
            if unit.is_empty() {
                String::new()
            } else {
                format!("<span class=\"ybv-metric-unit\">{}</span>", esc(&unit))
            }
        ));
        if !caption.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-metric-label\">{}</div>",
                esc(caption)
            ));
        }
        if !item.body.is_empty() {
            out.push_str(&format!(
                "<div class=\"ybv-metric-text\">{}</div>",
                esc(&item.body)
            ));
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

/// Metrics split the visual weight between the number and its unit. When the
/// model puts a bare unit in `label` (for example `%`), keep it on the same
/// baseline as the number instead of rendering it as a lonely caption.
fn metric_value_parts(value: &str, label: &str) -> (String, String) {
    let value = value.trim();
    if metric_unit_label(label) {
        let unit = label.trim();
        let compact_value: String = value.chars().filter(|ch| !ch.is_whitespace()).collect();
        let compact_unit: String = unit.chars().filter(|ch| !ch.is_whitespace()).collect();
        if !compact_value.ends_with(&compact_unit) {
            return (value.to_string(), unit.to_string());
        }
    }
    split_embedded_metric_unit(value).unwrap_or_else(|| (value.to_string(), String::new()))
}

/// `327亿欧元` and `33%` read better when the unit is set a size down from the
/// number. Split only a clear leading number plus a known short unit; currency
/// symbols stay with the number (`¥0.08` must not become `¥0` + `08`).
fn split_embedded_metric_unit(value: &str) -> Option<(String, String)> {
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0usize;
    if matches!(chars.first(), Some('+' | '-')) {
        index += 1;
    }
    while matches!(chars.get(index), Some('¥' | '￥' | '$' | '€' | '£')) {
        index += 1;
    }
    let mut seen_digit = false;
    while let Some(ch) = chars.get(index) {
        if ch.is_ascii_digit() {
            seen_digit = true;
            index += 1;
        } else if matches!(ch, ',' | '.' | '\'' | ' ') {
            index += 1;
        } else {
            break;
        }
    }
    if !seen_digit || index >= chars.len() {
        return None;
    }
    let number: String = chars[..index].iter().collect();
    let unit: String = chars[index..].iter().collect();
    let unit = unit.trim();
    if unit.is_empty() || !metric_unit_label(unit) {
        return None;
    }
    Some((number.trim().to_string(), unit.to_string()))
}

fn metric_unit_label(label: &str) -> bool {
    let compact: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    if compact.is_empty() || compact.chars().count() > 8 {
        return false;
    }
    let lower = compact.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "%" | "％"
            | "‰"
            | "元"
            | "美元"
            | "欧元"
            | "亿元"
            | "亿美元"
            | "亿欧元"
            | "亿部"
            | "万辆"
            | "万人"
            | "万亿元"
            | "万元"
            | "万亿"
            | "亿"
            | "万"
            | "千"
            | "百"
            | "秒"
            | "分钟"
            | "小时"
            | "天"
            | "年"
            | "月"
            | "周"
            | "倍"
            | "次"
            | "篇"
            | "页"
            | "字"
            | "个"
            | "家"
            | "人"
            | "辆"
            | "台"
            | "张"
            | "件"
            | "套"
            | "条"
            | "项"
            | "度"
            | "℃"
            | "k"
            | "m"
            | "gb"
            | "mb"
            | "kb"
            | "tb"
            | "ms"
            | "px"
            | "pt"
            | "s"
            | "h"
            | "元/人"
            | "元/月"
            | "元/年"
            | "秒/篇"
            | "图/篇"
            | "篇/天"
            | "个百分点"
    )
}

fn render_quote(spec: &VisualSpec) -> String {
    let mut out = String::from("<div class=\"ybv-body ybv-quote\">");
    out.push_str(&format!("<blockquote>{}</blockquote>", esc(&spec.quote)));
    if !spec.attribution.is_empty() {
        out.push_str(&format!(
            "<div class=\"ybv-quote-attr\">— {}</div>",
            esc(&spec.attribution)
        ));
    }
    if !spec.subtitle.is_empty() {
        out.push_str(&format!(
            "<p class=\"ybv-quote-text\">{}</p>",
            esc(&spec.subtitle)
        ));
    }
    out.push_str("</div>");
    out
}

fn tone_class(tone: &str) -> &'static str {
    match tone {
        "gold" => "is-gold",
        "green" => "is-green",
        "red" => "is-red",
        "ink" => "is-ink",
        _ => "",
    }
}

fn layer_number(item: &VisualItem, index: usize, total: usize) -> String {
    let digits: String = item
        .label
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect();
    let number = digits
        .parse::<usize>()
        .ok()
        .filter(|number| *number > 0)
        .unwrap_or_else(|| total.saturating_sub(index));
    format!("{number:02}")
}

fn tone_var(tone: &str) -> &'static str {
    match tone {
        "gold" => "var(--ybv-gold)",
        "green" => "var(--ybv-green)",
        "red" => "var(--ybv-red)",
        "ink" => "var(--ybv-ink-2)",
        _ => "var(--ybv-blue)",
    }
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str, title: &str, body: &str) -> VisualItem {
        VisualItem {
            label: label.into(),
            title: title.into(),
            body: body.into(),
            ..VisualItem::default()
        }
    }

    fn spec(kind: &str) -> VisualSpec {
        VisualSpec {
            kind: kind.into(),
            eyebrow: "测试 · TEST".into(),
            title: "一张测试图".into(),
            ..VisualSpec::default()
        }
    }

    #[test]
    fn escapes_model_text() {
        let mut value = spec("quote");
        value.quote = "<script>alert(1)</script>".into();
        let html = render_spec(&value);
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn renders_every_supported_kind() {
        let mut timeline = spec("timeline");
        timeline.items = vec![item("1901", "A", "a"), item("1905", "B", "b")];
        assert!(render_spec(&timeline).contains("ybv-timeline"));

        let mut compare = spec("compare");
        compare.columns = vec![
            VisualColumn {
                label: "A".into(),
                title: "甲".into(),
                body: "a".into(),
                tone: "blue".into(),
            },
            VisualColumn {
                label: "B".into(),
                title: "乙".into(),
                body: "b".into(),
                tone: "gold".into(),
            },
        ];
        compare.rows = vec![super::super::visual::VisualRow {
            label: "成本".into(),
            values: vec!["低".into(), "高".into()],
        }];
        assert!(render_spec(&compare).contains("ybv-cmp-card"));

        let mut layers = spec("layers");
        layers.items = vec![item("L1", "底", "a"), item("L2", "顶", "b")];
        assert!(render_spec(&layers).contains("ybv-layer"));

        let mut matrix = spec("matrix");
        matrix.items = vec![
            item("A", "甲", "a"),
            item("B", "乙", "b"),
            item("C", "丙", "c"),
            item("D", "丁", "d"),
        ];
        assert!(render_spec(&matrix).contains("ybv-mx-cell"));

        let mut bars = spec("bars");
        bars.items = vec![
            VisualItem {
                label: "A".into(),
                value: serde_json::json!(42),
                display: "42%".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "B".into(),
                value: serde_json::json!(20),
                display: "20%".into(),
                ..VisualItem::default()
            },
        ];
        let bar_html = render_spec(&bars);
        assert!(bar_html.contains("width:100.0%"));
        assert!(bar_html.contains("ybv-bar-fill"));

        let mut metrics = spec("metrics");
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("¥0.08"),
                label: "成本".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("11"),
                label: "回合".into(),
                ..VisualItem::default()
            },
        ];
        assert!(render_spec(&metrics).contains("ybv-metric"));

        let mut quote = spec("quote");
        quote.quote = "一句话。".into();
        assert!(render_spec(&quote).contains("ybv-quote"));
    }

    #[test]
    fn metrics_keep_units_with_values_and_use_titles_as_captions() {
        let mut metrics = spec("metrics");
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("327"),
                label: "亿欧元".into(),
                title: "2025年全球净销售额".into(),
                body: "整体收入盘子。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("33"),
                label: "%".into(),
                title: "东大客户占净销售额".into(),
                body: "2025年占比。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("11"),
                label: "回合".into(),
                ..VisualItem::default()
            },
        ];
        let html = render_spec(&metrics);
        assert!(html.contains(
            "ybv-metric-value\"><span class=\"ybv-metric-number\">327</span><span class=\"ybv-metric-unit\">亿欧元</span>"
        ));
        assert!(html.contains(
            "ybv-metric-value\"><span class=\"ybv-metric-number\">33</span><span class=\"ybv-metric-unit\">%</span>"
        ));
        assert!(html.contains("ybv-metric-label\">2025年全球净销售额"));
        assert!(html.contains("ybv-metric-label\">东大客户占净销售额"));
        assert!(html.contains("ybv-metric-label\">回合"));
        assert!(!html.contains("ybv-metric-label\">亿欧元"));
        assert!(!html.contains("ybv-metric-label\">%"));
    }

    #[test]
    fn metric_units_do_not_duplicate_inside_display_values() {
        let mut metrics = spec("metrics");
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("33%"),
                label: "%".into(),
                title: "东大客户占净销售额".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("42"),
                label: "秒/篇".into(),
                title: "端到端耗时".into(),
                ..VisualItem::default()
            },
        ];
        let html = render_spec(&metrics);
        assert!(
            html.contains("ybv-metric-number\">33</span><span class=\"ybv-metric-unit\">%</span>")
        );
        assert!(
            html.contains(
                "ybv-metric-number\">42</span><span class=\"ybv-metric-unit\">秒/篇</span>"
            )
        );
        assert_eq!(html.matches("ybv-metric-unit\">%</span>").count(), 1);
    }

    #[test]
    fn metric_values_split_a_small_unit_from_a_large_number() {
        let mut metrics = spec("metrics");
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("327亿欧元"),
                label: "净销售额".into(),
                title: "2025年全球净销售额".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("50.6k"),
                label: "PROMPT TOKENS".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("¥0.08"),
                label: "单次成本".into(),
                ..VisualItem::default()
            },
        ];
        let html = render_spec(&metrics);
        assert!(html.contains(
            "ybv-metric-number\">327</span><span class=\"ybv-metric-unit\">亿欧元</span>"
        ));
        assert!(
            html.contains(
                "ybv-metric-number\">50.6</span><span class=\"ybv-metric-unit\">k</span>"
            )
        );
        assert!(html.contains("ybv-metric-number\">¥0.08</span></div>"));
    }

    #[test]
    fn renders_semantic_layer_numbers_scales_and_two_metric_layout() {
        let mut layers = spec("layers");
        layers.items = vec![
            item("L3", "应用", "a"),
            item("L2", "平台", "b"),
            item("L1", "基础设施", "c"),
        ];
        let html = render_spec(&layers);
        assert!(html.contains("data-layer=\"03\""));
        assert!(html.contains("data-layer=\"02\""));
        assert!(html.contains("data-layer=\"01\""));

        let mut bars = spec("bars");
        bars.items = vec![
            VisualItem {
                label: "主线".into(),
                value: serde_json::json!(100),
                display: "100%".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "支线".into(),
                value: serde_json::json!(24),
                display: "24%".into(),
                ..VisualItem::default()
            },
        ];
        let html = render_spec(&bars);
        assert!(html.contains("ybv-bar-scale"));
        assert!(html.contains("<span>50%</span>"));
        assert!(html.contains("<span>100%</span>"));

        let mut metrics = spec("metrics");
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("¥0.08"),
                label: "成本".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("11"),
                label: "回合".into(),
                ..VisualItem::default()
            },
        ];
        assert!(render_spec(&metrics).contains("is-count-2"));
    }

    #[test]
    fn bar_axis_uses_display_units_instead_of_raw_values() {
        let mut bars = spec("bars");
        bars.items = vec![
            VisualItem {
                label: "2019 年出货量".into(),
                display: "2.4 亿部".into(),
                value: serde_json::Value::from(24000.0),
                ..VisualItem::default()
            },
            VisualItem {
                label: "2021 年出货量".into(),
                display: "3500 万部".into(),
                value: serde_json::Value::from(3500.0),
                ..VisualItem::default()
            },
        ];
        let html = render_spec(&bars);
        assert!(html.contains("1.2亿部"));
        assert!(html.contains("2.4亿部"));
        assert!(!html.contains("12000亿部"));
    }

    #[test]
    fn writes_gallery_when_requested() {
        let Ok(dir) = std::env::var("YEBIAN_VISUAL_GALLERY") else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();
        let specs = gallery_specs();
        for (name, width, mode) in [
            ("light-1120.html", 1120, "light"),
            ("light-575.html", 575, "light"),
            ("light-350.html", 350, "light"),
            ("dark-1120.html", 1120, "dark"),
            ("dark-575.html", 575, "dark"),
        ] {
            let html = gallery_page(&specs, width, mode);
            std::fs::write(std::path::Path::new(&dir).join(name), html).unwrap();
        }
    }

    #[tokio::test]
    #[ignore = "requires Microsoft Edge"]
    async fn rendered_gallery_passes_real_browser_qa() {
        let blocks: Vec<String> = gallery_specs().iter().map(render_spec).collect();
        let token = tokio_util::sync::CancellationToken::new();
        let checks = super::super::visual_qa::measure(&blocks, &token)
            .await
            .expect("edge QA");
        assert_eq!(checks.len(), blocks.len() * 6);
        for check in checks {
            assert!(
                check.pass(),
                "{} failed: {}",
                check.label(),
                check.errors.join("；")
            );
        }
        if let Ok(dir) = std::env::var("YEBIAN_VISUAL_GALLERY_SHOTS") {
            std::fs::create_dir_all(&dir).unwrap();
            let indices: Vec<usize> = (0..blocks.len()).collect();
            let shots = super::super::visual_qa::capture(&blocks, &indices, &token)
                .await
                .expect("gallery screenshots");
            for shot in shots {
                let name = format!(
                    "gallery-{}-{}-{}.png",
                    shot.index + 1,
                    shot.width,
                    shot.mode
                );
                std::fs::write(std::path::Path::new(&dir).join(name), shot.png).unwrap();
            }
        }
    }

    fn gallery_specs() -> Vec<VisualSpec> {
        let mut timeline = spec("timeline");
        timeline.tone = "blue".into();
        timeline.title = "科举不是被一场争论废掉的，而是被三个压力同时压垮".into();
        timeline.subtitle = "从制度合法性到人才供给，再到财政能力，三条线在 1905 年交汇。".into();
        timeline.items = vec![
            VisualItem {
                label: "1901".into(),
                title: "新政重启".into(),
                body: "清廷把改革重新摆上桌面，但科举仍是选官主轴。".into(),
                meta: "制度惯性".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "1903".into(),
                title: "学堂与科举并行".into(),
                body: "新式学堂需要出路，旧功名又占着名额。".into(),
                tone: "gold".into(),
                emphasis: true,
                ..VisualItem::default()
            },
            VisualItem {
                label: "1905".into(),
                title: "科举停废".into(),
                body: "不是单因素获胜，而是人才、财政与政治合法性同时要求换轨。".into(),
                ..VisualItem::default()
            },
        ];
        timeline.note = "读法：三个节点不是单因果链，而是压力叠加后的制度切换。".into();

        let mut compare = spec("compare");
        compare.tone = "ink".into();
        compare.title = "两种 Agent 路线，差别不在模型，而在谁来承担状态".into();
        compare.columns = vec![
            VisualColumn {
                label: "路线 A".into(),
                title: "单次成稿".into(),
                body: "一次请求写完，快，但输出只能整体重来。".into(),
                tone: "blue".into(),
            },
            VisualColumn {
                label: "路线 B".into(),
                title: "有状态循环".into(),
                body: "读写工作区、分步校验，慢，但能局部修复。".into(),
                tone: "gold".into(),
            },
        ];
        compare.rows = vec![
            super::super::visual::VisualRow {
                label: "成本".into(),
                values: vec!["低".into(), "中".into()],
            },
            super::super::visual::VisualRow {
                label: "可恢复性".into(),
                values: vec!["差".into(), "好".into()],
            },
            super::super::visual::VisualRow {
                label: "适合".into(),
                values: vec!["短稿、草稿".into(), "长稿、事实密集".into()],
            },
        ];

        let mut process = spec("process");
        process.tone = "green".into();
        process.title = "从素材到图，真正决定质量的是中间那一步".into();
        process.items = vec![
            item("01", "读成稿", "先确认正文里哪些关系、顺序、对比值得画。"),
            item(
                "02",
                "写规格",
                "不是直接写 HTML，而是先确定图型、节点和强调项。",
            ),
            item(
                "03",
                "渲染",
                "固定设计系统生成版面，字号、间距和窄栏由代码保证。",
            ),
            VisualItem {
                label: "04".into(),
                title: "验收".into(),
                body: "真实浏览器量宽度、裁切和字号，不合格就退回重写。".into(),
                emphasis: true,
                ..VisualItem::default()
            },
        ];

        let mut layers = spec("layers");
        layers.tone = "ink".into();
        layers.title = "视觉质量不是一个提示词，而是一套从内容到版面的栈".into();
        layers.items = vec![
            VisualItem {
                label: "L4 验收".into(),
                title: "真实渲染".into(),
                body: "用浏览器量溢出、裁切、字号和高度，失败就修。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "L3 渲染".into(),
                title: "确定性设计系统".into(),
                body: "每种图型有固定骨架，模型只填内容。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "L2 规格".into(),
                title: "结构化视觉 DSL".into(),
                body: "节点、方向、数值、层级先被建模。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "L1 判断".into(),
                title: "内容是否值得画".into(),
                body: "只画关系、顺序、对比、层级和量化。".into(),
                ..VisualItem::default()
            },
        ];

        let mut matrix = spec("matrix");
        matrix.title = "先做哪张图，不取决于图型，而取决于信息密度和阅读收益".into();
        matrix.x_axis = "实现成本".into();
        matrix.y_axis = "阅读收益".into();
        matrix.items = vec![
            item(
                "高收益 / 低成本",
                "时间线与流程",
                "结构清楚，模型只需填节点。",
            ),
            item(
                "高收益 / 高成本",
                "多方案对照",
                "需要先统一维度，否则各说各话。",
            ),
            item(
                "低收益 / 低成本",
                "指标条",
                "适合开场速览，数字必须有依据。",
            ),
            item(
                "低收益 / 高成本",
                "自由 HTML",
                "每次重新发明版式，稳定性最差。",
            ),
        ];

        let mut bars = spec("bars");
        bars.tone = "gold".into();
        bars.title = "同一篇笔记里，真正值得放大的数字其实很少".into();
        bars.items = vec![
            VisualItem {
                label: "事实与出处".into(),
                value: serde_json::json!(100),
                display: "100%".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "结构判断".into(),
                value: serde_json::json!(78),
                display: "78%".into(),
                ..VisualItem::default()
            },
            VisualItem {
                label: "视觉装饰".into(),
                value: serde_json::json!(24),
                display: "24%".into(),
                ..VisualItem::default()
            },
        ];
        bars.note = "这是一个示意条，不是实测数据。".into();

        let mut metrics = spec("metrics");
        metrics.title = "一次成稿的费用，已经接近一次普通搜索".into();
        metrics.items = vec![
            VisualItem {
                value: serde_json::json!("¥0.08"),
                label: "单次成本".into(),
                body: "4,000 字中文稿，含视觉排版与出处。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("11"),
                label: "回合".into(),
                body: "读素材、写稿、修结构。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("3"),
                label: "视觉块".into(),
                body: "上限，不是配额。".into(),
                emphasis: true,
                ..VisualItem::default()
            },
        ];

        let mut metrics2 = spec("metrics");
        metrics2.title = "两项足够说清时，不要为了排满再凑第三张卡".into();
        metrics2.items = vec![
            VisualItem {
                value: serde_json::json!("314s"),
                label: "端到端".into(),
                body: "从素材到成稿的完整耗时。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("¥0.077"),
                label: "视觉节点".into(),
                body: "三张图的导演与评审成本。".into(),
                emphasis: true,
                ..VisualItem::default()
            },
        ];

        let mut metrics4 = spec("metrics");
        metrics4.title = "四个数字，分别回答成本、速度、密度和边界".into();
        metrics4.items = vec![
            VisualItem {
                value: serde_json::json!("¥0.077"),
                label: "视觉成本".into(),
                body: "三张图的导演与评审。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("314"),
                label: "秒 / 篇".into(),
                body: "含写作、渲染和两轮验收。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("50.6k"),
                label: "PROMPT TOKENS".into(),
                body: "视觉节点的输入。".into(),
                ..VisualItem::default()
            },
            VisualItem {
                value: serde_json::json!("3"),
                label: "图 / 篇".into(),
                body: "上限，不是配额。".into(),
                emphasis: true,
                ..VisualItem::default()
            },
        ];

        let mut quote = spec("quote");
        quote.tone = "red".into();
        quote.title = "一句能立住的判断，比四个装饰卡片更有信息量".into();
        quote.quote = "真正的问题不是模型不会画，而是它画完以后，没有人真的看一眼。".into();
        quote.attribution = "视觉排版复盘".into();
        quote.subtitle =
            "所以这次改的重点不是再写一段更长的提示词，而是把生成、渲染和验收连成闭环。".into();

        let mut roster = spec("compare");
        roster.tone = "ink".into();
        roster.title = "北朝在文臣和武将两项都更厚，南朝只有刘裕这一席不落下风".into();
        roster.columns = vec![
            VisualColumn {
                label: "南朝".into(),
                title: "十人阵容".into(),
                body: "君主1 · 文臣3 · 武将6".into(),
                tone: "blue".into(),
            },
            VisualColumn {
                label: "北朝".into(),
                title: "十人阵容".into(),
                body: "君主1 · 文臣3 · 武将6".into(),
                tone: "gold".into(),
            },
        ];
        roster.rows = vec![
            super::super::visual::VisualRow {
                label: "君主".into(),
                values: vec!["刘裕".into(), "宇文泰".into()],
            },
            super::super::visual::VisualRow {
                label: "文臣".into(),
                values: vec!["刘穆之、陈蒨、刘义隆".into(), "崔浩、苏绰、高允".into()],
            },
            super::super::visual::VisualRow {
                label: "武将".into(),
                values: vec![
                    "檀道济、韦睿、陈庆之、王镇恶、萧摩诃、王僧辩".into(),
                    "段韶、斛律光、高长恭、韦孝宽、尉迟迥、独孤信".into(),
                ],
            },
        ];
        roster.note = "读法：两列都是十人；南朝文臣里的陈蒨、刘义隆由皇帝补入。".into();

        vec![
            timeline, compare, roster, process, layers, matrix, bars, metrics, metrics2, metrics4,
            quote,
        ]
    }

    fn gallery_page(specs: &[VisualSpec], width: u32, mode: &str) -> String {
        let mut blocks = String::new();
        for (index, spec) in specs.iter().enumerate() {
            blocks.push_str(&render_spec_at(spec, index + 1));
            blocks.push('\n');
        }
        format!(
            r##"<!doctype html><html data-mode="{mode}"><head><meta charset="utf-8"><style>
:root[data-mode="light"]{{--paper:#f6f8fa;--surface:#fff;--ink:#1f2328;--ink-2:#57606a;--ink-3:#5f6b76;--line:#d8dee4;--line-2:#afb8c1;--blue:#0969da;--gold:#9a6700;--green:#1a7f37;--red:#cf222e;--sans:"Microsoft YaHei","PingFang SC",system-ui,sans-serif;--serif:"Songti SC","SimSun",serif;--mono:"Cascadia Code",Consolas,monospace}}
:root[data-mode="dark"]{{--paper:#0d1117;--surface:#161b22;--ink:#e6edf3;--ink-2:#b1bac4;--ink-3:#8b949e;--line:#30363d;--line-2:#484f58;--blue:#4493f8;--gold:#d29922;--green:#3fb950;--red:#f85149;--sans:"Microsoft YaHei","PingFang SC",system-ui,sans-serif;--serif:"Songti SC","SimSun",serif;--mono:"Cascadia Code",Consolas,monospace}}
*{{box-sizing:border-box}}html,body{{margin:0;padding:0}}body{{width:{width}px;background:var(--paper);color:var(--ink);font-family:var(--sans);font-size:15px;line-height:1.65;padding:18px 0 36px}}
.stage{{margin:0 0 28px}}.stage:last-child{{margin-bottom:0}}
</style></head><body>{blocks}</body></html>"##
        )
    }
}
