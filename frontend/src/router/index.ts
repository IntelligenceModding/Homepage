import { createRouter, createWebHistory } from 'vue-router';
import { requestBackend } from '@/scripts/data';
import { useUserStore } from '@/stores/user';
import Homepage from '@/views/Homepage.vue';
import Blog from '@/views/Blog.vue';
import Team from '@/views/Team.vue';
import Login from '@/views/Login.vue';

const routes = [
  {
    name: 'Homepage',
    path: '/',
    component: Homepage,
    meta: { title: 'Intelligence Modding — Projects' },
  },
  {
    name: 'ProjectDetail',
    path: '/projects/:slug',
    component: () => import('@/views/ProjectDetail.vue'),
    meta: { title: 'Project — Intelligence Modding' },
  },
  {
    name: 'Blog',
    path: '/blog',
    component: Blog,
    meta: { needsAuth: false, title: 'Blog — Intelligence Modding' },
  },
  {
    name: 'BlogDetail',
    path: '/blog/:slug',
    component: () => import('@/views/BlogDetail.vue'),
    meta: { needsAuth: false, title: 'Article — Intelligence Modding' },
  },
  {
    name: 'Team',
    path: '/team',
    alias: ['/about', '/partners'],
    component: Team,
    meta: { needsAuth: false, title: 'About Us — Intelligence Modding' },
  },
  {
    name: 'Imprint',
    path: '/imprint',
    component: () => import('@/views/Legal.vue'),
    meta: { legalType: 'imprint', title: 'Imprint — Intelligence Modding' },
  },
  {
    name: 'Privacy',
    path: '/privacy',
    alias: ['/accessibility'],
    component: () => import('@/views/Legal.vue'),
    meta: { legalType: 'privacy', title: 'Privacy Policy — Intelligence Modding' },
  },
  {
    name: 'Studio',
    path: '/studio',
    alias: ['/editor'],
    component: () => import('@/views/Studio.vue'),
    meta: { needsAuth: false, title: 'Content Editor — Intelligence Modding' },
  },
  {
    name: 'StudioProjects',
    path: '/studio/projects/:slug?',
    component: () => import('@/views/Studio.vue'),
    meta: { needsAuth: false, title: 'Project Editor — Intelligence Modding' },
  },
  {
    name: 'StudioPosts',
    path: '/studio/posts/:slug?',
    component: () => import('@/views/Studio.vue'),
    meta: { needsAuth: false, title: 'Blog Editor — Intelligence Modding' },
  },
  {
    name: 'Login',
    path: '/login',
    component: Login,
    meta: { layout: 'empty', title: 'Sign In — Intelligence Modding' },
  },
  {
    path: '/:pathMatch(.*)*',
    redirect: { name: 'Homepage' },
  },
];

export const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior(to, _from, savedPosition) {
    if (savedPosition) return savedPosition;
    if (to.hash) return { el: to.hash, behavior: 'smooth' };
    return { top: 0 };
  },
});

router.beforeEach(async (to) => {
  if (typeof to.meta.title === 'string') {
    document.title = to.meta.title;
  }

  const needsAuth = Boolean(to.meta.needsAuth);
  const isLoginRoute = to.name === 'Login';

  // Skip backend round-trips on public pages when backend may not be running
  if (!needsAuth && !isLoginRoute) {
    return true;
  }

  const userStore = useUserStore();
  const token = userStore.token;

  if (!token) {
    if (needsAuth) {
      return { name: 'Login' };
    }
    return true;
  }

  try {
    const response = await requestBackend('GET', 'auth/me', null, token);
    if (!response.ok) {
      userStore.logout();
      return needsAuth ? { name: 'Login' } : true;
    }
    if (isLoginRoute) {
      return { name: 'Homepage' };
    }
  } catch {
    // Backend offline: clear stale session if accessing protected routes
    if (needsAuth) {
      userStore.logout();
      return { name: 'Login' };
    }
  }

  return true;
});
