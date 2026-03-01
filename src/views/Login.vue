<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core';
import { Calculator } from 'lucide-vue-next';
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import { routes } from '../router';

const router = useRouter();

const email = ref('')
const password = ref('')

const handleSubmit = async (e: SubmitEvent) => {
  e.preventDefault();

  if (!email.value || !password.value) return;

  try {
    const success = await invoke<boolean>('login', { 
      email: email.value, 
      password: password.value 
    });

    if (success) {
      console.log("Login successful! Redirecting...");
      router.replace(routes.main.path)
    }
  } catch (error) {
    // This catches the "Err" variant if you used Result<T, String> in Rust
    console.error("Login command failed:", error);
  }
};
</script>
<template>
  <div class="w-full h-full bg-slate-950 flex flex-col items-center justify-center relative overflow-hidden selection:bg-amber-500/30">
    
    <div class="absolute top-[-10%] left-[-10%] size-150 bg-amber-500/10 blur-[120px] rounded-full"></div>
    <div class="absolute bottom-[-10%] right-[-10%] size-150 bg-blue-600/10 blur-[120px] rounded-full"></div>

    <div class="z-10 w-full max-w-md px-8 py-12">
      <div class="mb-10 flex flex-col items-center gap-4">
        <div class="size-14 bg-linear-to-b from-slate-800 to-slate-900 rounded-2xl flex items-center justify-center border border-amber-500/30 shadow-[0_0_20px_rgba(245,158,11,0.1)]">
          <Calculator class="size-7 text-amber-500" />
        </div>
        <div class="text-center">
          <h1 class="text-3xl font-bold text-white tracking-tight">TaxManager</h1>
          <p class="text-slate-400 text-sm mt-1 font-medium tracking-wide">Professional Accounting Portal</p>
        </div>
      </div>

      <form class="space-y-6" @submit.prevent="handleSubmit">
        <div class="space-y-5">
          <div class="group">
            <label class="text-[10px] font-bold text-amber-500/70 ml-1 mb-2 block uppercase tracking-[0.2em]">Email Address</label>
            <input 
              v-model="email"
              type="email" 
              placeholder="name@company.com" 
              class="w-full bg-slate-900/80 text-slate-100 border border-slate-800 rounded-xl px-4 py-3.5 focus:outline-none focus:border-amber-500/50 focus:ring-1 focus:ring-amber-500/50 transition-all placeholder:text-slate-600" 
            />
          </div>
          
          <div class="group">
            <label class="text-[10px] font-bold text-amber-500/70 ml-1 mb-2 block uppercase tracking-[0.2em]">Password</label>
            <input 
              v-model="password"
              type="password" 
              placeholder="••••••••" 
              class="w-full bg-slate-900/80 text-slate-100 border border-slate-800 rounded-xl px-4 py-3.5 focus:outline-none focus:border-amber-500/50 focus:ring-1 focus:ring-amber-500/50 transition-all placeholder:text-slate-600" 
            />
          </div>
        </div>
      
        <button 
          type="submit" 
          class="w-full bg-linear-to-r from-amber-600 via-amber-500 to-amber-600 text-slate-950 font-black py-4 rounded-xl hover:brightness-110 hover:shadow-[0_0_25px_rgba(245,158,11,0.3)] transition-all active:scale-[0.98] uppercase tracking-widest text-sm"
        >
          Access Portal
        </button>
        
        <!-- <div class="flex items-center justify-center gap-2 mt-8 opacity-40">
          <div class="h-px w-8 bg-amber-500/50"></div>
          <span class="text-[10px] text-amber-500 font-bold uppercase tracking-widest">Encrypted Session</span>
          <div class="h-px w-8 bg-amber-500/50"></div>
        </div> -->
      </form>
    </div>
  </div>
</template>