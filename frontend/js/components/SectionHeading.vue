<script setup>
defineProps({
    eyebrow: { type: String, required: true },
    heading: { type: String, required: true },
    headingId: { type: String, required: true },
});
</script>

<template>
    <div class="section-heading">
        <p class="eyebrow">{{ eyebrow }}</p>
        <h2 :id="headingId" v-reveal:lines>{{ heading }}</h2>
    </div>
</template>

<style scoped>
.section-heading {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
}
.eyebrow {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 500;
    letter-spacing: var(--ls-kb-eyebrow);
    line-height: 16px;
    text-transform: uppercase;
    color: var(--ink-muted);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
    color: var(--ink);
}
.on-dark {
    color: var(--ham);
}
:lang(ar) .eyebrow {
    font-family: var(--font-arabic);
    letter-spacing: 0;
    text-transform: none;
}
@media (min-width: 761px) {
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
