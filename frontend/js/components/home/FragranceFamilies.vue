<script setup>
import { onBeforeUnmount, onMounted, useTemplateRef } from 'vue';
import BrandSeal from '../BrandSeal.vue';
import SiteLink from '../SiteLink.vue';
import { useSite } from '../../composables/useSite';
import { prefersReducedMotion } from '../../lib/motion';

defineProps({ content: { type: Object, required: true } });

const { site, locale, paths } = useSite();
const sticky = useTemplateRef('sticky');
const panels = useTemplateRef('panels');
let observer;

// The sticky background takes the colour of the panel that fills most of the screen.
onMounted(() => {
    if (prefersReducedMotion() || window.matchMedia('(max-width: 760px)').matches) return;

    observer = new IntersectionObserver(
        (entries) => {
            const [current] = entries
                .filter((entry) => entry.isIntersecting)
                .sort((a, b) => b.intersectionRatio - a.intersectionRatio);
            if (current) {
                sticky.value.style.setProperty('--family-color', `var(--${current.target.dataset.familyColor})`);
            }
        },
        { threshold: 0.5 },
    );
    panels.value.querySelectorAll('li').forEach((panel) => observer.observe(panel));
});
onBeforeUnmount(() => observer?.disconnect());
</script>

<template>
    <section :aria-label="content.label">
        <div ref="sticky" class="sticky" aria-hidden="true">
            <div v-parallax="0.12" class="seal"><BrandSeal /></div>
        </div>
        <ul ref="panels" class="panels">
            <li
                v-for="(family, index) in site.families"
                :key="family.id"
                class="panel"
                :data-family-color="family.color"
                :style="{ '--fam': `var(--${family.color})`, '--on-fam': `var(--on-${family.color})` }"
            >
                <SiteLink data-lift class="link" :href="`${paths.catalogs}#${family.catalog}`">
                    <span class="name" :lang="locale">{{ content.items[index].name }}</span>
                    <span class="open">{{ content.open }}</span>
                </SiteLink>
            </li>
        </ul>
    </section>
</template>

<style scoped>
section {
    position: relative;
    display: grid;
}
.sticky,
.panels {
    grid-area: 1/1;
}
.sticky {
    position: sticky;
    top: 0;
    height: 100vh;
    height: 100svh;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: clip;
    background: var(--family-color, var(--oud));
    color: var(--ham);
    transition: background-color 0.5s ease;
}
.seal {
    width: min(90vw, 900px);
    opacity: 0.16;
    color: var(--ham);
}
.panels {
    position: relative;
    z-index: 1;
    margin: 0;
    padding: 0;
    list-style: none;
}
.panel {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    min-height: 100svh;
    background: var(--fam);
    color: var(--on-fam);
}
html.js .panel {
    background: transparent;
}
.link {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-6) var(--gutter);
    color: inherit;
    text-decoration: none;
}
.name {
    font-family: var(--font-display);
    font-size: clamp(56px, 16vw, 168px);
    font-weight: 600;
    letter-spacing: 0.06em;
    line-height: 1;
    text-transform: uppercase;
}
.open {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    font-weight: 500;
    text-decoration: underline;
    text-underline-offset: 4px;
}
.link:hover,
.link:focus-visible {
    box-shadow: none;
}
@media (max-width: 760px) {
    section {
        display: block;
    }
    .sticky {
        display: none;
    }
    html.js .panel,
    .panel {
        min-height: 0;
        background: var(--fam);
    }
    .link {
        padding-block: var(--space-6);
    }
    .name {
        font-size: clamp(44px, 14vw, 72px);
    }
}
@media (prefers-reduced-motion: reduce) {
    .sticky {
        position: static;
        height: auto;
        transition: none;
    }
    html.js .panel {
        background: var(--fam);
    }
}
</style>
