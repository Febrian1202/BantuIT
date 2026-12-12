import { AnyColumn, asc, desc } from 'drizzle-orm';
import {
  PaginationMeta,
  PaginatedResponse,
} from '../interceptors/response-envelope.interceptor.js';
import { DomainValidationException } from '../exceptions/domain.exceptions.js';

export function buildPaginationMeta(
  total: number,
  page: number,
  perPage: number,
): PaginationMeta {
  const lastPage = Math.max(1, Math.ceil(total / perPage));
  const from = total === 0 ? null : (page - 1) * perPage + 1;
  const to = total === 0 ? null : Math.min(page * perPage, total);

  return {
    current_page: page,
    per_page: perPage,
    total,
    last_page: lastPage,
    from,
    to,
  };
}

export function resolveSortOrder(
  sortBy: string | undefined,
  sortDir: 'asc' | 'desc' | undefined,
  whitelist: Record<string, AnyColumn>,
  defaultKey = 'created_at',
) {
  const key = sortBy ?? defaultKey;
  const column = whitelist[key];
  if (!column) {
    throw new DomainValidationException({
      sort_by: ['Kolom pengurutan tidak valid.'],
    });
  }

  return sortDir === 'asc' ? asc(column) : desc(column);
}

export { PaginatedResponse };
