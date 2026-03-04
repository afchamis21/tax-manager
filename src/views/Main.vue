<script setup lang="ts">
import { ref } from 'vue';
import { useRoute } from 'vue-router';
import NavBar from '../components/NavBar.vue';

const isCollapsed = ref(false);
const route = useRoute();

const toggleSidebar = () => {
  isCollapsed.value = !isCollapsed.value;
};
</script>

<template>
  <div class="flex-1 flex bg-linear-to-br from-rose-950 via-indigo-950 to-slate-950 overflow-hidden relative">

    <div class="absolute top-[-10%] left-[-10%] size-125 bg-rose-500/15 blur-[120px] rounded-full pointer-events-none"></div>
    <div class="absolute bottom-[-10%] right-[-10%] size-125 bg-blue-500/10 blur-[120px] rounded-full pointer-events-none"></div>

    <NavBar :is-collapsed="isCollapsed" @toggle="toggleSidebar" />

    <main class="flex-1 flex flex-col z-10 overflow-hidden relative gap-2 pt-4">
      <header class="flex items-center">
        <h1 class="text-2xl font-semibold text-white tracking-wide">{{ route.name }}</h1>
      </header>

      <div class="flex-1 min-h-0 flex flex-col w-full pb-4 pr-4">
        
        <div class="flex-1 flex flex-col overflow-hidden bg-slate-50/20 rounded-lg border-white/40">
          <router-view /> 
        </div>

      </div>
    </main>
  </div>
</template>