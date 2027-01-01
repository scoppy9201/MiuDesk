<script setup lang="ts">
defineProps<{ title: string; body?: string }>()
</script>

<template>
    <div class="max-w-2xl">
        <h2 class="text-3xl leading-tight md:text-[2.75rem]">{{ title }}</h2>
        <p v-if="body" class="mt-3 text-[17px] leading-relaxed text-muted">{{ body }}</p>
    </div>
</template>
