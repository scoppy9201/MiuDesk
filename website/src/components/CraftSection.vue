<script setup lang="ts">
import { craft, DOCS } from '../data/content'
</script>

<template>
    <section class="border-y border-line bg-paper/60">
        <div class="mx-auto max-w-7xl px-6 py-24">
            <div class="max-w-2xl">
                <p class="text-sm font-semibold text-ginger-deep">Làm kỹ từng chi tiết</p>
                <h2 class="mt-2 text-3xl font-extrabold tracking-tight md:text-5xl">Nhỏ, nhưng không làm qua loa.</h2>
            </div>
            <div class="mt-12 grid gap-5 md:grid-cols-3">
                <article v-for="(c, i) in craft" :key="c.title" class="flex flex-col rounded-3xl bg-cream p-7 ring-1 ring-line">
                    <span class="flex size-10 items-center justify-center rounded-xl bg-ink font-extrabold text-cream">{{ i + 1 }}</span>
                    <h3 class="mt-6 text-xl font-bold">{{ c.title }}</h3>
                    <p class="mt-3 flex-1 leading-relaxed text-muted">{{ c.body }}</p>
                    <a :href="`${DOCS}/${c.link}`" class="mt-6 text-sm font-semibold text-ginger-deep hover:underline">{{ c.cta }} →</a>
                </article>
            </div>
        </div>
    </section>
</template>
