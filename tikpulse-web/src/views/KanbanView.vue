<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { createKanbanItem, deleteKanbanItem, listKanbanItems, listProducts, updateKanbanItem } from '@/api/client'
import { formatVnd } from '@/format'
import type { KanbanItem, ProductSummary } from '@/types/models'

const STAGES = [
  { key: 'research', label: 'Nghiên cứu' },
  { key: 'sample_requested', label: 'Xin mẫu' },
  { key: 'scripting', label: 'Viết kịch bản' },
  { key: 'filmed', label: 'Đã quay' },
  { key: 'posted', label: 'Đã đăng' },
  { key: 'winner', label: 'Winner' },
  { key: 'dropped', label: 'Loại' },
]

const items = ref<KanbanItem[]>([])
const products = ref<ProductSummary[]>([])
const newProductId = ref('')
const newAssignee = ref('')
const error = ref<string | null>(null)

const totalGmv = computed(() => items.value.reduce((s, i) => s + i.actual_gmv_vnd, 0))
const totalComm = computed(() => items.value.reduce((s, i) => s + i.actual_comm_vnd, 0))

onMounted(load)

async function load() {
  try {
    const [kItems, page] = await Promise.all([
      listKanbanItems(),
      listProducts({ page_size: 50, sort_by: 'score' }),
    ])
    items.value = kItems
    products.value = page.items
    if (!newProductId.value && page.items.length) {
      newProductId.value = page.items[0].id
    }
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không tải được Kanban'
  }
}

async function addItem() {
  if (!newProductId.value) return
  try {
    await createKanbanItem({
      product_id: newProductId.value,
      stage: 'research',
      assignee_name: newAssignee.value || undefined,
    })
    newAssignee.value = ''
    await load()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thêm được sản phẩm'
  }
}

async function moveStage(item: KanbanItem, stage: string) {
  try {
    const updated = await updateKanbanItem(item.id, { stage })
    const idx = items.value.findIndex((x) => x.id === item.id)
    if (idx >= 0) items.value[idx] = updated
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không cập nhật được trạng thái'
  }
}

async function remove(id: string) {
  await deleteKanbanItem(id)
  items.value = items.value.filter((x) => x.id !== id)
}

function itemsIn(stage: string): KanbanItem[] {
  return items.value.filter((i) => i.stage === stage)
}
</script>

<template>
  <div class="stack">
    <div class="head">
      <div>
        <h1>Kanban Pipeline &amp; Đối Soát ROI</h1>
        <p class="muted">Theo dõi từ lúc chọn sản phẩm win → xin mẫu → kịch bản → đăng video → doanh số thực tế.</p>
      </div>
      <div class="roi-pills">
        <span class="badge accent">GMV thực: {{ formatVnd(totalGmv) }}</span>
        <span class="badge good">Hoa hồng thực: {{ formatVnd(totalComm) }}</span>
      </div>
    </div>

    <div v-if="error" class="error-box">{{ error }}</div>

    <div class="card add-row">
      <select v-model="newProductId" class="select" style="flex: 1;">
        <option v-for="p in products" :key="p.id" :value="p.id">
          [{{ p.opportunity_score.toFixed(0) }}] {{ p.title }}
        </option>
      </select>
      <input v-model="newAssignee" class="input" placeholder="Người phụ trách / KOC" />
      <button class="btn btn-primary" :disabled="!newProductId" @click="addItem">+ Thêm vào Pipeline</button>
    </div>

    <div class="board">
      <div v-for="col in STAGES" :key="col.key" class="column card">
        <div class="col-head">
          <strong>{{ col.label }}</strong>
          <span class="badge neutral">{{ itemsIn(col.key).length }}</span>
        </div>
        <div class="col-body">
          <div v-for="item in itemsIn(col.key)" :key="item.id" class="ticket">
            <RouterLink :to="`/products/${item.product_id}`" class="ticket-title">
              {{ item.product_title || item.product_id }}
            </RouterLink>
            <div v-if="item.assignee_name" class="muted ticket-meta">Phụ trách: {{ item.assignee_name }}</div>
            <div v-if="item.actual_comm_vnd > 0" class="badge good" style="margin-top: 4px;">
              HH: {{ formatVnd(item.actual_comm_vnd) }}
            </div>
            <div class="ticket-controls">
              <select
                class="select mini-select"
                :value="item.stage"
                @change="moveStage(item, ($event.target as HTMLSelectElement).value)"
              >
                <option v-for="st in STAGES" :key="st.key" :value="st.key">{{ st.label }}</option>
              </select>
              <button class="btn mini-btn" @click="remove(item.id)">×</button>
            </div>
          </div>
          <div v-if="!itemsIn(col.key).length" class="muted empty-col">Trống</div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.stack { display: flex; flex-direction: column; gap: 18px; }
.head { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 12px; }
h1 { margin: 0 0 4px; font-size: 24px; }
p { margin: 0; font-size: 13px; }
.roi-pills { display: flex; gap: 8px; }
.add-row { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }
.board { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 12px; }
.column { padding: 12px; }
.col-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; font-size: 13px; }
.col-body { display: flex; flex-direction: column; gap: 8px; }
.ticket { background: var(--bg); border: 1px solid var(--border); border-radius: 9px; padding: 10px; }
.ticket-title { font-size: 13px; font-weight: 600; display: block; }
.ticket-title:hover { color: var(--accent); }
.ticket-meta { font-size: 11px; margin-top: 4px; }
.ticket-controls { display: flex; gap: 6px; margin-top: 8px; }
.mini-select { flex: 1; padding: 4px 6px; font-size: 11px; }
.mini-btn { padding: 4px 8px; font-size: 12px; }
.empty-col { font-size: 12px; text-align: center; padding: 12px 0; }
</style>
