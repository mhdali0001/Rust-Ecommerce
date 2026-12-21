<script setup>
defineProps({
    items: { type: Array, required: true },
    /** gift | truck | exchange | shield, one per item. With icons the list becomes a large grid. */
    icons: { type: Array, default: null },
});
</script>

<template>
    <ul v-if="icons" class="icons">
        <li v-for="(item, index) in items" :key="item.title">
            <svg
                aria-hidden="true"
                width="40"
                height="40"
                viewBox="0 0 40 40"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
            >
                <template v-if="icons[index] === 'gift'">
                    <rect x="7" y="16" width="26" height="17" />
                    <path d="M5 10h30v6H5zM20 10v23M20 10c-3-7-10-5-7 0M20 10c3-7 10-5 7 0" />
                </template>
                <template v-else-if="icons[index] === 'truck'">
                    <path d="M4 11h21v17H4zM25 16h7l5 6v6H25z" />
                    <circle cx="11" cy="30" r="3" />
                    <circle cx="30" cy="30" r="3" />
                </template>
                <path v-else-if="icons[index] === 'exchange'" d="M9 15a12 12 0 1 1 1 12M9 7v8h8" />
                <template v-else-if="icons[index] === 'shield'">
                    <path d="M20 5l13 5v9c0 9-6 14-13 16C13 33 7 28 7 19v-9z" />
                    <path d="M14 20l4 4 8-8" />
                </template>
            </svg>
            <h3>{{ item.title }}</h3>
            <p>{{ item.text }}</p>
        </li>
    </ul>
    <ul v-else class="strip">
        <li v-for="item in items" :key="item.title" v-reveal>
            <span class="square" aria-hidden="true"></span>
            <div>
                <h3>{{ item.title }}</h3>
                <p>{{ item.text }}</p>
            </div>
        </li>
    </ul>
</template>

<style scoped>
ul {
    margin: 0;
    padding: 0;
    list-style: none;
}
h3,
p {
    margin: 0;
}
p {
    color: var(--ink-muted);
}
.strip {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: var(--space-3);
}
.strip li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
}
.strip h3 {
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
    font-weight: 500;
    color: var(--ink);
}
.strip p {
    font-size: 14px;
    line-height: 20px;
}
.square {
    flex-shrink: 0;
    width: 8px;
    height: 8px;
    margin-top: 8px;
    background: var(--ink);
}
.icons {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
}
.icons svg {
    color: var(--amber-text);
}
.icons h3 {
    margin: var(--space-2) 0 var(--space-1);
    font-size: var(--fs-kb-lead-mobile);
    line-height: var(--lh-kb-lead);
    font-weight: 500;
    color: var(--ink);
}
.icons p {
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
}
@media (min-width: 761px) {
    .icons {
        grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .icons h3 {
        font-size: var(--fs-kb-h3);
    }
}
@media (min-width: 1025px) {
    .icons {
        grid-template-columns: repeat(4, minmax(0, 1fr));
    }
}
</style>
