<script setup>
const COLORS = ['oud', 'misk', 'gul'];

defineProps({ content: { type: Object, required: true } });
</script>

<template>
    <section aria-labelledby="story-values">
        <div class="container">
            <h2 id="story-values" v-reveal:lines>{{ content.title }}</h2>
            <ul role="list">
                <li
                    v-for="(item, index) in content.items"
                    :key="item.title"
                    v-reveal
                    :style="{ borderColor: `var(--${COLORS[index % COLORS.length]})` }"
                >
                    <span class="num" aria-hidden="true">{{ String(index + 1).padStart(2, '0') }}</span>
                    <h3>{{ item.title }}</h3>
                    <p>{{ item.text }}</p>
                </li>
            </ul>
        </div>
    </section>
</template>

<style scoped>
section {
    padding-block: var(--section-space-mobile);
    background: var(--ham-raised);
}
h2 {
    margin: 0;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.25;
    font-weight: 500;
    color: var(--ink);
}
ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-3);
    margin: var(--space-6) 0 0;
    padding: 0;
    list-style: none;
}
li {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding-top: var(--space-3);
    border-top: var(--border-strong) solid;
}
.num {
    font-size: 14px;
    color: var(--ink-muted);
}
h3 {
    margin: 0;
    font-size: var(--fs-kb-h3-mobile);
    line-height: var(--lh-kb-h3);
    font-weight: 500;
    color: var(--ink);
}
p {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
    color: var(--ink-muted);
}
html[lang='ar'] p {
    line-height: var(--lh-arabic);
}
@media (min-width: 761px) {
    section {
        padding-block: var(--space-16);
    }
    h2 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
    h3 {
        font-size: var(--fs-kb-h3);
    }
}
</style>
