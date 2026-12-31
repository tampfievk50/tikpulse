export interface ApiResponse<T> {
  success: boolean
  code: number
  message: string
  data: T | null
}

export interface ProductSummary {
  id: string
  external_id: string
  title: string
  category_path: string | null
  image_url: string | null
  product_url: string | null
  platform: string
  region: string
  shop_name: string | null
  shop_rating: number | null
  snapshot_date: string | null
  price_vnd: number | null
  commission_pct: number | null
  net_comm_vnd: number
  total_sold: number | null
  sold_7d: number
  acceleration: number
  is_mega_sale_excluded: boolean
  gmv_vnd_est: number | null
  active_creators: number | null
  stock: number | null
  opportunity_score: number
  velocity_score: number
  margin_score: number
  saturation_score: number
  flags: string[]
}

export interface ProductPage {
  items: ProductSummary[]
  total: number
  page: number
  page_size: number
}

export interface Shop {
  id: string
  platform: string
  region: string
  external_id: string
  name: string
  rating: number | null
}

export interface Product {
  id: string
  shop_id: string | null
  platform: string
  region: string
  external_id: string
  title: string
  category_path: string | null
  image_url: string | null
  product_url: string | null
  status: string
}

export interface ProductSnapshot {
  product_id: string
  snapshot_date: string
  source: string
  price_vnd: number
  commission_pct: number | null
  total_sold: number | null
  gmv_vnd_est: number | null
  active_creators: number | null
  video_count: number | null
  live_count: number | null
  ad_share_pct: number | null
  stock: number | null
}

export interface ProductScore {
  product_id: string
  score_date: string
  sold_3d: number
  sold_7d: number
  sold_14d: number
  acceleration: number
  is_mega_sale_excluded: boolean
  velocity_score: number
  margin_score: number
  saturation_score: number
  price_fit_score: number
  quality_score: number
  opportunity_score: number
  net_comm_vnd: number
  flags: string[]
}

export interface ProductDetail {
  product: Product
  shop: Shop | null
  latest_score: ProductScore | null
  snapshots: ProductSnapshot[]
}

export interface ConnectorJob {
  id: string
  tenant_id: string
  source: string
  status: string
  rows_total: number
  rows_ingested: number
  rows_failed: number
  error_summary: string | null
  started_at: string
  finished_at: string | null
}

export interface ProductFilter {
  q?: string
  category?: string
  min_price_vnd?: number
  max_price_vnd?: number
  min_commission_pct?: number
  min_score?: number
  max_creators?: number
  sort_by?: string
  page?: number
  page_size?: number
}

export interface AlertRule {
  id: string
  tenant_id: string
  name: string
  filter: ProductFilter
  channel: 'telegram' | 'lark' | 'webhook'
  channel_target: string
  is_active: boolean
  last_triggered_at: string | null
  created_at: string
  updated_at: string
}

export interface AlertDispatchResult {
  rule_id: string
  rule_name: string
  matched_count: number
  sent: boolean
  message: string
}

export interface PolicyWarning {
  keyword: string
  severity: 'high' | 'medium'
  reason: string
  suggestion: string
}

export interface PolicyCheckResult {
  safe: boolean
  warnings: PolicyWarning[]
}

export interface ContentScript {
  id: string
  tenant_id: string
  product_id: string
  persona: string
  dialect: string
  hook_text: string
  body_text: string
  cta_text: string
  policy_warnings: PolicyWarning[]
  provider: string
  created_at: string
}

export interface KanbanItem {
  id: string
  tenant_id: string
  product_id: string
  product_title: string | null
  stage: string
  assignee_name: string | null
  notes: string | null
  actual_gmv_vnd: number
  actual_comm_vnd: number
  created_at: string
  updated_at: string
}
