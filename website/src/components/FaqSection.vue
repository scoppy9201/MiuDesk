<script setup lang="ts">
import { faqs } from '../data/content'
</script>

<template>
    <section id="hoi-dap" class="mx-auto max-w-3xl px-6 py-24">
        <h2 class="text-3xl font-extrabold tracking-tight md:text-4xl">Hỏi đáp</h2>
        <div class="mt-10 divide-y divide-line border-y border-line">
            <details v-for="f in faqs" :key="f.q" class="group py-5">
                <summary class="flex cursor-pointer list-none items-center justify-between gap-6 font-semibold">
                    {{ f.q }}
                    <span class="text-xl text-muted transition group-open:rotate-45">+</span>
                </summary>
                <p class="mt-3 leading-relaxed text-muted">{{ f.a }}</p>
            </details>
        </div>
    </section>
</template>
