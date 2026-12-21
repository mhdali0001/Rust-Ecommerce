<script setup>
import { computed, onBeforeUnmount, onMounted, watch } from 'vue';
import { usePage } from '@inertiajs/vue3';
import SiteFooter from '../components/SiteFooter.vue';
import SiteHeader from '../components/SiteHeader.vue';
import SplashScreen from '../components/SplashScreen.vue';
import WhatsappFloat from '../components/WhatsappFloat.vue';
import { useSite } from '../composables/useSite';
import { syncHead } from '../lib/head';
import { startSmoothScroll } from '../lib/motion';

const { common, locale, pageKey, newTab, whatsappUrl } = useSite();
const page = usePage();
const whatsappLabel = computed(() => `${common.value.whatsapp.floatLabel} ${newTab.value}`);

// The first page arrives with its head tags in the HTML; this covers client-side visits.
watch(
    () => page.props.seo,
    (seo) => syncHead(seo, locale.value),
);

let stopSmoothScroll;
onMounted(async () => (stopSmoothScroll = await startSmoothScroll()));
onBeforeUnmount(() => stopSmoothScroll?.());
</script>

<template>
    <SplashScreen v-if="pageKey === 'home'" />
    <a class="skip-link" href="#icerik">{{ common.skip }}</a>
    <SiteHeader />
    <main id="icerik" tabindex="-1"><slot /></main>
    <SiteFooter />
    <WhatsappFloat :href="whatsappUrl" :label="whatsappLabel" />
</template>

<style scoped>
.skip-link {
    position: absolute;
    top: -64px;
    inset-inline-start: 0;
    z-index: 100;
    padding: var(--space-2) var(--space-3);
    background: var(--ink);
    color: var(--ham);
    font-size: 14px;
    font-weight: 500;
    text-decoration: none;
}
.skip-link:focus {
    top: 0;
}
main:focus {
    outline: none;
}
</style>
