//! Conservative terminology canonicalization for operation notes.
//!
//! ASR has no product dictionary. We keep a small shared glossary and apply
//! aliases only when they are unambiguous or when the surrounding text carries
//! a context word. Ambiguous hits are reported for review, never silently
//! rewritten (for example `Cloud` may or may not mean `Claude`).

use serde::{Deserialize, Serialize};

use super::store::ProductionStore;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryTerm {
    pub canonical: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub context: Vec<String>,
    /// Ambiguous aliases require a context hit; otherwise they are left as-is
    /// and listed in `reviews`.
    #[serde(default)]
    pub ambiguous: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Glossary {
    #[serde(default)]
    pub terms: Vec<GlossaryTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TermChange {
    pub from: String,
    pub to: String,
    pub count: usize,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TermReview {
    pub alias: String,
    pub canonical: String,
    pub reason: String,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TermReport {
    #[serde(skip)]
    pub text: String,
    pub changes: Vec<TermChange>,
    pub reviews: Vec<TermReview>,
}

fn builtin_terms() -> Vec<GlossaryTerm> {
    vec![
        GlossaryTerm {
            canonical: "Claude Code".into(),
            aliases: vec!["cloud code".into(), "claude code".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "CC Switch".into(),
            aliases: vec!["c c switch".into(), "cc switch".into(), "ccswitch".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "API".into(),
            aliases: vec!["EPL".into()],
            context: vec!["智谱".into(), "官方".into(), "密钥".into(), "官网".into()],
            ambiguous: true,
        },
        GlossaryTerm {
            canonical: "02 专项".into(),
            aliases: vec!["零二专项".into(), "〇二专项".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "中巨芯".into(),
            aliases: vec!["中聚兴".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "含氟电子特气".into(),
            aliases: vec!["韩服电子特气".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "隗嚣".into(),
            aliases: vec!["韦敖".into(), "魏敖".into(), "韦嚣".into(), "魏嚣".into()],
            context: vec!["陇右".into(), "建武".into(), "西城".into(), "刘秀".into()],
            ambiguous: true,
        },
        GlossaryTerm {
            canonical: "VLOC".into(),
            aliases: vec!["VLOCC".into()],
            context: vec!["散货".into(), "矿砂".into(), "巨无霸".into(), "油轮".into()],
            ambiguous: true,
        },
        GlossaryTerm {
            canonical: "Claude".into(),
            aliases: vec!["Cloud".into()],
            context: vec![
                "Code".into(),
                "Pro".into(),
                "订阅".into(),
                "账户".into(),
                "API".into(),
                "网页".into(),
                "Claude".into(),
            ],
            ambiguous: true,
        },
        GlossaryTerm {
            canonical: "Codex".into(),
            aliases: vec!["Code X".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "Ubuntu".into(),
            aliases: vec!["乌班图".into()],
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "Chromium".into(),
            aliases: Vec::new(),
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "VPS".into(),
            aliases: Vec::new(),
            context: Vec::new(),
            ambiguous: false,
        },
        GlossaryTerm {
            canonical: "SafeCode".into(),
            aliases: Vec::new(),
            context: Vec::new(),
            ambiguous: false,
        },
    ]
}

fn parse_extra_terms(extra: &[String]) -> Vec<GlossaryTerm> {
    let mut out = Vec::new();
    for item in extra {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let (canonical, alias) = item
            .split_once('|')
            .map(|(canonical, alias)| (canonical.trim(), alias.trim()))
            .unwrap_or((item, ""));
        if canonical.is_empty() {
            continue;
        }
        out.push(GlossaryTerm {
            canonical: canonical.to_string(),
            aliases: if alias.is_empty() {
                Vec::new()
            } else {
                vec![alias.to_string()]
            },
            context: Vec::new(),
            ambiguous: false,
        });
    }
    out
}

/// Load the shared glossary plus this job's supplemental terms. A malformed
/// shared JSON must not block a job; it is ignored and built-ins remain.
fn is_legacy_default(terms: &[GlossaryTerm]) -> bool {
    const LEGACY: [&str; 6] = ["Claude", "Codex", "Ubuntu", "Chromium", "VPS", "SafeCode"];
    terms.len() == LEGACY.len()
        && LEGACY
            .iter()
            .all(|name| terms.iter().any(|term| term.canonical == *name))
}
pub fn load_glossary(store: &ProductionStore, extra_terms: &[String]) -> Glossary {
    // Once the user has saved a glossary, it is authoritative: deleting a
    // built-in row in settings must actually remove it. Only a missing or
    // malformed setting falls back to the built-ins.
    let saved = store
        .get_setting("production.glossary")
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Glossary>(&raw).ok());
    let mut terms = match saved {
        Some(glossary) if is_legacy_default(&glossary.terms) => {
            let mut terms = glossary.terms;
            for term in builtin_terms() {
                if !terms
                    .iter()
                    .any(|item| item.canonical.eq_ignore_ascii_case(&term.canonical))
                {
                    terms.push(term);
                }
            }
            terms
        }
        Some(glossary) => glossary.terms,
        None => builtin_terms(),
    };
    terms.retain(|item| !item.canonical.trim().is_empty());
    // Supplemental terms win over built-ins with the same canonical.
    for item in parse_extra_terms(extra_terms) {
        if let Some(existing) = terms
            .iter_mut()
            .find(|term| term.canonical.eq_ignore_ascii_case(&item.canonical))
        {
            *existing = item;
        } else {
            terms.push(item);
        }
    }
    Glossary { terms }
}

fn is_ascii_word(value: char) -> bool {
    value.is_ascii_alphanumeric() || value == '_'
}

fn boundary_ok(text: &str, start: usize, end: usize, alias: &str) -> bool {
    if !alias.is_ascii() {
        return true;
    }
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(is_ascii_word) && !after.is_some_and(is_ascii_word)
}

fn suffix_window(text: &str, end: usize) -> String {
    // Stop at the next clause boundary. A nearby `Code` in another clause
    // must not make `Cloud C O I` look like `Claude Code`.
    let mut to = text.len();
    for (offset, ch) in text[end..].char_indices() {
        if matches!(ch, '。' | '！' | '？' | '；' | '，' | ',' | ';' | '\n') {
            to = end + offset;
            break;
        }
        if offset >= 60 {
            to = end + offset;
            break;
        }
    }
    text[end..to].to_string()
}

fn prefix_window(text: &str, start: usize) -> String {
    let before = &text[..start];
    let mut from = before.len();
    let mut count = 0usize;
    for (offset, ch) in before.char_indices().rev() {
        if count >= 30
            || matches!(
                ch,
                '。' | '！' | '？' | '；' | '，' | ',' | ';' | '、' | '和' | '与' | '及' | '\n'
            )
        {
            break;
        }
        from = offset;
        count += 1;
    }
    before[from..].to_string()
}

fn has_context(context: &str, words: &[String]) -> bool {
    let lower = context.to_lowercase();
    words
        .iter()
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .any(|word| lower.contains(&word))
}

fn normalize_term(text: &str, term: &GlossaryTerm) -> (String, Vec<TermChange>, Vec<TermReview>) {
    let canonical = term.canonical.trim();
    if canonical.is_empty() {
        return (text.to_string(), Vec::new(), Vec::new());
    }
    let mut current = text.to_string();
    let mut changes = Vec::new();
    let mut reviews = Vec::new();
    for alias in term
        .aliases
        .iter()
        .map(|item| item.trim())
        .filter(|item| !item.is_empty())
    {
        let mut output = String::with_capacity(current.len());
        let mut cursor = 0usize;
        let lower = current.to_lowercase();
        let alias_lower = alias.to_lowercase();
        let mut count = 0usize;
        let mut reviewed = false;
        let mut first_context = String::new();
        for (start, _) in lower.match_indices(&alias_lower) {
            let end = start + alias.len();
            if !boundary_ok(&current, start, end, alias) {
                continue;
            }
            let context = format!(
                "{}{}",
                prefix_window(&current, start),
                suffix_window(&current, end)
            );
            let allowed = !term.ambiguous || has_context(&context, &term.context);
            if !allowed {
                if !reviewed {
                    reviews.push(TermReview {
                        alias: alias.to_string(),
                        canonical: canonical.to_string(),
                        reason: "歧义别名未命中上下文词".into(),
                        context,
                    });
                    reviewed = true;
                }
                continue;
            }
            if count == 0 {
                first_context = context.clone();
            }
            output.push_str(&current[cursor..start]);
            output.push_str(canonical);
            cursor = end;
            count += 1;
        }
        if count > 0 {
            output.push_str(&current[cursor..]);
            changes.push(TermChange {
                from: alias.to_string(),
                to: canonical.to_string(),
                count,
                context: first_context,
            });
            current = output;
        }
    }
    (current, changes, reviews)
}

/// Canonicalize aliases in one transcript. Ambiguous hits without a context
/// word are left untouched and returned in `reviews`.
pub fn normalize(text: &str, glossary: &Glossary) -> TermReport {
    let mut current = text.to_string();
    let mut changes = Vec::new();
    let mut reviews = Vec::new();
    for term in &glossary.terms {
        let (next, mut term_changes, mut term_reviews) = normalize_term(&current, term);
        current = next;
        changes.append(&mut term_changes);
        reviews.append(&mut term_reviews);
    }
    TermReport {
        text: current,
        changes,
        reviews,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glossary(terms: Vec<GlossaryTerm>) -> Glossary {
        Glossary { terms }
    }

    #[test]
    fn saved_glossary_replaces_builtins() {
        let dir =
            std::env::temp_dir().join(format!("yebian-glossary-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        store
            .set_setting(
                "production.glossary",
                r#"{"terms":[{"canonical":"OnlyTerm","aliases":["Alias"],"context":[],"ambiguous":false}]}"#,
            )
            .unwrap();
        let glossary = load_glossary(&store, &[]);
        assert_eq!(glossary.terms.len(), 1);
        assert_eq!(glossary.terms[0].canonical, "OnlyTerm");
        assert!(!glossary.terms.iter().any(|item| item.canonical == "Claude"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn ambiguous_alias_requires_context() {
        let report = normalize(
            "Cloud Code 和 Cloud C O I；Cloud 的订阅。云计算也是 Cloud。",
            &glossary(vec![GlossaryTerm {
                canonical: "Claude".into(),
                aliases: vec!["Cloud".into()],
                context: vec!["Code".into(), "订阅".into()],
                ambiguous: true,
            }]),
        );
        assert!(report.text.contains("Claude Code"));
        assert!(report.text.contains("Claude 的订阅"));
        assert!(report.text.contains("Cloud C O I"));
        assert!(report.text.contains("云计算也是 Cloud"));
        assert!(!report.reviews.is_empty());
    }

    #[test]
    fn extra_terms_are_unambiguous_aliases() {
        let report = normalize(
            "打开 Cloud C O I 页面",
            &glossary(vec![GlossaryTerm {
                canonical: "Claude Code UI".into(),
                aliases: vec!["Cloud C O I".into()],
                context: Vec::new(),
                ambiguous: false,
            }]),
        );
        assert_eq!(report.text, "打开 Claude Code UI 页面");
        assert_eq!(report.changes[0].count, 1);
    }

    #[test]
    fn ascii_boundaries_do_not_rewrite_inside_words() {
        let report = normalize(
            "Cloudy Cloud",
            &glossary(vec![GlossaryTerm {
                canonical: "Claude".into(),
                aliases: vec!["Cloud".into()],
                context: Vec::new(),
                ambiguous: false,
            }]),
        );
        assert_eq!(report.text, "Cloudy Claude");
    }

    #[test]
    fn legacy_default_glossary_gets_new_terms() {
        let dir =
            std::env::temp_dir().join(format!("yebian-glossary-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = ProductionStore::open(&dir.join("yebian.sqlite")).unwrap();
        store
            .set_setting(
                "production.glossary",
                r#"{"terms":[{"canonical":"Claude"},{"canonical":"Codex"},{"canonical":"Ubuntu"},{"canonical":"Chromium"},{"canonical":"VPS"},{"canonical":"SafeCode"}]}"#,
            )
            .unwrap();
        let glossary = load_glossary(&store, &[]);
        assert!(
            glossary
                .terms
                .iter()
                .any(|item| item.canonical == "CC Switch")
        );
        assert!(
            glossary
                .terms
                .iter()
                .any(|item| item.canonical == "Claude Code")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn normalizes_cc_switch_and_cloud_code() {
        let report = normalize(
            "打开 c c switch，再启动 cloud code。",
            &glossary(builtin_terms()),
        );
        assert!(report.text.contains("CC Switch"), "{}", report.text);
        assert!(report.text.contains("Claude Code"), "{}", report.text);
    }

    #[test]
    fn ambiguous_alias_uses_context_before_the_term() {
        let report = normalize(
            "以智谱官方 EPL 为例，先去官网生成一个密钥。",
            &glossary(builtin_terms()),
        );
        assert!(report.text.contains("智谱官方 API"), "{}", report.text);
        assert!(!report.text.contains("EPL"), "{}", report.text);

        let unrelated = normalize("EPL 是另一种缩写。", &glossary(builtin_terms()));
        assert!(unrelated.text.contains("EPL"), "{}", unrelated.text);
        assert_eq!(unrelated.reviews.len(), 1);
    }

    #[test]
    fn normalizes_high_confidence_tech_and_company_terms() {
        let report = normalize(
            "2008年启动的零二专项；中聚兴和韩服电子特气。",
            &glossary(builtin_terms()),
        );
        assert!(report.text.contains("02 专项"), "{}", report.text);
        assert!(report.text.contains("中巨芯"), "{}", report.text);
        assert!(report.text.contains("含氟电子特气"), "{}", report.text);
    }

    #[test]
    fn normalizes_shipping_acronym_with_context() {
        let report = normalize(
            "一百五十艘左右的 VLCC 和 VLOCC 这种巨无霸都涂上。",
            &glossary(builtin_terms()),
        );
        assert!(report.text.contains("VLOC"), "{}", report.text);
        assert!(
            report.changes[0].context.contains("巨无霸"),
            "{}",
            report.changes[0].context
        );
        assert!(!report.text.contains("VLOCC"), "{}", report.text);

        let unrelated = normalize("VLOCC 是另一个缩写。", &glossary(builtin_terms()));
        assert!(unrelated.text.contains("VLOCC"), "{}", unrelated.text);
        assert!(!unrelated.reviews.is_empty());
    }
    #[test]
    fn normalizes_ambiguous_history_name_with_context() {
        let report = normalize("刘秀亲征陇右，韦敖逃奔西城。", &glossary(builtin_terms()));
        assert!(report.text.contains("隗嚣"), "{}", report.text);
        assert!(!report.text.contains("韦敖"), "{}", report.text);

        let unrelated = normalize("韦敖是这家公司的负责人。", &glossary(builtin_terms()));
        assert!(unrelated.text.contains("韦敖"), "{}", unrelated.text);
        assert_eq!(unrelated.reviews.len(), 1);
    }
}
