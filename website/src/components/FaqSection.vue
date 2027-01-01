<script setup lang="ts">
import { DOCS, faqs } from '../data/content'
</script>

<template>
    <section id="faq" class="mx-auto grid max-w-7xl gap-10 px-4 py-28 sm:px-6 lg:grid-cols-[1fr_1.6fr]">
        <div>
            <h2 class="text-4xl leading-tight font-extrabold md:text-6xl">Hỏi đáp</h2>
            <p class="mt-4 text-muted">
                Chưa thấy câu bạn cần? Xem
                <a :href="`${DOCS}/guide/faq`" class="font-semibold text-ginger-deep underline decoration-2 underline-offset-4">câu hỏi thường gặp</a>
                trong tài liệu.
            </p>
        </div>
        <div class="divide-y divide-line border-y border-line">
            <details v-for="f in faqs" :key="f.q" class="group py-5">
                <summary class="flex cursor-pointer list-none items-center justify-between gap-6 font-display text-xl font-bold">
                    {{ f.q }}
                    <span class="grid size-8 shrink-0 place-items-center rounded-full bg-paper text-lg ring-1 ring-line transition group-open:rotate-45">+</span>
                </summary>
                <p class="mt-3 max-w-2xl leading-relaxed text-muted">{{ f.a }}</p>
            </details>
        </div>
    </section>
</template>
