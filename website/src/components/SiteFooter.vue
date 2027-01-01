<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { footerColumns } from '../data/content'
import { petName } from '../composables/usePet'
const base = import.meta.env.BASE_URL
</script>

<template>
    <footer class="relative mt-32 border-t border-line bg-paper/60">
        <div class="pointer-events-none absolute right-[8%] -top-[5.2rem] hidden md:block" aria-hidden="true">
            <CatPortrait :name="petName.trim() || 'Miu'" :kind="8" :size="0.7" />
        </div>
        <div class="mx-auto grid max-w-7xl gap-10 px-6 py-16 md:grid-cols-[1.4fr_repeat(4,1fr)]">
            <div>
                <a :href="base" class="flex items-center gap-2.5 font-extrabold">
                    <img :src="`${base}favicon.svg`" alt="" class="size-8" />
                    MiuDesk
                </a>
                <p class="mt-4 max-w-xs text-sm leading-relaxed text-muted">
                    Người bạn nhỏ trên màn hình máy tính. Viết bằng Rust, giao diện tiếng Việt.
                </p>
            </div>
            <div v-for="col in footerColumns" :key="col.title">
                <p class="text-sm font-bold">{{ col.title }}</p>
                <ul class="mt-4 space-y-2.5 text-sm text-muted">
                    <li v-for="l in col.links" :key="l.label">
                        <a :href="l.href" class="hover:text-ink">{{ l.label }}</a>
                    </li>
                </ul>
            </div>
        </div>
        <div class="border-t border-line">
            <p class="mx-auto max-w-7xl px-6 py-6 text-xs text-muted">
                Mã nguồn theo giấy phép MIT hoặc Apache 2.0. Nhân vật và hình vẽ là sáng tác riêng của MiuDesk.
            </p>
        </div>
    </footer>
</template>
