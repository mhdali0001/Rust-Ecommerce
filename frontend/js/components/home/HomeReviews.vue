<script setup>
import ReviewCard from './ReviewCard.vue';
import SectionHeading from '../SectionHeading.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { locale } = useSite();
</script>

<template>
    <section aria-labelledby="reviews-title">
        <div class="container">
            <SectionHeading v-reveal heading-id="reviews-title" :eyebrow="content.eyebrow" :heading="content.title" />
            <ul>
                <li v-for="review in content.items" :key="review.source + review.text" v-reveal>
                    <ReviewCard :text="review.text" :source="review.source" :lang="locale" />
                </li>
            </ul>
        </div>
    </section>
</template>

<style scoped>
.container {
    padding-block: var(--section-space-mobile) 0;
}
.section-heading {
    margin-bottom: var(--space-6);
}
ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
}
li {
    display: flex;
}
.review-card {
    width: 100%;
}
@media (min-width: 761px) {
    .container {
        padding-block-start: var(--section-space);
    }
}
</style>
