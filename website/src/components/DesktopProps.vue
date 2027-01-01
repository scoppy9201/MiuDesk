<!-- Hình nền dạng "bloom" mềm và các biểu tượng trên màn hình, theo phong cách Windows 11. -->
<script setup lang="ts">
const icons = [
    { label: 'Tài liệu', kind: 'folder' },
    { label: 'Ảnh mèo', kind: 'folder' },
    { label: 'Thùng rác', kind: 'bin' },
]
</script>

<template>
    <div class="pointer-events-none absolute inset-0" aria-hidden="true">
        <!-- hình nền: dải lụa mềm kiểu hình nền Windows 11, là nội dung của màn hình chứ không phải trang trí trang -->
        <svg class="absolute inset-0 size-full" viewBox="0 0 1200 600" preserveAspectRatio="xMidYMid slice">
            <path d="M-50 420 C 250 260 520 520 820 330 S 1150 180 1260 260 V 700 H -50 Z" fill="#f0b27a" opacity=".55" />
            <path d="M-50 480 C 300 360 560 600 860 420 S 1180 300 1260 360 V 700 H -50 Z" fill="#e58e4e" opacity=".5" />
            <path d="M-50 540 C 320 470 620 640 900 520 S 1200 440 1260 470 V 700 H -50 Z" fill="#c96a30" opacity=".45" />
        </svg>

        <div class="absolute top-5 left-4 hidden flex-col gap-4 lg:flex">
            <div v-for="icon in icons" :key="icon.label" class="flex w-[4.5rem] flex-col items-center gap-1">
                <svg v-if="icon.kind === 'folder'" viewBox="0 0 48 40" class="h-10 w-12 drop-shadow-sm">
                    <path d="M2 6a3 3 0 0 1 3-3h13l4 4h21a3 3 0 0 1 3 3v3H2z" fill="#e0a43c" />
                    <rect x="2" y="10" width="44" height="28" rx="3" fill="url(#fg)" />
                    <defs><linearGradient id="fg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffd772" /><stop offset="1" stop-color="#f4b73f" /></linearGradient></defs>
                </svg>
                <svg v-else viewBox="0 0 48 48" class="size-11 drop-shadow-sm">
                    <path d="M12 14h24l-2.5 28a3 3 0 0 1-3 2.7h-13a3 3 0 0 1-3-2.7z" fill="#dfe9f2" stroke="#9fb3c6" />
                    <rect x="9" y="9" width="30" height="5" rx="2" fill="#c8d6e3" stroke="#9fb3c6" />
                    <path d="M19 20v18M24 20v18M29 20v18" stroke="#9fb3c6" />
                </svg>
                <span class="text-[11px] font-medium text-[#1b1b1b] [text-shadow:0_1px_2px_#fff8]">{{ icon.label }}</span>
            </div>
        </div>
    </div>
</template>
