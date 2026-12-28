---
id: "vibefather-concept-08-07"
标题: "SEO、OG 与 GEO"
类型: "教程概念"
来源: "用户手动保存的本地 HTML"
原始链接: "https://vibefather.ai/zh/learn/seo-og-and-geo"
来源页面: "SEO、OG 分享卡片与 GEO（llms.txt）实战指南 · VibeFather"
创建日期: "2026-12-22"
更新日期: "2026-12-24"
tags:
  - "来源/VibeFather"
  - "模块/VibeFather学习"
  - "领域/学习"
  - "类型/教程概念"
  - "教程分类/排错、部署上线与变现"
  - "教程序号/08-07"
  - "状态/已补全"
---

# SEO、OG 分享卡片与 GEO（llms.txt）

<!-- vf-title: SEO、OG 分享卡片与 GEO（llms.txt） -->
<!-- vf-kicker: 排错、部署上线与变现 · 约 7 分钟 -->

打通搜索引擎、微信与社交分享、ChatGPT 等 AI 搜索的网站曝光底层配置

> SEO 决定你的网站能不能被 Google 和百度搜到，OG（Open Graph）决定你把链接发到微信、X 或 Slack 时能不能弹出高颜值图文卡片，而 GEO 与`llms.txt`决定 ChatGPT、Perplexity 等 AI 搜索会不会主动引用并推荐你的产品。用现代框架配齐这三层门面不到 1 小时，就能同时撬动搜索、社交裂变和 AI 推荐三大免费流量入口。

## 网站上线没人看，门面没摆对

把代码部署到域名上只是把店面装修好了，SEO、OG 和 GEO 才是帮客人找到你、愿意点进来的招牌与名片。

很多新手第一次做出自己的网站，兴冲冲买了域名、绑好 HTTPS，结果一上线就被泼了三盆冷水。

把网址甩进微信群、Slack 或 X 帖子，结果压根没有封面图，只剩一串干巴巴的灰色链接，标题还尴尬地显示着`Home`或`Create Next App`。过了一周去搜自己的品牌名，搜索结果里翻了三页都找不到影子。再去问 ChatGPT 或 Perplexity「有什么好用的工具能解决某某问题」，AI 一口气推荐了 5 个老牌产品，压根没提你。

其实你的网站功能一点问题都没有，只是漏掉了给机器看的「自我介绍」。搜索引擎、社交软件和 AI 助手在把你推给真人用户之前，全靠代码头部的一组标签和根目录的几个文本文件来认识你。这三块合在一起，就是今天要吃透的**SEO**、**OG 分享卡片**和**GEO**。

