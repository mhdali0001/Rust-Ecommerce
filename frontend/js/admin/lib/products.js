import { shallowRef } from 'vue';
import { router } from '@inertiajs/vue3';
import { api } from './actions';
import { normalize } from './format';

/** Every product for the dialogs and the quick search: loaded when first needed, again after a change. */
export const products = shallowRef(null);
let loading = null;

export function loadProducts() {
    loading ??= api('products').then((list) => {
        if (Array.isArray(list)) products.value = list;
        else loading = null;
    });
    return loading;
}

// Any visit may follow a change of stock or prices.
router.on('success', () => (loading = null));

/** Products that match every word in name, code or category. An exact code comes first. */
export function searchProducts(list, text, limit = 8) {
    const query = normalize(text);
    if (!query) return [];
    const words = query.split(/\s+/);
    const found = [];
    for (const product of list ?? []) {
        if (normalize(product.code) === query) found.unshift(product);
        else if (words.every((word) => normalize(`${product.name} ${product.code ?? ''} ${product.category ?? ''}`).includes(word)))
            found.push(product);
    }
    return found.slice(0, limit);
}

export const byCode = (list, code) => {
    const wanted = normalize(code);
    return (list ?? []).find((product) => product.code && normalize(product.code) === wanted);
};
