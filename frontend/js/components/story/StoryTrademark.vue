<script setup>
defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section class="container" :aria-label="content.label">
        <dl v-reveal>
            <dt>{{ content.label }}</dt>
            <dd>{{ content.line }}</dd>
        </dl>
    </section>
</template>

<style scoped>
section {
    padding-block-end: var(--section-space-mobile);
}
dl {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding-block: var(--space-3);
    border-block: var(--border-hairline) solid var(--line);
}
dt {
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 500;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
    color: var(--ink-muted);
}
html[lang='ar'] dt {
    letter-spacing: 0;
    text-transform: none;
}
dd {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
    color: var(--ink);
}
@media (min-width: 761px) {
    section {
        padding-block-end: var(--space-16);
    }
}
</style>
