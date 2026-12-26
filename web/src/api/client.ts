export interface PublicMediaGoConfig {
  configured: boolean
  base_url: string
  username: string
  has_password: boolean
  has_mcp_token: boolean
  default_quality: string
  auto_cache_metadata: boolean
}

export interface UpdateConfigPayload {
  base_url: string
  username?: string
  password?: string
  clear_password?: boolean
  mcp_token?: string
  clear_mcp_token?: boolean
  default_quality?: string
  auto_cache_metadata?: boolean
}

export interface Track {
  track_key: string
  id: string
  songmid: string
  source: string
  name: string
  singer: string
  album_name: string
  cover_url: string
  interval: string
  duration_sec?: number | null
  raw?: Record<string, any>
}

export interface UserPlaylist {
  id: string
  title: string
  cover_url: string
  description: string
  track_count: number
  created_at: string
  updated_at: string
}

export interface SnapshotSummary {
  cache_key: string
  kind: string
  title: string
  cover_url: string
  source: string
  updated_at: string
}

export interface ResolveResult {
  ok: boolean
  track_key: string
  matched_source: string
  matched_songmid: string
  matched_id: string
  from_binding: boolean
  stream_url: string
  direct_url: string
}

function getApiBase(): string {
  const injected = (window as unknown as { __RUSTLISTEN_API_BASE__?: string })
    .__RUSTLISTEN_API_BASE__
  return injected || import.meta.env.VITE_API_BASE || ''
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${getApiBase()}${path}`, {
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers || {}),
    },
    ...init,
  })
  const data = await res.json().catch(() => ({}))
  if (!res.ok || data?.ok === false) {
    const err = new Error(data?.error || `请求失败 (HTTP ${res.status})`) as Error & {
      code?: string
      status?: number
    }
    err.code = data?.code
    err.status = res.status
    throw err
  }
  return data as T
}

export const api = {
  // Setup & Config
  getSetupStatus: () =>
    request<{ ok: boolean; configured: boolean; config: PublicMediaGoConfig }>('/api/setup/status'),
  saveConfig: (payload: UpdateConfigPayload) =>
    request<{ ok: boolean; config: PublicMediaGoConfig }>('/api/setup/config', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  testConfig: (payload: UpdateConfigPayload) =>
    request<{ ok: boolean; rest: Record<string, any>; mcp: Record<string, any> }>('/api/setup/test', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),

  // Music Discovery & Playback
  getSources: () => request<{ ok: boolean; data: any }>('/api/music/sources'),
  getCharts: (params?: Record<string, string>) => {
    const qs = params ? `?${new URLSearchParams(params).toString()}` : ''
    return request<{ ok: boolean; from_cache: boolean; tracks: Track[]; raw: any }>(
      `/api/music/charts${qs}`,
    )
  },
  getPlaylistSquare: (params?: Record<string, string>) => {
    const qs = params ? `?${new URLSearchParams(params).toString()}` : ''
    return request<{ ok: boolean; from_cache: boolean; raw: any }>(`/api/music/playlists/square${qs}`)
  },
  getPlaylistDetail: (params: Record<string, string>) => {
    const qs = new URLSearchParams(params).toString()
    return request<{ ok: boolean; from_cache: boolean; tracks: Track[]; raw: any }>(
      `/api/music/playlists/detail?${qs}`,
    )
  },
  searchTracks: (q: string, source?: string) => {
    const p = new URLSearchParams({ q })
    if (source) p.set('source', source)
    return request<{ ok: boolean; tracks: Track[]; raw: any }>(`/api/music/search?${p.toString()}`)
  },
  getLyric: (
    track: Track,
    opts?: { name?: string; singer?: string; refresh?: boolean },
  ) => {
    const p = new URLSearchParams({
      id: track.id || track.songmid,
      songmid: track.songmid || track.id,
      source: track.source,
      name: opts?.name ?? track.name,
      singer: opts?.singer ?? track.singer,
    })
    if (opts?.refresh) p.set('refresh', '1')
    return request<{
      ok: boolean
      lyric: string
      tlyric: string
      lyric_source: string
      from_cache: boolean
    }>(`/api/music/lyric?${p.toString()}`)
  },
  resolveTrack: (track: Track, skipBinding = false) =>
    request<ResolveResult>('/api/music/resolve', {
      method: 'POST',
      body: JSON.stringify({
        ...track,
        skip_binding: skipBinding,
      }),
    }),
  bindTrackSource: (track: Track, candidate: Track) =>
    request<{ ok: boolean }>('/api/music/bind', {
      method: 'POST',
      body: JSON.stringify({
        track_key: track.track_key,
        title: track.name,
        artist: track.singer,
        candidate,
      }),
    }),

  // Local Library & Snapshots
  listPlaylists: () => request<{ ok: boolean; playlists: UserPlaylist[] }>('/api/library/playlists'),
  createPlaylist: (title: string, description = '') =>
    request<{ ok: boolean; playlist: UserPlaylist }>('/api/library/playlists', {
      method: 'POST',
      body: JSON.stringify({ title, description }),
    }),
  deletePlaylist: (id: string) =>
    request<{ ok: boolean }>(`/api/library/playlists/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    }),
  getPlaylistTracks: (id: string) =>
    request<{ ok: boolean; tracks: Track[] }>(`/api/library/playlists/${encodeURIComponent(id)}/tracks`),
  addTrackToPlaylist: (id: string, track: Track) =>
    request<{ ok: boolean }>(`/api/library/playlists/${encodeURIComponent(id)}/tracks`, {
      method: 'POST',
      body: JSON.stringify({ track_key: track.track_key, track }),
    }),
  removeTrackFromPlaylist: (id: string, trackKey: string) =>
    request<{ ok: boolean }>(
      `/api/library/playlists/${encodeURIComponent(id)}/tracks/${encodeURIComponent(trackKey)}`,
      { method: 'DELETE' },
    ),
  listSnapshots: (kind?: string) => {
    const qs = kind ? `?kind=${encodeURIComponent(kind)}` : ''
    return request<{ ok: boolean; snapshots: SnapshotSummary[] }>(`/api/library/snapshots${qs}`)
  },
  deleteSnapshot: (cacheKey: string) =>
    request<{ ok: boolean }>(`/api/library/snapshots/${encodeURIComponent(cacheKey)}`, {
      method: 'DELETE',
    }),
  listHistory: (limit = 100) =>
    request<{ ok: boolean; items: { id: number; track_key: string; track: Track; played_at: string }[] }>(
      `/api/library/history?limit=${limit}`,
    ),

  // MCP Tools (Optional)
  getMcpSources: () => request<{ ok: boolean; data: any }>('/api/mcp/sources'),
  searchCloudDrive: (kw: string) =>
    request<{ ok: boolean; data: any }>(`/api/mcp/clouddrive?kw=${encodeURIComponent(kw)}`),
}

export function resolveStreamUrl(relativeUrl: string): string {
  return `${getApiBase()}${relativeUrl}`
}
