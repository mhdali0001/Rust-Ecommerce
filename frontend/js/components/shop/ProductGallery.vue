<script setup>
import { ref, useTemplateRef } from 'vue';
import ProductPhoto from './ProductPhoto.vue';
import { fill } from '../../lib/shop';

const props = defineProps({
    name: { type: String, required: true },
    pictures: { type: Array, required: true },
    texts: { type: Object, required: true },
});

const active = ref(0);
const strip = useTemplateRef('strip');

/** Swiping moves the strip; the thumbnails follow. scrollLeft is negative in right-to-left pages. */
function onScroll() {
    active.value = Math.round(Math.abs(strip.value.scrollLeft) / strip.value.clientWidth);
}
function show(index) {
    strip.value.children[index].scrollIntoView({ block: 'nearest', inline: 'start', behavior: 'smooth' });
}
const label = (index) => fill(props.texts.photo, { n: index + 1 });
</script>

<template>
    <div class="gallery">
        <template v-if="pictures.length > 1">
            <div ref="strip" class="strip" tabindex="0" role="group" :aria-label="texts.photos" @scroll.passive="onScroll">
                <ProductPhoto
                    v-for="(picture, index) in pictures"
                    :key="picture.full"
                    class="slide"
                    :src="picture.full"
                    :name="index ? `${name}, ${label(index)}` : name"
                    :eager="index === 0"
                />
            </div>
            <div class="thumbs">
                <button
                    v-for="(picture, index) in pictures"
                    :key="picture.thumb"
                    type="button"
                    :aria-label="label(index)"
                    :aria-current="index === active"
                    @click="show(index)"
                >
                    <img :src="picture.thumb" alt="" />
                </button>
            </div>
        </template>
        <ProductPhoto v-else class="single" :src="pictures[0]?.full" :name="name" eager />
    </div>
</template>

<style scoped>
.gallery {
    min-width: 0;
}
.strip {
    display: flex;
    overflow-x: auto;
    scroll-snap-type: x mandatory;
    scrollbar-width: none;
    border: 1px solid var(--line);
}
.strip:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 3px;
}
.slide {
    flex: 0 0 100%;
    scroll-snap-align: start;
}
.single {
    border: 1px solid var(--line);
}
.thumbs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: var(--space-1);
}
.thumbs button {
    width: 72px;
    height: 72px;
    padding: 0;
    border: 1px solid var(--line);
    background: var(--paper);
    cursor: pointer;
}
.thumbs button[aria-current='true'] {
    border: 2px solid var(--ink);
}
.thumbs img {
    width: 100%;
    height: 100%;
    object-fit: contain;
}
</style>
