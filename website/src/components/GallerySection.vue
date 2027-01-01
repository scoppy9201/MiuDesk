<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import { DOCS, galleryNames } from '../data/content'
import { petName, setName } from '../composables/usePet'
</script>

<template>
    <section id="gallery" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <SectionHead
                title="Mỗi cái tên là một chú mèo"
                body="Tên quyết định màu lông, kiểu lông, màu mắt, dáng người và phụ kiện. Cùng tên luôn ra cùng một con, nên gửi tên cho bạn bè là họ gặp đúng mèo của bạn."
            />
            <a :href="`${DOCS}/guide/cat-names`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Tên sinh ra mèo thế nào</a>
        </div>

        <ul class="mt-10 grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-6" aria-label="Chọn một chú mèo">
            <li v-for="n in galleryNames" :key="n">
                <button
                    type="button"
                    class="group relative w-full overflow-hidden rounded-lg border bg-paper text-left transition-colors hover:bg-sky"
                    :class="petName === n ? 'border-ginger ring-1 ring-ginger' : 'border-line'"
                    :aria-pressed="petName === n"
                    @click="setName(n)"
                >
                    <span class="flex h-28 items-end justify-center overflow-hidden">
                        <CatPortrait :name="n" :kind="0" :size="0.75" :animate="false" />
                    </span>
                    <span class="flex items-center justify-between border-t border-line px-3 py-2 text-[13px]">
                        {{ n }}
                        <svg v-if="petName === n" viewBox="0 0 16 16" class="size-4 text-ginger-deep" aria-label="Đang chọn"><path d="M3 8.5l3 3 7-7" stroke="currentColor" stroke-width="1.6" fill="none" /></svg>
                    </span>
                </button>
            </li>
        </ul>
    </section>
</template>
