<script setup lang="ts">
import { computed } from 'vue'
import { RELEASES, REPO, stateLabels } from '../data/content'
import { petFailed, petReady, petState } from '../composables/usePet'

const status = computed(() => (petFailed.value ? 'Trình duyệt chưa chạy được WebAssembly' : petReady.value ? stateLabels[petState.value] : 'Đang gọi mèo…'))
</script>

<template>
    <section class="relative overflow-hidden">
        <div class="mx-auto grid max-w-6xl gap-12 px-6 pt-20 pb-28 md:grid-cols-[1.15fr_1fr] md:pt-28">
            <div>
                <p class="mb-5 inline-flex items-center gap-2 rounded-full bg-paper px-3 py-1 text-xs font-semibold text-ginger-deep ring-1 ring-line">
                    Mã nguồn mở · Viết bằng Rust
                </p>
                <h1 class="text-5xl leading-[1.05] font-extrabold tracking-tight text-balance md:text-6xl">
                    Một chú mèo nhỏ sống trên màn hình của bạn.
                </h1>
                <p class="mt-6 max-w-xl text-lg leading-relaxed text-muted">
                    MiuDesk chạy theo con trỏ chuột, ngồi chờ khi bạn dừng tay và cuộn tròn ngủ khi bạn đi vắng.
                    Nhẹ, không cản việc, giao diện hoàn toàn tiếng Việt.
                </p>
                <div class="mt-9 flex flex-wrap gap-3">
                    <a :href="RELEASES" class="rounded-full bg-ink px-6 py-3 font-semibold text-cream shadow-[0_6px_0_#00000018] transition hover:-translate-y-0.5">
                        Tải cho Windows
                    </a>
                    <a :href="REPO" class="rounded-full px-6 py-3 font-semibold ring-1 ring-line hover:bg-paper">Xem mã nguồn</a>
                </div>
            </div>

            <div class="relative self-center">
                <div class="rounded-3xl bg-paper p-6 ring-1 ring-line shadow-[0_30px_60px_-30px_#7a4a2a55]">
                    <div class="mb-5 flex gap-1.5">
                        <span class="size-3 rounded-full bg-[#f2b8a8]" />
                        <span class="size-3 rounded-full bg-[#f4d79a]" />
                        <span class="size-3 rounded-full bg-[#b9d9a6]" />
                    </div>
                    <p class="text-sm text-muted">Thử ngay</p>
                    <p class="mt-1 text-xl font-semibold">Rê chuột khắp trang, mèo đang theo bạn đấy.</p>
                    <p class="mt-3 text-sm text-muted">Bấm trúng mèo để làm nó giật mình. Đứng yên nửa phút, mèo sẽ ngủ.</p>
                    <div class="mt-6 flex items-center gap-3 rounded-2xl bg-cream px-4 py-3 ring-1 ring-line" aria-live="polite">
                        <span class="relative flex size-2.5">
                            <span class="absolute inline-flex size-full animate-ping rounded-full bg-leaf opacity-60" />
                            <span class="relative inline-flex size-2.5 rounded-full bg-leaf" />
                        </span>
                        <span class="text-sm font-semibold">{{ status }}</span>
                    </div>
                </div>
            </div>
        </div>
    </section>
</template>
