<script setup lang="ts">
import SectionHead from './SectionHead.vue'
import { craft, DOCS, principles } from '../data/content'
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 py-24 sm:px-6">
        <SectionHead title="Nhỏ, nhưng làm kỹ" />
        <div class="mt-12 grid gap-5 md:grid-cols-3">
            <article v-for="c in craft" :key="c.title" class="flex flex-col rounded-[2rem] border-2 border-line bg-paper p-7">
                <h3 class="text-[22px]">{{ c.title }}</h3>
                <p class="mt-2 flex-1 text-[16.5px] leading-relaxed text-muted">{{ c.body }}</p>
                <a :href="`${DOCS}/${c.link}`" class="btn btn-sm mt-5 self-start">{{ c.cta }}</a>
            </article>
        </div>
        <dl class="mt-5 grid gap-5 md:grid-cols-3">
            <div v-for="p in principles" :key="p.title" class="rounded-[2rem] bg-sky p-7">
                <dt class="text-[19px] font-black">{{ p.title }}</dt>
                <dd class="mt-1.5 text-[16px] leading-relaxed text-muted">{{ p.body }}</dd>
            </div>
        </dl>
    </section>
</template>
