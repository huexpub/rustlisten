<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import {
  Play,
  Pause,
  SkipBack,
  SkipForward,
  Repeat,
  Repeat1,
  Shuffle,
  Volume2,
  ListMusic,
  AlignLeft,
  RefreshCw,
  Loader2,
  Trash2,
  X,
  Search,
} from 'lucide-vue-next'
import { usePlayerStore } from '../stores/player'

const player = usePlayerStore()
const isDesktop = Boolean((window as unknown as { __RUSTLISTEN_DESKTOP__?: boolean }).__RUSTLISTEN_DESKTOP__)
const lyricLineRefs = ref<HTMLElement[]>([])
const customLyricName = ref('')
const customLyricSinger = ref('')

watch(
  () => player.currentTrack,
  (t) => {
    if (t) {
      customLyricName.value = t.name
      customLyricSinger.value = t.singer
    }
  },
  { immediate: true },
)

watch(
  () => [player.activeLyricIndex, player.showLyrics] as const,
  async ([idx, visible]) => {
    if (!visible || idx < 0) return
    await nextTick()
    const el = lyricLineRefs.value[idx]
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'center' })
    }
  },
)

function researchLyrics() {
  if (!player.currentTrack) return
  player.fetchLyrics(player.currentTrack, {
    name: customLyricName.value.trim() || player.currentTrack.name,
    singer: customLyricSinger.value.trim(),
    refresh: true,
  })
}

