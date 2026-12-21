<script setup>
import AppButton from '../components/AppButton.vue';

defineProps({
    content: { type: Object, required: true },
    paths: { type: Object, required: true },
});
</script>

<template>
    <section class="container" aria-labelledby="nf-title">
        <p v-reveal class="eyebrow">{{ content.eyebrow }}</p>
        <h1 id="nf-title" v-reveal>{{ content.heading }}</h1>
        <p v-reveal class="text">{{ content.text }}</p>
        <div v-reveal class="actions">
            <AppButton :href="paths.home">{{ content.home }}</AppButton>
            <AppButton variant="secondary" :href="paths.catalogs">{{ content.catalogs }}</AppButton>
        </div>
    </section>
</template>

<style scoped>
section {
    min-height: 60vh;
    padding-block: var(--section-space-mobile);
}
.eyebrow {
    margin: 0 0 var(--space-2);
}
h1 {
    max-width: 18ch;
    margin: 0 0 var(--space-3);
    font-size: var(--fs-kb-h1-mobile);
    font-weight: 500;
    line-height: 1.15;
    color: var(--ink);
}
.text {
    max-width: 560px;
    margin: 0 0 var(--space-4);
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    color: var(--ink-muted);
}
.actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
}
@media (min-width: 761px) {
    section {
        padding-block: var(--section-space);
    }
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    .text {
        font-size: var(--fs-kb-lead);
        line-height: var(--lh-kb-lead);
    }
}
</style>
