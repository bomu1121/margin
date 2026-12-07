import fs from 'node:fs'
const path = 'src-tauri/src/production/terms.rs'
let s = fs.readFileSync(path, 'utf8')
const nl = s.includes('\r\n') ? '\r\n' : '\n'
const anchor = [
  '        GlossaryTerm {',
  '            canonical: "隗嚣".into(),',
  '            aliases: vec!["韦敖".into(), "魏敖".into(), "韦嚣".into(), "魏嚣".into()],',
  '            context: vec!["陇右".into(), "建武".into(), "西城".into(), "刘秀".into()],',
  '            ambiguous: true,',
  '        },',
].join(nl)
if (!s.includes(anchor)) throw new Error('term anchor missing')
if (!s.includes('canonical: "VLOC"')) {
  s = s.replace(anchor, anchor + nl + [
    '        GlossaryTerm {',
    '            canonical: "VLOC".into(),',
    '            aliases: vec!["VLOCC".into()],',
    '            context: vec!["散货".into(), "矿砂".into(), "巨无霸".into(), "油轮".into()],',
    '            ambiguous: true,',
    '        },',
  ].join(nl))
}
const testAnchor = [
  '    #[test]',
  '    fn normalizes_ambiguous_history_name_with_context() {',
].join(nl)
if (!s.includes(testAnchor)) throw new Error('test anchor missing')
if (!s.includes('normalizes_shipping_acronym_with_context')) {
  const test = [
    '    #[test]',
    '    fn normalizes_shipping_acronym_with_context() {',
    '        let report = normalize(',
    '            "一百五十艘左右的 VLCC 和 VLOCC 这种巨无霸都涂上。",',
    '            &glossary(builtin_terms()),',
    '        );',
    '        assert!(report.text.contains("VLOC"), "{}", report.text);',
    '        assert!(!report.text.contains("VLOCC"), "{}", report.text);',
    '',
    '        let unrelated = normalize("VLOCC 是另一个缩写。", &glossary(builtin_terms()));',
    '        assert!(unrelated.text.contains("VLOCC"), "{}", unrelated.text);',
    '        assert!(!unrelated.reviews.is_empty());',
    '    }',
    '',
  ].join(nl)
  s = s.replace(testAnchor, test + testAnchor)
}
fs.writeFileSync(path, s)
console.log('terms patched')
