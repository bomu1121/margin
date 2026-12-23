---
标题: "陈亮衡 · AI会学 1.1 个人任务与排期"
类型: "个人排期"
创建日期: "2026-12-21"
更新日期: "2026-12-23"
tags:
  - "项目/AI会学"
  - "模块/AI会学1.1"
  - "类型/个人排期"
  - "格式/HTML"
---

<!--
  数据来源：AI会学平台产品迭代开发排期计划表_20261221.xlsx
  提取范围：任务表「前端负责人=陈亮衡」的 20 项、团队分工表中陈亮衡负责的 5 个节点、评审人含陈亮衡的 3 项，以及团队分工明确参与的 A05 回归验收。
-->
<div id="clh">
  <style>
    #clh,
    #clh *,
    #clh *::before,
    #clh *::after {
      box-sizing: border-box;
      letter-spacing: 0;
    }

    #clh [hidden] {
      display: none !important;
    }

    #clh {
      --clh-surface: var(--surface);
      --clh-paper: var(--paper);
      --clh-line: var(--line);
      --clh-line-2: var(--line-2);
      color: var(--ink);
      max-width: 1120px;
      margin: 0 auto;
      padding-bottom: 12px;
      font-family: var(--sans);
      font-size: 13px;
      line-height: 1.6;
    }

    #clh button,
    #clh input,
    #clh select {
      color: inherit;
      font: inherit;
    }

    #clh button {
      cursor: pointer;
    }

    #clh h1,
    #clh h2,
    #clh h3,
    #clh p,
    #clh ul,
    #clh ol {
      margin: 0;
      padding: 0;
    }

    #clh svg {
      display: block;
      flex: none;
    }

    #clh .hero {
      display: grid;
      grid-template-columns: minmax(0, 1fr) 316px;
      gap: 24px;
      padding: 22px 24px 21px;
      border: 1px solid var(--clh-line);
      border-top: 3px solid var(--blue);
      border-radius: 8px;
      background: var(--clh-surface);
    }

    #clh .eyebrow {
      display: flex;
      align-items: center;
      gap: 7px;
      margin-bottom: 8px;
      color: var(--blue);
      font-size: 11px;
      font-weight: 500;
    }

    #clh .eyebrow-mark {
      width: 16px;
      height: 2px;
      background: var(--blue);
    }

    #clh .name-line {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 8px 10px;
    }

    #clh h1 {
      color: var(--ink);
      font-size: 30px;
      font-weight: 500;
      line-height: 1.2;
    }

    #clh .role-chip {
      display: inline-flex;
      align-items: center;
      height: 23px;
      padding: 0 8px;
      border: 1px solid color-mix(in srgb, var(--blue) 34%, var(--clh-line));
      border-radius: 4px;
      background: color-mix(in srgb, var(--blue) 9%, var(--clh-surface));
      color: var(--blue);
      font-size: 11px;
      font-weight: 500;
    }

    #clh .hero-sub {
      margin-top: 7px;
      color: var(--ink-2);
      font-size: 12.5px;
      line-height: 1.6;
    }

    #clh .hero-stats {
      display: flex;
      flex-wrap: wrap;
      gap: 7px 18px;
      margin-top: 15px;
      padding-top: 13px;
      border-top: 1px solid var(--clh-line);
    }

    #clh .stat {
      display: flex;
      align-items: baseline;
      gap: 5px;
      color: var(--ink-3);
      font-size: 11.5px;
      white-space: nowrap;
    }

    #clh .stat b {
      color: var(--ink);
      font-size: 16px;
      font-weight: 500;
      line-height: 1;
    }

    #clh .stat.risk b {
      color: var(--red);
    }

    #clh .hero-focus {
      min-width: 0;
      padding-left: 22px;
      border-left: 1px solid var(--clh-line);
    }

    #clh .focus-label {
      margin-bottom: 8px;
      color: var(--ink-3);
      font-size: 10.5px;
      font-weight: 500;
    }

    #clh .focus-list {
      display: grid;
      gap: 5px;
    }

    #clh .focus-item {
      display: grid;
      grid-template-columns: 42px minmax(0, 1fr);
      gap: 8px;
      align-items: baseline;
    }

    #clh .focus-date {
      color: var(--blue);
      font-family: var(--mono);
      font-size: 11px;
    }

    #clh .focus-text {
      color: var(--ink-2);
      font-size: 12px;
      line-height: 1.55;
    }

    #clh .timeline-box {
      margin-top: 10px;
      padding: 12px 14px 14px;
      border: 1px solid var(--clh-line);
      border-radius: 8px;
      background: var(--clh-surface);
    }

    #clh .timeline-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 10px;
      margin-bottom: 9px;
      color: var(--ink-3);
      font-size: 10.5px;
    }

    #clh .timeline-head b {
      color: var(--ink-2);
      font-weight: 500;
    }

    #clh .timeline-scroll {
      overflow-x: auto;
      padding-bottom: 2px;
    }

    #clh .timeline {
      display: grid;
      grid-template-columns: repeat(10, minmax(82px, 1fr));
      gap: 5px;
      min-width: 870px;
    }

    #clh .day {
      position: relative;
      display: flex;
      flex-direction: column;
      align-items: flex-start;
      min-height: 88px;
      padding: 8px 8px 7px;
      border: 1px solid var(--clh-line);
      border-top: 2px solid var(--clh-line-2);
      border-radius: 6px;
      background: var(--clh-paper);
      text-align: left;
      transition: border-color .14s ease, background .14s ease, transform .14s ease;
    }

    #clh .day.is-clickable:hover {
      border-color: var(--blue);
      background: var(--clh-surface);
      transform: translateY(-1px);
    }

    #clh .day:focus-visible,
    #clh .tab:focus-visible,
    #clh .chip:focus-visible,
    #clh .btn:focus-visible,
    #clh .task-toggle:focus-visible {
      outline: 2px solid var(--blue);
      outline-offset: 2px;
    }

    #clh .day.tone-blue { border-top-color: var(--blue); }
    #clh .day.tone-gold { border-top-color: var(--gold); }
    #clh .day.tone-green { border-top-color: var(--green); }
    #clh .day.weekend { opacity: .58; }

    #clh .day-week {
      color: var(--ink-3);
      font-size: 10px;
      line-height: 1.3;
    }

    #clh .day-date {
      margin-top: 2px;
      color: var(--ink);
      font-family: var(--mono);
      font-size: 15px;
      font-weight: 500;
      line-height: 1.25;
    }

    #clh .day-label {
      margin-top: 7px;
      color: var(--ink-2);
      font-size: 10.5px;
      font-weight: 500;
      line-height: 1.35;
    }

    #clh .day-note {
      margin-top: 2px;
      color: var(--ink-3);
      font-size: 9.5px;
      line-height: 1.35;
    }

    #clh .tabs-bar {
      position: sticky;
      top: 0;
      z-index: 6;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      margin-top: 12px;
      padding: 8px 0 0;
      border-bottom: 1px solid var(--clh-line);
      background: color-mix(in srgb, var(--clh-paper) 94%, transparent);
      backdrop-filter: blur(8px);
    }

    #clh .tabs {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 2px;
    }

    #clh .tab {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      height: 35px;
      padding: 0 11px;
      border: 0;
      border-bottom: 2px solid transparent;
      background: transparent;
      color: var(--ink-3);
      font-size: 12px;
      font-weight: 500;
    }

    #clh .tab:hover {
      color: var(--ink);
    }

    #clh .tab[aria-selected="true"] {
      border-bottom-color: var(--blue);
      color: var(--ink);
    }

    #clh .tab em {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      min-width: 18px;
      height: 18px;
      padding: 0 4px;
      border-radius: 9px;
      background: var(--clh-paper);
      color: var(--ink-3);
      font-family: var(--mono);
      font-size: 9.5px;
      font-style: normal;
      font-weight: 400;
    }

    #clh .tab[aria-selected="true"] em {
      background: var(--blue-soft);
      color: var(--blue);
    }

    #clh .btn {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 6px;
      height: 32px;
      padding: 0 10px;
      border: 1px solid var(--clh-line-2);
      border-radius: 5px;
      background: var(--clh-surface);
      color: var(--ink-2);
      font-size: 11.5px;
      line-height: 1;
      white-space: nowrap;
      transition: border-color .14s ease, background .14s ease, color .14s ease;
    }

    #clh .btn:hover {
      border-color: var(--ink-3);
      color: var(--ink);
    }

    #clh .btn-quiet {
      border-color: transparent;
      background: transparent;
      color: var(--ink-3);
    }

    #clh .btn-quiet:hover {
      border-color: var(--clh-line);
      background: var(--clh-paper);
    }

    #clh .toolbar {
      display: flex;
      align-items: center;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 8px 12px;
      padding: 12px 0 11px;
    }

    #clh .chips {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 5px;
    }

    #clh .chip {
      display: inline-flex;
      align-items: center;
      gap: 5px;
      height: 29px;
      padding: 0 9px;
      border: 1px solid var(--clh-line);
      border-radius: 5px;
      background: var(--clh-surface);
      color: var(--ink-3);
      font-size: 11px;
      white-space: nowrap;
    }

    #clh .chip:hover {
      color: var(--ink);
      border-color: var(--clh-line-2);
    }

    #clh .chip[aria-pressed="true"] {
      border-color: var(--ink);
      background: var(--ink);
      color: var(--paper);
    }

    #clh .chip span {
      font-family: var(--mono);
      font-size: 9.5px;
      opacity: .72;
    }

    #clh .toolbar-right {
      display: flex;
      align-items: center;
      gap: 7px;
      min-width: 0;
    }

    #clh .select {
      height: 32px;
      padding: 0 8px;
      border: 1px solid var(--clh-line);
      border-radius: 5px;
      outline: none;
      background: var(--clh-surface);
      color: var(--ink-2);
      font-size: 11px;
    }

    #clh .select:focus {
      border-color: var(--blue);
      box-shadow: 0 0 0 2px var(--blue-soft);
    }

    #clh .search {
      position: relative;
      display: flex;
      align-items: center;
      width: 205px;
      color: var(--ink-3);
    }

    #clh .search svg {
      position: absolute;
      left: 9px;
      pointer-events: none;
    }

    #clh .search input {
      width: 100%;
      height: 32px;
      padding: 0 9px 0 28px;
      border: 1px solid var(--clh-line);
      border-radius: 5px;
      outline: none;
      background: var(--clh-surface);
      color: var(--ink);
      font-size: 11.5px;
    }

    #clh .search input::placeholder { color: var(--ink-3); }
    #clh .search input:focus {
      border-color: var(--blue);
      box-shadow: 0 0 0 2px var(--blue-soft);
    }

    #clh .group {
      margin-top: 17px;
    }

    #clh .group:first-child {
      margin-top: 4px;
    }

    #clh .group-head {
      display: flex;
      align-items: center;
      gap: 9px;
      margin-bottom: 9px;
    }

    #clh .group-index {
      display: grid;
      place-items: center;
      width: 28px;
      height: 28px;
      border: 1px solid color-mix(in srgb, var(--blue) 30%, var(--clh-line));
      border-radius: 5px;
      background: color-mix(in srgb, var(--blue) 8%, var(--clh-surface));
      color: var(--blue);
      font-family: var(--mono);
      font-size: 10px;
    }

    #clh .group.is-batch2 .group-index {
      border-color: color-mix(in srgb, var(--gold) 34%, var(--clh-line));
      background: color-mix(in srgb, var(--gold) 10%, var(--clh-surface));
      color: var(--gold);
    }

    #clh .group-head h2 {
      color: var(--ink);
      font-size: 14px;
      font-weight: 500;
      line-height: 1.35;
    }

    #clh .group-head p {
      margin-top: 1px;
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1.4;
    }

    #clh .task-grid {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }

    #clh .task {
      min-width: 0;
      overflow: hidden;
      border: 1px solid var(--clh-line);
      border-left: 3px solid var(--clh-line-2);
      border-radius: 7px;
      background: var(--clh-surface);
      transition: border-color .14s ease;
    }

    #clh .task.lvl-high { border-left-color: var(--red); }
    #clh .task.lvl-mid { border-left-color: var(--gold); }
    #clh .task.lvl-low { border-left-color: var(--blue); }

    #clh .task.is-open {
      border-color: var(--blue-line, var(--clh-line-2));
      border-left-color: var(--blue);
    }

    #clh .task-toggle {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: start;
      gap: 10px;
      width: 100%;
      padding: 11px 11px 10px 12px;
      border: 0;
      background: transparent;
      text-align: left;
    }

    #clh .task-toggle:hover {
      background: color-mix(in srgb, var(--clh-paper) 48%, transparent);
    }

    #clh .task-copy {
      display: block;
      min-width: 0;
    }

    #clh .task-meta {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 5px 6px;
      margin-bottom: 4px;
    }

    #clh .tid {
      color: var(--ink-3);
      font-family: var(--mono);
      font-size: 10.5px;
      line-height: 1.4;
    }

    #clh .pill {
      display: inline-flex;
      align-items: center;
      height: 19px;
      padding: 0 6px;
      border: 1px solid transparent;
      border-radius: 4px;
      font-size: 10px;
      font-weight: 500;
      line-height: 1;
      white-space: nowrap;
    }

    #clh .pill.high {
      border-color: color-mix(in srgb, var(--red) 32%, var(--clh-line));
      background: color-mix(in srgb, var(--red) 9%, var(--clh-surface));
      color: var(--red);
    }

    #clh .pill.mid {
      border-color: color-mix(in srgb, var(--gold) 34%, var(--clh-line));
      background: color-mix(in srgb, var(--gold) 10%, var(--clh-surface));
      color: var(--gold);
    }

    #clh .pill.low {
      border-color: color-mix(in srgb, var(--blue) 28%, var(--clh-line));
      background: color-mix(in srgb, var(--blue) 7%, var(--clh-surface));
      color: var(--blue);
    }

    #clh .task-date {
      margin-left: auto;
      color: var(--ink-3);
      font-family: var(--mono);
      font-size: 10px;
      white-space: nowrap;
    }

    #clh .task-title {
      display: block;
      color: var(--ink);
      font-size: 13.5px;
      font-weight: 500;
      line-height: 1.45;
      overflow-wrap: anywhere;
    }

    #clh .task-summary {
      display: -webkit-box;
      margin-top: 3px;
      overflow: hidden;
      color: var(--ink-2);
      font-size: 11.5px;
      line-height: 1.58;
      overflow-wrap: anywhere;
      -webkit-line-clamp: 2;
      -webkit-box-orient: vertical;
    }

    #clh .task-dep {
      display: block;
      margin-top: 6px;
      color: var(--ink-3);
      font-size: 10px;
      line-height: 1.4;
    }

    #clh .task-dep b {
      color: var(--ink-2);
      font-weight: 500;
    }

    #clh .chevron {
      display: grid;
      place-items: center;
      width: 22px;
      height: 22px;
      margin-top: 1px;
      color: var(--ink-3);
      transition: transform .16s ease;
    }

    #clh .task-toggle[aria-expanded="true"] .chevron {
      transform: rotate(180deg);
      color: var(--ink-2);
    }

    #clh .task-body {
      padding: 12px 13px 13px;
      border-top: 1px solid var(--clh-line);
      background: color-mix(in srgb, var(--clh-paper) 50%, var(--clh-surface));
    }

    #clh .section-label {
      display: flex;
      align-items: center;
      gap: 6px;
      margin-bottom: 6px;
      color: var(--ink-2);
      font-size: 11px;
      font-weight: 500;
    }

    #clh .dot {
      display: inline-block;
      width: 6px;
      height: 6px;
      border-radius: 50%;
      background: var(--blue);
      flex: none;
    }

    #clh .dot.gold { background: var(--gold); }
    #clh .dot.red { background: var(--red); }
    #clh .dot.green { background: var(--green); }

    #clh .bullet-list {
      padding-left: 17px;
      color: var(--ink-2);
      font-size: 12px;
      line-height: 1.7;
    }

    #clh .bullet-list li {
      margin: 2px 0;
      padding-left: 1px;
      overflow-wrap: anywhere;
    }

    #clh .bullet-list li::marker {
      color: var(--ink-3);
      font-family: var(--mono);
      font-size: 9.5px;
    }

    #clh .note-box {
      margin-top: 10px;
      padding: 8px 10px;
      border: 1px solid var(--clh-line);
      border-radius: 5px;
      background: var(--clh-surface);
      color: var(--ink-2);
      font-size: 11.5px;
      line-height: 1.65;
      overflow-wrap: anywhere;
    }

    #clh .note-box b {
      display: block;
      margin-bottom: 2px;
      color: var(--ink-3);
      font-size: 10px;
      font-weight: 500;
    }

    #clh .meta-grid {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 6px;
      margin-top: 10px;
    }

    #clh .meta-cell {
      min-width: 0;
      padding: 6px 8px;
      border-radius: 4px;
      background: var(--clh-surface);
      border: 1px solid var(--clh-line);
    }

    #clh .meta-cell span {
      display: block;
      color: var(--ink-3);
      font-size: 9.5px;
      line-height: 1.4;
    }

    #clh .meta-cell b {
      display: block;
      margin-top: 1px;
      color: var(--ink-2);
      font-size: 10.5px;
      font-weight: 500;
      line-height: 1.45;
      overflow-wrap: anywhere;
    }

    #clh .empty {
      margin-top: 8px;
      padding: 28px 12px;
      border: 1px dashed var(--clh-line-2);
      border-radius: 7px;
      color: var(--ink-3);
      text-align: center;
      font-size: 12px;
    }

    #clh .view-head {
      display: flex;
      align-items: flex-end;
      justify-content: space-between;
      gap: 12px;
      margin: 16px 0 12px;
    }

    #clh .view-head h2 {
      color: var(--ink);
      font-size: 16px;
      font-weight: 500;
      line-height: 1.4;
    }

    #clh .view-head p {
      margin-top: 2px;
      color: var(--ink-3);
      font-size: 11px;
      line-height: 1.5;
    }

    #clh .node-list {
      position: relative;
      display: grid;
      gap: 10px;
    }

    #clh .node {
      display: grid;
      grid-template-columns: 116px minmax(0, 1fr);
      gap: 12px;
      align-items: stretch;
    }

    #clh .node-date {
      position: relative;
      padding: 10px 10px 0 0;
      text-align: right;
      border-right: 1px solid var(--clh-line);
    }

    #clh .node-date::after {
      content: "";
      position: absolute;
      top: 14px;
      right: -4px;
      width: 7px;
      height: 7px;
      border-radius: 50%;
      background: var(--blue);
      box-shadow: 0 0 0 2px var(--clh-paper);
    }

    #clh .node.is-gold .node-date::after { background: var(--gold); }
    #clh .node.is-green .node-date::after { background: var(--green); }
    #clh .node.is-red .node-date::after { background: var(--red); }

    #clh .node-date b {
      display: block;
      color: var(--ink);
      font-family: var(--mono);
      font-size: 12px;
      font-weight: 500;
      line-height: 1.5;
    }

    #clh .node-date span {
      display: block;
      margin-top: 1px;
      color: var(--ink-3);
      font-size: 10px;
      line-height: 1.4;
    }

    #clh .node-card {
      min-width: 0;
      padding: 12px 14px 13px;
      border: 1px solid var(--clh-line);
      border-radius: 7px;
      background: var(--clh-surface);
    }

    #clh .node-card-head {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 12px;
      margin-bottom: 7px;
    }

    #clh .node-stage {
      color: var(--ink);
      font-size: 13.5px;
      font-weight: 500;
      line-height: 1.45;
    }

    #clh .node-role {
      flex: none;
      color: var(--ink-3);
      font-size: 10px;
      white-space: nowrap;
    }

    #clh .deliverable {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      padding: 4px 8px;
      border: 1px solid color-mix(in srgb, var(--green) 30%, var(--clh-line));
      border-radius: 4px;
      background: color-mix(in srgb, var(--green) 8%, var(--clh-surface));
      color: var(--green);
      font-size: 11px;
      font-weight: 500;
      line-height: 1.5;
    }

    #clh .node-lines {
      margin-top: 9px;
      display: grid;
      gap: 5px;
    }

    #clh .node-line {
      display: grid;
      grid-template-columns: 15px minmax(0, 1fr);
      gap: 6px;
      color: var(--ink-2);
      font-size: 12px;
      line-height: 1.65;
      overflow-wrap: anywhere;
    }

    #clh .node-line::before {
      content: "";
      width: 5px;
      height: 5px;
      margin-top: 7px;
      border-radius: 50%;
      background: var(--clh-line-2);
    }

    #clh .node-review {
      margin-top: 9px;
      padding-top: 8px;
      border-top: 1px solid var(--clh-line);
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1.5;
    }

    #clh .node-review b {
      color: var(--ink-2);
      font-weight: 500;
    }

    #clh .extra-card {
      margin-top: 16px;
      padding: 13px 14px;
      border: 1px dashed color-mix(in srgb, var(--gold) 42%, var(--clh-line));
      border-radius: 7px;
      background: color-mix(in srgb, var(--gold) 5%, var(--clh-surface));
    }

    #clh .extra-tag {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      margin-bottom: 5px;
      color: var(--gold);
      font-size: 10.5px;
      font-weight: 500;
    }

    #clh .extra-card h3 {
      color: var(--ink);
      font-size: 13.5px;
      font-weight: 500;
      line-height: 1.4;
    }

    #clh .extra-note {
      margin: 4px 0 7px;
      color: var(--ink-3);
      font-size: 11px;
      line-height: 1.55;
    }

    #clh .review-list {
      display: grid;
      gap: 9px;
    }

    #clh .review {
      display: grid;
      grid-template-columns: 116px minmax(0, 1fr);
      gap: 12px;
      align-items: stretch;
    }

    #clh .review-date {
      position: relative;
      padding: 10px 10px 0 0;
      border-right: 1px solid var(--clh-line);
      text-align: right;
    }

    #clh .review-date::after {
      content: "";
      position: absolute;
      top: 14px;
      right: -4px;
      width: 7px;
      height: 7px;
      border-radius: 50%;
      background: var(--gold);
      box-shadow: 0 0 0 2px var(--clh-paper);
    }

    #clh .review-date b {
      display: block;
      color: var(--ink);
      font-family: var(--mono);
      font-size: 11.5px;
      font-weight: 500;
      line-height: 1.5;
    }

    #clh .review-date span {
      display: block;
      color: var(--ink-3);
      font-size: 10px;
    }

    #clh .review-card {
      min-width: 0;
      padding: 12px 14px 13px;
      border: 1px solid var(--clh-line);
      border-radius: 7px;
      background: var(--clh-surface);
    }

    #clh .review-card-head {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 10px;
      margin-bottom: 4px;
    }

    #clh .review-stage {
      color: var(--ink);
      font-size: 13px;
      font-weight: 500;
      line-height: 1.45;
    }

    #clh .review-owner {
      flex: none;
      color: var(--ink-3);
      font-size: 10px;
      white-space: nowrap;
    }

    #clh .review-deliv {
      color: var(--ink-2);
      font-size: 11.5px;
      line-height: 1.55;
    }

    #clh .review-card .node-lines {
      margin-top: 8px;
      padding-top: 8px;
      border-top: 1px solid var(--clh-line);
    }

    #clh .reviewer {
      margin-top: 9px;
      color: var(--ink-3);
      font-size: 10.5px;
    }

    #clh .reviewer b {
      color: var(--gold);
      font-weight: 500;
    }

    #clh .foot {
      display: flex;
      align-items: center;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 5px 12px;
      margin-top: 16px;
      padding-top: 10px;
      border-top: 1px solid var(--clh-line);
      color: var(--ink-3);
      font-size: 10.5px;
      line-height: 1.5;
    }

    #clh .foot span {
      overflow-wrap: anywhere;
    }

    #clh .copy-modal {
      position: fixed;
      inset: 0;
      z-index: 35;
      display: grid;
      place-items: center;
      padding: 20px;
    }

    #clh .copy-backdrop {
      position: absolute;
      inset: 0;
      background: color-mix(in srgb, var(--ink) 30%, transparent);
      backdrop-filter: blur(3px);
    }

    #clh .copy-sheet {
      position: relative;
      z-index: 1;
      width: min(560px, 100%);
      padding: 16px;
      border: 1px solid var(--clh-line-2);
      border-radius: 8px;
      background: var(--clh-surface);
      box-shadow: 0 20px 60px color-mix(in srgb, var(--ink) 24%, transparent);
    }

    #clh .copy-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 10px;
      margin-bottom: 6px;
    }

    #clh .copy-head b {
      color: var(--ink);
      font-size: 14px;
      font-weight: 500;
    }

    #clh .copy-sheet p {
      margin-bottom: 8px;
      color: var(--ink-3);
      font-size: 11px;
    }

    #clh .copy-area {
      display: block;
      width: 100%;
      min-height: 230px;
      padding: 9px 10px;
      border: 1px solid var(--clh-line);
      border-radius: 5px;
      outline: none;
      background: var(--clh-paper);
      color: var(--ink-2);
      font-family: var(--sans);
      font-size: 12px;
      line-height: 1.65;
      resize: vertical;
    }

    #clh .copy-area:focus {
      border-color: var(--blue);
      box-shadow: 0 0 0 2px var(--blue-soft);
    }

    #clh .toast {
      position: fixed;
      left: 50%;
      bottom: 22px;
      z-index: 30;
      max-width: calc(100vw - 40px);
      padding: 8px 12px;
      border-radius: 5px;
      background: var(--ink);
      color: var(--paper);
      font-size: 12px;
      line-height: 1.4;
      opacity: 0;
      pointer-events: none;
      transform: translate(-50%, 8px);
      transition: opacity .16s ease, transform .16s ease;
    }

    #clh .toast.show {
      opacity: 1;
      transform: translate(-50%, 0);
    }

    @media (max-width: 900px) {
      #clh .hero {
        grid-template-columns: minmax(0, 1fr);
        gap: 16px;
      }

      #clh .hero-focus {
        padding-left: 0;
        padding-top: 14px;
        border-left: 0;
        border-top: 1px solid var(--clh-line);
      }

      #clh .focus-list {
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 6px 16px;
      }
    }

    @media (max-width: 760px) {
      #clh .task-grid {
        grid-template-columns: minmax(0, 1fr);
      }

      #clh .tabs-bar {
        align-items: flex-start;
        flex-direction: column;
        gap: 6px;
      }

      #clh .tabs {
        width: 100%;
      }

      #clh .tab {
        flex: 1;
        justify-content: center;
        padding: 0 7px;
      }

      #clh .node,
      #clh .review {
        grid-template-columns: minmax(0, 1fr);
        gap: 4px;
      }

      #clh .node-date,
      #clh .review-date {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 0;
        border-right: 0;
        text-align: left;
      }

      #clh .node-date::after,
      #clh .review-date::after {
        display: none;
      }

      #clh .node-date span,
      #clh .review-date span {
        margin-top: 0;
      }

      #clh .meta-grid {
        grid-template-columns: repeat(2, minmax(0, 1fr));
      }
    }

    @media (max-width: 560px) {
      #clh .hero {
        padding: 18px 16px;
      }

      #clh h1 {
        font-size: 26px;
      }

      #clh .focus-list {
        grid-template-columns: minmax(0, 1fr);
      }

      #clh .toolbar-right {
        width: 100%;
        flex-wrap: wrap;
      }

      #clh .search {
        flex: 1;
        width: auto;
        min-width: 150px;
      }

      #clh .meta-grid {
        grid-template-columns: minmax(0, 1fr);
      }

      #clh .node-card-head,
      #clh .review-card-head {
        flex-direction: column;
        gap: 3px;
      }

      #clh .node-role,
      #clh .review-owner {
        white-space: normal;
      }
    }

    @media (prefers-reduced-motion: reduce) {
      #clh *,
      #clh *::before,
      #clh *::after {
        transition: none !important;
      }
    }
  </style>

  <header class="hero">
    <div class="hero-main">
      <div class="eyebrow"><span class="eyebrow-mark"></span><span id="clh-project-role"></span></div>
      <div class="name-line">
        <h1 id="clh-name"></h1>
        <span class="role-chip" id="clh-role"></span>
      </div>
      <p class="hero-sub" id="clh-sub"></p>
      <div class="hero-stats" id="clh-stats"></div>
    </div>
    <div class="hero-focus">
      <div class="focus-label">关键节点</div>
      <div class="focus-list">
        <div class="focus-item"><span class="focus-date">12/22</span><span class="focus-text">分支就绪 · 改名和导航基础代码开工</span></div>
        <div class="focus-item"><span class="focus-date">12/23</span><span class="focus-text">摸底结论 · 接口方案评审 · 契约冻结</span></div>
        <div class="focus-item"><span class="focus-date">12/25</span><span class="focus-text">第 1 批提测（下午）</span></div>
        <div class="focus-item"><span class="focus-date">12/29</span><span class="focus-text">第 2 批提测并冻结代码（下班前）</span></div>
        <div class="focus-item"><span class="focus-date">12/31</span><span class="focus-text">回归缺陷清零 · 前端正式上线</span></div>
      </div>
    </div>
  </header>

  <section class="timeline-box" aria-label="十日排期">
    <div class="timeline-head">
      <b>十日节奏</b>
      <span>12/22 — 12/31</span>
    </div>
    <div class="timeline-scroll">
      <div class="timeline" id="clh-timeline"></div>
    </div>
  </section>

  <nav class="tabs-bar" id="clh-tabs" role="tablist" aria-label="个人排期视图">
    <div class="tabs">
      <button type="button" class="tab" role="tab" id="clh-tab-tasks" aria-selected="true" aria-controls="clh-view-tasks">任务清单 <em id="clh-tab-task-count">0</em></button>
      <button type="button" class="tab" role="tab" id="clh-tab-nodes" aria-selected="false" aria-controls="clh-view-nodes">交付节点 <em id="clh-tab-node-count">0</em></button>
      <button type="button" class="tab" role="tab" id="clh-tab-collab" aria-selected="false" aria-controls="clh-view-collab">测试协作 <em id="clh-tab-review-count">0</em></button>
    </div>
    <button type="button" class="btn" id="clh-copy">
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5" y="5" width="8" height="8" rx="1.5"/><path d="M3 10.5V4.5A1.5 1.5 0 0 1 4.5 3h6"/></svg>
      <span>复制当前清单</span>
    </button>
  </nav>

  <section id="clh-view-tasks" role="tabpanel" aria-labelledby="clh-tab-tasks">
    <div class="toolbar">
      <div class="chips" id="clh-batch-filter"></div>
      <div class="toolbar-right">
        <select class="select" id="clh-level" aria-label="按复杂度筛选">
          <option value="all">复杂度：全部</option>
          <option value="高">高</option>
          <option value="中">中</option>
          <option value="低">低</option>
        </select>
        <label class="search">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true"><circle cx="7" cy="7" r="4.5"/><path d="m10.5 10.5 3 3"/></svg>
          <input id="clh-search" type="search" placeholder="搜索编号、标题或文件" autocomplete="off" aria-label="搜索任务">
        </label>
        <button type="button" class="btn btn-quiet" id="clh-expand-all">展开全部</button>
      </div>
    </div>
    <div id="clh-groups"></div>
    <div class="empty" id="clh-empty" hidden>没有匹配的任务</div>
  </section>

  <section id="clh-view-nodes" role="tabpanel" aria-labelledby="clh-tab-nodes" hidden>
    <div class="view-head">
      <div>
        <h2>我的交付节点</h2>
        <p>团队分工与交付物表中由陈亮衡负责的 5 个阶段</p>
      </div>
    </div>
    <div class="node-list" id="clh-team-list"></div>
    <div id="clh-extra-wrap"></div>
  </section>

  <section id="clh-view-collab" role="tabpanel" aria-labelledby="clh-tab-collab" hidden>
    <div class="view-head">
      <div>
        <h2>需要参与的测试评审</h2>
        <p>团队分工与交付物表中，评审对象包含陈亮衡的 3 项</p>
      </div>
    </div>
    <div class="review-list" id="clh-review-list"></div>
  </section>

  <footer class="foot">
    <span id="clh-source"></span>
    <span id="clh-updated"></span>
  </footer>

  <div class="copy-modal" id="clh-copy-modal" hidden>
    <div class="copy-backdrop" data-close-copy="1"></div>
    <div class="copy-sheet" role="dialog" aria-modal="true" aria-labelledby="clh-copy-title">
      <div class="copy-head">
        <b id="clh-copy-title">手动复制</b>
        <button type="button" class="btn" id="clh-copy-close">关闭</button>
      </div>
      <p>浏览器没有自动写入剪贴板，请直接按 Ctrl+C。</p>
      <textarea class="copy-area" id="clh-copy-area" readonly></textarea>
    </div>
  </div>

  <div class="toast" id="clh-toast" role="status" aria-live="polite"></div>
