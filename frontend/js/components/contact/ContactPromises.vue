<script setup>
import PromiseList from '../PromiseList.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { site } = useSite();
</script>

<template>
    <section aria-labelledby="promises-title">
        <div class="inner">
            <p class="eyebrow">{{ content.eyebrow }}</p>
            <h2 id="promises-title">{{ content.title }}</h2>
            <PromiseList :items="content.items" :icons="site.promiseIcons" />
        </div>
    </section>
</template>

<style scoped>
.inner {
    box-sizing: border-box;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter);
}
.eyebrow {
    margin: 0 0 var(--space-3);
}
h2 {
    margin: 0 0 var(--space-6);
    font-size: var(--fs-kb-h2-mobile);
    font-weight: 500;
    line-height: var(--lh-kb-h2);
    color: var(--ink);
}
@media (min-width: 761px) {
    .inner {
        padding-block: var(--section-space);
    }
    h2 {
        font-size: var(--fs-kb-h2);
    }
}
</style>
