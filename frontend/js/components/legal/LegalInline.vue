<script setup>
import SiteLink from '../SiteLink.vue';
import { useSite } from '../../composables/useSite';

/** Text runs: 'plain', { strong }, { br: true }, { a, page } for a site page or { a, href } for any other link. */
defineProps({ parts: { type: Array, required: true } });

const { paths } = useSite();
</script>

<template>
    <span class="legal-inline">
        <template v-for="(part, index) in parts" :key="index">
            <template v-if="typeof part === 'string'">{{ part }}</template>
            <strong v-else-if="part.strong">{{ part.strong }}</strong>
            <br v-else-if="part.br" />
            <SiteLink v-else-if="part.page" :href="paths[part.page]">{{ part.a }}</SiteLink>
            <a v-else :href="part.href">{{ part.a }}</a>
        </template>
    </span>
</template>

<style scoped>
.legal-inline {
    display: contents;
}
a {
    display: inline-block;
    min-height: 44px;
    margin: -10px 0;
    padding: 10px 0;
    overflow-wrap: anywhere;
}
</style>
