<script lang="ts">
import { defineComponent } from 'vue'
import { useRouter } from 'vue-router';
// import { open } from "@tauri-apps/plugin-dialog";
// import { invoke } from "@tauri-apps/api/core";

export default defineComponent({
  name: 'ReportPage'
})
</script>

<script lang="ts" setup>
const router = useRouter()

const handleGetExcelData = async (path: string) => {
  console.log('open')

  router.push(path)
};
</script>

<template>
  <div
    class="h-screen w-screen"
    style="width: 100%;"
  >
    <n-flex>
      <n-button type="primary" @click="handleGetExcelData('')">
        获取数据测试
      </n-button>

      <n-button type="primary" @click="handleGetExcelData('/report-page')">
        数据库测试
      </n-button>
    </n-flex>
  </div>
</template>
