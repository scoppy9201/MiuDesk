<script setup lang="ts">
import { computed, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import { behaviors, habits, DOCS } from '../data/content'
import { petName } from '../composables/usePet'

interface Item {
    kind: number
    title: string
    body: string
    who?: string
    species?: string
}

const groups: { label: string; items: Item[] }[] = [
    { label: 'Nết riêng từng loài', items: habits },
    { label: 'Ai cũng làm', items: behaviors },
]

const active = ref<Item>(habits[0])
const who = computed(() => active.value.who ?? (petName.value.trim() || 'Miu'))
</script>

<template>
    <section id="features" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <SectionHead
            title="Mỗi bạn một nết riêng"
            body="Thỏ nhảy cẫng, gấu đứng hai chân gãi lưng, heo cúi mõm đánh hơi, ong nhảy lắc hình số 8. Bạn nhỏ tự quyết làm gì theo cách bạn dùng chuột, không theo kịch bản. Chọn một nết để xem."
        />

        <div class="mt-12 grid overflow-hidden rounded-[2.5rem] border-[3px] border-ink bg-paper shadow-[8px_8px_0_var(--c-text)] lg:grid-cols-[19rem_1fr]">
            <div class="border-b-2 border-line bg-sky p-3 lg:max-h-[34rem] lg:overflow-y-auto lg:border-r-2 lg:border-b-0">
                <div v-for="g in groups" :key="g.label" class="mb-2 last:mb-0">
                    <p class="px-4 pt-3 pb-1.5 text-[14px] font-black text-muted">{{ g.label }}</p>
                    <ul class="grid grid-cols-2 gap-0.5 sm:grid-cols-3 lg:grid-cols-1" role="tablist" :aria-label="g.label">
                        <li v-for="b in g.items" :key="b.title">
                            <button
                                type="button"
                                role="tab"
                                :aria-selected="active === b"
                                class="relative flex w-full items-baseline justify-between gap-2 rounded-2xl px-4 py-2.5 text-left text-[16px] font-bold"
                                :class="active === b ? 'bg-ink text-cream' : 'text-muted hover:bg-ink/[0.05] hover:text-ink'"
                                @click="active = b"
                            >
                                                                <span>{{ b.title }}</span>
                                <span v-if="b.who" class="hidden truncate text-[13px] font-semibold opacity-70 lg:inline">{{ b.who }}</span>
                            </button>
                        </li>
                    </ul>
                </div>
            </div>

            <div role="tabpanel" class="flex flex-col">
                <div class="flex h-80 flex-1 items-end justify-center bg-[#c8ece4] [background-image:radial-gradient(#00000014_1.5px,transparent_1.5px)] [background-size:22px_22px] md:h-[26rem]">
                    <div class="-mb-5"><CatPortrait :name="who" :kind="active.kind" :size="1.6" /></div>
                </div>
                <div class="flex flex-wrap items-end justify-between gap-3 border-t-2 border-line px-7 py-5">
                    <div class="max-w-xl">
                        <p class="text-[22px] font-black">{{ active.title }}<span class="text-[17px] font-semibold text-muted">, {{ who }} làm mẫu</span></p>
                        <p class="mt-1 text-[17px] text-muted">{{ active.body }}</p>
                        <p v-if="active.species" class="mt-2 text-[14px] font-semibold text-muted">Loài làm được: {{ active.species }}</p>
                    </div>
                    <a :href="`${DOCS}/guide/behaviors`" class="btn btn-sm">Khi nào làm vậy</a>
                </div>
            </div>
        </div>
    </section>
</template>