</div>

<script id="clh-data" type="application/json">{
  "meta": {
    "name": "陈亮衡",
    "role": "前端负责人",
    "project": "AI会学 1.1",
    "period": "2026-12-22 — 2026-12-31",
    "source": "AI会学平台产品迭代开发排期计划表_20261221.xlsx",
    "sourcePath": "AI会学/资料原件/AI会学平台产品迭代开发排期计划表_20261221.xlsx",
    "updated": "2026-12-23"
  },
  "days": [
    {
      "date": "12-22",
      "weekday": "周二",
      "label": "分支就绪",
      "note": "上午 · 起跑",
      "tone": "blue",
      "action": {
        "view": "nodes"
      }
    },
    {
      "date": "12-23",
      "weekday": "周三",
      "label": "摸底 · 评审",
      "note": "下班前",
      "tone": "blue",
      "action": {
        "view": "nodes"
      }
    },
    {
      "date": "12-24",
      "weekday": "周四",
      "label": "第1批联调",
      "note": "",
      "tone": "muted"
    },
    {
      "date": "12-25",
      "weekday": "周五",
      "label": "第1批提测",
      "note": "11 项 · 下午",
      "tone": "blue",
      "action": {
        "view": "tasks",
        "batch": "第1批提测"
      }
    },
    {
      "date": "12-26",
      "weekday": "周六",
      "label": "测试评审",
      "note": "",
      "tone": "muted",
      "weekend": true,
      "action": {
        "view": "collab"
      }
    },
    {
      "date": "12-27",
      "weekday": "周日",
      "label": "休",
      "note": "",
      "tone": "muted",
      "weekend": true
    },
    {
      "date": "12-28",
      "weekday": "周一",
      "label": "第2批联调",
      "note": "用例评审",
      "tone": "gold",
      "action": {
        "view": "nodes"
      }
    },
    {
      "date": "12-29",
      "weekday": "周二",
      "label": "第2批冻结",
      "note": "9 项 · 下班前",
      "tone": "gold",
      "action": {
        "view": "tasks",
        "batch": "第2批提测"
      }
    },
    {
      "date": "12-30",
      "weekday": "周三",
      "label": "回归修 Bug",
      "note": "",
      "tone": "green",
      "action": {
        "view": "nodes"
      }
    },
    {
      "date": "12-31",
      "weekday": "周四",
      "label": "正式上线",
      "note": "AC 清单",
      "tone": "green",
      "action": {
        "view": "nodes"
      }
    }
  ],
  "team": [
    {
      "owner": "陈亮衡",
      "role": "前端负责人",
      "stage": "1. 建分支",
      "todoLines": [
        "从用户端和管理端主干拉出 release/1.1 分支，统一按 feat/编号-简述 建开发分支。",
        "每天下班前必须 Push 代码，合入 release/1.1 走 PR/MR。"
      ],
      "deliverable": "用户端+管理端 release/1.1 分支就绪",
      "deadline": "12/22（周二）上午",
      "reviewer": "胡加钊",
      "status": "未开始"
    },
    {
      "owner": "陈亮衡",
      "role": "前端负责人",
      "stage": "2. 摸底与起跑",
      "todoLines": [
        "先查清 3 处前端老代码：①HotRecommendations.vue 为什么看详情会误报成试用；②InteractiveCoursewareSection.vue 下载按钮在哪里加埋点；③sidebar.vue 怎么把审核详情返回高亮切到我的空间，且不覆盖原有菜单。",
        "参与 12/23 接口方案评审对齐字段；不等后端，12/22~23 先开工做页面改名、我的空间 4 页签壳子、开发页去旧页签和我的项目迁移。"
      ],
      "deliverable": "接口字段确认 + 改名/导航基础代码提交",
      "deadline": "12/23（周三）下班前",
      "reviewer": "自评",
      "status": "未开始"
    },
    {
      "owner": "陈亮衡",
      "role": "前端负责人",
      "stage": "3. 第1批提测",
      "todoLines": [
        "完成第 1 批 12 项前端联调并部署到测试环境：",
        "全端页面/广场胶囊改名、开发页去旧页签与新建成功直达提示；",
        "我的空间 4 页签导航、我的项目/我的作品（含交互资源跳完整详情页）/最近使用、审核与撤权拦截；",
        "拆离看详情与试用误报，接通试用、详情浏览、外部生态跳转前端埋点。"
      ],
      "deliverable": "第 1 批 12 项前端部署到测试环境",
      "deadline": "12/25（周五）下午",
      "reviewer": "陈佩悦",
      "status": "未开始"
    },
    {
      "owner": "陈亮衡",
      "role": "前端负责人",
      "stage": "4. 第2批冻结",
      "todoLines": [
        "完成第 2 批 10 项前端联调并部署到测试环境，当晚冻结新功能代码：",
        "我的收藏与个人收藏夹合并开发（点卡片进详情、点立即使用直接试用、新建/改名/移动/删除夹）；",
        "广场筛选与近 30 天双榜（卡片 TOP 1/2/3 与榜单视图切换、作者列纯文字不可点）；",
        "下载点击埋点、同步成功/失败/超时提示统一、五类旧链接跳转与返回恢复筛选。"
      ],
      "deliverable": "第 2 批 10 项前端部署到测试环境 + 代码冻结",
      "deadline": "12/29（周二）下班前",
      "reviewer": "陈佩悦",
      "status": "未开始"
    },
    {
      "owner": "陈亮衡",
      "role": "前端负责人",
      "stage": "5. 回归与上线",
      "todoLines": [
        "配合陈佩悦清零全角色回归 Bug（重点检查 PC 窄屏不溢出、移动端访问个人空间统一拦截），完成 12/31 前端正式发版。"
      ],
      "deliverable": "前端缺陷清零 + 1.1 前端生产上线",
      "deadline": "12/30 ~ 12/31",
      "reviewer": "陈佩悦",
      "status": "未开始"
    }
  ],
  "reviews": [
    {
      "owner": "陈佩悦",
      "role": "测试",
      "stage": "3. 第1批测试",
      "todoLines": [
        "验收第 1 批负责的 6 项（审核与上架拆分、改版不断档、撤权/越权拦截、存量底表方案，以及查库核验试用/详情浏览/生态跳转埋点），禅道提单跟踪。"
      ],
      "deliverable": "第 1 批审核/权限/埋点测试结果",
      "deadline": "12/25 ~ 12/26",
      "reviewer": "胡加钊 + 项凯昱 / 陈亮衡",
      "status": "未开始"
    },
    {
      "owner": "陈佩悦",
      "role": "测试",
      "stage": "4. 第2批用例与把关",
      "todoLines": [
        "编写第 2 批负责模块用例：整个智能应用广场（公开访问、常规筛选与数字不归零、近 30 天双榜算法兜底与视图切换）+ 收藏/下载埋点查库。",
        "复核胡佳怡写的第 2 批收藏夹与同步/旧链接用例，统一整理成 Excel 用例表并过评审。"
      ],
      "deliverable": "《第 2 批及回归测试用例.xlsx》评审通过",
      "deadline": "12/28（周一）下班前",
      "reviewer": "胡加钊 + 项凯昱 + 陈亮衡",
      "status": "未开始"
    },
    {
      "owner": "胡佳怡",
      "role": "测试",
      "stage": "3. 第1批测试",
      "todoLines": [
        "验收第 1 批负责的 6 项：逐页排查全端“智能体→智能应用”更名（含管理端、报错、新通知与导出报表），走通开发页与我的空间前 3 个页签，禅道提单跟踪。"
      ],
      "deliverable": "第 1 批更名/开发页/空间测试结果",
      "deadline": "12/25 ~ 12/26",
      "reviewer": "陈佩悦 + 项凯昱 / 陈亮衡",
      "status": "未开始"
    }
  ],
  "tasks": [
    {
      "id": "J11",
      "stream": "2.核心埋点起跑",
      "title": "试用点击与个人记录",
      "bullets": [
        "在首页、广场、详情、收藏、最近使用、工具商店点「立即试用/立即使用/再次使用」时上报 1 次。",
        "同用户同作品 5 秒内防连点去重，排除纯预览和页面自动加载。",
        "本人试用照常入库（用于展示本人“最近使用”），但双榜排名中通过 actor≠author 剔除本人。"
      ],
      "side": "后端",
      "type": "功能扩展",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "中",
      "deadline": "12-25",
      "notes": "前后端联调：排除纯预览；本人试用留个人最近使用，但在双榜排名中剔除。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q03、Q11、Q18",
        "scheduleNote": "[第1批提测] 前后端联调：排除纯预览；本人试用留个人最近使用，但在双榜排名中剔除。"
      }
    },
    {
      "id": "J15",
      "stream": "2.核心埋点起跑",
      "title": "作品详情浏览",
      "bullets": [
        "仅在作品详情页真正打开并加载成功后记录 1 次浏览。",
        "同会话 30 秒内刷新详情去重，排除卡片曝光、直接点试用和跳转失败。",
        "修复现网 HotRecommendations.vue 看详情误报成试用的 Bug，确保先看详情再点试用只记 1条J15+1条J11。"
      ],
      "side": "后端",
      "type": "局部调整",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "中",
      "deadline": "12-25",
      "notes": "重点改 HotRecommendations.vue，拆离详情与试用上报，验收需验证恰好 1条J15+1条J11。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q03",
        "scheduleNote": "[第1批提测] 重点改 HotRecommendations.vue，拆离详情与试用上报，验收需验证恰好 1条J15+1条J11。"
      }
    },
    {
      "id": "H02",
      "stream": "2.核心埋点起跑",
      "title": "生态入口访问记录",
      "bullets": [
        "教师点击侧栏站外生态应用，或点击开发页 6 个外部创作平台卡片发起跳转时上报 1 次。",
        "记录教师ID、学校ID、平台标识和跳转时间。",
        "保留原授权跳转顺序，不依赖第三方回调。"
      ],
      "side": "后端",
      "type": "功能扩展",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "低",
      "deadline": "12-25",
      "notes": "保留原授权跳转顺序，不依赖外部回调；平台标识枚举值 12/23 契约冻结。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q13",
        "scheduleNote": "[第1批提测] 保留原授权跳转顺序，不依赖外部回调；平台标识枚举值 12/23 契约冻结。"
      }
    },
    {
      "id": "B06",
      "stream": "2.核心埋点起跑",
      "title": "共享范围与撤回（沿用核对）",
      "bullets": [
        "复用现有查看、跨校使用、下载授权及撤回流程，不重构。",
        "重点测试：撤回授权或下架作品后，其他教师直接打开旧详情链接或调下载接口必须被服务端拦截。",
        "核对出权限缺口再修补，无漏洞则直接通过。"
      ],
      "side": "用户端",
      "type": "沿用核对",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "低",
      "deadline": "12-25",
      "notes": "先测再改：有权限漏洞再修补，无漏洞无需重构。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q02",
        "scheduleNote": "[第1批提测] 先测再改：有权限漏洞再修补，无漏洞无需重构。"
      }
    },
    {
      "id": "A01",
      "stream": "3.空间重构与更名",
      "title": "产品名称统一",
      "bullets": [
        "教师端（含已有移动端入口）、广场切换胶囊及管理端，将功能称谓“智能体”统一改为“智能应用”。",
        "同步更新前后端报错提示、更名后新生成的消息通知、新导出的 Excel 报表及启用配置。",
        "保留原文不改：正式赛事名（如教育智能体大赛）、第三方产品名、用户作品原名、历史消息及数据库/接口内部标识。"
      ],
      "side": "全端",
      "type": "局部调整",
      "prereq": "—",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "中",
      "deadline": "12-25",
      "notes": "前端 12/22 先扫页面与广场胶囊；后端/管理端 12/24 收口报错文案、新通知与新导出报表。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "—",
        "scheduleNote": "[第1批提测] 前端 12/22 先扫页面与广场胶囊；后端/管理端 12/24 收口报错文案、新通知与新导出报表。"
      }
    },
    {
      "id": "B01",
      "stream": "3.空间重构与更名",
      "title": "我的空间导航（1.1 仅4页签）",
      "bullets": [
        "左侧菜单在「智能应用开发」与「智能应用广场」之间新增「我的空间」，默认打开「我的项目」。",
        "顶部仅展示 4 个页签：我的项目、我的作品、最近使用、我的收藏（不显示未开放页签和主页入口）。",
        "后台 ui-list 动态菜单须增量新增，严禁覆盖既有入口；仅支持 PC 端，移动端拦截至暂不支持页。"
      ],
      "side": "用户端",
      "type": "功能扩展",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "低",
      "deadline": "12-25",
      "notes": "前端 12/22 先搭导航壳子；后台 ui-list 动态菜单须增量新增，严禁覆盖既有入口，不做主页入口。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q12",
        "scheduleNote": "[第1批提测] 前端 12/22 先搭导航壳子；后台 ui-list 动态菜单须增量新增，严禁覆盖既有入口，不做主页入口。"
      }
    },
    {
      "id": "B07",
      "stream": "3.空间重构与更名",
      "title": "审核及正式上架",
      "bullets": [
        "明确拆分「审核通过」与「正式上架」状态：审核通过未上架时对外不可见，也不打首次上架标记。",
        "改版不断档：已上架作品提交新版待审或被驳回期间，其他教师从广场/收藏/最近使用仍打开在架旧版。",
        "首次正式上架成功时记录首次上架标记，后续换版或下架重上架不覆写。"
      ],
      "side": "管理端",
      "type": "功能扩展",
      "prereq": "J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "高",
      "deadline": "12-25",
      "notes": "高风险重点：12/22 先摸底现网换版存储结构，确认改版不断档方案再编码，12/25 完成联调。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q02、Q06",
        "scheduleNote": "[第1批提测] 高风险重点：12/22 先摸底现网换版存储结构，确认改版不断档方案再编码，12/25 完成联调。"
      }
    },
    {
      "id": "B02",
      "stream": "3.空间重构与更名",
      "title": "我的项目",
      "bullets": [
        "迁入「我的空间→我的项目」，列表首张卡片改为「前往智能应用开发」（无项目时保留首卡并显示暂无项目）。",
        "卡片「上架」按钮改名为「申请上架」，提交成功后提示「上架申请已提交，请等待审核」。",
        "保留搜索、编辑、删除二次确认；点击编辑/申请/删除按钮阻止事件冒泡，防误触外链。"
      ],
      "side": "用户端",
      "type": "局部调整",
      "prereq": "B01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "低",
      "deadline": "12-25",
      "notes": "12/23 前端直接迁入，点击编辑/申请/删除按钮注意阻止事件冒泡防误触外链。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q02",
        "scheduleNote": "[第1批提测] 12/23 前端直接迁入，点击编辑/申请/删除按钮注意阻止事件冒泡防误触外链。"
      }
    },
    {
      "id": "A02",
      "stream": "3.空间重构与更名",
      "title": "智能应用开发页精简",
      "bullets": [
        "移除开发页顶部全部旧页签，进入页面直接展示有权限的创作平台卡片。",
        "原项目、作品、工具、收藏入口全部迁出至「我的空间」。",
        "「其他→新建」提交成功后弹一次提示「创建成功，前往我的项目查看」，点击直达「我的空间→我的项目」并刷新。"
      ],
      "side": "用户端",
      "type": "局部调整",
      "prereq": "B01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "低",
      "deadline": "12-25",
      "notes": "前端 12/22 先去旧页签，12/23 联调创建成功后点提示直达「我的空间→我的项目」。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "—",
        "scheduleNote": "[第1批提测] 前端 12/22 先去旧页签，12/23 联调创建成功后点提示直达「我的空间→我的项目」。"
      }
    },
    {
      "id": "B03",
      "stream": "3.空间重构与更名",
      "title": "我的作品",
      "bullets": [
        "顶部提供「智能应用」「工具」「交互资源」三类切换（快切防旧请求覆盖），主动切换重置筛选。",
        "智能应用与工具沿用筛选、状态展示与下架/删除规则（已上架可下架、禁止删除）。",
        "新增只读「交互资源」列表：按主课件 1 张卡片展示（标明子课件数），支持名称搜索，仅提供「查看详情」。",
        "点「查看详情」复用完整详情页：未上架本人资源仅本人可见，保留试用与下载、隐藏收藏与分享。"
      ],
      "side": "用户端",
      "type": "功能扩展",
      "prereq": "B01、J01、B07",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "中",
      "deadline": "12-25",
      "notes": "快切防旧请求覆盖；未上架本人交互资源详情页保留试用与下载、隐藏收藏与分享。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q02",
        "scheduleNote": "[第1批提测] 快切防旧请求覆盖；未上架本人交互资源详情页保留试用与下载、隐藏收藏与分享。"
      }
    },
    {
      "id": "B08",
      "stream": "3.空间重构与更名",
      "title": "最近使用",
      "bullets": [
        "按日期倒序分组展示本人近 90 天/最多 200 条主动试用记录（同作品去重仅留最近一次），滚动加载。",
        "支持按全部/智能应用/工具/交互资源筛选和关键词搜索；空状态展示前往广场引导。",
        "卡片分工：点主体进详情(记J15)；点「再次使用→」先实时验权再试用(记J11)，已下架/撤权则拦截提示。",
        "点「...」支持移除记录（仅个人列表隐藏，不删后台 J11）；1.1 不做主页公开勾选。"
      ],
      "side": "用户端",
      "type": "新增功能",
      "prereq": "B01、J11、J01",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第1批提测",
      "complexity": "中",
      "deadline": "12-25",
      "notes": "列表不过滤已下架作品、点再次使用时实时验权拦截；移除仅隐藏个人列表不删 J11；不做公开开关。",
      "plan": {
        "start": "12-24",
        "end": "12-25",
        "days": "2",
        "relatedQ": "Q18",
        "scheduleNote": "[第1批提测] 列表不过滤已下架作品、点再次使用时实时验权拦截；移除仅隐藏个人列表不删 J11；不做公开开关。"
      }
    },
    {
      "id": "J14",
      "stream": "2.核心埋点起跑",
      "title": "下载按钮点击记录",
      "bullets": [
        "在 InteractiveCoursewareSection.vue 的 handleDownload 鉴权与文件校验通过后，点击「下载文件」即记 1 次。",
        "同时记录具体子文件ID和所属主课件组ID。",
        "用户取消保存或传输中断不回退；排除程序自动重试和按钮禁用期点击。"
      ],
      "side": "后端",
      "type": "功能扩展",
      "prereq": "J01、B06、J08",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "中",
      "deadline": "12-29",
      "notes": "前端改 InteractiveCoursewareSection.vue 的 handleDownload，排除自动重试与禁用期点击。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q03、Q06",
        "scheduleNote": "[第2批提测] 前端改 InteractiveCoursewareSection.vue 的 handleDownload，排除自动重试与禁用期点击。"
      }
    },
    {
      "id": "F05",
      "stream": "3.空间重构与更名",
      "title": "公开作品访问（沿用核对）",
      "bullets": [
        "复用现有广场与工具商店的详情、试用、下载入口，不新建页面。",
        "重点核对 3 件事：改版待审期展示在架旧版；下架/撤权旧链接服务端拦截；返回回到原来源页不跳错至我的空间。"
      ],
      "side": "用户端",
      "type": "沿用核对",
      "prereq": "B07、B06",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "低",
      "deadline": "12-29",
      "notes": "沿用核对项：12/28 集中验收 3 处边界，无漏洞零开发。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q02",
        "scheduleNote": "[第2批提测] 沿用核对项：12/28 集中验收 3 处边界，无漏洞零开发。"
      }
    },
    {
      "id": "F06",
      "stream": "3.空间重构与更名",
      "title": "广场分类与筛选",
      "bullets": [
        "保留智能应用/交互资源切换及原有关键词、标签、学段/年级/学科/版本/册次/教材筛选。",
        "排序栏支持：综合热度、活跃应用榜/热度资源榜（近30天）、最多收藏、最新发布，翻页准确不抖动。",
        "常规排序下，卡片左下角热度/收藏/评论继续读现网既有字段，切勿切到 1.1 新埋点导致存量数字归零。"
      ],
      "side": "用户端",
      "type": "功能扩展",
      "prereq": "B07",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "中",
      "deadline": "12-29",
      "notes": "常规排序卡片左下角数值必须继续读现网旧字段，切勿切到 1.1 新埋点导致存量归零。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q11",
        "scheduleNote": "[第2批提测] 常规排序卡片左下角数值必须继续读现网旧字段，切勿切到 1.1 新埋点导致存量归零。"
      }
    },
    {
      "id": "F03",
      "stream": "3.空间重构与更名",
      "title": "智能应用活跃榜（近30天）",
      "bullets": [
        "按北京时间近 30 天有效「立即试用」点击次数排序（排除作者本人、游客及 5 秒连点）。",
        "三级兜底不空榜：近 30 天试用次数↓ → 含存量的全量有效收藏数↓ → 发布时间↓；准实时更新（缓存≤5分钟）。",
        "复用全部筛选条件实时重排；支持卡片视图（TOP 1/2/3 角标）与紧凑榜单表格切换，榜单作者列仅展示纯文字不可跳转。"
      ],
      "side": "用户端",
      "type": "新增功能",
      "prereq": "F06、J11",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "高",
      "deadline": "12-29",
      "notes": "12/28~29 冲刺收口；准实时更新（缓存≤5分钟），榜单作者列仅展示纯文字不可跳转。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q11",
        "scheduleNote": "[第2批提测] 12/28~29 冲刺收口；准实时更新（缓存≤5分钟），榜单作者列仅展示纯文字不可跳转。"
      }
    },
    {
      "id": "F04",
      "stream": "3.空间重构与更名",
      "title": "交互资源热度榜（近30天）",
      "bullets": [
        "按主课件（整组课件）汇总近 30 天有效试用点击次数排名，同一课件组下多个子课件点击合并计算。",
        "三级兜底排序规则、缓存时效及卡片/榜单视图切换与 F03 保持一致。",
        "复用学段/年级/学科/版本/册次/教材筛选，每次变更筛选条件后榜单实时重新排名。"
      ],
      "side": "用户端",
      "type": "新增功能",
      "prereq": "F06、J11",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "陈佩悦",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "高",
      "deadline": "12-29",
      "notes": "与 F03 复用榜单组件与视图切换，重点验证多子课件汇总至主课件排序准确。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q11",
        "scheduleNote": "[第2批提测] 与 F03 复用榜单组件与视图切换，重点验证多子课件汇总至主课件排序准确。"
      }
    },
    {
      "id": "B04",
      "stream": "3.空间重构与更名",
      "title": "我的收藏（与B09合并开发）",
      "bullets": [
        "迁入「我的空间→我的收藏」，去掉旧版二级分类下拉，仅保留「全部/智能应用/工具/交互资源」胶囊和关键词搜索。",
        "卡片分工：点主体进详情(记J15)；点「立即使用→」直接复用现网立即试用(记J11，无弹窗)；点星星/夹名管理收藏夹。",
        "广场/详情首次点击收藏默认静默收入「默认收藏夹」；失效/下架作品禁止试用和下载，允许取消收藏。"
      ],
      "side": "用户端",
      "type": "功能扩展",
      "prereq": "B01、J13",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "中",
      "deadline": "12-29",
      "notes": "与 B09 同人合并开发；广场/详情首次收藏默认静默进默认夹，失效作品禁试用但可取消收藏。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q03",
        "scheduleNote": "[第2批提测] 与 B09 同人合并开发；广场/详情首次收藏默认静默进默认夹，失效作品禁试用但可取消收藏。"
      }
    },
    {
      "id": "B09",
      "stream": "3.空间重构与更名",
      "title": "个人收藏夹（与B04合并开发）",
      "bullets": [
        "顶部展示「全部收藏」「默认收藏夹」+ 自建夹 +「+ 新建收藏夹」；默认夹不可改名不可删除。",
        "每人最多自建 20 个夹，名称 1~20 字（先 trim 去空格），不可空、不重名、不可叫「全部收藏」。",
        "历史收藏全归默认夹；每件作品仅属 1 个夹，支持移动（不触发 J13）；删除自建夹须二次确认且夹内作品自动归回默认夹。",
        "自建夹按创建时间正序排，夹内按最近收藏倒序排；1.1 不做公开收藏夹开关。"
      ],
      "side": "用户端",
      "type": "新增功能",
      "prereq": "J13",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "高",
      "deadline": "12-29",
      "notes": "与 B04 合并开发，12/29 下班前收口；移动夹不触发 J13，1.1 不做公开收藏夹开关。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q18",
        "scheduleNote": "[第2批提测] 与 B04 合并开发，12/29 下班前收口；移动夹不触发 J13，1.1 不做公开收藏夹开关。"
      }
    },
    {
      "id": "A03",
      "stream": "3.空间重构与更名",
      "title": "各平台入口与同步提示",
      "bullets": [
        "核对 7 张平台卡片按钮：豆包工作仅「进入使用」；其他仅「新建」；其余 5 个平台保留「新建/上传/同步」。",
        "卡片和弹窗同步统一反馈：成功（含 0 变化）提示可直达「我的项目」；超时提示暂未确认、不自动重试不跳转。",
        "修复服务端缺配置仍误报成功的 Bug，缺配置/授权失败/写入失败必须明确报失败原因。"
      ],
      "side": "用户端",
      "type": "局部调整",
      "prereq": "B02",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "中",
      "deadline": "12-29",
      "notes": "后端先定位 microservice/ai-agent 缺配置误报成功分支，超时不自动重试、不自动跳转。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "Q13",
        "scheduleNote": "[第2批提测] 后端先定位 microservice/ai-agent 缺配置误报成功分支，超时不自动重试、不自动跳转。"
      }
    },
    {
      "id": "A04",
      "stream": "3.空间重构与更名",
      "title": "旧链接兼容与返回路径",
      "bullets": [
        "兼容原开发页 5 类旧链接参数（tab1~tab5）自动映射新入口，旧工具链接必须直达「我的作品→工具」。",
        "从我的空间进详情/审核页返回，保留左侧高亮及进入前的页签/筛选/关键词；从广场/工具商店进同一详情返回各自来源页。",
        "移动端访问开发页、五类旧链接或我的空间，统一拦截至暂不支持页。"
      ],
      "side": "用户端",
      "type": "局部调整",
      "prereq": "B01、B03",
      "backend": "项凯昱",
      "frontend": "陈亮衡",
      "tester": "胡佳怡",
      "status": "未开始",
      "batch": "第2批提测",
      "complexity": "中",
      "deadline": "12-29",
      "notes": "改 sidebar.vue 审核详情高亮回跳至我的空间，12/29 下班前完成 5 类旧链接全量自测。",
      "plan": {
        "start": "12-28",
        "end": "12-29",
        "days": "2",
        "relatedQ": "—",
        "scheduleNote": "[第2批提测] 改 sidebar.vue 审核详情高亮回跳至我的空间，12/29 下班前完成 5 类旧链接全量自测。"
      }
    }
  ],
  "extra": {
    "id": "A05",
    "stream": "4.回归验收",
    "title": "改版回归验收",
    "bullets": [
      "用多角色账号全量核对更名、五类旧链接、详情返回恢复筛选、PC 窄屏无溢出及移动端拦截。",
      "走通我的空间 4 页签全链路、广场双榜筛选重排及常规排序不归零、改版不断档与撤权拦截。",
      "核对埋点入库：看详情再试用恰好 1条J15+1条J11、收藏取消再收藏留首次依据、下载取消保存仍记 J14、外部跳转记 H02。"
    ],
    "side": "全端",
    "type": "联调验收",
    "prereq": "J09、A01、A04",
    "backend": "—",
    "frontend": "—",
    "tester": "陈佩悦 + 胡佳怡",
    "status": "未开始",
    "batch": "回归上线",
    "complexity": "中",
    "deadline": "12-31",
    "notes": "12/30~31 专心回归与修 Bug，逐条核对 AC 清单无 P0/P1 遗留后于 12/31 上线。",
    "plan": {
      "start": "12-30",
      "end": "12-31",
      "days": "2",
      "relatedQ": "Q01",
      "scheduleNote": "[回归上线] 12/30~31 专心回归与修 Bug，逐条核对 AC 清单无 P0/P1 遗留后于 12/31 上线。"
    }
  }
}</script>

