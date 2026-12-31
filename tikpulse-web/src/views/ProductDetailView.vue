<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import {
  CategoryScale,
  Chart as ChartJS,
  Legend,
  LinearScale,
  LineElement,
  PointElement,
  Tooltip,
} from 'chart.js'
import { Line } from 'vue-chartjs'
import { createKanbanItem, getProductDetail } from '@/api/client'
import { flagMeta, formatNumber, formatPct, formatVnd } from '@/format'
import type { ProductDetail } from '@/types/models'

ChartJS.register(CategoryScale, LinearScale, PointElement, LineElement, Tooltip, Legend)

const props = defineProps<{ id: string }>()
const detail = ref<ProductDetail | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
const actionMsg = ref<string | null>(null)

async function addToKanban() {
  if (!detail.value) return
  try {
    await createKanbanItem({ product_id: detail.value.product.id, stage: 'research' })
    actionMsg.value = 'Đã thêm sản phẩm vào Kanban Pipeline!'
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thêm được vào Kanban'
  }
}

onMounted(async () => {
  try {
    detail.value = await getProductDetail(props.id)
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tìm thấy sản phẩm'
  } finally {
    loading.value = false
  }
})

const chartData = computed(() => {
  const snaps = detail.value?.snapshots ?? []
  return {
    labels: snaps.map((s) => s.snapshot_date),
    datasets: [
      {
        label: 'Tổng đã bán',
        data: snaps.map((s) => s.total_sold ?? 0),
        borderColor: '#38bdf8',
        backgroundColor: 'rgba(56, 189, 248, 0.2)',
        tension: 0.3,
      },
      {
        label: 'Số creators',
        data: snaps.map((s) => s.active_creators ?? 0),
        borderColor: '#a855f7',
        backgroundColor: 'rgba(168, 85, 247, 0.2)',
        tension: 0.3,
        yAxisID: 'y1',
      },
    ],
  }
})

const chartOptions = {
  responsive: true,
  maintainAspectRatio: false,
  interaction: { mode: 'index' as const, intersect: false },
  scales: {
    x: { ticks: { color: '#98a6cc' }, grid: { color: '#263358' } },
    y: { type: 'linear' as const, position: 'left' as const, ticks: { color: '#38bdf8' }, grid: { color: '#263358' } },
    y1: { type: 'linear' as const, position: 'right' as const, ticks: { color: '#a855f7' }, grid: { drawOnChartArea: false } },
  },
  plugins: { legend: { labels: { color: '#eef2ff' } } },
}

const breakdown = computed(() => {
  const sc = detail.value?.latest_score
  if (!sc) return []
  return [
    { label: 'Tốc độ bán 7d', value: sc.velocity_score, max: 30 },
    { label: 'Hoa hồng VND/đơn', value: sc.margin_score, max: 30 },
    { label: 'Độ bão hòa Creator', value: sc.saturation_score, max: 15 },
    { label: 'Mức giá phù hợp VN', value: sc.price_fit_score, max: 15 },
    { label: 'Uy tín Shop', value: sc.quality_score, max: 10 },
  ]
})
</script>