> **把网站想象成街角新开的精品咖啡店**
>
> 假设你在安静的小街上开了一家咖啡店。**SEO**就像在门口挂起清晰店招，并把准确地址、营业时间和招牌品类登记到高德地图与 Google Maps，别人一搜「附近手冲咖啡」就能顺着导航摸过来。**OG（Open Graph）**就像老客把店面链接转给朋友时，微信里立刻弹出的那张精美卡片，带封面图和一句卖点，让人 1 秒决定要不要点开。**GEO 和 \`llms.txt\`**就像你印好的一页纸「官方资料卡」，直接交给周边酒店礼宾部，当游客问「哪家咖啡最地道」时，AI 礼宾员就能准确报出你的店名并附上直达链接。

![一张网页同时撬动 Google 百度 SEO、微信 X 社交卡片 OG 与 ChatGPT AI 引擎引用 GEO 白板图](/vibefather-media/seo-geo-zh-v1.webp)

<small>配图说明：同一套内容同时吃透三路免费流量：干净 HTML 与标题抢搜索排名（SEO）、OG 封面提升转发点击、结构化文档与`llms.txt`让 AI 主动推荐你（GEO）。</small>

## 三大流量入口背后怎么运转

你刚按下发布键，或者刚把网址发进聊天框，背后其实有一群看不见的自动程序正在飞速读取你的网页源码。

真人打开网页看的是排版、配色和动画，但搜索引擎爬虫、社交平台的链接抓取器和 AI 检索机器人，看的其实是另一层更纯粹的东西，也就是 HTML 头部标签、根目录的纯文本索引，以及首屏直接吐出来的正文文字。

把这四股力量拆开看一眼，你会发现整套机制一点都不玄学，全是有迹可循的工程规范。

- **SEO 的核心底座：让搜索引擎读懂每一页**：Googlebot 和百度蜘蛛来拜访时，会先看`/robots.txt`确认哪些目录允许进入，再去读`/sitemap.xml`拿到全站所有公开页面的完整清单。进到具体页面后，爬虫重点抓取`<title>`标题（英文建议 60 字符内，中文建议 30 字内）、`<meta name="description">`摘要、`<link rel="canonical">`规范网址（防止带参数链接分散权重），以及用 JSON-LD 写的`Schema.org`结构化数据，明确告诉搜索引擎这是文章、软件产品还是问答列表。
- **OG 社交卡片：链接一发出，平台后台瞬间抓取**：当你把`https://demo.vibefather.ai`贴到 X、LinkedIn、Discord、Slack 或微信里，这些平台的服务器会立刻朝你的网址发一次轻量请求，只读 HTML 里的`og:title`、`og:description`、`og:image`和`twitter:card`（强烈建议设为`summary_large_image`，大图卡片点击率远高于小缩略图）。封面图统一按**1200×630 像素**准备 PNG 或 JPEG，并且必须填带域名的完整 HTTPS 网址，因为社交抓取器基本不跑浏览器里的 JavaScript。
- **GEO 与`llms.txt`：把网站整理成 AI 最爱引用的格式**：GEO（Generative Engine Optimization，生成式引擎优化）专门服务 ChatGPT Search、Perplexity 和 Claude 这类 AI 搜索引擎。先要在`robots.txt`里确认放行了实时检索爬虫，比如`OAI-SearchBot`、`ChatGPT-User`、`Claude-SearchBot`和`PerplexityBot`；再在网站根目录放一份纯文本 Markdown 文件`/llms.txt`，用一级标题写清网站名、用引用块写一句话定位、用二级标题列出核心页面链接和客观简介。AI 读取它时不用跟导航栏和弹窗较劲，几毫秒就能摸清全站脉络，配合正文里结论先行的摘要、对比表和 FAQ，被引用概率会高出一大截。
- **服务端渲染（SSR/SSG）：三者共同的地基**：很多小白用纯前端 React 脚手架做官网，浏览器打开看着挺好看，但右键「查看网页源代码」里只有一个空的`<div id="root"></div>`。社交抓取器和不少 AI 检索机器人都不会等你的前端代码慢慢渲染，看到空壳就直接转身走人。做公开官网、博客或文档站，我更建议直接上 Next.js 这类支持 SSR 或静态生成的框架，让服务器第一下就把完整 HTML 和标签吐出来，三个渠道一次全通。

> **别把「AI 搜索爬虫」和「模型训练爬虫」混为一谈**
>
> 很多站长担心内容被拿去训练大模型，顺手在`robots.txt`里把所有 AI 机器人一刀切全封了，结果连带着 ChatGPT 搜索和 Perplexity 的免费推荐流量也一起丢了。其实主流 AI 厂商已经把爬虫拆开了，比如 OpenAI 的`OAI-SearchBot`和`ChatGPT-User`专门负责实时搜索与引用，而`GPTBot`才用于模型训练，你可以按需放行搜索、屏蔽训练，完全不用二选一。

## 进预览台亲手改一次看看

改一个域名或标题，Google 搜索片段、社交分享卡片和给 AI 看的`llms.txt`会怎样同时联动？直接动手试最直观。

先别急着去改代码库里的配置，直接拉到下面这个**SEO / OG 社交卡片与 GEO 实时预览台**亲手调两下。看一眼同一组输入如何翻译成三种完全不同的门面，比背十遍文档都管用。

建议你按下面这 3 个动作依次点一点、改一改，重点观察右侧和下方三个卡片的实时变化：

