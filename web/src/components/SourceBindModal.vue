<script setup lang="ts">
import { ref, watch } from 'vue'
import { X, Search, Check, Loader2 } from 'lucide-vue-next'
import { api, type Track } from '../api/client'
import { usePlayerStore } from '../stores/player'

const player = usePlayerStore()
const keyword = ref('')
const loading = ref(false)
const candidates = ref<Track[]>([])
const bindingId = ref('')
const err = ref('')

watch(
  () => player.bindTargetTrack,
  async (track) => {
    if (!track) return
    keyword.value = `${track.name} ${track.singer}`.trim()
    await doSearch()
  },
)

async function doSearch() {
  if (!keyword.value.trim()) return
  loading.value = true
  err.value = ''
  try {
    const res = await api.searchTracks(keyword.value.trim())
    candidates.value = res.tracks || []
  } catch (e: any) {
    err.value = e?.message || '搜索候选音源失败'
  } finally {
    loading.value = false
  }
}

async function bindAndPlay(cand: Track) {
  const target = player.bindTargetTrack
  if (!target) return
  bindingId.value = cand.track_key
  try {
    await api.bindTrackSource(target, cand)
    player.bindTargetTrack = null
    if (player.currentTrack?.track_key === target.track_key) {
      await player.loadAndPlayCurrent(false)
    }
  } catch (e: any) {
    err.value = e?.message || '绑定失败'
  } finally {
    bindingId.value = ''
  }
}
</script>

<template>
  <div
    v-if="player.bindTargetTrack"
    class="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-center justify-center p-4"
  >
    <div class="w-full max-w-xl bg-[#161923] border border-zinc-800 rounded-2xl shadow-2xl overflow-hidden flex flex-col max-h-[80vh]">
      <div class="flex items-center justify-between px-5 py-4 border-b border-zinc-800">
        <div>
          <h3 class="font-semibold text-zinc-100">手动换源并永久绑定</h3>
          <p class="text-xs text-zinc-400 mt-0.5">
            目标歌曲：{{ player.bindTargetTrack.name }} - {{ player.bindTargetTrack.singer }}
          </p>
        </div>
        <button @click="player.bindTargetTrack = null" class="text-zinc-400 hover:text-white cursor-pointer">
          <X class="w-5 h-5" />
        </button>
      </div>

      <form @submit.prevent="doSearch" class="p-4 border-b border-zinc-800/80 flex gap-2">
        <input
          v-model="keyword"
          type="text"
          class="flex-1 rounded-xl bg-[#0f1117] border border-zinc-700 px-3 py-2 text-sm text-zinc-100 focus:outline-none focus:border-emerald-500"
          placeholder="输入歌名或歌手检索 MediaGo 音源..."
        />
        <button
          type="submit"
          :disabled="loading"
          class="px-4 py-2 rounded-xl bg-emerald-500 hover:bg-emerald-400 text-zinc-950 text-sm font-medium inline-flex items-center gap-1.5 cursor-pointer"
        >
          <Loader2 v-if="loading" class="w-4 h-4 animate-spin" />
          <Search v-else class="w-4 h-4" />
          <span>搜索</span>
        </button>
      </form>

      <div v-if="err" class="px-4 py-2 text-xs text-rose-400">{{ err }}</div>

      <div class="flex-1 overflow-y-auto divide-y divide-zinc-800/60">
        <div
          v-for="cand in candidates"
          :key="cand.track_key"
          class="flex items-center justify-between gap-3 px-4 py-3 hover:bg-zinc-800/40"
        >
          <div class="min-w-0 flex-1">
            <div class="text-sm font-medium text-zinc-100 truncate">{{ cand.name }}</div>
            <div class="text-xs text-zinc-400 truncate">
              {{ cand.singer }}
              <span v-if="cand.album_name"> · {{ cand.album_name }}</span>
              <span class="ml-1.5 px-1.5 py-0.5 rounded bg-zinc-800 text-emerald-400 text-[10px]">
                {{ cand.source }}
              </span>
            </div>
          </div>
          <button
            @click="bindAndPlay(cand)"
            :disabled="bindingId === cand.track_key"
            class="shrink-0 px-3 py-1.5 rounded-lg bg-emerald-500/15 hover:bg-emerald-500/25 text-emerald-400 text-xs font-medium inline-flex items-center gap-1 cursor-pointer"
          >
            <Loader2 v-if="bindingId === cand.track_key" class="w-3.5 h-3.5 animate-spin" />
            <Check v-else class="w-3.5 h-3.5" />
            <span>绑定并播放</span>
          </button>
        </div>
        <div v-if="!loading && !candidates.length" class="p-8 text-center text-sm text-zinc-500">
          没有找到候选音源
        </div>
      </div>
    </div>
  </div>
</template>
