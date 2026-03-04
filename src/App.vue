<script setup lang="ts">
import { ref } from 'vue';
import ToastContainer from './components/ToastContainer.vue';
import PageControls from './components/PageControls.vue';

const isMaximized = ref(false);


</script>

<template>
  <div 
    :class="[
      'flex flex-col h-screen overflow-hidden bg-stone-900',
      isMaximized ? 'rounded-none' : 'rounded-xl border border-stone-800'
    ]"
  >
    <ToastContainer />
    <PageControls @maximized-change="val => isMaximized = val" />
    
    <div class="flex-1 min-h-0 flex flex-col w-full bg-white">
      <router-view />
    </div>
  </div>
</template>