<script setup lang="ts">
import { Calculator, ChevronLeft, ChevronRight, Cog, LayoutDashboard, LogOut } from 'lucide-vue-next';
import { useRouter } from 'vue-router';
import NavItem from './NavItem.vue';

defineProps<{
  isCollapsed: boolean;
}>();

const emit = defineEmits<{
  (e: 'toggle'): void;
}>();

const router = useRouter();

const logout = () => {
  router.replace("/");
};
</script>

<template>
  <aside class="relative flex flex-col h-full transition-all duration-300 ease-in-out z-10"
    :class="isCollapsed ? 'w-20' : 'w-64'">
    
    <div class="flex items-center h-16 px-4 shrink-0 relative">
      <div class="flex items-center text-white overflow-hidden transition-all duration-300 ease-in-out"
           :class="isCollapsed ? 'max-w-0 opacity-0' : 'max-w-50 opacity-100'">
        <Calculator class="shrink-0 size-6 mr-3" />
        <span class="font-bold tracking-wider whitespace-nowrap">TaxManager</span>
      </div>

      <button @click="emit('toggle')"
        class="absolute right-4 p-2 rounded-lg text-slate-400 hover:text-white hover:bg-white/10 transition-colors flex items-center justify-center shrink-0">
        <ChevronRight v-if="isCollapsed" class="size-5" />
        <ChevronLeft v-else class="size-5" />
      </button>
    </div>

    <nav class="flex-1 py-6 px-3 space-y-2 overflow-y-auto overflow-x-hidden">
      <NavItem :icon="LayoutDashboard" label="Dashboard" :isCollapsed="isCollapsed" to="/main/dashboard" />
      <NavItem :icon="Cog" label="Configuration" :isCollapsed="isCollapsed" to="/main/configs" />
    </nav>

    <div class="p-4 border-t border-white/10 shrink-0">
      <button @click="logout"
        class="flex items-center px-4 py-3 w-full rounded-xl text-rose-400 hover:bg-rose-500/10 hover:text-rose-300 transition-colors">
        <LogOut class="size-5 shrink-0" />
        <span class="whitespace-nowrap font-medium overflow-hidden transition-all duration-300 ease-in-out text-left"
          :class="isCollapsed ? 'max-w-0 opacity-0 ml-0' : 'max-w-50 opacity-100 ml-4'">
          Logout
        </span>
      </button>
    </div>
  </aside>
</template>