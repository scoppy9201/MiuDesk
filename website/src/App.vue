<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount } from 'vue'
import SiteHeader from './components/SiteHeader.vue'
import SiteFooter from './components/SiteFooter.vue'
import PetOverlay from './components/PetOverlay.vue'
import HomePage from './pages/HomePage.vue'
import DocsPage from './pages/DocsPage.vue'
import { useRoute } from './composables/useRoute'

const { path, onLinkClick } = useRoute()
const isDocs = computed(() => path.value === 'docs' || path.value.startsWith('docs/'))

onMounted(() => document.addEventListener('click', onLinkClick))
onBeforeUnmount(() => document.removeEventListener('click', onLinkClick))
</script>

<template>
    <SiteHeader :docs="isDocs" />
    <DocsPage v-if="isDocs" :path="path" />
    <HomePage v-else />
    <SiteFooter />
    <PetOverlay v-if="!isDocs" />
</template>
