<script setup lang="ts">
import SiteHeader from './components/SiteHeader.vue'
import HeroSection from './components/HeroSection.vue'
import FeatureGrid from './components/FeatureGrid.vue'
import PlaygroundSection from './components/PlaygroundSection.vue'
import DownloadSection from './components/DownloadSection.vue'
import FaqSection from './components/FaqSection.vue'
import SiteFooter from './components/SiteFooter.vue'
import PetOverlay from './components/PetOverlay.vue'
</script>

<template>
    <SiteHeader />
    <main>
        <HeroSection />
        <FeatureGrid />
        <PlaygroundSection />
        <DownloadSection />
        <FaqSection />
    </main>
    <SiteFooter />
    <PetOverlay />
</template>
