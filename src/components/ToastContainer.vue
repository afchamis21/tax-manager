<script setup lang="ts">
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import { onMounted, onUnmounted, ref } from 'vue';
import { IToast } from '../types/IToast';
import Toast from './Toast.vue';

const listeners = ref<UnlistenFn[]>([])
const toasts = ref<(IToast & {id: number})[]>([])

let nextId = 0;

function removeToast(id: number) {
    toasts.value = toasts.value.filter(t => t.id !== id)
}

onMounted(async () => {
  const unlistenToast = await listen<IToast>('toast', (event) => {
    toasts.value = [...toasts.value, {...event.payload, id: nextId++}]
  })

  listeners.value = [...listeners.value, unlistenToast]
})

onUnmounted(() => {
  listeners.value.forEach(fn => fn())
})

</script>

<template>
  <div class="fixed z-50 right-0 top-10 p-4 w-96 pointer-events-none flex flex-col items-end">
    <TransitionGroup name="toast-list">
      <Toast 
        v-for="toast in toasts" 
        :key="toast.id" 
        v-bind="toast"
        :duration="5000" 
        @close="removeToast(toast.id)"
        class="pointer-events-auto" 
      />
    </TransitionGroup>
  </div>
</template>

<style scoped>
/* 1. Entering stage */
.toast-list-enter-from {
  opacity: 0;
  transform: translateX(100%);
}

/* 2. Leaving stage */
.toast-list-leave-to {
  opacity: 0;
  transform: scale(0.9);
}

/* 3. Transition duration for all states */
.toast-list-enter-active,
.toast-list-leave-active,
.toast-list-move {
  transition: all 0.4s cubic-bezier(0.16, 1, 0.3, 1);
}

/* 4. Ensure leaving items are taken out of flow so others can slide up */
.toast-list-leave-active {
  position: absolute;
}
</style>