function formatTime(sec: number) {
  if (!Number.isFinite(sec) || sec < 0) return '00:00'
  const m = Math.floor(sec / 60)
  const s = Math.floor(sec % 60)
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

function onSeekInput(e: Event) {
  const val = Number((e.target as HTMLInputElement).value)
  player.seek(val)
}

function onVolumeInput(e: Event) {
  const val = Number((e.target as HTMLInputElement).value)
  player.setVolume(val)
}
</script>

<template>
  <!-- Lyrics Overlay Drawer -->
  <div
    v-if="player.showLyrics && player.currentTrack"
    class="fixed inset-x-0 z-30 bg-[#0f1117]/95 backdrop-blur-xl flex flex-col items-center p-4 md:p-6"
    :class="isDesktop ? 'top-9 bottom-20' : 'top-0 bottom-24'"
  >
    <div class="w-full max-w-2xl flex items-center justify-between gap-4 mb-4">
      <div class="min-w-0">
        <div class="text-xl font-bold text-zinc-100 truncate">{{ player.currentTrack.name }}</div>
        <div class="text-xs text-zinc-400 mt-0.5 flex items-center gap-2">
          <span>{{ player.currentTrack.singer }}</span>
          <span
            v-if="player.lyricSource"
            class="px-2 py-0.5 rounded bg-emerald-500/15 text-emerald-400 text-[10px]"
          >
            歌词源：{{ player.lyricSource }}
          </span>
        </div>
      </div>

      <button
        @click="player.showLyrics = false"
        class="p-2 rounded-full bg-zinc-800/80 text-zinc-300 hover:text-white cursor-pointer shrink-0"
      >
        <X class="w-5 h-5" />
      </button>
    </div>

    <!-- Manual Lyric Search Bar -->
    <form
      @submit.prevent="researchLyrics"
      class="w-full max-w-2xl flex flex-wrap sm:flex-nowrap items-center gap-2 mb-4 bg-[#161923] border border-zinc-800 rounded-xl p-2"
    >
      <input
        v-model="customLyricName"
        type="text"
        placeholder="歌名"
        class="flex-1 min-w-[120px] bg-[#0f1117] border border-zinc-800 rounded-lg px-2.5 py-1.5 text-xs text-zinc-100 focus:outline-none focus:border-emerald-500"
      />
      <input
        v-model="customLyricSinger"
        type="text"
        placeholder="歌手（可留空）"
        class="w-36 bg-[#0f1117] border border-zinc-800 rounded-lg px-2.5 py-1.5 text-xs text-zinc-100 focus:outline-none focus:border-emerald-500"
      />
      <button
        type="submit"
        :disabled="player.lyricsLoading"
        class="px-3 py-1.5 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 text-emerald-400 text-xs font-medium inline-flex items-center gap-1 cursor-pointer shrink-0"
      >
        <Loader2 v-if="player.lyricsLoading" class="w-3.5 h-3.5 animate-spin" />
        <Search v-else class="w-3.5 h-3.5" />
        <span>重搜歌词</span>
      </button>
    </form>

    <div class="w-full max-w-2xl flex-1 overflow-y-auto text-center space-y-4 py-12 px-4">
      <div v-if="player.lyricsLoading" class="py-16 flex justify-center">
        <Loader2 class="w-6 h-6 animate-spin text-emerald-400" />
      </div>
      <template v-else-if="player.lyrics.length">
        <div
          v-for="(line, idx) in player.lyrics"
          :key="idx"
          :ref="(el) => { if (el) lyricLineRefs[idx] = el as HTMLElement }"
          @click="line.time >= 0 ? player.seek(line.time) : null"
          class="transition-all duration-300"
          :class="[
            line.time >= 0 ? 'cursor-pointer' : '',
            idx === player.activeLyricIndex && line.time >= 0
              ? 'text-emerald-400 font-semibold scale-105'
              : 'text-zinc-500 hover:text-zinc-300',
          ]"
        >
          <p class="text-base md:text-lg leading-relaxed">{{ line.text }}</p>
          <p v-if="line.trans" class="text-xs md:text-sm opacity-75 mt-0.5">{{ line.trans }}</p>
        </div>
      </template>
      <div v-else class="text-zinc-500 text-sm py-16">
        暂无匹配歌词，可尝试简化上方歌名（去掉 Live/伴奏 等后缀）后点「重搜歌词」
      </div>
    </div>
  </div>

  <!-- Queue Drawer -->
  <div
    v-if="player.showQueue"
    class="fixed right-4 bottom-24 z-30 w-80 max-w-[calc(100vw-2rem)] max-h-[60vh] bg-[#161923] border border-zinc-800 rounded-2xl shadow-2xl flex flex-col overflow-hidden"
  >
    <div class="flex items-center justify-between px-4 py-3 border-b border-zinc-800">
      <span class="text-sm font-semibold">播放队列 ({{ player.queue.length }})</span>
      <button @click="player.showQueue = false" class="text-zinc-400 hover:text-white cursor-pointer">
        <X class="w-4 h-4" />
      </button>
    </div>
    <div class="flex-1 overflow-y-auto divide-y divide-zinc-800/50">
      <div
        v-for="(t, idx) in player.queue"
        :key="t.track_key + idx"
        class="flex items-center justify-between gap-2 px-3 py-2 text-xs hover:bg-zinc-800/40"
        :class="idx === player.currentIndex ? 'bg-emerald-500/10 text-emerald-300' : 'text-zinc-300'"
      >
        <button @click="player.playTrack(t)" class="min-w-0 flex-1 text-left cursor-pointer">
          <div class="truncate font-medium">{{ t.name }}</div>
          <div class="truncate text-zinc-500">{{ t.singer }}</div>
        </button>
        <button
          @click="player.removeFromQueue(idx)"
          class="p-1 text-zinc-500 hover:text-rose-400 cursor-pointer"
        >
          <Trash2 class="w-3.5 h-3.5" />
        </button>
      </div>
      <div v-if="!player.queue.length" class="p-6 text-center text-xs text-zinc-500">队列为空</div>
    </div>
  </div>

  <!-- Persistent Bottom Player Bar -->
  <footer class="shrink-0 border-t border-zinc-800/90 bg-[#13161f]/95 backdrop-blur px-3 md:px-5 py-2.5 z-40">
    <div v-if="player.errorMsg" class="mb-2 text-xs text-rose-300 bg-rose-500/10 border border-rose-500/30 rounded-lg px-3 py-1.5 flex items-center justify-between">
      <span class="truncate">{{ player.errorMsg }}</span>
      <button
        v-if="player.currentTrack"
        @click="player.bindTargetTrack = player.currentTrack"
        class="underline text-emerald-400 ml-2 shrink-0 cursor-pointer"
      >
        手动换源
      </button>
    </div>

    <div class="flex items-center gap-3 md:gap-6">
      <!-- Track Info -->
      <div class="flex items-center gap-3 min-w-0 w-44 md:w-64 shrink-0">
        <div
          @click="player.showLyrics = !player.showLyrics"
          class="w-11 h-11 rounded-lg bg-zinc-800 overflow-hidden shrink-0 flex items-center justify-center cursor-pointer border border-zinc-700/60"
          title="点击展开/收起歌词"
        >
          <img
            v-if="player.currentTrack?.cover_url"
            :src="player.currentTrack.cover_url"
            class="w-full h-full object-cover"
            alt=""
          />
          <span v-else class="text-xs text-zinc-500">♪</span>
        </div>
        <div class="min-w-0 flex-1">
          <div class="text-sm font-medium text-zinc-100 truncate">
            {{ player.currentTrack?.name || '未在播放' }}
          </div>
          <div class="text-xs text-zinc-400 truncate flex items-center gap-1.5">
            <span class="truncate">{{ player.currentLyricText || player.currentTrack?.singer || '选择一首歌曲开始播放' }}</span>
            <span
              v-if="player.matchedSource"
              class="shrink-0 px-1.5 py-0.2 rounded bg-emerald-500/15 text-emerald-400 text-[10px]"
            >
              {{ player.matchedSource }}
            </span>
          </div>
        </div>
      </div>

      <!-- Center Controls & Progress -->
      <div class="flex-1 flex flex-col items-center min-w-0">
        <div class="flex items-center gap-3 md:gap-4">
          <button
            @click="player.cycleLoopMode"
            class="text-zinc-400 hover:text-zinc-100 cursor-pointer"
            title="切换播放模式"
          >
            <Repeat1 v-if="player.loopMode === 'single'" class="w-4 h-4 text-emerald-400" />
            <Shuffle v-else-if="player.loopMode === 'shuffle'" class="w-4 h-4 text-emerald-400" />
            <Repeat v-else class="w-4 h-4" />
          </button>

          <button @click="player.prev" class="text-zinc-300 hover:text-white cursor-pointer">
            <SkipBack class="w-4 h-4" />
          </button>

          <button
            @click="player.togglePlay"
            class="w-9 h-9 rounded-full bg-emerald-500 hover:bg-emerald-400 text-zinc-950 flex items-center justify-center transition-colors cursor-pointer"
          >
            <Loader2 v-if="player.isLoading" class="w-4 h-4 animate-spin" />
            <Pause v-else-if="player.isPlaying" class="w-4 h-4" />
            <Play v-else class="w-4 h-4 ml-0.5" />
          </button>

          <button @click="player.next" class="text-zinc-300 hover:text-white cursor-pointer">
            <SkipForward class="w-4 h-4" />
          </button>

          <button
            v-if="player.currentTrack"
            @click="player.bindTargetTrack = player.currentTrack"
            class="text-zinc-400 hover:text-emerald-400 cursor-pointer"
            title="手动切换/绑定 MediaGo 音源"
          >
            <RefreshCw class="w-4 h-4" />
          </button>
        </div>

        <div class="hidden sm:flex items-center gap-2 w-full max-w-lg mt-1.5">
          <span class="text-[11px] text-zinc-500 tabular-nums w-10 text-right">
            {{ formatTime(player.currentTime) }}
          </span>
          <input
            type="range"
            min="0"
            :max="player.duration || 100"
            step="0.5"
            :value="player.currentTime"
            @input="onSeekInput"
            class="flex-1 h-1 accent-emerald-500 cursor-pointer"
          />
          <span class="text-[11px] text-zinc-500 tabular-nums w-10">
            {{ formatTime(player.duration) }}
          </span>
        </div>
      </div>

      <!-- Right Controls -->
      <div class="hidden md:flex items-center gap-3 w-52 justify-end shrink-0">
        <button
          @click="player.showLyrics = !player.showLyrics"
          class="p-1.5 rounded-lg hover:bg-zinc-800 cursor-pointer"
          :class="player.showLyrics ? 'text-emerald-400' : 'text-zinc-400'"
          title="歌词"
        >
          <AlignLeft class="w-4 h-4" />
        </button>

        <button
          @click="player.showQueue = !player.showQueue"
          class="p-1.5 rounded-lg hover:bg-zinc-800 cursor-pointer"
          :class="player.showQueue ? 'text-emerald-400' : 'text-zinc-400'"
          title="播放队列"
        >
          <ListMusic class="w-4 h-4" />
        </button>

        <div class="flex items-center gap-1.5 w-24">
          <Volume2 class="w-4 h-4 text-zinc-400 shrink-0" />
          <input
            type="range"
            min="0"
            max="1"
            step="0.02"
            :value="player.volume"
            @input="onVolumeInput"
            class="w-full h-1 accent-emerald-500 cursor-pointer"
          />
        </div>
      </div>
    </div>
  </footer>
</template>
