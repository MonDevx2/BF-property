'use client';

import React, { createContext, useCallback, useContext, useState } from 'react';
import { usePathname, useRouter } from 'next/navigation';
import Link from 'next/link';
import {
  Building2,
  Heart,
  Home,
  LogOut,
  Menu,
  Moon,
  PlusCircle,
  RefreshCw,
  Search,
  Sun,
  User,
  X,
  ArrowUp,
} from 'lucide-react';
import type { CurrencyCode, ExchangeRates, Locale, ThemeMode, UserProfile } from '@/lib/types';
import { getDictionary, type Dictionary } from '@/lib/i18n';
import { DEFAULT_EXCHANGE_RATES, formatPrice, formatRatePill } from '@/lib/currency';
import { apiProxy, authPost } from '@/lib/api-client';
import styles from './AppShell.module.css';

interface AppContextValue {
  user: UserProfile | null;
  setUser: (u: UserProfile | null) => void;
  locale: Locale;
  currency: CurrencyCode;
  theme: ThemeMode;
  dict: Dictionary;
  exchangeRates: ExchangeRates;
  ratesLoading: boolean;
  refreshExchangeRates: (force?: boolean) => Promise<void>;
  formatMoney: (thbAmount: number) => string;
  toast: (message: string, kind?: 'success' | 'error' | 'info') => void;
  setPreference: (patch: { lang?: Locale; currency?: CurrencyCode; theme?: ThemeMode }) => Promise<void>;
}

const AppContext = createContext<AppContextValue | null>(null);

export function useApp() {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error('useApp must be used inside AppProvider');
  return ctx;
}

