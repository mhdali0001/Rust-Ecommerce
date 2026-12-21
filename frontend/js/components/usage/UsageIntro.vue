<script setup>
defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section aria-labelledby="usage-title">
        <div class="container">
            <p v-reveal class="eyebrow">{{ content.eyebrow }}</p>
            <h1 id="usage-title" v-reveal:lines>{{ content.heading }}</h1>
            <p v-reveal class="lead">{{ content.text }}</p>
            <div v-reveal class="notice" role="note">
                <svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
                    <circle cx="10" cy="10" r="9" stroke="currentColor" stroke-width="1.5" />
                    <path d="M10 6v4M10 13.5v.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
                </svg>
                <p>{{ content.warning }}</p>
            </div>
        </div>
    </section>
</template>

<style scoped>
section {
    padding-block: var(--section-space-mobile) var(--space-8);
    background: var(--ham);
    border-bottom: var(--border-hairline) solid var(--line);
}
.eyebrow {
    margin: 0 0 var(--space-2);
    font-weight: 600;
}
h1 {
    margin: 0 0 var(--space-3);
    font-size: var(--fs-kb-h1-mobile);
    line-height: 1.15;
    font-weight: 600;
    color: var(--ink);
}
.lead {
    max-width: 640px;
    margin: 0 0 var(--space-4);
    font-size: var(--fs-kb-lead-mobile);
    line-height: var(--lh-kb-lead);
    color: var(--ink-muted);
}
.notice {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    max-width: 640px;
    padding: var(--space-2) var(--space-3);
    border-inline-start: 2px solid var(--line-strong);
    background: var(--ham-raised);
}
.notice svg {
    flex-shrink: 0;
    margin-top: 2px;
    color: var(--ink-muted);
}
.notice p {
    margin: 0;
    font-size: 14px;
    line-height: 1.5;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    section {
        padding-block: var(--section-space);
    }
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    .lead {
        font-size: var(--fs-kb-lead);
    }
}
</style>
