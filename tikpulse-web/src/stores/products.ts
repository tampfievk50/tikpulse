import { defineStore } from 'pinia'
import { ref } from 'vue'
import { listCategories, listProducts } from '@/api/client'
import type { ProductFilter, ProductSummary } from '@/types/models'

export const useProductStore = defineStore('products', () => {
  const items = ref<ProductSummary[]>([])
  const total = ref(0)
  const categories = ref<string[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  const filter = ref<ProductFilter>({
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
  })

  async function fetchProducts() {
    loading.value = true
    error.value = null
    try {
      const page = await listProducts(filter.value)
      items.value = page.items
      total.value = page.total
    } catch (e) {
      error.value = e instanceof Error ? e.message : 'Không thể tải danh sách sản phẩm'
    } finally {
      loading.value = false
    }
  }

  async function fetchCategories() {
    try {
      categories.value = await listCategories()
    } catch {
      categories.value = []
    }
  }

  return { items, total, categories, loading, error, filter, fetchProducts, fetchCategories }
})
