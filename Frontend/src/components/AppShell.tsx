'use client';

import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { usePathname, useRouter } from 'next/navigation';
import Link from 'next/link';
import {
  ArrowUp,
  Bell,
  Bookmark,
  Briefcase,
  Building2,
  Calculator,
  GitCompareArrows,
  Heart,
  Home,
  LogOut,
  Menu,
  MessageCircle,
  MessageSquare,
  Moon,
  PlusCircle,
  RefreshCw,
  Search,
  ShieldCheck,
  Sun,
  User,
  Users,
  X,
} from 'lucide-react';
import type {
  ChatRoomsListResponse,
  CurrencyCode,
  ExchangeRates,
  Locale,
  NotificationsResponse,
  Property,
  ThemeMode,
  UserProfile,
} from '@/lib/types';
import { getDictionary, type Dictionary } from '@/lib/i18n';
import { DEFAULT_EXCHANGE_RATES, formatPrice, formatRatePill } from '@/lib/currency';
import { apiProxy, authPost } from '@/lib/api-client';
import { resolveImageUrl } from '@/lib/property-helpers';
import styles from './AppShell.module.css';

export interface CompareItem {
  id: string;
  slug: string;
  name: string;
  image: string;
  price: number;
  listing_intent?: string;
}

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
  compareItems: CompareItem[];
  toggleCompare: (property: Property) => void;
  removeCompare: (id: string) => void;
  clearCompare: () => void;
  unreadNotifications: number;
  refreshNotificationsCount: () => Promise<void>;
  unreadChats: number;
  refreshChatsCount: () => Promise<void>;
}

const AppContext = createContext<AppContextValue | null>(null);

export function useApp() {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error('useApp must be used inside AppProvider');
  return ctx;
}

