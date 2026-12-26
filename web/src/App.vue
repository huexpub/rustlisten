<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute, RouterLink, RouterView } from 'vue-router'
import { Compass, Search, Library, Radio, Settings } from 'lucide-vue-next'
import { useSetupStore } from './stores/setup'
import PlayerBar from './components/PlayerBar.vue'
import SourceBindModal from './components/SourceBindModal.vue'

const route = useRoute()
const setup = useSetupStore()

const isSetupOnly = computed(() => !setup.configured && route.name === 'setup')

const navItems = [
  { name: 'discover', label: '发现音乐', to: '/', icon: Compass },
  { name: 'search', label: '搜索', to: '/search', icon: Search },
  { name: 'library', label: '我的曲库', to: '/library', icon: Library },
  { name: 'sources', label: '音源状态', to: '/sources', icon: Radio },
  { name: 'setup', label: '服务配置', to: '/setup', icon: Settings },
]

onMounted(() => {
  if (!setup.loaded) {
    setup.fetchStatus()
  }
})
</script>

<template>
  <div class="h-full flex flex-col bg-[#0f1117] text-zinc-100">
    <!-- Setup-only fullscreen mode when MediaGo is not configured yet -->
    <div v-if="isSetupOnly" class="flex-1 overflow-y-auto">
      <RouterView />
    </div>

    <!-- Main Player Shell -->
    <template v-else>
      <div class="flex-1 flex min-h-0">
        <!-- Desktop Sidebar -->
        <aside class="hidden md:flex w-56 shrink-0 flex-col border-r border-zinc-800/80 bg-[#13161f] p-4">
          <div class="flex items-center gap-2.5 px-2 py-2 mb-6">
            <div class="w-8 h-8 rounded-lg bg-emerald-500/20 border border-emerald-500/40 flex items-center justify-center text-emerald-400 font-bold">
              R
            </div>
            <div>
              <div class="font-semibold tracking-tight text-sm text-zinc-100">RustListen</div>
              <div class="text-[11px] text-zinc-400 truncate max-w-[130px]" :title="setup.config?.base_url">
                {{ setup.config?.base_url || '未配置' }}
              </div>
            </div>
          </div>

          <nav class="flex-1 space-y-1">
            <RouterLink
              v-for="item in navItems"
              :key="item.name"
              :to="item.to"
              class="flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm font-medium transition-colors"
              :class="
                route.name === item.name
                  ? 'bg-emerald-500/15 text-emerald-400'
                  : 'text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/60'
              "
            >
              <component :is="item.icon" class="w-4 h-4 shrink-0" />
              <span>{{ item.label }}</span>
            </RouterLink>
          </nav>

          <div class="pt-4 border-t border-zinc-800/80 text-xs text-zinc-500 px-2">
            Powered by Rust + MediaGo
          </div>
        </aside>

        <!-- Main Content -->
        <main class="flex-1 min-w-0 overflow-y-auto p-4 md:p-6 pb-28 md:pb-6">
          <RouterView />
        </main>
      </div>

      <!-- Bottom Player Bar -->
      <PlayerBar />

      <!-- Mobile Bottom Navigation -->
      <nav class="md:hidden flex items-center justify-around border-t border-zinc-800 bg-[#13161f] px-2 py-1.5 pb-[max(0.375rem,env(safe-area-inset-bottom))]">
        <RouterLink
          v-for="item in navItems"
          :key="item.name"
          :to="item.to"
          class="flex flex-col items-center gap-0.5 px-2 py-1 rounded-md text-[11px]"
          :class="route.name === item.name ? 'text-emerald-400' : 'text-zinc-400'"
        >
          <component :is="item.icon" class="w-4 h-4" />
          <span>{{ item.label }}</span>
        </RouterLink>
      </nav>

      <SourceBindModal />
    </template>
  </div>
</template>
