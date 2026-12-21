<script setup>
defineProps({
    header: { type: Object, required: true },
    /** [{ id, title }] */
    groups: { type: Array, required: true },
});
</script>

<template>
    <header>
        <p v-reveal class="eyebrow">{{ header.eyebrow }}</p>
        <h1 v-reveal:lines>{{ header.heading }}</h1>
        <p v-reveal class="lead">{{ header.lead }}</p>
        <nav v-reveal :aria-label="header.groupsLabel">
            <ul>
                <li v-for="group in groups" :key="group.id">
                    <a :href="`#${group.id}`">{{ group.title }}</a>
                </li>
            </ul>
        </nav>
    </header>
</template>

<style scoped>
.eyebrow {
    margin: 0 0 var(--space-2);
}
h1 {
    margin: 0;
    font-size: var(--fs-kb-h1-mobile);
    line-height: 1.2;
    font-weight: 500;
    color: var(--ink);
}
.lead {
    margin: var(--space-2) 0 0;
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    color: var(--ink-muted);
}
ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin: var(--space-4) 0 0;
    padding: 0;
    list-style: none;
}
a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    padding: 0 var(--space-2);
    border: var(--border-hairline) solid var(--line-strong);
    border-radius: var(--radius-0);
    font-size: 14px;
    text-decoration: none;
    color: var(--ink);
}
a:hover {
    background: var(--ink);
    border-color: var(--ink);
    color: var(--ham);
}
@media (min-width: 761px) {
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    .lead {
        font-size: var(--fs-kb-lead);
        line-height: var(--lh-kb-lead);
    }
}
</style>
