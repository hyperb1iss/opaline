<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { data as themes } from '../themes.data'
import ThemePreview from './ThemePreview.vue'

type Variant = 'all' | 'dark' | 'light'

const VARIANTS: Variant[] = ['all', 'dark', 'light']

const query = ref('')
const variant = ref<Variant>('all')
const selectedId = ref(themes[0].id)
const copied = ref('')
const stage = ref<HTMLElement>()

const selected = computed(() => themes.find((theme) => theme.id === selectedId.value) ?? themes[0])

const visible = computed(() => {
  const needle = query.value.trim().toLowerCase()
  return themes.filter(
    (theme) =>
      (variant.value === 'all' || theme.variant === variant.value) &&
      `${theme.id} ${theme.name} ${theme.author}`.toLowerCase().includes(needle),
  )
})

const groups = computed(() => {
  const byNamespace = new Map<string, [string, string][]>()
  for (const [token, hex] of Object.entries(selected.value.tokens)) {
    const namespace = token.includes('.') ? token.split('.')[0] : 'status'
    byNamespace.set(namespace, [...(byNamespace.get(namespace) ?? []), [token, hex]])
  }
  return [...byNamespace]
})

async function select(id: string) {
  selectedId.value = id
  history.replaceState(history.state, '', `#${id}`)
  await nextTick()
  const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  stage.value?.focus({ preventScroll: true })
  stage.value?.scrollIntoView({ block: 'start', behavior: still ? 'auto' : 'smooth' })
}

function followHash() {
  const id = window.location.hash.slice(1)
  if (themes.some((theme) => theme.id === id)) selectedId.value = id
}

let clearCopied: ReturnType<typeof setTimeout> | undefined

async function copy(text: string) {
  await navigator.clipboard.writeText(text)
  copied.value = text
  clearTimeout(clearCopied)
  clearCopied = setTimeout(() => (copied.value = ''), 1200)
}

onMounted(() => {
  followHash()
  window.addEventListener('hashchange', followHash)
})

onBeforeUnmount(() => {
  window.removeEventListener('hashchange', followHash)
  clearTimeout(clearCopied)
})
</script>

<template>
  <div class="gallery vp-raw">
    <section ref="stage" class="stage" tabindex="-1" :aria-label="`${selected.name} preview`">
      <div class="stage-preview">
        <ThemePreview :theme="selected" />
        <button
          class="call"
          type="button"
          @click="copy(`opaline::load_by_name(&quot;${selected.id}&quot;)`)"
        >
          <span>opaline::load_by_name("{{ selected.id }}")</span>
          <em>{{ copied.startsWith('opaline::') ? 'copied' : 'copy' }}</em>
        </button>
        <p class="about">
          {{ selected.description }}.
          <span>{{ selected.variant }}, by {{ selected.author }}</span>
        </p>
      </div>

      <div class="tokens">
        <div v-for="[namespace, entries] in groups" :key="namespace" class="group">
          <button
            v-for="[token, hex] in entries"
            :key="token"
            class="token"
            type="button"
            :title="`copy ${hex}`"
            @click="copy(hex)"
          >
            <span class="chip" :style="{ background: hex }" />
            <span class="token-name">{{ token }}</span>
            <span class="hex">{{ copied === hex ? 'copied' : hex }}</span>
          </button>
        </div>
      </div>
    </section>

    <div class="controls">
      <input v-model="query" type="search" placeholder="filter themes" aria-label="Filter themes" />
      <div class="segments" role="group" aria-label="Variant">
        <button
          v-for="option in VARIANTS"
          :key="option"
          type="button"
          :aria-pressed="variant === option"
          @click="variant = option"
        >
          {{ option }}
        </button>
      </div>
      <span class="count">{{ visible.length }} of {{ themes.length }}</span>
    </div>

    <div class="grid">
      <button
        v-for="theme in visible"
        :key="theme.id"
        class="card"
        type="button"
        :aria-pressed="theme.id === selectedId"
        @click="select(theme.id)"
      >
        <ThemePreview :theme="theme" compact />
      </button>
    </div>
    <p v-if="visible.length === 0" class="empty">No theme matches "{{ query }}".</p>
  </div>
</template>

<style scoped>
.gallery {
  margin-top: 24px;
}

.gallery button {
  font: inherit;
  cursor: pointer;
}

.stage {
  display: grid;
  grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
  gap: 28px;
  align-items: start;
  scroll-margin-top: calc(var(--vp-nav-height) + 16px);
}

.stage:focus-visible {
  outline: 1px solid var(--vp-c-brand-1);
  outline-offset: 12px;
  border-radius: 6px;
}

.call {
  display: flex;
  justify-content: space-between;
  width: 100%;
  margin-top: 12px;
  padding: 8px 12px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  color: var(--vp-c-text-1);
}

.gallery .call {
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  text-align: left;
}

.call span {
  overflow-wrap: anywhere;
}

.call:hover,
.call:focus-visible {
  border-color: var(--vp-c-brand-1);
}

.call em {
  font-style: normal;
  color: var(--vp-c-text-2);
}

.about {
  margin: 12px 0 0;
  font-size: 14px;
  line-height: 1.6;
}

.about span {
  color: var(--vp-c-text-2);
}

.tokens {
  columns: 2;
  column-gap: 20px;
  font-family: var(--vp-font-family-mono);
  font-size: 12px;
}

.group {
  break-inside: avoid;
  padding-bottom: 12px;
}

.gallery .token {
  display: grid;
  grid-template-columns: 14px 1fr auto;
  gap: 8px;
  align-items: center;
  width: 100%;
  padding: 2px 0;
  text-align: left;
  color: var(--vp-c-text-1);
}

.token:hover .hex,
.token:focus-visible .hex {
  color: var(--vp-c-brand-1);
}

.chip {
  width: 14px;
  height: 14px;
  border-radius: 3px;
  box-shadow: inset 0 0 0 1px rgb(128 128 128 / 0.35);
}

.token-name {
  overflow: hidden;
  text-overflow: ellipsis;
}

.hex {
  color: var(--vp-c-text-2);
}

.controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  margin: 36px 0 16px;
}

.controls input {
  flex: 1 1 200px;
  max-width: 320px;
  padding: 6px 12px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  background: var(--vp-c-bg-alt);
  color: var(--vp-c-text-1);
}

.controls input:focus-visible {
  border-color: var(--vp-c-brand-1);
}

.segments {
  display: flex;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  overflow: hidden;
}

.segments button {
  padding: 6px 14px;
  color: var(--vp-c-text-2);
}

.segments button[aria-pressed='true'] {
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-text-1);
}

.count {
  margin-left: auto;
  font-size: 14px;
  color: var(--vp-c-text-2);
}

.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(290px, 1fr));
  gap: 14px;
}

.card {
  border-radius: 8px;
  outline: 2px solid transparent;
  outline-offset: 2px;
}

.card:hover,
.card:focus-visible {
  outline-color: var(--vp-c-divider);
}

.card[aria-pressed='true'] {
  outline-color: var(--vp-c-brand-1);
}

.empty {
  color: var(--vp-c-text-2);
}

@media (max-width: 960px) {
  .stage {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 480px) {
  .tokens {
    columns: 1;
  }
}
</style>