- **动作 1：把网站域名改成你的项目域名**：在输入框里填入`demo.vibefather.ai`或者你正在做的项目域名。你会看到 Google 搜索结果顶部的网址路径、OG 社交卡片底部的来源域名，以及`llms.txt`里的每一条标准 Markdown 链接全部同步更新。
- **动作 2：把标题从「首页」改成带卖点的长短句对比**：试着先输入一个偷懒的词比如`Home`，再换成一个包含产品名和核心价值的标题，然后故意多敲几十个字。你会亲眼看到 Google 搜索标题超过安全长度后被直接截断成省略号，而精炼的 25 字以内中文标题，在搜索结果和社交大卡片上都能完整展示、一眼抓人。
- **动作 3：仔细扫一眼`llms.txt`实时预览区**：把视觉卡片和旁边的`llms.txt`对照着看。这里没有一张图片、没有一行 CSS，只有干净的一级标题、一句定位摘要和分类链接列表。正是这种零噪音的纯文本结构，让大模型和 AI 编程助手只花极少 Token 就能精准理解你的网站在做什么。

## 选型对照与直接能抄的指令

搞清每一层该配什么文件，然后把枯燥的标签活儿直接交给 AI 一次性写完，千万别自己手敲几十行 Meta。

新手最容易把这几个概念搅成一锅粥，比如以为配了`llms.txt`就不用写`sitemap.xml`，或者以为改了页面`<title>`微信卡片就会自动带图。用下面这张速查表，5 秒分清各自负责什么。

搞清楚分工之后，实际落地压根不用手动折腾。做新项目我更建议直接把表后面的指令复制进 Cursor 或 Claude Code，让 AI 一口气按生产标准配好，顺手还能自动生成一张高质感的现代编辑风 OG 封面图。

