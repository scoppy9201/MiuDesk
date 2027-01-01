<script setup lang="ts">
import SectionHead from './SectionHead.vue'
import { DOCS, faqs } from '../data/content'
</script>

<template>
    <section id="faq" class="mx-auto grid max-w-7xl gap-10 px-4 py-24 sm:px-6 lg:grid-cols-[1fr_1.6fr]">
        <div>
            <SectionHead title="Hỏi đáp" />
            <p class="mt-3 text-muted">
                Chưa thấy câu bạn cần? Xem
                <a :href="`${DOCS}/guide/faq`" class="text-ginger-deep underline underline-offset-2">câu hỏi thường gặp</a>
                hoặc
                <a :href="`${DOCS}/guide/troubleshooting`" class="text-ginger-deep underline underline-offset-2">khắc phục sự cố</a>.
            </p>
        </div>
        <div class="space-y-1">
            <details v-for="f in faqs" :key="f.q" class="group rounded-lg border border-line bg-paper">
                <summary class="flex cursor-pointer list-none items-center justify-between gap-6 px-4 py-3.5 text-[15px] font-semibold">
                    {{ f.q }}
                    <svg viewBox="0 0 12 12" class="size-3 shrink-0 text-muted transition-transform group-open:rotate-180" aria-hidden="true"><path d="M2 4.5l4 4 4-4" stroke="currentColor" stroke-width="1.3" fill="none" /></svg>
                </summary>
                <p class="border-t border-line px-4 py-3.5 text-sm leading-relaxed text-muted">{{ f.a }}</p>
            </details>
        </div>
    </section>
</template>
