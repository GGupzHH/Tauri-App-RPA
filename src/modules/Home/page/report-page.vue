<template>
  <div class="h-screen w-screen p-4 bg-gray-50">
    <div class="max-w-6xl mx-auto">
      <!-- 标题 -->
      <div class="mb-6">
        <h1 class="text-2xl font-bold text-gray-800 mb-2">数据库表字段选择器</h1>
        <p class="text-gray-600">请选择数据库表和对应的字段（带字段类型展示）</p>
      </div>

      <!-- 数据库连接状态 -->
      <div class="mb-6 p-4 bg-white rounded-lg shadow">
        <div class="flex items-center justify-between">
          <div>
            <span class="font-medium">数据库状态:</span>
            <span :class="isConnecting ? 'text-yellow-500' : 'text-green-500'">
              {{ isConnecting ? '连接中...' : '已连接' }}
            </span>
          </div>
          <n-space>
            <n-button @click="connectDatabase" :loading="isConnecting" type="primary" size="small">重新连接</n-button>
            <n-button @click="loadAllTables" :loading="isLoading" size="small">刷新表列表</n-button>
          </n-space>
        </div>
      </div>

      <!-- 动态表单组 -->
      <div class="bg-white rounded-lg shadow p-6">
        <div
          v-for="group in formGroups"
          :key="group.id"
          class="mb-6 p-4 border rounded-lg"
        >
          <div class="flex justify-between items-center mb-4">
            <h3 class="text-lg font-medium text-gray-700">表单组 {{ group.id }}</h3>
            <n-button
              v-if="formGroups.length > 1"
              @click="removeFormGroup(group.id)"
              type="error"
              text
              size="small"
            >
              <template #icon>
                <n-icon>
                  <RemoveCircleOutline />
                </n-icon>
              </template>
              删除
            </n-button>
          </div>

          <n-form label-placement="left" label-width="auto">
            <n-space vertical size="large">

              <!-- 选择表 -->
              <n-form-item label="选择表" required>
                <n-select
                  v-model:value="group.selectedTable"
                  :options="
                    group.tableOptions.map(t => ({
                      label: t.name,
                      value: t.name
                    }))
                  "
                  placeholder="请选择数据库表"
                  :loading="isLoading"
                  @update:value="value => handleTableChange(value, group.id)"
                  filterable
                  clearable
                />
              </n-form-item>

              <!-- 选择列 -->
              <n-form-item label="选择列" required>
                <n-select
                  v-model:value="group.selectedColumn"
                  :options="
                    group.columnOptions.map(c => ({
                      label: `${c.name} (${c.data_type})`,
                      value: c.name
                    }))
                  "
                  placeholder="请先选择表"
                  :disabled="!group.selectedTable"
                  :loading="group.loadingColumns"
                  filterable
                  clearable
                />
                <template #feedback v-if="group.loadingColumns">
                  <n-spin size="small" />
                  <span class="ml-2 text-gray-500">加载列信息中...</span>
                </template>
              </n-form-item>

              <!-- 展示选择结果 -->
              <div v-if="group.selectedTable && group.selectedColumn" class="p-3 bg-blue-50 rounded">
                <p class="text-blue-700">
                  已选择:
                  <strong>{{ group.selectedTable }}</strong> 表的
                  <strong>{{ group.selectedColumn }}</strong> 字段
                </p>
              </div>

            </n-space>
          </n-form>

        </div>

        <!-- 操作按钮 -->
        <div class="flex justify-between items-center mt-8 pt-6 border-t">
          <n-button @click="addFormGroup" type="primary" secondary>
            <template #icon><n-icon><AddCircleOutline /></n-icon></template>
            添加表单组
          </n-button>

          <n-space>
            <n-button @click="handleReset">重置</n-button>
            <n-button @click="handleSubmit" type="primary">提交</n-button>
          </n-space>
        </div>

        <!-- 统计信息 -->
        <div class="mt-6 p-4 bg-gray-50 rounded">
          <p class="text-gray-600">
            当前共有 <strong>{{ formGroups.length }}</strong> 组表单，
            已填写 <strong>{{ validGroupsCount }}</strong> 组
          </p>
        </div>
      </div>

    </div>
  </div>
</template>

