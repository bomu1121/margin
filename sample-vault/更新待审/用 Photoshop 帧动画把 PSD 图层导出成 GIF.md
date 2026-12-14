---
id: "yn-93ccc223e8614946bf275e3b"
标题: "用 Photoshop 帧动画把 PSD 图层导出成 GIF"
类型: "技术笔记"
来源: "B站"
作者: "绥绥葭"
原始链接: "https://www.bilibili.com/video/BV1nL411j73c"
发布日期: "2021-12-18"
创建日期: "2026-12-02"
tags:
  - "领域/设计"
  - "主题/Photoshop"
  - "主题/GIF 导出"
---

# 用 Photoshop 帧动画把 PSD 图层导出成 GIF

这段素材演示的是一条完整的操作链：把 iPad Procreate 导出的 PSD 用 Photoshop 打开，借助时间轴里的帧动画，用“逐帧切换图层可见性”的办法做出三帧动画，给每帧设置不同的持续时间，最后通过“存储为Web所用格式”导出 GIF。素材全程只讲操作，没有交代 Photoshop 版本，也没有展示参数面板的细节；下文出现的按钮和菜单名称都来自讲解口述，不是画面文字。

## 1. 打开 PSD，用眼睛图标挑画面

源文件是从 iPad 的 Procreate 导出的一份 PSD，双击即可用 Photoshop 打开，图层面板里图层比较多。每个图层左侧有一个眼睛形状的图标，亮着表示该图层处于选中（可见）状态，单击就能取消。作者的操作习惯是：先把所有图层全部取消选中，需要某一帧画面时再单独打开对应的那一层——用“同时只有一层可见”来控制当前显示的内容。

这次一共用到三个图层，对应三张静态画面：第一张是眼珠停在眼睛位置；第二张眼珠下落了一点，到了脸部中间；第三张落到画面底部，小手绢也在动。后面的三帧动画就是围绕这三层来回切换。

## 2. 从窗口打开时间轴，选帧动画

时间轴面板在初始状态下是不显示的，需要在“窗口”菜单里找到“时间轴”。面板出现后提供两个选项：创建视频时间轴，或者创建帧动画。素材要做的是 GIF，所以选下面那个“创建帧动画”。

这里作者特别提醒：选完之后必须用鼠标单击“创建帧动画”这几个字，制作才会真正开始。点完之后面板里就出现第一帧。

## 3. 加帧，让每帧对上一个图层

帧面板上有加号和删除按钮，加号用来添加帧，删除按钮用来删掉多余的帧。作者保留了三帧，与前面三张静态图一一对应。

绑定图层的方式很直接：切到第一帧，把第二、第三层取消选中，只留第一层；切到第二帧，只留第二层；切到第三帧，只留第三层。三帧的图层各就各位后播放预览，就能看到动图的效果。

```html
<div style='display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px'>
 <div style='padding:12px;border:1px solid var(--line);border-radius:10px;display:flex;flex-direction:column;gap:6px'>
 <div style='font-size:13px;color:var(--ink-3)'>第 1 帧</div>
 <div style='font-size:15px;color:var(--ink)'>只留眼珠在眼睛位置的图层</div>
 <div style='font-size:15px;color:var(--ink-3);margin-top:auto;padding-top:6px;border-top:1px solid var(--line)'>0.1 秒</div>
 </div>
 <div style='padding:12px;border:1px solid var(--line);border-radius:10px;display:flex;flex-direction:column;gap:6px'>
 <div style='font-size:13px;color:var(--ink-3)'>第 2 帧</div>
 <div style='font-size:15px;color:var(--ink)'>只留眼珠到脸部中间的图层</div>
 <div style='font-size:15px;color:var(--ink-3);margin-top:auto;padding-top:6px;border-top:1px solid var(--line)'>0.2 秒</div>
 </div>
 <div style='padding:12px;border:1px solid var(--line);border-radius:10px;display:flex;flex-direction:column;gap:6px'>
 <div style='font-size:13px;color:var(--ink-3)'>第 3 帧</div>
 <div style='font-size:15px;color:var(--ink)'>只留落到画面底部、小手绢在动的图层</div>
 <div style='font-size:15px;color:var(--ink-3);margin-top:auto;padding-top:6px;border-top:1px solid var(--line)'>0.5 秒</div>
 </div>
</div>
```

## 4. 调每帧的持续时间

三帧建好直接播放，作者觉得“看着有点奇怪”，于是把三帧的持续时间改成不一样的：第一帧 0.1 秒，第二帧 0.2 秒，第三帧 0.5 秒。素材没有说明改动前的默认时长是多少。改完再播放，前两帧快速带过，最后一帧停留最久，动图就成型了。

三帧对应三个图层、时长各不相同，这套组合就是这次成品的全部参数，素材里没有出现其他调节项。

## 5. 导出成 GIF

导出前先暂停播放，然后走“文件 → 导出 → 存储为Web所用格式”。弹出对话框后作者把预览缩小了一点，方便看整体效果。

对话框里选的是 GIF 格式。图像尺寸在“像素”一栏调整：原来设的是 2400，需要改成 240 就直接在这一栏改，改完预览里的图明显变小。最后点存储，存储时可以顺手改文件名，作者改成了“一一三”，确认后即完成。

整个流程走完，五步都在同一个 PSD 里完成：选图层、建帧动画、逐帧绑图层、调时长、导出。

## 限制

- 这份素材没有可用的画面 OCR（下载视频失败，HTTP 403），所有菜单、按钮文字仅来自口述，具体写法待确认。
- Photoshop 版本未说明，素材也没有给快捷键或其他替代入口。
- 图层名的口述近似“二一、二二、二三”，实际命名素材未说明。
- 尺寸 2400 改 240、时长 0.1／0.2／0.5 秒、文件名“一一三”都是演示值，不要照用；循环次数、颜色与压缩设置、成品体积素材均未涉及。
- 作者称这段展示的是完整实际操作过程，但素材没有出现失败重试或出错处理。
