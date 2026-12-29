import Link from 'next/link';
import type { PaginationMeta, SearchFiltersState } from '@/lib/types';
import { buildSearchQuery } from '@/lib/property-helpers';

export function Pagination({
  meta,
  basePath,
  filters,
  prevLabel,
  nextLabel,
}: {
  meta: PaginationMeta;
  basePath: string;
  filters: SearchFiltersState;
  prevLabel: string;
  nextLabel: string;
}) {
  if (meta.total_pages <= 1) return null;

  const pageHref = (page: number) => {
    const qs = buildSearchQuery({ ...filters, page: String(page) });
    return `${basePath}${qs ? `?${qs}` : ''}`;
  };

  return (
    <nav
      aria-label="Pagination"
      style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        gap: '0.6rem',
        marginTop: '2rem',
      }}
    >
      {meta.page > 1 ? (
        <Link href={pageHref(meta.page - 1)} className="btn btn-secondary btn-sm">
          {prevLabel}
        </Link>
      ) : null}
      <span style={{ fontSize: '0.9rem', color: 'var(--text-muted)', padding: '0 0.5rem' }}>
        {meta.page} / {meta.total_pages}
      </span>
      {meta.page < meta.total_pages ? (
        <Link href={pageHref(meta.page + 1)} className="btn btn-secondary btn-sm">
          {nextLabel}
        </Link>
      ) : null}
    </nav>
  );
}
