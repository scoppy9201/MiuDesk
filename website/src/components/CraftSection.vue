<script setup lang="ts">
import SectionHead from './SectionHead.vue'
import { craft, DOCS, principles } from '../data/content'
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 py-24 sm:px-6">
        <SectionHead title="Nhỏ, nhưng làm kỹ" />
        <div class="mt-10 grid gap-2 md:grid-cols-3">
            <article v-for="c in craft" :key="c.title" class="flex flex-col rounded-xl border border-line bg-paper p-6">
                <h3 class="text-lg">{{ c.title }}</h3>
                <p class="mt-2 flex-1 text-sm leading-relaxed text-muted">{{ c.body }}</p>
                <a :href="`${DOCS}/${c.link}`" class="-ml-3 mt-4 self-start rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">{{ c.cta }}</a>
            </article>
        </div>
        <dl class="mt-2 grid gap-2 md:grid-cols-3">
            <div v-for="p in principles" :key="p.title" class="rounded-xl border border-line bg-paper p-6">
                <dt class="text-base font-semibold">{{ p.title }}</dt>
                <dd class="mt-1.5 text-sm leading-relaxed text-muted">{{ p.body }}</dd>
            </div>
        </dl>
    </section>
</template>
