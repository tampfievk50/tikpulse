<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { checkPolicy, generateScript, listProducts, listScripts } from '@/api/client'
import type { ContentScript, PolicyCheckResult, ProductSummary } from '@/types/models'

const route = useRoute()
const products = ref<ProductSummary[]>([])
const scripts = ref<ContentScript[]>([])
const productId = ref((route.query.product_id as string) || '')
const persona = ref('van_phong')
const dialect = ref('neutral')
const extraNotes = ref('')
const generating = ref(false)
const policyInput = ref('')
const policyResult = ref<PolicyCheckResult | null>(null)
const error = ref<string | null>(null)

onMounted(async () => {
  try {
    const page = await listProducts({ page_size: 50, sort_by: 'score' })
    products.value = page.items
    if (!productId.value && page.items.length) {
      productId.value = page.items[0].id
    }
    scripts.value = await listScripts()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tải được dữ liệu Content Lab'
  }
})

async function runGenerate() {
  if (!productId.value) return
  generating.value = true
  error.value = null
  try {
    const s = await generateScript({
      product_id: productId.value,
      persona: persona.value,
      dialect: dialect.value,
      extra_notes: extraNotes.value || undefined,
    })
    scripts.value.unshift(s)
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tạo được kịch bản'
  } finally {
    generating.value = false
  }
}

async function runPolicyCheck() {
  if (!policyInput.value.trim()) return
  policyResult.value = await checkPolicy(policyInput.value)
}

function productName(id: string): string {
  return products.value.find((p) => p.id === id)?.title || id
}
</script>

<template>
  <div class="stack">
    <div>
      <h1>AI Content Lab &amp; Policy Guard (VN)</h1>
      <p class="muted">Tạo kịch bản TikTok Shop Affiliate theo persona &amp; vùng miền Việt Nam, tự động quét từ khóa rủi ro khóa giỏ hàng.</p>
    </div>

    <div v-if="error" class="error-box">{{ error }}</div>

    <div class="grid-2">
      <div class="card form-col">
        <h3>✨ Sinh kịch bản mới</h3>
        <select v-model="productId" class="select">
          <option v-for="p in products" :key="p.id" :value="p.id">
            [{{ p.opportunity_score.toFixed(0) }}] {{ p.title }}
          </option>
        </select>
        <div class="row-2">
          <select v-model="persona" class="select">
            <option value="van_phong">Persona: Dân văn phòng</option>
            <option value="me_bim">Persona: Mẹ bỉm</option>
            <option value="sinh_vien">Persona: Sinh viên</option>
            <option value="chuyen_gia">Persona: Chuyên gia review</option>
          </select>
          <select v-model="dialect" class="select">
            <option value="neutral">Giọng: Trung tính</option>
            <option value="south">Giọng: Miền Nam</option>
            <option value="north">Giọng: Miền Bắc</option>
          </select>
        </div>
        <textarea v-model="extraNotes" class="input" rows="2" placeholder="Ghi chú góc quay/ưu đãi (tuỳ chọn)..." />
        <button class="btn btn-primary" :disabled="!productId || generating" @click="runGenerate">
          {{ generating ? 'Đang sinh kịch bản...' : 'Tạo kịch bản & Quét Policy' }}
        </button>
      </div>

      <div class="card form-col">
        <h3>🛡️ Kiểm tra Policy Guard nhanh</h3>
        <textarea
          v-model="policyInput"
          class="input"
          rows="4"
          placeholder="Dán lời thoại video để kiểm tra từ khóa cấm TikTok Shop VN (VD: trị dứt điểm, inbox zalo, 100%)..."
        />
        <button class="btn" @click="runPolicyCheck">Quét từ khóa rủi ro</button>
        <div v-if="policyResult" :class="policyResult.safe ? 'success-box' : 'error-box'">
          <strong>{{ policyResult.safe ? 'An toàn — không có vi phạm mức cao.' : 'Cảnh báo — có từ khóa rủi ro cao!' }}</strong>
          <ul v-if="policyResult.warnings.length" class="warn-list">
            <li v-for="w in policyResult.warnings" :key="w.keyword">
              <strong>"{{ w.keyword }}"</strong> ({{ w.severity }}): {{ w.suggestion }}
            </li>
          </ul>
        </div>
      </div>
    </div>

    <div class="scripts-list">
      <div v-for="s in scripts" :key="s.id" class="card script-card">
        <div class="script-head">
          <div>
            <strong>{{ productName(s.product_id) }}</strong>
            <div class="muted" style="font-size: 12px;">
              {{ s.persona }} · {{ s.dialect }} · Provider: {{ s.provider }}
            </div>
          </div>
          <span class="badge" :class="s.policy_warnings.length ? 'warn' : 'good'">
            {{ s.policy_warnings.length ? `${s.policy_warnings.length} cảnh báo` : 'Policy sạch' }}
          </span>
        </div>
        <div class="script-block">
          <div class="block-label">HOOK (0–3s)</div>
          <div>{{ s.hook_text }}</div>
        </div>
        <div class="script-block">
          <div class="block-label">BODY</div>
          <pre>{{ s.body_text }}</pre>
        </div>
        <div class="script-block">
          <div class="block-label">CTA</div>
          <div>{{ s.cta_text }}</div>
        </div>
        <div v-if="s.policy_warnings.length" class="error-box">
          <ul class="warn-list">
            <li v-for="w in s.policy_warnings" :key="w.keyword">
              <strong>"{{ w.keyword }}"</strong>: {{ w.reason }} → {{ w.suggestion }}
            </li>
          </ul>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.stack { display: flex; flex-direction: column; gap: 18px; }
h1 { margin: 0 0 4px; font-size: 24px; }
h3 { margin: 0; font-size: 15px; }
p { margin: 0; font-size: 13px; }
.grid-2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 16px; }
.form-col { display: flex; flex-direction: column; gap: 10px; }
.row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.scripts-list { display: flex; flex-direction: column; gap: 12px; }
.script-card { display: flex; flex-direction: column; gap: 10px; }
.script-head { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
.script-block { background: var(--bg); border: 1px solid var(--border); border-radius: 8px; padding: 10px 12px; font-size: 13px; }
.script-block pre { margin: 0; white-space: pre-wrap; font-family: inherit; }
.block-label { font-size: 10px; font-weight: 700; color: var(--accent); margin-bottom: 4px; letter-spacing: 0.05em; }
.warn-list { margin: 6px 0 0; padding-left: 18px; font-size: 12px; }
</style>
