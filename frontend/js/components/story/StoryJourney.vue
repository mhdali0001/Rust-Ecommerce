<script setup>
import StoryTimeline from './StoryTimeline.vue';

defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section class="container" aria-labelledby="story-journey">
        <h2 id="story-journey" v-reveal:lines>{{ content.title }}</h2>
        <StoryTimeline :steps="content.items" />
    </section>
</template>

<style scoped>
section {
    padding-block: var(--section-space-mobile);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
    color: var(--ink);
}
@media (min-width: 761px) {
    section {
        padding-block: var(--space-16);
    }
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
