/** Swaps the page-specific head tags on client-side visits. Same data as the server prints: src/inertia.rs. */
export function syncHead({ title, tags }, locale) {
    document.title = title;
    document.documentElement.lang = locale;
    document.documentElement.dir = locale === 'ar' ? 'rtl' : 'ltr';

    document.head.querySelectorAll('[data-seo]').forEach((element) => element.remove());
    document.head.append(
        ...tags.map(({ tag, attrs, text }) => {
            const element = document.createElement(tag);
            element.dataset.seo = '';
            Object.entries(attrs).forEach(([name, value]) => element.setAttribute(name, value));
            if (text) element.textContent = text;
            return element;
        }),
    );
}
