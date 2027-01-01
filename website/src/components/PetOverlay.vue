<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { petVisible, startPet } from '../composables/usePet'

const canvas = ref<HTMLCanvasElement | null>(null)
let stop = () => {}

onMounted(async () => {
    if (canvas.value) stop = await startPet(canvas.value)
})
onBeforeUnmount(() => stop())
</script>

<template>
    <canvas
        v-show="petVisible"
        ref="canvas"
        aria-hidden="true"
        class="pointer-events-none fixed top-0 left-0 z-50 will-change-transform"
    />
</template>
