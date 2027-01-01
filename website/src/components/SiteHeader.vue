<script setup lang="ts">
import { REPO } from '../data/content'
defineProps<{ docs: boolean }>()
const base = import.meta.env.BASE_URL
</script>

<template>
    <header class="sticky top-0 z-40 border-b border-line/70 bg-cream/85 backdrop-blur">
        <nav class="mx-auto flex h-16 max-w-7xl items-center gap-8 px-6">
            <a :href="base" class="flex items-center gap-2.5 font-extrabold tracking-tight">
                <img :src="`${base}favicon.svg`" alt="" class="size-8" />
                MiuDesk
            </a>
            <div class="hidden gap-6 text-sm text-muted md:flex">
                <a :href="`${base}#gallery`" class="hover:text-ink">Cả đàn mèo</a>
                <a :href="`${base}#features`" class="hover:text-ink">Hành vi</a>
                <a :href="`${base}#playground`" class="hover:text-ink">Sân chơi</a>
                <a :href="`${base}#download`" class="hover:text-ink">Tải về</a>
                <a
                    :href="`${base}docs/guide/introduction`"
                    :class="docs ? 'font-semibold text-ink' : 'hover:text-ink'"
                >
                    Tài liệu
                </a>
            </div>
            <a
                :href="REPO"
                class="ml-auto rounded-full border border-line bg-paper px-4 py-1.5 text-sm font-semibold hover:border-ink/30"
            >
                GitHub
            </a>
        </nav>
    </header>
</template>
