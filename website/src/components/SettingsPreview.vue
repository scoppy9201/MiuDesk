<script setup lang="ts">
import { computed, ref } from 'vue'
import CatPortrait from './CatPortrait.vue'
import SectionHead from './SectionHead.vue'
import WinTitleBar from './WinTitleBar.vue'
import { DOCS, suggestedNames } from '../data/content'
import { petDescription, petName, setName } from '../composables/usePet'

// Thiết kế cửa sổ cài đặt native (GPUI), theo bố cục ứng dụng Settings của Windows 11.
const tabs = ['Chung', 'Âm thanh', 'Hệ thống', 'Giới thiệu'] as const
const tab = ref<(typeof tabs)[number]>('Chung')
const size = ref(100)
const speed = ref(100)
const volume = ref(70)
const muted = ref(false)
const autostart = ref(false)
const shown = computed(() => petName.value.trim() || 'Miu')
const fill = (v: number, lo: number, hi: number) => ({ '--fill': `${((v - lo) / (hi - lo)) * 100}%` })

function reset() {
    size.value = 100
    speed.value = 100
    volume.value = 70
    muted.value = false
    autostart.value = false
}
function roll() {
    setName(suggestedNames[Math.floor(Math.random() * suggestedNames.length)])
}

const icons: Record<string, string> = {
    Chung: 'M3 7h14M3 13h14M7 4v6M13 10v6',
    'Âm thanh': 'M4 8v4h3l4 3V5L7 8zM14 7.5a3.5 3.5 0 0 1 0 5',
    'Hệ thống': 'M3 4h14v9H3zM7 16h6M10 13v3',
    'Giới thiệu': 'M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v5M10 6.5v.5',
}
</script>

