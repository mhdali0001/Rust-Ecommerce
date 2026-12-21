<script setup>
defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section class="container" aria-labelledby="story-how">
        <h2 id="story-how" v-reveal:lines>{{ content.title }}</h2>
        <div class="text">
            <p v-for="paragraph in content.paragraphs" :key="paragraph" v-reveal>{{ paragraph }}</p>
        </div>
    </section>
</template>

<style scoped>
section {
    display: grid;
    gap: var(--space-4);
    padding-block: var(--section-space-mobile);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
    color: var(--ink);
}
.text {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    font-size: 18px;
    line-height: 30px;
    font-weight: 300;
    color: var(--ink);
}
.text p {
    margin: 0;
}
html[lang='ar'] .text {
    line-height: var(--lh-arabic);
}
@media (min-width: 761px) {
    section {
        grid-template-columns: 1fr 2fr;
        gap: var(--space-8);
        padding-block: var(--space-16);
    }
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
