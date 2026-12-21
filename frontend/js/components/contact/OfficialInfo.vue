<script setup>
import { computed } from 'vue';
import { useSite } from '../../composables/useSite';

const props = defineProps({ content: { type: Object, required: true } });

const { site } = useSite();

// Registry entries are Turkish in every language; the localized ones follow the page.
const rows = computed(() => {
    const { labels, trademarkLine } = props.content.official;
    const { official } = site.value;

    return [
        { label: labels.title, value: official.title },
        { label: labels.tax, value: official.taxOffice },
        { label: labels.address, value: props.content.cards.city, localized: true },
        { label: labels.kep, email: official.kep.split('@') },
        { label: labels.chamber, value: official.chamber },
        { label: labels.trademark, value: trademarkLine, localized: true },
    ];
});
</script>

<template>
    <section aria-labelledby="official-title">
        <div class="inner">
            <div>
                <p class="eyebrow">{{ content.official.eyebrow }}</p>
                <h2 id="official-title">{{ content.official.title }}</h2>
                <p class="intro">{{ content.official.text }}</p>
            </div>
            <dl>
                <div v-for="row in rows" :key="row.label" class="row">
                    <dt>{{ row.label }}</dt>
                    <dd>
                        <bdi v-if="row.email" dir="ltr">{{ row.email[0] }}@<wbr />{{ row.email[1] }}</bdi>
                        <bdi v-else-if="row.localized">{{ row.value }}</bdi>
                        <bdi v-else lang="tr" dir="ltr">{{ row.value }}</bdi>
                    </dd>
                </div>
            </dl>
        </div>
    </section>
</template>

<style scoped>
section {
    background: var(--oud);
    color: var(--on-oud);
}
.inner {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-6);
    align-items: start;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter);
}
.eyebrow {
    margin: 0 0 var(--space-3);
    color: var(--oud-soft);
}
h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--fs-kb-h2-mobile);
    font-weight: 500;
    line-height: var(--lh-kb-h2);
}
.intro {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
    color: var(--oud-soft);
}
dl {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
}
.row {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    gap: var(--space-2);
    padding: var(--space-2) 0;
    border-bottom: var(--border-hairline) solid rgba(243, 238, 230, 0.25);
}
.row:last-child {
    border-bottom: none;
}
dt {
    color: var(--oud-soft);
}
dd {
    margin: 0;
    overflow-wrap: break-word;
}
@media (min-width: 761px) {
    .inner {
        grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
        gap: var(--space-8);
        padding-block: var(--section-space);
    }
    h2 {
        font-size: var(--fs-kb-h2);
    }
}
</style>
