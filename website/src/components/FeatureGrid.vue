<script setup lang="ts">
import { features } from '../data/content'
</script>

<template>
    <section id="tinh-nang" class="border-y border-line bg-paper">
        <div class="mx-auto max-w-6xl px-6 py-24">
            <h2 class="max-w-2xl text-3xl font-extrabold tracking-tight md:text-4xl">Nhỏ thôi, nhưng có hồn.</h2>
            <p class="mt-4 max-w-2xl text-muted">Từng cử động được tính từ chuyển động thật của con trỏ, không phải đoạn phim lặp lại.</p>
            <div class="mt-14 grid gap-x-10 gap-y-12 sm:grid-cols-2 lg:grid-cols-3">
                <article v-for="(f, i) in features" :key="f.title">
                    <p class="font-mono text-xs text-ginger-deep">{{ String(i + 1).padStart(2, '0') }}</p>
                    <h3 class="mt-2 text-lg font-semibold">{{ f.title }}</h3>
                    <p class="mt-2 leading-relaxed text-muted">{{ f.body }}</p>
                </article>
            </div>
        </div>
    </section>
</template>
