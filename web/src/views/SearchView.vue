<script setup lang="ts">
import { ref } from 'vue'
import { Search, Cloud, Loader2 } from 'lucide-vue-next'
import { api, type Track } from '../api/client'
import TrackList from '../components/TrackList.vue'

const query = ref('')
const mode = ref<'music' | 'clouddrive'>('music')
const loading = ref(false)
const err = ref('')
const tracks = ref<Track[]>([])
const cloudResults = ref<any>(null)

async function handleSearch() {
  const q = query.value.trim()
  if (!q) return
  loading.value = true
  err.value = ''
  try {
    if (mode.value === 'music') {
      const res = await api.searchTracks(q)
      tracks.value = res.tracks || []
    } else {
      const res = await api.searchCloudDrive(q)
      cloudResults.value = res.data
    }
  } catch (e: any) {
    err.value = e?.message || '搜索失败'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="space-y-5 max-w-6xl mx-auto">
    <div class="flex flex-col sm:flex-row gap-3">
      <form @submit.prevent="handleSearch" class="flex-1 flex gap-2">
        <div class="relative flex-1">
          <Search class="w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
          <input
            v-model="query"
            type="text"
            :placeholder="mode === 'music' ? '搜索歌曲、歌手或专辑...' : '通过 MCP 检索网盘无损音乐资源...'"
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

      <div class="flex items-center gap-1.5 bg-[#161923] border border-zinc-800 p-1 rounded-xl shrink-0">
        <button
          @click="mode = 'music'"
          class="px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          :class="mode === 'music' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400'"
        >
          音乐源搜索
        </button>
        <button
          @click="mode = 'clouddrive'"
          class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
          :class="mode === 'clouddrive' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400'"
        >
          <Cloud class="w-3.5 h-3.5" />
          <span>MCP 网盘</span>
        </button>
      </div>
    </div>

    <div
      v-if="err"
      class="rounded-xl bg-rose-500/10 border border-rose-500/30 px-4 py-3 text-sm text-rose-300"
    >
      {{ err }}
    </div>

    <TrackList
      v-if="mode === 'music'"
      :tracks="tracks"
      empty-text="输入歌名或歌手开始聚合检索"
    />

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
