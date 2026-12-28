<script setup lang="ts">
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  watch,
} from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  ArrowLeft,
  BookMarked,
  Check,
  ChevronRight,
  Highlighter,
  List,
  MessageSquareText,
  MoreHorizontal,
  Trash2,
  X,
} from 'lucide-vue-next'

import { parseNote, type ParsedNote } from '../../lib/markdown'
import { buildHtmlNoteDoc } from '../../lib/htmlNote'
import { useModalDialog } from '../../lib/modalDialog'
import type { AnnotationSegment } from '../../types'
import {
  ANNOTATION_COLORS,
  ANNOTATION_STYLES,
  normalizeAnnotationColor,
  normalizeAnnotationStyle,
  type AnnotationStyle,
} from '../../lib/annotationStyle'
import MobileNoteBlock from '../components/MobileNoteBlock.vue'
import {
  annotationsForNote,
  createAnnotation,
  editAnnotation,
  mobileRuntime,
  noteById,
  removeAnnotation,
} from '../runtime'
import type { MobileAnnotation } from '../types'

type SheetMode = '' | 'annotations' | 'annotation' | 'toc'
type DraftMode = 'create' | 'edit'

const route = useRoute()
const router = useRouter()
const readerRoot = ref<HTMLElement | null>(null)
const readerScroll = ref<HTMLElement | null>(null)
const sheetMode = ref<SheetMode>('')
const draftMode = ref<DraftMode>('create')
const draftId = ref('')
const draftBody = ref('')
const draftColor = ref('gold')
const draftStyle = ref<AnnotationStyle>('underline')
const pendingSegments = ref<AnnotationSegment[]>([])
const pendingQuote = ref('')
const pendingBlockId = ref('')
const selectionToolbar = ref(false)
const toolbarStyle = ref<Record<string, string>>({})
const saving = ref(false)
const saveMessage = ref('')
const showMore = ref(false)
const scrollProgress = ref(0)
let selectionTimer = 0
let scrollSaveTimer = 0

const note = computed(() => noteById(String(route.params.id ?? '')))
const annotations = computed(() => note.value ? annotationsForNote(note.value.id) : [])
const htmlNote = computed(() =>
  Boolean(note.value?.tags.some((tag) => ['格式/html', 'html-note', 'html笔记'].includes(tag.toLowerCase()))),
)
const htmlDoc = computed(() => note.value && htmlNote.value ? buildHtmlNoteDoc(note.value.body) : '')

const noteTitles = computed(() => new Map(
  mobileRuntime.notes.map((item) => [item.title.replace(/\s+/g, '').toLowerCase(), item]),
))

const parsed = computed<ParsedNote | null>(() => {
  if (!note.value || htmlNote.value) return null
  return parseNote(note.value.body, (title) =>
    noteTitles.value.get(title.replace(/\s+/g, '').toLowerCase()) ?? null,
  )
})

const tocItems = computed(() =>
  parsed.value?.sections
    .map((section, index) => ({ title: section.heading, index }))
    .filter((item) => Boolean(item.title)) ?? [],
)

const currentDraftAnnotation = computed(() =>
  annotations.value.find((item) => item.id === draftId.value) ?? null,
)

function formatDate(value: string): string {
  return value || '日期未记'
}

function shortTag(tag: string): string {
  return tag.includes('/') ? tag.split('/').pop() ?? tag : tag
}

function pad(index: number): string {
  return String(index + 1).padStart(2, '0')
}

function closeSheets(): void {
  sheetMode.value = ''
  saveMessage.value = ''
}

const { dialogRef: sheetRef, onDialogKeydown: onSheetKeydown } = useModalDialog({
  open: () => Boolean(sheetMode.value),
  close: closeSheets,
  canClose: () => !saving.value,
  initialFocus: () =>
    sheetMode.value === 'annotation'
      ? sheetRef.value?.querySelector<HTMLTextAreaElement>('textarea') ?? null
      : sheetRef.value?.querySelector<HTMLButtonElement>('.mobile-sheet-handle') ?? null,
})

