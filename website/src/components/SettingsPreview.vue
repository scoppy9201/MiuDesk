<script setup lang="ts">
import { computed, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import { DOCS } from '../data/content'
import { petDescription, petName, setName } from '../composables/usePet'

// Bản mô phỏng cửa sổ cài đặt thật (crates/miudesk/src/settings.rs), các nút đều dùng được.
const size = ref(100)
const speed = ref(100)
const volume = ref(60)
const muted = ref(false)
const autostart = ref(true)
const base = import.meta.env.BASE_URL
const shown = computed(() => petName.value.trim() || 'Miu')
const portraitSize = computed(() => 0.55 * (size.value / 100))
</script>

<template>
    <section class="mx-auto grid max-w-7xl items-center gap-14 px-4 py-28 sm:px-6 lg:grid-cols-[1fr_27rem]">
        <div>
            <h2 class="text-4xl leading-tight md:text-6xl">Cài đặt gọn trong một cửa sổ</h2>
            <p class="mt-4 max-w-xl text-lg leading-relaxed text-muted">
                Bấm chuột phải vào biểu tượng mèo ở khay hệ thống, chọn Cài đặt. Đổi gì là mèo đổi ngay, không có nút Lưu, không cần
                mở lại. Cửa sổ bên cạnh là bản mô phỏng, bạn thử kéo xem.
            </p>
            <dl class="mt-10 grid max-w-xl gap-6 sm:grid-cols-2">
                <div>
                    <dt class="font-display text-lg font-extrabold">Lưu ở một tệp</dt>
                    <dd class="mt-1 text-sm leading-relaxed text-muted">%APPDATA%\MiuDesk\config.json, sửa tay cũng được.</dd>
                </div>
                <div>
                    <dt class="font-display text-lg font-extrabold">Chạy cùng Windows</dt>
                    <dd class="mt-1 text-sm leading-relaxed text-muted">Bật một ô, mèo có mặt mỗi lần bạn mở máy.</dd>
                </div>
            </dl>
            <a :href="`${DOCS}/guide/usage`" class="mt-8 inline-block text-sm font-semibold text-ginger-deep underline decoration-2 underline-offset-4">
                Xem từng mục cài đặt
            </a>
        </div>

        <div class="overflow-hidden rounded-xl bg-paper shadow-[0_40px_80px_-40px_#2b1e1699] ring-1 ring-ink/15">
            <div class="flex items-center border-b border-line bg-cream px-3 py-2 text-xs">
                <img :src="`${base}favicon.svg`" alt="" class="mr-2 size-4" />
                <span class="font-semibold">Cài đặt MiuDesk</span>
                <span class="ml-auto flex gap-4 text-muted"><span>—</span><span>✕</span></span>
            </div>
            <div class="space-y-5 p-5 text-sm">
                <div class="flex items-center gap-4 rounded-lg bg-cream p-3 ring-1 ring-line">
                    <div class="flex size-20 shrink-0 items-end justify-center overflow-hidden">
                        <CatPortrait :name="shown" :kind="3" :size="portraitSize" />
                    </div>
                    <div>
                        <p class="font-display text-xl font-extrabold">{{ shown }}</p>
                        <p class="text-xs text-muted">{{ petDescription }}</p>
                    </div>
                </div>

                <fieldset>
                    <legend class="mb-2 text-xs text-muted">Tên mèo</legend>
                    <input :value="petName" maxlength="40" class="w-full rounded-md bg-cream px-3 py-1.5 ring-1 ring-line outline-none focus:ring-ginger" @input="setName(($event.target as HTMLInputElement).value)" />
                </fieldset>

                <fieldset class="space-y-2">
                    <legend class="mb-2 text-xs text-muted">Dáng và tốc độ</legend>
                    <label class="grid grid-cols-[7rem_1fr_3rem] items-center gap-3">Kích thước <input v-model.number="size" type="range" min="60" max="160" class="accent-ginger" /><span class="text-right tabular-nums">{{ size }}%</span></label>
                    <label class="grid grid-cols-[7rem_1fr_3rem] items-center gap-3">Tốc độ chạy <input v-model.number="speed" type="range" min="50" max="180" class="accent-ginger" /><span class="text-right tabular-nums">{{ speed }}%</span></label>
                </fieldset>

                <fieldset class="space-y-2">
                    <legend class="mb-2 text-xs text-muted">Âm thanh</legend>
                    <label class="grid grid-cols-[7rem_1fr_3rem] items-center gap-3">Âm lượng <input v-model.number="volume" type="range" min="0" max="100" :disabled="muted" class="accent-ginger disabled:opacity-40" /><span class="text-right tabular-nums">{{ volume }}%</span></label>
                    <label class="flex items-center gap-2"><input v-model="muted" type="checkbox" class="accent-ginger" /> Tắt tiếng mèo</label>
                </fieldset>

                <fieldset>
                    <legend class="mb-2 text-xs text-muted">Hệ thống</legend>
                    <label class="flex items-center gap-2"><input v-model="autostart" type="checkbox" class="accent-ginger" /> Chạy MiuDesk cùng Windows</label>
                </fieldset>

                <div class="flex items-center justify-between border-t border-line pt-4 text-xs">
                    <span class="text-leaf">Đã lưu</span>
                    <button type="button" class="rounded-md px-3 py-1.5 font-semibold ring-1 ring-line hover:ring-ink/30" @click="size = 100; speed = 100; volume = 60; muted = false; autostart = true">
                        Đặt lại mặc định
                    </button>
                </div>
            </div>
        </div>
    </section>
</template>
