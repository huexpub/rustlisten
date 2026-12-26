<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { useRouter } from 'vue-router'
import { CheckCircle2, AlertCircle, Server, ShieldCheck, KeyRound, Loader2 } from 'lucide-vue-next'
import { api } from '../api/client'
import { useSetupStore } from '../stores/setup'

const router = useRouter()
const setup = useSetupStore()

const form = reactive({
  base_url: '',
  username: '',
  password: '',
  mcp_token: '',
  default_quality: '320k',
  auto_cache_metadata: true,
})

const testing = ref(false)
const saving = ref(false)
const statusType = ref<'idle' | 'success' | 'error'>('idle')
const statusMsg = ref('')
const testDetail = ref<string>('')

onMounted(async () => {
  if (!setup.loaded) {
    await setup.fetchStatus()
  }
  if (setup.config) {
    form.base_url = setup.config.base_url || ''
    form.username = setup.config.username || ''
    form.default_quality = setup.config.default_quality || '320k'
    form.auto_cache_metadata = setup.config.auto_cache_metadata ?? true
  }
})

async function handleTest() {
  testing.value = true
  statusType.value = 'idle'
  statusMsg.value = ''
  testDetail.value = ''
  try {
    const res = await api.testConfig({
      base_url: form.base_url,
      username: form.username,
      password: form.password || undefined,
      mcp_token: form.mcp_token || undefined,
      default_quality: form.default_quality,
      auto_cache_metadata: form.auto_cache_metadata,
    })
    statusType.value = 'success'
    const mcpOk = res.mcp?.ok
    statusMsg.value = mcpOk
      ? 'MediaGo REST 与 MCP 连接均测试通过！'
      : 'MediaGo REST 服务连接成功！' + (res.mcp?.skipped ? '（未填写 MCP Token，已跳过 MCP 检测）' : '')
    testDetail.value = JSON.stringify(
      {
        version: res.rest?.version,
        mcp: res.mcp,
      },
      null,
      2,
    )
  } catch (e: any) {
    statusType.value = 'error'
    statusMsg.value = e?.message || '连接测试失败，请检查地址和账号密码'
  } finally {
    testing.value = false
  }
}

