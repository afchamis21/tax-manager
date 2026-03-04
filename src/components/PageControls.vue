<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { X, Minus, Square, Copy, Calculator } from 'lucide-vue-next';

let unlisten: () => void;
const emit = defineEmits<{
  (e: 'maximized-change', value: boolean): void
}>();

const appWindow = getCurrentWindow();
const isMaximized = ref(false);

const updateState = async () => {
  const maximized = await appWindow.isMaximized();
  isMaximized.value = maximized;
};

watch(isMaximized, (newVal) => {
  emit('maximized-change', newVal);
});

const toggleMax = async () => {
  await appWindow.toggleMaximize();
};

onMounted(async () => {
  await updateState();
  
  unlisten = await appWindow.onResized(() => {
    updateState();
  });
});

onUnmounted(() => {
  if (unlisten) unlisten();
});

const close = () => appWindow.close();
const minimize = () => appWindow.minimize();
</script>

<template>
  <nav data-tauri-drag-region :class="[
    'flex items-center justify-between w-full h-10 px-3 bg-stone-950 text-stone-400 select-none border-b border-stone-800/50 transition-all duration-200',
    isMaximized ? 'rounded-none' : 'rounded-t-xl'
  ]">

    <div class="flex items-center gap-2 pointer-events-none">
      <Calculator class="size-4 text-amber-500" />
      <span class="text-xs font-semibold tracking-tight text-stone-200">TaxManager</span>
    </div>

    <div class="flex items-center">
      <button @click="minimize"
        class="flex items-center justify-center w-10 h-10 hover:bg-stone-800 transition-colors">
        <Minus class="size-3.5" />
      </button>

      <button @click="toggleMax"
        class="flex items-center justify-center w-10 h-10 hover:bg-stone-800 transition-colors">
        <component :is="isMaximized ? Copy : Square" class="size-3" :class="isMaximized ? '-rotate-90' : ''" />
      </button>

      <button @click="close"
        class="flex items-center justify-center w-10 h-10 hover:bg-red-600 hover:text-white transition-colors">
        <X class="size-4" />
      </button>
    </div>
  </nav>
</template>