function openAnnotation(annotation: MobileAnnotation): void {
  draftMode.value = 'edit'
  draftId.value = annotation.id
  draftBody.value = annotation.body
  draftColor.value = normalizeAnnotationColor(annotation.color)
  draftStyle.value = normalizeAnnotationStyle(annotation.style)
  pendingSegments.value = []
  pendingQuote.value = annotation.quote
  pendingBlockId.value = annotation.blockId
  selectionToolbar.value = false
  sheetMode.value = 'annotation'
}

function openComposer(): void {
  if (!pendingSegments.value.length) return
  draftMode.value = 'create'
  draftId.value = ''
  draftBody.value = ''
  draftColor.value = 'gold'
  draftStyle.value = 'underline'
  selectionToolbar.value = false
  window.getSelection()?.removeAllRanges()
  sheetMode.value = 'annotation'
  void nextTick(paintHighlights)
}

function clearSelectionState(): void {
  window.getSelection()?.removeAllRanges()
  pendingSegments.value = []
  pendingQuote.value = ''
  pendingBlockId.value = ''
  selectionToolbar.value = false
  paintHighlights()
}

function blockElement(blockId: string): HTMLElement | null {
  return readerRoot.value?.querySelector<HTMLElement>(`[data-block="${CSS.escape(blockId)}"]`) ?? null
}

function offsetInBlock(block: HTMLElement, container: Node, offset: number): number {
  let total = 0
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT)
  let node: Node | null
  while ((node = walker.nextNode())) {
    if (node === container) return total + offset
    if (node.contains(container)) return total
    total += (node.textContent ?? '').length
  }
  return total
}

function segmentsFromRange(range: Range): AnnotationSegment[] {
  const root = readerRoot.value
  if (!root) return []
  const output: AnnotationSegment[] = []
  for (const block of root.querySelectorAll<HTMLElement>('[data-block]')) {
    if (!range.intersectsNode(block)) continue
    const text = block.textContent ?? ''
    const inside = document.createRange()
    inside.selectNodeContents(block)
    const start = range.compareBoundaryPoints(Range.START_TO_START, inside) <= 0
      ? 0
      : offsetInBlock(block, range.startContainer, range.startOffset)
    const end = range.compareBoundaryPoints(Range.END_TO_END, inside) >= 0
      ? text.length
      : offsetInBlock(block, range.endContainer, range.endOffset)
    if (end > start) output.push({ blockId: block.dataset.block ?? '', start, end })
  }
  return output
}

function captureSelection(): void {
  if (htmlNote.value || sheetMode.value === 'annotation') return
  const root = readerRoot.value
  const selection = window.getSelection()
  if (!root || !selection || selection.isCollapsed || !selection.rangeCount) {
    if (!pendingSegments.value.length) selectionToolbar.value = false
    return
  }
  const range = selection.getRangeAt(0)
  if (!root.contains(range.commonAncestorContainer)) return
  const startElement = range.startContainer.nodeType === Node.TEXT_NODE
    ? range.startContainer.parentElement
    : range.startContainer as HTMLElement
  const endElement = range.endContainer.nodeType === Node.TEXT_NODE
    ? range.endContainer.parentElement
    : range.endContainer as HTMLElement
  if (!startElement?.closest('[data-block]') || !endElement?.closest('[data-block]')) return
  const segments = segmentsFromRange(range)
  const quote = range.toString().replace(/\s+/g, ' ').trim()
  if (!segments.length || !quote) return
  pendingSegments.value = segments
  pendingQuote.value = quote
  pendingBlockId.value = segments[0].blockId
  draftColor.value = 'gold'
  draftStyle.value = 'underline'
  const rect = range.getBoundingClientRect()
  const width = Math.min(340, window.innerWidth - 16)
  const left = Math.min(
    Math.max(12, rect.left + rect.width / 2 - width / 2),
    window.innerWidth - width - 12,
  )
  const top = rect.top > 72 ? rect.top - 54 : Math.min(rect.bottom + 10, window.innerHeight - 120)
  toolbarStyle.value = {
    left: `${left}px`,
    top: `${top}px`,
    width: `${width}px`,
  }
  selectionToolbar.value = true
}

