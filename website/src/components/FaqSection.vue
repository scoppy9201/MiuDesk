<script setup lang="ts">
import SectionHead from './SectionHead.vue'
import { DOCS, faqs } from '../data/content'
</script>

<template>
    <section id="faq" class="mx-auto grid max-w-7xl gap-10 px-4 py-24 sm:px-6 lg:grid-cols-[1fr_1.6fr]">
        <div>
            <SectionHead title="Hỏi đáp" />
            <p class="mt-4 text-[18px] text-muted">
                Chưa thấy câu bạn cần? Xem
                <a :href="`${DOCS}/guide/faq`" class="text-ginger-deep underline underline-offset-2">câu hỏi thường gặp</a>
                hoặc
                <a :href="`${DOCS}/guide/troubleshooting`" class="text-ginger-deep underline underline-offset-2">khắc phục sự cố</a>.
            </p>
        </div>
        <div class="space-y-3">
            <details v-for="f in faqs" :key="f.q" class="group rounded-[1.5rem] border-2 border-line bg-paper open:border-ink">
                <summary class="flex cursor-pointer list-none items-center justify-between gap-6 px-6 py-5 text-[18px] font-black">
                    {{ f.q }}
                    <svg viewBox="0 0 12 12" class="size-4 shrink-0 text-ink transition-transform group-open:rotate-180" aria-hidden="true"><path d="M2 4.5l4 4 4-4" stroke="currentColor" stroke-width="2" fill="none" /></svg>
                </summary>
                <p class="px-6 pb-5 text-[16.5px] leading-relaxed text-muted">{{ f.a }}</p>
            </details>
        </div>
    </section>
</template>