<script>
(function () {
  var root = document.getElementById('clh');
  if (!root) return;
  var DATA;
  try {
    DATA = JSON.parse(document.getElementById('clh-data').textContent || '{}');
  } catch (error) {
    root.insertAdjacentHTML('afterbegin', '<div style="padding:14px;border:1px solid var(--red);border-radius:6px;color:var(--red)">排期数据格式有误。</div>');
    return;
  }

  var meta = DATA.meta || {};
  var tasks = DATA.tasks || [];
  var team = DATA.team || [];
  var reviews = DATA.reviews || [];
  var extra = DATA.extra || null;
  var days = DATA.days || [];
  var BATCHES = ['第1批提测', '第2批提测'];
  var state = {
    view: 'tasks',
    batch: 'all',
    level: 'all',
    query: '',
    expanded: Object.create(null)
  };
  var toastTimer = 0;

  function $(id) { return document.getElementById(id); }

  function esc(value) {
    return String(value == null ? '' : value)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function fmt(value) {
    return esc(value).replace(/`([^`]+)`/g, '<code>$1</code>');
  }

  function byId(items) {
    var map = {};
    items.forEach(function (item) { map[item.id] = item; });
    return map;
  }

  function taskHaystack(item) {
    return [
      item.id, item.title, item.stream, item.side, item.type, item.prereq,
      item.notes, item.batch, item.complexity, item.backend, item.tester
    ].concat(item.bullets || [], item.plan ? [item.plan.scheduleNote] : []).join(' ').toLowerCase();
  }

  function visibleTasks() {
    var query = state.query.trim().toLowerCase();
    return tasks.filter(function (item) {
      if (state.batch !== 'all' && item.batch !== state.batch) return false;
      if (state.level !== 'all' && item.complexity !== state.level) return false;
      if (query && taskHaystack(item).indexOf(query) === -1) return false;
      return true;
    });
  }

  function renderMeta() {
    $('clh-project-role').textContent = (meta.project || 'AI会学 1.1') + ' · ' + (meta.role || '前端负责人');
    $('clh-name').textContent = meta.name || '陈亮衡';
    $('clh-role').textContent = meta.role || '前端负责人';
    $('clh-sub').textContent = '个人任务与排期 · ' + (meta.period || '') + ' · 直接负责 ' + tasks.length + ' 项';
    var high = tasks.filter(function (item) { return item.complexity === '高'; }).length;
    $('clh-stats').innerHTML = [
      '<span class="stat"><b>' + tasks.length + '</b><span>项直接负责</span></span>',
      '<span class="stat"><b>' + team.length + '</b><span>个交付节点</span></span>',
      '<span class="stat"><b>' + reviews.length + '</b><span>项测试评审</span></span>',
      '<span class="stat risk"><b>' + high + '</b><span>项高风险</span></span>'
    ].join('');
    $('clh-tab-task-count').textContent = tasks.length;
    $('clh-tab-node-count').textContent = team.length;
    $('clh-tab-review-count').textContent = reviews.length;
    $('clh-source').textContent = '来源：' + (meta.source || '') + ' · 原件位置：' + (meta.sourcePath || '');
    $('clh-updated').textContent = '归档于 ' + (meta.updated || '');
    document.title = (meta.name || '陈亮衡') + ' · ' + (meta.project || '') + '个人任务与排期';
  }

  function renderTimeline() {
    $('clh-timeline').innerHTML = days.map(function (day) {
      var clickable = Boolean(day.action);
      var tag = clickable ? 'button' : 'div';
      var attrs = clickable
        ? ' type="button" class="day is-clickable tone-' + day.tone + (day.weekend ? ' weekend' : '') + '" data-date="' + esc(day.date) + '"'
        : ' class="day tone-' + day.tone + (day.weekend ? ' weekend' : '') + '"';
      if (clickable) attrs += ' aria-label="' + esc(day.date + ' ' + day.label + '，查看对应内容') + '"';
      return '<' + tag + attrs + '>' +
        '<span class="day-week">' + esc(day.weekday) + '</span>' +
        '<span class="day-date">' + esc(day.date.replace('-', '/')) + '</span>' +
        '<span class="day-label">' + esc(day.label) + '</span>' +
        (day.note ? '<span class="day-note">' + esc(day.note) + '</span>' : '') +
      '</' + tag + '>';
    }).join('');
    $('clh-timeline').addEventListener('click', function (event) {
      var dayEl = event.target.closest('.day.is-clickable');
      if (!dayEl) return;
      var day = days.find(function (item) { return item.date === dayEl.getAttribute('data-date'); });
      if (day && day.action) runDayAction(day.action);
    });
  }

  function renderBatchFilter() {
    var counts = { all: tasks.length };
    BATCHES.forEach(function (batch) {
      counts[batch] = tasks.filter(function (item) { return item.batch === batch; }).length;
    });
    var entries = [{ key: 'all', label: '全部' }].concat(BATCHES.map(function (batch) {
      return { key: batch, label: batch.replace('提测', '') };
    }));
    $('clh-batch-filter').innerHTML = entries.map(function (entry) {
      return '<button type="button" class="chip" data-batch="' + esc(entry.key) + '" aria-pressed="' + (state.batch === entry.key) + '">' +
        esc(entry.label) + ' <span>' + counts[entry.key] + '</span></button>';
    }).join('');
  }

  function taskHtml(item) {
    var open = Boolean(state.expanded[item.id]);
    var lvlClass = item.complexity === '高' ? 'high' : item.complexity === '中' ? 'mid' : 'low';
    var prereq = item.prereq && item.prereq !== '—'
      ? '<span class="task-dep">依赖 <b>' + esc(item.prereq) + '</b></span>'
      : '';
    var planText = item.plan && item.plan.start && item.plan.end
      ? item.plan.start + ' — ' + item.plan.end
      : '—';
    var planNote = '';
    if (item.plan && item.plan.scheduleNote && item.plan.scheduleNote !== item.notes) {
      planNote = '<div class="note-box"><b>排期明细</b>' + fmt(item.plan.scheduleNote) + '</div>';
    }
    return '<article class="task lvl-' + item.complexity.toLowerCase() + (open ? ' is-open' : '') + '" data-id="' + esc(item.id) + '">' +
      '<button type="button" class="task-toggle" aria-expanded="' + open + '" aria-controls="clh-task-body-' + esc(item.id) + '">' +
        '<span class="task-copy">' +
          '<span class="task-meta">' +
            '<span class="tid">' + esc(item.id) + '</span>' +
            '<span class="pill ' + lvlClass + '">' + esc(item.complexity) + '复杂度</span>' +
            '<span class="task-date">' + esc(item.deadline) + ' 前</span>' +
          '</span>' +
          '<span class="task-title">' + fmt(item.title) + '</span>' +
          '<span class="task-summary">' + fmt(item.notes || (item.bullets || []).join('；')) + '</span>' +
          prereq +
        '</span>' +
        '<span class="chevron" aria-hidden="true"><svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="m4 6 4 4 4-4"/></svg></span>' +
      '</button>' +
      '<div class="task-body" id="clh-task-body-' + esc(item.id) + '"' + (open ? '' : ' hidden') + '>' +
        '<div class="section-label"><span class="dot"></span>执行清单</div>' +
        '<ol class="bullet-list">' + (item.bullets || []).map(function (b) { return '<li>' + fmt(b) + '</li>'; }).join('') + '</ol>' +
        '<div class="note-box"><b>排期与交付要点</b>' + fmt(item.notes || '—') + '</div>' +
        planNote +
        '<div class="meta-grid">' +
          '<div class="meta-cell"><span>工作流</span><b>' + esc(item.stream) + '</b></div>' +
          '<div class="meta-cell"><span>所属端 / 性质</span><b>' + esc(item.side + ' · ' + item.type) + '</b></div>' +
          '<div class="meta-cell"><span>原表状态</span><b>' + esc(item.status) + '</b></div>' +
          '<div class="meta-cell"><span>后端负责人</span><b>' + esc(item.backend) + '</b></div>' +
          '<div class="meta-cell"><span>测试负责人</span><b>' + esc(item.tester) + '</b></div>' +
          '<div class="meta-cell"><span>排期明细</span><b>' + esc(planText) + '</b></div>' +
          '<div class="meta-cell"><span>必需前置</span><b>' + esc(item.prereq || '—') + '</b></div>' +
          '<div class="meta-cell"><span>提测批次</span><b>' + esc(item.batch) + '</b></div>' +
          '<div class="meta-cell"><span>截止时间</span><b>' + esc(item.deadline) + '</b></div>' +
        '</div>' +
      '</div>' +
    '</article>';
  }

  function renderTasks() {
    var list = visibleTasks();
    var html = '';
    var sections = state.batch === 'all' ? BATCHES : [state.batch];
    sections.forEach(function (batch, index) {
      var group = list.filter(function (item) { return item.batch === batch; });
      if (!group.length) return;
      var deadline = group[0].deadline;
      var batchIndex = BATCHES.indexOf(batch) + 1;
      html += '<section class="group is-batch' + batchIndex + '">' +
        '<div class="group-head">' +
          '<span class="group-index">0' + batchIndex + '</span>' +
          '<div><h2>' + esc(batch) + '</h2><p>' + esc(deadline) + ' 前 · ' + group.length + ' 项</p></div>' +
        '</div>' +
        '<div class="task-grid">' + group.map(taskHtml).join('') + '</div>' +
      '</section>';
    });
    $('clh-groups').innerHTML = html;
    $('clh-empty').hidden = list.length > 0;
    updateExpandLabel();
  }

  function updateExpandLabel() {
    var list = visibleTasks();
    var allOpen = list.length > 0 && list.every(function (item) { return Boolean(state.expanded[item.id]); });
    $('clh-expand-all').textContent = allOpen ? '收起全部' : '展开全部';
    $('clh-expand-all').hidden = list.length === 0;
  }

  function renderTeam() {
    $('clh-team-list').innerHTML = team.map(function (item, index) {
      var tone = index === 0 || index === 1 ? 'is-blue' : index === 2 ? 'is-gold' : index === 3 ? 'is-gold' : 'is-green';
      var stage = item.stage.replace(/^\d+[.、]\s*/, '');
      return '<article class="node ' + tone + '">' +
        '<div class="node-date"><b>' + esc(item.deadline) + '</b><span>' + esc(item.role) + '</span></div>' +
        '<div class="node-card">' +
          '<div class="node-card-head"><div class="node-stage">' + esc(item.stage) + '</div><div class="node-role">' + esc(item.owner) + '</div></div>' +
          '<div class="deliverable">交付物：' + esc(item.deliverable) + '</div>' +
          '<div class="node-lines">' + (item.todoLines || []).map(function (line) { return '<div class="node-line">' + fmt(line) + '</div>'; }).join('') + '</div>' +
          '<div class="node-review">评审 / 汇报对象：<b>' + esc(item.reviewer || '—') + '</b> · 原表状态：' + esc(item.status || '—') + '</div>' +
        '</div>' +
      '</article>';
    }).join('');

    if (extra) {
      $('clh-extra-wrap').innerHTML = '<div class="extra-card">' +
        '<div class="extra-tag"><span class="dot gold"></span>团队分工表明确参与 · 关联回归任务</div>' +
        '<h3>' + esc(extra.id + ' · ' + extra.title) + '</h3>' +
        '<div class="extra-note">主任务表未单列前端负责人；团队分工表「回归与上线」明确由陈亮衡配合完成 ' + esc(extra.deadline) + ' 回归与上线。</div>' +
        '<ol class="bullet-list">' + (extra.bullets || []).map(function (b) { return '<li>' + fmt(b) + '</li>'; }).join('') + '</ol>' +
        '<div class="note-box"><b>排期与交付要点</b>' + fmt(extra.notes || '—') + '</div>' +
      '</div>';
    } else {
      $('clh-extra-wrap').innerHTML = '';
    }
  }

  function renderReviews() {
    $('clh-review-list').innerHTML = reviews.map(function (item) {
      return '<article class="review">' +
        '<div class="review-date"><b>' + esc(item.deadline) + '</b><span>' + esc(item.role) + '</span></div>' +
        '<div class="review-card">' +
          '<div class="review-card-head"><div class="review-stage">' + esc(item.stage) + '</div><div class="review-owner">' + esc(item.owner) + '</div></div>' +
          '<div class="review-deliv">交付物：' + esc(item.deliverable) + '</div>' +
          '<div class="node-lines">' + (item.todoLines || []).map(function (line) { return '<div class="node-line">' + fmt(line) + '</div>'; }).join('') + '</div>' +
          '<div class="reviewer">评审对象：<b>' + esc(item.reviewer) + '</b></div>' +
        '</div>' +
      '</article>';
    }).join('');
  }

  function setView(view) {
    state.view = view;
    $('clh-view-tasks').hidden = view !== 'tasks';
    $('clh-view-nodes').hidden = view !== 'nodes';
    $('clh-view-collab').hidden = view !== 'collab';
    $('clh-tab-tasks').setAttribute('aria-selected', String(view === 'tasks'));
    $('clh-tab-nodes').setAttribute('aria-selected', String(view === 'nodes'));
    $('clh-tab-collab').setAttribute('aria-selected', String(view === 'collab'));
  }

  function scrollToTabs() {
    var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    $('clh-tabs').scrollIntoView({ behavior: reduce ? 'auto' : 'smooth', block: 'start' });
  }

  function runDayAction(action) {
    if (!action) return;
    if (action.view === 'tasks') {
      state.batch = action.batch || 'all';
      state.level = 'all';
      state.query = '';
      $('clh-level').value = 'all';
      $('clh-search').value = '';
      renderBatchFilter();
      renderTasks();
      setView('tasks');
    } else {
      setView(action.view);
    }
    scrollToTabs();
  }

  function showToast(message) {
    var toast = $('clh-toast');
    toast.textContent = message;
    toast.classList.add('show');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(function () { toast.classList.remove('show'); }, 1800);
  }

  function copyText(text) {
    function fallback() {
      var area = document.createElement('textarea');
      area.value = text;
      area.setAttribute('readonly', '');
      area.style.position = 'fixed';
      area.style.left = '-9999px';
      area.style.top = '0';
      document.body.appendChild(area);
      area.focus();
      area.select();
      var ok = false;
      try { ok = document.execCommand('copy'); } catch (error) { ok = false; }
      area.remove();
      return ok;
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).then(function () { return true; }).catch(function () { return fallback(); });
    }
    return Promise.resolve(fallback());
  }

  function taskCopyText() {
    var list = visibleTasks();
    var lines = ['陈亮衡 · AI会学 1.1 任务清单' + (list.length === tasks.length ? '（' + tasks.length + ' 项）' : '（筛选后 ' + list.length + ' 项）')];
    var sections = state.batch === 'all' ? BATCHES : [state.batch];
    sections.forEach(function (batch) {
      var group = list.filter(function (item) { return item.batch === batch; });
      if (!group.length) return;
      lines.push('');
      lines.push(batch + ' · ' + group[0].deadline + ' 前（' + group.length + ' 项）');
      group.forEach(function (item) {
        lines.push('- ' + item.id + ' ' + item.title + '（' + item.complexity + '复杂度）');
      });
    });
    return lines.join('\n');
  }

  function nodeCopyText() {
    var lines = ['陈亮衡 · AI会学 1.1 交付节点'];
    team.forEach(function (item) {
      lines.push(item.deadline + '｜' + item.stage.replace(/^\d+[.、]\s*/, '') + '｜' + item.deliverable);
    });
    if (extra) lines.push(extra.deadline + '｜' + extra.id + ' ' + extra.title + '（回归参与）');
    return lines.join('\n');
  }

  function reviewCopyText() {
    var lines = ['陈亮衡 · AI会学 1.1 测试评审'];
    reviews.forEach(function (item) {
      lines.push(item.deadline + '｜' + item.owner + '｜' + item.stage.replace(/^\d+[.、]\s*/, '') + '｜' + item.deliverable);
    });
    return lines.join('\n');
  }

  function copyCurrent(button) {
    var text = state.view === 'tasks' ? taskCopyText() : state.view === 'nodes' ? nodeCopyText() : reviewCopyText();
    copyText(text).then(function (ok) {
      showToast(ok ? '已复制当前清单' : '请按 Ctrl+C 复制');
      if (ok) {
        var label = button.querySelector('span');
        var original = label.textContent;
        label.textContent = '已复制';
        window.setTimeout(function () { label.textContent = original; }, 1400);
      } else {
        var area = $('clh-copy-area');
        area.value = text;
        $('clh-copy-modal').hidden = false;
        area.focus();
        area.select();
      }
    });
  }

  function closeCopyModal() {
    $('clh-copy-modal').hidden = true;
  }

  renderMeta();
  renderTimeline();
  renderBatchFilter();
  renderTasks();
  renderTeam();
  renderReviews();
  setView('tasks');

  $('clh-batch-filter').addEventListener('click', function (event) {
    var button = event.target.closest('button[data-batch]');
    if (!button) return;
    state.batch = button.getAttribute('data-batch');
    renderBatchFilter();
    renderTasks();
  });

  $('clh-level').addEventListener('change', function (event) {
    state.level = event.target.value;
    renderTasks();
  });

  $('clh-search').addEventListener('input', function (event) {
    state.query = event.target.value || '';
    renderTasks();
  });

  $('clh-groups').addEventListener('click', function (event) {
    var button = event.target.closest('.task-toggle');
    if (!button) return;
    var card = button.closest('.task');
    var id = card.getAttribute('data-id');
    var open = button.getAttribute('aria-expanded') !== 'true';
    state.expanded[id] = open;
    button.setAttribute('aria-expanded', String(open));
    card.classList.toggle('is-open', open);
    var body = card.querySelector('.task-body');
    if (body) body.hidden = !open;
    updateExpandLabel();
  });

  $('clh-expand-all').addEventListener('click', function () {
    var list = visibleTasks();
    var allOpen = list.length > 0 && list.every(function (item) { return Boolean(state.expanded[item.id]); });
    list.forEach(function (item) { state.expanded[item.id] = !allOpen; });
    renderTasks();
  });

  $('clh-tab-tasks').addEventListener('click', function () { setView('tasks'); });
  $('clh-tab-nodes').addEventListener('click', function () { setView('nodes'); });
  $('clh-tab-collab').addEventListener('click', function () { setView('collab'); });
  $('clh-copy').addEventListener('click', function () { copyCurrent($('clh-copy')); });
  $('clh-copy-close').addEventListener('click', closeCopyModal);
  $('clh-copy-modal').addEventListener('click', function (event) {
    if (event.target && event.target.getAttribute('data-close-copy') === '1') closeCopyModal();
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && !$('clh-copy-modal').hidden) closeCopyModal();
  });
})();
</script>
