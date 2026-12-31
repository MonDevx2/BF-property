import type { Metadata } from 'next';
import { headers } from 'next/headers';
import './globals.css';
import { fetchCurrentUser, fetchExchangeRates, fetchSystemStatus, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { getSiteUrl } from '@/lib/site-url';
import { AppShell } from '@/components/AppShell';

export const metadata: Metadata = {
  metadataBase: new URL(getSiteUrl()),
  title: 'BF-property | Modern Real Estate Platform in Thailand',
  description: 'Search, list, and finance houses, townhouses, and condominiums across Thailand with SSR performance.',
};

export default async function RootLayout({ children }: { children: React.ReactNode }) {
  const reqHeaders = await headers();
  const pathname = reqHeaders.get('x-pathname') || '/';
  const [{ locale, currency, theme }, user, status, exchangeRates] = await Promise.all([
    getPreferences(),
    fetchCurrentUser(),
    fetchSystemStatus(),
    fetchExchangeRates(),
  ]);
  const dict = getDictionary(locale);

  const allowDuringMaintenance =
    user?.role === 'admin' || pathname.startsWith('/auth/signin');
  const effectiveAnnouncement =
    status.maintenance && user?.role === 'admin'
      ? { active: true, text: `[Maintenance Mode] ${status.announcement.text || dict.maintenanceTitle}` }
      : status.announcement;

  return (
    <html lang={locale} data-theme={theme}>
      <body>
        {status.maintenance && !allowDuringMaintenance ? (
          <div style={{ minHeight: '100vh', display: 'grid', placeItems: 'center', padding: '2rem', textAlign: 'center' }}>
            <div className="card" style={{ padding: '2.5rem', maxWidth: 460 }}>
              <h1>{dict.maintenanceTitle}</h1>
              <p style={{ color: 'var(--text-muted)' }}>{dict.maintenanceDesc}</p>
            </div>
          </div>
        ) : (
          <AppShell
            initialUser={user}
            initialLocale={locale}
            initialCurrency={currency}
            initialTheme={theme}
            initialExchangeRates={exchangeRates}
            announcement={effectiveAnnouncement}
            hotelsEnabled={status.hotels_enabled}
            boostPrice={status.boost_price}
            supportEmail={process.env.SUPPORT_EMAIL || undefined}
          >
            {children}
          </AppShell>
        )}
      </body>
    </html>
  );
}
