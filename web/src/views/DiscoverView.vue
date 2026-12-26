<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RefreshCw, Disc3, ListMusic, ArrowLeft, Loader2 } from 'lucide-vue-next'
import { api, type Track } from '../api/client'
import TrackList from '../components/TrackList.vue'

const activeTab = ref<'charts' | 'square'>('charts')
const loading = ref(false)
const err = ref('')
const fromCache = ref(false)

const chartTracks = ref<Track[]>([])
const squarePlaylists = ref<any[]>([])
const selectedPlaylist = ref<{ title: string; tracks: Track[] } | null>(null)

async function loadCharts(refresh = false) {
  loading.value = true
  err.value = ''
  try {
    const res = await api.getCharts(refresh ? { refresh: '1' } : undefined)
    chartTracks.value = res.tracks || []
    fromCache.value = !!res.from_cache
  } catch (e: any) {
    err.value = e?.message || '获取排行榜失败'
  } finally {
    loading.value = false
  }
}

async function loadSquare(refresh = false) {
  loading.value = true
  err.value = ''
  try {
    const res = await api.getPlaylistSquare(refresh ? { refresh: '1' } : undefined)
    fromCache.value = !!res.from_cache
    const raw = res.raw
    squarePlaylists.value =
      raw?.items || raw?.playlists || raw?.list || raw?.data?.items || raw?.data?.list || []
  } catch (e: any) {
    err.value = e?.message || '获取歌单广场失败'
  } finally {
    loading.value = false
  }
}

async function openPlaylist(item: any) {
  loading.value = true
  err.value = ''
  try {
    const params: Record<string, string> = {}
    if (item.id) params.id = String(item.id)
    if (item.source) params.source = String(item.source)
    if (item.url) params.url = String(item.url)
    const res = await api.getPlaylistDetail(params)
    selectedPlaylist.value = {
      title: item.name || item.title || '歌单详情',
      tracks: res.tracks || [],
    }
  } catch (e: any) {
    err.value = e?.message || '加载歌单详情失败'
  } finally {
    loading.value = false
  }
}

function switchTab(tab: 'charts' | 'square') {
  activeTab.value = tab
  selectedPlaylist.value = null
  if (tab === 'charts' && !chartTracks.value.length) {
    loadCharts()
  } else if (tab === 'square' && !squarePlaylists.value.length) {
    loadSquare()
  }
}

onMounted(() => {
  loadCharts()
})
</script>

<template>
  <div class="space-y-5 max-w-6xl mx-auto">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button
          @click="switchTab('charts')"
          class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-sm font-medium transition-colors cursor-pointer"
          :class="
            activeTab === 'charts'
              ? 'bg-emerald-500 text-zinc-950'
              : 'bg-[#161923] text-zinc-300 hover:bg-zinc-800'
          "
        >
          <Disc3 class="w-4 h-4" />
          <span>排行榜</span>
        </button>
        <button
          @click="switchTab('square')"
          class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-sm font-medium transition-colors cursor-pointer"
          :class="
            activeTab === 'square'
              ? 'bg-emerald-500 text-zinc-950'
              : 'bg-[#161923] text-zinc-300 hover:bg-zinc-800'
          "
        >
          <ListMusic class="w-4 h-4" />
          <span>歌单广场</span>
        </button>
      </div>

      <div class="flex items-center gap-2">
        <span
          v-if="fromCache"
          class="px-2.5 py-1 rounded-lg bg-zinc-800/80 text-xs text-zinc-400"
        >
          已命中本地快照
        </span>
        <button
          @click="activeTab === 'charts' ? loadCharts(true) : loadSquare(true)"
          :disabled="loading"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xl bg-[#161923] border border-zinc-800 hover:bg-zinc-800 text-xs text-zinc-300 cursor-pointer"
        >
          <RefreshCw class="w-3.5 h-3.5" :class="loading ? 'animate-spin' : ''" />
          <span>强制刷新</span>
        </button>
      </div>
    </div>

    <div
      v-if="err"
      class="rounded-xl bg-rose-500/10 border border-rose-500/30 px-4 py-3 text-sm text-rose-300"
    >
      {{ err }}
    </div>

    <div v-if="loading && !chartTracks.length && !squarePlaylists.length" class="py-16 flex justify-center">
      <Loader2 class="w-6 h-6 animate-spin text-emerald-400" />
    </div>

    <!-- Charts -->
    <template v-else-if="activeTab === 'charts'">
      <TrackList :tracks="chartTracks" empty-text="当前 MediaGo 排行榜暂无数据，请确认 MediaGo 已配置音乐源" />
    </template>

    <!-- Playlist Detail -->
    <template v-else-if="selectedPlaylist">
      <div class="flex items-center gap-3">
        <button
          @click="selectedPlaylist = null"
          class="p-2 rounded-xl bg-[#161923] border border-zinc-800 hover:bg-zinc-800 text-zinc-300 cursor-pointer"
        >
          <ArrowLeft class="w-4 h-4" />
        </button>
        <h2 class="text-lg font-semibold">{{ selectedPlaylist.title }}</h2>
      </div>
      <TrackList :tracks="selectedPlaylist.tracks" />
    </template>

    <!-- Playlist Square Grid -->
    <template v-else>
      <div v-if="squarePlaylists.length" class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
        <button
          v-for="(item, idx) in squarePlaylists"
          :key="item.id || idx"
          @click="openPlaylist(item)"
          class="group text-left bg-[#161923] border border-zinc-800/80 rounded-2xl overflow-hidden hover:border-emerald-500/40 transition-all cursor-pointer"
        >
          <div class="aspect-square bg-zinc-900 overflow-hidden">
            <img
              v-if="item.cover || item.pic || item.cover_url || item.img"
              :src="item.cover || item.pic || item.cover_url || item.img"
              class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
              alt=""
            />
            <div v-else class="w-full h-full flex items-center justify-center text-zinc-600 text-2xl">
              ♪
            </div>
          </div>
          <div class="p-3">
            <div class="text-sm font-medium text-zinc-100 line-clamp-2">
              {{ item.name || item.title || '未命名歌单' }}
            </div>
            <div v-if="item.source" class="text-[11px] text-zinc-500 mt-1">{{ item.source }}</div>
          </div>
        </button>
      </div>
      <div
        v-else
        class="bg-[#161923] border border-zinc-800/80 rounded-2xl p-10 text-center text-sm text-zinc-500"
      >
        暂无歌单广场数据
      </div>
    </template>
  </div>
</template>
