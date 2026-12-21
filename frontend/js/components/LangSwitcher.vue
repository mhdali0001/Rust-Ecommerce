<script setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { usePage } from '@inertiajs/vue3';
import SiteLink from './SiteLink.vue';
import { useSite } from '../composables/useSite';

defineProps({
    place: { type: String, required: true },
    onDark: { type: Boolean, default: false },
});

const { common, locale, alternates } = useSite();
const page = usePage();

// Switching the language keeps the query and the section. Prerendered HTML knows neither, so add them once mounted.
const suffix = ref('');
const readSuffix = () => (suffix.value = window.location.search + window.location.hash);

onMounted(() => {
    readSuffix();
    window.addEventListener('hashchange', readSuffix);
});
onBeforeUnmount(() => window.removeEventListener('hashchange', readSuffix));
watch(() => page.url, readSuffix);
</script>

<template>
    <nav :class="{ 'on-dark': onDark }" :aria-label="common.lang.label" :data-place="place">
        <ul>
            <li v-for="item in alternates" :key="item.locale">
                <SiteLink
                    :href="item.path + suffix"
                    :lang="item.locale"
                    :hreflang="item.locale"
                    :aria-label="`${item.short} ${item.name}`"
                    :aria-current="item.locale === locale ? 'true' : null"
                    :data-umami-event="item.locale === locale ? null : 'language_change'"
                    :data-umami-event-to="item.locale === locale ? null : item.locale"
                >
                    {{ item.short }}
                </SiteLink>
            </li>
        </ul>
    </nav>
</template>

<style scoped>
ul {
    display: flex;
    align-items: center;
    gap: var(--space-0-5);
    list-style: none;
    margin: 0;
    padding: 0;
}
a {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 44px;
    min-height: 44px;
    padding: 0 var(--space-1);
    color: var(--ink-muted);
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0.04em;
    text-decoration: none;
}
a:hover {
    color: var(--ink);
}
a[aria-current='true'] {
    color: var(--ink);
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.on-dark a,
.on-dark a:hover,
.on-dark a[aria-current='true'] {
    color: var(--ham);
}
</style>
