<script setup>
import { computed } from 'vue';
import SiteLink from './SiteLink.vue';

const props = defineProps({
    /** Site path or external URL. Without it the button renders as <button>. */
    href: { type: String, default: null },
    variant: { type: String, default: 'primary' }, // primary | secondary | ghost
    small: { type: Boolean, default: false },
    onDark: { type: Boolean, default: false },
});

const element = computed(() => {
    if (props.href === null) return 'button';
    return props.href.startsWith('/') ? SiteLink : 'a';
});
</script>

<template>
    <component :is="element" :href="href ?? undefined" class="btn" :class="[variant, { small, 'on-dark': onDark }]">
        <slot />
    </component>
</template>

<style scoped>
.btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    box-sizing: border-box;
    min-height: var(--control-height);
    padding: 0 var(--space-4);
    border: var(--border-hairline) solid transparent;
    border-radius: var(--radius-0);
    background: transparent;
    font-family: inherit;
    font-size: var(--fs-kb-body);
    font-weight: 500;
    line-height: 1.2;
    text-decoration: none;
    white-space: nowrap;
    cursor: pointer;
    transition:
        background-color 0.2s ease,
        border-color 0.2s ease,
        color 0.2s ease,
        transform 0.2s ease;
}
.btn:active {
    transform: scale(0.97);
}
@media (prefers-reduced-motion: reduce) {
    .btn,
    .btn:active {
        transition: none;
        transform: none;
    }
}
.btn:disabled {
    opacity: 0.6;
    cursor: progress;
}
.small.btn {
    min-height: 44px;
    padding: 0 var(--space-3);
    font-size: 14px;
}
.primary.btn {
    background: var(--ink);
    border-color: var(--ink);
    color: var(--ham);
}
.primary.btn:hover {
    background: var(--oud);
    border-color: var(--oud);
    color: var(--ham);
}
.primary.on-dark.btn {
    background: var(--ham);
    border-color: var(--ham);
    color: var(--ink);
}
.primary.on-dark.btn:hover {
    background: var(--ham-raised);
    border-color: var(--ham-raised);
    color: var(--ink);
}
.secondary.btn {
    border-color: var(--line-strong);
    color: var(--ink);
}
.secondary.btn:hover {
    background: var(--ink);
    border-color: var(--ink);
    color: var(--ham);
}
.secondary.on-dark.btn {
    border-color: var(--ham);
    color: var(--ham);
}
.secondary.on-dark.btn:hover {
    background: var(--ham);
    color: var(--ink);
}
.ghost.btn {
    padding-inline: 0;
    color: var(--ink);
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.ghost.on-dark.btn {
    color: var(--ham);
}
</style>
