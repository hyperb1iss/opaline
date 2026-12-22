import { readFileSync } from 'node:fs'
import { basename } from 'node:path'
import { parse } from 'smol-toml'
import { defineLoader } from 'vitepress'

export interface ThemeEntry {
  id: string
  name: string
  author: string
  description: string
  variant: 'dark' | 'light'
  tokens: Record<string, string>
  gradients: Record<string, string[]>
}

interface ThemeToml {
  meta: {
    name: string
    author?: string
    description?: string
    variant?: 'dark' | 'light'
  }
  palette: Record<string, string>
  tokens: Record<string, string>
  gradients: Record<string, string[]>
}

declare const data: ThemeEntry[]
export { data }

// Same lookup order as src/resolver.rs: a token value names a hex, a palette
// color, or another token; a gradient stop checks tokens before the palette.
function resolveToken(theme: ThemeToml, name: string): string {
  const value = theme.tokens[name]
  if (value === undefined) throw new Error(`${theme.meta.name}: unresolved reference '${name}'`)
  if (value.startsWith('#')) return value.toLowerCase()
  return theme.palette[value]?.toLowerCase() ?? resolveToken(theme, value)
}

function resolveStop(theme: ThemeToml, stop: string): string {
  if (stop.startsWith('#')) return stop.toLowerCase()
  if (stop in theme.tokens) return resolveToken(theme, stop)
  return theme.palette[stop].toLowerCase()
}

export default defineLoader({
  watch: ['../../../src/builtins/*.toml'],
  load(files): ThemeEntry[] {
    const themes = files.map((file) => {
      const theme = parse(readFileSync(file, 'utf8')) as unknown as ThemeToml
      return {
        id: basename(file, '.toml').replaceAll('_', '-'),
        name: theme.meta.name,
        author: theme.meta.author ?? '',
        description: theme.meta.description ?? '',
        variant: theme.meta.variant ?? 'dark',
        tokens: Object.fromEntries(
          Object.keys(theme.tokens).map((token) => [token, resolveToken(theme, token)]),
        ),
        gradients: Object.fromEntries(
          Object.entries(theme.gradients).map(([name, stops]) => [
            name,
            stops.map((stop) => resolveStop(theme, stop)),
          ]),
        ),
      }
    })

    // The default leads, its family follows, then everyone else by name.
    const rank = ({ id }: ThemeEntry) =>
      id === 'silkcircuit-neon' ? 0 : id.startsWith('silkcircuit') ? 1 : 2
    return themes.sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name))
  },
})
