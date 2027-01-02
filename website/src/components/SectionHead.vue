<script setup lang="ts">
defineProps<{ title: string; body?: string }>()
</script>

<template>
    <div class="max-w-2xl">
        <h2 class="text-[2.4rem] leading-[1.05] md:text-[3.4rem]">{{ title }}</h2>
        <p v-if="body" class="mt-4 text-[19px] leading-relaxed text-muted">{{ body }}</p>
    </div>
</template>
