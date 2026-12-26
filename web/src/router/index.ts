import { createRouter, createWebHashHistory } from 'vue-router'
import { useSetupStore } from '../stores/setup'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/setup',
      name: 'setup',
      component: () => import('../views/SetupView.vue'),
      meta: { public: true },
    },
    {
      path: '/',
      name: 'discover',
      component: () => import('../views/DiscoverView.vue'),
    },
    {
      path: '/search',
      name: 'search',
      component: () => import('../views/SearchView.vue'),
    },
    {
      path: '/library',
      name: 'library',
      component: () => import('../views/LibraryView.vue'),
    },
    {
      path: '/sources',
      name: 'sources',
      component: () => import('../views/SourcesView.vue'),
    },
  ],
})

router.beforeEach(async (to) => {
  const setup = useSetupStore()
  if (!setup.loaded) {
    await setup.fetchStatus()
  }
  // Enforce MediaGo server configuration before using the player
  if (!setup.configured && !to.meta.public) {
    return { name: 'setup' }
  }
  return true
})

export default router
