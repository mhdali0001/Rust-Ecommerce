<script setup>
defineProps({
    href: { type: String, required: true },
    label: { type: String, required: true },
});
</script>

<template>
    <a
        class="wa-float"
        target="_blank"
        rel="noopener"
        data-umami-event="whatsapp_click"
        data-umami-event-location="float"
        :href="href"
        :aria-label="label"
    >
        <svg viewBox="0 0 24 24" width="26" height="26" aria-hidden="true" focusable="false">
            <path
                d="M4 5h16v11H9.5L5 20v-4H4z"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
            />
            <path d="M8 9.5h8M8 12.5h5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
        </svg>
    </a>
</template>

<style scoped>
.wa-float {
    position: fixed;
    inset-inline-end: var(--gutter);
    inset-block-end: calc(var(--gutter) + env(safe-area-inset-bottom, 0px));
    z-index: 40;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 56px;
    height: 56px;
    border: 2px solid var(--ham);
    border-radius: var(--radius-round);
    background: var(--ink);
    color: var(--ham);
    box-shadow: var(--shadow-lift);
    text-decoration: none;
}
.wa-float:hover {
    background: var(--oud);
    color: var(--ham);
}
.wa-float:focus-visible {
    outline-color: var(--ink);
    outline-offset: 3px;
}
</style>
