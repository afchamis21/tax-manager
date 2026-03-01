<script setup lang="ts">
import { useRouter } from 'vue-router';

const router = useRouter();

const logout = () => {
    router.push("/")
}
</script>

<template>
    <h1>Main!</h1>
    <button @click="logout">logout</button>
</template>