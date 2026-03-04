import { createRouter, createWebHistory, RouteRecordRaw } from "vue-router";
import Login from "./views/Login.vue";
import Main from "./views/Main.vue";
import Dashboard from "./views/main/Dashboard.vue";
import { useSessionStore } from "./stores/session-store";
import Configs from "./views/main/Configs.vue";

export const routes = {
    login: {
        path: '/',
        name: 'Login',
        component: Login,
        meta: { requiresAuth: false }
    },
    main: {
        path: '/main',
        name: 'Main',
        component: Main,
        meta: { requiresAuth: true },
        children: [{
            path: 'dashboard',
            name: 'Dashboard',
            component: Dashboard
        }, {
            path: 'configs',
            name: 'Configuration',
            component: Configs
        }]

    }
} satisfies Record<string, RouteRecordRaw>

const router = createRouter({
    history: createWebHistory(),
    routes: Object.values(routes)
})

router.beforeEach(async (to, _) => {
    const sessionStore = useSessionStore();

    if (to.meta.requiresAuth === undefined) {
        return true;
    }

    const isAuthorized = await sessionStore.checkAuth();

    if (!to.meta.requiresAuth && isAuthorized) {
        return { name: 'Dashboard' }
    }

    if (to.meta.requiresAuth && !isAuthorized) {
        return { name: 'Login' };
    }

    return true;
})

export default router;