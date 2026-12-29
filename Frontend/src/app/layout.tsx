import type { Metadata } from 'next';
import { Prompt } from 'next/font/google';
import './globals.css';
import { fetchCurrentUser, fetchExchangeRates, fetchSystemStatus, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { AppShell } from '@/components/AppShell';

const promptFont = Prompt({
  subsets: ['latin', 'thai'],
  weight: ['400', '500', '600', '700'],
  variable: '--font-prompt',
  display: 'swap',
});

export const metadata: Metadata = {
  title: 'BF-property | Modern Real Estate Platform in Thailand',
  description: 'Search, list, and finance houses, townhouses, and condominiums across Thailand with SSR performance.',
};

export default async function RootLayout({ children }: { children: React.ReactNode }) {
  const [{ locale, currency, theme }, user, status, exchangeRates] = await Promise.all([
    getPreferences(),
    fetchCurrentUser(),
    fetchSystemStatus(),
    fetchExchangeRates(),
  ]);
  const dict = getDictionary(locale);

  return (
    <html lang={locale} data-theme={theme} className={promptFont.variable}>
      <body>
        {status.maintenance ? (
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
            announcement={status.announcement}
          >
            {children}
          </AppShell>
        )}
      </body>
    </html>
  );
}
