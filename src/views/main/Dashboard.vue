<script setup lang="ts">
import { ref } from 'vue';
import { Plus } from 'lucide-vue-next';
import EntryCard from '../../components/dashboard/EntryCard.vue';
import { IEntry } from '../../types/IEntry';

// Mock data array using the type we exported from the card
const entries = ref<IEntry[]>([
    { id: 1, title: 'Janeiro', total: 15450, tax: 1250, accent: 'bg-purple-500' },
    { id: 2, title: 'Fevereiro', total: 16200, tax: 1400, accent: 'bg-sky-500' },
    { id: 3, title: 'Março', total: 10000, tax: 850, accent: 'bg-emerald-500' },
    { id: 3, title: 'Março', total: 10000, tax: 850, accent: 'bg-emerald-500' },
    { id: 3, title: 'Março', total: 10000, tax: 850, accent: 'bg-emerald-500' },
    { id: 3, title: 'Março', total: 10000, tax: 850, accent: 'bg-emerald-500' },
]);

const handleEdit = (id: number | string) => {
    console.log(`Edit clicked for entry ID: ${id}`);
    // Open your edit modal here
};
</script>

<template>
    <section class="main">
        <header class="bg-stone-100 backdrop-blur-sm border shadow-lg py-3 px-4 font-semibold text-stone-700 rounded-lg flex items-center justify-between">
            <h2 class="text-base tracking-tight">Minhas entradas</h2>
            <button class="flex items-center gap-1.5 bg-stone-800 hover:bg-stone-700 text-white px-3 py-1.5 rounded-md text-sm font-medium transition-colors shadow-sm cursor-pointer active:scale-95">
                <Plus class="size-4" />
                Nova Entrada
            </button>
        </header>

        <div class="grid grid-cols-1 lg:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4 gap-4 pb-6">
            <EntryCard
                v-for="entry in entries" 
                :key="entry.id" 
                v-bind="entry" 
                @edit="handleEdit" 
            />
        </div>
        
    </section>
</template>