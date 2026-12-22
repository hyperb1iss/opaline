<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { withBase } from 'vitepress'
import { data as themes } from '../themes.data'
import ThemePreview from './ThemePreview.vue'

const REEL = [
  'silkcircuit-neon',
  'catppuccin-mocha',
  'gruvbox-dark',
  'rose-pine-dawn',
  'tokyo-night',
  'everforest-light',
  'kanagawa-wave',
  'silkcircuit-dawn',
]

const reel = REEL.map((id) => themes.find((theme) => theme.id === id)).filter(
  (t) => t !== undefined,
)
const index = ref(0)
const paused = ref(false)
const current = computed(() => reel[index.value])

let timer: ReturnType<typeof setInterval> | undefined

onMounted(() => {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return
  timer = setInterval(() => {
    if (!paused.value) index.value = (index.value + 1) % reel.length
  }, 2400)
})

onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <a
    class="hero-preview"
    :href="withBase(`/themes/#${current.id}`)"
    @mouseenter="paused = true"
    @mouseleave="paused = false"
    @focus="paused = true"
    @blur="paused = false"
  >
    <ThemePreview :theme="current" />
    <code class="call">load_by_name("{{ current.id }}")</code>
  </a>
</template>

<style scoped>
.hero-preview {
  display: block;
  width: 100%;
  max-width: 560px;
  margin: 0 auto;
  text-decoration: none;
}

.call {
  display: block;
  margin-top: 12px;
  text-align: center;
  font-size: 13px;
  color: var(--vp-c-text-2);
}
</style>
