import { fetchBankRates, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import { LoanCalculator } from '@/components/LoanCalculator';

export const dynamic = 'force-dynamic';

export default async function FinancialToolsPage() {
  const [{ locale }, bankRates] = await Promise.all([
    getPreferences(),
    fetchBankRates(),
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.financialPageTitle}</h1>
        <p className="page-subtitle">{dict.financialPageSubtitle}</p>
      </div>
      <div style={{ maxWidth: 920, margin: '0 auto' }}>
        <LoanCalculator defaultPrice={4_500_000} initialBankRates={bankRates} />
      </div>
    </div>
  );
}
