import { computed } from 'vue';
import { usePage } from '@inertiajs/vue3';

/** The props the server (src/site.rs) sends with every page, as computed refs. */
export function useSite() {
    const page = usePage();
    const prop = (name) => computed(() => page.props[name]);

    const common = prop('common');
    const site = prop('site');

    return {
        common,
        site,
        locale: prop('locale'),
        pageKey: prop('pageKey'),
        paths: prop('paths'),
        alternates: prop('alternates'),
        stores: prop('stores'),
        newTab: computed(() => common.value.newTab),
        whatsappUrl: computed(() => whatsappLink(site.value, common.value.whatsapp.message)),
    };
}

export function whatsappLink(site, message) {
    return `${site.contact.whatsapp.url}?text=${encodeURIComponent(message)}`;
}
