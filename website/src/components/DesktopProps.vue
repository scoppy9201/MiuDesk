<!-- Các chi tiết trang trí cho màn hình thu nhỏ: mặt trời, mây, biểu tượng trên hình nền, cuộn len, con trỏ. -->
<template>
    <div class="pointer-events-none absolute inset-0" aria-hidden="true">
        <div class="absolute top-10 right-[14%] size-24 rounded-full bg-[radial-gradient(circle,#fff3d6_0%,#ffd9a0_55%,transparent_70%)]" />
        <svg class="drift absolute top-14 left-0 w-40 opacity-80" viewBox="0 0 160 50"><path d="M20 40 Q10 40 12 30 Q14 20 28 22 Q34 8 52 12 Q64 2 80 14 Q98 10 100 26 Q116 24 116 36 Q116 42 106 42 Z" fill="#fff" /></svg>
        <svg class="drift absolute top-28 left-0 w-28 opacity-60 [animation-delay:-35s]" viewBox="0 0 160 50"><path d="M20 40 Q10 40 12 30 Q14 20 28 22 Q34 8 52 12 Q64 2 80 14 Q98 10 100 26 Q116 24 116 36 Q116 42 106 42 Z" fill="#fff" /></svg>

        <div class="absolute top-6 left-6 hidden flex-col gap-5 lg:flex">
            <div v-for="icon in icons" :key="icon.label" class="flex w-16 flex-col items-center gap-1">
                <span class="grid size-11 place-items-center rounded-xl shadow-sm" :style="{ background: icon.bg }">
                    <svg viewBox="0 0 24 24" class="size-6" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path :d="icon.path" /></svg>
                </span>
                <span class="rounded px-1 text-[11px] font-semibold text-ink/80">{{ icon.label }}</span>
            </div>
        </div>

        <!-- cuộn len dưới chân đồi -->
        <svg class="absolute right-[30%] bottom-14 size-9" viewBox="0 0 40 40">
            <circle cx="20" cy="20" r="16" fill="#e96b5a" />
            <path d="M8 14 Q20 24 32 12 M6 22 Q20 32 34 20 M12 30 Q22 34 30 30 M14 6 Q18 20 12 34" stroke="#b9463a" stroke-width="2" fill="none" />
            <path d="M36 22 Q46 30 40 38" stroke="#e96b5a" stroke-width="2.5" fill="none" />
        </svg>
    </div>
</template>

<script setup lang="ts">
const icons = [
    { label: 'Tài liệu', bg: '#e9a65a', path: 'M4 7h6l2 2h8v9a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1z' },
    { label: 'Ảnh mèo', bg: '#7fb069', path: 'M4 5h16v14H4z M4 16l5-5 4 4 3-3 4 4' },
    { label: 'Thùng rác', bg: '#9a8576', path: 'M5 7h14 M9 7V5h6v2 M7 7l1 12h8l1-12' },
]
</script>
