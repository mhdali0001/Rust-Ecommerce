<script setup>
/** Line drawing shown where a product category has no photo yet. */
defineProps({
    kind: { type: String, required: true }, // bottle | sticks | car
});
</script>

<template>
    <svg
        width="120"
        height="160"
        viewBox="0 0 120 160"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        aria-hidden="true"
    >
        <template v-if="kind === 'bottle'">
            <rect x="45" y="12" width="30" height="8" />
            <path
                d="M45 20 Q40 32 36 40 L32 60 L32 140 Q32 148 40 148 L80 148 Q88 148 88 140 L88 60 L84 40 Q80 32 75 20 Z"
            />
            <line x1="32" y1="80" x2="88" y2="80" stroke-width="1" />
            <line x1="32" y1="100" x2="88" y2="100" stroke-width="1" />
            <circle cx="60" cy="118" r="6" />
        </template>
        <template v-else-if="kind === 'sticks'">
            <rect x="38" y="90" width="44" height="58" />
            <rect x="44" y="82" width="32" height="12" />
            <line x1="52" y1="82" x2="42" y2="20" />
            <line x1="58" y1="82" x2="58" y2="12" />
            <line x1="64" y1="82" x2="68" y2="16" />
            <line x1="70" y1="82" x2="80" y2="22" />
            <line x1="38" y1="124" x2="82" y2="124" stroke-width="1" />
        </template>
        <template v-else>
            <rect x="38" y="50" width="44" height="80" rx="4" />
            <line x1="60" y1="50" x2="60" y2="30" />
            <circle cx="60" cy="26" r="4" />
            <path d="M44 90 Q52 82 60 90 Q68 98 76 90" stroke-linecap="round" />
            <path d="M48 106 Q56 98 64 106 Q72 114 80 106" stroke-linecap="round" />
        </template>
    </svg>
</template>