| 曝光层级 | 谁来读取 | 核心文件与标签 | 最直接的收益 |
| --- | --- | --- | --- |
| **SEO** | Google、Bing、百度爬虫 | `<title>`、`meta description`、`canonical`、`robots.txt`、`sitemap.xml` | 拿到长期稳定的免费自然搜索点击 |
| **OG 分享卡片** | 微信、X、Slack、Discord、LinkedIn | `og:title`、`og:description`、`og:image`（`1200×630`）、`twitter:card` | 链接转进社群和信息流时，点击率翻倍 |
| **GEO（\`llms.txt\`）** | ChatGPT Search、Perplexity、Claude、AI Agent | `/llms.txt`、`/llms-full.txt`、搜索爬虫放行规则、结论先行排版 | 让 AI 助手精准看懂产品并在回答里附上来源链接 |
| **结构化数据** | 搜索引擎富媒体与 AI 实体解析器 | JSON-LD（`WebSite`、`SoftwareApplication`、`Article`、`FAQPage`） | 明确产品类型、问答与价格事实，提升收录信任度 |

```vf-prompt 一键配齐 Next.js 的 SEO、OG 卡片与 GEO（llms.txt） | 复制即用 | 复制提示词
请帮我为部署在 https://demo.vibefather.ai 的 Next.js App Router 项目补齐完整的 SEO、OG 社交卡片和 GEO 配置：
1. 在 app/layout.tsx 中设置 metadataBase、title.template（'%s | Demo Studio'）、90-140 字中文描述、canonical 规范链接、openGraph（1200x630 PNG）和 twitter.card = 'summary_large_image'。
2. 使用 next/og 的 ImageResponse 编写 app/opengraph-image.tsx，设计成克制清爽的现代杂志风：暖纸白（#FAF8F5）背景、深炭黑（#1C1917）大标题、苔藓绿（#2F5D50）品牌角标。
3. 创建 app/robots.ts（放行公开页面以及 OAI-SearchBot、ChatGPT-User、Claude-SearchBot、PerplexityBot，屏蔽 /api/ 和 /admin/）以及动态 app/sitemap.ts。
4. 在 public/llms.txt 按 llmstxt.org 的标准写一份纯文本 Markdown 索引，包含一级标题网站名、一行核心简介和按模块分组的重点页面链接。
5. 确保所有 Meta 标签和 JSON-LD 都直接输出在服务端渲染的 HTML 里，不依赖前端 JavaScript 加载。
```

粘贴前把 https://demo.vibefather.ai 和品牌文案替换成你自己的正式域名与产品简介即可。

## 新手最容易踩的 4 个翻车坑

这几类问题在本地写代码时压根不报红，只有真正把链接发给朋友或者等收录时才会默默翻车。

我见过太多产品功能做得特别扎实，偏偏倒在上线前的这几个小细节上。下面 4 个高频翻车现场你提前扫一遍，遇到时直接把对应的那句修复指令发给 AI 就行。

- **发到微信或 X 上没封面图，或者图裂了 -> 写了相对路径或用了冷门格式**：很多人随手给`og:image`填了个`/og.png`，又忘了在 Next.js 里配`metadataBase`，社交平台的服务器拿到半截路径根本抓不到图。还有人导出成 SVG 或者 6 MB 的超大 PNG，微信和 X 会直接悄悄丢弃。**发给 AI 的一句话修法**：`把 metadataBase 设为 https://demo.vibefather.ai，确保 og:image 输出完整 HTTPS 绝对路径，图片压缩为 1200x630 且小于 400 KB 的 PNG。`
- **明明改了标题和封面图，分享出去还是旧卡片 -> 社交平台强缓存没刷新**：X、LinkedIn、Slack 和微信为了省带宽，会把抓过的 OG 卡片缓存好几天。哪怕你已经把新图覆盖部署上去了，只要图片 URL 没变，聊天气泡里依然死死显示旧版本。**发给 AI 的一句话修法**：`给 metadata 里的 og:image 链接加上版本号参数 ?v=2 强制破缓存，并列出最终渲染出来的 og 标签供我核对。`
- **全站每个页面搜出来都是同一行标题 -> 只配了根布局，忘了给子页面单独写**：只在`layout.tsx`里写了一套通用标题，结果首页、博客页、文档页、定价页全顶着一模一样的`<title>`和描述，甚至残留着脚手架默认的英文标题，搜索引擎会直接判定重复页面而不给排名。**发给 AI 的一句话修法**：`扫描所有公开页面的 page.tsx，为每个路由单独补充不重复的 title、description 和 canonical 规范网址。`
- **Google 收录空白，AI 助手说读不到你的站 -> 纯前端渲染或测试规则误伤爬虫**：纯客户端 SPA 吐给爬虫的是空壳 HTML，或者上线时不小心把防爬规则调得太激进，把`OAI-SearchBot`、`PerplexityBot`和正常搜索爬虫一起拦在门外。**发给 AI 的一句话修法**：`把公开官网和内容页改为服务端渲染或静态导出，确保用 curl 请求就能看到完整正文和 Meta 标签，并检查 robots.txt 已放行主流搜索与 AI 检索爬虫。`

