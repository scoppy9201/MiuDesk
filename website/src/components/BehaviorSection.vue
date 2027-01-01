<script setup lang="ts">
import { computed, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import { behaviors, DOCS } from '../data/content'
import { petName } from '../composables/usePet'

const active = ref(0)
const current = computed(() => behaviors[active.value])
</script>

<template>
    <section id="features" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <SectionHead title="Mười kiểu cư xử, không theo kịch bản" body="Mèo tự quyết định làm gì dựa trên cách bạn dùng chuột và không lặp một động tác quá dày. Chọn một hành vi để xem." />

        <div class="mt-10 grid overflow-hidden rounded-xl border border-line bg-paper lg:grid-cols-[16rem_1fr]">
            <ul class="grid grid-cols-2 gap-0.5 border-b border-line bg-sky p-2 sm:grid-cols-5 lg:grid-cols-1 lg:border-r lg:border-b-0" role="tablist" aria-label="Hành vi của mèo">
                <li v-for="(b, i) in behaviors" :key="b.title">
                    <button
                        type="button"
                        role="tab"
                        :aria-selected="active === i"
                        class="relative w-full rounded-md px-3.5 py-2 text-left text-sm"
                        :class="active === i ? 'bg-ink/[0.06] font-semibold' : 'text-muted hover:bg-ink/[0.04] hover:text-ink'"
                        @click="active = i"
                    >
                        <span v-if="active === i" class="absolute top-1/2 left-0 h-4 w-[3px] -translate-y-1/2 rounded-full bg-ginger" />
                        {{ b.title }}
                    </button>
                </li>
            </ul>

            <div role="tabpanel" class="flex flex-col">
                <div class="flex h-80 flex-1 items-end justify-center md:h-[24rem]">
                    <div class="-mb-5"><CatPortrait :name="petName.trim() || 'Miu'" :kind="current.kind" :size="1.6" /></div>
                </div>
                <div class="flex flex-wrap items-end justify-between gap-3 border-t border-line px-6 py-4">
                    <div>
                        <p class="text-base font-semibold">{{ current.title }}</p>
                        <p class="mt-0.5 text-sm text-muted">{{ current.body }}</p>
                    </div>
                    <a :href="`${DOCS}/guide/behaviors`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Khi nào mèo làm vậy</a>
                </div>
            </div>
        </div>
    </section>
</template>
