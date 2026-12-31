import type {
  AlertDispatchResult,
  AlertRule,
  ApiResponse,
  ConnectorJob,
  ContentScript,
  KanbanItem,
  PolicyCheckResult,
  ProductDetail,
  ProductFilter,
  ProductPage,
} from '@/types/models'

const API_BASE = import.meta.env.VITE_API_BASE || ''

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const token = localStorage.getItem('tikpulse_token')
  const headers = new Headers(init.headers)
  if (token) {
    headers.set('Authorization', `Bearer ${token}`)
  }

  const res = await fetch(`${API_BASE}${path}`, { ...init, headers })
  const payload = (await res.json()) as ApiResponse<T>
  if (!res.ok || !payload.success || payload.data === null) {
    throw new Error(payload.message || `Request failed (${res.status})`)
  }
  return payload.data
}

export function listProducts(filter: ProductFilter): Promise<ProductPage> {
  const params = new URLSearchParams()
  Object.entries(filter).forEach(([k, v]) => {
    if (v !== undefined && v !== null && v !== '') {
      params.set(k, String(v))
    }
  })
  return request<ProductPage>(`/api/v1/products?${params.toString()}`)
}

export function getProductDetail(id: string): Promise<ProductDetail> {
  return request<ProductDetail>(`/api/v1/products/${id}`)
}

export function listCategories(): Promise<string[]> {
  return request<string[]>('/api/v1/categories')
}

export function recomputeScores(scoreDate?: string): Promise<{ score_date: string; products_scored: number }> {
  return request('/api/v1/scores/recompute', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ score_date: scoreDate ?? null }),
  })
}

export function importCsv(file: File, source = 'csv_import'): Promise<ConnectorJob> {
  const form = new FormData()
  form.append('file', file)
  form.append('source', source)
  return request<ConnectorJob>('/api/v1/ingestion/import-csv', {
    method: 'POST',
    body: form,
  })
}

export function syncSource(source: 'tiktok_affiliate_api' | 'kalodata_api'): Promise<ConnectorJob> {
  return request<ConnectorJob>(`/api/v1/ingestion/sync/${source}`, { method: 'POST' })
}

export function listJobs(): Promise<ConnectorJob[]> {
  return request<ConnectorJob[]>('/api/v1/ingestion/jobs')
}

// Alerts
export function listAlertRules(): Promise<AlertRule[]> {
  return request<AlertRule[]>('/api/v1/alert-rules')
}

export function createAlertRule(body: {
  name: string
  filter: ProductFilter
  channel: string
  channel_target: string
  is_active?: boolean
}): Promise<AlertRule> {
  return request<AlertRule>('/api/v1/alert-rules', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
}

export function deleteAlertRule(id: string): Promise<boolean> {
  return request<boolean>(`/api/v1/alert-rules/${id}`, { method: 'DELETE' })
}

export function triggerAlertRule(id: string): Promise<AlertDispatchResult> {
  return request<AlertDispatchResult>(`/api/v1/alert-rules/${id}/trigger`, { method: 'POST' })
}

// Content Lab & Policy Guard
export function listScripts(productId?: string): Promise<ContentScript[]> {
  const q = productId ? `?product_id=${productId}` : ''
  return request<ContentScript[]>(`/api/v1/scripts${q}`)
}

export function generateScript(body: {
  product_id: string
  persona?: string
  dialect?: string
  extra_notes?: string
}): Promise<ContentScript> {
  return request<ContentScript>('/api/v1/scripts/generate', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
}

export function checkPolicy(text: string): Promise<PolicyCheckResult> {
  return request<PolicyCheckResult>('/api/v1/scripts/policy-check', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text }),
  })
}

// Kanban
export function listKanbanItems(): Promise<KanbanItem[]> {
  return request<KanbanItem[]>('/api/v1/kanban')
}

export function createKanbanItem(body: {
  product_id: string
  stage?: string
  assignee_name?: string
  notes?: string
}): Promise<KanbanItem> {
  return request<KanbanItem>('/api/v1/kanban', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
}

export function updateKanbanItem(
  id: string,
  body: {
    stage?: string
    assignee_name?: string
    notes?: string
    actual_gmv_vnd?: number
    actual_comm_vnd?: number
  },
): Promise<KanbanItem> {
  return request<KanbanItem>(`/api/v1/kanban/${id}`, {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
}

export function deleteKanbanItem(id: string): Promise<boolean> {
  return request<boolean>(`/api/v1/kanban/${id}`, { method: 'DELETE' })
}
