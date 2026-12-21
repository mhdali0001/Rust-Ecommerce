<script setup>
import { computed } from 'vue';
import { useSite } from '../../composables/useSite';
import { formatStat } from '../../lib/numbers';

const props = defineProps({ content: { type: Object, required: true } });

const { site, locale } = useSite();

const items = computed(() =>
    site.value.stats.map(({ id, count, decimals, suffix }, index) => ({
        id,
        animation: { count, decimals, suffix, locale: locale.value },
        text: formatStat(count, decimals, suffix, locale.value),
        label: props.content.items[index].label,
    })),
);
</script>

<template>
    <section aria-labelledby="stats-title">
        <div class="container">
            <h2 id="stats-title" v-reveal class="eyebrow on-dark">{{ content.title }}</h2>
            <ul>
                <li v-for="item in items" :key="item.id" v-reveal>
                    <span v-count-up="item.animation" class="value">{{ item.text }}</span>
                    <span class="label">{{ item.label }}</span>
                </li>
            </ul>
            <p class="note">{{ content.note }}</p>
        </div>
    </section>
</template>

<style scoped>
section {
    background: var(--ink);
    color: var(--ham);
}
.container {
    display: grid;
    gap: var(--space-6);
    padding-block: var(--section-space-mobile);
}
h2 {
    margin: 0;
}
ul {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-6) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
}
li {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding-top: var(--space-3);
    border-top: var(--border-hairline) solid var(--ink-muted);
}
.value {
    font-size: clamp(28px, 8.5vw, 72px);
    white-space: nowrap;
    line-height: 1;
    font-weight: 300;
}
.label {
    font-size: 14px;
    line-height: 20px;
    color: var(--line);
}
.note {
    margin: 0;
    font-size: 12px;
    line-height: 16px;
    color: var(--line);
}
@media (min-width: 761px) {
    .container {
        padding-block: var(--section-space);
    }
    ul {
        grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .value {
        font-size: clamp(40px, 5.5vw, 72px);
    }
}
.eyebrow {
    line-height: 16px;
}
.value {
    direction: ltr;
    unicode-bidi: isolate;
}
[dir='rtl'] .value {
    text-align: right;
}
</style>
