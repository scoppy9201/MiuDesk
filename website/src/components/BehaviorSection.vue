<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { behaviors, DOCS } from '../data/content'
import { petName } from '../composables/usePet'
</script>

<template>
    <section id="features" class="mx-auto max-w-7xl px-6 py-24">
        <div class="max-w-2xl">
            <p class="text-sm font-semibold text-ginger-deep">Hành vi</p>
            <h2 class="mt-2 text-3xl font-extrabold tracking-tight md:text-5xl">Mười kiểu cư xử, không kịch bản.</h2>
            <p class="mt-4 text-lg text-muted">
                Một máy trạng thái nhỏ quyết định mèo làm gì dựa trên cách bạn dùng chuột. Không lặp lại một hành động quá
                dày, không bao giờ chắn đường bạn.
            </p>
        </div>

        <ul class="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
            <li v-for="b in behaviors" :key="b.title" class="rounded-2xl bg-paper p-4 ring-1 ring-line">
                <div class="flex h-28 items-center justify-center overflow-hidden rounded-xl bg-cream">
                    <CatPortrait :name="petName.trim() || 'Miu'" :kind="b.kind" :size="0.8" />
                </div>
                <h3 class="mt-4 font-bold">{{ b.title }}</h3>
                <p class="mt-1 text-sm leading-relaxed text-muted">{{ b.body }}</p>
            </li>
        </ul>
        <a :href="`${DOCS}/guide/behaviors`" class="mt-8 inline-block text-sm font-semibold text-ginger-deep hover:underline">
            Khi nào mèo làm gì? Đọc chi tiết →
        </a>
    </section>
</template>
