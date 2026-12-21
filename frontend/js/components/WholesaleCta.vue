<script setup>
import AppButton from './AppButton.vue';

defineProps({
    title: { type: String, required: true },
    text: { type: String, required: true },
    button: { type: String, required: true },
    href: { type: String, required: true },
    /** Full-width band instead of a card. */
    band: { type: Boolean, default: false },
});
</script>

<template>
    <section v-if="band" class="wholesale-cta band" aria-labelledby="wholesale-title">
        <div v-reveal class="inner">
            <div class="copy">
                <h2 id="wholesale-title">{{ title }}</h2>
                <p>{{ text }}</p>
            </div>
            <AppButton :href="href">{{ button }}</AppButton>
        </div>
    </section>
    <div v-else class="wholesale-cta">
        <h2>{{ title }}</h2>
        <p>{{ text }}</p>
        <AppButton :href="href">{{ button }}</AppButton>
    </div>
</template>

<style scoped>
.band.wholesale-cta {
    display: block;
    padding: 0;
    background: var(--amber-soft);
}
.inner {
    box-sizing: border-box;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter);
}
.copy {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-width: 560px;
}
.wholesale-cta {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-4);
    background: var(--amber-soft);
}
h2,
p {
    margin: 0;
}
h2 {
    font-size: var(--fs-kb-h3-mobile);
    line-height: 1.35;
    font-weight: 500;
}
a {
    margin-top: var(--space-1);
}
@media (min-width: 761px) {
    .wholesale-cta:not(.band) {
        padding: var(--space-6);
    }
    .inner {
        padding-block: var(--section-space);
    }
    h2 {
        font-size: var(--fs-kb-h3);
        line-height: var(--lh-kb-h3);
    }
}
.band h2 {
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
}
@media (min-width: 761px) {
    .band h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
.inner a {
    margin-top: 0;
}
</style>
