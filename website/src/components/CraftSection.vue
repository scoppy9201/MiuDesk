<script setup lang="ts">
import { craft, DOCS } from '../data/content'
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 py-28 sm:px-6">
        <h2 class="max-w-2xl text-4xl leading-tight font-extrabold md:text-6xl">Nhỏ, nhưng làm kỹ</h2>
        <div class="mt-14 grid gap-12 md:grid-cols-3">
            <article v-for="c in craft" :key="c.title" class="border-t-4 border-ink pt-6">
                <h3 class="text-2xl font-bold">{{ c.title }}</h3>
                <p class="mt-3 leading-relaxed text-muted">{{ c.body }}</p>
                <a :href="`${DOCS}/${c.link}`" class="mt-5 inline-block text-sm font-semibold text-ginger-deep underline decoration-2 underline-offset-4">{{ c.cta }}</a>
            </article>
        </div>
    </section>
</template>
