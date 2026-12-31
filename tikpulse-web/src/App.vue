<script setup lang="ts">
import { RouterLink, RouterView } from 'vue-router'
</script>

<template>
  <div>
    <header class="topbar">
      <div class="topbar-inner">
        <RouterLink to="/" class="brand">
          <span class="dot" />
          <span>TikPulse <strong>VN</strong></span>
        </RouterLink>
        <nav class="nav">
          <RouterLink to="/" exact-active-class="active">Radar</RouterLink>
          <RouterLink to="/content-lab" exact-active-class="active">Content Lab</RouterLink>
          <RouterLink to="/kanban" exact-active-class="active">Kanban ROI</RouterLink>
          <RouterLink to="/alerts" exact-active-class="active">Cảnh báo</RouterLink>
          <RouterLink to="/ingestion" exact-active-class="active">Dữ liệu &amp; API</RouterLink>
        </nav>
        <a href="http://localhost:3010/swagger-ui" target="_blank" class="btn">API Docs</a>
      </div>
    </header>
    <main class="container">
      <RouterView />
    </main>
  </div>
</template>

<style scoped>
.topbar {
  position: sticky;
  top: 0;
  z-index: 20;
  background: rgba(11, 16, 32, 0.9);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid var(--border);
}

.topbar-inner {
  max-width: 1360px;
  margin: 0 auto;
  padding: 12px 24px;
  display: flex;
  align-items: center;
  gap: 24px;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-size: 17px;
  font-weight: 700;
}

.dot {
  width: 12px;
  height: 12px;
  border-radius: 999px;
  background: linear-gradient(135deg, var(--accent-2), var(--accent));
}

.nav {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-right: auto;
}

.nav a {
  padding: 7px 12px;
  border-radius: 8px;
  color: var(--muted);
  font-size: 13px;
  font-weight: 600;
}

.nav a.active,
.nav a:hover {
  background: var(--surface-2);
  color: var(--text);
}
</style>
