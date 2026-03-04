import { defineStore } from "pinia";
import { ISession } from "../types/ISession";
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useRouter } from "vue-router";

export const useSessionStore = defineStore('session', () => {
    const router = useRouter()
    const session = ref<ISession | null>(null);
    const isLoading = ref(false);

    const isAuthenticated = computed(() => {
        if (!session.value) return false;

        const expirationTime = new Date(session.value.expires_at).getTime();
        return Date.now() < expirationTime;
    });

    // Actions
    async function fetchSession() {
        isLoading.value = true;
        try {
            // Rust's Option<Session> maps cleanly to (Session | null) in JS/TS
            const result = await invoke<ISession | null>('get_session');
            session.value = result;
        } catch (error) {
            console.error("Failed to fetch session from Tauri:", error);
            session.value = null;
        } finally {
            isLoading.value = false;
        }
    }

    async function checkAuth(): Promise<boolean> {
        if (!session.value) {
            await fetchSession();
        }

        return isAuthenticated.value;
    }

    async function logout(): Promise<void> {
        isLoading.value = true;

        try {
            await invoke<void>('logout');
        } catch (error) {
            console.error("Failed to logout on Tauri:", error);
        } finally {
            isLoading.value = false;
        }

        session.value = null;

        await router.replace('/login')
    }

    return {
        session,
        isLoading,
        isAuthenticated,
        fetchSession,
        checkAuth
    };
});