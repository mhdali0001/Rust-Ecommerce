<script setup>
const COLORS = ['oud', 'misk', 'gul', 'amber'];

defineProps({ steps: { type: Array, required: true } });
</script>

<template>
    <ol role="list">
        <li v-for="(step, index) in steps" :key="step.when" v-reveal>
            <span
                class="dot"
                aria-hidden="true"
                :style="{ background: `var(--${COLORS[index % COLORS.length]})` }"
            ></span>
            <span class="when">{{ step.when }}</span>
            <span class="text">{{ step.text }}</span>
        </li>
    </ol>
</template>

<style scoped>
ol {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    margin: var(--space-8) 0 0;
    padding: 0;
    padding-inline-start: var(--space-6);
    list-style: none;
}
ol:before {
    content: '';
    position: absolute;
    inset-block: var(--space-1);
    inset-inline-start: 7px;
    width: 2px;
    background: var(--ink);
}
li {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
}
.dot {
    position: absolute;
    inset-inline-start: calc(-1 * var(--space-6));
    top: var(--space-1);
    width: 16px;
    height: 16px;
    border-radius: var(--radius-round);
}
.when {
    font-size: 36px;
    line-height: 1.1;
    font-weight: 300;
    color: var(--ink);
}
.text {
    max-width: 560px;
    font-size: 18px;
    line-height: 28px;
    color: var(--ink);
}
html[lang='ar'] .text {
    line-height: var(--lh-arabic);
}
@media (min-width: 761px) {
    .when {
        font-size: 56px;
    }
}
</style>
