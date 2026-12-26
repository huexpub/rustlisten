import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, resolveStreamUrl, type Track } from '../api/client'

export type LoopMode = 'list' | 'single' | 'shuffle'

export interface LyricLine {
  time: number
  text: string
  trans?: string
}

export const usePlayerStore = defineStore('player', () => {
  const audio = new Audio()
  audio.preload = 'metadata'

  const queue = ref<Track[]>([])
  const currentIndex = ref(-1)
  const isPlaying = ref(false)
  const isLoading = ref(false)
  const errorMsg = ref('')
  const currentTime = ref(0)
  const duration = ref(0)
  const volume = ref(0.85)
  const loopMode = ref<LoopMode>('list')
  const matchedSource = ref('')
  const fromBinding = ref(false)
  const lyrics = ref<LyricLine[]>([])
  const lyricSource = ref('')
  const lyricsLoading = ref(false)
  const showLyrics = ref(false)
  const showQueue = ref(false)
  const bindTargetTrack = ref<Track | null>(null)

  audio.volume = volume.value

  const currentTrack = computed<Track | null>(() =>
    currentIndex.value >= 0 && currentIndex.value < queue.value.length
      ? queue.value[currentIndex.value]
      : null,
  )

  const activeLyricIndex = computed(() => {
    if (!lyrics.value.length) return -1
    let idx = 0
    for (let i = 0; i < lyrics.value.length; i++) {
      if (currentTime.value >= lyrics.value[i].time) {
        idx = i
      } else {
        break
      }
    }
    return idx
  })

  const currentLyricText = computed(() => {
    const idx = activeLyricIndex.value
    if (idx < 0 || idx >= lyrics.value.length) return ''
    return lyrics.value[idx].text
  })

  audio.addEventListener('timeupdate', () => {
    currentTime.value = audio.currentTime || 0
  })
  audio.addEventListener('durationchange', () => {
    duration.value = Number.isFinite(audio.duration) ? audio.duration : 0
  })
  audio.addEventListener('play', () => {
    isPlaying.value = true
  })
  audio.addEventListener('pause', () => {
    isPlaying.value = false
  })
  audio.addEventListener('ended', () => {
    if (loopMode.value === 'single') {
      audio.currentTime = 0
      audio.play().catch(() => {})
    } else {
      next()
    }
  })
  audio.addEventListener('error', () => {
    isLoading.value = false
    isPlaying.value = false
    errorMsg.value = '音频加载失败，可点击「换源」手动绑定其他音源'
  })

  async function playTrack(track: Track, newQueue?: Track[]) {
    if (newQueue && newQueue.length) {
      queue.value = [...newQueue]
      const idx = queue.value.findIndex((t) => t.track_key === track.track_key)
      currentIndex.value = idx >= 0 ? idx : 0
    } else {
      const idx = queue.value.findIndex((t) => t.track_key === track.track_key)
      if (idx >= 0) {
        currentIndex.value = idx
      } else {
        queue.value.push(track)
        currentIndex.value = queue.value.length - 1
      }
    }
    await loadAndPlayCurrent()
  }

  async function loadAndPlayCurrent(skipBinding = false) {
    const track = currentTrack.value
    if (!track) return

    isLoading.value = true
    errorMsg.value = ''
    lyrics.value = []
    lyricSource.value = ''
    matchedSource.value = ''
    fromBinding.value = false

    try {
      const resolved = await api.resolveTrack(track, skipBinding)
      matchedSource.value = resolved.matched_source
      fromBinding.value = resolved.from_binding

      audio.src = resolveStreamUrl(resolved.stream_url)
      await audio.play()
      updateMediaSession(track)
      fetchLyrics(track)
    } catch (e: any) {
      errorMsg.value = e?.message || '解析播放地址失败'
      isPlaying.value = false
    } finally {
      isLoading.value = false
    }
  }

  async function fetchLyrics(
    track: Track,
    opts?: { name?: string; singer?: string; refresh?: boolean },
  ) {
    lyricsLoading.value = true
    try {
      const res = await api.getLyric(track, opts)
      lyricSource.value = res.lyric_source || ''
      if (res.lyric && res.lyric.trim()) {
        lyrics.value = parseLrcWithTranslation(res.lyric, res.tlyric || '')
      } else {
        lyrics.value = []
      }
    } catch {
      lyrics.value = []
      lyricSource.value = ''
    } finally {
      lyricsLoading.value = false
    }
  }

  function togglePlay() {
    if (!currentTrack.value) return
    if (audio.paused) {
      audio.play().catch(() => {})
    } else {
      audio.pause()
    }
  }

  function seek(sec: number) {
    if (Number.isFinite(sec)) {
      audio.currentTime = sec
      currentTime.value = sec
    }
  }

  function setVolume(val: number) {
    volume.value = Math.max(0, Math.min(1, val))
    audio.volume = volume.value
  }

  function cycleLoopMode() {
    const modes: LoopMode[] = ['list', 'single', 'shuffle']
    const idx = modes.indexOf(loopMode.value)
    loopMode.value = modes[(idx + 1) % modes.length]
  }

  function next() {
    if (!queue.value.length) return
    if (loopMode.value === 'shuffle' && queue.value.length > 1) {
      let nextIdx = currentIndex.value
      while (nextIdx === currentIndex.value) {
        nextIdx = Math.floor(Math.random() * queue.value.length)
      }
      currentIndex.value = nextIdx
    } else {
      currentIndex.value = (currentIndex.value + 1) % queue.value.length
    }
    loadAndPlayCurrent()
  }

  function prev() {
    if (!queue.value.length) return
    currentIndex.value = (currentIndex.value - 1 + queue.value.length) % queue.value.length
    loadAndPlayCurrent()
  }

  function removeFromQueue(idx: number) {
    if (idx < 0 || idx >= queue.value.length) return
    queue.value.splice(idx, 1)
    if (idx < currentIndex.value) {
      currentIndex.value -= 1
    } else if (idx === currentIndex.value) {
      if (queue.value.length === 0) {
        audio.pause()
        currentIndex.value = -1
      } else {
        currentIndex.value = Math.min(idx, queue.value.length - 1)
        loadAndPlayCurrent()
      }
    }
  }

  function updateMediaSession(track: Track) {
    if ('mediaSession' in navigator) {
      navigator.mediaSession.metadata = new MediaMetadata({
        title: track.name,
        artist: track.singer,
        album: track.album_name || 'RustListen',
        artwork: track.cover_url ? [{ src: track.cover_url, sizes: '512x512', type: 'image/jpeg' }] : [],
      })
      navigator.mediaSession.setActionHandler('play', () => audio.play().catch(() => {}))
      navigator.mediaSession.setActionHandler('pause', () => audio.pause())
      navigator.mediaSession.setActionHandler('previoustrack', prev)
      navigator.mediaSession.setActionHandler('nexttrack', next)
    }
  }

  return {
    queue,
    currentIndex,
    currentTrack,
    isPlaying,
    isLoading,
    errorMsg,
    currentTime,
    duration,
    volume,
    loopMode,
    matchedSource,
    fromBinding,
    lyrics,
    lyricSource,
    lyricsLoading,
    activeLyricIndex,
    currentLyricText,
    showLyrics,
    showQueue,
    bindTargetTrack,
    playTrack,
    loadAndPlayCurrent,
    fetchLyrics,
    togglePlay,
    seek,
    setVolume,
    cycleLoopMode,
    next,
    prev,
    removeFromQueue,
  }
})

