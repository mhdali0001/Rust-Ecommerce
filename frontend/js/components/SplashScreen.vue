<script>
import { ref } from 'vue';

// Shared by all visits in this tab, so returning to the home page does not play the splash again.
const visible = ref(true);
</script>

<script setup>
import { onMounted } from 'vue';
import BrandSeal from './BrandSeal.vue';

const STORAGE_KEY = 'aromenza-splash-shown'; // named in the cookie policy

onMounted(() => {
    try {
        if (sessionStorage.getItem(STORAGE_KEY)) visible.value = false;
        else sessionStorage.setItem(STORAGE_KEY, '1');
    } catch {
        // Storage can be blocked; the splash then simply plays once per page load.
    }
});
</script>

<template>
    <!-- Styled in app.css. The animation also ends without JS. -->
    <div v-if="visible" id="splash" aria-hidden="true" @animationend="visible = false"><BrandSeal /></div>
</template>
