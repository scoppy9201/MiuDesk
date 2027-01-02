<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { DOCS, RELEASES, REPO } from '../data/content'
import { petName, setName } from '../composables/usePet'
const base = import.meta.env.BASE_URL
const crew = ['Miu', 'Cam Cam', 'Trúc', 'Ủn Ỉn', 'Vòi Vòi']
</script>

<template>
    <section id="download" class="mx-auto max-w-7xl scroll-mt-24 px-4 sm:px-6">
        <div class="relative overflow-hidden rounded-[2.5rem] border-[3px] border-ink bg-[#fde5d3] px-6 pt-14 pb-10 text-center shadow-[8px_8px_0_var(--c-text)] md:px-12 md:pt-20">
            <h2 class="mx-auto max-w-3xl text-[2.6rem] leading-[1.05] text-balance md:text-[3.8rem]">Ai sẽ chạy theo con trỏ của bạn?</h2>
            <p class="mx-auto mt-5 max-w-xl text-[19px] leading-relaxed text-muted">
                Windows 10 hoặc 11, 64-bit. Giải nén, mở miudesk.exe là {{ petName.trim() || 'Miu' }} xuất hiện. Biểu tượng ở khay hệ thống để tạm ẩn, tắt tiếng hoặc mở cài đặt.
            </p>
            <div class="mt-8 flex flex-wrap justify-center gap-3">
                <a :href="RELEASES" class="btn btn-primary text-[18px]">Tải bản mới nhất</a>
                <a :href="`${base}characters`" class="btn text-[18px]">Xem các nhân vật</a>
            </div>
            <p class="mt-5 text-[15px] font-semibold text-muted">
                <a :href="`${DOCS}/development/building`" class="underline-offset-4 hover:underline">Tự build từ mã nguồn</a>
                <span class="mx-2" aria-hidden="true">·</span>
                <a :href="REPO" class="underline-offset-4 hover:underline">Gắn sao trên GitHub</a>
            </p>
            <ul class="mt-10 flex flex-wrap items-end justify-center gap-2" aria-label="Chọn nhanh nhân vật">
                <li v-for="n in crew" :key="n">
                    <button type="button" class="transition-transform hover:-translate-y-1.5" :title="n" :aria-label="`Chọn ${n}`" @click="setName(n)">
                        <CatPortrait :name="n" :kind="0" :size="0.9" :animate="false" />
                    </button>
                </li>
            </ul>
        </div>
    </section>
</template>