function parseLrcWithTranslation(lrc: string, tlyric: string): LyricLine[] {
  const main = parseLrc(lrc)
  if (!main.length) {
    // Fallback for plain text (unsynced) lyrics
    return lrc
      .split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean)
      .map((text) => ({ time: -1, text }))
  }

  if (tlyric.trim()) {
    const transLines = parseLrc(tlyric)
    const transMap = new Map<number, string>()
    for (const t of transLines) {
      transMap.set(Math.round(t.time * 2), t.text)
    }
    for (const line of main) {
      const matched = transMap.get(Math.round(line.time * 2))
      if (matched) line.trans = matched
    }
  }
  return main
}

function parseLrc(lrc: string): LyricLine[] {
  const lines: LyricLine[] = []
  const re = /\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]/g
  for (const rawLine of lrc.split(/\r?\n/)) {
    const matches = [...rawLine.matchAll(re)]
    if (!matches.length) continue
    const text = rawLine.replace(re, '').trim()
    if (!text) continue
    for (const m of matches) {
      const min = Number(m[1])
      const sec = Number(m[2])
      const ms = m[3] ? Number(m[3].padEnd(3, '0')) : 0
      lines.push({ time: min * 60 + sec + ms / 1000, text })
    }
  }
  return lines.sort((a, b) => a.time - b.time)
}
