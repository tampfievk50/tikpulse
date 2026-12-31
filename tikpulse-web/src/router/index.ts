import { createRouter, createWebHistory } from 'vue-router'
import RadarView from '@/views/RadarView.vue'
import ProductDetailView from '@/views/ProductDetailView.vue'
import IngestionView from '@/views/IngestionView.vue'
import AlertsView from '@/views/AlertsView.vue'
import ContentLabView from '@/views/ContentLabView.vue'
import KanbanView from '@/views/KanbanView.vue'

export default createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', name: 'radar', component: RadarView },
    { path: '/products/:id', name: 'product-detail', component: ProductDetailView, props: true },
    { path: '/content-lab', name: 'content-lab', component: ContentLabView },
    { path: '/kanban', name: 'kanban', component: KanbanView },
    { path: '/alerts', name: 'alerts', component: AlertsView },
    { path: '/ingestion', name: 'ingestion', component: IngestionView },
  ],
})
