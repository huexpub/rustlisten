<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { Search, Cloud, Users, Music2, ArrowLeft, Loader2 } from 'lucide-vue-next'
import { api, type Track } from '../api/client'
import TrackList from '../components/TrackList.vue'

interface ArtistGroup {
  name: string
  cover: string
  tracks: Track[]
  sources: string[]
}

const route = useRoute()
const query = ref('')
const mode = ref<'music' | 'artist' | 'clouddrive'>('music')
const sourceFilter = ref<string>('all')
const selectedArtist = ref<string | null>(null)
const loading = ref(false)
const err = ref('')
const tracks = ref<Track[]>([])
const cloudResults = ref<any>(null)

const availableSources = computed(() => {
  const set = new Set<string>()
  for (const t of tracks.value) {
    if (t.source) set.add(t.source)
  }
  return Array.from(set)
})

const filteredTracks = computed(() => {
  if (sourceFilter.value === 'all') return tracks.value
  return tracks.value.filter((t) => t.source === sourceFilter.value)
})

const artistGroups = computed<ArtistGroup[]>(() => {
  const map = new Map<string, ArtistGroup>()
  const qLower = query.value.trim().toLowerCase()

  for (const t of filteredTracks.value) {
    const names = (t.singer || '未知歌手')
      .split(/[/、,&]/)
      .map((s) => s.trim())
      .filter(Boolean)
    const primaryList = names.length ? names : ['未知歌手']

    for (const artistName of primaryList) {
      let group = map.get(artistName)
      if (!group) {
        group = { name: artistName, cover: t.cover_url || '', tracks: [], sources: [] }
        map.set(artistName, group)
      }
      if (!group.cover && t.cover_url) group.cover = t.cover_url
      group.tracks.push(t)
      if (t.source && !group.sources.includes(t.source)) {
        group.sources.push(t.source)
      }
    }
  }

  return Array.from(map.values()).sort((a, b) => {
    const aExact = qLower && a.name.toLowerCase() === qLower ? 1 : 0
    const bExact = qLower && b.name.toLowerCase() === qLower ? 1 : 0
    if (aExact !== bExact) return bExact - aExact
    const aMatch = qLower && a.name.toLowerCase().includes(qLower) ? 1 : 0
    const bMatch = qLower && b.name.toLowerCase().includes(qLower) ? 1 : 0
    if (aMatch !== bMatch) return bMatch - aMatch
    return b.tracks.length - a.tracks.length
  })
})

const activeArtistTracks = computed(() => {
  if (!selectedArtist.value) return []
  const group = artistGroups.value.find((g) => g.name === selectedArtist.value)
  return group ? group.tracks : []
})

async function handleSearch(autoOpenExactArtist = false) {
  const q = query.value.trim()
  if (!q) return
  loading.value = true
  err.value = ''
  selectedArtist.value = null
  sourceFilter.value = 'all'
  try {
    if (mode.value === 'clouddrive') {
      const res = await api.searchCloudDrive(q)
      cloudResults.value = res.data
    } else {
      const res = await api.searchTracks(q)
      tracks.value = res.tracks || []
      if (autoOpenExactArtist && mode.value === 'artist') {
        const exact = artistGroups.value.find(
          (g) => g.name.toLowerCase() === q.toLowerCase(),
        )
        if (exact) {
          selectedArtist.value = exact.name
        }
      }
    }
  } catch (e: any) {
    err.value = e?.message || '搜索失败'
  } finally {
    loading.value = false
  }
}

function syncFromRoute() {
  const q = typeof route.query.q === 'string' ? route.query.q : ''
  const m = typeof route.query.mode === 'string' ? route.query.mode : ''
  if (m === 'artist' || m === 'music' || m === 'clouddrive') {
    mode.value = m
  }
  if (q && q !== query.value) {
    query.value = q
    handleSearch(m === 'artist')
  }
}

watch(() => route.query, syncFromRoute)
onMounted(syncFromRoute)
</script>

