<script setup lang="ts">
import { DOCS, principles, REPO } from '../data/content'
</script>

<template>
    <section class="mx-auto max-w-7xl px-6 py-24">
        <div class="grid gap-12 lg:grid-cols-[1fr_1.4fr]">
            <div>
                <p class="text-sm font-semibold text-ginger-deep">Mã nguồn mở</p>
                <h2 class="mt-2 text-3xl font-extrabold tracking-tight md:text-5xl">Của cộng đồng, cho cộng đồng.</h2>
                <div class="mt-8 flex flex-wrap gap-3">
                    <a :href="REPO" class="rounded-full bg-ink px-6 py-3 font-semibold text-cream hover:-translate-y-0.5">Gắn sao trên GitHub</a>
                    <a :href="`${DOCS}/development/contributing`" class="rounded-full px-6 py-3 font-semibold ring-1 ring-line hover:bg-paper">Cùng đóng góp</a>
                </div>
            </div>
            <ul class="grid gap-8 sm:grid-cols-3">
                <li v-for="p in principles" :key="p.title" class="border-t-2 border-ink pt-5">
                    <h3 class="font-bold">{{ p.title }}</h3>
                    <p class="mt-2 text-sm leading-relaxed text-muted">{{ p.body }}</p>
                </li>
            </ul>
        </div>
    </section>
</template>
