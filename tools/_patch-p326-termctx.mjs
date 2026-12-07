import fs from 'node:fs'
const path = 'src-tauri/src/production/terms.rs'
let s = fs.readFileSync(path, 'utf8')
const nl = s.includes('\r\n') ? '\r\n' : '\n'
const old = [
  '        let mut count = 0usize;',
  '        let mut reviewed = false;',
].join(nl)
const neu = [
  '        let mut count = 0usize;',
  '        let mut reviewed = false;',
  '        let mut first_context = String::new();',
].join(nl)
if (!s.includes(old)) throw new Error('count anchor missing')
s = s.replace(old, neu)
const old2 = [
  '            output.push_str(&current[cursor..start]);',
  '            output.push_str(canonical);',
  '            cursor = end;',
  '            count += 1;',
].join(nl)
const neu2 = [
  '            if count == 0 {',
  '                first_context = context.clone();',
  '            }',
  '            output.push_str(&current[cursor..start]);',
  '            output.push_str(canonical);',
  '            cursor = end;',
  '            count += 1;',
].join(nl)
if (!s.includes(old2)) throw new Error('output anchor missing')
s = s.replace(old2, neu2)
const old3 = '                context: suffix_window(&current, 0),'
if (!s.includes(old3)) throw new Error('context anchor missing')
s = s.replace(old3, '                context: first_context,')
const old4 = '        assert!(report.text.contains("VLOC"), "{}", report.text);'
if (!s.includes(old4)) throw new Error('test anchor missing')
s = s.replace(old4, old4 + nl + '        assert!(report.changes[0].context.contains("巨无霸"), "{}", report.changes[0].context);')
fs.writeFileSync(path, s)
console.log('terms context patched')
