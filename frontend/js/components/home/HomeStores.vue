<script setup>
import { computed } from 'vue';
import StoreList from '../StoreList.vue';
import { useSite } from '../../composables/useSite';
import { storeLinks } from '../../lib/stores';

defineProps({ content: { type: Object, required: true } });

const { common, stores, newTab, whatsappUrl } = useSite();
const links = computed(() =>
    storeLinks(stores.value, 'home', {
        name: common.value.stores.whatsapp,
        go: common.value.stores.whatsappGo,
        url: whatsappUrl.value,
    }),
);
</script>

<template>
    <section id="magazalar" aria-labelledby="stores-title">
        <div class="container">
            <div v-reveal class="head">
                <p class="eyebrow">{{ content.eyebrow }}</p>
                <h2 id="stores-title">{{ content.title }}</h2>
                <p class="text">{{ content.text }}</p>
            </div>
            <StoreList
                variant="grid"
                placement="home"
                :links="links"
                :new-tab-label="newTab"
                :soon-label="common.stores.soon"
                :go-label="content.go"
            />
        </div>
    </section>
</template>

<style scoped>
.container {
    padding-block: var(--section-space-mobile);
}
.head {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-width: 40rem;
    margin-bottom: var(--space-6);
}
h2 {
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
}
.text {
    margin: 0;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    .container {
        padding-block: var(--section-space);
    }
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
.eyebrow {
    line-height: 16px;
}
</style>
