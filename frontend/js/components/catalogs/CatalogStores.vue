<script setup>
import { computed } from 'vue';
import StoreList from '../StoreList.vue';
import { useSite } from '../../composables/useSite';
import { storeLinks } from '../../lib/stores';

defineProps({ content: { type: Object, required: true } });

const { common, stores, newTab, whatsappUrl } = useSite();
const links = computed(() =>
    storeLinks(stores.value, 'catalogs', {
        name: common.value.stores.whatsapp,
        go: common.value.stores.whatsappGo,
        url: whatsappUrl.value,
    }),
);
</script>

<template>
    <section aria-labelledby="stores-title">
        <div class="inner">
            <h2 id="stores-title" v-reveal>{{ content.title }}</h2>
            <StoreList
                variant="cards"
                placement="catalogs"
                :links="links"
                :new-tab-label="newTab"
                :soon-label="common.stores.soon"
                :go-label="content.go"
            />
        </div>
    </section>
</template>

<style scoped>
section {
    border-top: var(--border-hairline) solid var(--line);
}
.inner {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
}
@media (min-width: 761px) {
    .inner {
        padding-block: var(--section-space);
    }
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
