<script setup>
import { computed, useTemplateRef } from 'vue';
import CatalogGrid from '../components/catalogs/CatalogGrid.vue';
import CatalogStores from '../components/catalogs/CatalogStores.vue';
import CatalogViewer from '../components/catalogs/CatalogViewer.vue';
import PageHeader from '../components/catalogs/PageHeader.vue';
import WholesaleCta from '../components/WholesaleCta.vue';
import { catalogCards } from '../lib/catalogs';

const props = defineProps({
    content: { type: Object, required: true },
    catalogs: { type: Array, required: true },
    common: { type: Object, required: true },
    locale: { type: String, required: true },
    paths: { type: Object, required: true },
});

const viewer = useTemplateRef('viewer');
const cards = computed(() => catalogCards(props.catalogs, props.common.catalogs, props.content, props.locale));
</script>

<template>
    <PageHeader :eyebrow="content.header.eyebrow" :heading="content.header.heading" :lead="content.header.text" />
    <CatalogGrid :content="content" :cards="cards" @open="(id, trigger) => viewer.open(id, 0, trigger)" />
    <CatalogStores :content="content.stores" />
    <WholesaleCta
        band
        :title="content.wholesale.title"
        :text="content.wholesale.text"
        :button="content.wholesale.button"
        :href="paths.contact"
    />
    <CatalogViewer ref="viewer" :content="content" :cards="cards" />
</template>