<template>
    <section id="settings" class="mx-auto max-w-7xl scroll-mt-16 px-4 py-24 sm:px-6">
        <SectionHead
            title="Cài đặt gọn, đúng chất Windows"
            body="Bấm chuột phải vào biểu tượng mèo ở khay hệ thống, chọn Cài đặt. Đổi gì mèo đổi ngay, không có nút Lưu. Cửa sổ dưới đây dùng được, bạn thử kéo xem."
        />

        <div class="mt-10 overflow-hidden rounded-xl border border-black/10 bg-cream shadow-[0_16px_48px_#0000002e] dark:border-white/10">
            <WinTitleBar title="Cài đặt MiuDesk" />
            <div class="grid md:grid-cols-[15rem_1fr]">
                <nav class="px-2 pb-4" aria-label="Mục cài đặt">
                    <div class="mb-3 flex items-center gap-3 px-2 py-2">
                        <div class="flex size-14 items-end justify-center overflow-hidden rounded-full bg-paper">
                            <CatPortrait :name="shown" :kind="0" :size="0.42" />
                        </div>
                        <div class="min-w-0">
                            <p class="truncate text-sm font-semibold">{{ shown }}</p>
                            <p class="truncate text-xs text-muted">Mèo của bạn</p>
                        </div>
                    </div>
                    <button
                        v-for="t in tabs"
                        :key="t"
                        type="button"
                        class="relative flex w-full items-center gap-3 rounded-md px-3 py-2 text-left text-[13px]"
                        :class="tab === t ? 'bg-ink/[0.06]' : 'hover:bg-ink/[0.04]'"
                        @click="tab = t"
                    >
                        <span v-if="tab === t" class="absolute top-1/2 left-0 h-4 w-[3px] -translate-y-1/2 rounded-full bg-ginger" />
                        <svg viewBox="0 0 20 20" class="size-4" fill="none" stroke="currentColor" stroke-width="1.3" aria-hidden="true"><path :d="icons[t]" /></svg>
                        {{ t }}
                    </button>
                </nav>

                <div class="min-h-[30rem] px-4 pb-6 md:px-6">
                    <h3 class="mb-4 text-[28px] font-semibold">{{ tab }}</h3>

                    <div v-if="tab === 'Chung'" class="space-y-1">
                        <div class="flex items-center gap-5 rounded-lg border border-line bg-paper p-4">
                            <div class="flex size-24 shrink-0 items-end justify-center overflow-hidden">
                                <CatPortrait :name="shown" :kind="3" :size="0.62 * (size / 100)" />
                            </div>
                            <div class="min-w-0 flex-1">
                                <p class="text-lg font-semibold">{{ shown }}</p>
                                <p class="text-[13px] text-muted">{{ petDescription }}</p>
                            </div>
                        </div>
                        <div class="flex flex-wrap items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <div class="min-w-0 flex-1">
                                <p class="text-sm">Tên mèo</p>
                                <p class="text-xs text-muted">Mỗi tên là một chú mèo riêng</p>
                            </div>
                            <input :value="petName" maxlength="40" class="w-44 rounded-md border border-line border-b-muted/60 bg-sky px-2.5 py-1 text-[13px] outline-none focus:border-b-2 focus:border-b-ginger focus:bg-paper" @input="setName(($event.target as HTMLInputElement).value)" />
                            <button type="button" class="rounded-md border border-line bg-sky px-3 py-1 text-[13px] hover:bg-paper" @click="roll">Ngẫu nhiên</button>
                        </div>
                        <label class="flex flex-wrap items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="min-w-0 flex-1"><span class="block text-sm">Kích thước</span><span class="text-xs text-muted">Từ 60% đến 160%</span></span>
                            <span class="w-10 text-right text-[13px] tabular-nums text-muted">{{ size }}%</span>
                            <input v-model.number="size" type="range" min="60" max="160" class="win-range w-44" :style="fill(size, 60, 160)" />
                        </label>
                        <label class="flex flex-wrap items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="min-w-0 flex-1"><span class="block text-sm">Tốc độ chạy</span><span class="text-xs text-muted">Từ 50% đến 180%</span></span>
                            <span class="w-10 text-right text-[13px] tabular-nums text-muted">{{ speed }}%</span>
                            <input v-model.number="speed" type="range" min="50" max="180" class="win-range w-44" :style="fill(speed, 50, 180)" />
                        </label>
                    </div>

                    <div v-else-if="tab === 'Âm thanh'" class="space-y-1">
                        <label class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1"><span class="block text-sm">Tiếng mèo</span><span class="text-xs text-muted">Meo khi thức dậy, “mrrp” khi vồ, gừ gừ khi ngủ</span></span>
                            <span class="text-[13px] text-muted">{{ muted ? 'Tắt' : 'Bật' }}</span>
                            <input type="checkbox" class="win-switch" :checked="!muted" @change="muted = !muted" />
                        </label>
                        <label class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3" :class="muted && 'opacity-50'">
                            <span class="flex-1 text-sm">Âm lượng</span>
                            <span class="w-10 text-right text-[13px] tabular-nums text-muted">{{ volume }}%</span>
                            <input v-model.number="volume" type="range" min="0" max="100" :disabled="muted" class="win-range w-44" :style="fill(volume, 0, 100)" />
                        </label>
                    </div>

                    <div v-else-if="tab === 'Hệ thống'" class="space-y-1">
                        <label class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1"><span class="block text-sm">Chạy cùng Windows</span><span class="text-xs text-muted">Mèo có mặt mỗi lần bạn đăng nhập</span></span>
                            <span class="text-[13px] text-muted">{{ autostart ? 'Bật' : 'Tắt' }}</span>
                            <input v-model="autostart" type="checkbox" class="win-switch" />
                        </label>
                        <div class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1"><span class="block text-sm">Tệp cấu hình</span><span class="font-mono text-xs text-muted">%APPDATA%\MiuDesk\config.json</span></span>
                            <button type="button" class="rounded-md border border-line bg-sky px-3 py-1 text-[13px] hover:bg-paper">Mở thư mục</button>
                        </div>
                        <div class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1"><span class="block text-sm">Đặt lại mặc định</span><span class="text-xs text-muted">Tên mèo được giữ nguyên</span></span>
                            <button type="button" class="rounded-md border border-line bg-sky px-3 py-1 text-[13px] hover:bg-paper" @click="reset">Đặt lại</button>
                        </div>
                    </div>

                    <div v-else class="space-y-1">
                        <div class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1 text-sm">Phiên bản</span><span class="text-[13px] text-muted">0.1.0</span>
                        </div>
                        <div class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3">
                            <span class="flex-1 text-sm">Giấy phép</span><span class="text-[13px] text-muted">MIT hoặc Apache 2.0</span>
                        </div>
                        <a :href="`${DOCS}/guide/introduction`" class="flex items-center gap-4 rounded-lg border border-line bg-paper px-4 py-3 hover:bg-sky">
                            <span class="flex-1 text-sm">Tài liệu</span><span class="text-muted" aria-hidden="true">›</span>
                        </a>
                    </div>
                </div>
            </div>
        </div>
        <p class="mt-3 text-sm text-muted">
            Đây là thiết kế cửa sổ cài đặt native đang được làm bằng GPUI. Bản 0.1 hiện tại vẫn dùng cửa sổ đơn giản hơn.
            <a :href="`${DOCS}/guide/configuration`" class="text-ginger-deep underline underline-offset-2">Xem đủ các tuỳ chọn</a>
        </p>
    </section>
</template>
