<!-- Thanh tiêu đề kiểu Windows 11: tên bên trái, nút thu nhỏ, phóng to, đóng bên phải. -->
<script setup lang="ts">
withDefaults(defineProps<{ title: string; maximize?: boolean }>(), { maximize: true })
const base = import.meta.env.BASE_URL
</script>

<template>
    <div class="flex h-8 items-center pl-3 text-xs text-ink select-none">
        <img :src="`${base}favicon.svg`" alt="" class="mr-2.5 size-4" />
        <span>{{ title }}</span>
        <span class="ml-auto flex h-full" aria-hidden="true">
            <span class="grid w-11 place-items-center hover:bg-ink/5"><svg viewBox="0 0 10 10" class="size-2.5"><path d="M0 5.5h10" stroke="currentColor" /></svg></span>
            <span v-if="maximize" class="grid w-11 place-items-center hover:bg-ink/5"><svg viewBox="0 0 10 10" class="size-2.5"><rect x=".5" y=".5" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" /></svg></span>
            <span class="grid w-11 place-items-center hover:bg-[#c42b1c] hover:text-white"><svg viewBox="0 0 10 10" class="size-2.5"><path d="M.5.5l9 9M9.5.5l-9 9" stroke="currentColor" /></svg></span>
        </span>
    </div>
</template>
