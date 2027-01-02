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

        <div class="mt-10 grid overflow-hidden rounded-xl border border-line bg-paper lg:grid-cols-[17rem_1fr]">
            <div class="border-b border-line bg-sky p-2 lg:max-h-[30rem] lg:overflow-y-auto lg:border-r lg:border-b-0">
                <div v-for="g in groups" :key="g.label" class="mb-2 last:mb-0">
                    <p class="px-3.5 pt-2 pb-1 text-xs font-semibold text-muted">{{ g.label }}</p>
                    <ul class="grid grid-cols-2 gap-0.5 sm:grid-cols-3 lg:grid-cols-1" role="tablist" :aria-label="g.label">
                        <li v-for="b in g.items" :key="b.title">
                            <button
                                type="button"
                                role="tab"
                                :aria-selected="active === b"
                                class="relative flex w-full items-baseline justify-between gap-2 rounded-md px-3.5 py-2 text-left text-sm"
                                :class="active === b ? 'bg-ink/[0.06] font-semibold' : 'text-muted hover:bg-ink/[0.04] hover:text-ink'"
                                @click="active = b"
                            >
                                <span v-if="active === b" class="absolute top-1/2 left-0 h-4 w-[3px] -translate-y-1/2 rounded-full bg-ginger" />
                                <span>{{ b.title }}</span>
                                <span v-if="b.who" class="hidden truncate text-xs font-normal text-muted lg:inline">{{ b.who }}</span>
                            </button>
                        </li>
                    </ul>
                </div>
            </div>

            <div role="tabpanel" class="flex flex-col">
                <div class="flex h-80 flex-1 items-end justify-center md:h-[24rem]">
                    <div class="-mb-5"><CatPortrait :name="who" :kind="active.kind" :size="1.6" /></div>
                </div>
                <div class="flex flex-wrap items-end justify-between gap-3 border-t border-line px-6 py-4">
                    <div class="max-w-xl">
                        <p class="text-base font-semibold">{{ active.title }}<span class="font-normal text-muted">, {{ who }} làm mẫu</span></p>
                        <p class="mt-0.5 text-sm text-muted">{{ active.body }}</p>
                        <p v-if="active.species" class="mt-1.5 text-xs text-muted">Loài làm được: {{ active.species }}</p>
                    </div>
                    <a :href="`${DOCS}/guide/behaviors`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Khi nào làm vậy</a>
                </div>
            </div>
        </div>
    </section>
</template>
