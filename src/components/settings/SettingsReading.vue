<script setup lang="ts">
import { computed } from 'vue'
import { Check, RotateCcw } from 'lucide-vue-next'

import {
  DEFAULT_SELECTION_COLOR,
  READING_FONT_OPTIONS,
  READING_LEADING_OPTIONS,
  READING_MEASURE_OPTIONS,
  READING_SELECTION_OPTIONS,
  READING_SIZE_OPTIONS,
  reading,
  readingLeading,
  readingMeasure,
  readingScale,
  resetReading,
} from '../../stores/reading'

const previewStyle = computed<Record<string, string>>(() => ({
  fontSize: `${Math.round(17 * readingScale())}px`,
  lineHeight: String(readingLeading()),
  fontFamily: reading.font === 'sans' ? 'var(--sans)' : 'var(--serif)',
  maxWidth: `${readingMeasure()}px`,
}))

const isDefault = computed(() =>
  reading.size === 'standard' &&
  reading.leading === 'normal' &&
  reading.measure === 'wide' &&
  reading.font === 'serif' &&
  reading.selection === 'theme' &&
  reading.selectionColor === DEFAULT_SELECTION_COLOR,
)

function pickSelectionColor(color: string): void {
  reading.selection = 'custom'
  reading.selectionColor = color
}
</script>

<template>
  <div class="settings-panel-body">
    <header class="settings-section-head">
      <div>
        <h1>阅读</h1>
        <p>只影响笔记正文的阅读视图；侧栏、面板和制作台不跟随。</p>
      </div>
      <button type="button" class="settings-ghost-btn" :disabled="isDefault" @click="resetReading">
        <RotateCcw :size="13" />恢复默认
      </button>
    </header>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>正文排版</h2>
        <p>改动立即生效，并保存在本机。</p>
      </div>

      <div class="settings-row">
        <div class="settings-row-copy"><b>字号</b><span>正文与开头结论段</span></div>
        <div class="settings-segment" role="group" aria-label="正文字号">
          <button
            v-for="option in READING_SIZE_OPTIONS"
            :key="option.id"
            type="button"
            :class="{ 'is-active': reading.size === option.id }"
            :aria-pressed="reading.size === option.id"
            @click="reading.size = option.id"
          >{{ option.label }}</button>
        </div>
      </div>

      <div class="settings-row">
        <div class="settings-row-copy"><b>行距</b><span>段落的呼吸感</span></div>
        <div class="settings-segment" role="group" aria-label="正文行距">
          <button
            v-for="option in READING_LEADING_OPTIONS"
            :key="option.id"
            type="button"
            :class="{ 'is-active': reading.leading === option.id }"
            :aria-pressed="reading.leading === option.id"
            @click="reading.leading = option.id"
          >{{ option.label }}</button>
        </div>
      </div>

      <div class="settings-row">
        <div class="settings-row-copy"><b>版心宽度</b><span>正文允许的最大行宽</span></div>
        <div class="settings-segment" role="group" aria-label="版心宽度">
          <button
            v-for="option in READING_MEASURE_OPTIONS"
            :key="option.id"
            type="button"
            :class="{ 'is-active': reading.measure === option.id }"
            :aria-pressed="reading.measure === option.id"
            @click="reading.measure = option.id"
          >{{ option.label }}</button>
        </div>
      </div>

      <div class="settings-row">
        <div class="settings-row-copy"><b>正文字体</b><span>侧栏与按钮始终使用界面字体</span></div>
        <div class="settings-segment" role="group" aria-label="正文字体">
          <button
            v-for="option in READING_FONT_OPTIONS"
            :key="option.id"
            type="button"
            :class="{ 'is-active': reading.font === option.id }"
            :aria-pressed="reading.font === option.id"
            @click="reading.font = option.id"
          >{{ option.label }}</button>
        </div>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>划词底色</h2>
        <p>鼠标划过正文、选中文字时的高亮颜色。只影响阅读视图，既有的标注颜色不变。</p>
      </div>

      <div class="settings-row">
        <div class="settings-row-copy">
          <b>选区颜色</b>
          <span>默认跟随主题的赭石；也可以自己取一个颜色。</span>
        </div>
        <div class="settings-selection-colors" role="radiogroup" aria-label="划词底色">
          <button
            v-for="option in READING_SELECTION_OPTIONS"
            :key="option.id"
            type="button"
            role="radio"
            class="settings-color-swatch"
            :style="{ '--swatch': option.color }"
            :class="{ 'is-active': reading.selection === option.id }"
            :aria-checked="reading.selection === option.id"
            :aria-label="option.label"
            :title="option.label"
            @click="reading.selection = option.id"
          >
            <Check v-if="reading.selection === option.id" :size="12" :stroke-width="2.6" aria-hidden="true" />
          </button>
          <label
            class="settings-color-pick"
            :class="{ 'is-active': reading.selection === 'custom' }"
            :style="{ '--pick': reading.selectionColor }"
            title="自定义选区颜色"
            @click="reading.selection = 'custom'"
          >
            <input
              type="color"
              :value="reading.selectionColor"
              aria-label="自定义选区颜色"
              @input="pickSelectionColor(($event.target as HTMLInputElement).value)"
            />
            <Check v-if="reading.selection === 'custom'" :size="12" :stroke-width="2.6" aria-hidden="true" />
          </label>
        </div>
      </div>
    </section>

    <section class="settings-group">
      <div class="settings-group-head">
        <h2>预览</h2>
        <p>下面是一段真实正文样式的预览，不是截图。</p>
      </div>
      <div class="settings-reading-preview">
        <p :style="previewStyle">
          旧任务把视频先转写、再精修，最后交给 Agent 写稿；新链路删掉了中间的精修，Agent 直接读原始转写。省下的不只是时间，还有每一步改写带来的语义漂移。
        </p>
      </div>
    </section>
  </div>
</template>
