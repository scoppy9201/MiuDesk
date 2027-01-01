<!-- Thanh tiêu đề kiểu Windows 11: tên bên trái, ba nút thu nhỏ, phóng to, đóng bên phải. -->
<script setup lang="ts">
defineProps<{ title: string }>()
const base = import.meta.env.BASE_URL
</script>

<template>
    <div class="flex h-9 items-center border-b border-black/5 bg-[#f7efe4] pl-3 text-[12px] text-ink/80 select-none">
        <img :src="`${base}favicon.svg`" alt="" class="mr-2 size-4" />
        <span>{{ title }}</span>
        <span class="ml-auto flex h-full text-ink/70" aria-hidden="true">
            <span class="grid w-11 place-items-center"><svg viewBox="0 0 10 10" class="size-2.5"><path d="M0 5h10" stroke="currentColor" /></svg></span>
            <span class="grid w-11 place-items-center"><svg viewBox="0 0 10 10" class="size-2.5"><rect x=".5" y=".5" width="9" height="9" rx="1.5" fill="none" stroke="currentColor" /></svg></span>
            <span class="grid w-11 place-items-center rounded-tr-lg"><svg viewBox="0 0 10 10" class="size-2.5"><path d="M0 0l10 10M10 0L0 10" stroke="currentColor" /></svg></span>
        </span>
    </div>
</template>
