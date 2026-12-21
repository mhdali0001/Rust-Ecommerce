<script setup>
defineProps({
    text: { type: String, required: true },
    source: { type: String, required: true },
    lang: { type: String, required: true },
});
</script>

<template>
    <div class="review-card">
        <figure data-lift>
            <span class="stars" aria-hidden="true">
                <svg v-for="star in 5" :key="star" viewBox="0 0 20 20" width="16" height="16">
                    <path d="M10 1.5l2.6 5.6 6.1.7-4.5 4.2 1.2 6L10 15l-5.4 3 1.2-6L1.3 7.8l6.1-.7z" />
                </svg>
            </span>
            <blockquote :lang="lang">
                <p>“{{ text }}”</p>
            </blockquote>
            <figcaption>— {{ source }}</figcaption>
        </figure>
    </div>
</template>

<style scoped>
.review-card {
    display: flex;
}
figure {
    box-sizing: border-box;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-4);
    background: var(--ham-raised);
}
.stars {
    display: flex;
    gap: 4px;
    color: var(--amber-text);
}
.stars svg {
    fill: currentColor;
}
blockquote {
    flex: 1;
    margin: 0;
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    font-weight: 300;
    color: var(--ink);
}
blockquote p {
    margin: 0;
}
figcaption {
    padding-top: var(--space-2);
    border-top: var(--border-hairline) solid var(--line);
    font-size: 14px;
    line-height: 20px;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    blockquote {
        font-size: var(--fs-kb-lead);
    }
}
</style>
