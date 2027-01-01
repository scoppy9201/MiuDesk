<script setup lang="ts">
import CatPortrait from './CatPortrait.vue'
import { DOCS, RELEASES } from '../data/content'
import { petName } from '../composables/usePet'
</script>

<template>
    <section id="download" class="px-4 sm:px-6">
        <div class="relative mx-auto max-w-7xl overflow-hidden rounded-[28px] bg-ginger px-8 py-16 text-white md:px-14">
            <div class="relative z-10 max-w-xl">
                <h2 class="text-4xl leading-tight font-extrabold md:text-6xl">Đón mèo về máy</h2>
                <p class="mt-4 text-lg text-white/85">
                    Windows 10 hoặc 11, 64-bit. Mở tệp là mèo xuất hiện; biểu tượng ở khay hệ thống để tạm ẩn, tắt tiếng hoặc mở cài đặt.
                </p>
                <div class="mt-8 flex flex-wrap gap-3">
                    <a :href="RELEASES" class="rounded-full bg-white px-7 py-3.5 font-semibold text-ink shadow-[0_5px_0_#00000030] hover:translate-y-0.5">Tải bản mới nhất</a>
                    <a :href="`${DOCS}/development/building`" class="rounded-full px-7 py-3.5 font-semibold ring-2 ring-white/50 hover:bg-white/10">Tự build từ mã nguồn</a>
                </div>
            </div>
            <div class="pointer-events-none absolute right-4 -bottom-6 hidden md:block" aria-hidden="true">
                <CatPortrait :name="petName.trim() || 'Miu'" :kind="4" :size="1.6" />
            </div>
        </div>
    </section>
</template>
