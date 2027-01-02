<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import { DOCS, characters, galleryNames } from '../data/content'
import { petName, setName } from '../composables/usePet'

const isPicked = (n: string) => petName.value.trim().toLowerCase() === n.toLowerCase()
</script>

<template>
    <section id="gallery" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <SectionHead
                title="Chọn bạn đồng hành"
                body="46 nhân vật dựng sẵn: mèo nhiều kiểu lông, cáo, thỏ, gấu, gấu trúc, cún, hổ con, hamster, gấu mèo, gấu trúc đỏ, chuột nhắt, dê con, rồng con và cả nhóm đồ lễ hội. Bấm vào một con để nó chạy theo chuột của bạn ngay trên trang này."
            />
            <a :href="`${DOCS}/guide/cat-names`" class="rounded-md px-3 py-1.5 text-sm text-ginger-deep hover:bg-ink/5">Danh sách nhân vật</a>
        </div>

        <ul class="mt-10 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5" aria-label="Chọn nhân vật">
            <li v-for="c in characters" :key="c.name">
                <button
                    type="button"
                    class="group relative w-full overflow-hidden rounded-xl border bg-paper text-left transition-colors hover:bg-sky focus-visible:outline-2 focus-visible:outline-ginger"
                    :class="isPicked(c.name) ? 'border-ginger ring-1 ring-ginger' : 'border-line'"
                    :aria-pressed="isPicked(c.name)"
                    @click="setName(c.name)"
                >
                    <span class="flex h-36 items-end justify-center overflow-hidden bg-[radial-gradient(ellipse_at_50%_85%,var(--c-subtle),transparent_70%)]">
                        <CatPortrait :name="c.name" :kind="0" :size="0.9" :animate="false" />
                    </span>
                    <span class="flex items-center justify-between gap-2 border-t border-line px-3 py-2">
                        <span class="text-[14px] font-medium">{{ c.name }}</span>
                        <span class="rounded-full bg-sky px-2 py-0.5 text-[12px] text-muted">{{ c.species }}</span>
                    </span>
                </button>
            </li>
        </ul>

        <div class="mt-12 rounded-xl border border-line bg-paper p-5">
            <h3 class="text-base">Hoặc đặt một cái tên bất kỳ</h3>
            <p class="mt-1 max-w-prose text-sm text-muted">
                Tên khác với danh sách trên sinh ra một chú mèo riêng: màu lông, kiểu lông, màu mắt và phụ kiện đều do tên quyết định. Cùng tên luôn ra cùng một con.
            </p>
            <ul class="mt-4 flex flex-wrap gap-2" aria-label="Thử vài tên">
                <li v-for="n in galleryNames" :key="n">
                    <button
                        type="button"
                        class="flex items-center gap-1 rounded-lg border py-0.5 pl-0.5 pr-3 text-[13px] transition-colors hover:bg-sky"
                        :class="isPicked(n) ? 'border-ginger bg-sky' : 'border-line'"
                        :aria-pressed="isPicked(n)"
                        @click="setName(n)"
                    >
                        <span class="flex h-9 w-10 items-end justify-center overflow-hidden">
                            <CatPortrait :name="n" :kind="0" :size="0.3" :animate="false" />
                        </span>
                        {{ n }}
                    </button>
                </li>
            </ul>
        </div>
    </section>
</template>
