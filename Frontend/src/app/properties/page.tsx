import { fetchProperties, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import type { SearchFiltersState } from '@/lib/types';
import { SearchFilters } from '@/components/SearchFilters';
import { PropertyCard } from '@/components/PropertyCard';
import { Pagination } from '@/components/Pagination';

export const dynamic = 'force-dynamic';

export default async function PropertiesPage({
  searchParams,
}: {
  searchParams: Promise<SearchFiltersState>;
}) {
  const filters = await searchParams;
  const [{ locale }, results] = await Promise.all([
    getPreferences(),
    fetchProperties(filters),
  ]);
  const dict = getDictionary(locale);

  return (
    <div className="container" style={{ paddingBottom: '2rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navProperties}</h1>
        <p className="page-subtitle">
          {dict.resultsFound} <strong>{results.meta.total}</strong> {dict.resultsUnit}
        </p>
      </div>

      <SearchFilters initialFilters={filters} />

      {results.data.length === 0 ? (
        <div className="empty-state">{dict.emptyProperties}</div>
      ) : (
        <div className="property-grid">
          {results.data.map((item) => (
            <PropertyCard key={item.id} property={item} />
          ))}
        </div>
      )}

      <Pagination
        meta={results.meta}
        basePath="/properties"
        filters={filters}
        prevLabel={dict.prevPage}
        nextLabel={dict.nextPage}
      />
    </div>
  );
}
