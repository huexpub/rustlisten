<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Plus, Trash2, History, Database, Heart } from 'lucide-vue-next'
import { api, type SnapshotSummary, type Track, type UserPlaylist } from '../api/client'
import TrackList from '../components/TrackList.vue'

const tab = ref<'playlists' | 'snapshots' | 'history'>('playlists')
const playlists = ref<UserPlaylist[]>([])
const activePlaylistId = ref('favorites')
const playlistTracks = ref<Track[]>([])
const newPlaylistTitle = ref('')

const snapshots = ref<SnapshotSummary[]>([])
const historyTracks = ref<Track[]>([])

async function loadPlaylists() {
  const res = await api.listPlaylists()
  playlists.value = res.playlists || []
  if (playlists.value.length && !playlists.value.find((p) => p.id === activePlaylistId.value)) {
    activePlaylistId.value = playlists.value[0].id
  }
  if (activePlaylistId.value) {
    await loadPlaylistTracks(activePlaylistId.value)
  }
}

async function loadPlaylistTracks(id: string) {
  activePlaylistId.value = id
  const res = await api.getPlaylistTracks(id)
  playlistTracks.value = res.tracks || []
}

async function createPlaylist() {
  const title = newPlaylistTitle.value.trim()
  if (!title) return
  await api.createPlaylist(title)
  newPlaylistTitle.value = ''
  await loadPlaylists()
}

async function deletePlaylist(id: string) {
  await api.deletePlaylist(id)
  await loadPlaylists()
}

async function loadSnapshots() {
  const res = await api.listSnapshots()
  snapshots.value = res.snapshots || []
}

async function removeSnapshot(key: string) {
  await api.deleteSnapshot(key)
  await loadSnapshots()
}

async function loadHistory() {
  const res = await api.listHistory(100)
  historyTracks.value = (res.items || []).map((i) => i.track)
}

function switchTab(t: 'playlists' | 'snapshots' | 'history') {
  tab.value = t
  if (t === 'playlists') loadPlaylists()
  if (t === 'snapshots') loadSnapshots()
  if (t === 'history') loadHistory()
}

onMounted(() => {
  loadPlaylists()
})
</script>

<template>
  <div class="space-y-5 max-w-6xl mx-auto">
    <div class="flex flex-wrap items-center gap-2">
      <button
        @click="switchTab('playlists')"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-sm font-medium cursor-pointer"
        :class="tab === 'playlists' ? 'bg-emerald-500 text-zinc-950' : 'bg-[#161923] text-zinc-300'"
      >
        <Heart class="w-4 h-4" />
        <span>我的歌单</span>
      </button>
      <button
        @click="switchTab('snapshots')"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-sm font-medium cursor-pointer"
        :class="tab === 'snapshots' ? 'bg-emerald-500 text-zinc-950' : 'bg-[#161923] text-zinc-300'"
      >
        <Database class="w-4 h-4" />
        <span>本地快照缓存</span>
      </button>
      <button
        @click="switchTab('history')"
        class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl text-sm font-medium cursor-pointer"
        :class="tab === 'history' ? 'bg-emerald-500 text-zinc-950' : 'bg-[#161923] text-zinc-300'"
      >
        <History class="w-4 h-4" />
        <span>播放历史</span>
      </button>
    </div>

    <!-- My Playlists -->
    <div v-if="tab === 'playlists'" class="grid grid-cols-1 lg:grid-cols-4 gap-5">
      <div class="space-y-3">
        <form @submit.prevent="createPlaylist" class="flex gap-2">
          <input
            v-model="newPlaylistTitle"
            type="text"
            placeholder="新建歌单名称..."
            class="flex-1 rounded-xl bg-[#161923] border border-zinc-800 px-3 py-2 text-xs text-zinc-100 focus:outline-none focus:border-emerald-500"
          />
          <button
            type="submit"
            class="px-3 py-2 rounded-xl bg-emerald-500 hover:bg-emerald-400 text-zinc-950 cursor-pointer"
          >
            <Plus class="w-4 h-4" />
          </button>
        </form>

        <div class="bg-[#161923] border border-zinc-800/80 rounded-2xl divide-y divide-zinc-800/60 overflow-hidden">
          <div
            v-for="pl in playlists"
            :key="pl.id"
            @click="loadPlaylistTracks(pl.id)"
            class="flex items-center justify-between gap-2 px-3.5 py-3 cursor-pointer hover:bg-zinc-800/40"
            :class="activePlaylistId === pl.id ? 'bg-emerald-500/10 text-emerald-400' : 'text-zinc-200'"
          >
            <div class="min-w-0 flex-1">
              <div class="text-sm font-medium truncate">{{ pl.title }}</div>
              <div class="text-[11px] text-zinc-500">{{ pl.track_count }} 首歌曲</div>
            </div>
            <button
              v-if="pl.id !== 'favorites'"
              @click.stop="deletePlaylist(pl.id)"
              class="p-1 text-zinc-500 hover:text-rose-400 cursor-pointer"
            >
              <Trash2 class="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      </div>

      <div class="lg:col-span-3">
        <TrackList :tracks="playlistTracks" empty-text="该歌单暂无歌曲，去发现页或搜索页点击红心收藏吧" />
      </div>
    </div>

    <!-- Local Snapshots -->
    <div v-else-if="tab === 'snapshots'" class="bg-[#161923] border border-zinc-800/80 rounded-2xl divide-y divide-zinc-800/60 overflow-hidden">
      <div
        v-for="snap in snapshots"
        :key="snap.cache_key"
        class="flex items-center justify-between gap-4 px-4 py-3"
      >
        <div class="min-w-0">
          <div class="text-sm font-medium text-zinc-100 truncate">{{ snap.title }}</div>
          <div class="text-xs text-zinc-500 truncate">
            {{ snap.kind }} · {{ snap.cache_key }} · 更新于 {{ snap.updated_at }}
          </div>
        </div>
        <button
          @click="removeSnapshot(snap.cache_key)"
          class="p-1.5 rounded-lg text-zinc-400 hover:text-rose-400 hover:bg-zinc-800 cursor-pointer"
        >
          <Trash2 class="w-4 h-4" />
        </button>
      </div>
      <div v-if="!snapshots.length" class="p-10 text-center text-sm text-zinc-500">
        暂无本地缓存快照
      </div>
    </div>

    <!-- Play History -->
    <TrackList v-else :tracks="historyTracks" empty-text="暂无播放历史" />
  </div>
</template>
