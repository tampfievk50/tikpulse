<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import { useProductStore } from '@/stores/products'
import { flagMeta, formatNumber, formatPct, formatVnd } from '@/format'

const store = useProductStore()

onMounted(async () => {
  await Promise.all([store.fetchCategories(), store.fetchProducts()])
})

const avgScore = computed(() => {
  if (!store.items.length) return '0.0'
  const sum = store.items.reduce((acc, i) => acc + i.opportunity_score, 0)
  return (sum / store.items.length).toFixed(1)
})

const highOpportunityCount = computed(() => store.items.filter((i) => i.opportunity_score >= 70).length)
const lowCompCount = computed(() => store.items.filter((i) => i.flags.includes('low_competition')).length)

function applyFilters() {
  store.filter.page = 1
  store.fetchProducts()
}

function resetFilters() {
  store.filter = {
    q: '',
    category: '',
    min_price_vnd: undefined,
    max_price_vnd: undefined,
    min_commission_pct: undefined,
    min_score: undefined,
    max_creators: undefined,
    sort_by: 'score',
    page: 1,
    page_size: 20,
  }
  store.fetchProducts()
}

function scoreClass(score: number): string {
  if (score >= 75) return 'good'
  if (score >= 55) return 'accent'
  if (score >= 35) return 'warn'
  return 'danger'
}
</script>

<template>
  <div class="stack">
    <div class="head">
      <div>
        <h1>Radar Sản Phẩm Win — Việt Nam</h1>
        <p class="muted">
          Chấm điểm cơ hội 0–100 dựa trên tốc độ bán 7 ngày, hoa hồng VND/đơn, độ bão hòa creator, mức giá impulse &amp; uy tín shop.
        </p>
      </div>
      <RouterLink to="/ingestion" class="btn btn-primary">+ Import CSV</RouterLink>
    </div>

    <div class="kpis">
      <div class="card kpi">
        <div class="muted kpi-label">Tổng sản phẩm</div>
        <div class="kpi-value">{{ formatNumber(store.total) }}</div>
      </div>
      <div class="card kpi">
        <div class="muted kpi-label">Điểm cơ hội TB (trang này)</div>
        <div class="kpi-value">{{ avgScore }}</div>
      </div>
      <div class="card kpi">
        <div class="muted kpi-label">Cơ hội cao (≥ 70)</div>
        <div class="kpi-value good-text">{{ highOpportunityCount }}</div>
      </div>
      <div class="card kpi">
        <div class="muted kpi-label">Ít cạnh tranh</div>
        <div class="kpi-value accent-text">{{ lowCompCount }}</div>
      </div>
    </div>

    <div class="card filters">
      <input
        v-model="store.filter.q"
        class="input search"
        placeholder="Tìm tên sản phẩm, mã SKU, shop..."
        @keyup.enter="applyFilters"
      />
      <select v-model="store.filter.category" class="select" @change="applyFilters">
        <option value="">Tất cả ngành hàng</option>
        <option v-for="c in store.categories" :key="c" :value="c">{{ c }}</option>
      </select>
      <input
        v-model.number="store.filter.min_score"
        class="input narrow"
        type="number"
        placeholder="Score min"
        min="0"
        max="100"
      />
      <input
        v-model.number="store.filter.max_creators"
        class="input narrow"
        type="number"
        placeholder="Creator max"
        min="0"
      />
      <select v-model="store.filter.sort_by" class="select" @change="applyFilters">
        <option value="score">Sắp xếp: Opportunity Score</option>
        <option value="acceleration">Sắp xếp: Gia tốc (3d vs 7d)</option>
        <option value="sold_7d">Sắp xếp: Bán 7 ngày</option>
        <option value="net_comm">Sắp xếp: Hoa hồng VND/đơn</option>
        <option value="commission">Sắp xếp: % Hoa hồng</option>
        <option value="gmv">Sắp xếp: GMV ước tính</option>
        <option value="price_asc">Giá tăng dần</option>
        <option value="price_desc">Giá giảm dần</option>
      </select>
      <button class="btn btn-primary" @click="applyFilters">Lọc</button>
      <button class="btn" @click="resetFilters">Reset</button>
    </div>

    <div v-if="store.error" class="error-box">{{ store.error }}</div>

    <div class="card table-wrap">
      <div v-if="store.loading" class="empty">Đang tải dữ liệu...</div>
      <div v-else-if="!store.items.length" class="empty">
        <p>Chưa có sản phẩm nào trong hệ thống.</p>
        <RouterLink to="/ingestion" class="btn btn-primary">Upload sample_vn_products.csv để bắt đầu</RouterLink>
      </div>
      <table v-else>
        <thead>
          <tr>
            <th>Sản phẩm</th>
            <th>Score</th>
            <th>Giá bán</th>
            <th>Hoa hồng</th>
            <th>Bán 7 ngày</th>
            <th>Gia tốc</th>
            <th>Creators</th>
            <th>Tồn kho</th>
            <th>Tín hiệu</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="item in store.items" :key="item.id">
            <td>
              <RouterLink :to="`/products/${item.id}`" class="prod-title">
                {{ item.title }}
              </RouterLink>
              <div class="muted sub">
                {{ item.category_path || 'Khác' }} · {{ item.shop_name || '—' }}
                <span v-if="item.shop_rating">({{ item.shop_rating.toFixed(1) }}★)</span>
              </div>
            </td>
            <td>
              <span class="badge score-badge" :class="scoreClass(item.opportunity_score)">
                {{ item.opportunity_score.toFixed(1) }}
              </span>
            </td>
            <td>{{ formatVnd(item.price_vnd) }}</td>
            <td>
              <div><strong>{{ formatPct(item.commission_pct) }}</strong></div>
              <div class="muted sub">{{ formatVnd(item.net_comm_vnd) }}/đơn</div>
            </td>
            <td>
              <div><strong>{{ formatNumber(item.sold_7d) }}</strong></div>
              <div class="muted sub">Tổng: {{ formatNumber(item.total_sold) }}</div>
            </td>
            <td>
              <span class="badge" :class="item.acceleration >= 1.35 ? 'accent' : item.acceleration >= 1.0 ? 'good' : 'neutral'">
                {{ item.acceleration.toFixed(2) }}×
              </span>
            </td>
            <td>{{ formatNumber(item.active_creators) }}</td>
            <td>{{ formatNumber(item.stock) }}</td>
            <td>
              <div class="flags">
                <span
                  v-for="f in item.flags"
                  :key="f"
                  class="badge"
                  :class="flagMeta(f).tone"
                >
                  {{ flagMeta(f).label }}
                </span>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.stack {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
}

h1 {
  margin: 0 0 4px;
  font-size: 24px;
}

.head p {
  margin: 0;
  font-size: 13px;
}

.kpis {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 14px;
}

.kpi-label {
  font-size: 12px;
}

.kpi-value {
  font-size: 28px;
  font-weight: 700;
  margin-top: 6px;
}

.good-text {
  color: #4ade80;
}

.accent-text {
  color: #38bdf8;
}

.filters {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  align-items: center;
}

.search {
  flex: 1 1 240px;
}

.narrow {
  width: 112px;
}

.prod-title {
  font-weight: 600;
  color: var(--text);
}

.prod-title:hover {
  color: var(--accent);
}

.sub {
  font-size: 11px;
  margin-top: 2px;
}

.score-badge {
  font-size: 13px;
  padding: 4px 10px;
}

.flags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.empty {
  text-align: center;
  padding: 40px 20px;
  color: var(--muted);
}
</style>
