<script setup>
import CatalogsTeaser from '../components/home/CatalogsTeaser.vue';
import FragranceFamilies from '../components/home/FragranceFamilies.vue';
import HomeCta from '../components/home/HomeCta.vue';
import HomeHero from '../components/home/HomeHero.vue';
import HomeReviews from '../components/home/HomeReviews.vue';
import HomeStats from '../components/home/HomeStats.vue';
import HomeStores from '../components/home/HomeStores.vue';
import PromisesStrip from '../components/home/PromisesStrip.vue';
import StoryTeaser from '../components/home/StoryTeaser.vue';

defineProps({
    content: { type: Object, required: true },
    catalogs: { type: Array, required: true },
});
</script>

<template>
    <HomeHero :content="content.hero" />
    <PromisesStrip :content="content.promises" />
    <FragranceFamilies :content="content.families" />
    <HomeStats :content="content.stats" />
    <CatalogsTeaser :content="content.catalogs" :catalogs="catalogs" />
    <StoryTeaser :content="content.story" />
    <HomeReviews :content="content.reviews" />
    <HomeStores :content="content.stores" />
    <HomeCta :whatsapp="content.whatsapp" :wholesale="content.wholesale" />
</template>