const COMPARE_KEY = 'bf_compare_items';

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
  const [compareItems, setCompareItems] = useState<CompareItem[]>([]);
  const [unreadNotifications, setUnreadNotifications] = useState(0);
  const [unreadChats, setUnreadChats] = useState(0);
  const [showScrollTop, setShowScrollTop] = useState(false);

  const dict = getDictionary(locale);

  useEffect(() => {
    const onScroll = () => setShowScrollTop(window.scrollY > 260);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    if (!cookieChecked) {
      setCookieChecked(true);
      try {
        if (!localStorage.getItem('bf_cookie_consent')) {
          setShowCookie(true);
        }
        const savedCompare = localStorage.getItem(COMPARE_KEY);
        if (savedCompare) {
          const parsed = JSON.parse(savedCompare) as CompareItem[];
          if (Array.isArray(parsed)) setCompareItems(parsed.slice(0, 3));
        }
      } catch {
        // ignore storage errors
      }
    }
  }, [cookieChecked]);

  const persistCompare = (next: CompareItem[]) => {
    setCompareItems(next);
    try {
      localStorage.setItem(COMPARE_KEY, JSON.stringify(next));
    } catch {
      // ignore
    }
  };

  const toast = useCallback((message: string, kind: 'success' | 'error' | 'info' = 'info') => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev, { id, message, kind }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 3400);
  }, []);

  const toggleCompare = useCallback(
    (property: Property) => {
      setCompareItems((prev) => {
        const exists = prev.some((i) => i.id === property.id);
        let next: CompareItem[];
        if (exists) {
          next = prev.filter((i) => i.id !== property.id);
        } else {
          if (prev.length >= 3) {
            toast(dict.compareMaxHint, 'info');
            return prev;
          }
          next = [
            ...prev,
            {
              id: property.id,
              slug: property.slug,
              name: property.name,
              image: resolveImageUrl(
                property.first_image || property.outside_images?.[0]?.thumbnail || property.outside_images?.[0]?.original
              ),
              price: property.price,
              listing_intent: property.listing_intent,
            },
          ];
        }
        try {
          localStorage.setItem(COMPARE_KEY, JSON.stringify(next));
        } catch {
          // ignore
        }
        return next;
      });
    },
    [dict.compareMaxHint, toast]
  );

  const removeCompare = useCallback((id: string) => {
    setCompareItems((prev) => {
      const next = prev.filter((i) => i.id !== id);
      try {
        localStorage.setItem(COMPARE_KEY, JSON.stringify(next));
      } catch {
        // ignore
      }
      return next;
    });
  }, []);

  const clearCompare = useCallback(() => {
    persistCompare([]);
  }, []);

  const refreshNotificationsCount = useCallback(async () => {
    if (!user) {
      setUnreadNotifications(0);
      return;
    }
    try {
      const res = await apiProxy<{ data: NotificationsResponse }>('notifications');
      if (res?.data) setUnreadNotifications(res.data.unread_count ?? 0);
    } catch {
      // silent
    }
  }, [user]);

  const refreshChatsCount = useCallback(async () => {
    if (!user) {
      setUnreadChats(0);
      return;
    }
    try {
      const res = await apiProxy<{ data: ChatRoomsListResponse }>('chat/rooms');
      if (res?.data) setUnreadChats(res.data.total_unread ?? 0);
    } catch {
      // silent
    }
  }, [user]);

  useEffect(() => {
    void refreshNotificationsCount();
    void refreshChatsCount();
  }, [refreshNotificationsCount, refreshChatsCount, pathname]);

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
    setUnreadNotifications(0);
    setUnreadChats(0);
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
        compareItems,
        toggleCompare,
        removeCompare,
        clearCompare,
        unreadNotifications,
        refreshNotificationsCount,
        unreadChats,
        refreshChatsCount,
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
              href="/agents"
              className={`${styles.navLink} ${isActive('/agents') ? styles.navActive : ''}`}
            >
              <Users size={15} />
              <span>{dict.navAgents}</span>
            </Link>
            <Link
              href="/listings/new"
              className={`${styles.navLink} ${isActive('/listings/new') ? styles.navActive : ''}`}
            >
              <PlusCircle size={15} />
              <span>{dict.navAddListing}</span>
            </Link>
            {user?.role === 'admin' ? (
              <Link
                href="/admin"
                className={`${styles.navLink} ${isActive('/admin') ? styles.navActive : ''}`}
              >
                <ShieldCheck size={15} />
                <span>Admin</span>
              </Link>
            ) : null}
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
                <Link href="/notifications" className={styles.iconBtn} aria-label={dict.notificationsTitle} title={dict.notificationsTitle} style={{ position: 'relative' }}>
                  <Bell size={17} />
                  {unreadNotifications > 0 ? (
                    <span
                      style={{
                        position: 'absolute',
                        top: 2,
                        right: 2,
                        minWidth: 16,
                        height: 16,
                        padding: '0 4px',
                        borderRadius: 999,
                        background: '#ef4444',
                        color: '#fff',
                        fontSize: '0.65rem',
                        fontWeight: 700,
                        display: 'inline-flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        lineHeight: 1,
                      }}
                    >
                      {unreadNotifications > 9 ? '9+' : unreadNotifications}
                    </span>
                  ) : null}
                </Link>
                <Link href="/saved-searches" className={styles.iconBtn} aria-label={dict.savedSearchesTitle} title={dict.savedSearchesTitle}>
                  <Bookmark size={16} />
                </Link>
                <Link href="/chat" className={styles.iconBtn} aria-label={dict.navChat} title={dict.navChat} style={{ position: 'relative' }}>
                  <MessageCircle size={17} />
                  {unreadChats > 0 ? (
                    <span
                      style={{
                        position: 'absolute',
                        top: 2,
                        right: 2,
                        minWidth: 16,
                        height: 16,
                        padding: '0 4px',
                        borderRadius: 999,
                        background: '#ef4444',
                        color: '#fff',
                        fontSize: '0.65rem',
                        fontWeight: 700,
                        display: 'inline-flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        lineHeight: 1,
                      }}
                    >
                      {unreadChats > 9 ? '9+' : unreadChats}
                    </span>
                  ) : null}
                </Link>
                <Link href="/inquiries" className={styles.iconBtn} aria-label={dict.inquiriesTitle} title={dict.inquiriesTitle}>
                  <MessageSquare size={16} />
                </Link>
                <Link href="/crm" className={styles.iconBtn} aria-label={dict.navCrm} title={dict.navCrm} data-testid="nav-crm-icon">
                  <Briefcase size={16} />
                </Link>
                <Link href="/favorites" className={styles.iconBtn} aria-label={dict.navFavorites} title={dict.navFavorites}>
                  <Heart size={17} />
                </Link>
                <Link href="/my-properties" className="btn btn-secondary btn-sm">
                  {dict.navMyProperties}
                </Link>
                <Link href="/profile" className={`btn btn-primary btn-sm ${styles.profileBtn}`}>
                  <User size={15} />
                  <span className={styles.profileName}>{user.display_name}</span>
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
              aria-expanded={mobileOpen}
              onClick={() => setMobileOpen((v) => !v)}
            >
              {mobileOpen ? <X size={20} /> : <Menu size={20} />}
              {!mobileOpen && unreadChats + unreadNotifications > 0 ? (
                <span className={styles.mobileMenuDot} aria-hidden="true" />
              ) : null}
            </button>
          </div>
        </div>

        {mobileOpen ? (
          <>
            <div
              className={styles.mobileBackdrop}
              onClick={() => setMobileOpen(false)}
              aria-hidden="true"
            />
            <div className={styles.mobileDrawer} role="dialog" aria-label="Mobile menu">
              {user ? (
                <div className={styles.mobileUserCard}>
                  <Link href="/profile" className={styles.mobileUserInfo} onClick={() => setMobileOpen(false)}>
                    <span className={styles.mobileAvatar}>
                      {(user.display_name || user.email || 'U').charAt(0).toUpperCase()}
                    </span>
                    <div className={styles.mobileUserMeta}>
                      <div className={styles.mobileUserName}>{user.display_name}</div>
                      <div className={styles.mobileUserEmail}>{user.email}</div>
                    </div>
                  </Link>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={handleSignOut}>
                    <LogOut size={14} />
                    <span>{dict.navSignOut}</span>
                  </button>
                </div>
              ) : (
                <div className={styles.mobileAuthRow}>
                  <Link href="/auth/signin" className="btn btn-secondary btn-sm" onClick={() => setMobileOpen(false)}>
                    {dict.navSignIn}
                  </Link>
                  <Link href="/auth/signup" className="btn btn-primary btn-sm" onClick={() => setMobileOpen(false)}>
                    {dict.navSignUp}
                  </Link>
                </div>
              )}

              <div className={styles.mobileFxRow}>
                <span className={styles.fxChip} style={{ display: 'inline-flex' }}>
                  <span className={`${styles.fxDot} ${exchangeRates.is_live ? styles.fxDotLive : ''}`} />
                  <span className={styles.fxText}>{formatRatePill(currency, exchangeRates)}</span>
                </span>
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

              <div className={styles.mobileDrawerSection}>
                <div className={styles.mobileSectionLabel}>{dict.drawerExplore}</div>
                <div className={styles.mobileNavGrid}>
                  <Link
                    href="/"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${pathname === '/' ? styles.mobileTileActive : ''}`}
                  >
                    <Home size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navHome}</span>
                  </Link>
                  <Link
                    href="/properties"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${isActive('/properties') ? styles.mobileTileActive : ''}`}
                  >
                    <Search size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navProperties}</span>
                  </Link>
                  <Link
                    href="/agents"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${isActive('/agents') ? styles.mobileTileActive : ''}`}
                  >
                    <Users size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navAgents}</span>
                  </Link>
                  <Link
                    href="/tools/financial"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${isActive('/tools/financial') ? styles.mobileTileActive : ''}`}
                  >
                    <Calculator size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navFinancialShort}</span>
                  </Link>
                  <Link
                    href="/compare"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${isActive('/compare') ? styles.mobileTileActive : ''}`}
                  >
                    <GitCompareArrows size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navCompareShort}</span>
                    {compareItems.length > 0 ? (
                      <span className={styles.mobileTileBadge} style={{ background: 'var(--primary)' }}>
                        {compareItems.length}
                      </span>
                    ) : null}
                  </Link>
                  <Link
                    href="/listings/new"
                    onClick={() => setMobileOpen(false)}
                    className={`${styles.mobileTile} ${styles.mobileTileAccent}`}
                  >
                    <PlusCircle size={16} />
                    <span className={styles.mobileTileLabel}>{dict.navAddListing}</span>
                  </Link>
                </div>
              </div>

              {user ? (
                <div className={styles.mobileDrawerSection}>
                  <div className={styles.mobileSectionLabel}>{dict.drawerWorkspace}</div>
                  <div className={styles.mobileNavGrid}>
                    <Link
                      href="/chat"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/chat') ? styles.mobileTileActive : ''}`}
                    >
                      <MessageCircle size={16} />
                      <span className={styles.mobileTileLabel}>{dict.navChat}</span>
                      {unreadChats > 0 ? (
                        <span className={styles.mobileTileBadge}>{unreadChats > 9 ? '9+' : unreadChats}</span>
                      ) : null}
                    </Link>
                    <Link
                      href="/notifications"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/notifications') ? styles.mobileTileActive : ''}`}
                    >
                      <Bell size={16} />
                      <span className={styles.mobileTileLabel}>{dict.notificationsTitle}</span>
                      {unreadNotifications > 0 ? (
                        <span className={styles.mobileTileBadge}>
                          {unreadNotifications > 9 ? '9+' : unreadNotifications}
                        </span>
                      ) : null}
                    </Link>
                    <Link
                      href="/crm"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/crm') ? styles.mobileTileActive : ''}`}
                    >
                      <Briefcase size={16} />
                      <span className={styles.mobileTileLabel}>{dict.navCrm}</span>
                    </Link>
                    <Link
                      href="/my-properties"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/my-properties') ? styles.mobileTileActive : ''}`}
                    >
                      <Building2 size={16} />
                      <span className={styles.mobileTileLabel}>{dict.navMyProperties}</span>
                    </Link>
                    <Link
                      href="/favorites"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/favorites') ? styles.mobileTileActive : ''}`}
                    >
                      <Heart size={16} />
                      <span className={styles.mobileTileLabel}>{dict.navFavorites}</span>
                    </Link>
                    <Link
                      href="/inquiries"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/inquiries') ? styles.mobileTileActive : ''}`}
                    >
                      <MessageSquare size={16} />
                      <span className={styles.mobileTileLabel}>{dict.navInquiriesShort}</span>
                    </Link>
                    <Link
                      href="/saved-searches"
                      onClick={() => setMobileOpen(false)}
                      className={`${styles.mobileTile} ${isActive('/saved-searches') ? styles.mobileTileActive : ''}`}
                    >
                      <Bookmark size={16} />
                      <span className={styles.mobileTileLabel}>{dict.savedSearchesTitle}</span>
                    </Link>
                    {user.role === 'admin' ? (
                      <Link
                        href="/admin"
                        onClick={() => setMobileOpen(false)}
                        className={`${styles.mobileTile} ${isActive('/admin') ? styles.mobileTileActive : ''}`}
                      >
                        <ShieldCheck size={16} />
                        <span className={styles.mobileTileLabel}>{dict.adminPanel}</span>
                      </Link>
                    ) : null}
                  </div>
                </div>
              ) : null}
            </div>
          </>
        ) : null}
      </header>

      <main className="main-shell">{children}</main>

      {compareItems.length > 0 && pathname !== '/compare' ? (
        <div
          role="region"
          aria-label={dict.compareTitle}
          style={{
            position: 'fixed',
            bottom: '1rem',
            left: '50%',
            transform: 'translateX(-50%)',
            zIndex: 60,
            background: 'var(--surface)',
            border: '1px solid var(--primary)',
            borderRadius: '14px',
            boxShadow: '0 12px 32px rgba(15,23,42,0.2)',
            padding: '0.6rem 0.9rem',
            display: 'flex',
            alignItems: 'center',
            gap: '0.75rem',
            flexWrap: 'wrap',
            maxWidth: '94vw',
          }}
        >
          <GitCompareArrows size={18} color="var(--primary)" />
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.4rem' }}>
            {compareItems.map((item) => (
              <div
                key={item.id}
                style={{
                  position: 'relative',
                  display: 'flex',
                  alignItems: 'center',
                  gap: '0.35rem',
                  background: 'var(--surface-alt)',
                  padding: '0.2rem 0.45rem 0.2rem 0.2rem',
                  borderRadius: 8,
                  fontSize: '0.78rem',
                }}
              >
                <img src={item.image} alt="" style={{ width: 28, height: 24, borderRadius: 5, objectFit: 'cover' }} />
                <span style={{ maxWidth: 96, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {item.name}
                </span>
                <button
                  type="button"
                  aria-label="Remove"
                  onClick={() => removeCompare(item.id)}
                  style={{ border: 'none', background: 'transparent', cursor: 'pointer', color: 'var(--text-muted)', padding: 0, lineHeight: 1 }}
                >
                  ×
                </button>
              </div>
            ))}
          </div>
          <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>({compareItems.length}/3)</span>
          <Link href="/compare" className="btn btn-primary btn-sm">
            {dict.compareNow}
          </Link>
          <button type="button" className="btn btn-ghost btn-sm" onClick={clearCompare}>
            {dict.compareClear}
          </button>
        </div>
      ) : null}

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
              <li><Link href="/properties?listing_intent=rent">{dict.intentRent}</Link></li>
              <li><Link href="/tools/financial">{dict.navFinancialTools}</Link></li>
              <li><Link href="/agents">{dict.navAgents}</Link></li>
              {user ? <li><Link href="/crm">{dict.navCrm}</Link></li> : null}
              <li><Link href="/compare">{dict.compareTitle}</Link></li>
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

      {showScrollTop && !mobileOpen ? (
        <button
          type="button"
          className={styles.scrollTop}
          aria-label="Scroll to top"
          onClick={() => window.scrollTo({ top: 0, behavior: 'smooth' })}
        >
          <ArrowUp size={18} />
        </button>
      ) : null}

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

      {!mobileOpen ? (
        <nav className={styles.mobileBottomNav} aria-label="Mobile bottom navigation" data-testid="mobile-bottom-nav">
          <Link
            href="/"
            className={`${styles.bottomTab} ${pathname === '/' ? styles.bottomTabActive : ''}`}
          >
            <Home size={20} />
            <span className={styles.bottomTabLabel}>{dict.navHome}</span>
          </Link>
          <Link
            href="/properties"
            className={`${styles.bottomTab} ${isActive('/properties') ? styles.bottomTabActive : ''}`}
          >
            <Search size={20} />
            <span className={styles.bottomTabLabel}>{dict.navProperties}</span>
          </Link>
          <Link
            href="/listings/new"
            className={styles.bottomTabCenter}
            aria-label={dict.navAddListing}
          >
            <span className={styles.bottomTabCenterIcon}>
              <PlusCircle size={20} />
            </span>
            <span className={styles.bottomTabLabel}>{dict.navAddListing}</span>
          </Link>
          <Link
            href={user ? '/chat' : '/auth/signin'}
            className={`${styles.bottomTab} ${isActive('/chat') ? styles.bottomTabActive : ''}`}
          >
            <MessageCircle size={20} />
            {unreadChats > 0 ? (
              <span className={styles.bottomTabBadge}>{unreadChats > 9 ? '9+' : unreadChats}</span>
            ) : null}
            <span className={styles.bottomTabLabel}>{dict.navChat}</span>
          </Link>
          <Link
            href={user ? '/profile' : '/auth/signin'}
            className={`${styles.bottomTab} ${isActive('/profile') || isActive('/auth/signin') ? styles.bottomTabActive : ''}`}
          >
            <User size={20} />
            <span className={styles.bottomTabLabel}>{user ? dict.navProfile : dict.navSignIn}</span>
          </Link>
        </nav>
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
