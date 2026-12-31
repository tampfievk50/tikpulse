export function formatVnd(value: number | null | undefined): string {
  if (value === null || value === undefined) return '—'
  return new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND', maximumFractionDigits: 0 }).format(value)
}

export function formatPct(value: number | null | undefined): string {
  if (value === null || value === undefined) return '—'
  return `${(value * 100).toFixed(1)}%`
}

export function formatNumber(value: number | null | undefined): string {
  if (value === null || value === undefined) return '—'
  return new Intl.NumberFormat('vi-VN').format(value)
}

const FLAG_META: Record<string, { label: string; tone: string }> = {
  early_breakout: { label: 'Bùng sớm', tone: 'accent' },
  rising_fast: { label: 'Tăng tốc mạnh', tone: 'good' },
  low_competition: { label: 'Ít cạnh tranh', tone: 'accent' },
  high_commission: { label: 'Hoa hồng cao', tone: 'good' },
  mega_sale_filtered: { label: 'Đã lọc ngày đôi', tone: 'neutral' },
  ad_heavy: { label: 'Phụ thuộc Ads', tone: 'warn' },
  low_stock: { label: 'Sắp hết hàng', tone: 'danger' },
  quality_risk: { label: 'Shop điểm thấp', tone: 'danger' },
}

export function flagMeta(flag: string): { label: string; tone: string } {
  return FLAG_META[flag] || { label: flag, tone: 'neutral' }
}
