<script setup>
defineProps({
    eyebrow: { type: String, required: true },
    heading: { type: String, required: true },
    lead: { type: String, default: '' },
});
</script>

<template>
    <header>
        <p v-reveal class="eyebrow">{{ eyebrow }}</p>
        <h1 v-reveal:lines>{{ heading }}</h1>
        <p v-if="lead" v-reveal class="lead">{{ lead }}</p>
    </header>
</template>

<style scoped>
header {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    box-sizing: border-box;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--space-8) var(--gutter) var(--space-6);
}
h1 {
    max-width: 18ch;
    margin: 0;
    font-size: var(--fs-kb-h1-mobile);
    line-height: 1.2;
    font-weight: 500;
}
.lead {
    max-width: 60ch;
    margin: 0;
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    font-weight: 300;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    header {
        padding-block: var(--section-space) var(--space-8);
    }
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    .lead {
        font-size: var(--fs-kb-lead);
        line-height: var(--lh-kb-lead);
    }
}
</style>
