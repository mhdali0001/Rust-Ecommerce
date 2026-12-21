/**
 * Store links with campaign parameters: open stores first, then WhatsApp (optional), then the ones coming soon.
 * `placement` ends up in utm_content, e.g. footer_trendyol.
 */
export function storeLinks({ stores, utm }, placement, whatsapp = null) {
    const open = stores
        .filter((store) => store.status !== 'soon' && store.baseUrl)
        .map((store) => {
            const separator = store.baseUrl.includes('?') ? '&' : '?';
            const query = `utm_source=${utm.source}&utm_medium=${utm.medium}&utm_campaign=${utm.campaign}&utm_content=${placement}_${store.id}`;
            return { id: store.id, name: store.name, kind: 'store', url: `${store.baseUrl}${separator}${query}` };
        });
    const soon = stores
        .filter((store) => store.status === 'soon')
        .map((store) => ({ id: store.id, name: store.name, kind: 'soon' }));

    return [...open, ...(whatsapp ? [{ id: 'whatsapp', kind: 'whatsapp', ...whatsapp }] : []), ...soon];
}