let selectionFrame = 0
function scheduleCapture(): void {
  window.clearTimeout(selectionTimer)
  window.cancelAnimationFrame(selectionFrame)
  selectionFrame = window.requestAnimationFrame(() => {
    selectionTimer = window.setTimeout(captureSelection, 90)
  })
}

function unwrapMarks(): void {
  const parents = new Set<Node>()
  for (const mark of readerRoot.value?.querySelectorAll<HTMLElement>('.mobile-highlight, .mobile-pending-highlight') ?? []) {
    const parent = mark.parentNode
    if (!parent) continue
    while (mark.firstChild) parent.insertBefore(mark.firstChild, mark)
    parent.removeChild(mark)
    parents.add(parent)
  }
  for (const parent of parents) parent.normalize()
}

function wrapSegment(
  segment: AnnotationSegment,
  className: 'mobile-highlight' | 'mobile-pending-highlight',
  annotationId = '',
  color = 'gold',
  style: AnnotationStyle = 'underline',
): void {
  const block = blockElement(segment.blockId)
  if (!block) return
  const start = Math.max(0, segment.start)
  const end = Math.max(start, segment.end)
  if (end <= start) return
  const textNodes: Array<{ node: Text; start: number; end: number }> = []
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT)
  let cursor = 0
  let node: Node | null
  while ((node = walker.nextNode())) {
    const text = node as Text
    const nodeStart = cursor
    const nodeEnd = cursor + text.data.length
    if (nodeEnd > start && nodeStart < end) {
      textNodes.push({
        node: text,
        start: Math.max(0, start - nodeStart),
        end: Math.min(text.data.length, end - nodeStart),
      })
    }
    cursor = nodeEnd
  }
  for (const item of textNodes.reverse()) {
    let target = item.node
    if (item.start > 0) target = target.splitText(item.start)
    if (item.end - item.start < target.data.length) target.splitText(item.end - item.start)
    const mark = document.createElement('mark')
    mark.className = `${className} is-${normalizeAnnotationColor(color)} is-style-${style}`
    if (annotationId) mark.dataset.anno = annotationId
    target.parentNode?.insertBefore(mark, target)
    mark.appendChild(target)
  }
}

function paintHighlights(): void {
  unwrapMarks()
  if (htmlNote.value || !readerRoot.value) return
  for (const annotation of annotations.value) {
    const segments = annotation.segments.length
      ? annotation.segments
      : [{
          blockId: annotation.blockId,
          start: 0,
          end: blockElement(annotation.blockId)?.textContent?.length ?? 0,
        }]
    for (const segment of segments) {
      wrapSegment(segment, 'mobile-highlight', annotation.id, annotation.color, annotation.style)
    }
  }
  for (const segment of pendingSegments.value) {
    wrapSegment(segment, 'mobile-pending-highlight', '', draftColor.value, draftStyle.value)
  }
}

async function quickHighlight(color: string, style: AnnotationStyle = draftStyle.value): Promise<void> {
  if (!note.value || !pendingSegments.value.length) return
  saving.value = true
  saveMessage.value = ''
  try {
    await createAnnotation({
      noteId: note.value.id,
      blockId: pendingBlockId.value,
      quote: pendingQuote.value,
      body: '',
      color,
      style,
      segments: pendingSegments.value,
    })
    clearSelectionState()
    await nextTick(paintHighlights)
  } catch (error) {
    console.error(
      'quick highlight failed',
      error instanceof Error ? `${error.name}: ${error.message}\n${error.stack ?? ''}` : String(error),
    )
    saveMessage.value = error instanceof Error ? error.message : String(error)
  } finally {
    saving.value = false
  }
}

