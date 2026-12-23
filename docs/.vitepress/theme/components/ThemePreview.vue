<script setup lang="ts">
import { computed } from 'vue'
import type { ThemeEntry } from '../themes.data'

const props = defineProps<{ theme: ThemeEntry; compact?: boolean }>()

const vars = computed(() => {
  const style: Record<string, string> = {}
  for (const [token, hex] of Object.entries(props.theme.tokens)) {
    style[`--${token.replaceAll('.', '-').replaceAll('_', '-')}`] = hex
  }
  for (const [name, stops] of Object.entries(props.theme.gradients)) {
    const list = stops.length > 1 ? stops : [stops[0], stops[0]]
    style[`--grad-${name.replaceAll('_', '-')}`] = `linear-gradient(90deg, ${list.join(', ')})`
  }
  return style
})

// Kept as data because Vue condenses template whitespace, and code needs its
// spaces. Each segment is [class, text].
const lines = computed(() => {
  const comment = props.compact ? props.theme.variant : 'semantic, not hex'
  const all = [
    [['com', '// one theme, every target']],
    [
      ['kw', 'pub fn'],
      ['', ' '],
      ['fn', 'paint'],
      ['', '(t: &'],
      ['ty', 'Theme'],
      ['', ') {'],
    ],
    [
      ['', '  '],
      ['kw', 'let'],
      ['', ' bg = t.'],
      ['fn', 'color'],
      ['', '('],
      ['str', '"bg.base"'],
      ['', ');'],
    ],
    [
      ['', '  '],
      ['kw', 'let'],
      ['', ' '],
      ['sel', 'mix = bg.lerp(fg, '],
      ['num', '0.5'],
      ['', ');'],
    ],
    [
      ['', '  '],
      ['com', `// ${comment}`],
    ],
    [['', '}']],
  ].map((segments, index) => ({ number: index + 1, segments }))
  return props.compact ? all.slice(1, 5) : all
})
</script>

<template>
  <div
    class="tui"
    :class="{ compact }"
    :style="vars"
    role="img"
    :aria-label="`${theme.name} preview`"
  >
    <div class="bar">
      <span class="title">opaline</span>
      <span class="name">{{ theme.name }}</span>
    </div>

    <div class="body">
      <div class="side">
        <div class="row muted">src/</div>
        <div class="row">color.rs</div>
        <div class="row selected">theme.rs</div>
        <div class="row">style.rs</div>
        <template v-if="!compact">
          <div class="row">gradient.rs</div>
          <div class="row">resolver.rs</div>
          <div class="row dim">target/</div>
        </template>
      </div>

      <div class="code">
        <div
          v-for="line in lines"
          :key="line.number"
          class="line"
          :class="{ cursor: line.number === 3 }"
        >
          <i>{{ line.number }}</i
          ><span v-for="([kind, text], at) in line.segments" :key="at" :class="kind">{{
            text
          }}</span>
        </div>
      </div>
    </div>

    <div class="status">
      <span class="ok">✓ 39 ok</span>
      <span class="warn">! 2</span>
      <span class="err">✗ 0</span>
      <span class="info">i main</span>
      <span class="aurora" />
    </div>
  </div>
</template>

<style scoped>
.tui {
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  line-height: 1.7;
  background: var(--bg-base);
  color: var(--text-primary);
  border: 1px solid var(--border-unfocused);
  border-radius: 6px;
  overflow: hidden;
  text-align: left;
  user-select: none;
}

.tui,
.tui * {
  transition:
    background-color 0.45s ease,
    color 0.45s ease,
    border-color 0.45s ease;
}

.bar {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 5px 12px;
  background: var(--bg-panel);
  border-bottom: 1px solid var(--border-unfocused);
  white-space: nowrap;
}

.title {
  font-weight: 700;
  background: var(--grad-primary);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.name {
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
}

.body {
  display: grid;
  grid-template-columns: 9.5em 1fr;
}

.side {
  background: var(--bg-panel);
  color: var(--text-secondary);
  border-right: 1px solid var(--border-unfocused);
  padding: 8px 0;
}

.row {
  padding: 0 12px;
  white-space: nowrap;
}

.selected {
  background: var(--bg-highlight);
  color: var(--accent-secondary);
  box-shadow: inset 2px 0 0 var(--accent-primary);
}

.muted {
  color: var(--text-muted);
}

.dim {
  color: var(--text-dim);
}

.code {
  padding: 8px 0;
  overflow: hidden;
}

.line {
  white-space: pre;
  padding-right: 12px;
}

.line i {
  display: inline-block;
  width: 2.6em;
  padding-right: 1em;
  text-align: right;
  font-style: normal;
  color: var(--code-line-number);
}

.cursor {
  background: var(--bg-highlight);
}

.sel {
  background: var(--bg-selection);
}

.kw {
  color: var(--code-keyword);
  font-weight: 700;
}

.fn {
  color: var(--code-function);
}

.str {
  color: var(--code-string);
}

.num {
  color: var(--code-number);
}

.ty {
  color: var(--code-type);
}

.com {
  color: var(--code-comment);
}

.status {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 5px 12px;
  background: var(--bg-panel);
  border-top: 1px solid var(--border-unfocused);
  white-space: nowrap;
}

.ok {
  color: var(--success);
}

.warn {
  color: var(--warning);
}

.err {
  color: var(--error);
}

.info {
  color: var(--info);
}

.aurora {
  flex: 1;
  height: 0.7em;
  background: var(--grad-aurora);
}

.compact {
  font-size: 11px;
  line-height: 1.6;
}

.compact .body {
  grid-template-columns: 7.5em 1fr;
}

.compact .side,
.compact .code {
  padding: 5px 0;
}

.compact .row {
  padding: 0 9px;
}

.compact .bar,
.compact .status {
  padding: 3px 9px;
  gap: 10px;
}

@media (prefers-reduced-motion: reduce) {
  .tui,
  .tui * {
    transition: none;
  }
}
</style>
