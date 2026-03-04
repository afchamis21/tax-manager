<script setup lang="ts">
import type { Component } from 'vue';
import { useRoute } from 'vue-router';

defineProps<{
  icon: Component;
  label: string;
  to: string;
  isCollapsed: boolean;
}>();

const route = useRoute();
</script>

<template>
  <RouterLink
    :to="to"
    class="flex items-center px-4 py-3 rounded-xl transition-colors cursor-pointer"
    :class="route.path === to ? 'bg-white/15 text-white shadow-sm' : 'text-slate-300 hover:bg-white/10 hover:text-white'"
  >
    <component :is="icon" class="size-5 shrink-0" />
    
    <span class="whitespace-nowrap font-medium overflow-hidden transition-all duration-300 ease-in-out"
      :class="isCollapsed ? 'max-w-0 opacity-0 ml-0' : 'max-w-50 opacity-100 ml-4'">
      {{ label }}
    </span>
  </RouterLink>
</template>