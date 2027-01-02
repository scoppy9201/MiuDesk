<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { characters } from '../data/content'
import { backdrop } from '../lib/styles'

const base = import.meta.env.BASE_URL
const picks = ['Miu', 'Cam Cam', 'Bánh Bao', 'Trúc', 'Ủn Ỉn', 'Vòi Vòi']
const crew = picks.map((n) => characters.find((c) => c.name === n)!).filter(Boolean)
</script>

<template>
    <section class="mx-auto max-w-7xl px-4 pt-28 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <h2 class="text-[2.4rem] leading-[1.05] md:text-[3.4rem]">Gặp cả nhóm</h2>
            <a :href="`${base}characters`" class="btn btn-sm">Tất cả {{ characters.length }} nhân vật</a>
        </div>
        <ul class="mt-10 grid grid-cols-2 gap-5 md:grid-cols-3 lg:grid-cols-6">
            <li v-for="c in crew" :key="c.name">
                <a
                    :href="`${base}characters?studio=${encodeURIComponent(c.name)}`"
                    class="group block overflow-hidden rounded-[2rem] border-2 border-line bg-paper transition-transform hover:-translate-y-1.5 hover:border-ink"
                >
                    <span class="flex h-40 items-end justify-center overflow-hidden" :style="{ background: backdrop(c.name) }">
                        <span class="-mb-2 block"><CatPortrait :name="c.name" :kind="0" :size="0.85" :animate="false" /></span>
                    </span>
                    <span class="block px-4 py-3.5">
                        <b class="block text-[19px] font-black">{{ c.name }}</b>
                        <span class="text-[15px] font-bold text-muted">{{ c.species }}</span>
                    </span>
                </a>
            </li>
        </ul>
    </section>
</template>
