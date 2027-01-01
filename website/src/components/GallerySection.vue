<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { DOCS, galleryNames } from '../data/content'
import { petName, setName } from '../composables/usePet'

function pick(name: string) {
    setName(name)
    window.scrollTo({ top: 0, behavior: 'smooth' })
}
</script>

<template>
    <section id="gallery" class="border-y border-line bg-paper/60">
        <div class="mx-auto max-w-7xl px-6 py-24">
            <div class="flex flex-wrap items-end justify-between gap-6">
                <div class="max-w-2xl">
                    <p class="text-sm font-semibold text-ginger-deep">Mỗi tên một chú mèo</p>
                    <h2 class="mt-2 text-3xl font-extrabold tracking-tight md:text-5xl">Cả một đàn mèo trong một cái tên.</h2>
                    <p class="mt-4 text-lg text-muted">
                        Tên quyết định màu lông, kiểu lông, màu mắt, dáng người và phụ kiện. Cùng tên luôn ra cùng một con, nên bạn
                        có thể gửi mèo của mình cho bạn bè. Bấm một chú để đón về.
                    </p>
                </div>
                <a :href="`${DOCS}/guide/cat-names`" class="rounded-full px-5 py-2.5 text-sm font-semibold ring-1 ring-line hover:bg-paper">
                    Tên sinh ra mèo thế nào?
                </a>
            </div>

            <ul class="mt-12 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-6">
                <li v-for="n in galleryNames" :key="n">
                    <button
                        type="button"
                        class="group w-full overflow-hidden rounded-2xl bg-cream ring-1 transition hover:-translate-y-1 hover:shadow-[0_20px_40px_-24px_#7a4a2a66]"
                        :class="petName === n ? 'ring-2 ring-ginger' : 'ring-line'"
                        @click="pick(n)"
                    >
                        <div class="flex h-32 items-center justify-center overflow-hidden">
                            <CatPortrait :name="n" :kind="0" :size="0.9" :animate="false" />
                        </div>
                        <p class="border-t border-line py-2.5 text-sm font-semibold">{{ n }}</p>
                    </button>
                </li>
            </ul>
        </div>
    </section>
</template>
