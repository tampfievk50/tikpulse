<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { importCsv, listJobs, recomputeScores, syncSource } from '@/api/client'
import type { ConnectorJob } from '@/types/models'

const file = ref<File | null>(null)
const source = ref('csv_import')
const jobs = ref<ConnectorJob[]>([])
const uploading = ref(false)
const syncing = ref<string | null>(null)
const recomputing = ref(false)
const message = ref<string | null>(null)
const error = ref<string | null>(null)

onMounted(loadJobs)

async function loadJobs() {
  try {
    jobs.value = await listJobs()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tải được lịch sử import'
  }
}

function onFileChange(event: Event) {
  const target = event.target as HTMLInputElement
  file.value = target.files?.[0] ?? null
}

async function submitUpload() {
  if (!file.value) return
  uploading.value = true
  error.value = null
  message.value = null
  try {
    const job = await importCsv(file.value, source.value)
    message.value = `Import hoàn tất (${job.status}): ${job.rows_ingested}/${job.rows_total} dòng thành công.`
    file.value = null
    await loadJobs()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Import CSV thất bại'
  } finally {
    uploading.value = false
  }
}

async function triggerSync(target: 'tiktok_affiliate_api' | 'kalodata_api') {
  syncing.value = target
  error.value = null
  message.value = null
  try {
    const job = await syncSource(target)
    message.value = `Sync ${target} hoàn tất: ${job.rows_ingested}/${job.rows_total} dòng.`
    await loadJobs()
  } catch (e) {
    error.value = e instanceof Error ? e.message : `Sync ${target} thất bại`
  } finally {
    syncing.value = null
  }
}

async function triggerRecompute() {
  recomputing.value = true
  error.value = null
  message.value = null
  try {
    const res = await recomputeScores()
    message.value = `Đã tính lại điểm cho ${res.products_scored} sản phẩm (ngày ${res.score_date}).`
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tính lại điểm'
  } finally {
    recomputing.value = false
  }
}

function downloadTemplate() {
  const csv = [
    'external_id,title,category_path,shop_id,shop_name,shop_rating,snapshot_date,price_vnd,commission_pct,total_sold,active_creators,video_count,live_count,ad_share_pct,stock',
    'TT-VN-9001,Bình giữ nhiệt inox 316 900ml,Gia dụng,SH-99,HomeStyle VN,4.8,2026-12-23,249000,18%,1500,15,40,6,0.20,500',
  ].join('\n')
  const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'tikpulse_template_vn.csv'
  a.click()
  URL.revokeObjectURL(url)
}

function statusTone(status: string): string {
  if (status === 'completed') return 'good'
  if (status === 'partial') return 'warn'
  if (status === 'failed') return 'danger'
  return 'neutral'
}
</script>

<template>
  <div class="stack">
    <div class="head">
      <div>
        <h1>Import &amp; Sync API Chính Thức</h1>
        <p class="muted">Hỗ trợ CSV tổng hợp, TikTok Shop Official Affiliate API (VN) và Kalodata REST API (không lưu PII).</p>
      </div>
      <div class="actions">
        <button class="btn" @click="downloadTemplate">Tải CSV mẫu</button>
        <button class="btn" :disabled="recomputing" @click="triggerRecompute">
          {{ recomputing ? 'Đang tính...' : 'Tính lại Score' }}
        </button>
      </div>
    </div>

    <div v-if="message" class="success-box">{{ message }}</div>
    <div v-if="error" class="error-box">{{ error }}</div>

    <div class="grid-2">
      <div class="card">
        <h3>Upload CSV</h3>
        <div class="upload-row">
          <select v-model="source" class="select">
            <option value="csv_import">CSV tổng hợp</option>
            <option value="kalodata_api">Export Kalodata</option>
            <option value="fastmoss_export">Export FastMoss</option>
            <option value="tiktok_affiliate_api">TikTok Affiliate Center</option>
          </select>
          <input type="file" accept=".csv,text/csv" class="input" @change="onFileChange" />
          <button class="btn btn-primary" :disabled="!file || uploading" @click="submitUpload">
            {{ uploading ? 'Đang upload...' : 'Upload & Chấm điểm' }}
          </button>
        </div>
      </div>

      <div class="card">
        <h3>Sync trực tiếp từ API chính thức</h3>
        <p class="muted" style="font-size: 12px; margin-bottom: 10px;">
          Điền credentials tương ứng trong file <code>.env</code> để kích hoạt sync tự động.
        </p>
        <div class="actions">
          <button class="btn btn-primary" :disabled="!!syncing" @click="triggerSync('tiktok_affiliate_api')">
            {{ syncing === 'tiktok_affiliate_api' ? 'Đang sync...' : 'Sync TikTok Shop VN API' }}
          </button>
          <button class="btn" :disabled="!!syncing" @click="triggerSync('kalodata_api')">
            {{ syncing === 'kalodata_api' ? 'Đang sync...' : 'Sync Kalodata REST API' }}
          </button>
        </div>
      </div>
    </div>

    <div class="card table-wrap">
      <h3>Lịch sử Ingestion Jobs</h3>
      <div v-if="!jobs.length" class="muted">Chưa có job nào được chạy.</div>
      <table v-else>
        <thead>
          <tr>
            <th>Thời gian</th>
            <th>Nguồn</th>
            <th>Trạng thái</th>
            <th>Thành công / Tổng</th>
            <th>Lỗi</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="j in jobs" :key="j.id">
            <td>{{ new Date(j.started_at).toLocaleString('vi-VN') }}</td>
            <td><span class="badge accent">{{ j.source }}</span></td>
            <td><span class="badge" :class="statusTone(j.status)">{{ j.status }}</span></td>
            <td>{{ j.rows_ingested }} / {{ j.rows_total }}</td>
            <td class="muted err-cell">{{ j.error_summary || '—' }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.stack { display: flex; flex-direction: column; gap: 18px; }
.head { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 16px; }
h1 { margin: 0 0 4px; font-size: 24px; }
h3 { margin: 0 0 12px; font-size: 15px; }
.head p { margin: 0; font-size: 13px; }
.actions { display: flex; flex-wrap: wrap; gap: 8px; }
.grid-2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 16px; }
.upload-row { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }
.err-cell { max-width: 420px; font-size: 12px; }
</style>
