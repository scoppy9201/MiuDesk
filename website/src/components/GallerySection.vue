<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { DOCS, galleryNames } from '../data/content'
import { petName, setName } from '../composables/usePet'

// Ba tầng kệ, mỗi tầng sáu chú.
const shelves = [0, 1, 2].map((i) => galleryNames.slice(i * 6, i * 6 + 6))
</script>

<template>
    <section id="gallery" class="mx-auto max-w-7xl px-4 py-28 sm:px-6">
        <div class="grid gap-6 md:grid-cols-[1fr_auto] md:items-end">
            <div class="max-w-2xl">
                <h2 class="text-4xl leading-tight font-extrabold md:text-6xl">Mỗi cái tên là một chú mèo</h2>
                <p class="mt-4 text-lg leading-relaxed text-muted">
                    Tên quyết định màu lông, kiểu lông, màu mắt, dáng người và phụ kiện. Cùng tên luôn ra cùng một con, nên gửi tên
                    cho bạn bè là họ gặp đúng mèo của bạn. Bấm một chú để đón về trang này.
                </p>
            </div>
            <a :href="`${DOCS}/guide/cat-names`" class="text-sm font-semibold text-ginger-deep underline decoration-2 underline-offset-4">
                Tên sinh ra mèo thế nào
            </a>
        </div>

        <div class="mt-14 space-y-3">
            <div v-for="(row, r) in shelves" :key="r" class="relative">
                <ul class="grid grid-cols-3 sm:grid-cols-6">
                    <li v-for="n in row" :key="n" class="flex justify-center">
                        <button
                            type="button"
                            class="group flex flex-col items-center"
                            :aria-pressed="petName === n"
                            @click="setName(n)"
                        >
                            <span class="-mb-3 flex h-28 items-end overflow-hidden transition-transform duration-200 group-hover:-translate-y-1.5">
                                <CatPortrait :name="n" :kind="r === 1 ? 3 : 0" :size="0.75" :animate="false" />
                            </span>
                            <span
                                class="relative z-10 mt-5 rounded-full px-3 py-0.5 font-display text-sm font-bold transition"
                                :class="petName === n ? 'bg-ink text-cream' : 'bg-paper text-ink ring-1 ring-line group-hover:ring-ink/30'"
                            >
                                {{ n }}
                            </span>
                        </button>
                    </li>
                </ul>
                <!-- tấm kệ gỗ -->
                <div class="absolute inset-x-0 bottom-9 -z-0 h-3.5 rounded-sm bg-[repeating-linear-gradient(90deg,#d2a475_0_38px,#c99a6b_38px_41px,#d6aa7c_41px_90px)] shadow-[0_7px_0_-1px_#a47a50,0_18px_20px_-12px_#2b1e1655]" aria-hidden="true" />
            </div>
        </div>
    </section>
</template>
