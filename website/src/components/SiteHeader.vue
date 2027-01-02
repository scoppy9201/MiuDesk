<script setup lang="ts">
import { RELEASES, REPO } from '../data/content'
const props = defineProps<{ path: string }>()
const base = import.meta.env.BASE_URL
const links = [
    { label: 'Trang chủ', to: '' },
    { label: 'Nhân vật', to: 'characters' },
    { label: 'Xưởng', to: 'studio' },
    { label: 'Tải về', to: 'download' },
    { label: 'Tài liệu', to: 'docs/guide/introduction' },
]
const active = (to: string) => (to.startsWith('docs') ? props.path.startsWith('docs') : props.path === to)
</script>

<template>
    <a href="#main" class="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-xl focus:bg-paper focus:px-4 focus:py-2 focus:font-bold">Bỏ qua, tới nội dung</a>
    <header class="sticky top-0 z-40 border-b-2 border-line bg-cream/90 backdrop-blur-xl">
        <nav class="mx-auto flex h-20 max-w-7xl items-center gap-8 px-4 sm:px-6">
            <a :href="base" class="flex items-center gap-2.5 text-[26px] font-black tracking-tight">
                <img :src="`${base}favicon.svg`" alt="" class="size-10" />
                MiuDesk
            </a>
            <div class="hidden items-center gap-1 lg:flex">
                <a
                    v-for="l in links"
                    :key="l.to"
                    :href="`${base}${l.to}`"
                    class="rounded-full px-4 py-2 text-[17px] font-extrabold"
                    :class="active(l.to) ? 'bg-ginger/15 text-ginger-deep' : 'hover:bg-ginger/12 hover:text-ginger-deep'"
                    :aria-current="active(l.to) ? 'page' : undefined"
                >
                    {{ l.label }}
                </a>
            </div>
            <div class="ml-auto flex items-center gap-3">
                <a :href="REPO" class="hidden items-center gap-2 rounded-full border-2 border-line bg-paper px-4 py-2 text-[15px] font-extrabold hover:border-sky-deep sm:flex">
                    <svg viewBox="0 0 16 16" class="size-[18px]" fill="currentColor" aria-hidden="true"><path d="M8 0a8 8 0 0 0-2.53 15.59c.4.07.55-.17.55-.38v-1.33c-2.23.48-2.7-1.07-2.7-1.07-.36-.92-.89-1.17-.89-1.17-.73-.5.05-.49.05-.49.8.06 1.23.83 1.23.83.72 1.22 1.88.87 2.34.66.07-.52.28-.87.5-1.07-1.78-.2-3.65-.89-3.65-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.28.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48v2.2c0 .21.15.46.55.38A8 8 0 0 0 8 0Z" /></svg>
                    GitHub
                </a>
                <a :href="RELEASES" class="btn btn-primary btn-sm">Tải cho Windows</a>
            </div>
        </nav>
    </header>
</template>
