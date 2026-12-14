const fs=require('fs');const t=fs.readFileSync('待整理/AI 把提交变成流水线，卡住的是审核与追责.md','utf8');const parts=t.split(/^## /m).slice(1);const out=parts.map(p=>{const n=p.split('
')[0];return n+' '+p.length});fs.writeFileSync('qa/stats.txt',out.join('
'));console.log(out.length+' sections')