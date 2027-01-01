<script setup lang="ts">
import { computed, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import { behaviors, DOCS } from '../data/content'
import { petName } from '../composables/usePet'

const active = ref(0)
const current = computed(() => behaviors[active.value])
</script>

<template>
    <section id="features" class="bg-ink text-white">
        <div class="mx-auto max-w-7xl px-4 py-28 sm:px-6">
            <div class="max-w-2xl">
                <h2 class="text-4xl leading-tight font-extrabold md:text-6xl">Mười kiểu cư xử, không theo kịch bản</h2>
                <p class="mt-4 text-lg leading-relaxed text-white/70">
                    Mèo tự quyết định làm gì dựa trên cách bạn dùng chuột, không lặp một động tác quá dày. Chọn một hành vi để xem.
                </p>
            </div>

            <div class="mt-12 grid gap-8 lg:grid-cols-[20rem_1fr]">
                <ul class="grid grid-cols-2 gap-1 sm:grid-cols-5 lg:grid-cols-1" role="tablist" aria-label="Hành vi của mèo">
                    <li v-for="(b, i) in behaviors" :key="b.title">
                        <button
                            type="button"
                            role="tab"
                            :aria-selected="active === i"
                            class="w-full rounded-xl px-4 py-2.5 text-left font-display text-lg font-bold transition"
                            :class="active === i ? 'bg-white text-ink' : 'text-white/65 hover:bg-white/10 hover:text-white'"
                            @click="active = i"
                        >
                            {{ b.title }}
                        </button>
                    </li>
                </ul>

                <div class="relative overflow-hidden rounded-[28px] bg-[linear-gradient(180deg,#3a2a20,#2f2219)] ring-1 ring-white/10" role="tabpanel">
                    <div class="flex h-80 items-end justify-center md:h-[26rem]">
                        <div class="-mb-6">
                            <CatPortrait :name="petName.trim() || 'Miu'" :kind="current.kind" :size="1.7" />
                        </div>
                    </div>
                    <div class="absolute inset-x-0 bottom-0 h-16 bg-[linear-gradient(0deg,#261b14,transparent)]" aria-hidden="true" />
                    <div class="relative flex flex-wrap items-end justify-between gap-4 border-t border-white/10 bg-[#261b14] px-6 py-5">
                        <div>
                            <p class="font-display text-2xl font-bold">{{ current.title }}</p>
                            <p class="mt-1 max-w-lg text-white/70">{{ current.body }}</p>
                        </div>
                        <a :href="`${DOCS}/guide/behaviors`" class="text-sm font-semibold text-[#f6b27a] underline decoration-2 underline-offset-4">
                            Khi nào mèo làm vậy
                        </a>
                    </div>
                </div>
            </div>
        </div>
    </section>
</template>
