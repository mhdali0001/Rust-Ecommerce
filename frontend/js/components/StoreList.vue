<script setup>
defineProps({
    /** From lib/stores.js */
    links: { type: Array, required: true },
    placement: { type: String, required: true },
    newTabLabel: { type: String, required: true },
    variant: { type: String, default: 'plain' }, // plain | grid | cards
    goLabel: { type: String, default: '' },
    soonLabel: { type: String, default: '' },
});
</script>

<template>
    <div class="store-list">
        <ul v-if="variant === 'plain'">
            <li v-for="link in links" :key="link.id">
                <span v-if="link.kind === 'soon'" class="plain soon">{{ link.name }} ({{ soonLabel }})</span>
                <a
                    v-else
                    class="plain"
                    target="_blank"
                    rel="noopener"
                    data-umami-event="store_click"
                    :data-umami-event-store="link.id"
                    :data-umami-event-location="placement"
                    :href="link.url"
                >
                    {{ link.name }} <span class="visually-hidden">{{ newTabLabel }}</span>
                </a>
            </li>
        </ul>
        <ul v-else :class="variant">
            <li v-for="link in links" :key="link.id" v-reveal>
                <span v-if="link.kind === 'soon'" class="soon" :class="variant === 'grid' ? 'tile' : 'card'">
                    <span class="name">{{ link.name }}</span>
                    <span class="go">{{ soonLabel }}</span>
                </span>
                <a
                    v-else
                    data-lift
                    target="_blank"
                    rel="noopener"
                    :class="variant === 'grid' ? 'tile' : 'card'"
                    :data-umami-event="link.kind === 'whatsapp' ? 'whatsapp_click' : 'store_click'"
                    :data-umami-event-store="link.kind === 'store' ? link.id : null"
                    :data-umami-event-location="placement"
                    :href="link.url"
                >
                    <span class="name">{{ link.name }}</span>
                    <span class="go">{{ link.go ?? goLabel }}</span>
                    <span class="visually-hidden">{{ newTabLabel }}</span>
                </a>
            </li>
        </ul>
    </div>
</template>

<style scoped>
.store-list {
    display: block;
}
ul {
    list-style: none;
    margin: 0;
    padding: 0;
}
.plain {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    color: inherit;
    font-size: 15px;
    text-decoration: none;
}
.plain:hover {
    color: inherit;
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    border-block-start: var(--border-hairline) solid var(--line);
    border-inline-start: var(--border-hairline) solid var(--line);
}
.grid li {
    display: flex;
}
.tile {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-height: 120px;
    padding: var(--space-3) var(--space-2);
    border-block-end: var(--border-hairline) solid var(--line);
    border-inline-end: var(--border-hairline) solid var(--line);
    background: var(--ham);
    color: var(--ink);
    text-align: center;
    text-decoration: none;
}
.name {
    font-size: var(--fs-kb-lead-mobile);
    font-weight: 500;
}
.go {
    font-size: 14px;
    color: var(--ink-muted);
}
.cards {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--space-2);
}
.card {
    display: flex;
    flex-direction: column;
    gap: var(--space-0-5);
    min-height: 44px;
    padding: var(--space-2);
    border: var(--border-hairline) solid var(--line-strong);
    background: var(--ham-raised);
    color: var(--ink);
    text-decoration: none;
}
.card:hover {
    border-color: var(--ink);
}
.card .name {
    font-size: inherit;
    font-weight: 500;
}
@media (min-width: 640px) {
    .cards {
        grid-template-columns: repeat(3, 1fr);
    }
}
@media (min-width: 1100px) {
    .cards {
        grid-template-columns: repeat(6, 1fr);
    }
}
@media (min-width: 761px) {
    .grid {
        grid-template-columns: repeat(3, 1fr);
    }
    .name {
        font-size: var(--fs-kb-lead);
    }
}
@media (min-width: 1024px) {
    .grid {
        grid-template-columns: repeat(6, 1fr);
    }
}
.soon {
    opacity: 0.55;
    cursor: default;
}
.plain.soon {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    font-size: 15px;
}
</style>
