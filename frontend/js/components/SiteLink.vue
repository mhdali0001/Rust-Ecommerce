<script setup>
import { computed } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';

const props = defineProps({
    /** Site path, optionally with query and #fragment. */
    href: { type: String, required: true },
});

const page = usePage();

/** A fragment on the current page needs no server visit: let the browser scroll to it. */
const localFragment = computed(() => {
    const [path, fragment] = props.href.split('#');
    return fragment && path === page.url.split(/[?#]/)[0] ? `#${fragment}` : null;
});
</script>

<template>
    <a v-if="localFragment" :href="localFragment"><slot /></a>
    <Link v-else :href="href" view-transition><slot /></Link>
</template>
