<script setup>
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { site, newTab, whatsappUrl } = useSite();
</script>

<template>
    <section class="container" aria-labelledby="contact-title">
        <p v-reveal class="eyebrow">{{ content.intro.eyebrow }}</p>
        <h1 id="contact-title" v-reveal:lines>{{ content.intro.heading }}</h1>
        <p v-reveal class="lead">{{ content.intro.text }}</p>
        <ul>
            <li v-reveal data-lift>
                <a
                    target="_blank"
                    rel="noopener"
                    data-umami-event="whatsapp_click"
                    data-umami-event-location="contact"
                    :href="whatsappUrl"
                >
                    <span class="k">{{ content.cards.whatsapp }}</span>
                    <span class="v"
                        ><bdi dir="ltr">{{ site.contact.whatsapp.number }}</bdi></span
                    >
                    <span class="s">{{ content.intro.reply }}</span>
                    <span class="visually-hidden">{{ newTab }}</span>
                </a>
            </li>
            <li v-reveal data-lift>
                <a :href="`mailto:${site.contact.email}`">
                    <span class="k">{{ content.cards.email }}</span>
                    <span class="v"
                        ><bdi dir="ltr">{{ site.contact.email }}</bdi></span
                    >
                    <span class="s">{{ content.intro.reply }}</span>
                </a>
            </li>
            <li v-reveal data-lift>
                <a :href="`mailto:${site.contact.emails.sales}`">
                    <span class="k">{{ content.cards.sales }}</span>
                    <span class="v"
                        ><bdi dir="ltr">{{ site.contact.emails.sales }}</bdi></span
                    >
                </a>
            </li>
            <li v-reveal data-lift>
                <a :href="`mailto:${site.contact.emails.hr}`">
                    <span class="k">{{ content.cards.hr }}</span>
                    <span class="v"
                        ><bdi dir="ltr">{{ site.contact.emails.hr }}</bdi></span
                    >
                </a>
            </li>
            <li v-reveal data-lift>
                <a target="_blank" rel="noopener" :href="site.contact.instagram">
                    <span class="k">{{ content.cards.instagram }}</span>
                    <span class="v"
                        ><bdi dir="ltr">{{ content.cards.instagramHandle }}</bdi></span
                    >
                    <span class="visually-hidden">{{ newTab }}</span>
                </a>
            </li>
            <li v-reveal data-lift>
                <div class="static">
                    <span class="k">{{ content.cards.address }}</span>
                    <span class="v addr">{{ content.cards.city }}</span>
                    <span class="k areas-label">{{ content.serviceAreas.label }}</span>
                    <ul class="areas">
                        <li v-for="country in site.serviceAreas" :key="country">
                            <img width="24" height="18" alt="" :src="`/flags/${country}.svg`" />
                            <span>{{ content.serviceAreas.countries[country] }}</span>
                        </li>
                    </ul>
                </div>
            </li>
        </ul>
    </section>
</template>

<style scoped>
section {
    padding-block: var(--section-space-mobile);
}
.eyebrow {
    margin: 0 0 var(--space-3);
    font-family: var(--font-text);
    font-weight: 600;
    letter-spacing: 0.2em;
}
h1 {
    margin: 0 0 var(--space-4);
    font-size: var(--fs-kb-h1-mobile);
    line-height: 1.2;
}
.lead {
    max-width: 62ch;
    margin: 0 0 var(--space-6);
    font-size: var(--fs-kb-lead);
    color: var(--ink-muted);
}
ul {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
}
a,
.static {
    display: flex;
    flex-direction: column;
    gap: 4px;
    box-sizing: border-box;
    height: 100%;
    padding: var(--space-4);
    background: var(--paper);
    border: var(--border-hairline) solid var(--line-strong);
    color: inherit;
    text-decoration: none;
}
.k {
    font-size: var(--fs-kb-eyebrow);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--ink-muted);
}
.v {
    overflow-wrap: anywhere;
    font-size: var(--fs-kb-lead);
}
.v.addr {
    font-size: var(--fs-kb-body);
}
.s {
    font-size: var(--fs-kb-body);
    color: var(--ink-muted);
}
html[lang='ar'] .k {
    letter-spacing: 0;
    text-transform: none;
}
@media (min-width: 761px) {
    section {
        padding-block: var(--section-space);
    }
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    ul {
        grid-template-columns: repeat(2, minmax(0, 1fr));
    }
}
.areas-label {
    margin-top: var(--space-2);
}
.areas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
}
.areas li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--fs-kb-body);
}
.areas img {
    display: block;
    border: var(--border-hairline) solid var(--line);
}
</style>
