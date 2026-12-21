<script setup>
import BrandSeal from '../BrandSeal.vue';

defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section aria-labelledby="story-title">
        <div v-parallax="0.18" class="seal"><BrandSeal /></div>
        <div class="container inner">
            <p v-reveal class="eyebrow">{{ content.eyebrow }}</p>
            <h1 id="story-title" v-reveal:lines>{{ content.heading }}</h1>
            <p v-reveal class="lead">{{ content.text }}</p>
        </div>
    </section>
</template>

<style scoped>
section {
    position: relative;
    overflow: clip;
    background: var(--oud);
    color: var(--on-oud);
}
.seal {
    position: absolute;
    inset-block-start: 12%;
    inset-inline-end: -18%;
    width: min(120vw, 1100px);
    color: var(--ham);
    opacity: 0.14;
    pointer-events: none;
}
.inner {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-block: var(--space-16) var(--space-12);
}
.eyebrow {
    color: inherit;
}
h1 {
    max-width: 820px;
    margin: 0;
    font-size: 40px;
    line-height: 1.1;
    font-weight: 400;
    color: var(--on-oud);
}
.lead {
    max-width: 640px;
    margin: 0;
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    font-weight: 300;
}
html[lang='ar'] .lead {
    line-height: var(--lh-arabic);
}
@media (min-width: 761px) {
    .inner {
        padding-block: 160px var(--space-16);
    }
    .seal {
        inset-inline-end: -12%;
        width: min(80vw, 1100px);
    }
    h1 {
        font-size: clamp(48px, 6vw, 72px);
    }
    .lead {
        font-size: var(--fs-kb-lead);
        line-height: var(--lh-kb-lead);
    }
}
</style>
