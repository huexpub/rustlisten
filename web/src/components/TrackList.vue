<script setup lang="ts">
import { useRouter } from 'vue-router'
import { Play, Heart, RefreshCw } from 'lucide-vue-next'
import { api, type Track } from '../api/client'
import { usePlayerStore } from '../stores/player'

const props = defineProps<{
  tracks: Track[]
  emptyText?: string
}>()

const router = useRouter()
const player = usePlayerStore()

async function addFavorite(track: Track) {
  try {
    await api.addTrackToPlaylist('favorites', track)
  } catch {
    // ignore transient error
  }
}

function searchByArtist(singer: string) {
  const primary = singer.split(/[/、,&]/)[0]?.trim() || singer.trim()
  if (!primary) return
  router.push({ name: 'search', query: { q: primary, mode: 'artist' } })
}
</script>

<template>
  <div v-if="tracks.length" class="bg-[#161923] border border-zinc-800/80 rounded-2xl overflow-hidden">
    <div class="divide-y divide-zinc-800/60">
      <div
        v-for="(track, idx) in tracks"
        :key="track.track_key + idx"
        @dblclick="player.playTrack(track, props.tracks)"
        class="group flex items-center gap-3 px-4 py-2.5 hover:bg-zinc-800/40 transition-colors"
        :class="player.currentTrack?.track_key === track.track_key ? 'bg-emerald-500/10' : ''"
      >
        <span class="w-6 text-xs text-zinc-500 tabular-nums text-right shrink-0">{{ idx + 1 }}</span>

        <button
          @click="player.playTrack(track, props.tracks)"
          class="w-8 h-8 rounded-lg bg-zinc-800 group-hover:bg-emerald-500 group-hover:text-zinc-950 text-zinc-300 flex items-center justify-center shrink-0 transition-colors cursor-pointer"
          title="播放"
        >
          <Play class="w-3.5 h-3.5 ml-0.5" />
        </button>

        <div class="min-w-0 flex-1">
          <div
            class="text-sm font-medium truncate"
            :class="player.currentTrack?.track_key === track.track_key ? 'text-emerald-400' : 'text-zinc-100'"
          >
            {{ track.name }}
          </div>
          <div class="text-xs text-zinc-400 truncate flex items-center gap-1">
            <button
              @click.stop="searchByArtist(track.singer)"
              class="hover:text-emerald-400 hover:underline truncate cursor-pointer"
              title="点击按歌手查看歌曲"
            >
              {{ track.singer }}
            </button>
            <span v-if="track.album_name" class="text-zinc-500 truncate"> · {{ track.album_name }}</span>
          </div>
        </div>

        <span class="hidden sm:inline-block px-2 py-0.5 rounded-md bg-zinc-800/90 text-[11px] text-zinc-400 shrink-0">
          {{ track.source }}
        </span>

        <span v-if="track.interval" class="hidden md:inline-block text-xs text-zinc-500 tabular-nums w-12 text-right shrink-0">
          {{ track.interval }}
        </span>

        <div class="flex items-center gap-1 shrink-0">
          <button
            @click.stop="addFavorite(track)"
            class="p-1.5 rounded-lg text-zinc-400 hover:text-rose-400 hover:bg-zinc-800 cursor-pointer"
            title="收藏到我喜欢的音乐"
          >
            <Heart class="w-4 h-4" />
          </button>
          <button
            @click.stop="player.bindTargetTrack = track"
            class="p-1.5 rounded-lg text-zinc-400 hover:text-emerald-400 hover:bg-zinc-800 cursor-pointer"
            title="手动换源并绑定"
          >
            <RefreshCw class="w-4 h-4" />
          </button>
        </div>
      </div>
    </div>
  </div>

  <div
    v-else
    class="bg-[#161923] border border-zinc-800/80 rounded-2xl p-10 text-center text-sm text-zinc-500"
  >
    {{ emptyText || '暂无歌曲数据' }}
  </div>
</template>