async function saveDraft(): Promise<void> {
  if (!note.value) return
  saving.value = true
  saveMessage.value = ''
  try {
    if (draftMode.value === 'edit' && draftId.value) {
      await editAnnotation(draftId.value, {
        body: draftBody.value,
        color: draftColor.value,
        style: draftStyle.value,
      })
    } else {
      await createAnnotation({
        noteId: note.value.id,
        blockId: pendingBlockId.value,
        quote: pendingQuote.value,
        body: draftBody.value,
        color: draftColor.value,
        style: draftStyle.value,
        segments: pendingSegments.value,
      })
    }
    pendingSegments.value = []
    pendingQuote.value = ''
    pendingBlockId.value = ''
    sheetMode.value = ''
    saveMessage.value = '已保存'
    await nextTick(paintHighlights)
  } catch (error) {
    saveMessage.value = error instanceof Error ? error.message : String(error)
  } finally {
    saving.value = false
  }
}

async function deleteDraft(): Promise<void> {
  if (!draftId.value) return
  saving.value = true
  try {
    await removeAnnotation(draftId.value)
    sheetMode.value = ''
    draftId.value = ''
    await nextTick(paintHighlights)
  } catch (error) {
    saveMessage.value = error instanceof Error ? error.message : String(error)
  } finally {
    saving.value = false
  }
}

