import { fetchProperties, fetchTransitStations, getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';
import type { SearchFiltersState } from '@/lib/types';
import { SearchFilters } from '@/components/SearchFilters';
import { PropertiesExplorerClient } from '@/components/PropertiesExplorerClient';
import { Pagination } from '@/components/Pagination';

export const dynamic = 'force-dynamic';

export default async function PropertiesPage({
  searchParams,
}: {
  searchParams: Promise<SearchFiltersState>;
}) {
  const filters = await searchParams;
  const [{ locale }, results, transitStations] = await Promise.all([
    getPreferences(),
    fetchProperties(filters),
    fetchTransitStations(),
  ]);
  const dict = getDictionary(locale);
  const initialView =
    filters.view === 'map' || filters.view === 'split' ? filters.view : 'list';

  return (
    <div className="container" style={{ paddingBottom: '2rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.navProperties}</h1>
        <p className="page-subtitle">
          {dict.resultsFound} <strong>{results.meta.total}</strong> {dict.resultsUnit}
        </p>
      </div>

      <SearchFilters initialFilters={filters} transitStations={transitStations} />

      <PropertiesExplorerClient
        properties={results.data}
        filters={filters}
        initialView={initialView}
        transitStations={transitStations}
      />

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