<template>
  <div class="stack">
    <RouterLink to="/" class="back">← Quay lại Radar</RouterLink>

    <div v-if="actionMsg" class="success-box">{{ actionMsg }}</div>

    <div v-if="loading" class="card">Đang tải chi tiết sản phẩm...</div>
    <div v-else-if="error" class="error-box">{{ error }}</div>

    <template v-else-if="detail">
      <div class="card hero">
        <div>
          <div class="muted">{{ detail.product.category_path || 'Chưa phân loại' }} · {{ detail.product.external_id }}</div>
          <h1>{{ detail.product.title }}</h1>
          <div class="meta">
            <span>Shop: <strong>{{ detail.shop?.name || '—' }}</strong></span>
            <span v-if="detail.shop?.rating">Đánh giá: <strong>{{ detail.shop.rating.toFixed(1) }}★</strong></span>
            <span>Nền tảng: <strong>{{ detail.product.platform }} ({{ detail.product.region }})</strong></span>
          </div>
          <div v-if="detail.latest_score?.flags.length" class="flags">
            <span
              v-for="f in detail.latest_score.flags"
              :key="f"
              class="badge"
              :class="flagMeta(f).tone"
            >
              {{ flagMeta(f).label }}
            </span>
          </div>
          <div style="display: flex; gap: 8px; margin-top: 14px;">
            <button class="btn btn-primary" @click="addToKanban">+ Đưa vào Kanban</button>
            <RouterLink :to="`/content-lab?product_id=${detail.product.id}`" class="btn">✨ Viết kịch bản VN</RouterLink>
          </div>
        </div>
        <div v-if="detail.latest_score" class="score-box">
          <div class="muted">Opportunity Score</div>
          <div class="big-score">{{ detail.latest_score.opportunity_score.toFixed(1) }}</div>
          <div class="muted">Gia tốc 3d/7d: <strong>{{ detail.latest_score.acceleration.toFixed(2) }}×</strong></div>
          <div class="muted">Hoa hồng ước tính: {{ formatVnd(detail.latest_score.net_comm_vnd) }}/đơn</div>
        </div>
      </div>

      <div class="grid-2">
        <div class="card">
          <h3>Phân tích điểm thành phần</h3>
          <div v-for="b in breakdown" :key="b.label" class="bar-row">
            <div class="bar-top">
              <span>{{ b.label }}</span>
              <span><strong>{{ b.value.toFixed(1) }}</strong> / {{ b.max }}</span>
            </div>
            <div class="bar-bg">
              <div class="bar-fill" :style="{ width: `${Math.min(100, (b.value / b.max) * 100)}%` }" />
            </div>
          </div>
        </div>

        <div class="card chart-card">
          <h3>Diễn biến Bán hàng &amp; Creators</h3>
          <div class="chart-wrap">
            <Line :data="chartData" :options="chartOptions" />
          </div>
        </div>
      </div>

      <div class="card table-wrap">
        <h3>Lịch sử Snapshot</h3>
        <table>
          <thead>
            <tr>
              <th>Ngày</th>
              <th>Nguồn</th>
              <th>Giá bán</th>
              <th>Hoa hồng</th>
              <th>Đã bán</th>
              <th>GMV ước tính</th>
              <th>Creators</th>
              <th>Ads %</th>
              <th>Tồn kho</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="s in detail.snapshots" :key="`${s.snapshot_date}-${s.source}`">
              <td>{{ s.snapshot_date }}</td>
              <td><span class="badge neutral">{{ s.source }}</span></td>
              <td>{{ formatVnd(s.price_vnd) }}</td>
              <td>{{ formatPct(s.commission_pct) }}</td>
              <td>{{ formatNumber(s.total_sold) }}</td>
              <td>{{ formatVnd(s.gmv_vnd_est) }}</td>
              <td>{{ formatNumber(s.active_creators) }}</td>
              <td>{{ formatPct(s.ad_share_pct) }}</td>
              <td>{{ formatNumber(s.stock) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </div>
</template>

<style scoped>
.stack {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.back {
  color: var(--accent);
  font-size: 13px;
  font-weight: 600;
}

.hero {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 20px;
}

h1 {
  margin: 6px 0 8px;
  font-size: 22px;
}

h3 {
  margin: 0 0 14px;
  font-size: 15px;
}

.meta {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  font-size: 13px;
  color: var(--muted);
}

.flags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 12px;
}

.score-box {
  text-align: right;
  min-width: 190px;
}

.big-score {
  font-size: 46px;
  font-weight: 800;
  color: #4ade80;
  line-height: 1.1;
}

.grid-2 {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
  gap: 16px;
}

.bar-row {
  margin-bottom: 12px;
}

.bar-top {
  display: flex;
  justify-content: space-between;
  font-size: 13px;
  margin-bottom: 5px;
}

.bar-bg {
  height: 9px;
  border-radius: 999px;
  background: var(--bg);
  overflow: hidden;
}

.bar-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--accent-2), var(--accent));
}

.chart-wrap {
  height: 240px;
}
</style>