<template>
  <div class="space-y-5 max-w-6xl mx-auto">
    <div class="flex flex-col sm:flex-row gap-3">
      <form @submit.prevent="handleSearch(false)" class="flex-1 flex gap-2">
        <div class="relative flex-1">
          <Search class="w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
          <input
            v-model="query"
            type="text"
            :placeholder="
              mode === 'artist'
                ? '输入歌手名（如：周杰伦、牛奶咖啡）按歌手聚合显示...'
                : mode === 'music'
                  ? '搜索歌曲、歌手或专辑...'
                  : '通过 MCP 检索网盘无损音乐资源...'
            "
            class="w-full rounded-xl bg-[#161923] border border-zinc-800 pl-10 pr-4 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-emerald-500"
          />
        </div>
        <button
          type="submit"
          :disabled="loading"
          class="px-5 py-2.5 rounded-xl bg-emerald-500 hover:bg-emerald-400 text-zinc-950 font-semibold text-sm inline-flex items-center gap-2 cursor-pointer"
        >
          <Loader2 v-if="loading" class="w-4 h-4 animate-spin" />
          <span>搜索</span>
        </button>
      </form>

      <div class="flex items-center gap-1 bg-[#161923] border border-zinc-800 p-1 rounded-xl shrink-0">
        <button
          @click="mode = 'music'; selectedArtist = null"
          class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          :class="mode === 'music' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400 hover:text-zinc-200'"
        >
          <Music2 class="w-3.5 h-3.5" />
          <span>单曲</span>
        </button>
        <button
          @click="mode = 'artist'"
          class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          :class="mode === 'artist' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400 hover:text-zinc-200'"
        >
          <Users class="w-3.5 h-3.5" />
          <span>按歌手</span>
        </button>
        <button
          @click="mode = 'clouddrive'"
          class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          :class="mode === 'clouddrive' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400 hover:text-zinc-200'"
        >
          <Cloud class="w-3.5 h-3.5" />
          <span>MCP 网盘</span>
        </button>
      </div>
    </div>

    <!-- Source Filter Chips -->
    <div v-if="mode !== 'clouddrive' && availableSources.length > 1" class="flex flex-wrap items-center gap-1.5">
      <span class="text-xs text-zinc-500 mr-1">来源筛选：</span>
      <button
        @click="sourceFilter = 'all'"
        class="px-2.5 py-1 rounded-lg text-xs cursor-pointer transition-colors"
        :class="sourceFilter === 'all' ? 'bg-emerald-500/20 text-emerald-400 border border-emerald-500/40' : 'bg-[#161923] text-zinc-400 border border-zinc-800'"
      >
        全部 ({{ tracks.length }})
      </button>
      <button
        v-for="src in availableSources"
        :key="src"
        @click="sourceFilter = src"
        class="px-2.5 py-1 rounded-lg text-xs cursor-pointer transition-colors"
        :class="sourceFilter === src ? 'bg-emerald-500/20 text-emerald-400 border border-emerald-500/40' : 'bg-[#161923] text-zinc-400 border border-zinc-800'"
      >
        {{ src }}
      </button>
    </div>

    <div
      v-if="err"
      class="rounded-xl bg-rose-500/10 border border-rose-500/30 px-4 py-3 text-sm text-rose-300"
    >
      {{ err }}
    </div>

    <!-- Single Track Mode -->
    <TrackList
      v-if="mode === 'music'"
      :tracks="filteredTracks"
      empty-text="输入歌名或歌手开始聚合检索"
    />

    <!-- Artist Mode -->
    <template v-else-if="mode === 'artist'">
      <template v-if="selectedArtist">
        <div class="flex items-center gap-3">
          <button
            @click="selectedArtist = null"
            class="p-2 rounded-xl bg-[#161923] border border-zinc-800 hover:bg-zinc-800 text-zinc-300 cursor-pointer"
          >
            <ArrowLeft class="w-4 h-4" />
          </button>
          <div>
            <h2 class="text-lg font-semibold text-zinc-100">{{ selectedArtist }}</h2>
            <p class="text-xs text-zinc-400">共匹配 {{ activeArtistTracks.length }} 首歌曲</p>
          </div>
        </div>
        <TrackList :tracks="activeArtistTracks" />
      </template>

      <div v-else-if="artistGroups.length" class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-4">
        <button
          v-for="artist in artistGroups"
          :key="artist.name"
          @click="selectedArtist = artist.name"
          class="group text-left bg-[#161923] border border-zinc-800/80 hover:border-emerald-500/40 rounded-2xl p-4 flex items-center gap-3.5 transition-all cursor-pointer"
        >
          <div class="w-14 h-14 rounded-full bg-zinc-800 overflow-hidden shrink-0 flex items-center justify-center border border-zinc-700/60">
            <img v-if="artist.cover" :src="artist.cover" class="w-full h-full object-cover" alt="" />
            <span v-else class="text-lg font-bold text-emerald-400">{{ artist.name.slice(0, 1) }}</span>
          </div>
          <div class="min-w-0 flex-1">
            <div class="text-sm font-semibold text-zinc-100 group-hover:text-emerald-400 truncate">
              {{ artist.name }}
            </div>
            <div class="text-xs text-zinc-400 mt-0.5">{{ artist.tracks.length }} 首歌曲</div>
            <div class="flex flex-wrap gap-1 mt-1.5">
              <span
                v-for="s in artist.sources.slice(0, 3)"
                :key="s"
                class="px-1.5 py-0.2 rounded bg-zinc-800 text-[10px] text-zinc-400"
              >
                {{ s }}
              </span>
            </div>
          </div>
        </button>
      </div>

      <div
        v-else
        class="bg-[#161923] border border-zinc-800/80 rounded-2xl p-10 text-center text-sm text-zinc-500"
      >
        输入歌手名搜索，或在任意歌曲列表直接点击歌手名即可按歌手浏览
      </div>
    </template>

    <!-- MCP CloudDrive Mode -->
    <div v-else class="bg-[#161923] border border-zinc-800 rounded-2xl p-4">
      <pre v-if="cloudResults" class="text-xs text-zinc-300 overflow-x-auto max-h-[60vh]">{{
        JSON.stringify(cloudResults, null, 2)
      }}</pre>
      <div v-else class="py-10 text-center text-sm text-zinc-500">
        需在「服务配置」中填写 MCP Token 后即可检索 MediaGo 全网盘资源
      </div>
    </div>
  </div>
</template>
