// Shows push alerts from BF-property, also when no page of the site is open. It does nothing else:
// no caching, so the site always loads as before.

self.addEventListener('push', (event) => {
  let alert = {};
  try {
    alert = event.data ? event.data.json() : {};
  } catch {
    // An empty alert still has to show something, or the browser takes the permission away
  }
  event.waitUntil(
    self.registration.showNotification(alert.title || 'BF-property', {
      body: alert.body || '',
      icon: '/images/icons/logo192.png',
      badge: '/images/icons/logo192.png',
      // Messages of one chat replace each other
      tag: alert.link || alert.kind || 'bf-property',
      renotify: true,
      data: { link: alert.link || '/notifications' },
    })
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const target = new URL(event.notification.data?.link || '/notifications', self.location.origin);
  if (target.origin !== self.location.origin) return;
  event.waitUntil(
    self.clients.matchAll({ type: 'window' }).then(async (pages) => {
      const open = pages.find((page) => 'navigate' in page);
      if (!open) return self.clients.openWindow(target.href);
      await open.focus();
      return open.navigate(target.href);
    })
  );
});