function onReaderClick(event: MouseEvent): void {
  const link = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[href]')
  if (link) {
    const href = link.getAttribute('href') ?? ''
    if (href.startsWith('#/note/')) {
      event.preventDefault()
      void router.push(href.slice(1))
      return
    }
    if (/^https?:\/\//i.test(href)) return
  }
  const mark = (event.target as Element | null)?.closest<HTMLElement>('.mobile-highlight')
  const id = mark?.dataset.anno
  if (!id) return
  const annotation = annotations.value.find((item) => item.id === id)
  if (annotation) openAnnotation(annotation)
}

function locateAnnotation(annotation: MobileAnnotation): void {
  closeSheets()
  const first = annotation.segments[0]
  const mark = readerRoot.value?.querySelector<HTMLElement>(
    `.mobile-highlight[data-anno="${CSS.escape(annotation.id)}"]`,
  )
  const target = mark ?? (first ? blockElement(first.blockId) : blockElement(annotation.blockId))
  target?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

function scrollToSection(index: number): void {
  const section = readerRoot.value?.querySelector<HTMLElement>(`[data-section="${index}"]`)
  section?.scrollIntoView({ block: 'start', behavior: 'smooth' })
  closeSheets()
}

function onScroll(): void {
  const scroller = readerScroll.value
  const id = note.value?.id
  if (!scroller || !id) return
  const max = Math.max(1, scroller.scrollHeight - scroller.clientHeight)
  scrollProgress.value = Math.min(1, scroller.scrollTop / max)
  window.clearTimeout(scrollSaveTimer)
  scrollSaveTimer = window.setTimeout(() => {
    localStorage.setItem(`wensu.mobile.position.${id}`, String(scroller.scrollTop))
    localStorage.setItem('wensu.mobile.last-note', id)
  }, 160)
}

async function restorePosition(): Promise<void> {
  await nextTick()
  const id = note.value?.id
  const scroller = readerScroll.value
  if (!id || !scroller) return
  const stored = Number(localStorage.getItem(`wensu.mobile.position.${id}`) || 0)
  if (Number.isFinite(stored) && stored > 0) scroller.scrollTop = stored
  window.setTimeout(() => {
    if (readerScroll.value && Number(localStorage.getItem(`wensu.mobile.position.${id}`) || 0) <= 0) {
      readerScroll.value.scrollTop = 0
    }
  }, 80)
}

watch(
  () => note.value?.id,
  () => {
    pendingSegments.value = []
    pendingQuote.value = ''
    pendingBlockId.value = ''
    selectionToolbar.value = false
    sheetMode.value = ''
    showMore.value = false
    scrollProgress.value = 0
    void restorePosition()
    void nextTick(paintHighlights)
  },
  { immediate: true },
)

watch(annotations, () => {
  void nextTick(paintHighlights)
}, { deep: true })

onMounted(() => {
  document.addEventListener('selectionchange', scheduleCapture)
  void restorePosition()
  void nextTick(paintHighlights)
})

onBeforeUnmount(() => {
  document.removeEventListener('selectionchange', scheduleCapture)
  window.clearTimeout(selectionTimer)
  window.clearTimeout(scrollSaveTimer)
  window.cancelAnimationFrame(selectionFrame)
})
</script>

<template>
  <main class="reader-page">
    <header class="reader-head">
      <button type="button" class="reader-icon-button" aria-label="返回笔记列表" @click="router.push('/')">
        <ArrowLeft :size="20" />
      </button>
      <div class="reader-head-copy">
        <span>{{ note?.tags[0] ? shortTag(note.tags[0]) : '阅读' }}</span>
        <b>{{ note?.title || '笔记' }}</b>
      </div>
      <button
        type="button"
        class="reader-icon-button annotation-count"
        :aria-label="`查看 ${annotations.length} 条标注`"
        @click="sheetMode = 'annotations'"
      >
        <BookMarked :size="19" />
        <span v-if="annotations.length">{{ annotations.length }}</span>
      </button>
      <div class="reader-more-wrap">
        <button type="button" class="reader-icon-button" aria-label="更多" @click="showMore = !showMore">
          <MoreHorizontal :size="20" />
        </button>
        <div v-if="showMore" class="mobile-popover reader-more-menu">
          <button type="button" @click="sheetMode = 'toc'; showMore = false">
            <List :size="15" />目录
          </button>
          <button type="button" @click="sheetMode = 'annotations'; showMore = false">
            <MessageSquareText :size="15" />全部标注
          </button>
        </div>
      </div>
      <i class="reader-progress" :style="{ transform: `scaleX(${scrollProgress})` }" aria-hidden="true" />
    </header>

    <div v-if="note" ref="readerScroll" class="reader-scroll" @scroll.passive="onScroll">
      <article v-if="htmlNote" class="reader-html">
        <iframe
          :key="note.id"
          :srcdoc="htmlDoc"
          :title="note.title"
          sandbox="allow-scripts"
          referrerpolicy="no-referrer"
        />
      </article>

      <article v-else-if="parsed" ref="readerRoot" class="mobile-reader" @click="onReaderClick">
        <header class="reader-title-block">
          <div class="reader-eyebrow">
            <span>{{ note.tags[0] ? shortTag(note.tags[0]) : '笔记' }}</span>
            <time>{{ formatDate(note.date || note.published) }}</time>
          </div>
          <h1>{{ note.title }}</h1>
          <div class="reader-byline">
            <span>{{ note.chars.toLocaleString('zh-CN') }} 字</span>
            <span v-if="note.author">{{ note.author }}</span>
            <span v-if="annotations.length">{{ annotations.length }} 条标注</span>
          </div>
          <div v-if="note.tags.length" class="reader-tags">
            <span v-for="tag in note.tags.slice(0, 4)" :key="tag">{{ shortTag(tag) }}</span>
          </div>
        </header>

        <section v-if="parsed.summary.length" class="reader-summary">
          <div class="reader-section-label">
            <span>速览</span>
            <small>{{ parsed.summary.length }} 条</small>
          </div>
          <ol>
            <li v-for="(block, index) in parsed.summary" :key="block.id">
              <span>{{ pad(index) }}</span>
              <MobileNoteBlock :block="block" />
            </li>
          </ol>
        </section>

        <div v-if="parsed.lead.length" class="reader-lead">
          <MobileNoteBlock v-for="block in parsed.lead" :key="block.id" :block="block" />
        </div>

        <section
          v-for="(section, index) in parsed.sections"
          :key="`${section.heading}-${index}`"
          class="reader-section"
          :data-section="index"
        >
          <div v-if="section.heading" class="reader-section-heading">
            <span>{{ pad(index) }}</span>
            <h2>{{ section.heading }}</h2>
          </div>
          <MobileNoteBlock v-for="block in section.blocks" :key="block.id" :block="block" />
        </section>

        <section v-if="parsed.glossary.length" class="reader-glossary">
          <div class="reader-section-label">
            <span>速查</span>
            <small>{{ parsed.glossary.length }} 条</small>
          </div>
          <div v-for="item in parsed.glossary" :key="item.block.id" class="reader-glossary-row">
            <b>{{ item.term }}</b>
            <span>{{ item.desc }}</span>
          </div>
        </section>
      </article>
      <div class="reader-end">
        <span>文溯</span>
        <small>已读到这里</small>
      </div>
    </div>

    <section v-else class="reader-missing">
      <BookMarked :size="28" :stroke-width="1.4" />
      <h1>这篇笔记还没有下载</h1>
      <p>返回笔记库同步一次，或者重新选择一篇已经缓存的笔记。</p>
      <button type="button" @click="router.push('/')">返回笔记库</button>
    </section>

    <div
      v-if="selectionToolbar"
      class="selection-toolbar"
      :style="toolbarStyle"
      @pointerdown.prevent
    >
      <button
        type="button"
        class="selection-style"
        :class="{ 'is-highlighter': draftStyle === 'highlighter' }"
        :aria-label="`当前样式：${draftStyle === 'underline' ? '划线' : '荧光笔'}，点击切换`"
        :title="draftStyle === 'underline' ? '划线' : '荧光笔'"
        @click="draftStyle = draftStyle === 'underline' ? 'highlighter' : 'underline'"
      >
        <Highlighter :size="13" />
        {{ draftStyle === 'underline' ? '划线' : '荧光' }}
      </button>
      <button
        v-for="color in ANNOTATION_COLORS"
        :key="color.value"
        type="button"
        class="selection-color"
        :class="`is-${color.value}`"
        :aria-label="`划为${color.label}`"
        :title="color.label"
        @click="quickHighlight(color.value, draftStyle)"
      />
      <span class="selection-divider" />
      <button type="button" class="selection-note" @click="openComposer">
        <MessageSquareText :size="14" />批注
      </button>
      <button type="button" class="selection-close" aria-label="取消选词" @click="clearSelectionState">
        <X :size="14" />
      </button>
    </div>

    <div v-if="sheetMode" class="mobile-sheet-layer" @click.self="closeSheets">
      <section
        ref="sheetRef"
        class="mobile-sheet"
        :class="`is-${sheetMode}`"
        role="dialog"
        aria-modal="true"
        aria-labelledby="readerSheetTitle"
        tabindex="-1"
        @keydown="onSheetKeydown"
      >
        <button type="button" class="mobile-sheet-handle" aria-label="关闭" @click="closeSheets" />

        <template v-if="sheetMode === 'annotations'">
          <header class="mobile-sheet-head">
            <div>
              <span class="mobile-kicker">MARGIN NOTES</span>
              <h2 id="readerSheetTitle">标注</h2>
            </div>
            <span>{{ annotations.length }} 条</span>
          </header>
          <div v-if="annotations.length" class="annotation-list">
            <button
              v-for="annotation in annotations"
              :key="annotation.id"
              type="button"
              class="annotation-list-row"
              @click="locateAnnotation(annotation)"
            >
              <span class="annotation-list-n">{{ pad(annotations.indexOf(annotation)) }}</span>
              <span class="annotation-list-copy">
                <span class="annotation-list-quote">{{ annotation.quote }}</span>
                <span v-if="annotation.body" class="annotation-list-body">{{ annotation.body }}</span>
                <span class="annotation-list-meta">
                  <i :class="`is-${annotation.color}`" />
                  {{ annotation.pending ? '待同步' : '已同步' }}
                </span>
              </span>
              <ChevronRight :size="16" />
            </button>
          </div>
          <div v-else class="mobile-sheet-empty">
            <Highlighter :size="26" :stroke-width="1.4" />
            <b>还没有标注</b>
            <p>长按选中正文，选择颜色即可划线；也可以继续写一句批注。</p>
          </div>
        </template>

        <template v-else-if="sheetMode === 'annotation'">
          <header class="mobile-sheet-head">
            <div>
              <span class="mobile-kicker">{{ draftMode === 'create' ? 'NEW MARK' : 'EDIT MARK' }}</span>
              <h2 id="readerSheetTitle">{{ draftMode === 'create' ? '标记原文' : '编辑标注' }}</h2>
            </div>
            <button type="button" class="sheet-text-button" @click="closeSheets">关闭</button>
          </header>
          <blockquote class="annotation-quote">“{{ pendingQuote || currentDraftAnnotation?.quote }}”</blockquote>
          <label class="annotation-body-field">
            <span>批注 <small>可留空，只划线</small></span>
            <textarea
              v-model="draftBody"
              rows="4"
              placeholder="写下判断、疑问或补充…"
              autofocus
            />
          </label>
          <div class="annotation-color-row">
            <span>颜色</span>
            <button
              v-for="color in ANNOTATION_COLORS"
              :key="color.value"
              type="button"
              class="annotation-color-choice"
              :class="[`is-${color.value}`, { 'is-active': draftColor === color.value }]"
              :aria-pressed="draftColor === color.value"
              @click="draftColor = color.value"
            >
              <i />{{ color.label }}
            </button>
          </div>
          <div class="annotation-color-row annotation-style-row">
            <span>样式</span>
            <button
              v-for="item in ANNOTATION_STYLES"
              :key="item.value"
              type="button"
              class="annotation-style-choice"
              :class="{ 'is-active': draftStyle === item.value }"
              :aria-pressed="draftStyle === item.value"
              @click="draftStyle = item.value"
            >
              {{ item.label }}
            </button>
          </div>
          <p v-if="saveMessage" class="annotation-save-message">{{ saveMessage }}</p>
          <div class="annotation-sheet-actions">
            <button
              v-if="draftMode === 'edit'"
              type="button"
              class="annotation-delete"
              :disabled="saving"
              @click="deleteDraft"
            >
              <Trash2 :size="15" />删除
            </button>
            <button type="button" class="mobile-primary-action" :disabled="saving" @click="saveDraft">
              <Check :size="15" />
              {{ saving ? '保存中' : '保存标注' }}
            </button>
          </div>
        </template>

        <template v-else>
          <header class="mobile-sheet-head">
            <div>
              <span class="mobile-kicker">CONTENTS</span>
              <h2 id="readerSheetTitle">目录</h2>
            </div>
            <span>{{ tocItems.length }} 节</span>
          </header>
          <nav v-if="tocItems.length" class="reader-toc">
            <button v-for="item in tocItems" :key="item.index" type="button" @click="scrollToSection(item.index)">
              <span>{{ pad(item.index) }}</span>
              <b>{{ item.title }}</b>
              <ChevronRight :size="15" />
            </button>
          </nav>
          <div v-else class="mobile-sheet-empty">
            <List :size="26" :stroke-width="1.4" />
            <b>没有小节标题</b>
            <p>这篇笔记使用连续正文，可以按阅读进度继续。</p>
          </div>
        </template>
      </section>
    </div>
  </main>
</template>
