
const APP_SCOPE = self.registration.scope;

const INJECT_URL = new URL('inject', APP_SCOPE).href;
const ICON_URL = new URL('icons/icon-192.png', APP_SCOPE).href;

self.addEventListener('push', (event) => {
    let payload = {
        title: 'Home',
        body: 'Your injection reminder is due. Open Home to view your latest schedule.',
        url: INJECT_URL
    };

    if (event.data) {
        try {
            payload = {
                ...payload,
                ...event.data.json()
            };
        } catch {
            // Keep the default notification if the payload is malformed.
        }
    }

    event.waitUntil(
        self.registration.showNotification(payload.title, {
            body: payload.body,
            icon: ICON_URL,
            badge: ICON_URL,
            data: {
                url: payload.url
            }
        })
    );
});

self.addEventListener('notificationclick', (event) => {
    event.notification.close();

    const target = new URL(
        event.notification.data?.url ?? INJECT_URL,
        APP_SCOPE
    ).href;

    event.waitUntil(
        self.clients.matchAll({
            type: 'window',
            includeUncontrolled: true
        }).then(async (clients) => {
            for (const client of clients) {
                if ('focus' in client) {
                    await client.navigate(target);
                    return client.focus();
                }
            }

            return self.clients.openWindow(target);
        })
    );
});
