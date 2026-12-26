import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api, type PublicMediaGoConfig, type UpdateConfigPayload } from '../api/client'

export const useSetupStore = defineStore('setup', () => {
  const loaded = ref(false)
  const configured = ref(false)
  const config = ref<PublicMediaGoConfig | null>(null)

  async function fetchStatus() {
    try {
      const res = await api.getSetupStatus()
      configured.value = res.configured
      config.value = res.config
    } catch {
      configured.value = false
    } finally {
      loaded.value = true
    }
  }

  async function save(payload: UpdateConfigPayload) {
    const res = await api.saveConfig(payload)
    configured.value = res.config.configured
    config.value = res.config
    loaded.value = true
    return res.config
  }

  return { loaded, configured, config, fetchStatus, save }
})
