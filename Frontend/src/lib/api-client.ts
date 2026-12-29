export class ClientApiError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

export async function apiProxy<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const cleanPath = path.replace(/^\/+/, '');
  const res = await fetch(`/api/proxy/${cleanPath}`, {
    ...options,
    headers: {
      ...(options.body instanceof FormData ? {} : { 'Content-Type': 'application/json' }),
      ...(options.headers ?? {}),
    },
  });

  if (res.status === 204) {
    return undefined as T;
  }

  const data = await res.json().catch(() => null);
  if (!res.ok) {
    throw new ClientApiError(
      res.status,
      data?.error?.code ?? 'REQUEST_FAILED',
      data?.error?.message ?? 'Request failed'
    );
  }
  return data as T;
}

export async function authPost<T>(endpoint: string, body?: unknown): Promise<T> {
  const res = await fetch(`/api/auth/${endpoint}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: body ? JSON.stringify(body) : undefined,
  });
  const data = await res.json().catch(() => null);
  if (!res.ok) {
    throw new ClientApiError(
      res.status,
      data?.error?.code ?? 'AUTH_ERROR',
      data?.error?.message ?? 'Authentication error'
    );
  }
  return data as T;
}