async function handleSave() {
  saving.value = true
  statusType.value = 'idle'
  statusMsg.value = ''
  try {
    await setup.save({
      base_url: form.base_url,
      username: form.username,
      password: form.password || undefined,
      mcp_token: form.mcp_token || undefined,
      default_quality: form.default_quality,
      auto_cache_metadata: form.auto_cache_metadata,
    })
    form.password = ''
    form.mcp_token = ''
    statusType.value = 'success'
    statusMsg.value = '配置已保存！正在进入播放器...'
    setTimeout(() => {
      router.push('/')
    }, 500)
  } catch (e: any) {
    statusType.value = 'error'
    statusMsg.value = e?.message || '保存配置失败'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div class="max-w-2xl mx-auto py-8 px-4">
    <div class="mb-6">
      <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-medium mb-3">
        <Server class="w-3.5 h-3.5" />
        <span>MediaGo 服务连接配置</span>
      </div>
      <h1 class="text-2xl font-bold tracking-tight text-zinc-100">
        {{ setup.configured ? '服务配置与偏好' : '欢迎使用 RustListen' }}
      </h1>
      <p class="text-sm text-zinc-400 mt-1.5">
        本软件不内置任何默认服务地址。请填写你自建的 MediaGo 服务地址（支持局域网 IP 或公网域名）及访问凭据后开始使用。
      </p>
    </div>

    <form @submit.prevent="handleSave" class="space-y-5 bg-[#161923] border border-zinc-800 rounded-2xl p-6">
      <div>
        <label class="block text-sm font-medium text-zinc-200 mb-1.5">
          MediaGo 服务地址 <span class="text-rose-400">*</span>
        </label>
        <input
          v-model="form.base_url"
          type="text"
          required
          placeholder="例如：http://10.0.0.254:8080 或 https://media.example.com"
          class="w-full rounded-xl bg-[#0f1117] border border-zinc-700/80 px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-emerald-500"
        />
        <p class="text-xs text-zinc-500 mt-1">支持 HTTP/HTTPS，无需填写末尾斜杠</p>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label class="block text-sm font-medium text-zinc-200 mb-1.5">
            MediaGo 用户名
          </label>
          <input
            v-model="form.username"
            type="text"
            autocomplete="username"
            placeholder="单密码模式可留空"
            class="w-full rounded-xl bg-[#0f1117] border border-zinc-700/80 px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-emerald-500"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-zinc-200 mb-1.5">
            MediaGo 访问密码
            <span v-if="setup.config?.has_password" class="text-xs text-emerald-400 ml-1">(已保存，留空则保持不变)</span>
          </label>
          <input
            v-model="form.password"
            type="password"
            autocomplete="current-password"
            :placeholder="setup.config?.has_password ? '••••••••（留空不修改）' : '若未开启密码访问可留空'"
            class="w-full rounded-xl bg-[#0f1117] border border-zinc-700/80 px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-emerald-500"
          />
        </div>
      </div>

      <div>
        <label class="flex items-center gap-1.5 text-sm font-medium text-zinc-200 mb-1.5">
          <KeyRound class="w-4 h-4 text-zinc-400" />
          <span>MCP Token（可选）</span>
          <span v-if="setup.config?.has_mcp_token" class="text-xs text-emerald-400 ml-1">(已保存，留空则保持不变)</span>
        </label>
        <input
          v-model="form.mcp_token"
          type="password"
          :placeholder="setup.config?.has_mcp_token ? '••••••••（留空不修改）' : 'mg_mcp_... 用于数据源健康检查与网盘无损检索'"
          class="w-full rounded-xl bg-[#0f1117] border border-zinc-700/80 px-3.5 py-2.5 text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none focus:border-emerald-500"
        />
      </div>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-4 pt-2 border-t border-zinc-800/80">
        <div>
          <label class="block text-sm font-medium text-zinc-200 mb-1.5">默认音质</label>
          <select
            v-model="form.default_quality"
            class="w-full rounded-xl bg-[#0f1117] border border-zinc-700/80 px-3.5 py-2.5 text-sm text-zinc-100 focus:outline-none focus:border-emerald-500"
          >
            <option value="128k">标准 (128k)</option>
            <option value="320k">高品 (320k)</option>
            <option value="flac">无损 (FLAC)</option>
            <option value="flac24bit">Hi-Res (FLAC 24bit)</option>
          </select>
        </div>

        <div class="flex items-center justify-between bg-[#0f1117] border border-zinc-800 rounded-xl px-4 py-2.5">
          <div>
            <div class="text-sm font-medium text-zinc-200">本地持久化歌单快照</div>
            <div class="text-xs text-zinc-500">自动缓存榜单与歌单元数据到 SQLite</div>
          </div>
          <input
            v-model="form.auto_cache_metadata"
            type="checkbox"
            class="w-4 h-4 accent-emerald-500 rounded"
          />
        </div>
      </div>

      <div
        v-if="statusType !== 'idle'"
        class="rounded-xl px-4 py-3 text-sm flex items-start gap-2.5"
        :class="
          statusType === 'success'
            ? 'bg-emerald-500/10 border border-emerald-500/30 text-emerald-300'
            : 'bg-rose-500/10 border border-rose-500/30 text-rose-300'
        "
      >
        <CheckCircle2 v-if="statusType === 'success'" class="w-4 h-4 shrink-0 mt-0.5" />
        <AlertCircle v-else class="w-4 h-4 shrink-0 mt-0.5" />
        <div class="min-w-0 flex-1">
          <div>{{ statusMsg }}</div>
          <pre
            v-if="testDetail"
            class="mt-2 text-xs text-zinc-300 bg-black/30 rounded-lg p-2.5 overflow-x-auto max-h-40"
          >{{ testDetail }}</pre>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-3 pt-2">
        <button
          type="button"
          @click="handleTest"
          :disabled="testing || !form.base_url.trim()"
          class="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl text-sm font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-100 disabled:opacity-50 transition-colors cursor-pointer"
        >
          <Loader2 v-if="testing" class="w-4 h-4 animate-spin" />
          <ShieldCheck v-else class="w-4 h-4" />
          <span>测试连接</span>
        </button>

        <button
          type="submit"
          :disabled="saving || !form.base_url.trim()"
          class="inline-flex items-center gap-2 px-5 py-2.5 rounded-xl text-sm font-semibold bg-emerald-500 hover:bg-emerald-400 text-zinc-950 disabled:opacity-50 transition-colors cursor-pointer"
        >
          <Loader2 v-if="saving" class="w-4 h-4 animate-spin" />
          <span>保存并进入播放器</span>
        </button>
      </div>
    </form>
  </div>
</template>
