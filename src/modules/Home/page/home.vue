<script lang="ts">
import { defineComponent } from 'vue'
import type { UploadFileInfo } from 'naive-ui'
// import { open } from "@tauri-apps/plugin-dialog";
// import { invoke } from "@tauri-apps/api/core";

export default defineComponent({
  name: 'ReportPage'
})
</script>

<script lang="ts" setup>

const handleGetExcelData = async () => {
  console.log('open')
  // const file = await open({
  //   multiple: false,
  //   filters: [{ name: "Excel", extensions: ["xlsx", "xls"] }],
  // });

  // if (!file) return;

  // const res = await invoke("read_excel", {
  //   filePath: file,
  // });

  // console.log(res);
};
</script>

<template>
  <div
    class="h-screen w-screen"
    style="width: 100%;"
  >
    <n-flex>
      <n-button type="primary" @click="handleGetExcelData">
        获取数据测试
      </n-button>
    </n-flex>
  </div>
</template>
