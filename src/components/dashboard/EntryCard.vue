<script setup lang="ts">
import { computed } from 'vue';
import { Pencil } from 'lucide-vue-next';
import { IEntry } from '../../types/IEntry';

const props = withDefaults(defineProps<IEntry>(), {
    accent: 'bg-emerald-500'
});

// 2. Define emitted events (for the edit button)
const emit = defineEmits<{
    (e: 'edit', id: number | string): void
}>();

// Formatter for Brazilian Reais
const formatter = new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
    minimumFractionDigits: 2
});

// Split the formatted string so we can style the cents smaller, just like your design
const formattedTotal = computed(() => {
    const parts = formatter.format(props.total).split(',');
    return { main: parts[0], cents: `,${parts[1]}` };
});

const formattedTax = computed(() => formatter.format(props.tax));
</script>

<template>
    <div class="bg-white rounded-lg shadow-xs hover:shadow-sm transition-all duration-200 relative overflow-hidden flex flex-col group">
        <div :class="['absolute left-0 top-0 w-1 h-full', props.accent]"></div>
        
        <button 
            @click="emit('edit', props.id)"
            class="absolute top-2 right-2 p-1.5 text-stone-300 hover:text-stone-600 hover:bg-stone-100 rounded-md transition-colors opacity-0 group-hover:opacity-100 cursor-pointer"
            title="Editar entrada"
        >
            <Pencil class="size-4" />
        </button>
        
        <div class="p-3 pl-5">
            <h3 class="text-stone-400 text-xs font-semibold uppercase tracking-wider mb-1">{{ props.title }}</h3>
            <p class="text-2xl font-bold text-stone-800 tracking-tight">
                {{ formattedTotal.main }}<span class="text-sm text-stone-400 font-medium">{{ formattedTotal.cents }}</span>
            </p>
        </div>

        <div class="bg-stone-50 border-t border-stone-100 p-2.5 pl-5 pr-4 flex justify-between items-center mt-auto">
            <span class="text-stone-500 text-xs font-medium">Impostos (NFS-e)</span>
            <span class="text-rose-600 font-medium text-xs">- {{ formattedTax }}</span>
        </div>
    </div>
</template>