import { createRouter, createWebHistory } from "vue-router";
import Login from "./views/Login.vue";
import Main from "./views/Main.vue";

export const routes = {
    login: {
        path: '/',
        name: 'Login',
        component: Login
    },
    main: {
        path: '/main',
        name: 'Main',
        component: Main
    }
} as const

const router = createRouter({
    history: createWebHistory(),
    routes: Object.values(routes)
})

export default router;