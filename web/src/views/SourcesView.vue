<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RefreshCw, Radio, Cpu } from 'lucide-vue-next'
import { api } from '../api/client'
import { useSetupStore } from '../stores/setup'

const setup = useSetupStore()
const loading = ref(false)
const restSources = ref<any>(null)
const mcpSources = ref<any>(null)
const err = ref('')

async function loadAll() {
  loading.value = true
  err.value = ''
  try {
    const rest = await api.getSources()
    restSources.value = rest.data
  } catch (e: any) {
    err.value = e?.message || '获取 REST 音乐源失败'
  }

  if (setup.config?.has_mcp_token) {
    try {
      const mcp = await api.getMcpSources()
      mcpSources.value = mcp.data
    } catch (e: any) {
      mcpSources.value = { error: e?.message }
    }
  }
  loading.value = false
}

onMounted(loadAll)
</script>

<template>
  <div class="space-y-5 max-w-5xl mx-auto">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-xl font-bold text-zinc-100">MediaGo 音源与 MCP 状态</h1>
        <p class="text-xs text-zinc-400 mt-0.5">当前连接：{{ setup.config?.base_url }}</p>
      </div>
      <button
        @click="loadAll"
        :disabled="loading"
        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl bg-[#161923] border border-zinc-800 hover:bg-zinc-800 text-xs text-zinc-200 cursor-pointer"
      >
        <RefreshCw class="w-3.5 h-3.5" :class="loading ? 'animate-spin' : ''" />
        <span>刷新状态</span>
      </button>
    </div>

    <div
      v-if="err"
      class="rounded-xl bg-rose-500/10 border border-rose-500/30 px-4 py-3 text-sm text-rose-300"
    >
      {{ err }}
    </div>

    <div class="grid grid-cols-1 lg:grid-cols-2 gap-5">
      <div class="bg-[#161923] border border-zinc-800/80 rounded-2xl p-5">
        <div class="flex items-center gap-2 text-sm font-semibold text-zinc-100 mb-3">
          <Radio class="w-4 h-4 text-emerald-400" />
          <span>REST 音乐源 (/api/music/sources)</span>
        </div>
        <pre class="text-xs text-zinc-300 bg-[#0f1117] rounded-xl p-3 overflow-x-auto max-h-96">{{
          restSources ? JSON.stringify(restSources, null, 2) : '加载中...'
        }}</pre>
      </div>

      <div class="bg-[#161923] border border-zinc-800/80 rounded-2xl p-5">
        <div class="flex items-center gap-2 text-sm font-semibold text-zinc-100 mb-3">
          <Cpu class="w-4 h-4 text-emerald-400" />
          <span>MCP 音乐源状态 (mediago_music_sources)</span>
        </div>
        <pre
          v-if="setup.config?.has_mcp_token"
          class="text-xs text-zinc-300 bg-[#0f1117] rounded-xl p-3 overflow-x-auto max-h-96"
        >{{ mcpSources ? JSON.stringify(mcpSources, null, 2) : '加载中...' }}</pre>
        <div v-else class="text-xs text-zinc-500 py-8 text-center">
          未配置 MCP Token（可在「服务配置」中补充）
        </div>
      </div>
    </div>
  </div>
</template>