<script lang="ts" setup>
import { ref, onMounted, computed } from 'vue'
import { invoke } from "@tauri-apps/api/core";
import { useMessage, NButton, NSelect, NSpace, NForm, NFormItem, NIcon, NSpin } from 'naive-ui'
import { AddCircleOutline, RemoveCircleOutline } from '@vicons/ionicons5'

// 接口类型
interface TableInfo {
  name: string;
}
interface ColumnInfo {
  name: string;
  data_type: string;
}
interface FormGroup {
  id: number;
  selectedTable: string;
  selectedColumn: string;
  tableOptions: TableInfo[];
  columnOptions: ColumnInfo[];
  loadingColumns: boolean;
}

const isLoading = ref(false)
const isConnecting = ref(false)
const message = useMessage()
const formGroups = ref<FormGroup[]>([
  {
    id: 1,
    selectedTable: "",
    selectedColumn: "",
    tableOptions: [],
    columnOptions: [],
    loadingColumns: false,
  },
])

// 自动连接数据库
onMounted(async () => {
  await connectDatabase()
  await loadAllTables()
})

// 连接数据库
const connectDatabase = async () => {
  isConnecting.value = true
  try {
    await invoke("connect_database")
    message.success("数据库连接成功")

    const ok = await invoke("test_database_connection")
    if (ok) message.success("数据库连接测试通过")
  } catch (e) {
    message.error(`连接失败：${e}`)
  } finally {
    isConnecting.value = false
  }
}

// 加载所有表
const loadAllTables = async () => {
  isLoading.value = true
  try {
    const tables = await invoke<TableInfo[]>("get_all_tables")
    console.log(tables)
    formGroups.value.forEach((g) => (g.tableOptions = tables))
  } catch (e) {
    message.error(`加载表失败：${e}`)
  } finally {
    isLoading.value = false
  }
}

// 加载列
const loadColumnsByTable = async (table: string, groupId: number) => {
  const group = formGroups.value.find((g) => g.id === groupId)
  if (!group) return

  group.loadingColumns = true
  try {
    const columns = await invoke<ColumnInfo[]>("get_columns_by_table", {
      tableName: table
    })
    group.columnOptions = columns
    group.selectedColumn = ""
  } catch (e) {
    message.error(`加载列失败：${e}`)
  } finally {
    group.loadingColumns = false
  }
}

// 选择表
const handleTableChange = (table: string, id: number) => {
  const group = formGroups.value.find((g) => g.id === id)
  if (!group) return

  group.selectedTable = table

  if (table) loadColumnsByTable(table, id)
  else {
    group.columnOptions = []
    group.selectedColumn = ""
  }
}

// 添加表单组
const addFormGroup = () => {
  const newId = formGroups.value.length
    ? Math.max(...formGroups.value.map((g) => g.id)) + 1
    : 1

  formGroups.value.push({
    id: newId,
    selectedTable: "",
    selectedColumn: "",
    tableOptions: [...formGroups.value[0].tableOptions],
    columnOptions: [],
    loadingColumns: false,
  })
}

// 删除表单组
const removeFormGroup = (id: number) => {
  if (formGroups.value.length <= 1) {
    message.warning("至少保留一组表单")
    return
  }
  formGroups.value = formGroups.value.filter((g) => g.id !== id)
}

// 提交
const handleSubmit = () => {
  const data = formGroups.value.map((g) => ({
    table: g.selectedTable,
    column: g.selectedColumn,
  }))

  if (data.some((d) => !d.table || !d.column)) {
    message.warning("请完整填写所有表单")
    return
  }

  console.log("表单数据：", data)
  message.success("提交成功")
}

// 重置
const handleReset = () => {
  formGroups.value = [
    {
      id: 1,
      selectedTable: "",
      selectedColumn: "",
      tableOptions: [...formGroups.value[0].tableOptions],
      columnOptions: [],
      loadingColumns: false,
    },
  ]
}

// 统计已填写数量
const validGroupsCount = computed(() =>
  formGroups.value.filter((g) => g.selectedTable && g.selectedColumn).length
)
</script>

<style scoped>
:deep(.n-select) {
  min-width: 300px;
}
:deep(.n-form-item-label) {
  font-weight: 500;
  color: #374151;
}
</style>
