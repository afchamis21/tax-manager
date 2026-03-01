<script setup lang="ts">
import { onMounted, computed, onUnmounted } from 'vue';
import { IToast } from '../types/IToast';

const props = defineProps<IToast & { duration: number }>();
const emit = defineEmits<{
  (e: 'close'): void
}>();

const theme = computed(() => {
  const mapping = {
    success: { bg: 'bg-emerald-500', border: 'border-emerald-600', icon: 'CheckCircle' },
    error:   { bg: 'bg-red-500', border: 'border-red-600', icon: 'XCircle' },
    warn:    { bg: 'bg-amber-500', border: 'border-amber-600', icon: 'AlertTriangle' },
    info:    { bg: 'bg-blue-500', border: 'border-blue-600', icon: 'Info' },
  };
  return mapping[props.level] || mapping.info;
});

let timer: ReturnType<typeof setTimeout>;

onMounted(() => {
  timer = setTimeout(() => {
    emit('close');
  }, props.duration);
});

onUnmounted(() => {
  clearTimeout(timer);
});

</script>

<template>
  <div 
    :class="[
      'relative flex items-center w-80 p-4 mb-3 rounded-lg shadow-2xl border-l-4 text-white overflow-hidden transition-all transform animate-slide-in',
      theme.bg, 
      theme.border
    ]"
  >
    <div class="flex-1 pr-2">
      <div class="flex items-center gap-2">
        <span class="text-xs font-black uppercase opacity-60 tracking-tighter">
          {{ level }}
        </span>
      </div>
      <p class="text-sm font-medium leading-tight">
        {{ message }}
      </p>
    </div>

    <button 
      @click="emit('close')" 
      class="p-1 hover:bg-white/20 rounded transition-colors"
    >
      <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="6" x2="6" y2="18"></line><line x1="6" y1="6" x2="18" y2="18"></line></svg>
    </button>

    <div 
      class="absolute bottom-0 left-0 h-1 bg-white/40 w-full origin-left animate-progress"
      :style="{ animationDuration: `${duration}ms` }"
    ></div>
  </div>
</template>

<style scoped>
@keyframes progress-shrink {
  from { transform: scaleX(1); }
  to { transform: scaleX(0); }
}

.animate-progress {
  animation-name: progress-shrink;
  animation-timing-function: linear;
  animation-fill-mode: forwards;
}
</style>