> **上线前必查的致命防坑底线**
>
> 正式对外发布前，一定亲自打开自己域名的`/robots.txt`，再右键查看首页源代码，确认里面**绝对没有残留测试环境的 \`noindex\` 标签或 \`Disallow: /\`**。只要漏删这一行，整个网站会在搜索引擎和 AI 搜索里彻底隐身好几周，推广发得再猛也白忙活。

## 上线前 5 分钟自查清单

前期别在冷门黑科技上耗精力，先把上线第一天必做的 80 分打扎实，等页面变多再逐步加码。

新手前期压根不用买昂贵的 SEO 付费工具，也别去迷信各种「堆关键词密度的偏方」。把精力拆成上线首日必做和内容成长后再补两档，节奏最稳。

如果你本身就打算用 VibeFather 的精品官网模板、Bento Grid 落地页或产品文档模板起步，这些模板天生就把语义化标题、元数据插槽和克制耐看的版式铺好了，你只需要换上自己的文案和封面图就能直接上线。

- **上线首日必做（20 分钟搞定）**：给首页和每个核心公开页配好独立`<title>`和`<meta name="description">`，准备好`1200×630`PNG 格式的 OG 封面图并开启`summary_large_image`，确认`/robots.txt`、`/sitemap.xml`和`/llms.txt`全部能正常打开且返回 200 状态码，再把链接发给自己微信小号或测试群实测一次预览卡片。
- **页面超过 10 篇后再加码**：利用`opengraph-image.tsx`给每篇文章或模板自动生成带独立标题的动态 OG 卡片，按页面类型补齐 JSON-LD（比如`Article`和`FAQPage`），文档站再额外生成一份合并全文的`/llms-full.txt`，并把`sitemap.xml`提交到 Google Search Console 和 Bing Webmaster Tools 加速收录。
- **同时讨好搜索和 AI 的写内容心法**：每个核心页面开头两句话直接亮出结论，讲产品功能时多给具体数字、适用场景和选型对比表，文末放 4 到 5 个用户真会问的 FAQ。说人话、给干货，无论传统搜索还是大模型引擎，最终偏爱的永远是信息密度高、能直接拿来引用的页面。

## 记住这几条就够用了

- 把 SEO、OG 和 GEO 当成网站的三块门面，搜索爬虫看标题和站点地图，社交软件看 1200×630 的 OG 卡片，AI 搜索看干净 HTML 和 \`llms.txt\`。
- 面向公开流量的官网、教程和文档页尽量用 SSR 或静态生成，确保爬虫和社交抓取器第一下就能读到完整文案与标签。
- 配置 \`og:image\` 务必用带域名的完整 HTTPS 地址和 PNG/JPEG 格式，换图不生效时在链接后加 \`?v=2\` 即可快速破除平台缓存。
- 在 \`robots.txt\` 里大方放行 \`OAI-SearchBot\`、\`Claude-SearchBot\` 和 \`PerplexityBot\`，配合结论先行的清晰正文，才能稳稳接住 AI 搜索推荐流量。

## Pro 实战速用包

省下约 2.5 小时元数据排错与上线返工。

### 上线即用的 SEO、OG 与 GEO（llms.txt）全套配置包

一条生产级指令让 AI 扫描全站路由，一次性配齐独立元数据、1200x630 高质感 OG 封面、JSON-LD、robots.ts、sitemap.ts 与 llms.txt。

```vf-prompt ✓ Pro 会员已解锁 · 可直接复制给 AI 执行 | | 复制完整指令
角色：精通 Next.js App Router、SEO、Open Graph 与 GEO 的资深全栈增长工程师。
目标：为部署在 [正式域名] 的项目 [网站名称] 一次性补齐搜索、社交分享与 AI 检索全套配置。
项目背景：核心价值是 [核心卖点]，重点公开页面包括 [重点页面路径]，示例域名统一参考 https://demo.vibefather.ai。
步骤 1（全局元数据）：在 app/layout.tsx 中设置 metadataBase 为 new URL('[正式域名]')，配置 title.default 与 title.template（'%s | [网站名称]'），并撰写 90-140 字精准描述。
步骤 2（独立页面配置）：逐一检查 [重点页面路径] 下的公开页面，为每个页面生成不重复的 title、description 与 alternates.canonical，杜绝全站复用同一套文案。
步骤 3（OG 与社交卡片）：完整配置 openGraph（type、url、siteName 与 1200x630 绝对路径 PNG 图片），并将 twitter.card 设为 'summary_large_image'。
步骤 4（高质感封面图）：用 next/og 的 ImageResponse 编写 app/opengraph-image.tsx，输出 1200x630 图片，采用暖纸白（#FAF8F5）底色、深炭黑（#1C1917）标题与苔藓绿（#2F5D50）点缀。
步骤 5（精细爬虫规则）：创建 app/robots.ts，放行公开页面、屏蔽 '/api/' 与 '/admin/'、声明 sitemap 地址，并明确放行 OAI-SearchBot、ChatGPT-User、Claude-SearchBot 与 PerplexityBot。
步骤 6（动态站点地图）：创建 app/sitemap.ts，自动汇总所有静态页与动态详情页的规范网址和更新时间。
步骤 7（结构化数据）：在服务端渲染的 HTML 中注入合法的 Schema.org JSON-LD（首页用 WebSite + SoftwareApplication，内容页用 Article 或 FAQPage）。
步骤 8（GEO 目录文件）：在 public/llms.txt 按 llmstxt.org 标准编写 Markdown，包含一级标题网站名、一行引用摘要，以及按二级标题分组的核心链接与客观说明。
步骤 9（结论先行体检）：检查首页和核心页首屏 150 字，确保无需点击交互即可在纯 HTML 里读懂产品定位、目标人群与核心功能。
硬性红线：
- 禁止给 og:image 填相对路径或漏写 metadataBase。
- 禁止把测试环境的 noindex 或 Disallow: / 带到正式上线环境。
- 禁止给 OG 卡片使用蓝紫霓虹发光渐变，也不要拿 SVG 或 WebP 当主封面图。
- 禁止残留 'Create Next App' 等脚手架默认字样或具体日历年份。
上线验收清单：
1. 查看首页和任一详情页的网页源代码，确认 <title>、<meta name="description">、<link rel="canonical">、og:image 与 JSON-LD 全部直接出现在原始 HTML 中。
2. 逐一访问 /robots.txt、/sitemap.xml、/opengraph-image 与 /llms.txt，确认全部返回 HTTP 200 且内容无误。
```

```vf-command 配套模板命令（本次只记录原文，没有执行） | 复制命令
npx vibefather add template-library-landing-page
```

## 常见问题

### 完全不会写代码，也能自己配好 SEO、OG 卡片和 `llms.txt` 吗？

> 完全可以。如今 Next.js 这类框架已经把元数据做成了非常规整的配置项，`llms.txt`本质上更是纯文本 Markdown 文件。你只要把本篇里的结构化提示词贴给 Cursor、Claude Code 或 Lovable，填上自己的域名和产品卖点，生成完后在浏览器里依次打开`/robots.txt`、`/sitemap.xml`和`/llms.txt`检查能正常显示就大功告成了。

### SEO 和 GEO 到底有什么区别，做了 GEO 还要做 SEO 吗？

> SEO 帮你把网页排到 Google、Bing 和百度的传统搜索结果前排，靠用户点链接进来；GEO（生成式引擎优化）则是把网站整理得更利于 ChatGPT、Perplexity 和 Claude 理解，让 AI 在回答问题时直接引用并推荐你。两者绝对要一起做，因为主流 AI 搜索底层依然高度依赖传统搜索引擎的索引、抓取权限和站点权威度。

### 为什么我把链接发到微信或 X 上，封面图还是不显示或者一直是旧图？

> 十有八九踩中了两个原因之一：要么`og:image`填了没带域名的相对路径（或者用了 SVG 等冷门格式），要么社交平台把旧预览死死缓存住了。先右键查看网页源代码，确认`og:image`是完整的`https://`网址且指向`1200×630`的 PNG 或 JPEG，再把图片链接后面加上`?v=2`换个新地址重新分享测试即可。

### 在根目录放了 `llms.txt` 之后，ChatGPT 和 Perplexity 就会立刻推荐我的网站吗？

> 不会一放上去就立刻刷屏推荐。你可以把`llms.txt`理解成一张给 AI 看的「快速目录卡」，它能大幅降低 AI 检索工具读懂你网站的门槛，省去翻找和误读的成本。想真正高频被 AI 引用，核心还是你的页面本身有扎实、原创、客观的干货内容，并且公开 HTML 可正常抓取、全网有真实讨论提及。

### 为了做 GEO 放行 AI 爬虫，会不会顺带把内容白送去训练大模型？

> 不用担心会被捆绑。目前主流 AI 厂商已经把「实时搜索引用爬虫」和「底层模型训练爬虫」拆分成了不同的标识。你可以在`robots.txt`里明确放行`OAI-SearchBot`、`ChatGPT-User`、`Claude-SearchBot`和`PerplexityBot`来承接 AI 搜索流量，同时按需屏蔽专门负责训练的`GPTBot`。

## 顺便把这些关联概念也搞明白

- [[Next.js 与 SSR / SSG]]
- [[域名、DNS、HTTPS 与 CDN]]
- [[给 AI 看的 Markdown]]
- [[交互式科普图解]]
