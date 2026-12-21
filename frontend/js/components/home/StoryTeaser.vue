<script setup>
import AppButton from '../AppButton.vue';
import BrandSeal from '../BrandSeal.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { paths } = useSite();
</script>

<template>
    <section aria-labelledby="story-title">
        <div v-parallax="0.15" class="seal"><BrandSeal /></div>
        <div class="container inner">
            <p id="story-title" v-reveal class="eyebrow on-dark">{{ content.eyebrow }}</p>
            <p v-reveal:lines class="text">{{ content.text }}</p>
            <div v-reveal>
                <AppButton variant="secondary" on-dark :href="paths.story">{{ content.button }}</AppButton>
            </div>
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
    inset-inline-end: -20%;
    inset-block-start: 10%;
    width: 70%;
    opacity: 0.18;
}
.inner {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    padding-block: var(--space-12);
}
.text {
    max-width: 48rem;
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.3;
    font-weight: 400;
}
@media (min-width: 761px) {
    .inner {
        padding-block: var(--space-16);
    }
    .text {
        font-size: clamp(32px, 4vw, 48px);
    }
}
.eyebrow {
    line-height: 16px;
}
</style>
