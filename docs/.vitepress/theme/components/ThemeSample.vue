<script setup lang="ts">
import { computed } from 'vue'
import { withBase } from 'vitepress'
import { data as themes } from '../themes.data'
import ThemePreview from './ThemePreview.vue'

const props = defineProps<{ id: string }>()

const theme = computed(() => {
  const found = themes.find((entry) => entry.id === props.id)
  if (!found) throw new Error(`no builtin theme named '${props.id}'`)
  return found
})
</script>

<template>
  <a class="sample vp-raw" :href="withBase(`/themes/#${theme.id}`)">
    <ThemePreview :theme="theme" />
  </a>
</template>

<style scoped>
.sample {
  display: block;
  max-width: 560px;
  margin: 16px 0 24px;
  font-weight: 400;
  text-decoration: none;
}
</style>
