import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from './stores/auth'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', redirect: '/history' },
    {
      path: '/login',
      name: 'login',
      component: () => import('./views/LoginView.vue'),
      meta: { public: true },
    },
    {
      path: '/forgot-password',
      name: 'forgot-password',
      component: () => import('./views/ForgotPasswordView.vue'),
      meta: { public: true },
    },
    {
      path: '/reset-password',
      name: 'reset-password',
      component: () => import('./views/ResetPasswordView.vue'),
      meta: { public: true },
    },
    {
      path: '/history',
      name: 'history',
      component: () => import('./views/HistoryView.vue'),
    },
    {
      path: '/favourites',
      name: 'favourites',
      component: () => import('./views/FavouritesView.vue'),
    },
    {
      path: '/backup',
      name: 'backup',
      component: () => import('./views/BackupView.vue'),
    },
    {
      path: '/manga/:id',
      name: 'manga-detail',
      component: () => import('./views/MangaDetailView.vue'),
      meta: { public: true },
    },
    { path: '/:pathMatch(.*)*', redirect: '/history' },
  ],
})

router.beforeEach((to) => {
  const auth = useAuthStore()

  if (auth.isAuthenticated.value && to.name === 'login') {
    return { name: 'history' }
  }
  if (!auth.isAuthenticated.value && !to.meta.public) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
})

export default router
