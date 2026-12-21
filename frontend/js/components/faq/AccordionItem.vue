<script setup>
defineProps({
    id: { type: String, required: true },
    question: { type: String, required: true },
    answer: { type: String, required: true },
});
</script>

<template>
    <div class="accordion-item">
        <details :id="id">
            <summary>
                <span class="q">{{ question }}</span>
                <span class="icon" aria-hidden="true"></span>
            </summary>
            <div class="a">
                <p>{{ answer }}</p>
            </div>
        </details>
    </div>
</template>

<style scoped>
.accordion-item {
    display: block;
    border-bottom: var(--border-hairline) solid var(--line);
    scroll-margin-top: var(--space-12);
}
summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: 56px;
    padding: var(--space-2) 0;
    cursor: pointer;
    list-style: none;
    font-size: var(--fs-kb-body);
    font-weight: 500;
    line-height: 1.5;
    color: var(--ink);
}
summary::-webkit-details-marker {
    display: none;
}
summary:hover .q {
    color: var(--oud);
}
summary:focus-visible {
    outline: var(--border-strong) solid var(--focus-ring);
    outline-offset: 3px;
}
.icon {
    position: relative;
    flex: none;
    width: 16px;
    height: 16px;
}
.icon:before,
.icon:after {
    content: '';
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: 0;
    width: 16px;
    height: 2px;
    margin-top: -1px;
    background: var(--ink);
    transition: transform 0.25s ease;
}
.icon:after {
    transform: rotate(90deg);
}
details[open] .icon:after {
    transform: rotate(0);
}
.a {
    padding: 0 0 var(--space-3);
    padding-inline-end: var(--space-6);
    line-height: 1.7;
    color: var(--ink-muted);
}
.a p {
    margin: 0;
}
@media (min-width: 761px) {
    summary {
        font-size: 18px;
    }
}
@media (prefers-reduced-motion: reduce) {
    .icon:before,
    .icon:after {
        transition: none;
    }
}
</style>