export function AppShell({
  initialUser,
  initialLocale,
  initialCurrency,
  initialTheme,
  initialExchangeRates = DEFAULT_EXCHANGE_RATES,
  announcement,
  children,
}: {
  initialUser: UserProfile | null;
  initialLocale: Locale;
  initialCurrency: CurrencyCode;
  initialTheme: ThemeMode;
  initialExchangeRates?: ExchangeRates;
  announcement: { active: boolean; text: string | null };
  children: React.ReactNode;
}) {
  const router = useRouter();
  const pathname = usePathname() || '/';
  const [user, setUser] = useState<UserProfile | null>(initialUser);
  const [locale, setLocale] = useState<Locale>(initialLocale);
  const [currency, setCurrency] = useState<CurrencyCode>(initialCurrency);
  const [theme, setTheme] = useState<ThemeMode>(initialTheme);
  const [exchangeRates, setExchangeRates] = useState<ExchangeRates>(initialExchangeRates);
  const [ratesLoading, setRatesLoading] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);
  const [showCookie, setShowCookie] = useState(false);
  const [cookieChecked, setCookieChecked] = useState(false);
  const [toasts, setToasts] = useState<Array<{ id: number; message: string; kind: 'success' | 'error' | 'info' }>>([]);
  const [newsletterEmail, setNewsletterEmail] = useState('');
  const [newsletterState, setNewsletterState] = useState<'idle' | 'loading' | 'done' | 'err'>('idle');

  const dict = getDictionary(locale);

  React.useEffect(() => {
    if (!cookieChecked) {
      setCookieChecked(true);
      try {
        if (!localStorage.getItem('bf_cookie_consent')) {
          setShowCookie(true);
        }
      } catch {
        // ignore storage errors
      }
    }
  }, [cookieChecked]);

  const toast = useCallback((message: string, kind: 'success' | 'error' | 'info' = 'info') => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev, { id, message, kind }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 3400);
  }, []);

  const refreshExchangeRates = useCallback(
    async (force = true) => {
      setRatesLoading(true);
      try {
        const path = force ? 'reference/exchange-rates?refresh=true' : 'reference/exchange-rates';
        const res = await apiProxy<{ data: ExchangeRates }>(path);
        if (res?.data?.rates) {
          setExchangeRates(res.data);
          if (force) {
            const label = res.data.is_live ? dict.fxLive : dict.fxFallback;
            toast(`${label}: ${formatRatePill(currency === 'THB' ? 'USD' : currency, res.data)}`, 'success');
          }
        }
      } catch {
        if (force) toast(dict.fxFallback, 'info');
      } finally {
        setRatesLoading(false);
      }
    },
    [currency, dict.fxFallback, dict.fxLive, toast]
  );

  const formatMoney = useCallback(
    (thbAmount: number) => formatPrice(thbAmount, currency, locale, exchangeRates.rates),
    [currency, locale, exchangeRates.rates]
  );

  const setPreference = useCallback(
    async (patch: { lang?: Locale; currency?: CurrencyCode; theme?: ThemeMode }) => {
      if (patch.lang) setLocale(patch.lang);
      if (patch.currency) {
        setCurrency(patch.currency);
        if (patch.currency !== 'THB') {
          void apiProxy<{ data: ExchangeRates }>('reference/exchange-rates?refresh=true')
            .then((res) => {
              if (res?.data?.rates) setExchangeRates(res.data);
            })
            .catch(() => undefined);
        }
      }
      if (patch.theme) {
        setTheme(patch.theme);
        document.documentElement.setAttribute('data-theme', patch.theme);
      }
      await fetch('/api/preferences', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(patch),
      }).catch(() => undefined);
      router.refresh();
    },
    [router]
  );

  const handleSignOut = async () => {
    await authPost('logout');
    setUser(null);
    setMobileOpen(false);
    router.push('/');
    router.refresh();
  };

  const handleCookie = (accepted: boolean) => {
    try {
      localStorage.setItem('bf_cookie_consent', accepted ? 'accepted' : 'denied');
    } catch {
      // ignore
    }
    setShowCookie(false);
  };

  const handleNewsletter = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newsletterEmail.trim()) return;
    setNewsletterState('loading');
    try {
      await apiProxy('subscriptions', {
        method: 'POST',
        body: JSON.stringify({ email: newsletterEmail.trim() }),
      });
      setNewsletterEmail('');
      setNewsletterState('done');
      toast(dict.newsletterSuccess, 'success');
    } catch {
      setNewsletterState('err');
      toast(dict.contactError, 'error');
    }
  };

  const fxTooltip = [
    exchangeRates.is_live ? dict.fxLive : dict.fxFallback,
    exchangeRates.source,
    exchangeRates.updated_at ? new Date(exchangeRates.updated_at).toLocaleString(locale === 'th' ? 'th-TH' : locale === 'zh' ? 'zh-CN' : 'en-US') : '',
  ]
    .filter(Boolean)
    .join(' · ');

  const isActive = (href: string) =>
    href === '/' ? pathname === '/' : pathname === href || pathname.startsWith(`${href}/`);

  return (
    <AppContext.Provider
      value={{
        user,
        setUser,
        locale,
        currency,
        theme,
        dict,
        exchangeRates,
        ratesLoading,
        refreshExchangeRates,
        formatMoney,
        toast,
        setPreference,
      }}
    >
      {announcement.active && announcement.text ? (
        <div className={styles.announcement}>{announcement.text}</div>
      ) : null}

      <header className={styles.header}>
        <div className={`container ${styles.headerInner}`}>
          <Link href="/" className={styles.brand}>
            <span className={styles.brandMark}>
              <Building2 size={19} />
            </span>
            <span>BF-property</span>
          </Link>

          <nav className={styles.navDesktop} aria-label="Primary">
            <Link href="/" className={`${styles.navLink} ${isActive('/') ? styles.navActive : ''}`}>
              <Home size={15} />
              <span>{dict.navHome}</span>
            </Link>
            <Link
              href="/properties"
              className={`${styles.navLink} ${isActive('/properties') ? styles.navActive : ''}`}
            >
              <Search size={15} />
              <span>{dict.navProperties}</span>
            </Link>
            <Link
              href="/listings/new"
              className={`${styles.navLink} ${isActive('/listings/new') ? styles.navActive : ''}`}
            >
              <PlusCircle size={15} />
              <span>{dict.navAddListing}</span>
            </Link>
          </nav>

          <div className={styles.controls}>
            <select
              aria-label={dict.langLabel}
              className={styles.miniSelect}
              value={locale}
              onChange={(e) => setPreference({ lang: e.target.value as Locale })}
            >
              <option value="th">TH</option>
              <option value="en">EN</option>
              <option value="zh">ZH</option>
            </select>

            <div className={styles.currencyGroup}>
              <select
                aria-label={dict.currencyLabel}
                className={styles.miniSelect}
                value={currency}
                onChange={(e) => setPreference({ currency: e.target.value as CurrencyCode })}
              >
                <option value="THB">฿ THB</option>
                <option value="USD">$ USD</option>
                <option value="CNY">¥ CNY</option>
              </select>
              {currency !== 'THB' ? (
                <span className={styles.fxChip} title={fxTooltip} data-testid="header-fx-pill">
                  <span className={`${styles.fxDot} ${exchangeRates.is_live ? styles.fxDotLive : ''}`} />
                  <span className={styles.fxText}>{formatRatePill(currency, exchangeRates)}</span>
                </span>
              ) : null}
              <button
                type="button"
                className={`${styles.iconBtn} ${styles.fxRefreshBtn}`}
                aria-label={dict.fxRefresh}
                title={fxTooltip}
                disabled={ratesLoading}
                onClick={() => void refreshExchangeRates(true)}
              >
                <RefreshCw size={14} className={ratesLoading ? styles.spin : ''} />
              </button>
            </div>

            <button
              type="button"
              className={styles.iconBtn}
              aria-label={dict.themeToggle}
              onClick={() => setPreference({ theme: theme === 'dark' ? 'light' : 'dark' })}
            >
              {theme === 'dark' ? <Sun size={17} /> : <Moon size={17} />}
            </button>

            {user ? (
              <div className={styles.authDesktop}>
                <Link href="/favorites" className={styles.iconBtn} aria-label={dict.navFavorites}>
                  <Heart size={17} />
                </Link>
                <Link href="/my-properties" className="btn btn-secondary btn-sm">
                  {dict.navMyProperties}
                </Link>
                <Link href="/profile" className="btn btn-primary btn-sm">
                  <User size={15} />
                  <span>{user.display_name}</span>
                </Link>
                <button
                  type="button"
                  className={styles.iconBtn}
                  onClick={handleSignOut}
                  aria-label={dict.navSignOut}
                  title={dict.navSignOut}
                >
                  <LogOut size={16} />
                </button>
              </div>
            ) : (
              <div className={styles.authDesktop}>
                <Link href="/auth/signin" className="btn btn-secondary btn-sm">
                  {dict.navSignIn}
                </Link>
                <Link href="/auth/signup" className="btn btn-primary btn-sm">
                  {dict.navSignUp}
                </Link>
              </div>
            )}

            <button
              type="button"
              className={styles.mobileMenuBtn}
              aria-label="Toggle menu"
              onClick={() => setMobileOpen((v) => !v)}
            >
              {mobileOpen ? <X size={20} /> : <Menu size={20} />}
            </button>
          </div>
        </div>

        {mobileOpen ? (
          <div className={styles.mobileDrawer}>
            <div className={styles.mobileFxRow}>
              <span className={styles.fxText}>{formatRatePill(currency, exchangeRates)}</span>
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                disabled={ratesLoading}
                onClick={() => void refreshExchangeRates(true)}
              >
                <RefreshCw size={13} className={ratesLoading ? styles.spin : ''} />
                <span>{dict.fxRefresh}</span>
              </button>
            </div>
            <Link href="/" onClick={() => setMobileOpen(false)}>{dict.navHome}</Link>
            <Link href="/properties" onClick={() => setMobileOpen(false)}>{dict.navProperties}</Link>
            <Link href="/listings/new" onClick={() => setMobileOpen(false)}>{dict.navAddListing}</Link>
            {user ? (
              <>
                <Link href="/favorites" onClick={() => setMobileOpen(false)}>{dict.navFavorites}</Link>
                <Link href="/my-properties" onClick={() => setMobileOpen(false)}>{dict.navMyProperties}</Link>
                <Link href="/profile" onClick={() => setMobileOpen(false)}>{dict.navProfile}</Link>
                <button type="button" className="btn btn-secondary btn-sm" onClick={handleSignOut}>
                  {dict.navSignOut}
                </button>
              </>
            ) : (
              <>
                <Link href="/auth/signin" onClick={() => setMobileOpen(false)}>{dict.navSignIn}</Link>
                <Link href="/auth/signup" onClick={() => setMobileOpen(false)}>{dict.navSignUp}</Link>
              </>
            )}
          </div>
        ) : null}
      </header>

      <main className="main-shell">{children}</main>

      <footer className={styles.footer}>
        <div className={`container ${styles.footerGrid}`}>
          <div>
            <div className={styles.footerBrand}>
              <Building2 size={20} />
              <span>BF-property</span>
            </div>
            <p className={styles.footerText}>{dict.footerAboutText}</p>
          </div>

          <div>
            <h4 className={styles.footerHeading}>{dict.footerQuickLinks}</h4>
            <ul className={styles.footerLinks}>
              <li><Link href="/properties?property_type=1">{dict.typeSingleHouse}</Link></li>
              <li><Link href="/properties?property_type=2">{dict.typeTownhouse}</Link></li>
              <li><Link href="/properties?property_type=3">{dict.typeCondo}</Link></li>
              <li><Link href="/terms">{dict.footerTerms}</Link></li>
            </ul>
          </div>

          <div>
            <h4 className={styles.footerHeading}>{dict.footerContact}</h4>
            <p className={styles.footerText}>{dict.footerAddress}</p>
            <p className={styles.footerText}>support@bf-property.local</p>
          </div>

          <div>
            <h4 className={styles.footerHeading}>{dict.newsletterTitle}</h4>
            <p className={styles.footerText}>{dict.newsletterDesc}</p>
            <form className={styles.newsletterForm} onSubmit={handleNewsletter}>
              <input
                type="email"
                required
                className={styles.newsletterInput}
                placeholder={dict.newsletterPlaceholder}
                value={newsletterEmail}
                onChange={(e) => setNewsletterEmail(e.target.value)}
              />
              <button type="submit" className="btn btn-accent btn-sm" disabled={newsletterState === 'loading'}>
                {dict.newsletterSubmit}
              </button>
            </form>
          </div>
        </div>
        <div className={`container ${styles.footerBottom}`}>
          <span>{dict.footerCopyright}</span>
        </div>
      </footer>

      <button
        type="button"
        className={styles.scrollTop}
        aria-label="Scroll to top"
        onClick={() => window.scrollTo({ top: 0, behavior: 'smooth' })}
      >
        <ArrowUp size={18} />
      </button>

      {showCookie ? (
        <div className={styles.cookieBanner} role="dialog" aria-label="Cookie consent">
          <p>{dict.cookieMessage}</p>
          <div className={styles.cookieActions}>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => handleCookie(false)}>
              {dict.cookieDecline}
            </button>
            <button type="button" className="btn btn-primary btn-sm" onClick={() => handleCookie(true)}>
              {dict.cookieAccept}
            </button>
          </div>
        </div>
      ) : null}

      <div className={styles.toastStack} aria-live="polite">
        {toasts.map((t) => (
          <div key={t.id} className={`${styles.toast} ${styles[`toast_${t.kind}`]}`}>
            {t.message}
          </div>
        ))}
      </div>
    </AppContext.Provider>
  );
}
