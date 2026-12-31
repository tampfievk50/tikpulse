<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { createAlertRule, deleteAlertRule, listAlertRules, triggerAlertRule } from '@/api/client'
import type { AlertRule } from '@/types/models'

const rules = ref<AlertRule[]>([])
const name = ref('')
const channel = ref<'telegram' | 'lark' | 'webhook'>('telegram')
const channelTarget = ref('')
const minScore = ref<number | undefined>(75)
const maxCreators = ref<number | undefined>(25)
const category = ref('')
const message = ref<string | null>(null)
const error = ref<string | null>(null)
const preview = ref<string | null>(null)

onMounted(load)

async function load() {
  try {
    rules.value = await listAlertRules()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tải được quy tắc cảnh báo'
  }
}

async function submit() {
  error.value = null
  message.value = null
  try {
    await createAlertRule({
      name: name.value,
      channel: channel.value,
      channel_target: channelTarget.value,
      filter: {
        min_score: minScore.value,
        max_creators: maxCreators.value,
        category: category.value || undefined,
      },
    })
    name.value = ''
    channelTarget.value = ''
    message.value = 'Đã tạo rule cảnh báo thành công.'
    await load()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Tạo rule thất bại'
  }
}

async function runNow(id: string) {
  error.value = null
  message.value = null
  preview.value = null
  try {
    const res = await triggerAlertRule(id)
    message.value = res.sent
      ? `Đã chạy rule "${res.rule_name}" — khớp ${res.matched_count} sản phẩm.`
      : res.message
    preview.value = res.message
    await load()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Chạy rule thất bại'
  }
}

async function remove(id: string) {
  try {
    await deleteAlertRule(id)
    await load()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Xóa rule thất bại'
  }
}
</script>

<template>
  <div class="stack">
    <div>
      <h1>Cảnh báo Tự động (Telegram / Lark / Webhook)</h1>
      <p class="muted">Nếu chưa cấu hình TELEGRAM_BOT_TOKEN trong .env, hệ thống vẫn đánh giá &amp; ghi log dry-run an toàn.</p>
    </div>

    <div v-if="message" class="success-box">{{ message }}</div>
    <div v-if="error" class="error-box">{{ error }}</div>

    <div class="card form-grid">
      <input v-model="name" class="input" placeholder="Tên rule (VD: Gia dụng ít cạnh tranh)" />
      <select v-model="channel" class="select">
        <option value="telegram">Telegram Bot</option>
        <option value="lark">Lark Webhook</option>
        <option value="webhook">Generic Webhook</option>
      </select>
      <input v-model="channelTarget" class="input" placeholder="Chat ID (Telegram) hoặc Webhook URL (Lark)" />
      <input v-model.number="minScore" class="input" type="number" placeholder="Score tối thiểu" />
      <input v-model.number="maxCreators" class="input" type="number" placeholder="Creators tối đa" />
      <input v-model="category" class="input" placeholder="Ngành hàng (tuỳ chọn)" />
      <button class="btn btn-primary" :disabled="!name || !channelTarget" @click="submit">+ Tạo Rule</button>
    </div>

    <div v-if="preview" class="card preview-box">
      <div class="muted" style="font-size: 12px; margin-bottom: 6px;">Nội dung bản tin vừa đánh giá:</div>
      <pre>{{ preview }}</pre>
    </div>

    <div class="card table-wrap">
      <h3>Danh sách Rules ({{ rules.length }})</h3>
      <div v-if="!rules.length" class="muted">Chưa có rule nào.</div>
      <table v-else>
        <thead>
          <tr>
            <th>Tên rule</th>
            <th>Kênh</th>
            <th>Điều kiện</th>
            <th>Lần chạy cuối</th>
            <th>Hành động</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="r in rules" :key="r.id">
            <td><strong>{{ r.name }}</strong></td>
            <td><span class="badge accent">{{ r.channel }}</span></td>
            <td class="muted">
              Score ≥ {{ r.filter.min_score ?? 0 }}
              <span v-if="r.filter.max_creators !== undefined"> · Creators ≤ {{ r.filter.max_creators }}</span>
              <span v-if="r.filter.category"> · {{ r.filter.category }}</span>
            </td>
            <td class="muted">{{ r.last_triggered_at ? new Date(r.last_triggered_at).toLocaleString('vi-VN') : 'Chưa chạy' }}</td>
            <td class="row-actions">
              <button class="btn btn-primary" @click="runNow(r.id)">Chạy ngay</button>
              <button class="btn" @click="remove(r.id)">Xóa</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.stack { display: flex; flex-direction: column; gap: 18px; }
h1 { margin: 0 0 4px; font-size: 24px; }
h3 { margin: 0 0 12px; font-size: 15px; }
p { margin: 0; font-size: 13px; }
.form-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 10px; }
.row-actions { display: flex; gap: 6px; }
.preview-box pre { margin: 0; white-space: pre-wrap; font-family: ui-monospace, SFMono-Regular, monospace; font-size: 12px; color: #cbd5e1; }
</style>
